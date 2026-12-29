//! The sequencer's picture on the mixer's display, while it has the encoders:
//! `view.rs` draws it, GRANA's screen (`grana/screen.rs`) takes it there.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::Ordering::*;

use super::chords::Voicing;
use super::player::{PLAYS, STEPS, written};
use super::view::{Look, Picture, Top, draw};
use super::{
    CHORDS_PAGE, EIGHT, FOLLOW, LENGTH, LINE, NOTES_PAGE, PLACE, TEMPO, chord_name, common, key, measure, name,
    of_steps, running, step,
};
use super::super::grana::screen::{ended, publish, said, wanted};
use super::super::now;
use super::super::text::Text;

/// Between two pictures: a step of 1/16 at 120 lasts 125 ms.
const EVERY_MS: u32 = 60;

pub struct Viewer {
    told_at: u32,
    drawn_at: u32,
    /// The notes as they sound, and what they were made from.
    notes: [([u8; 4], u8); STEPS],
    range: [u8; 2],
    made: Option<u32>,
}

impl Viewer {
    pub const NEW: Self = Self { told_at: 0, drawn_at: 0, notes: [([0; 4], 0); STEPS], range: [48, 72], made: None };

    /// Every 20 ms: `page` is the one that has the encoders.
    pub unsafe fn step(&mut self, page: Option<usize>) {
        let Some(page) = page else { return };
        unsafe { wanted(&mut self.told_at) };
        let at = now();
        if at.wrapping_sub(self.drawn_at) < EVERY_MS {
            return;
        }
        self.drawn_at = at;
        self.voices();

        let (mut name_, mut words) = ([0; 24], [0; 24]);
        let length = LENGTH.load(Relaxed);
        let place = PLACE.load(Relaxed);
        let playing = running();
        let follow = FOLLOW.load(Relaxed) != 0;
        let left = if playing { Text::new().number(place.max(1)).put(b"/") } else { Text::new() };
        let left = left.number(length).put(b" ");
        let left = if follow { left.put(b"EXT") } else { left.number(TEMPO.load(Relaxed)) };
        let right = match place.checked_sub(1).map(step) {
            Some(on) if playing && on.state == PLAYS => {
                let root = Text::new().put(name(key().nearest(on.note as i32)));
                if on.chord == 0 { root } else { root.put(b" ").put(chord_name(on)) }
            }
            _ => Text::new(),
        };
        let top = if said(&mut name_, &mut words) {
            Top::Said(ended(&name_), ended(&words))
        } else {
            Top::State(playing, left.get(), right.get())
        };

        let first = EIGHT.load(Relaxed) * 8;
        let notes = &self.notes;
        let looks = core::array::from_fn(|n| {
            let at = first + n as u32;
            if !of_steps(page) || page == NOTES_PAGE || page == CHORDS_PAGE {
                let (notes, len) = notes.get(at as usize).copied().unwrap_or(([0; 4], 0));
                return Look::Notes(notes, usize::from(len));
            }
            match measure(page, at) {
                Some((value, last, own)) => Look::Bar { value: value * 100 / last.max(1), own },
                None => Look::Nothing,
            }
        });
        let picture = Picture {
            top,
            states: core::array::from_fn(|n| step(n as u32).state as u8),
            length: length as usize,
            place: place.checked_sub(1).map(|n| n as usize),
            first: first as usize,
            looks,
            range: self.range,
        };
        unsafe { publish(|dots| draw(dots, &picture)) };
    }

    /// The inversions follow one another from the first step on: made again
    /// when something changed.
    fn voices(&mut self) {
        let common = common();
        let mix = |sum: u32, word: u32| (sum.rotate_left(5) ^ word).wrapping_mul(0x9e37_79b1);
        let made = LINE.iter().fold(0, |sum, w| mix(sum, w.load(Relaxed)));
        let made = [common.key.scale, common.key.tonic, u32::from(common.near), common.length].into_iter().fold(made, mix);
        if self.made == Some(made) {
            return;
        }
        self.made = Some(made);
        let mut last = Voicing::NONE;
        let (mut low, mut high) = (127, 0);
        for (n, (to, len)) in self.notes.iter_mut().enumerate() {
            let step = step(n as u32);
            let chord = written(step, &common, false);
            let chord = if common.near { chord.near(&last) } else { chord };
            // What is silent does not lead the ones after it.
            if step.state == PLAYS && chord.len > 1 && n < common.length as usize {
                last = chord;
            }
            *len = chord.len.min(4) as u8;
            for (to, &note) in to.iter_mut().zip(chord.get()) {
                *to = note.max(0).min(127) as u8;
                if n < common.length as usize {
                    low = low.min(*to);
                    high = high.max(*to);
                }
            }
        }
        self.range = [low.min(high), high.max(low.min(high))];
    }
}
