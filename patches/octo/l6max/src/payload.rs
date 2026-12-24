//! OCTO in channel 8 of the L6max: four light voices written over the
//! converters' words of lanes 11 and 12, before gains, recording and mixer.
//!
//! Four mixer buttons, from SUB MIX up, are OCTO's: SUB MIX the voices, EFX
//! tone and filter, AUX 2 time and space, AUX 1 the presets; all the others stay the mixer's. TAP gives the
//! four to the mixer and back. Keys from MIDI IN and USB tune (HOLD) or play the voices.
//! Off at every power-on; the presets are on the SD card.
//!
//! The audio interrupt calls the block through a pointer in RAM. A task puts
//! `octo_block` there, which calls the stock block and times it: no stock
//! code changes for this, and nothing runs before the menu is used once.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use crate::rust::config::{Config, Preference};
use crate::rust::prelude::*;

#[path = "edit.rs"]
mod edit;
#[path = "engine.rs"]
mod engine;
#[path = "factory.rs"]
mod factory;
#[path = "guard.rs"]
mod guard;
#[path = "keys.rs"]
mod keys;
#[path = "presets.rs"]
mod presets;
#[path = "text.rs"]
mod text;

use engine::{Engine, FRAMES, LINE, Parameters, VOICES};
use guard::Guard;
use text::{Text, dialog};

config_keys! {
    namespace "octo";
    // The one sound versions 1.25 and 1.26 kept: read once, for a preset.
    // Four values of 0-100 a word (`sound_word`).
    SOUND_1: u32 = { id: 1, schema: 1, default: 0xffff_ffff };
    SOUND_2: u32 = { id: 2, schema: 1, default: 0xffff_ffff };
    SOUND_3: u32 = { id: 3, schema: 1, default: 0xffff_ffff };
    SOUND_4: u32 = { id: 4, schema: 1, default: 0xffff_ffff };
    SOUND_5: u32 = { id: 5, schema: 1, default: 0xffff_ffff };
    // Two notes a word, tenths of a semitone.
    NOTES_1: u32 = { id: 6, schema: 1, default: 0xffff_ffff };
    NOTES_2: u32 = { id: 7, schema: 1, default: 0xffff_ffff };
}

menu_items! {
    MAIN => "OCTO" => submenu(open_menu);
    SUBMENU => "Spento" => action(turn_off);
    SUBMENU => "Acceso" => action(turn_on);
    SUBMENU => "HOLD, MIDI, CPU" => action(open_setup);
}

// ---------------------------------------------------------------- places

/// The audio interrupt's pointer to the block, and what it holds stock.
const BLOCK_POINTER: *mut u32 = 0x2001_4b30 as *mut u32;
const STOCK_BLOCK: u32 = 0x2022_fbf1;
/// Converter words, i32, 64 a lane: lanes 11 and 12 are channel 8.
const RAW_LEFT: *mut i32 = (0x2000_cc00 + 4 * 640) as *mut i32;
const RAW_RIGHT: *mut i32 = (0x2000_cc00 + 4 * 704) as *mut i32;
/// The part of the SDRAM no stock code names. The delay takes its start.
const UPPER: u32 = 0x83c0_4000;
const UPPER_END: u32 = 0x8400_0000;
const DELAY_BYTES: u32 = (4 * LINE) as u32;
const CHECKED: u32 = UPPER + DELAY_BYTES;
const CHUNK: u32 = 0x1_0000;
const CHUNKS: usize = ((UPPER_END - CHECKED + CHUNK - 1) / CHUNK) as usize;

const DEMCR: *mut u32 = 0xe000_edfc as *mut u32;
const DWT_CTRL: *mut u32 = 0xe000_1000 as *mut u32;
const DWT_CYCCNT: *mut u32 = 0xe000_1004 as *mut u32;
const DWT_LAR: *mut u32 = 0xe000_1fb0 as *mut u32;

const NONE: u32 = u32::MAX;

macro_rules! cells {
    ($($(#[$note:meta])* $name:ident = $value:expr;)*) => {$(
        $(#[$note])*
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    TASK = 0;
    ON = 0;
    /// The delay's memory: 0 to be cleaned, 1 clean, 2 in use.
    DELAY = 0;
    /// Set to start the protection again.
    REARM = 0;
    /// What the block says: per mille of its time, all and OCTO alone.
    LOAD = 0;
    LOAD_MAX = 0;
    OCTO_LOAD = 0;
    LEVEL = 0;
    /// Cycles from a block to the next.
    PERIOD = 0;
    RESET_MAX = 0;
    /// The memory check.
    MEMORY = MEM_LOOKING;
    MEMORY_AT = 0;
    MEMORY_PASSES = 0;
    PATTERN = 0;
    /// The meter leaves the dialog to other texts until this tick.
    QUIET_UNTIL = 0;
    /// Fewest cycles a chunk of the checked memory took to read.
    CHUNK_CYCLES = NONE;
}

/// Tenths of a semitone.
#[unsafe(link_section = ".data.octo")]
static NOTES: [AtomicU32; VOICES] =
    [AtomicU32::new(380), AtomicU32::new(451), AtomicU32::new(500), AtomicU32::new(572)];

// The sound: 0-100 each, in the order they are stored (never to change).
const LEVELS: usize = 0;
const SOUNDS: usize = 20;
const MOD_12: usize = 4;
const MOD_34: usize = 5;
const SHAPE: usize = 6;
const FILTER: usize = 7;
const LFO: usize = 8;
const DRIVE: usize = 9;
const TIME: usize = 10;
const REPEATS: usize = 11;
const ATTACK: usize = 12;
const RELEASE: usize = 13;
const PEAK: usize = 14;
const SWEEP: usize = 15;
const SOURCE: usize = 16;
const DRIFT: usize = 17;
const WIDTH: usize = 18;
const GLIDE: usize = 19;
/// The pages of EFX and AUX 2: four encoders each for the tone, the filter,
/// the notes in time, what comes after. CC 102-117 follow this order.
const TONE_AND_FILTER: [usize; 8] = [MOD_12, MOD_34, SOURCE, SHAPE, FILTER, PEAK, SWEEP, LFO];
const TIME_AND_SPACE: [usize; 8] = [ATTACK, RELEASE, GLIDE, DRIFT, TIME, REPEATS, DRIVE, WIDTH];

/// What an encoder of page EFX (0-7) or AUX 2 (8-15) moves.
fn placed(at: usize) -> Option<usize> {
    TONE_AND_FILTER.iter().chain(TIME_AND_SPACE.iter()).nth(at).copied()
}

/// SOURCE holds 0-2, not a share.
const SOURCES: [&[u8]; 3] = [b"COMPAGNA", b"ALTRA COPPIA", b"TUTTE"];
const SOUND_NAMES: [&[u8]; SOUNDS] = [
    b"VOCE 1", b"VOCE 2", b"VOCE 3", b"VOCE 4",
    b"MOD 1-2", b"MOD 3-4", b"FORMA", b"FILTRO", b"LFO", b"DISTORSIONE", b"TEMPO DELAY", b"DELAY",
    b"ATTACCO", b"RILASCIO", b"RISONANZA", b"LFO FILTRO", b"SORGENTE MOD", b"DERIVA", b"LARGHEZZA", b"GLIDE",
];
#[unsafe(link_section = ".data.octo")]
static SOUND_VALUES: [AtomicU32; SOUNDS] = {
    const fn v(x: u32) -> AtomicU32 {
        AtomicU32::new(x)
    }
    [
        v(60), v(60), v(60), v(60),
        v(25), v(25), v(30), v(70), v(25), v(25), v(45), v(45),
        v(35), v(45), v(25), v(20), v(0), v(20), v(60), v(20),
    ]
};

fn value(index: usize) -> u32 {
    SOUND_VALUES.get(index).map_or(0, |v| v.load(Relaxed))
}

fn last(index: usize) -> u32 {
    if index == SOURCE { 2 } else { 100 }
}

fn set_value(index: usize, to: u32) {
    if let Some(cell) = SOUND_VALUES.get(index) {
        cell.store(to.min(last(index)), Relaxed);
    }
}

fn note(n: usize) -> u32 {
    NOTES.get(n).map_or(NOTE_LOW, |v| v.load(Relaxed))
}

fn set_note(n: usize, to: u32) {
    if let Some(cell) = NOTES.get(n) {
        cell.store(to.max(NOTE_LOW).min(NOTE_HIGH), Relaxed);
    }
}

const NOTE_LOW: u32 = 240;
const NOTE_HIGH: u32 = 960;

/// Owned by the audio interrupt.
#[repr(C)]
struct Audio {
    engine: Engine,
    guard: Guard,
    left: [f32; FRAMES],
    right: [f32; FRAMES],
    /// 0 = the stock input, 1 = OCTO.
    mix: f32,
    blocks: u32,
    counted_from: u32,
}
const AUDIO_WORDS: usize = core::mem::size_of::<Audio>() / 4 + 1;
#[unsafe(link_section = ".data.octo")]
static AUDIO: [AtomicU32; AUDIO_WORDS] = [const { AtomicU32::new(0) }; AUDIO_WORDS];
/// Sums of the checked memory, one a chunk.
#[unsafe(link_section = ".data.octo")]
static SUMS: [AtomicU32; CHUNKS] = [const { AtomicU32::new(0) }; CHUNKS];

// ---------------------------------------------------------------- audio

fn cycles() -> u32 {
    unsafe { DWT_CYCCNT.read_volatile() }
}

fn percent(index: usize) -> f32 {
    value(index).min(100) as f32 * 0.01
}

fn parameters(level: u32) -> Parameters {
    // Squares and cubes: more room where the ear wants it.
    let cube = |index: usize, top: f32| {
        let x = percent(index);
        x * x * x * top
    };
    let mut p = Parameters {
        note: [0.0; VOICES],
        level: [0.0; VOICES],
        modulation: [percent(MOD_12), percent(MOD_34)],
        source: value(SOURCE),
        shape: percent(SHAPE),
        cutoff: 1.0 + 8.2 * percent(FILTER),
        resonance: percent(PEAK),
        sweep: 4.0 * percent(SWEEP),
        lfo_hz: 0.02 + 8.0 * percent(LFO) * percent(LFO),
        drive: percent(DRIVE),
        delay_s: 0.02 + 1.2 * percent(TIME) * percent(TIME),
        delay: percent(REPEATS),
        attack_s: 0.003 + cube(ATTACK, 6.0),
        release_s: 0.02 + cube(RELEASE, 8.0),
        drift: percent(DRIFT) * percent(DRIFT),
        width: percent(WIDTH),
        glide_s: cube(GLIDE, 2.0),
    };
    let bend = keys::bend();
    for (n, (to, open)) in p.note.iter_mut().zip(p.level.iter_mut()).enumerate() {
        *to = note(n) as f32 * 0.1 + bend;
        // The protection keeps voices 1 and 2.
        *open = if level >= 2 && n >= 2 { 0.0 } else { percent(LEVELS + n) * keys::gate(n) };
    }
    p
}

unsafe fn synth(audio: &mut Audio, level: u32) {
    let on = ON.load(Acquire) != 0 && level < guard::OFF;
    if !on && audio.mix == 0.0 {
        return;
    }
    // A delay turned down leaves its memory to the task, which cleans it.
    let wanted = level == 0 && value(REPEATS) != 0;
    if wanted {
        let _ = DELAY.compare_exchange(1, 2, AcqRel, Acquire);
    } else {
        let _ = DELAY.compare_exchange(2, 0, AcqRel, Acquire);
    }
    let delay = wanted && DELAY.load(Acquire) == 2;
    let lines = delay.then(|| unsafe { &mut *(UPPER as *mut [i16; 2 * LINE]) });
    audio.engine.render(&parameters(level), lines, &mut audio.left, &mut audio.right);
    // In over 20 ms, out over 20 ms; at once if the protection says so.
    let to = if on {
        (audio.mix + 0.0625).min(1.0)
    } else if level >= guard::OFF {
        0.0
    } else {
        (audio.mix - 0.0625).max(0.0)
    };
    let step = (to - audio.mix) * (1.0 / FRAMES as f32);
    let mut mix = audio.mix;
    for (i, (l, r)) in audio.left.iter().zip(audio.right.iter()).enumerate() {
        mix += step;
        for (word, x) in [(RAW_LEFT, l), (RAW_RIGHT, r)] {
            unsafe {
                let word = word.add(i);
                let input = if to == 1.0 && step == 0.0 { 0.0 } else { word.read() as f32 * (1.0 - mix) };
                word.write((input + x * mix * 2_147_483_648.0) as i32);
            }
        }
    }
    audio.mix = to;
}

/// The audio block, called by the interrupt in place of the stock one.
unsafe extern "C" fn octo_block() {
    let audio = unsafe { &mut *(AUDIO.as_ptr() as *mut Audio) };
    let start = cycles();
    if REARM.swap(0, AcqRel) != 0 {
        audio.guard = Guard::NEW;
    }
    unsafe { synth(audio, audio.guard.level) };
    let middle = cycles();
    let stock: unsafe extern "C" fn() = unsafe { core::mem::transmute(STOCK_BLOCK as usize) };
    unsafe { stock() };
    let end = cycles();

    // The time from a block to the next, over 256 of them.
    audio.blocks += 1;
    if audio.blocks >= 256 {
        PERIOD.store(start.wrapping_sub(audio.counted_from) / 256, Relaxed);
        audio.counted_from = start;
        audio.blocks = 0;
    }
    let period = PERIOD.load(Relaxed) / 100;
    if period < 1000 {
        return;
    }
    let share = |cycles: u32| cycles.min(20_000_000) * 10 / period;
    let load = share(end.wrapping_sub(start));
    let own = share(middle.wrapping_sub(start));
    audio.guard.step(load, if audio.mix > 0.0 { own } else { 0 });
    LEVEL.store(audio.guard.level, Relaxed);
    LOAD.store(audio.guard.average(), Relaxed);
    let old = OCTO_LOAD.load(Relaxed);
    OCTO_LOAD.store((old * 15 + own * 16 + 8) / 16, Relaxed);
    if RESET_MAX.swap(0, Relaxed) != 0 {
        LOAD_MAX.store(0, Relaxed);
    }
    LOAD_MAX.fetch_max(load, Relaxed);
}

// ---------------------------------------------------------------- memory

const MEM_LOOKING: u32 = 0;
const MEM_STILL: u32 = 1;
const MEM_TOUCHED: u32 = 2;

fn pattern(address: u32) -> u32 {
    address.wrapping_mul(0x9e37_79b9) ^ 0x5a5a_a5a5
}

/// One chunk: written with the pattern if asked, then summed and compared.
unsafe fn check(chunk: usize, first: bool, write: bool) {
    let from = CHECKED + chunk as u32 * CHUNK;
    let to = (from + CHUNK).min(UPPER_END);
    let mut sum = 0u32;
    let mut address = from;
    while address < to {
        unsafe {
            let word = address as *mut u32;
            if write {
                word.write_volatile(pattern(address));
                sum = sum.rotate_left(1) ^ pattern(address);
            } else {
                sum = sum.rotate_left(1) ^ word.read_volatile();
            }
        }
        address += 4;
    }
    let Some(cell) = SUMS.get(chunk) else { return };
    let before = cell.swap(sum, Relaxed);
    if !first && !write && before != sum {
        if MEMORY.swap(MEM_TOUCHED, AcqRel) != MEM_TOUCHED {
            MEMORY_AT.store((from - UPPER) / 1024, Relaxed);
        }
    }
}

// ---------------------------------------------------------------- task

fn ensure_task() {
    if TASK.load(Relaxed) != 0 || unsafe { xSchedulerRunning.read() } == 0 {
        return;
    }
    if TASK.compare_exchange(0, 1, AcqRel, Acquire).is_ok()
        && unsafe { spawn_task(task, c"Octo", 1536, core::ptr::null_mut(), 1) }.is_err()
    {
        TASK.store(0, Release);
    }
}

fn now() -> u32 {
    unsafe { xTickCount.read() }
}

unsafe extern "C" fn task(_: *mut u8) {
    const STEP_MS: u32 = 20;
    unsafe {
        DEMCR.write_volatile(DEMCR.read_volatile() | 1 << 24);
        DWT_LAR.write_volatile(0xc5ac_ce55);
        DWT_CTRL.write_volatile(DWT_CTRL.read_volatile() | 1);
    }
    unsafe { presets::start() };
    let mut chunk = 0;
    let mut passes = 0u32;
    let mut writing = false;
    let mut shown_at = 0u32;
    let mut was_out = false;
    loop {
        unsafe { task_delay(STEP_MS) };
        // Ours again if the stock audio setup ran since.
        if unsafe { BLOCK_POINTER.read_volatile() } == STOCK_BLOCK {
            unsafe { BLOCK_POINTER.write_volatile(octo_block as *const () as usize as u32) };
        }
        let from = cycles();
        unsafe { check(chunk, passes == 0, writing) };
        if !writing && chunk + 1 < CHUNKS {
            CHUNK_CYCLES.fetch_min(cycles().wrapping_sub(from), Relaxed);
        }
        chunk += 1;
        if chunk >= CHUNKS {
            chunk = 0;
            passes = passes.saturating_add(1);
            writing = PATTERN.compare_exchange(1, 2, AcqRel, Acquire).is_ok();
            if passes >= 2 {
                let _ = MEMORY.compare_exchange(MEM_LOOKING, MEM_STILL, AcqRel, Acquire);
            }
            MEMORY_PASSES.store(passes, Relaxed);
        }
        // Nothing reads the delay's memory while it says 0.
        if passes >= 1 && DELAY.load(Acquire) == 0 {
            unsafe { core::ptr::write_bytes(UPPER as *mut u8, 0, DELAY_BYTES as usize) };
            let _ = DELAY.compare_exchange(0, 1, AcqRel, Acquire);
        }

        let out = LEVEL.load(Relaxed) >= guard::OFF && ON.load(Relaxed) != 0;
        if out != was_out && ON.load(Relaxed) != 0 {
            quiet(3000);
            dialog(if out { b"OCTO IN PAUSA" } else { b"OCTO" }, if out { b"CPU PIENA" } else { b"RIPARTE" });
        }
        was_out = out;
        unsafe { presets::step() };
        edit::refresh();
        if edit::active() == Some(SETUP)
            && now().wrapping_sub(shown_at) >= 600
            && (now().wrapping_sub(QUIET_UNTIL.load(Relaxed)) as i32) >= 0
        {
            shown_at = now();
            show_meter();
        }
    }
}

fn quiet(ms: u32) {
    QUIET_UNTIL.store(now().wrapping_add(ms), Relaxed);
}

/// Cycles in a block of 1/750 s.
fn megahertz() -> u32 {
    PERIOD.load(Relaxed) / 1000 * 750 / 1000
}

fn show_meter() {
    let level = LEVEL.load(Relaxed);
    let title = Text::new().put(b"OCTO ");
    let title = if ON.load(Relaxed) == 0 {
        title.put(b"SPENTO")
    } else if level >= guard::OFF {
        title.put(b"IN PAUSA")
    } else {
        let title = title.number((OCTO_LOAD.load(Relaxed) / 16 + 5) / 10).put(b"%");
        // An asterisk: the protection took something away.
        if level > 0 { title.put(b" *") } else { title }
    };
    let value = Text::new();
    let value = if PERIOD.load(Relaxed) < 100_000 {
        value.put(b"N.D.")
    } else {
        value
            .number((LOAD.load(Relaxed) + 5) / 10)
            .put(b"% MAX ")
            .number((LOAD_MAX.load(Relaxed) + 5) / 10)
            .put(b"%")
    };
    dialog(title.get(), value.get());
}

// ---------------------------------------------------------------- pages

const VOICES_PAGE: usize = 0;
const SOUND_PAGE: usize = 1;
const REST_PAGE: usize = 2;
const PRESETS_PAGE: usize = 3;
const SETUP: usize = 4;

/// The page of a mixer button, if it is OCTO's (`mixer_parameter_mode`).
fn page_of_mode(mode: u32) -> Option<usize> {
    match mode {
        7 => Some(VOICES_PAGE), // SUB MIX
        6 => Some(SOUND_PAGE),  // EFX
        5 => Some(REST_PAGE),   // AUX 2
        4 => Some(PRESETS_PAGE), // AUX 1
        // LEVEL, PAN and the EQ stay the mixer's.
        _ => None,
    }
}

fn page_name(page: usize) -> &'static [u8] {
    match page {
        VOICES_PAGE => b"VOCI",
        SOUND_PAGE => b"TIMBRO",
        REST_PAGE => b"TEMPO SPAZIO",
        PRESETS_PAGE => b"PRESET",
        _ => b"HOLD MIDI CPU",
    }
}

fn page_row(page: usize, encoder: u32) -> u32 {
    let at = encoder as usize;
    match (page, at) {
        (VOICES_PAGE, 0..=3) => text::row(value(LEVELS + at), 100),
        (VOICES_PAGE, _) => text::row(note(at - 4).saturating_sub(NOTE_LOW), NOTE_HIGH - NOTE_LOW),
        (SOUND_PAGE | REST_PAGE, _) => {
            placed(at + if page == REST_PAGE { 8 } else { 0 }).map_or(0, |i| text::row(value(i), last(i)))
        }
        (PRESETS_PAGE, _) => presets::ring(encoder),
        (_, 0) => text::row(u32::from(keys::hold()), 1),
        (_, 1) => text::row(keys::channel(), keys::ALL),
        (_, 6) => text::row(PATTERN.load(Relaxed).min(1), 1),
        _ => 0,
    }
}

fn show_note(n: usize) {
    const LETTERS: [&[u8]; 12] =
        [b"DO", b"DO#", b"RE", b"RE#", b"MI", b"FA", b"FA#", b"SOL", b"SOL#", b"LA", b"LA#", b"SI"];
    let note = note(n);
    let whole = (note + 5) / 10;
    let cents = (note as i32 - whole as i32 * 10) * 10;
    let name = LETTERS.get((whole % 12) as usize).copied().unwrap_or(b"");
    let value = Text::new().put(name).number(whole / 12 - 1);
    let value = match cents {
        0 => value,
        c => value.put(if c < 0 { b" -" } else { b" +" }).number(c.unsigned_abs()),
    };
    dialog(Text::new().put(b"INTONA ").number(n as u32 + 1).get(), value.get());
}

fn show_value(index: usize) {
    let v = value(index);
    let name = SOUND_NAMES.get(index).copied().unwrap_or(b" ");
    if index == SOURCE {
        return dialog(name, SOURCES.get(v as usize).copied().unwrap_or(b" "));
    }
    dialog(name, Text::new().number(v).put(b" %").get());
}

fn page_turn(page: usize, encoder: u32, delta: i32) {
    let at = encoder as usize;
    quiet(1500);
    let index = match (page, at) {
        (VOICES_PAGE, 0..=3) => LEVELS + at,
        (VOICES_PAGE, _) => {
            // Slow turns move a tenth of a semitone, fast ones more.
            let step = if delta > 1 || delta < -1 { delta.saturating_mul(3) } else { delta };
            let n = at - 4;
            let to = text::slide(note(n).saturating_sub(NOTE_LOW), step, (NOTE_HIGH - NOTE_LOW) as i32);
            set_note(n, to + NOTE_LOW);
            return show_note(n);
        }
        (SOUND_PAGE | REST_PAGE, _) => {
            let Some(index) = placed(at + if page == REST_PAGE { 8 } else { 0 }) else { return };
            index
        }
        (PRESETS_PAGE, _) => return presets::turn(encoder, delta),
        _ => return setup_turn(at, delta),
    };
    let to = if index == SOURCE {
        text::choose(value(index), delta, 3)
    } else {
        text::slide(value(index), delta.saturating_mul(2), 100)
    };
    set_value(index, to);
    show_value(index);
}

fn setup_turn(at: usize, delta: i32) {
    match at {
        0 => {
            keys::set_hold(delta > 0);
            presets::setup_changed();
            dialog(b"HOLD", if delta > 0 { b"ACCESO" } else { b"SPENTO" });
        }
        1 => {
            let channel = text::choose(keys::channel(), delta, keys::ALL + 1);
            keys::set_channel(channel);
            presets::setup_changed();
            let value = Text::new();
            let value = match channel {
                0 => value.put(b"SPENTO"),
                keys::ALL => value.put(b"TUTTI"),
                n => value.number(n),
            };
            dialog(b"CANALE MIDI", value.get());
        }
        4 => {
            // 65,536 bytes in so many cycles.
            let cycles = CHUNK_CYCLES.load(Relaxed);
            let rate = if cycles == 0 || cycles == NONE { 0 } else { megahertz() * 65_536 / cycles };
            dialog(b"VELOC. MEM", Text::new().number(rate).put(b" MB/S").get());
        }
        5 => dialog(b"PROCESSORE", Text::new().number(megahertz()).put(b" MHZ").get()),
        6 => {
            quiet(4000);
            if delta > 0 && MEMORY.load(Acquire) == MEM_STILL {
                let _ = PATTERN.compare_exchange(0, 1, AcqRel, Acquire);
            }
            let passes = Text::new().number(MEMORY_PASSES.load(Relaxed));
            match MEMORY.load(Acquire) {
                MEM_LOOKING => dialog(b"MEMORIA 4 MB", b"ATTENDI"),
                MEM_STILL => dialog(
                    if PATTERN.load(Relaxed) == 0 { b"MEM LIBERA" } else { b"MEM SCRITTA" },
                    passes.put(b" GIRI OK").get(),
                ),
                _ => dialog(
                    b"MEM OCCUPATA",
                    Text::new().put(b"A ").number(MEMORY_AT.load(Relaxed)).put(b" KB").get(),
                ),
            }
        }
        7 => {
            RESET_MAX.store(1, Relaxed);
            dialog(b"MASSIMO", b"AZZERATO");
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- menu

const NOTICE_DONE: u32 = 0x0f;

fn sound_keys() -> [&'static Preference<u32>; SOUNDS / 4] {
    [&SOUND_1, &SOUND_2, &SOUND_3, &SOUND_4, &SOUND_5]
}

/// The sound versions 1.25 and 1.26 kept in the mixer's settings, if any.
fn old_sound() -> Option<([u32; SOUNDS], [u32; VOICES])> {
    let config = unsafe { Config::connect() }.ok()?;
    let (mut sound, mut notes) = ([0; SOUNDS], [0; VOICES]);
    for (four, key) in sound.chunks_mut(4).zip(sound_keys()) {
        let packed = key.read(&config).ok().filter(|&v| v != u32::MAX)?;
        for (n, v) in four.iter_mut().enumerate() {
            *v = packed >> (8 * n) & 0xff;
        }
    }
    for (two, key) in notes.chunks_mut(2).zip([&NOTES_1, &NOTES_2]) {
        let packed = key.read(&config).ok().filter(|&v| v != u32::MAX)?;
        for (n, v) in two.iter_mut().enumerate() {
            *v = packed >> (16 * n) & 0xffff;
        }
    }
    Some((sound, notes))
}

unsafe extern "C" fn open_menu() -> u32 {
    unsafe { menu_open_marked(u32::from(ON.load(Relaxed) != 0)) }
}

unsafe extern "C" fn turn_off() -> u32 {
    ON.store(0, Release);
    edit::give_back();
    unsafe { gui_notification_show(NOTICE_DONE) };
    0
}

unsafe extern "C" fn turn_on() -> u32 {
    ensure_task();
    keys::release_all();
    REARM.store(1, Release);
    ON.store(1, Release);
    unsafe { edit::leave_menu(false) };
    edit::show_voices();
    0
}

unsafe extern "C" fn open_setup() -> u32 {
    ensure_task();
    RESET_MAX.store(1, Relaxed);
    unsafe { edit::leave_menu(true) };
    0
}
