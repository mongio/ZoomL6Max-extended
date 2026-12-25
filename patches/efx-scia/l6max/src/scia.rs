//! SCIA: a delay feeding a dense plate-style reverb, with one MIX control
//! that moves from delay only, through echoes dissolving into the reverb,
//! to reverb only.
//!
//! MIX (0..1):
//! - 0: only the delay is heard;
//! - towards the middle: the echoes go more and more into the reverb;
//! - 1: the reverb takes the send signal directly and the delay is gone.
//!
//! The reverb follows the published figure-of-eight plate topology
//! (J. Dattorro, "Effect Design, Part 1", JAES 1997): four input diffusers
//! and two cross-coupled tank branches with modulated allpasses, damping and
//! output taps, scaled to the mixer's rate and by the DIMENSIONE control.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::{abs, audio_input, clamp, cos, exp2, sin, soft_clip, TWO_PI};

/// The fastest rate: the lines are long enough for it.
const MOST_RATE: f32 = 48000.0;
pub const MAX_TIME_MS: f32 = 2000.0;
pub const MIN_TIME_MS: f32 = 20.0;
/// Delay ring in samples (16-bit stereo).
const DL_RING: usize = 96_512;
const I16_SCALE: f32 = 32767.0;
const I16_INV: f32 = 1.0 / 32767.0;

/// Dattorro's lengths were given at 29761 Hz.
const REFERENCE: f32 = 29761.0;
const MOST_SCALE: f32 = MOST_RATE / REFERENCE;
pub const MIN_SIZE: f32 = 0.5;
pub const MAX_SIZE: f32 = 1.5;

/// A delay line whose length is a power of two.
#[repr(C)]
struct Line<const N: usize> {
    buf: [f32; N],
    w: usize,
}

impl<const N: usize> Line<N> {
    const MASK: usize = N - 1;
    #[inline(always)]
    fn write(&mut self, x: f32) {
        self.buf[self.w] = x;
        self.w = (self.w + 1) & Self::MASK;
    }
    /// The sample written `d` samples ago (d >= 1).
    #[inline(always)]
    fn tap(&self, d: usize) -> f32 {
        self.buf[self.w.wrapping_sub(d) & Self::MASK]
    }
    #[inline(always)]
    fn read(&self, d: f32) -> f32 {
        let d = clamp(d, 1.0, (N - 2) as f32);
        let whole = d as usize;
        let frac = d - whole as f32;
        let a = self.tap(whole);
        let b = self.tap(whole + 1);
        a + (b - a) * frac
    }
    /// Allpass around this line with delay `d` and coefficient `g`.
    #[inline(always)]
    fn allpass(&mut self, x: f32, d: f32, g: f32) -> f32 {
        let delayed = self.read(d);
        let v = x - g * delayed;
        self.write(v);
        delayed + g * v
    }
}

#[derive(Clone, Copy)]
pub struct Parameters {
    pub time_ms: f32,
    /// Delay feedback, 0..=1.
    pub feedback: f32,
    /// Tone of the echoes, 0 (dark) ..= 1 (bright).
    pub tone: f32,
    /// Reverb decay, 0..=1.
    pub decay: f32,
    /// Reverb damping, 0 (bright) ..= 1 (dark).
    pub damping: f32,
    /// Reverb size, MIN_SIZE..=MAX_SIZE.
    pub size: f32,
    /// Tank modulation, 0..=1.
    pub modulation: f32,
    /// Crossfade, 0 (delay) ..= 1 (reverb).
    pub mix: f32,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            time_ms: 375.0,
            feedback: 0.45,
            tone: 0.6,
            decay: 0.7,
            damping: 0.35,
            size: 1.0,
            modulation: 0.4,
            mix: 0.5,
        }
    }
}

// Base lengths at 29761 Hz.
const IN_DIFF: [f32; 4] = [142.0, 107.0, 379.0, 277.0];
const AP1_L: f32 = 672.0;
const D1_L: f32 = 4453.0;
const AP2_L: f32 = 1800.0;
const D2_L: f32 = 3720.0;
const AP1_R: f32 = 908.0;
const D1_R: f32 = 4217.0;
const AP2_R: f32 = 2656.0;
const D2_R: f32 = 3163.0;
const EXCURSION: f32 = 16.0;

#[repr(C)]
pub struct Scia {
    dl_l: [i16; DL_RING],
    dl_r: [i16; DL_RING],
    diff0: Line<512>,
    diff1: Line<512>,
    diff2: Line<1024>,
    diff3: Line<1024>,
    ap1_l: Line<2048>,
    d1_l: Line<16384>,
    ap2_l: Line<8192>,
    d2_l: Line<16384>,
    ap1_r: Line<4096>,
    d1_r: Line<16384>,
    ap2_r: Line<8192>,
    d2_r: Line<8192>,
    dl_write: usize,
    pub current: Parameters,
    /// The mixer's sample rate: a second, a millisecond, against Dattorro's.
    rate: f32,
    per_ms: f32,
    scale: f32,
    // Smoothed values.
    delay_len: f32,
    feedback: f32,
    mix: f32,
    size: f32,
    tone_coef: f32,
    tone_l: f32,
    tone_r: f32,
    hp_l: f32,
    hp_r: f32,
    damp_l: f32,
    damp_r: f32,
    lfo_phase: [f32; 2],
    lfo: [f32; 2],
    tick: u32,
}

const _: () = assert!((D1_L * MOST_SCALE * MAX_SIZE) as usize + 64 < 16384);
const _: () = assert!((D2_L * MOST_SCALE * MAX_SIZE) as usize + 64 < 16384);
const _: () = assert!((D1_R * MOST_SCALE * MAX_SIZE) as usize + 64 < 16384);
const _: () = assert!((D2_R * MOST_SCALE * MAX_SIZE) as usize + 64 < 8192);
const _: () = assert!((AP2_L * MOST_SCALE * MAX_SIZE) as usize + 64 < 8192);
const _: () = assert!((AP2_R * MOST_SCALE * MAX_SIZE) as usize + 64 < 8192);
const _: () = assert!(((AP1_L + EXCURSION) * MOST_SCALE * MAX_SIZE) as usize + 64 < 2048);
const _: () = assert!(((AP1_R + EXCURSION) * MOST_SCALE * MAX_SIZE) as usize + 64 < 4096);
const _: () = assert!((IN_DIFF[2] * MOST_SCALE) as usize + 4 < 1024);
const _: () = assert!((IN_DIFF[0] * MOST_SCALE) as usize + 4 < 512);

/// One smoothing step towards `target`, landing on it when close.
#[inline(always)]
fn glide(current: f32, target: f32, k: f32) -> f32 {
    let d = target - current;
    if d > -1e-6 && d < 1e-6 { target } else { current + d * k }
}

#[inline(always)]
fn to_i16(x: f32) -> i16 {
    let v = clamp(x, -1.0, 1.0) * I16_SCALE;
    (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i16
}

impl Scia {
    /// At `rate` samples a second.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        self.scale = rate / REFERENCE;
        self.set_parameters(params);
        self.delay_len = self.delay_samples(params.time_ms);
        self.feedback = params.feedback;
        self.mix = params.mix;
        self.size = clamp(params.size, MIN_SIZE, MAX_SIZE);
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let t = clamp(params.tone, 0.0, 1.0);
        let cutoff = 900.0 * exp2(t * 4.15);
        let w = TWO_PI * cutoff / self.rate;
        self.tone_coef = clamp(w / (1.0 + w), 0.0, 1.0);
    }

    fn delay_samples(&self, ms: f32) -> f32 {
        clamp(ms, MIN_TIME_MS, MAX_TIME_MS) * self.per_ms
    }

    #[inline(always)]
    fn dl_read(ring: &[i16; DL_RING], write: usize, delay: f32) -> f32 {
        let delay = clamp(delay, 1.0, (DL_RING - 4) as f32);
        let whole = delay as usize;
        let frac = delay - whole as f32;
        let a = (write + DL_RING - whole) % DL_RING;
        let b = (a + DL_RING - 1) % DL_RING;
        let sa = ring[a] as f32;
        let sb = ring[b] as f32;
        (sa + (sb - sa) * frac) * I16_INV
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let left = audio_input(left);
        let right = audio_input(right);
        let p = self.current;

        // Smoothing (it lands on the target, so a knob at 0 never leaves
        // denormal values behind: on the computer they tripled the cost).
        self.delay_len = glide(self.delay_len, self.delay_samples(p.time_ms), 0.0002);
        self.feedback = glide(self.feedback, clamp(p.feedback, 0.0, 1.0), 0.001);
        self.mix = glide(self.mix, clamp(p.mix, 0.0, 1.0), 0.001);
        self.size = glide(self.size, clamp(p.size, MIN_SIZE, MAX_SIZE), 0.0002);

        // ---- Delay ----
        let echo_l = Self::dl_read(&self.dl_l, self.dl_write, self.delay_len);
        let echo_r = Self::dl_read(&self.dl_r, self.dl_write, self.delay_len);
        self.tone_l += self.tone_coef * (echo_l - self.tone_l) + 1e-20;
        self.tone_r += self.tone_coef * (echo_r - self.tone_r) + 1e-20;
        const HP: f32 = 0.9948;
        let fl = self.tone_l - self.hp_l;
        self.hp_l = self.hp_l * HP + self.tone_l * (1.0 - HP);
        let fr = self.tone_r - self.hp_r;
        self.hp_r = self.hp_r * HP + self.tone_r * (1.0 - HP);
        let fb = self.feedback;
        self.dl_l[self.dl_write] = to_i16(soft_clip(left + fb * fl));
        self.dl_r[self.dl_write] = to_i16(soft_clip(right + fb * fr));
        self.dl_write += 1;
        if self.dl_write >= DL_RING {
            self.dl_write = 0;
        }

        // ---- Crossfade law ----
        let x = self.mix;
        // Equal-power output blend.
        let angle = x * (TWO_PI * 0.25);
        let out_delay = cos(angle);
        let out_reverb = sin(angle);
        // Reverb input: echoes in the first half, the send signal joins in
        // the second half while the echoes leave.
        let echoes_in = clamp(2.0 - 2.0 * x, 0.0, 1.0);
        let dry_in = clamp(2.0 * x - 1.0, 0.0, 1.0);
        let rv_in = 0.5 * (echoes_in * (echo_l + echo_r) + dry_in * (left + right));

        // ---- Reverb ----
        let s = self.size * self.scale;
        // Input diffusion (fixed lengths).
        let mut v = rv_in;
        v = self.diff0.allpass(v, IN_DIFF[0] * self.scale, 0.75);
        v = self.diff1.allpass(v, IN_DIFF[1] * self.scale, 0.75);
        v = self.diff2.allpass(v, IN_DIFF[2] * self.scale, 0.625);
        v = self.diff3.allpass(v, IN_DIFF[3] * self.scale, 0.625);

        // Slow LFOs for the tank allpasses, updated every 16 samples.
        if self.tick & 15 == 0 {
            const RATES: [f32; 2] = [0.5, 0.31];
            for k in 0..2 {
                self.lfo_phase[k] += 16.0 * TWO_PI * RATES[k] / self.rate;
                if self.lfo_phase[k] > TWO_PI {
                    self.lfo_phase[k] -= TWO_PI;
                }
                self.lfo[k] = sin(self.lfo_phase[k]);
            }
        }
        self.tick = self.tick.wrapping_add(1);
        let excursion = EXCURSION * s * clamp(p.modulation, 0.0, 1.0);

        let decay = 0.1 + 0.88 * clamp(p.decay, 0.0, 1.0);
        let damping = clamp(p.damping, 0.0, 1.0) * 0.9;
        let dd1 = 0.70;
        let dd2 = clamp(decay + 0.15, 0.25, 0.5);

        let from_right = self.d2_r.read(D2_R * s);
        let from_left = self.d2_l.read(D2_L * s);

        // Left branch.
        let mut t = v + decay * from_right;
        t = self.ap1_l.allpass(t, (AP1_L + EXCURSION) * s + excursion * self.lfo[0], -dd1);
        self.d1_l.write(t);
        let t = self.d1_l.read(D1_L * s);
        self.damp_l = t * (1.0 - damping) + self.damp_l * damping + 1e-20;
        let t = self.ap2_l.allpass(self.damp_l * decay, AP2_L * s, dd2);
        self.d2_l.write(t);

        // Right branch.
        let mut t = v + decay * from_left;
        t = self.ap1_r.allpass(t, (AP1_R + EXCURSION) * s + excursion * self.lfo[1], -dd1);
        self.d1_r.write(t);
        let t = self.d1_r.read(D1_R * s);
        self.damp_r = t * (1.0 - damping) + self.damp_r * damping + 1e-20;
        let t = self.ap2_r.allpass(self.damp_r * decay, AP2_R * s, dd2);
        self.d2_r.write(t);

        // Output taps.
        let k = |n: f32| ((n * s) as usize).max(1);
        let rv_l = self.d1_r.tap(k(266.0)) + self.d1_r.tap(k(2974.0)) - self.ap2_r.tap(k(1913.0))
            + self.d2_r.tap(k(1996.0))
            - self.d1_l.tap(k(1990.0))
            - self.ap2_l.tap(k(187.0))
            - self.d2_l.tap(k(1066.0));
        let rv_r = self.d1_l.tap(k(353.0)) + self.d1_l.tap(k(3627.0)) - self.ap2_l.tap(k(1228.0))
            + self.d2_l.tap(k(2673.0))
            - self.d1_r.tap(k(2111.0))
            - self.ap2_r.tap(k(335.0))
            - self.d2_r.tap(k(121.0));
        let rv_l = rv_l * 0.6;
        let rv_r = rv_r * 0.6;

        let out_l = out_delay * echo_l + out_reverb * rv_l;
        let out_r = out_delay * echo_r + out_reverb * rv_r;
        if abs(out_l) < 8.0 && abs(out_r) < 8.0 {
            (out_l, out_r)
        } else {
            (0.0, 0.0)
        }
    }
}
