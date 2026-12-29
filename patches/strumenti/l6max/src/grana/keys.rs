//! Notes, pedal and controls of GRANA.
//!
//! HOLD on: the notes stay until new ones are pressed, and without any middle C
//! sounds by itself. HOLD off: four notes, as long as their keys (and the
//! pedal, CC 64) are held.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::{edit, midi};
use super::engine::{self, Key, VOICES};
use super::{BANK, LAYERS, set_muted, set_value};

pub use midi::ALL;

const CENTRE: u32 = 0x2000;
const MIDDLE_C: u32 = 60;

macro_rules! cells {
    ($($name:ident = $value:expr;)*) => {$(
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    HOLD = 1;
    CHANNEL = 8;
    PEDAL = 0;
    BEND = CENTRE;
    TURN = 0;
}

/// A voice's key: note, velocity << 8, DOWN, OPEN; and when it was pressed.
#[unsafe(link_section = ".data.octo")]
static KEY: [AtomicU32; VOICES] = [const { AtomicU32::new(0) }; VOICES];
#[unsafe(link_section = ".data.octo")]
static PRESSED: [AtomicU32; VOICES] = [const { AtomicU32::new(0) }; VOICES];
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

/// The four voices for the interrupt.
pub fn voices() -> [Key; VOICES] {
    let mut out = [Key { gate: false, count: 0, note: 0.0, velocity: 0.0 }; VOICES];
    for (out, (key, pressed)) in out.iter_mut().zip(KEY.iter().zip(&PRESSED)) {
        let key = key.load(Acquire);
        *out = Key {
            gate: key & OPEN != 0,
            count: pressed.load(Relaxed),
            note: (key & 0x7f) as f32 - MIDDLE_C as f32,
            velocity: 0.35 + 0.65 / 127.0 * (key >> 8 & 0x7f) as f32,
        };
    }
    if hold() && !out.iter().any(|k| k.gate) {
        // A note nobody pressed: always the same count, so it never restarts.
        out[0] = Key { gate: true, count: u32::MAX, note: 0.0, velocity: 0.85 };
    }
    out
}

fn press(note: u32, velocity: u32) {
    let turn = TURN.fetch_add(1, Relaxed).wrapping_add(1) & 0x0fff_ffff;
    if hold() && !KEY.iter().any(|k| k.load(Relaxed) & DOWN != 0) {
        // A new chord in place of the one that stayed.
        for key in &KEY {
            key.store(0, Relaxed);
        }
    }
    // The same note again, then the closed voices, then those let go, the
    // oldest first.
    let class = |key: u32| {
        if key & OPEN != 0 && key & 0x7f == note {
            0
        } else if key & OPEN == 0 {
            1
        } else if key & DOWN == 0 {
            2
        } else {
            3
        }
    };
    let best = KEY
        .iter()
        .zip(&PRESSED)
        .min_by_key(|(key, pressed)| class(key.load(Relaxed)) << 28 | pressed.load(Relaxed) & 0x0fff_ffff);
    if let Some((key, pressed)) = best {
        pressed.store(turn, Relaxed);
        key.store(note | velocity << 8 | DOWN | OPEN, Release);
    }
}

fn release(note: u32) {
    let stays = hold() || PEDAL.load(Relaxed) != 0;
    for key in &KEY {
        let was = key.load(Relaxed);
        if was & DOWN != 0 && was & 0x7f == note {
            key.store(if stays { was & !DOWN } else { was & !(DOWN | OPEN) }, Relaxed);
        }
    }
}

fn pedal(on: bool) {
    PEDAL.store(u32::from(on), Relaxed);
    if !on && !hold() {
        for key in &KEY {
            let was = key.load(Relaxed);
            if was & DOWN == 0 {
                key.store(was & !OPEN, Relaxed);
            }
        }
    }
}

/// Which parameter a control moves: the numbers of the FM-1's GRANA where it
/// has the same one.
fn control(cc: u32) -> Option<usize> {
    use engine::*;
    Some(match cc as usize {
        20 => POSITION,
        21 => AREA,
        22 => SCAN,
        23 => DIRECTION,
        24 => SIZE,
        25 => DENSITY,
        26 => SPRAY,
        27 => PITCH,
        28 => WINDOW,
        29 => REVERSE,
        30 => ATTACK,
        31 => RELEASE,
        32 => SPREAD,
        34 => RESTART,
        48 => TEMPO,
        57 => CUTOFF,
        58 => PEAK,
        78 => JITTER,
        79 => LEAP,
        n @ 82..=89 => LFO + n - 82,
        n @ 110..=114 => ENGINE + n - 110,
        // The layers: volume, pitch, pan, start, area.
        n @ 74..=77 => VOLUMES + n - 74,
        n @ 102..=105 => PITCHES + n - 102,
        n @ 106..=109 => PANS + n - 106,
        n @ 36..=39 => STARTS + n - 36,
        n @ 40..=43 => AREAS + n - 40,
        _ => return None,
    })
}

/// A note of the sequencer's, whatever the MIDI channel; force 0 lets it go.
pub fn play(note: u32, velocity: u32) {
    if velocity == 0 { release(note) } else { press(note, velocity) }
}

/// A control of the sequencer's: the usual numbers of a synth's filter and
/// envelope, or GRANA's own.
pub fn turn(cc: u32, v: u32) {
    let cc = match cc {
        74 => 57,
        71 => 58,
        73 => 30,
        72 => 31,
        _ => cc,
    };
    if move_control(cc, v) {
        edit::stale();
    }
}

/// A control moved; false if it is none of GRANA's.
fn move_control(a: u32, b: u32) -> bool {
    match a {
        53 => super::freeze_all(b >= 64),
        54 => super::take(super::chosen(), b >= 64),
        90..=93 => set_muted((a - 90) as usize % LAYERS, b < 64),
        _ => {
            let Some(index) = control(a) else { return false };
            set_value(index, (b * u32::from(engine::TOP[index]) + 63) / 127);
        }
    }
    true
}

/// One complete channel message. True if it was for GRANA alone.
pub fn message(status: u32, a: u32, b: u32) -> bool {
    let Some(exact) = midi::ours(channel(), status) else { return false };
    match status & 0xf0 {
        0x90 if b != 0 => press(a, b),
        0x80 | 0x90 => release(a),
        0xe0 => BEND.store(a | b << 7, Relaxed),
        0xb0 if a == 64 => pedal(b >= 64),
        0xb0 if a == 120 || a == 123 => {
            release_all();
            return false;
        }
        0xb0 if exact && a == 0 => BANK.bank_select(b),
        0xc0 if exact => BANK.program_change(a),
        // The other controls only on a channel of its own: with "all" they
        // may well be the mixer's.
        0xb0 if exact => {
            if !move_control(a, b) {
                return false;
            }
            edit::stale();
        }
        _ => return false,
    }
    true
}
