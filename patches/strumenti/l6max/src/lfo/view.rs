//! What the display shows of an LFO: its wave as deep as it is set, a dot where
//! it is now, what it moves, how fast. The other one, if it moves something too,
//! is a small column on the right with its own dot. White on black, 128 x 64;
//! pure drawing.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::lfo_ask::{Sight, ended};
use super::paper::{BAND, Dots, HEIGHT, Ink, Paper, Size, WIDTH};

pub enum Top<'a> {
    /// The LFO and what it moves.
    State,
    /// A name and its value.
    Said(&'a [u8], &'a [u8]),
}

/// CASUALE: the last values, the oldest first.
pub const PAST: usize = 8;
const RANDOM: u32 = 5;
const MIDDLE: i32 = BAND + 2 + HALF;
const HALF: i32 = 17;
/// The other one's column, and what is left of it to the wave.
const COLUMN: i32 = WIDTH as i32 - 5;
const NARROW: i32 = WIDTH as i32 - 14;

/// -1 to 1 at `phase` 0-1, as aux-stereo's.
fn wave(shape: u32, phase: f32) -> f32 {
    match shape {
        0 => {
            let x = 2.0 * phase - 1.0;
            let size = if x < 0.0 { -x } else { x };
            let y = -4.0 * x * (1.0 - size);
            let tall = if y < 0.0 { -y } else { y };
            y * (0.775 + 0.225 * tall)
        }
        1 if phase < 0.25 => 4.0 * phase,
        1 if phase < 0.75 => 2.0 - 4.0 * phase,
        1 => 4.0 * phase - 4.0,
        2 => 2.0 * phase - 1.0,
        3 => 1.0 - 2.0 * phase,
        _ if phase < 0.5 => 1.0,
        _ => -1.0,
    }
}

fn near(x: f32) -> i32 {
    (x + if x < 0.0 { -0.5 } else { 0.5 }) as i32
}

pub fn draw(dots: &mut Dots, top: &Top, own: &Sight, other: &Sight, past: &[f32; PAST]) {
    let mut paper = Paper(dots);
    paper.0.fill(0);
    let right = |text: &[u8], size: Size, edge: i32| edge - size.width(text);
    match top {
        Top::State => {
            let name: &[u8] = if own.lfo == 0 { b"LFO 1" } else { b"LFO 2" };
            let target = ended(&own.target);
            paper.text(1, 0, name, Size::Tall, Ink::White);
            paper.text(right(target, Size::Tall, WIDTH as i32 - 1), 0, target, Size::Tall, Ink::White);
        }
        Top::Said(name, value) => paper.said(name, value, true),
    }

    let wide = if other.depth > 0 { NARROW } else { WIDTH as i32 };
    let deep = own.depth as f32 * 0.01 * (HALF - 1) as f32;
    for x in (0..wide).step_by(4) {
        paper.dot(x, MIDDLE, Ink::White);
    }
    let mut last = None;
    for x in 0..wide {
        let value = if own.shape == RANDOM {
            past.get(x as usize * PAST / wide as usize).copied().unwrap_or(0.0)
        } else {
            // Two cycles.
            let at = 2.0 * x as f32 / wide as f32;
            wave(own.shape, if at >= 1.0 { at - 1.0 } else { at })
        };
        let y = MIDDLE - near(value * deep);
        let from = last.unwrap_or(y);
        paper.line(x, y.min(from), y.max(from), Ink::White);
        last = Some(y);
    }
    let at = if own.shape == RANDOM {
        // The value it is on is the last one.
        wide as f32 * ((PAST - 1) as f32 + own.phase) / PAST as f32
    } else {
        wide as f32 * 0.5 * ((own.cycles & 1) as f32 + own.phase)
    };
    paper.spot((at as i32).max(2).min(wide - 3), MIDDLE - near(own.wave * deep));

    if other.depth > 0 {
        let deep = other.depth as f32 * 0.01 * (HALF - 9) as f32;
        let middle = MIDDLE + 5;
        for y in (MIDDLE - HALF + 10..=MIDDLE + HALF).step_by(3) {
            paper.dot(COLUMN + 1, y, Ink::White);
        }
        paper.text(COLUMN - 1, MIDDLE - HALF, if other.lfo == 0 { b"1" } else { b"2" }, Size::Small, Ink::White);
        paper.spot(COLUMN + 1, middle - near(other.wave * deep));
    }

    let low = HEIGHT as i32 - 7;
    let missing = ended(&own.missing);
    if missing.is_empty() {
        paper.text(1, low, ended(&own.rate), Size::Small, Ink::White);
        let mut text = *b"  0 %";
        let [.., hundreds, tens, ones, _, _] = &mut text;
        let digit = |n: u32| b'0' + (n % 10) as u8;
        *ones = digit(own.depth);
        if own.depth >= 10 {
            *tens = digit(own.depth / 10);
        }
        if own.depth >= 100 {
            *hundreds = b'1';
        }
        let text: &[u8] = if own.depth == 0 { b"SPENTO" } else { &text };
        paper.text(right(text, Size::Small, WIDTH as i32 - 1), low, text, Size::Small, Ink::White);
    } else {
        for x in 0..WIDTH as i32 {
            paper.line(x, low - 1, HEIGHT as i32 - 1, Ink::White);
        }
        paper.text((WIDTH as i32 - Size::Small.width(missing)) / 2, low, missing, Size::Small, Ink::Flip);
    }
}

impl Paper<'_> {
    /// Where it is: five dots wide, on a black ground.
    fn spot(&mut self, x: i32, y: i32) {
        for right in -3..=3 {
            self.line(x + right, y - 3, y + 3, Ink::Black);
        }
        for right in -2..=2i32 {
            let tall = if right == -2 || right == 2 { 1 } else { 2 };
            self.line(x + right, y - tall, y + tall, Ink::White);
        }
    }
}
