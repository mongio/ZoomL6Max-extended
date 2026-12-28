//! The sequencer's time: which step sounds, which notes go on and off, from
//! ticks of 1/96 of a quarter. Nothing of the firmware is here: the host tests
//! use it as it is.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::chords::{Key, NOTES, Voicing};

pub const STEPS: usize = 64;
/// Ticks between two MIDI clocks.
pub const CLOCK: u32 = 4;

/// A step's length: its name and its ticks. The order is stored.
pub const DIVISIONS: [(&[u8], u32); 9] = [
    (b"1/1", 384),
    (b"1/2", 192),
    (b"1/4", 96),
    (b"1/4 T", 64),
    (b"1/8", 48),
    (b"1/8 T", 32),
    (b"1/16", 24),
    (b"1/16 T", 16),
    (b"1/32", 12),
];

pub const PLAYS: u32 = 0;
pub const MUTED: u32 = 1;
pub const SKIPPED: u32 = 2;

/// A step in the sixteen bits it is stored in: note, chord << 7, state << 13.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    pub note: u32,
    pub chord: u32,
    pub state: u32,
}

impl Step {
    pub const fn unpack(bits: u32) -> Self {
        Self { note: bits & 0x7f, chord: bits >> 7 & 0x3f, state: bits >> 13 & 3 }
    }
    pub const fn pack(self) -> u32 {
        self.note & 0x7f | (self.chord & 0x3f) << 7 | (self.state & 3) << 13
    }
}

/// What the whole pattern has in common.
#[derive(Clone, Copy)]
pub struct Common {
    pub length: u32,
    pub division: u32,
    pub key: Key,
    /// Each chord in the inversion nearest to the one before.
    pub near: bool,
    /// Percent of the step; 100 ties it to the next.
    pub gate: u32,
    pub transpose: i32,
    pub velocity: u32,
}

/// The notes of a step, before inversions.
pub fn written(step: Step, common: &Common, whole: bool) -> Voicing {
    let root = common.key.nearest(step.note as i32);
    Voicing::of(step.chord as usize, root, common.key, whole)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// Note, velocity.
    On(u32, u32),
    Off(u32),
}

/// A note that sounds: itself plus one, and the ticks it still has.
#[derive(Clone, Copy)]
struct Held {
    note: u32,
    left: u32,
}

/// One for the instruments and one for MIDI OUT, which have their own notes.
pub struct Player {
    /// Whole chords, or four notes at most.
    pub whole: bool,
    held: [Held; 2 * NOTES],
    /// The step to come, and the ticks before it.
    next: u32,
    wait: u32,
    last: Voicing,
}

impl Player {
    pub const NEW: Self =
        Self { whole: false, held: [Held { note: 0, left: 0 }; 2 * NOTES], next: 0, wait: 0, last: Voicing::NONE };

    /// The next tick is the start of step 1.
    pub fn rewind(&mut self) {
        self.next = 0;
        self.wait = 0;
        self.last = Voicing::NONE;
    }

    /// Everything that sounds, off.
    pub fn silence(&mut self, mut emit: impl FnMut(Event)) {
        for held in &mut self.held {
            if held.note != 0 {
                emit(Event::Off(held.note - 1));
                held.note = 0;
            }
        }
    }

    pub fn sounds(&self) -> bool {
        self.held.iter().any(|h| h.note != 0)
    }

    /// One tick. The step that starts with it, if any.
    pub fn tick(&mut self, common: &Common, step_at: impl Fn(u32) -> Step, mut emit: impl FnMut(Event)) -> Option<u32> {
        let tied = common.gate >= 100;
        for held in &mut self.held {
            held.left = held.left.saturating_sub(1);
        }
        let starts = self.wait == 0;
        // A tied note waits for the one after it.
        if !(starts && tied) {
            self.release(&mut emit);
        }
        if !starts {
            self.wait -= 1;
            return None;
        }
        let length = common.length.max(1).min(STEPS as u32);
        let from = self.next % length;
        let ticks = common.division.max(1);
        self.wait = ticks - 1;
        let found = (0..length).map(|n| (from + n) % length).find(|&n| step_at(n).state != SKIPPED);
        let Some(at) = found else {
            self.release(&mut emit);
            return None;
        };
        self.next = (at + 1) % length;
        let step = step_at(at);
        if step.state == PLAYS {
            let chord = written(step, common, self.whole);
            let chord = if common.near { chord.near(&self.last) } else { chord };
            if chord.len > 1 {
                self.last = chord;
            }
            let left = if tied { ticks } else { (ticks * common.gate / 100).max(1).min(ticks - 1).max(1) };
            for &note in chord.get() {
                let note = note + common.transpose;
                if (0..128).contains(&note) {
                    self.press(note as u32, left, common.velocity, &mut emit);
                }
            }
        }
        self.release(&mut emit);
        Some(at)
    }

    /// Those whose time is over.
    fn release(&mut self, emit: &mut impl FnMut(Event)) {
        for held in &mut self.held {
            if held.note != 0 && held.left == 0 {
                emit(Event::Off(held.note - 1));
                held.note = 0;
            }
        }
    }

    fn press(&mut self, note: u32, left: u32, velocity: u32, emit: &mut impl FnMut(Event)) {
        let same = self.held.iter().position(|h| h.note == note + 1);
        if same.is_some() {
            emit(Event::Off(note));
        }
        let place = same.or_else(|| self.held.iter().position(|h| h.note == 0)).unwrap_or(0);
        if let Some(held) = self.held.get_mut(place) {
            if held.note != 0 && held.note != note + 1 {
                emit(Event::Off(held.note - 1));
            }
            *held = Held { note: note + 1, left };
        }
        emit(Event::On(note, velocity));
    }
}

/// Ticks from the mixer's own milliseconds.
pub struct Metronome {
    /// 625 of these a tick.
    rest: u32,
}

impl Metronome {
    pub const NEW: Self = Self { rest: 0 };

    /// The first tick comes at once.
    pub fn rewind(&mut self) {
        self.rest = 625;
    }

    pub fn ticks(&mut self, ms: u32, bpm: u32) -> u32 {
        self.rest += ms.min(200) * bpm;
        let ticks = self.rest / 625;
        self.rest %= 625;
        ticks
    }
}

/// Ticks from somebody else's MIDI clock.
pub struct Follower {
    /// The clock that is tick 0, and the ticks already done.
    from: u32,
    done: u32,
}

impl Follower {
    pub const NEW: Self = Self { from: 0, done: 0 };

    /// The clock after number `clocks` is the first.
    pub fn rewind(&mut self, clocks: u32) {
        self.from = clocks.wrapping_add(1);
        self.done = 0;
    }

    /// `since` ms after clock number `clocks`, `period` ms from one to the next.
    pub fn ticks(&mut self, clocks: u32, since: u32, period: f32) -> u32 {
        let whole = clocks.wrapping_sub(self.from);
        if whole > u32::MAX / 2 {
            return 0;
        }
        let between = if period > 0.0 { (since as f32 * CLOCK as f32 / period) as u32 } else { 0 };
        let there = whole.wrapping_mul(CLOCK).wrapping_add(between.min(CLOCK - 1)).wrapping_add(1);
        let new = there.wrapping_sub(self.done);
        if new > u32::MAX / 2 {
            return 0;
        }
        self.done = there;
        // After a pause of the task, not a machine gun.
        new.min(96)
    }
}
