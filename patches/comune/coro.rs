//! Building blocks shared by CORALE and CORO DELAY (L6max Extended 0.9): a
//! delay line and a light Roland/Boss-style stereo chorus.
//!
//! The chorus is one short delay line per side, swept by a single triangle
//! LFO with the right side in opposite phase, mixed with the direct sound and
//! a little darker than it, as the bucket-brigade units do.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::clamp;

pub const MIN_RATE_HZ: f32 = 0.1;
pub const MAX_RATE_HZ: f32 = 3.0;

/// A delay line whose length is a power of two.
#[repr(C)]
pub struct Line<const N: usize> {
    buf: [f32; N],
    w: usize,
}

impl<const N: usize> Line<N> {
    const MASK: usize = N - 1;
    #[inline(always)]
    pub fn write(&mut self, x: f32) {
        self.buf[self.w] = x;
        self.w = (self.w + 1) & Self::MASK;
    }
    /// The sample written `d` samples ago (d >= 1).
    #[inline(always)]
    pub fn tap(&self, d: usize) -> f32 {
        self.buf[self.w.wrapping_sub(d) & Self::MASK]
    }
    #[inline(always)]
    pub fn read(&self, d: f32) -> f32 {
        let d = clamp(d, 1.0, (N - 2) as f32);
        let whole = d as usize;
        let frac = d - whole as f32;
        let a = self.tap(whole);
        let b = self.tap(whole + 1);
        a + (b - a) * frac
    }
    /// The same allpass at a whole number of samples (cheaper).
    #[inline(always)]
    pub fn diffuse(&mut self, x: f32, d: usize, g: f32) -> f32 {
        let delayed = self.tap(d);
        let v = x - g * delayed;
        self.write(v);
        delayed + g * v
    }
    /// Allpass around this line with delay `d` and coefficient `g`.
    #[inline(always)]
    pub fn allpass(&mut self, x: f32, d: f32, g: f32) -> f32 {
        let delayed = self.read(d);
        let v = x - g * delayed;
        self.write(v);
        delayed + g * v
    }
}

/// Sweep around the centre, in samples at 48 kHz (7 ms, up to 2.4 ms each way).
const CENTRE: f32 = 336.0;
const SWEEP: f32 = 115.0;

#[repr(C)]
pub struct Coro {
    left: Line<1024>,
    right: Line<1024>,
    tone_l: f32,
    tone_r: f32,
    /// LFO, 0..1.
    phase: f32,
    amount: f32,
    /// The mixer's sample rate; the sweep's centre and width there.
    rate: f32,
    centre: f32,
    sweep: f32,
}

impl Coro {
    /// At `rate` samples a second, 48000 at most.
    pub fn init(&mut self, amount: f32, rate: f32) {
        self.amount = clamp(amount, 0.0, 1.0);
        self.rate = rate;
        self.centre = CENTRE * (rate / 48000.0);
        self.sweep = SWEEP * (rate / 48000.0);
    }

    /// `amount` 0..=1 (0 = the input as it is).
    #[inline(always)]
    pub fn process(&mut self, left: f32, right: f32, amount: f32, rate_hz: f32) -> (f32, f32) {
        let away = clamp(amount, 0.0, 1.0) - self.amount;
        self.amount += if away.abs() < 1e-6 { away } else { 0.001 * away };
        self.phase += clamp(rate_hz, MIN_RATE_HZ, MAX_RATE_HZ) / self.rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let triangle = if self.phase < 0.5 { 4.0 * self.phase - 1.0 } else { 3.0 - 4.0 * self.phase };
        self.left.write(left);
        self.right.write(right);
        let swing = self.sweep * triangle;
        let wet_l = self.left.read(self.centre + swing);
        let wet_r = self.right.read(self.centre - swing);
        // About 7 kHz, one pole.
        self.tone_l += 0.6 * (wet_l - self.tone_l) + 1e-20;
        self.tone_r += 0.6 * (wet_r - self.tone_r) + 1e-20;
        let dry = 1.0 - 0.3 * self.amount;
        let wet = 0.7 * self.amount;
        (left * dry + self.tone_l * wet, right * dry + self.tone_r * wet)
    }
}
