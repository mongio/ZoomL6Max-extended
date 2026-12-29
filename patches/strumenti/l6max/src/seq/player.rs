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

/// The controls a step can move.
pub const LANES: usize = 4;

/// What else a step has, a byte each as it is stored: nothing stored is a step
/// that does as the pattern does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Extra {
    /// Percent of the step, 100 tied; 0 = as the pattern.
    pub gate: u32,
    /// 0 = as the pattern.
    pub velocity: u32,
    /// How often it sounds: 0 = always, or percent plus one.
    pub chance: u32,
    /// How many times it sounds; 0 = once.
    pub repeats: u32,
}

impl Extra {
    pub const NONE: Self = Self { gate: 0, velocity: 0, chance: 0, repeats: 0 };

    pub fn unpack(word: u32) -> Self {
        let [gate, velocity, chance, repeats] = word.to_le_bytes().map(u32::from);
        Self { gate, velocity, chance, repeats }
    }
    pub fn pack(self) -> u32 {
        u32::from_le_bytes([self.gate, self.velocity, self.chance, self.repeats].map(|v| v as u8))
    }
    pub fn percent(self) -> u32 {
        if self.chance == 0 { 100 } else { self.chance.min(101) - 1 }
    }
}

/// All of a step.
#[derive(Clone, Copy)]
pub struct Line {
    pub step: Step,
    pub extra: Extra,
    /// Each control's value plus one; 0 = it stays where it is.
    pub controls: [u8; LANES],
}

/// The arpeggios; the order is stored.
pub const CHORD: u32 = 0;
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const UP_DOWN: u32 = 3;
pub const RANDOM: u32 = 4;

/// How fast an arpeggio goes: once in the step, or a note every so many ticks,
/// round and round. The order is stored.
pub const RATES: [(&[u8], u32); 8] = [
    (b"NEL PASSO", 0),
    (b"1/8", 48),
    (b"1/8 T", 32),
    (b"1/16", 24),
    (b"1/16 T", 16),
    (b"1/32", 12),
    (b"1/32 T", 8),
    (b"1/64", 6),
];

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
    /// Where the second of two steps comes, in percent of the two: 50 = straight.
    pub swing: u32,
    pub arpeggio: u32,
    /// Ticks, 0 = in the step.
    pub rate: u32,
    /// The controls slide to the next step's value.
    pub smooth: bool,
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
    /// Which of the four, value.
    Control(u32, u32),
}

/// A note that sounds: itself plus one, and the ticks it still has.
#[derive(Clone, Copy)]
struct Held {
    note: u32,
    left: u32,
    /// It waits for the one after it.
    tied: bool,
}

/// The step that is on.
#[derive(Clone, Copy)]
struct Playing {
    chord: Voicing,
    gate: u32,
    velocity: u32,
    /// Hit `k` comes at k * span / parts.
    hits: u32,
    span: u32,
    parts: u32,
    apart: bool,
    /// From, to (256ths), of the controls that move; under zero = none.
    slides: [[i32; 2]; LANES],
}

const REST: Playing = Playing {
    chord: Voicing::NONE,
    gate: 0,
    velocity: 0,
    hits: 0,
    span: 0,
    parts: 1,
    apart: false,
    slides: [[-1; 2]; LANES],
};

/// One for the instruments and one for MIDI OUT, which have their own notes.
/// The two do the same: what is by chance comes from the seed and the count.
pub struct Player {
    /// Whole chords, or four notes at most.
    pub whole: bool,
    held: [Held; 2 * NOTES],
    now: Playing,
    /// The step to come; ticks of the one that is on, and how long it is.
    next: u32,
    at: u32,
    long: u32,
    hit: u32,
    /// Steps since the start.
    count: u32,
    seed: u32,
    last: Voicing,
    /// Each control's last value, 255 = not known.
    said: [u32; LANES],
}

/// Something between 0 and `below`.
fn dice(seed: u32, count: u32, n: u32, below: u32) -> u32 {
    let mut x = seed ^ count.wrapping_mul(0x9e37_79b9) ^ n.wrapping_mul(0x85eb_ca6b);
    x = (x ^ x >> 15).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ x >> 12).wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x >> 8) % below.max(1)
}

impl Player {
    pub const NEW: Self = Self {
        whole: false,
        held: [Held { note: 0, left: 0, tied: false }; 2 * NOTES],
        now: REST,
        next: 0,
        at: 0,
        long: 0,
        hit: 0,
        count: 0,
        seed: 1,
        last: Voicing::NONE,
        said: [255; LANES],
    };

    /// The next tick is the start of step 1.
    pub fn rewind(&mut self, seed: u32) {
        self.now = REST;
        self.next = 0;
        self.at = 0;
        self.long = 0;
        self.count = 0;
        self.seed = seed;
        self.last = Voicing::NONE;
        self.said = [255; LANES];
    }

    /// Everything that sounds, off; the controls are to be said again.
    pub fn silence(&mut self, mut emit: impl FnMut(Event)) {
        for held in &mut self.held {
            if held.note != 0 {
                emit(Event::Off(held.note - 1));
                held.note = 0;
            }
        }
        self.said = [255; LANES];
    }

    pub fn sounds(&self) -> bool {
        self.held.iter().any(|h| h.note != 0)
    }

    fn place(&self, hit: u32) -> u32 {
        hit * self.now.span / self.now.parts.max(1)
    }

    /// One tick. The step that starts with it, if any.
    pub fn tick(&mut self, common: &Common, line: impl Fn(u32) -> Line, mut emit: impl FnMut(Event)) -> Option<u32> {
        for held in &mut self.held {
            held.left = held.left.saturating_sub(1);
        }
        let starts = self.at >= self.long;
        let mut began = None;
        if starts {
            began = self.begin(common, &line);
        }
        let hit = self.hit < self.now.hits && self.at >= self.place(self.hit);
        self.release(hit || starts, &mut emit);
        if began.is_some() || self.at % CLOCK == 0 {
            self.slide(&mut emit);
        }
        if hit {
            self.strike(common, &mut emit);
        }
        self.release(false, &mut emit);
        self.at += 1;
        began
    }

    fn begin(&mut self, common: &Common, line: &impl Fn(u32) -> Line) -> Option<u32> {
        let length = common.length.max(1).min(STEPS as u32);
        let from = self.next % length;
        let division = common.division.max(1);
        // Of two steps the first takes what the second gives.
        let first = (2 * division * common.swing.max(50).min(75) / 100).min(2 * division - 1);
        self.long = if self.count & 1 == 0 { first } else { 2 * division - first };
        self.at = 0;
        self.hit = 0;
        self.count = self.count.wrapping_add(1);
        self.now = REST;
        // The one before may be tied.
        let sounds = |n: &u32| line(*n).step.state != SKIPPED;
        let at = (0..length).map(|n| (from + n) % length).find(sounds)?;
        self.next = (at + 1) % length;
        let Line { step, extra, controls } = line(at);
        let after = (0..length).map(|n| (self.next + n) % length).find(sounds).map_or([0; LANES], |n| line(n).controls);
        for ((slide, now), next) in self.now.slides.iter_mut().zip(controls).zip(after) {
            if now != 0 {
                let now = i32::from(now) - 1;
                *slide = [now, if common.smooth && next != 0 { i32::from(next) - 1 } else { now }];
            }
        }
        if step.state != PLAYS {
            return Some(at);
        }
        // Silent by chance it still leads the voices, so that the chords after
        // it stay the same.
        let chord = written(step, common, self.whole);
        let chord = if common.near { chord.near(&self.last) } else { chord };
        if chord.len > 1 {
            self.last = chord;
        }
        if dice(self.seed, self.count, 0, 100) >= extra.percent() {
            return Some(at);
        }
        let repeats = extra.repeats.max(1).min(8);
        let now = &mut self.now;
        now.chord = chord;
        now.gate = if extra.gate == 0 { common.gate } else { extra.gate };
        now.velocity = if extra.velocity == 0 { common.velocity } else { extra.velocity.min(127) };
        now.apart = common.arpeggio != CHORD && chord.len > 1;
        // Four notes at most and up to six go at the same pace only if each
        // has its own: the arpeggio in the step fills it.
        (now.span, now.parts) = match common.rate {
            _ if !now.apart => (self.long, repeats),
            0 => (self.long, repeats * chord.len as u32),
            rate => (rate, repeats),
        };
        now.hits = if now.apart && common.rate != 0 {
            (self.long * now.parts).div_ceil(now.span.max(1))
        } else {
            now.parts
        };
        Some(at)
    }

    /// Notes of this moment.
    fn strike(&mut self, common: &Common, emit: &mut impl FnMut(Event)) {
        let k = self.hit;
        // Late or too close together: only the last of them.
        while self.hit < self.now.hits && self.place(self.hit) <= self.at {
            self.hit += 1;
        }
        let end = if self.hit < self.now.hits { self.place(self.hit) } else { self.long };
        let gap = end.saturating_sub(self.at).max(1);
        let gate = self.now.gate;
        let left = if gate >= 100 { gap } else { (gap * gate / 100).max(1).min((gap - 1).max(1)) };
        let chord = self.now.chord;
        let len = chord.len.max(1) as u32;
        let one = match common.arpeggio {
            UP => k % len,
            DOWN => len - 1 - k % len,
            UP_DOWN => {
                let turn = k % (2 * len - 2).max(1);
                if turn < len { turn } else { 2 * len - 2 - turn }
            }
            _ => dice(self.seed, self.count, k + 1, len),
        };
        for (n, &note) in chord.get().iter().enumerate() {
            let note = note + common.transpose;
            if (0..128).contains(&note) && (!self.now.apart || n as u32 == one) {
                self.press(note as u32, left, self.now.velocity, emit);
            }
        }
    }

    /// The controls of this moment, those that changed.
    fn slide(&mut self, emit: &mut impl FnMut(Event)) {
        for (n, ([from, to], said)) in self.now.slides.iter().zip(&mut self.said).enumerate() {
            if *from >= 0 {
                let value = (from + (to - from) * self.at as i32 / self.long.max(1) as i32) as u32;
                if *said != value {
                    *said = value;
                    emit(Event::Control(n as u32, value));
                }
            }
        }
    }

    /// Those whose time is over, but the tied ones if something `comes`.
    fn release(&mut self, comes: bool, emit: &mut impl FnMut(Event)) {
        for held in &mut self.held {
            if held.note != 0 && held.left == 0 && !(comes && held.tied) {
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
            *held = Held { note: note + 1, left, tied: self.now.gate >= 100 };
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
