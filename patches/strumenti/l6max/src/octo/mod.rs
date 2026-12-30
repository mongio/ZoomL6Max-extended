//! OCTO: four light voices, their pages and settings. `../payload.rs` puts them
//! in channel 8 of the mixer.
//!
//! Four mixer buttons, from SUB MIX up, are OCTO's: SUB MIX the voices, EFX
//! tone and filter, AUX 2 time and space, AUX 1 the presets.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::presets::{self, Bank, COUNT, State};
use super::text::{self, Text, dialog};
use super::wire::Block;
use super::{INSTRUMENT, UPPER, guard, linea, math, megahertz, paper, quiet};
use crate::rust::prelude::*;

#[path = "engine.rs"]
mod engine;
#[path = "factory.rs"]
mod factory;
#[path = "keys.rs"]
pub mod keys;
#[path = "screen.rs"]
pub mod screen;
#[path = "view.rs"]
mod view;

use engine::{Engine, FRAMES, LINE, Parameters, Sight, VOICES};
use factory::FACTORY;

const DELAY_BYTES: usize = 4 * LINE;

/// The delay's memory: 0 to be cleaned, 1 clean, 2 in use.
#[unsafe(link_section = ".data.octo")]
static DELAY: AtomicU32 = AtomicU32::new(0);

pub fn on() -> bool {
    INSTRUMENT.load(Acquire) == super::OCTO
}

/// Tenths of a semitone.
#[unsafe(link_section = ".data.octo")]
static NOTES: [AtomicU32; VOICES] =
    [AtomicU32::new(380), AtomicU32::new(451), AtomicU32::new(500), AtomicU32::new(572)];

// The sound: 0-100 each, in the order they are stored (never to change).
pub const LEVELS: usize = 0;
pub const SOUNDS: usize = 20;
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

/// For the editor: the sound in its stored order, then the notes.
pub fn set(index: usize, to: u32) {
    match index.checked_sub(SOUNDS) {
        Some(n) => set_note(n, to),
        None => set_value(index, to),
    }
}

pub fn report(out: &mut Block) {
    (0..SOUNDS).for_each(|i| out.byte(value(i)));
    (0..VOICES).for_each(|n| out.half(note(n)));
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
        rate: super::hertz() as f32,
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

/// Owned by the audio interrupt; all zeros is the starting state.
#[repr(C)]
pub struct Audio {
    engine: Engine,
    out: [[f32; FRAMES]; 2],
    /// 0 = the stock input, 1 = OCTO.
    mix: f32,
}

/// A block over the words of channel 8. False when OCTO is out of it.
pub unsafe fn synth(audio: &mut Audio, on: bool, level: u32) -> bool {
    let on = on && level < guard::OFF;
    if !on && audio.mix == 0.0 {
        return false;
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
    let [left, right] = &mut audio.out;
    audio.engine.render(&parameters(level), lines, left, right);
    let to = super::fade(audio.mix, on, level);
    unsafe { super::lay(&[(super::LANES[2], &audio.out[0]), (super::LANES[3], &audio.out[1])], audio.mix, to) };
    audio.mix = to;
    true
}

/// For the display.
pub fn sight(audio: *const Audio) -> Sight {
    Sight(unsafe { &raw const (*audio).engine })
}

/// From the task, every 20 ms: nothing reads the delay's memory while it is 0.
pub unsafe fn step() {
    if DELAY.load(Acquire) == 0 {
        unsafe { core::ptr::write_bytes(UPPER as *mut u8, 0, DELAY_BYTES) };
        let _ = DELAY.compare_exchange(0, 1, AcqRel, Acquire);
    }
}

// ---------------------------------------------------------------- pages

const VOICES_PAGE: usize = 0;
const SOUND_PAGE: usize = 1;
const REST_PAGE: usize = 2;
pub const PRESETS_PAGE: usize = 3;
pub const SETUP: usize = 4;

/// The page of a mixer button, if it is OCTO's (`mixer_parameter_mode`).
pub fn page_of_mode(mode: u32) -> Option<usize> {
    match mode {
        7 => Some(VOICES_PAGE), // SUB MIX
        6 => Some(SOUND_PAGE),  // EFX
        5 => Some(REST_PAGE),   // AUX 2
        4 => Some(PRESETS_PAGE), // AUX 1
        // LEVEL, PAN and the EQ stay the mixer's.
        _ => None,
    }
}

pub fn page_name(page: usize) -> &'static [u8] {
    match page {
        VOICES_PAGE => b"VOCI",
        SOUND_PAGE => b"TIMBRO",
        REST_PAGE => b"TEMPO SPAZIO",
        PRESETS_PAGE => b"PRESET",
        _ => b"HOLD MIDI CPU",
    }
}

pub fn page_row(page: usize, encoder: u32) -> u32 {
    let at = encoder as usize;
    match (page, at) {
        (VOICES_PAGE, 0..=3) => text::row(value(LEVELS + at), 100),
        (VOICES_PAGE, _) => text::row(note(at - 4).saturating_sub(NOTE_LOW), NOTE_HIGH - NOTE_LOW),
        (SOUND_PAGE | REST_PAGE, _) => {
            placed(at + if page == REST_PAGE { 8 } else { 0 }).map_or(0, |i| text::row(value(i), last(i)))
        }
        (PRESETS_PAGE, 7) => text::row(u32::from(keys::hold()), 1),
        (PRESETS_PAGE, _) => BANK.ring(encoder),
        (_, 0) => text::row(u32::from(keys::hold()), 1),
        (_, 1) => text::row(keys::channel(), keys::ALL),
        _ => 0,
    }
}

/// The nearest one to voice `n`'s.
fn note_name(n: usize) -> Text {
    const LETTERS: [&[u8]; 12] =
        [b"DO", b"DO#", b"RE", b"RE#", b"MI", b"FA", b"FA#", b"SOL", b"SOL#", b"LA", b"LA#", b"SI"];
    let whole = (note(n) + 5) / 10;
    let name = LETTERS.get((whole % 12) as usize).copied().unwrap_or(b"");
    Text::new().put(name).number(whole / 12 - 1)
}

fn show_note(n: usize) {
    let note = note(n) as i32;
    let cents = (note - (note + 5) / 10 * 10) * 10;
    let value = note_name(n);
    let value = match cents {
        0 => value,
        c => value.put(if c < 0 { b" -" } else { b" +" }).number(c.unsigned_abs()),
    };
    dialog(Text::new().put(b"INTONA ").number(n as u32 + 1).get(), value.get());
}

/// A value the editor moved, in the order of `set`.
pub fn show(index: usize) {
    match index.checked_sub(SOUNDS) {
        Some(n) => show_note(n),
        None => show_value(index),
    }
}

fn show_value(index: usize) {
    let v = value(index);
    let name = SOUND_NAMES.get(index).copied().unwrap_or(b" ");
    if index == SOURCE {
        return dialog(name, SOURCES.get(v as usize).copied().unwrap_or(b" "));
    }
    dialog(name, Text::new().number(v).put(b" %").get());
}

pub fn page_turn(page: usize, encoder: u32, delta: i32) {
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
        (PRESETS_PAGE, 7) => return turn_hold(delta > 0),
        (PRESETS_PAGE, _) => return BANK.turn(encoder, delta),
        _ => return super::meter_turn(at),
    };
    let to = if index == SOURCE {
        text::choose(value(index), delta, 3)
    } else {
        text::slide(value(index), delta.saturating_mul(2), 100)
    };
    set_value(index, to);
    show_value(index);
}

pub fn page_look(page: usize, encoder: u32) {
    let at = encoder as usize;
    match (page, at) {
        (VOICES_PAGE, 0..=3) => show_value(LEVELS + at),
        (VOICES_PAGE, _) => show_note(at - 4),
        (SOUND_PAGE, _) => placed(at).into_iter().for_each(show_value),
        (REST_PAGE, _) => placed(at + 8).into_iter().for_each(show_value),
        (PRESETS_PAGE, 7) => show_hold(keys::hold()),
        (PRESETS_PAGE, _) => BANK.tell(encoder),
        _ => super::meter_look(at),
    }
}

/// On AUX 1 with the presets: it is for playing.
fn turn_hold(on: bool) {
    set_setting(0, u32::from(on));
    show_hold(on);
}

pub fn show_hold(on: bool) {
    dialog(b"HOLD", if on { b"ACCESO" } else { b"SPENTO" });
}

/// From the menu: HOLD, MIDI channel.
pub fn set_setting(which: u32, row: u32) {
    match which {
        0 => keys::set_hold(row != 0),
        _ => keys::set_channel(row.min(keys::ALL)),
    }
    BANK.mark();
}

/// What the page is, as it opens.
/// `arrived`: the encoders were somebody else's until now.
pub fn show_page(page: usize, arrived: bool) {
    if page == PRESETS_PAGE && !arrived {
        BANK.show();
    } else {
        dialog(if arrived { b"EDIT OCTO" } else { b"OCTO" }, page_name(page));
    }
}

// ---------------------------------------------------------------- presets

/// Name 2 words, sound 5, notes 2, 1 used.
const WORDS: usize = 10;
#[unsafe(link_section = ".data.octo")]
static TABLE: [AtomicU32; COUNT * WORDS] = [const { AtomicU32::new(0) }; COUNT * WORDS];

#[unsafe(link_section = ".data.octo")]
pub static BANK: Bank = Bank {
    table: &TABLE,
    words: WORDS,
    name_words: 2,
    magic: u32::from_le_bytes(*b"OCTO"),
    stem: b"OCTO",
    nouns: [b"PRESET ", b" SUONI", b"1 SUONO"],
    take: |words| pack(words, value, note),
    give,
    busy: || false,
    settings: || [u32::from(keys::hold()), keys::channel(), 0, 0],
    set: |[hold, channel, ..]| {
        keys::set_hold(hold != 0);
        keys::set_channel(channel.min(keys::ALL));
    },
    fill,
    state: State::NEW,
};

fn pack(words: &mut [u32], sound: impl Fn(usize) -> u32, notes: impl Fn(usize) -> u32) {
    let (sounds, tunes) = words.split_at_mut(words.len().min(SOUNDS / 4));
    for (n, to) in sounds.iter_mut().enumerate() {
        *to = (0..4).fold(0, |w, i| w | (sound(4 * n + i) & 0xff) << (8 * i));
    }
    for (n, to) in tunes.iter_mut().enumerate() {
        *to = notes(2 * n) & 0xffff | notes(2 * n + 1) << 16;
    }
}

fn give(words: &[u32]) {
    let word = |n: usize| words.get(n).copied().unwrap_or(0);
    for i in 0..SOUNDS {
        set_value(i, word(i / 4) >> (8 * (i % 4)) & 0xff);
    }
    // A key held down keeps its note.
    for i in (0..VOICES).filter(|&i| !keys::held(i)) {
        set_note(i, word(SOUNDS / 4 + i / 2) >> (16 * (i % 2)) & 0xffff);
    }
}

/// The factory's presets, and the one sound the test versions kept inside.
fn fill(bank: &Bank) -> usize {
    for (n, (name, sound, notes)) in FACTORY.iter().enumerate() {
        bank.make(n, name, |words| pack(words, |i| sound[i % SOUNDS].into(), |i| notes[i % VOICES].into()));
    }
    let Some((sound, notes)) = super::old_sound() else { return 0 };
    bank.make(FACTORY.len(), b"SALVATO", |words| pack(words, |i| sound[i % SOUNDS], |i| notes[i % VOICES]));
    FACTORY.len()
}
