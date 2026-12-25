//! The instruments of L6max Extended: OCTO, a drone synth of four light voices,
//! and GRANA, a granulator of four layers. One at a time, in place of the input
//! of channel 8 (GRANA also of 7, or straight on the outputs), before gains,
//! recording and mixer.
//!
//! What they share is here: the place in the audio, the task, the protection
//! that keeps the mixer going when the processor is full, the menu. `edit.rs`
//! gives them the encoders on four pages of the mixer, `midi.rs` the keys,
//! `presets.rs` their presets on the SD card, `link.rs` the web editor. Off at
//! every power-on.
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
#[path = "grana/mod.rs"]
mod grana;
#[path = "guard.rs"]
mod guard;
#[path = "math.rs"]
mod math;
#[path = "link.rs"]
mod link;
#[path = "midi.rs"]
mod midi;
#[path = "octo/mod.rs"]
mod octo;
#[path = "presets.rs"]
mod presets;
#[path = "text.rs"]
mod text;
#[path = "wire.rs"]
mod wire;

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
    MAIN => "OCTO" => submenu(open_octo);
    SUBMENU => "Spento" => action(octo_off);
    SUBMENU => "Acceso" => action(octo_on);
    SUBMENU => "HOLD, MIDI, CPU" => action(octo_setup);
    MAIN => "GRANA" => submenu(open_grana);
    SUBMENU => "Spento" => action(grana_off);
    SUBMENU => "Acceso" => action(grana_on);
    SUBMENU => "Uscite, MIDI" => action(grana_setup);
}

// ---------------------------------------------------------------- places

/// The audio interrupt's pointer to the block, and what it holds stock.
const BLOCK_POINTER: *mut u32 = 0x2001_4b30 as *mut u32;
const STOCK_BLOCK: u32 = 0x2022_fbf1;
/// Converter words, i32, 64 a lane: left and right of channels 7 and 8.
const LANES: [u32; 4] = [0x2000_d400, 0x2000_d500, 0x2000_d600, 0x2000_d700];
/// The part of the SDRAM no stock code names, 4 MB: OCTO's delay takes its
/// start, GRANA's sounds the rest.
const UPPER: u32 = 0x83c0_4000;

const DEMCR: *mut u32 = 0xe000_edfc as *mut u32;
const DWT_CTRL: *mut u32 = 0xe000_1000 as *mut u32;
const DWT_CYCCNT: *mut u32 = 0xe000_1004 as *mut u32;
const DWT_LAR: *mut u32 = 0xe000_1fb0 as *mut u32;

/// Values of INSTRUMENT.
const OCTO: u32 = 1;
const GRANA: u32 = 2;

macro_rules! cells {
    ($($(#[$note:meta])* $name:ident = $value:expr;)*) => {$(
        $(#[$note])*
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    TASK = 0;
    /// The mixer's sample rate: 48000, or 44100 as Menu, System says.
    HERTZ = 48_000;
    /// Which one sounds; 0 = none.
    INSTRUMENT = 0;
    /// Set to start the protection again.
    REARM = 0;
    /// What the block says: per mille of its time, all and the instrument alone.
    LOAD = 0;
    LOAD_MAX = 0;
    OWN_LOAD = 0;
    LEVEL = 0;
    /// Cycles from a block to the next.
    PERIOD = 0;
    RESET_MAX = 0;
    /// The meter leaves the dialog to other texts until this tick.
    QUIET_UNTIL = 0;
}

// ---------------------------------------------------------------- audio

/// Owned by the audio interrupt.
#[repr(C)]
struct Audio {
    octo: octo::Audio,
    grana: grana::Audio,
    guard: Guard,
    blocks: u32,
    counted_from: u32,
}
const AUDIO_WORDS: usize = core::mem::size_of::<Audio>() / 4 + 1;
#[unsafe(link_section = ".data.octo")]
static AUDIO: [AtomicU32; AUDIO_WORDS] = [const { AtomicU32::new(0) }; AUDIO_WORDS];

fn hertz() -> u32 {
    HERTZ.load(Relaxed)
}

fn cycles() -> u32 {
    unsafe { DWT_CYCCNT.read_volatile() }
}

/// In over 20 ms, out over 20 ms; at once if the protection says so.
fn fade(mix: f32, on: bool, level: u32) -> f32 {
    if on {
        (mix + 0.0625).min(1.0)
    } else if level >= guard::OFF {
        0.0
    } else {
        (mix - 0.0625).max(0.0)
    }
}

/// Put sounds over the inputs' words: `from` and `to` are how much of them
/// against the input, at the ends of the block.
unsafe fn lay(lanes: &[(u32, &[f32; 64])], from: f32, to: f32) {
    let step = (to - from) * (1.0 / 64.0);
    for (words, sound) in lanes {
        let words = *words as *mut i32;
        let mut mix = from;
        for (i, x) in sound.iter().enumerate() {
            mix += step;
            unsafe {
                let word = words.add(i);
                let input = if to == 1.0 && step == 0.0 { 0.0 } else { word.read() as f32 * (1.0 - mix) };
                word.write((input + x * mix * 2_147_483_648.0) as i32);
            }
        }
    }
}

/// The audio block, called by the interrupt in place of the stock one.
unsafe extern "C" fn octo_block() {
    let audio = unsafe { &mut *(AUDIO.as_ptr() as *mut Audio) };
    let start = cycles();
    if REARM.swap(0, AcqRel) != 0 {
        audio.guard = Guard::NEW;
    }
    let level = audio.guard.level;
    let sounds = unsafe {
        octo::synth(&mut audio.octo, octo::on(), level) | grana::synth(&mut audio.grana, grana::on(), level)
    };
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
    audio.guard.step(load, if sounds { own } else { 0 });
    LEVEL.store(audio.guard.level, Relaxed);
    LOAD.store(audio.guard.average(), Relaxed);
    let old = OWN_LOAD.load(Relaxed);
    OWN_LOAD.store((old * 15 + own * 16 + 8) / 16, Relaxed);
    if RESET_MAX.swap(0, Relaxed) != 0 {
        LOAD_MAX.store(0, Relaxed);
    }
    LOAD_MAX.fetch_max(load, Relaxed);
}

// ---------------------------------------------------------------- task

fn ensure_task() {
    if TASK.load(Relaxed) != 0 || unsafe { xSchedulerRunning.read() } == 0 {
        return;
    }
    if TASK.compare_exchange(0, 1, AcqRel, Acquire).is_ok()
        && unsafe { spawn_task(task, c"Strumenti", 2048, core::ptr::null_mut(), 1) }.is_err()
    {
        TASK.store(0, Release);
    }
}

fn now() -> u32 {
    unsafe { xTickCount.read() }
}

fn name() -> &'static [u8] {
    if INSTRUMENT.load(Relaxed) == GRANA || edit::active().is_some_and(|page| page >= GRANA_PAGES) {
        b"GRANA"
    } else {
        b"OCTO"
    }
}

unsafe extern "C" fn task(_: *mut u8) {
    const STEP_MS: u32 = 20;
    unsafe {
        DEMCR.write_volatile(DEMCR.read_volatile() | 1 << 24);
        DWT_LAR.write_volatile(0xc5ac_ce55);
        DWT_CTRL.write_volatile(DWT_CTRL.read_volatile() | 1);
        // It changes with a restart only.
        HERTZ.store(pad_mixer_rate().max(8_000), Relaxed);
        octo::BANK.start();
        grana::BANK.start();
        grana::find_clock();
    }
    let mut keeper = grana::Keeper::NEW;
    let mut viewer = grana::Viewer::NEW;
    let mut link = link::Link::NEW;
    let mut shown_at = 0u32;
    let mut was_out = false;
    loop {
        unsafe { task_delay(STEP_MS) };
        // Ours again if the stock audio setup ran since.
        if unsafe { BLOCK_POINTER.read_volatile() } == STOCK_BLOCK {
            unsafe { BLOCK_POINTER.write_volatile(octo_block as *const () as usize as u32) };
        }

        let on = INSTRUMENT.load(Relaxed) != 0;
        let out = on && LEVEL.load(Relaxed) >= guard::OFF;
        if out != was_out && on {
            quiet(3000);
            let title = Text::new().put(name()).put(if out { b" IN PAUSA" } else { b"" });
            dialog(title.get(), if out { b"CPU PIENA" } else { b"RIPARTE" });
        }
        was_out = out;
        unsafe {
            octo::step();
            octo::BANK.step();
            if grana::on() || keeper.busy() {
                keeper.step();
            }
            grana::BANK.step();
        }
        keeper.light();
        unsafe { link.step() };
        edit::refresh();
        let page = edit::active().and_then(|page| page.checked_sub(GRANA_PAGES));
        unsafe { viewer.step(page, grana::sight(&raw const (*(AUDIO.as_ptr() as *const Audio)).grana)) };
        let free = (now().wrapping_sub(QUIET_UNTIL.load(Relaxed)) as i32) >= 0;
        if grana::on() && edit::recorder() && free && grana::follow_take() {
            continue;
        }
        if edit::active().is_some_and(is_setup) && now().wrapping_sub(shown_at) >= 600 && free {
            shown_at = now();
            show_meter();
        }
    }
}

fn quiet(ms: u32) {
    QUIET_UNTIL.store(now().wrapping_add(ms), Relaxed);
}

/// From the cycles in a block, 750 of them a second at 48 kHz.
fn megahertz() -> u32 {
    PERIOD.load(Relaxed) / 1000 * (hertz() / 64) / 1000
}

fn show_meter() {
    let level = LEVEL.load(Relaxed);
    let title = Text::new().put(name()).put(b" ");
    let title = if INSTRUMENT.load(Relaxed) == 0 {
        title.put(b"SPENTO")
    } else if level >= guard::OFF {
        title.put(b"IN PAUSA")
    } else {
        let title = title.number((OWN_LOAD.load(Relaxed) / 16 + 5) / 10).put(b"%");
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

/// The last encoders of the settings' pages.
fn meter_turn(at: usize) {
    match at {
        6 => dialog(b"PROCESSORE", Text::new().number(megahertz()).put(b" MHZ").get()),
        7 => {
            RESET_MAX.store(1, Relaxed);
            dialog(b"MASSIMO", b"AZZERATO");
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- pages

/// OCTO's pages have their numbers, GRANA's start here.
const GRANA_PAGES: usize = 16;

fn is_setup(page: usize) -> bool {
    page == octo::SETUP || page == GRANA_PAGES + grana::SETUP
}

/// The page of a mixer button for the instrument that is on.
fn page_of_mode(mode: u32) -> Option<usize> {
    match INSTRUMENT.load(Relaxed) {
        OCTO => octo::page_of_mode(mode),
        GRANA => grana::page_of_mode(mode).map(|page| GRANA_PAGES + page),
        _ => None,
    }
}

fn page_row(page: usize, encoder: u32) -> u32 {
    match page.checked_sub(GRANA_PAGES) {
        Some(page) => grana::page_row(page, encoder),
        None => octo::page_row(page, encoder),
    }
}

fn page_turn(page: usize, encoder: u32, delta: i32) {
    match page.checked_sub(GRANA_PAGES) {
        Some(page) => grana::page_turn(page, encoder, delta),
        None => octo::page_turn(page, encoder, delta),
    }
}

fn show_page(page: usize) {
    match page.checked_sub(GRANA_PAGES) {
        Some(page) => grana::show_page(page),
        None => octo::show_page(page),
    }
}

/// `again`: the button of the page already open.
fn turn_page(mode: u32, again: bool) {
    if grana::on() {
        grana::turn_page(mode, again);
    }
}

// ---------------------------------------------------------------- menu

const NOTICE_DONE: u32 = 0x0f;

/// The sound versions 1.25 and 1.26 of OCTO kept in the mixer's settings, if any.
fn old_sound() -> Option<([u32; octo::SOUNDS], [u32; 4])> {
    let config = unsafe { Config::connect() }.ok()?;
    let (mut sound, mut notes) = ([0; octo::SOUNDS], [0; 4]);
    let keys: [&'static Preference<u32>; 5] = [&SOUND_1, &SOUND_2, &SOUND_3, &SOUND_4, &SOUND_5];
    for (four, key) in sound.chunks_mut(4).zip(keys) {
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

/// One at a time: the other one goes out.
fn start(which: u32) {
    octo::keys::release_all();
    grana::keys::release_all();
    if which != GRANA {
        grana::stop_takes();
    }
    REARM.store(1, Release);
    INSTRUMENT.store(which, Release);
}

fn stop(which: u32) {
    if INSTRUMENT.compare_exchange(which, 0, AcqRel, Acquire).is_ok() {
        grana::stop_takes();
        edit::give_back();
    }
}

/// From the editor: the display stays where it is.
fn switch(which: u32, on: bool) {
    if !on {
        stop(which);
    } else if INSTRUMENT.load(Acquire) != which {
        start(which);
        edit::own();
    }
}

unsafe fn turn_off(which: u32) -> u32 {
    stop(which);
    unsafe { gui_notification_show(NOTICE_DONE) };
    0
}

unsafe fn turn_on(which: u32) -> u32 {
    ensure_task();
    start(which);
    unsafe { edit::leave_menu(None) };
    edit::show_first();
    0
}

unsafe fn setup(page: usize) -> u32 {
    ensure_task();
    RESET_MAX.store(1, Relaxed);
    unsafe { edit::leave_menu(Some(page)) };
    0
}

unsafe extern "C" fn open_octo() -> u32 {
    unsafe { menu_open_marked(u32::from(octo::on())) }
}
unsafe extern "C" fn octo_off() -> u32 {
    unsafe { turn_off(OCTO) }
}
unsafe extern "C" fn octo_on() -> u32 {
    unsafe { turn_on(OCTO) }
}
unsafe extern "C" fn octo_setup() -> u32 {
    unsafe { setup(octo::SETUP) }
}
unsafe extern "C" fn open_grana() -> u32 {
    unsafe { menu_open_marked(u32::from(grana::on())) }
}
unsafe extern "C" fn grana_off() -> u32 {
    unsafe { turn_off(GRANA) }
}
unsafe extern "C" fn grana_on() -> u32 {
    unsafe { turn_on(GRANA) }
}
unsafe extern "C" fn grana_setup() -> u32 {
    unsafe { setup(GRANA_PAGES + grana::SETUP) }
}
