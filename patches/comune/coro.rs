//! A light Roland/Boss-style stereo chorus, shared by CORALE and CORO DELAY
//! (L6max Extended 0.9).
//!
//! The chorus is one short delay line per side, swept by a single triangle
//! LFO with the right side in opposite phase, mixed with the direct sound and
//! a little darker than it, as the bucket-brigade units do.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::linea::{CHUNK, Chunk, Line, blend, darken, glide, over_chunk};
use super::math::clamp;

pub const MIN_RATE_HZ: f32 = 0.1;
pub const MAX_RATE_HZ: f32 = 3.0;

/// Sweep around the centre, in samples at 48 kHz (7 ms, up to 2.4 ms each way).
const CENTRE: f32 = 336.0;
const SWEEP: f32 = 115.0;

#[repr(C)]
pub struct Coro {
    left: Line<1024>,
    right: Line<1024>,
    tone: [f32; 2],
    /// LFO, 0..1, and where it had the lines at the end of the last chunk.
    phase: f32,
    swing: f32,
    amount: f32,
    /// A chunk in seconds; the sweep's centre and width at the mixer's rate.
    chunk_s: f32,
    centre: f32,
    sweep: f32,
}

impl Coro {
    /// At `rate` samples a second, 48000 at most.
    pub fn init(&mut self, amount: f32, rate: f32) {
        self.amount = clamp(amount, 0.0, 1.0);
        self.chunk_s = CHUNK as f32 / rate;
        self.centre = CENTRE * (rate / 48000.0);
        self.sweep = SWEEP * (rate / 48000.0);
        self.swing = -self.sweep;
    }

    /// In place; `amount` 0..=1 (0 = the input as it is).
    #[inline(never)]
    pub fn process(&mut self, left: &mut Chunk, right: &mut Chunk, amount: f32, rate_hz: f32, work: &mut [Chunk; 3]) {
        const QUICK: f32 = over_chunk(0.001);
        let from = self.amount;
        self.amount = glide(from, clamp(amount, 0.0, 1.0), QUICK);
        self.phase += clamp(rate_hz, MIN_RATE_HZ, MAX_RATE_HZ) * self.chunk_s;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let triangle = if self.phase < 0.5 { 4.0 * self.phase - 1.0 } else { 3.0 - 4.0 * self.phase };
        let (old, new) = (self.swing, self.sweep * triangle);
        self.swing = new;
        let [wet_l, wet_r, input] = work;
        self.left.write(left);
        self.right.write(right);
        self.left.read_moving(self.centre + old, self.centre + new, true, wet_l);
        self.right.read_moving(self.centre - old, self.centre - new, true, wet_r);
        // About 7 kHz, one pole.
        darken(wet_l, wet_r, &mut self.tone, 0.6);
        let dry = [1.0 - 0.3 * from, 1.0 - 0.3 * self.amount];
        let wet = [0.7 * from, 0.7 * self.amount];
        *input = *left;
        blend(left, false, input, dry, wet_l, wet);
        *input = *right;
        blend(right, false, input, dry, wet_r, wet);
    }
}
