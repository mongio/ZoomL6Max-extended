//! What the display shows of the sequencer: a line with how it goes, the eight
//! steps under the encoders with their numbers, and all the sixty-four below. White on black, 128
//! x 64; pure drawing.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::paper::{BAND, Dots, HEIGHT, Ink, Paper, Size, WIDTH};
use super::player::{MUTED, SKIPPED, STEPS};

/// What a step looks like under its encoder.
#[derive(Clone, Copy)]
pub enum Look {
    /// Its notes, from the lowest up.
    Notes([u8; 4], usize),
    /// Up to 100; `own` = the step's, not the pattern's.
    Bar { value: u32, own: bool },
    /// It leaves things as they are.
    Nothing,
}

pub enum Top<'a> {
    /// Playing or not, what is on the left and the chord on the right.
    State(bool, &'a [u8], &'a [u8]),
    /// A name and its value.
    Said(&'a [u8], &'a [u8]),
}

pub struct Picture<'a> {
    pub top: Top<'a>,
    /// State of all the steps, and how many are played.
    pub states: [u8; STEPS],
    pub length: usize,
    /// The step that sounds.
    pub place: Option<usize>,
    /// The first of the eight.
    pub first: usize,
    pub looks: [Look; 8],
    /// The lowest and the highest note there is.
    pub range: [u8; 2],
}

const PITCH: i32 = WIDTH as i32 / 8;
const TOP: i32 = BAND + 1;
/// The lines of the notes; under them, those of the steps' numbers.
const TALL: i32 = 30;
const NUMBERS: i32 = 8;
const BOTTOM: i32 = TOP + TALL;
const STRIP: i32 = HEIGHT as i32 - 3;

pub fn draw(dots: &mut Dots, picture: &Picture) {
    let mut paper = Paper(dots);
    paper.0.fill(0);
    match picture.top {
        Top::State(playing, left, right) => {
            for x in 0..7 {
                if playing {
                    paper.line(x, 1 + x, 13 - x, Ink::White);
                } else {
                    paper.line(x, 4, 10, Ink::White);
                }
            }
            paper.text(10, 0, left, Size::Tall, Ink::White);
            let room = WIDTH as i32 - 10 - Size::Tall.width(left) - 5;
            if Size::Tall.width(right) <= room {
                paper.text(WIDTH as i32 - Size::Tall.width(right), 0, right, Size::Tall, Ink::White);
            } else {
                // The root and the chord, one over the other.
                let space = right.iter().position(|&c| c == b' ').unwrap_or(0);
                for (y, part) in [(0, right.get(..space)), (8, right.get(space + 1..))] {
                    let part = part.unwrap_or(b"");
                    paper.text(WIDTH as i32 - Size::Small.width(part), y, part, Size::Small, Ink::White);
                }
            }
        }
        Top::Said(name, value) => paper.said(name, value, false),
    }
    for (n, look) in picture.looks.iter().enumerate() {
        let step = picture.first + n;
        let state = picture.states.get(step).map_or(0, |&s| u32::from(s));
        paper.step(n as i32 * PITCH, look, state, step < picture.length, picture);
        // Which eight they are, whatever the line on top says.
        let number = [b'0' + ((step + 1) / 10) as u8, b'0' + ((step + 1) % 10) as u8];
        let number = if step < 9 { number.get(1..).unwrap_or(b"") } else { &number };
        let left = n as i32 * PITCH + (PITCH - 1 - Size::Small.width(number)) / 2;
        paper.text(left, BOTTOM + 1, number, Size::Small, Ink::White);
        if picture.place == Some(step) {
            for x in 0..PITCH - 1 {
                paper.line(n as i32 * PITCH + x, TOP, BOTTOM + NUMBERS, Ink::Flip);
            }
        }
    }
    for (n, &state) in picture.states.iter().enumerate() {
        let x = 2 * n as i32;
        let high = match u32::from(state) {
            _ if n >= picture.length => 0,
            SKIPPED => 0,
            MUTED => 1,
            _ => 3,
        };
        let high = if picture.place == Some(n) { 5 } else { high };
        paper.line(x, STRIP - high, STRIP, Ink::White);
        if picture.place == Some(n) {
            paper.line(x + 1, STRIP - high, STRIP, Ink::White);
        }
    }
    let first = 2 * picture.first as i32;
    for x in first..first + 15 {
        paper.dot(x, HEIGHT as i32 - 1, Ink::White);
    }
}

impl Paper<'_> {
    fn step(&mut self, left: i32, look: &Look, state: u32, played: bool, picture: &Picture) {
        let middle = TOP + TALL / 2;
        if !played {
            // Beyond the end.
            return self.dot(left + 7, middle, Ink::White);
        }
        if state == SKIPPED {
            for n in -3..=3 {
                self.dot(left + 7 + n, middle + n, Ink::White);
                self.dot(left + 7 + n, middle - n, Ink::White);
            }
            return;
        }
        // A muted one is grey.
        let grey = state == MUTED;
        match *look {
            Look::Notes(notes, len) => {
                let [low, high] = picture.range.map(i32::from);
                let span = (high - low).max(12);
                let rise = |note: u8| (i32::from(note) - low) * (TALL - 3) / span;
                let notes = notes.get(..len).unwrap_or(&[]);
                for (n, &note) in notes.iter().enumerate() {
                    let up = rise(note);
                    // Thinner under a close one, to stay apart from it.
                    let thick = if notes.get(n + 1).is_some_and(|&next| rise(next) - up <= 2) { 1 } else { 2 };
                    for x in 2..13 {
                        for y in 0..thick {
                            if !grey || (x + y) & 1 == 0 {
                                self.dot(left + x, BOTTOM - 2 - up - y, Ink::White);
                            }
                        }
                    }
                }
            }
            Look::Bar { value, own } => {
                let top = BOTTOM - 1 - (value.min(100) as i32 * (TALL - 2) + 50) / 100;
                for x in 3..12 {
                    for y in top..BOTTOM {
                        // The pattern's value is an outline.
                        let edge = y == top || x == 3 || x == 11;
                        if (own || edge) && (!grey || (x + y) & 1 == 0) {
                            self.dot(left + x, y, Ink::White);
                        }
                    }
                }
            }
            Look::Nothing => {
                for x in 5..10 {
                    self.dot(left + x, BOTTOM - 1, Ink::White);
                }
            }
        }
    }
}
