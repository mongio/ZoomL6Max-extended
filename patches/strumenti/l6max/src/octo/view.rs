//! What the display shows of OCTO: one figure for each pair, voice 1 against
//! voice 2 and voice 3 against voice 4. In tune the figure stands still, near it
//! it turns as fast as they beat, and modulation ties it in knots. The voices
//! draw it with the engine's own sum, at the display's pace. White on black,
//! 128 x 64; pure drawing.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::engine::{Parameters, VOICES, raw, root};
use super::math::exp2;
use super::paper::{BAND, Dots, HEIGHT, Ink, Paper, Size, WIDTH};

/// The engine's voices in one instant.
#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub phase: [f32; VOICES],
    pub env: [f32; VOICES],
    /// The middle of what modulates each.
    pub dc: [f32; VOICES],
    /// MIDI, where the glide is.
    pub note: [f32; VOICES],
}

pub enum Top<'a> {
    /// The preset.
    State(&'a [u8]),
    /// A name and its value.
    Said(&'a [u8], &'a [u8]),
}

/// Ratios two notes can have, with their size in semitones: turns of the lower
/// one and of the higher one in a figure.
const RATIOS: [(u32, u32, f32); 12] = [
    (1, 1, 0.0),
    (8, 9, 2.04),
    (5, 6, 3.16),
    (4, 5, 3.86),
    (3, 4, 4.98),
    (5, 7, 5.83),
    (2, 3, 7.02),
    (5, 8, 8.14),
    (3, 5, 8.84),
    (4, 7, 9.69),
    (5, 9, 10.18),
    (1, 2, 12.0),
];
/// Steps in a figure.
const STEPS: i32 = 240;
/// Turns a second: faster ones could not be followed.
const FASTEST: f32 = 1.2;
/// Under this a voice is out.
const HEARD: f32 = 0.004;
const ACROSS: f32 = 28.0;
const TALL: f32 = 18.0;
const MIDDLE: i32 = BAND + 2 + TALL as i32;
/// A pair's width, and where the second one starts.
const WIDE: i32 = 62;
const PITCH: i32 = 66;

/// A pair's figure from a picture to the next.
#[derive(Clone, Copy)]
pub struct Figure {
    ratio: usize,
    /// The higher voice when the lower one starts.
    angle: f32,
    /// What it was made for: a new one starts from where the voices are.
    key: Option<(usize, bool, i32)>,
}

/// Within 0-1, for turns between -128 and some thousands.
fn wrap(x: f32) -> f32 {
    let x = x + 128.0;
    x - x as i32 as f32
}

/// The way from `from` to `to` round a circle of `1 / turns`, half of it at most.
fn way(from: f32, to: f32, turns: f32) -> f32 {
    (wrap(wrap((to - from) * turns) + 0.5) - 0.5) / turns
}

impl Figure {
    pub const NEW: Self = Self { ratio: 0, angle: 0.0, key: None };

    /// Which voice is the lower one, by how many octaves it is moved up, and
    /// the turns of both; the angle goes on by `seconds`.
    fn follow(&mut self, [a, b]: [usize; 2], seen: &Seen, seconds: f32) -> (usize, usize, f32, f32, f32) {
        // Kept until it is well below, not to change at every wave of DERIVA.
        let was = self.key.is_some_and(|(_, turned, _)| turned);
        let apart = seen.note[b] - seen.note[a];
        let turned = if was { apart < 0.3 } else { apart < -0.3 };
        let (low, high) = if turned { (b, a) } else { (a, b) };
        let apart = seen.note[high] - seen.note[low];
        let mut octaves = self.key.map_or(0, |(_, _, octaves)| octaves);
        if apart - (octaves * 12) as f32 > 12.6 || apart < (octaves * 12) as f32 - 0.6 {
            octaves = (((apart - 0.01) / 12.0) as i32).max(0).min(6);
        }
        let apart = apart - (octaves * 12) as f32;
        let away = |n: usize| {
            RATIOS.get(n).map_or(99.0, |&(p, q, size)| {
                let far = if apart > size { apart - size } else { size - apart };
                far + 0.02 * (p + q) as f32
            })
        };
        for n in 0..RATIOS.len() {
            if away(n) + 0.15 < away(self.ratio) {
                self.ratio = n;
            }
        }
        // The nearest one, the first time.
        if self.key.is_none() {
            self.ratio = (0..RATIOS.len()).fold(0, |best, n| if away(n) < away(best) { n } else { best });
        }
        let (p, q, size) = RATIOS.get(self.ratio).copied().unwrap_or(RATIOS[0]);
        let (p, q) = (p as f32, q as f32);
        let up = (1 << octaves) as f32;
        let there = wrap(seen.phase[high] - q / p * wrap(seen.phase[low] * up) );
        let key = Some((self.ratio, turned, octaves));
        // The figure is the same again after 1/p.
        let hertz = 440.0 * exp2((seen.note[low] - 69.0) * (1.0 / 12.0)) * up;
        let turns = hertz * q / p * (exp2((apart - size) * (1.0 / 12.0)) - 1.0) * p;
        if self.key != key {
            self.angle = there;
        } else if turns > FASTEST || turns < -FASTEST {
            self.angle += if turns > 0.0 { FASTEST } else { -FASTEST } * seconds / p;
        } else {
            let most = (FASTEST * 1.5 * seconds / p).min(0.5 / p);
            self.angle += way(self.angle, there, p).max(-most).min(most);
        }
        self.angle = wrap(self.angle);
        self.key = key;
        (low, high, up, p, q)
    }
}

pub fn draw(
    dots: &mut Dots,
    top: &Top,
    figures: &mut [Figure; 2],
    seen: &Seen,
    p: &Parameters,
    names: &[&[u8]; VOICES],
    seconds: f32,
) {
    let mut paper = Paper(dots);
    paper.0.fill(0);
    match top {
        Top::State(preset) => {
            paper.text(1, 0, b"OCTO", Size::Tall, Ink::White);
            paper.text(WIDTH as i32 - 1 - Size::Tall.width(preset), 0, preset, Size::Tall, Ink::White);
        }
        Top::Said(name, value) => paper.said(name, value, true),
    }
    for y in (BAND + 2..HEIGHT as i32).step_by(3) {
        paper.dot(WIDTH as i32 / 2 - 1, y, Ink::White);
    }
    for (n, figure) in figures.iter_mut().enumerate() {
        let left = n as i32 * PITCH;
        let pair = [2 * n, 2 * n + 1];
        paper.text(left, HEIGHT as i32 - 7, names[pair[0]], Size::Small, Ink::White);
        let right = left + WIDE - Size::Small.width(names[pair[1]]);
        paper.text(right, HEIGHT as i32 - 7, names[pair[1]], Size::Small, Ink::White);
        paper.figure(left + WIDE / 2, pair, figure, seen, p, seconds);
    }
}

impl Paper<'_> {
    fn figure(&mut self, centre: i32, pair: [usize; 2], figure: &mut Figure, seen: &Seen, p: &Parameters, seconds: f32) {
        let on = |v: usize| seen.env[v] > HEARD;
        let alone = match pair.map(on) {
            [false, false] => {
                figure.key = None;
                return;
            }
            [true, true] => None,
            [first, _] => Some(pair[usize::from(!first)]),
        };
        let mut phase = seen.phase;
        // Turns of each voice in a figure.
        let pace;
        let base;
        if let Some(v) = alone {
            // Its wave, two turns of it, that walks slowly.
            figure.key = None;
            figure.angle = wrap(figure.angle + 0.25 * seconds);
            phase[v] = figure.angle;
            (base, pace) = (v, 2.0);
        } else {
            let (low, high, up, turns, _) = figure.follow(pair, seen, seconds);
            phase[low] = 0.0;
            phase[high] = figure.angle;
            (base, pace) = (low, turns / up);
        }
        let mut step = [0.0f32; VOICES];
        for (v, step) in step.iter_mut().enumerate() {
            let ratio = exp2((seen.note[v] - seen.note[base]) * (1.0 / 12.0));
            *step = (pace * ratio / STEPS as f32).min(0.3);
        }
        if alone.is_none() {
            // Exact, so that the figure closes; moved to the same octave.
            let (_, turned, _) = figure.key.unwrap_or((0, false, 0));
            let [low, high] = if turned { [pair[1], pair[0]] } else { pair };
            let (p, q, _) = RATIOS.get(figure.ratio).copied().unwrap_or(RATIOS[0]);
            step[low] = p as f32 / STEPS as f32;
            step[high] = q as f32 / STEPS as f32;
        }
        let deep = p.modulation.map(|m| m * m * 1.6);
        let mut now = [0.0f32; VOICES];
        for v in (0..VOICES).filter(|&v| on(v)) {
            now[v] = raw(phase[v], p.shape);
        }
        let size = pair.map(|v| root(seen.env[v].min(1.0)));
        let mut last: Option<[i32; 2]> = None;
        for n in 0..=STEPS {
            let [x, y] = match alone {
                Some(v) => [n as f32 * (2.0 * ACROSS / STEPS as f32) - ACROSS, now[v] * TALL * root(seen.env[v].min(1.0))],
                None => [now[pair[0]] * ACROSS * size[0], now[pair[1]] * TALL * size[1]],
            };
            let here = [centre + near(x), MIDDLE - near(y)];
            self.stroke(last.unwrap_or(here), here);
            last = Some(here);

            let all = now[0] + now[1] + now[2] + now[3];
            let was = now;
            for v in (0..VOICES).filter(|&v| on(v)) {
                let from = match p.source {
                    0 => was[v ^ 1],
                    1 => was[v ^ 2],
                    _ => (all - was[v]) * 0.6,
                };
                phase[v] = wrap(phase[v] + step[v] * (1.0 + deep[v / 2] * (from - seen.dc[v])));
                now[v] = raw(phase[v], p.shape);
            }
        }
    }

    fn stroke(&mut self, [x0, y0]: [i32; 2], [x1, y1]: [i32; 2]) {
        let long = (x1 - x0).abs().max((y1 - y0).abs());
        for n in 0..=long {
            let part = |from: i32, to: i32| from + (2 * (to - from) * n + long * (to - from).signum()) / (2 * long).max(1);
            self.dot(part(x0, x1), part(y0, y1), Ink::White);
        }
    }
}

fn near(x: f32) -> i32 {
    (x + if x < 0.0 { -0.5 } else { 0.5 }) as i32
}
