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

/// Samples worked on at once: the LFOs' step, and shorter than every length of
/// the reverb, so that each part of it can go over the whole chunk.
pub const CHUNK: usize = 16;
pub type Chunk = [f32; CHUNK];

/// A length a line is read at, taken apart once and used until it changes.
#[derive(Clone, Copy)]
pub struct At {
    whole: usize,
    frac: f32,
}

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
    /// `read_at` for this length.
    #[inline(always)]
    pub fn at(d: f32) -> At {
        let d = clamp(d, 1.0, (N - 2) as f32);
        let whole = d as usize;
        At { whole, frac: d - whole as f32 }
    }
    #[inline(always)]
    pub fn read_at(&self, at: At) -> f32 {
        let a = self.tap(at.whole);
        let b = self.tap(at.whole + 1);
        a + (b - a) * at.frac
    }
    /// The same allpass at a whole number of samples (cheaper).
    #[inline(always)]
    pub fn diffuse(&mut self, x: f32, d: usize, g: f32) -> f32 {
        let delayed = self.tap(d);
        let v = x - g * delayed;
        self.write(v);
        delayed + g * v
    }
    #[inline(always)]
    pub fn allpass_at(&mut self, x: f32, at: At, g: f32) -> f32 {
        let delayed = self.read_at(at);
        let v = x - g * delayed;
        self.write(v);
        delayed + g * v
    }
    /// `CHUNK` samples in a row, read at this length (`CHUNK` at least).
    /// `after` 1 = each one after its own sample was written: write the chunk
    /// first, then the length is counted from there.
    #[inline(always)]
    pub fn read_chunk(&self, at: At, after: usize, out: &mut Chunk) {
        let mut from = self.w.wrapping_add(after).wrapping_sub(CHUNK * after).wrapping_sub(at.whole);
        let mut b = self.buf[from.wrapping_sub(1) & Self::MASK];
        for out in out {
            let a = self.buf[from & Self::MASK];
            *out = a + (b - a) * at.frac;
            b = a;
            from = from.wrapping_add(1);
        }
    }
    #[inline(always)]
    pub fn write_chunk(&mut self, x: &Chunk) {
        let mut w = self.w;
        for x in x {
            self.buf[w & Self::MASK] = *x;
            w += 1;
        }
        self.w = w & Self::MASK;
    }
    /// The allpass over a chunk in place.
    #[inline(always)]
    pub fn allpass_chunk(&mut self, x: &mut Chunk, at: At, g: f32) {
        let mut from = self.w.wrapping_sub(at.whole);
        let mut w = self.w;
        let mut b = self.buf[from.wrapping_sub(1) & Self::MASK];
        for x in x {
            let a = self.buf[from & Self::MASK];
            let delayed = a + (b - a) * at.frac;
            b = a;
            let v = *x - g * delayed;
            self.buf[w & Self::MASK] = v;
            *x = delayed + g * v;
            from = from.wrapping_add(1);
            w += 1;
        }
        self.w = w & Self::MASK;
    }
    /// `diffuse` over a chunk in place.
    #[inline(always)]
    pub fn diffuse_chunk(&mut self, x: &mut Chunk, d: usize, g: f32) {
        let mut w = self.w;
        for x in x {
            let delayed = self.buf[w.wrapping_sub(d) & Self::MASK];
            let v = *x - g * delayed;
            self.buf[w & Self::MASK] = v;
            *x = delayed + g * v;
            w += 1;
        }
        self.w = w & Self::MASK;
    }
    /// Add the tap `d` of the chunk just written, times `sign`.
    #[inline(always)]
    pub fn add_tap(&self, d: usize, sign: f32, out: &mut Chunk) {
        let mut from = self.w.wrapping_add(1).wrapping_sub(CHUNK).wrapping_sub(d);
        for out in out {
            *out += sign * self.buf[from & Self::MASK];
            from = from.wrapping_add(1);
        }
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
