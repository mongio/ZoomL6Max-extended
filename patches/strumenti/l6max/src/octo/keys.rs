//! Keys, pedal and controls from MIDI IN (TRS) and from USB.
//!
//! HOLD on: the four voices always sound, a key moves the tuning of the one
//! touched longest ago. HOLD off: a key opens a voice, letting it go closes it
//! (after the pedal, CC 64).
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::{edit, midi};
use super::{BANK, LEVELS, NOTE_HIGH, NOTE_LOW, VOICES, last, placed, set_note, set_value, value};

pub use midi::ALL;
const CENTRE: u32 = 0x2000;
/// First CC of the voices' levels, tunings, and of the sixteen of the sound.
const CC_LEVELS: u32 = 20;
const CC_NOTES: u32 = 24;
const CC_SOUND: u32 = 102;
const CC_PEDAL: u32 = 64;

#[unsafe(link_section = ".data.octo")]
static HOLD: AtomicU32 = AtomicU32::new(1);
#[unsafe(link_section = ".data.octo")]
static CHANNEL: AtomicU32 = AtomicU32::new(8);
#[unsafe(link_section = ".data.octo")]
static PEDAL: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static BEND: AtomicU32 = AtomicU32::new(CENTRE);
/// A voice's key: note, velocity << 8, DOWN, OPEN; and when it was touched.
#[unsafe(link_section = ".data.octo")]
static KEY: [AtomicU32; VOICES] = [const { AtomicU32::new(0) }; VOICES];
#[unsafe(link_section = ".data.octo")]
static TOUCHED: [AtomicU32; VOICES] = [const { AtomicU32::new(0) }; VOICES];
#[unsafe(link_section = ".data.octo")]
static TURN: AtomicU32 = AtomicU32::new(0);
const DOWN: u32 = 1 << 16;
const OPEN: u32 = 1 << 17;

pub fn hold() -> bool {
    HOLD.load(Relaxed) != 0
}

pub fn set_hold(on: bool) {
    if hold() != on {
        HOLD.store(u32::from(on), Relaxed);
        release_all();
    }
}

pub fn channel() -> u32 {
    CHANNEL.load(Relaxed)
}

pub fn set_channel(channel: u32) {
    if CHANNEL.swap(channel, Relaxed) != channel {
        release_all();
    }
}

pub fn release_all() {
    PEDAL.store(0, Relaxed);
    BEND.store(CENTRE, Relaxed);
    for key in &KEY {
        key.store(0, Relaxed);
    }
}

/// Semitones, two each way.
pub fn bend() -> f32 {
    (BEND.load(Relaxed) as f32 - CENTRE as f32) * (2.0 / CENTRE as f32)
}

/// How open voice `n` is.
pub fn gate(n: usize) -> f32 {
    if hold() {
        return 1.0;
    }
    let key = KEY.get(n).map_or(0, |k| k.load(Relaxed));
    if key & OPEN == 0 {
        0.0
    } else {
        0.35 + 0.65 / 127.0 * (key >> 8 & 0x7f) as f32
    }
}

/// Voice `n` is playing a key.
pub fn held(n: usize) -> bool {
    !hold() && KEY.get(n).is_some_and(|k| k.load(Relaxed) & OPEN != 0)
}

fn press(note: u32, velocity: u32) {
    // Voices turned down to zero do not take keys.
    let mut best = None;
    let mut score = u32::MAX;
    let turn = TURN.fetch_add(1, Relaxed) + 1;
    for (n, (key, touched)) in KEY.iter().zip(TOUCHED.iter()).enumerate() {
        if value(LEVELS + n) == 0 {
            continue;
        }
        let key = key.load(Relaxed);
        // The same note again, then the closed ones, then those let go, the
        // oldest first.
        let class = if key & (DOWN | OPEN) != 0 && key & 0x7f == note {
            0
        } else if key & OPEN == 0 {
            1
        } else if key & DOWN == 0 {
            2
        } else {
            3
        };
        let age = touched.load(Relaxed) & 0x0fff_ffff;
        if class << 28 | age < score {
            score = class << 28 | age;
            best = Some(n);
        }
    }
    let Some(n) = best else { return };
    // Out of the range: the nearest octave inside.
    let mut tenths = note * 10;
    while tenths < NOTE_LOW {
        tenths += 120;
    }
    while tenths > NOTE_HIGH {
        tenths -= 120;
    }
    set_note(n, tenths);
    if let (Some(key), Some(touched)) = (KEY.get(n), TOUCHED.get(n)) {
        key.store(note | velocity << 8 | DOWN | OPEN, Relaxed);
        touched.store(turn, Relaxed);
    }
}

fn release(note: u32) {
    let pedal = PEDAL.load(Relaxed) != 0;
    for key in &KEY {
        let was = key.load(Relaxed);
        if was & DOWN != 0 && was & 0x7f == note {
            key.store(if pedal { was & !DOWN } else { was & !(DOWN | OPEN) }, Relaxed);
        }
    }
}

fn pedal(on: bool) {
    PEDAL.store(u32::from(on), Relaxed);
    if !on {
        for key in &KEY {
            let was = key.load(Relaxed);
            if was & DOWN == 0 {
                key.store(was & !OPEN, Relaxed);
            }
        }
    }
}

/// A note of the sequencer's, whatever the MIDI channel; force 0 lets it go.
pub fn play(note: u32, velocity: u32) {
    if velocity == 0 { release(note) } else { press(note, velocity) }
}

/// A control of the sequencer's: the usual numbers of a synth's filter and
/// envelope, or OCTO's own.
pub fn turn(cc: u32, v: u32) {
    let cc = match cc {
        74 => CC_SOUND + 4,
        71 => CC_SOUND + 5,
        73 => CC_SOUND + 8,
        72 => CC_SOUND + 9,
        _ => cc,
    };
    if control(cc, v) {
        edit::stale();
    }
}

/// A control moved; false if it is none of OCTO's.
fn control(a: u32, b: u32) -> bool {
    if (CC_LEVELS..CC_LEVELS + VOICES as u32).contains(&a) {
        set_value(LEVELS + (a - CC_LEVELS) as usize, (b * 100 + 63) / 127);
    } else if (CC_NOTES..CC_NOTES + VOICES as u32).contains(&a) {
        set_note((a - CC_NOTES) as usize, NOTE_LOW + (b * (NOTE_HIGH - NOTE_LOW) + 63) / 127);
    } else if let Some(index) = a.checked_sub(CC_SOUND).and_then(|at| placed(at as usize)) {
        set_value(index, (b * last(index) + 63) / 127);
    } else {
        return false;
    }
    true
}

/// One complete channel message. True if it was for OCTO alone.
pub fn message(status: u32, a: u32, b: u32) -> bool {
    let Some(exact) = midi::ours(channel(), status) else { return false };
    match status & 0xf0 {
        0x90 if b != 0 => press(a, b),
        0x80 | 0x90 => release(a),
        0xe0 => BEND.store(a | b << 7, Relaxed),
        0xb0 if a == CC_PEDAL => pedal(b >= 64),
        0xb0 if a == 120 || a == 123 => {
            release_all();
            return false;
        }
        0xb0 if exact && a == 0 => BANK.bank_select(b),
        0xc0 if exact => BANK.program_change(a),
        // The other controls only on a channel of its own: with "all" they
        // may well be the mixer's.
        0xb0 if exact => {
            if !control(a, b) {
                return false;
            }
            edit::stale();
        }
        _ => return false,
    }
    true
}
