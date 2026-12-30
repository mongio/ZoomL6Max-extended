//! The instruments of L6max Extended: OCTO, a drone synth of four light voices,
//! and GRANA, a granulator of four layers. One at a time, in place of the input
//! of channel 8 (GRANA also of 7, or straight on the outputs), before gains,
//! recording and mixer.
//!
//! With them a sequencer (`seq/`), which plays them and MIDI OUT.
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
#[path = "filter/mod.rs"]
mod filter;
#[path = "../../../comune/filter_ask.rs"]
mod filter_ask;
#[path = "../../../comune/lfo_ask.rs"]
mod lfo_ask;
#[path = "grana/mod.rs"]
mod grana;
#[path = "guard.rs"]
mod guard;
#[path = "../../../comune/linea.rs"]
mod linea;
#[path = "lfo/mod.rs"]
mod lfo;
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
#[path = "paper.rs"]
mod paper;
#[path = "../../../comune/pad_ask.rs"]
mod pad_ask;
#[path = "seq/mod.rs"]
mod seq;
#[path = "text.rs"]
mod text;
#[path = "wire.rs"]
mod wire;

use guard::Guard;
use text::{Text, dialog};

config_keys! {
    namespace "octo";
    // How much the channels' filters ring, and from bit 4 how their knobs travel. Up to 1.25 the place was a part of
    // OCTO's one sound, a number over 2.
    FILTER_RING: u32 = { id: 5, schema: 1, default: 1 };
}

menu_items! {
    MIXER => "Delay a tempo" => submenu(open_seq_delay);
    SUBMENU => "Spento" => action(seq_delay);
    SUBMENU => "1/32 terzina" => action(seq_delay);
    SUBMENU => "1/32" => action(seq_delay);
    SUBMENU => "1/16 terzina" => action(seq_delay);
    SUBMENU => "1/16" => action(seq_delay);
    SUBMENU => "1/8 terzina" => action(seq_delay);
    SUBMENU => "1/8" => action(seq_delay);
    SUBMENU => "1/8 puntato" => action(seq_delay);
    SUBMENU => "1/4 terzina" => action(seq_delay);
    SUBMENU => "1/4" => action(seq_delay);
    SUBMENU => "1/4 puntato" => action(seq_delay);
    SUBMENU => "1/2" => action(seq_delay);
    SUBMENU => "1 battuta" => action(seq_delay);
    MIXER => "Filtro" => submenu(open_settings);
    SUBMENU => "Risonanza" => submenu(open_filter);
    LEVEL_3 => "Leggera" => action(filter_ring);
    LEVEL_3 => "Media" => action(filter_ring);
    LEVEL_3 => "Forte" => action(filter_ring);
    SUBMENU => "Corsa" => submenu(open_travel);
    LEVEL_3 => "Normale" => action(filter_travel);
    LEVEL_3 => "Rapida" => action(filter_travel);
    LEVEL_3 => "Scattante" => action(filter_travel);
    MAIN => "OCTO" => submenu(open_octo);
    SUBMENU => "Spento" => action(octo_off);
    SUBMENU => "Acceso" => action(octo_on);
    SUBMENU => "Hold, MIDI" => submenu(open_settings);
    LEVEL_3 => "Hold" => submenu(open_octo_hold);
    LEVEL_4 => "Spento" => action(octo_hold);
    LEVEL_4 => "Acceso" => action(octo_hold);
    LEVEL_3 => "Canale MIDI" => submenu(open_octo_channel);
    LEVEL_4 => "Spento" => action(octo_channel);
    LEVEL_4 => "1" => action(octo_channel);
    LEVEL_4 => "2" => action(octo_channel);
    LEVEL_4 => "3" => action(octo_channel);
    LEVEL_4 => "4" => action(octo_channel);
    LEVEL_4 => "5" => action(octo_channel);
    LEVEL_4 => "6" => action(octo_channel);
    LEVEL_4 => "7" => action(octo_channel);
    LEVEL_4 => "8" => action(octo_channel);
    LEVEL_4 => "9" => action(octo_channel);
    LEVEL_4 => "10" => action(octo_channel);
    LEVEL_4 => "11" => action(octo_channel);
    LEVEL_4 => "12" => action(octo_channel);
    LEVEL_4 => "13" => action(octo_channel);
    LEVEL_4 => "14" => action(octo_channel);
    LEVEL_4 => "15" => action(octo_channel);
    LEVEL_4 => "16" => action(octo_channel);
    LEVEL_4 => "Tutti" => action(octo_channel);
    SUBMENU => "Processore" => action(octo_meter);
    MAIN => "GRANA" => submenu(open_grana);
    SUBMENU => "Spento" => action(grana_off);
    SUBMENU => "Acceso" => action(grana_on);
    SUBMENU => "Uscite, MIDI" => submenu(open_settings);
    LEVEL_3 => "Uscite" => submenu(open_grana_outputs);
    LEVEL_4 => "Stereo su 8" => action(grana_outputs);
    LEVEL_4 => "Master + Aux" => action(grana_outputs);
    LEVEL_4 => "Master + Sub" => action(grana_outputs);
    LEVEL_3 => "Canale MIDI" => submenu(open_grana_channel);
    LEVEL_4 => "Spento" => action(grana_channel);
    LEVEL_4 => "1" => action(grana_channel);
    LEVEL_4 => "2" => action(grana_channel);
    LEVEL_4 => "3" => action(grana_channel);
    LEVEL_4 => "4" => action(grana_channel);
    LEVEL_4 => "5" => action(grana_channel);
    LEVEL_4 => "6" => action(grana_channel);
    LEVEL_4 => "7" => action(grana_channel);
    LEVEL_4 => "8" => action(grana_channel);
    LEVEL_4 => "9" => action(grana_channel);
    LEVEL_4 => "10" => action(grana_channel);
    LEVEL_4 => "11" => action(grana_channel);
    LEVEL_4 => "12" => action(grana_channel);
    LEVEL_4 => "13" => action(grana_channel);
    LEVEL_4 => "14" => action(grana_channel);
    LEVEL_4 => "15" => action(grana_channel);
    LEVEL_4 => "16" => action(grana_channel);
    LEVEL_4 => "Tutti" => action(grana_channel);
    LEVEL_3 => "Hold" => submenu(open_grana_hold);
    LEVEL_4 => "Spento" => action(grana_hold);
    LEVEL_4 => "Acceso" => action(grana_hold);
    LEVEL_3 => "Pad" => submenu(open_grana_pads);
    LEVEL_4 => "Normali" => action(grana_pads);
    LEVEL_4 => "Strati" => action(grana_pads);
    SUBMENU => "Processore" => action(grana_meter);
    MAIN => "Sequencer" => submenu(open_seq);
    SUBMENU => "Apri" => action(seq_open);
    SUBMENU => "Tempo" => submenu(open_seq_tempo);
    LEVEL_3 => "Comune" => action(seq_tempo);
    LEVEL_3 => "Del pattern" => action(seq_tempo);
    SUBMENU => "TAP" => submenu(open_seq_tap);
    LEVEL_3 => "Spento" => action(seq_tap);
    LEVEL_3 => "Acceso" => action(seq_tap);
    SUBMENU => "Segui i passi" => submenu(open_seq_chase);
    LEVEL_3 => "No" => action(seq_chase);
    LEVEL_3 => "Si" => action(seq_chase);
    SUBMENU => "Uscita" => submenu(open_seq_output);
    LEVEL_3 => "Interno" => action(seq_output);
    LEVEL_3 => "MIDI OUT" => action(seq_output);
    LEVEL_3 => "Tutti e due" => action(seq_output);
    SUBMENU => "Mixer su MIDI OUT" => submenu(open_seq_mixer);
    LEVEL_3 => "No" => action(seq_mixer);
    LEVEL_3 => "Si" => action(seq_mixer);
    SUBMENU => "Canale MIDI" => submenu(open_seq_channel);
    LEVEL_3 => "1" => action(seq_channel);
    LEVEL_3 => "2" => action(seq_channel);
    LEVEL_3 => "3" => action(seq_channel);
    LEVEL_3 => "4" => action(seq_channel);
    LEVEL_3 => "5" => action(seq_channel);
    LEVEL_3 => "6" => action(seq_channel);
    LEVEL_3 => "7" => action(seq_channel);
    LEVEL_3 => "8" => action(seq_channel);
    LEVEL_3 => "9" => action(seq_channel);
    LEVEL_3 => "10" => action(seq_channel);
    LEVEL_3 => "11" => action(seq_channel);
    LEVEL_3 => "12" => action(seq_channel);
    LEVEL_3 => "13" => action(seq_channel);
    LEVEL_3 => "14" => action(seq_channel);
    LEVEL_3 => "15" => action(seq_channel);
    LEVEL_3 => "16" => action(seq_channel);
    SUBMENU => "Clock" => submenu(open_seq_clock);
    LEVEL_3 => "Interno" => action(seq_clock);
    LEVEL_3 => "Esterno" => action(seq_clock);
    SUBMENU => "Invia clock" => submenu(open_seq_send);
    LEVEL_3 => "No" => action(seq_send);
    LEVEL_3 => "Si" => action(seq_send);
    SUBMENU => "Note MIDI" => submenu(open_seq_whole);
    LEVEL_3 => "Massimo 4" => action(seq_whole);
    LEVEL_3 => "Tutte" => action(seq_whole);
    SUBMENU => "CC" => submenu(open_seq_smooth);
    LEVEL_3 => "A scatti" => action(seq_smooth);
    LEVEL_3 => "Morbidi" => action(seq_smooth);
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
    /// The audio block is ours from now on.
    AUDIO_ON = 0;
    /// The mixer's sample rate: 48000, or 44100 as Menu, System says.
    HERTZ = 48_000;
    /// Which one sounds; 0 = none.
    INSTRUMENT = 0;
    /// The last one that did, for SUB MIX held; kept with the sequencer's settings.
    LAST = 0;
    /// Set to start the protection again.
    REARM = 0;
    /// What the block says: per mille of its time, all and the instrument alone.
    LOAD = 0;
    LOAD_MAX = 0;
    OWN_LOAD = 0;
    LEVEL = 0;
    /// Cycles from a block to the next: the shortest seen, as a full processor
    /// makes the blocks late.
    PERIOD = 0;
    /// 2 when the blocks were timed once: before, nothing would protect the mixer.
    TIMED = 0;
    /// When an instrument was turned on, and what efx-loader was told.
    STARTED_AT = 0;
    RESET_MAX = 0;
    /// efx-loader's three words on the effect (0x105); what the block decided on it.
    EFFECT = 0;
    EFFECT_NEWS = 0;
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
    last_start: u32,
    effect_ran: u32,
    effect_changes: u32,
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
    let timed = TIMED.load(Relaxed) == 2;
    let sounds = unsafe {
        octo::synth(&mut audio.octo, timed && octo::on(), level)
            | grana::synth(&mut audio.grana, timed && grana::on(), level)
    };
    let middle = cycles();
    let stock: unsafe extern "C" fn() = unsafe { core::mem::transmute(STOCK_BLOCK as usize) };
    unsafe { stock() };
    let end = cycles();

    // The time from a block to the next, over 256 of them.
    audio.blocks += 1;
    if audio.blocks >= 256 {
        let period = start.wrapping_sub(audio.counted_from) / 256;
        let best = PERIOD.load(Relaxed);
        // The first count starts from nowhere.
        if TIMED.load(Relaxed) != 0 {
            if best == 0 || period < best {
                PERIOD.store(period, Relaxed);
            }
            TIMED.store(2, Relaxed);
        } else {
            TIMED.store(1, Relaxed);
        }
        audio.counted_from = start;
        audio.blocks = 0;
    }
    let gap = start.wrapping_sub(audio.last_start);
    audio.last_start = start;
    let period = PERIOD.load(Relaxed) / 100;
    if period < 1000 {
        return;
    }
    let share = |cycles: u32| cycles.min(20_000_000) * 10 / period;
    let load = share(end.wrapping_sub(start));
    // A block that came late: the ones before it lasted too long. (A longer
    // silence is the audio stopping.)
    let load = if gap > period * 150 && gap < period * 1000 { load.max(1000) } else { load };
    let own = share(middle.wrapping_sub(start));
    let words = EFFECT.load(Relaxed) as *mut u32;
    let mut block = guard::Block { load, own: if sounds { own.max(1) } else { 0 }, effect: false, paused: false, changed: false };
    if !words.is_null() {
        let [paused, ran, changes] = unsafe { words.cast::<[u32; 3]>().read_volatile() };
        block.paused = paused != 0;
        block.effect = ran != audio.effect_ran;
        block.changed = changes != audio.effect_changes;
        (audio.effect_ran, audio.effect_changes) = (ran, changes);
    }
    match audio.guard.step(block) {
        guard::Effect::Stop => {
            unsafe { words.write_volatile(1) };
            EFFECT_NEWS.store(STOPPED, Release);
        }
        guard::Effect::Return => EFFECT_NEWS.store(MAY_RETURN, Release),
        guard::Effect::AsItIs => {}
    }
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
    if INSTRUMENT.load(Relaxed) == GRANA || edit::active().and_then(grana_page).is_some() {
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
        seq::BANK.start();
        grana::find_clock();
    }
    find_effect();
    filter::read_settings();
    let mut keeper = grana::Keeper::NEW;
    let mut viewer = grana::Viewer::NEW;
    let mut sequencer = seq::screen::Viewer::NEW;
    let mut figures = octo::screen::Viewer::NEW;
    let mut waves = lfo::Viewer::NEW;
    let mut link = link::Link::NEW;
    let mut shown_at = 0u32;
    let mut was_out = false;
    let mut playing = false;
    // Steps since the instrument went out: it takes one to fade.
    let mut gone = u32::MAX;
    loop {
        // A file on its way: the pause is what the reading did not take.
        unsafe { task_delay(if keeper.hurry() { 4 } else { STEP_MS }) };
        // Ours again if the stock audio setup ran since.
        if AUDIO_ON.load(Relaxed) != 0 && unsafe { BLOCK_POINTER.read_volatile() } == STOCK_BLOCK {
            unsafe { BLOCK_POINTER.write_volatile(octo_block as *const () as usize as u32) };
        }

        let on = INSTRUMENT.load(Relaxed) != 0;
        if on {
            gone = 0;
            let started = STARTED_AT.load(Relaxed);
            // After the page's name.
            let news = EFFECT_NEWS.load(Acquire);
            if news == MAY_RETURN {
                tell_effects(0);
            }
            if news != 0 && (news == MAY_RETURN || now().wrapping_sub(started) > 1800) {
                EFFECT_NEWS.store(0, Relaxed);
                quiet(2500);
                tell_effects(if news == MAY_RETURN { 3 } else { 2 });
            }
        } else if gone < 5 {
            gone += 1;
            if gone == 5 {
                tell_effects(0);
            }
        }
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
            seq::BANK.step();
        }
        keeper.light();
        unsafe { link.step() };
        edit::long_step();
        edit::refresh();
        edit::blink();
        seq::work(&mut playing);
        let page = edit::active().and_then(grana_page);
        // Out, the meter's page has nothing to draw: it is there to measure.
        let page = page.filter(|&page| page != grana::SETUP || grana::on());
        let steps = edit::active().and_then(seq_page);
        let octo = edit::active().is_some_and(octo_page);
        let lfo = edit::active().and_then(lfo_page);
        if page.is_none() && steps.is_none() && lfo.is_none() && !octo {
            grana::nothing();
        }
        unsafe { sequencer.step(steps) };
        unsafe { waves.step(lfo) };
        unsafe { figures.step(octo, octo::sight(&raw const (*(AUDIO.as_ptr() as *const Audio)).octo)) };
        unsafe { viewer.step(page, grana::sight(&raw const (*(AUDIO.as_ptr() as *const Audio)).grana)) };
        let free = (now().wrapping_sub(QUIET_UNTIL.load(Relaxed)) as i32) >= 0;
        if grana::on() && edit::recorder() && free && grana::follow_take() {
            continue;
        }
        if edit::active().is_some_and(is_setup) && now().wrapping_sub(shown_at) >= 1000 && free {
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

fn meter_look(at: usize) {
    match at {
        6 => meter_turn(6),
        7 => dialog(b"AZZERA MASSIMO", TO_THE_RIGHT),
        _ => {}
    }
}

/// What a knob that does something wants: short, for GRANA's band.
const TO_THE_RIGHT: &[u8] = b"A DESTRA";

/// OCTO's pages have their numbers, GRANA's and the sequencer's start here.
const GRANA_PAGES: usize = 16;
const SEQ_PAGES: usize = 32;
/// The channels' filters have one.
const FILTER_PAGE: usize = 64;
/// The two LFOs', opened as a page of settings is.
const LFO_PAGE: usize = 72;

/// One of OCTO's with a picture: not the meter's.
fn octo_page(page: usize) -> bool {
    page < octo::SETUP
}

/// The page of GRANA's, if it is one.
fn grana_page(page: usize) -> Option<usize> {
    page.checked_sub(GRANA_PAGES).filter(|&page| page < SEQ_PAGES - GRANA_PAGES)
}

fn seq_page(page: usize) -> Option<usize> {
    page.checked_sub(SEQ_PAGES).filter(|&page| page < FILTER_PAGE - SEQ_PAGES)
}

fn lfo_page(page: usize) -> Option<usize> {
    page.checked_sub(LFO_PAGE).filter(|&n| n < 2)
}

/// Somebody here may want the encoders.
fn somebody() -> bool {
    INSTRUMENT.load(Relaxed) != 0 || seq::open() || filter::on()
}

fn is_setup(page: usize) -> bool {
    page == octo::SETUP || page == GRANA_PAGES + grana::SETUP
}

/// The page of a mixer button: the sequencer's if it is open, or else the filters'
/// or for the instrument that is on.
fn page_of_mode(mode: u32) -> Option<usize> {
    if seq::open() {
        return seq::page_of_mode(mode).map(|page| SEQ_PAGES + page);
    }
    if mode == filter::MODE {
        return filter::on().then_some(FILTER_PAGE);
    }
    match INSTRUMENT.load(Relaxed) {
        OCTO => octo::page_of_mode(mode),
        GRANA => grana::page_of_mode(mode).map(|page| GRANA_PAGES + page),
        _ => None,
    }
}

/// How the page's rings are drawn: from the left, or from the middle.
fn page_pattern(page: usize) -> u32 {
    u32::from(page == FILTER_PAGE)
}

fn page_row(page: usize, encoder: u32) -> u32 {
    if let Some(n) = lfo_page(page) {
        return lfo::row(n, encoder);
    }
    if page == FILTER_PAGE {
        return filter::row(encoder);
    }
    if let Some(page) = seq_page(page) {
        return seq::page_row(page, encoder);
    }
    match grana_page(page) {
        Some(page) => grana::page_row(page, encoder),
        None => octo::page_row(page, encoder),
    }
}

fn page_turn(page: usize, encoder: u32, delta: i32) {
    if let Some(n) = lfo_page(page) {
        let to = lfo::turn(n, encoder, delta);
        if to != n {
            edit::show_lfo(to);
        }
        return;
    }
    if page == FILTER_PAGE {
        return filter::turn(encoder, delta);
    }
    if let Some(page) = seq_page(page) {
        return seq::page_turn(page, encoder, delta);
    }
    match grana_page(page) {
        Some(page) => grana::page_turn(page, encoder, delta),
        None => octo::page_turn(page, encoder, delta),
    }
}

/// What encoder `encoder` does and where it is, without moving it.
/// On the filters' page the button is the filter's, and at once.
fn page_look(page: usize, encoder: u32) {
    if page == FILTER_PAGE {
        return filter::mute_button(encoder);
    }
    if let Some(n) = lfo_page(page) {
        return lfo::look(n, encoder);
    }
    quiet(1500);
    if let Some(page) = seq_page(page) {
        return seq::page_look(page, encoder);
    }
    match grana_page(page) {
        Some(page) => grana::page_look(page, encoder),
        None => octo::page_look(page, encoder),
    }
}

/// How long a mute button is held on a page: long enough to read a value without
/// muting anything, or less where it always does something.
fn page_hold_ms(page: usize) -> u32 {
    if seq_page(page).is_some() { seq::HELD_MS } else { 1000 }
}

/// The mute button over an encoder was held.
fn page_hold(page: usize, encoder: u32) {
    if let Some(page) = seq_page(page) {
        seq::page_state(page, encoder, true);
    } else if let Some(page) = grana_page(page) {
        grana::page_hold(page, encoder);
    }
}

/// It was let go before.
fn page_tap(page: usize, encoder: u32) {
    if let Some(page) = seq_page(page) {
        seq::page_state(page, encoder, false);
    }
}

/// The mutes' lamps that are lit on a page, a bit each.
fn page_mutes(page: usize) -> u32 {
    if page == FILTER_PAGE {
        return filter::lamps();
    }
    match seq_page(page) {
        Some(page) => seq::page_mutes(page),
        None => grana_page(page).map_or(0, grana::page_mutes),
    }
}

fn show_page(page: usize, arrived: bool) {
    if page == FILTER_PAGE {
        return filter::show_switch();
    }
    if let Some(n) = lfo_page(page) {
        return lfo::show_page(n);
    }
    if let Some(page) = seq_page(page) {
        return seq::show_page(page);
    }
    match grana_page(page) {
        Some(page) => grana::show_page(page, arrived),
        None => octo::show_page(page, arrived),
    }
}

/// `again`: the button of the page already open.
fn turn_page(mode: u32, again: bool) {
    if seq::open() {
        seq::turn_page(mode, again);
    } else if grana::on() && mode != filter::MODE {
        grana::turn_page(mode, again);
    }
}

// ---------------------------------------------------------------- menu

const NOTICE_DONE: u32 = 0x0f;

/// One at a time: the other one goes out.
fn start(which: u32) {
    EFFECT_NEWS.store(0, Relaxed);
    STARTED_AT.store(now().max(1), Relaxed);
    octo::keys::release_all();
    grana::keys::release_all();
    if which != GRANA {
        grana::stop_takes();
    }
    REARM.store(1, Release);
    AUDIO_ON.store(1, Release);
    INSTRUMENT.store(which, Release);
    if LAST.swap(which, Relaxed) != which {
        seq::BANK.mark();
    }
}

fn last_used() -> u32 {
    if LAST.load(Relaxed) == GRANA { GRANA } else { OCTO }
}

/// `EFFECT_NEWS`.
const STOPPED: u32 = 1;
const MAY_RETURN: u32 = 2;

/// efx-loader (0x105): 0 there is room for the effect again, 2 say that it
/// stopped, 3 that it is back.
fn tell_effects(what: u32) {
    unsafe { mixer_apply_channel_parameter(text::DIALOG_MAGIC, 0x105, 0, 0, what) };
}

fn find_effect() {
    let mut at = 0u32;
    unsafe { mixer_apply_channel_parameter(text::DIALOG_MAGIC, 0x105, 0, &raw mut at as i32, 1) };
    EFFECT.store(unsafe { (&raw const at).read_volatile() }, Release);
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
    AUDIO_ON.store(1, Release);
    RESET_MAX.store(1, Relaxed);
    unsafe { edit::leave_menu(Some(page)) };
    0
}

unsafe extern "C" fn open_octo() -> u32 {
    ensure_task();
    unsafe { menu_open_marked(u32::from(octo::on())) }
}
unsafe extern "C" fn octo_off() -> u32 {
    unsafe { turn_off(OCTO) }
}
unsafe extern "C" fn octo_on() -> u32 {
    unsafe { turn_on(OCTO) }
}
unsafe extern "C" fn octo_meter() -> u32 {
    unsafe { setup(octo::SETUP) }
}
unsafe extern "C" fn open_grana() -> u32 {
    ensure_task();
    unsafe { menu_open_marked(u32::from(grana::on())) }
}
unsafe extern "C" fn grana_off() -> u32 {
    unsafe { turn_off(GRANA) }
}
unsafe extern "C" fn grana_on() -> u32 {
    unsafe { turn_on(GRANA) }
}
unsafe extern "C" fn grana_meter() -> u32 {
    unsafe { setup(GRANA_PAGES + grana::SETUP) }
}

unsafe extern "C" fn seq_open() -> u32 {
    ensure_task();
    unsafe { edit::leave_menu(None) };
    edit::open_sequencer();
    0
}

unsafe extern "C" fn open_seq() -> u32 {
    // Its settings are read from the card with the task.
    ensure_task();
    unsafe { menu_open_inside() }
}

unsafe extern "C" fn open_settings() -> u32 {
    unsafe { menu_open_inside() }
}

/// The settings that are lists: how each opens, and what the chosen row does.
macro_rules! settings {
    ($($open:ident($row:expr), $pick:ident($set:expr);)+) => {$(
        unsafe extern "C" fn $open() -> u32 {
            unsafe { menu_open_marked($row) }
        }
        unsafe extern "C" fn $pick() -> u32 {
            let set: fn(u32) = $set;
            set(unsafe { menu_chosen_row() });
            // With its switch on MASTER the SUB OUT plays a copy of the master.
            if grana::wants_sub_mix() && stringify!($pick) == "grana_outputs" {
                unsafe { edit::leave_menu(None) };
                dialog(b"SUB OUT", b"METTI SUB-MIX");
            } else {
                unsafe { gui_notification_show(NOTICE_DONE) };
            }
            0
        }
    )+};
}

settings! {
    open_octo_hold(u32::from(octo::keys::hold())), octo_hold(|row| octo::set_setting(0, row));
    open_octo_channel(octo::keys::channel()), octo_channel(|row| octo::set_setting(1, row));
    open_grana_hold(u32::from(grana::keys::hold())), grana_hold(|row| grana::set_setting(0, row));
    open_grana_channel(grana::keys::channel()), grana_channel(|row| grana::set_setting(1, row));
    open_grana_outputs(grana::outputs()), grana_outputs(|row| grana::set_setting(2, row));
    open_seq_tempo(seq::option(seq::OWN_TEMPO_AT)), seq_tempo(|row| seq::choose(seq::OWN_TEMPO_AT, row));
    open_seq_tap(seq::option(seq::TAP_AT)), seq_tap(|row| seq::choose(seq::TAP_AT, row));
    open_filter(filter::ring()), filter_ring(|row| filter::choose_ring(row));
    open_travel(filter::travel()), filter_travel(|row| filter::choose_travel(row));
    open_seq_delay(seq::delay_row()), seq_delay(|row| seq::choose_delay(row));
    open_seq_chase(seq::option(seq::CHASE_AT)), seq_chase(|row| seq::choose(seq::CHASE_AT, row));
    open_seq_output(seq::option(seq::OUTPUT_AT)), seq_output(|row| seq::choose(seq::OUTPUT_AT, row));
    open_seq_mixer(seq::option(seq::MIXER_AT)), seq_mixer(|row| seq::choose(seq::MIXER_AT, row));
    open_seq_channel(seq::option(seq::CHANNEL_AT)), seq_channel(|row| seq::choose(seq::CHANNEL_AT, row));
    open_seq_clock(seq::option(seq::FOLLOW_AT)), seq_clock(|row| seq::choose(seq::FOLLOW_AT, row));
    open_seq_send(seq::option(seq::SEND_AT)), seq_send(|row| seq::choose(seq::SEND_AT, row));
    open_seq_whole(seq::option(seq::WHOLE_AT)), seq_whole(|row| seq::choose(seq::WHOLE_AT, row));
    open_seq_smooth(seq::option(seq::SMOOTH_AT)), seq_smooth(|row| seq::choose(seq::SMOOTH_AT, row));
    open_grana_pads(grana::pads_play()), grana_pads(|row| grana::set_setting(3, row));
}
