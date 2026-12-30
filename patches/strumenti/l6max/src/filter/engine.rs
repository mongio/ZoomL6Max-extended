//! The filter of a channel, as on a DJ's mixer: one knob, in the middle it is
//! not there, to the left it closes from above down to silence, to the right
//! from below.
//!
//! Two state variable filters in a row (24 dB an octave), trapezoidal. The first
//! is flat, the second rings; what rings is held by a soft clip in its band, so
//! a loud channel gets thicker there and never louder without end. The input is
//! rounded a little for the same reason.
//!
//! With the filter off, or the knob in the middle, the samples are not touched.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::{exp2, root};

pub const FRAMES: usize = 64;
/// The knob's middle, of 0-127.
pub const CENTRE: f32 = 64.0;
/// How much the second one rings, for the menu's three words.
pub const RINGS: [f32; 3] = [1.7, 3.5, 8.0];

/// Blocks a new place of the knob takes, as a step of the LFOs does.
const GLIDE: u32 = 12;
/// How much of the way in or out a block goes.
const FADE: f32 = 0.25;
/// Samples between two sets of coefficients.
const PART: usize = 16;
/// An input at full scale: the mixer makes the converters' words twice as loud.
const FULL: f32 = 4_294_967_296.0;
/// 1 / Q of the first one (with 1.31 for the second they would be flat).
const FLAT: f32 = 1.848;
/// Where the input is rounded and the ringing clipped, tenths of full scale.
const ONE: u32 = 10;
const ROOM: u32 = 14;

/// How the knob travels: the same steps all along; quicker near the middle, where
/// little is heard; quicker still.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Travel {
    Even,
    Quick,
    Snappy,
}

/// Cutoff for a place of the knob, and whether what passes is above it.
pub fn cutoff(knob: f32, travel: Travel) -> (f32, bool) {
    let above = knob > CENTRE;
    let way = if above { (knob - CENTRE) * (1.0 / 63.0) } else { (CENTRE - knob) * (1.0 / 64.0) };
    let way = match travel {
        Travel::Even => way,
        Travel::Quick => 0.5 * (way + root(way)),
        Travel::Snappy => root(way),
    };
    (if above { 20.0 * exp2(way * 9.23) } else { 20_000.0 * exp2(way * -9.4) }, above)
}

/// The last steps to the left: from all of it to nothing.
fn closing(knob: f32) -> f32 {
    let open = (knob * (1.0 / 8.0)).max(0.0).min(1.0);
    open * open * (3.0 - 2.0 * open)
}

/// tan(pi f / rate), up to 0.45 of the rate.
fn warp(hz: f32, hertz: f32) -> f32 {
    let x = 3.141_592_7 * (hz / hertz).min(0.45);
    // Around the pole at pi / 2, exact there and at 0 (error under 0.02 %).
    let y = x * x;
    x * (1.0 - y * (0.095_82 - y * 0.000_96)) / (1.0 - y * (0.429_1 - y * 0.009_67))
}

/// x to a limit, `TENTHS` of full scale, straight near 0.
#[inline(always)]
fn soft<const TENTHS: u32>(x: f32) -> f32 {
    let room = TENTHS as f32 * 0.1;
    let top = 1.5 * room;
    let x = x.max(-top).min(top);
    x - x * x * x * (4.0 / 27.0 / (room * room))
}

/// The two filters' states on one side.
#[derive(Clone, Copy)]
#[repr(C)]
struct Side {
    one: [f32; 2],
    two: [f32; 2],
}
const EMPTY: Side = Side { one: [0.0; 2], two: [0.0; 2] };

/// What a block does the same way on both sides.
#[derive(Clone, Copy)]
struct Way {
    wet: f32,
    step: f32,
    gain: f32,
    gain_step: f32,
    damp: f32,
}

/// The samples of a side.
#[inline(never)]
fn pass<const ABOVE: bool>(samples: &mut [f32; FRAMES], state: &mut Side, coefficients: &[[f32; 6]; FRAMES / PART], way: Way) {
    let ([mut p, mut q], [mut r, mut s]) = (state.one, state.two);
    let Way { mut wet, step, mut gain, gain_step, damp } = way;
    gain *= FULL;
    let gain_step = gain_step * FULL;
    for (samples, c) in samples.chunks_exact_mut(PART).zip(coefficients) {
        let [a1, a2, a3, b1, b2, b3] = *c;
        for sample in samples {
            let dry = *sample;
            let x = soft::<ONE>(dry * (1.0 / FULL));
            let v3 = x - q;
            let v1 = a1 * p + a2 * v3;
            let v2 = q + a2 * p + a3 * v3;
            p = v1 + v1 - p;
            q = v2 + v2 - q;
            let x = if ABOVE { x - FLAT * v1 - v2 } else { v2 };
            let v3 = x - s;
            let v1 = b1 * r + b2 * v3;
            let v2 = s + b2 * r + b3 * v3;
            r = soft::<ROOM>(v1 + v1 - r);
            s = v2 + v2 - s;
            let y = if ABOVE { x - damp * v1 - v2 } else { v2 };
            wet += step;
            gain += gain_step;
            *sample = dry + (y * gain - dry) * wet;
        }
    }
    (state.one, state.two) = ([p, q], [r, s]);
}

/// A channel. All zeros is one that never ran.
#[repr(C)]
pub struct Channel {
    /// The knob as it is heard, where it goes, the blocks left.
    at: f32,
    target: f32,
    left: u32,
    /// How much of the filter there is, 0-1; 0 = not running.
    wet: f32,
    above: bool,
    sides: [Side; 2],
}

impl Channel {
    pub const NEW: Self = Self { at: CENTRE, target: CENTRE, left: 0, wet: 0.0, above: false, sides: [EMPTY; 2] };

    /// One block of a channel's sides, samples of the mixer in place. True if
    /// it did something.
    pub fn run(&mut self, on: bool, knob: f32, ring: f32, travel: Travel, hertz: f32, sides: &mut [&mut [f32; FRAMES]]) -> bool {
        if self.wet == 0.0 && !on {
            return false;
        }
        let knob = knob.max(0.0).min(127.0);
        if self.wet == 0.0 && !self.moving(knob) {
            // It comes in where the knob is.
            (self.at, self.target, self.left) = (knob, knob, 0);
        }
        if knob != self.target {
            (self.target, self.left) = (knob, GLIDE);
        }
        let from = self.at;
        if self.left > 0 {
            self.at += (self.target - self.at) / self.left as f32;
            self.left -= 1;
        }
        let to = self.at;
        let away = to - CENTRE;
        let middle = away.abs() < 0.5;
        let above = away > 0.0;
        if self.wet == 0.0 {
            if middle {
                return false;
            }
            self.above = above;
            self.sides = [EMPTY; 2];
        }
        // To the other side only from nothing.
        let there = on && !middle && above == self.above;
        let was = self.wet;
        self.wet = if there { (was + FADE).min(1.0) } else { (was - FADE).max(0.0) };
        // Past the middle it stays at its end while it goes.
        let hold = |knob: f32| if self.above { knob.max(CENTRE + 0.5) } else { knob.min(CENTRE - 0.5) };
        let (from, to) = (hold(from), hold(to));

        let parts = FRAMES / PART;
        let step = (self.wet - was) / FRAMES as f32;
        let damp = 1.0 / ring;
        let shut = if self.above { [1.0; 2] } else { [closing(from), closing(to)] };
        let gain_step = (shut[1] - shut[0]) / FRAMES as f32;
        let mut coefficients = [[0.0f32; 6]; FRAMES / PART];
        for (n, c) in coefficients.iter_mut().enumerate() {
            let knob = if from == to { to } else { from + (to - from) * (n + 1) as f32 / parts as f32 };
            let g = warp(cutoff(knob, travel).0, hertz);
            for (k, c) in [FLAT, damp].into_iter().zip(c.chunks_exact_mut(3)) {
                if let [a, b, d] = c {
                    *a = 1.0 / (1.0 + g * (g + k));
                    *b = g * *a;
                    *d = g * *b;
                }
            }
        }
        let way = Way { wet: was, step, gain: shut[0], gain_step, damp };
        for (samples, state) in sides.iter_mut().zip(self.sides.iter_mut()) {
            if self.above {
                pass::<true>(samples, state, &coefficients, way);
            } else {
                pass::<false>(samples, state, &coefficients, way);
            }
            // Never go on from a bad value.
            if !state.one.iter().chain(&state.two).all(|x| x.abs() < 1e3) {
                *state = EMPTY;
            }
        }
        true
    }

    fn moving(&self, knob: f32) -> bool {
        // On, but in the middle: it is following the knob already.
        self.left > 0 && self.target == knob
    }
}
