//! CORALE: a light Roland/Boss-style chorus feeding a stereo plate reverb.
//!
//! Chorus: comune/coro.rs. Reverb: the published
//! figure-of-eight plate (J. Dattorro, "Effect Design, Part 1", JAES 1997)
//! with its own input diffusers for each side, so the width of the chorus
//! reaches the tail. Wet output only: the chorus is heard through the reverb.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub use super::coro::{MAX_RATE_HZ, MIN_RATE_HZ};
use super::coro::{Coro, Line};
use super::math::{abs, audio_input, clamp, sin, TWO_PI};

/// The fastest rate: the lines are long enough for it.
const MOST_RATE: f32 = 48000.0;
/// Dattorro's lengths were given at 29761 Hz.
const REFERENCE: f32 = 29761.0;
const MOST_SCALE: f32 = MOST_RATE / REFERENCE;
pub const MIN_SIZE: f32 = 0.5;
pub const MAX_SIZE: f32 = 1.5;
pub const MAX_PREDELAY_MS: f32 = 250.0;

#[derive(Clone, Copy)]
pub struct Parameters {
    /// Chorus amount, 0..=1.
    pub chorus: f32,
    /// Chorus speed, Hz.
    pub rate_hz: f32,
    /// Reverb decay, 0..=1.
    pub decay: f32,
    /// High-frequency damping, 0 (bright) ..= 1 (dark).
    pub damping: f32,
    /// Reverb size, MIN_SIZE..=MAX_SIZE.
    pub size: f32,
    pub predelay_ms: f32,
    /// Low cut before the reverb, 0 (about 20 Hz) ..= 1 (about 500 Hz).
    pub low_cut: f32,
    /// Tank modulation, 0..=1.
    pub modulation: f32,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            chorus: 0.5,
            rate_hz: 0.6,
            decay: 0.65,
            damping: 0.35,
            size: 1.0,
            predelay_ms: 15.0,
            low_cut: 0.3,
            modulation: 0.3,
        }
    }
}

// Input diffusers: Dattorro's four at 48 kHz, and slightly different ones for
// the right side.
const DIFF_L: [usize; 4] = [229, 173, 611, 447];
const DIFF_R: [usize; 4] = [241, 181, 587, 461];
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
pub struct Corale {
    coro: Coro,
    pre_l: Line<16384>,
    pre_r: Line<16384>,
    diff_l0: Line<512>,
    diff_l1: Line<512>,
    diff_l2: Line<1024>,
    diff_l3: Line<1024>,
    diff_r0: Line<512>,
    diff_r1: Line<512>,
    diff_r2: Line<1024>,
    diff_r3: Line<1024>,
    ap1_l: Line<2048>,
    d1_l: Line<16384>,
    ap2_l: Line<8192>,
    d2_l: Line<16384>,
    ap1_r: Line<4096>,
    d1_r: Line<16384>,
    ap2_r: Line<8192>,
    d2_r: Line<8192>,
    pub current: Parameters,
    /// The mixer's sample rate: a second, a millisecond, against Dattorro's,
    /// and the input diffusers there.
    rate: f32,
    per_ms: f32,
    scale: f32,
    diff_l: [usize; 4],
    diff_r: [usize; 4],
    size: f32,
    predelay: f32,
    low_coef: f32,
    low_l: f32,
    low_r: f32,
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
const _: () = assert!((MAX_PREDELAY_MS * 48.0) as usize + 4 < 16384);

/// One smoothing step towards `target`, landing on it when close.
#[inline(always)]
fn glide(current: f32, target: f32, k: f32) -> f32 {
    let d = target - current;
    if d > -1e-6 && d < 1e-6 { target } else { current + d * k }
}

impl Corale {
    /// At `rate` samples a second.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        self.scale = rate / REFERENCE;
        let here = |n: usize| (n as f32 * (rate / MOST_RATE) + 0.5) as usize;
        self.diff_l = DIFF_L.map(here);
        self.diff_r = DIFF_R.map(here);
        self.set_parameters(params);
        self.coro.init(params.chorus, rate);
        self.size = clamp(params.size, MIN_SIZE, MAX_SIZE);
        self.predelay = self.predelay_samples(params.predelay_ms);
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let t = clamp(params.low_cut, 0.0, 1.0);
        let w = TWO_PI * (20.0 + 480.0 * t * t) / self.rate;
        self.low_coef = w / (1.0 + w);
    }

    fn predelay_samples(&self, ms: f32) -> f32 {
        clamp(ms, 0.0, MAX_PREDELAY_MS) * self.per_ms + 1.0
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let left = audio_input(left);
        let right = audio_input(right);
        let p = self.current;
        self.size = glide(self.size, clamp(p.size, MIN_SIZE, MAX_SIZE), 0.0002);
        self.predelay = glide(self.predelay, self.predelay_samples(p.predelay_ms), 0.0003);

        let (l, r) = self.coro.process(left, right, p.chorus, p.rate_hz);

        // ---- Low cut and predelay ----
        self.low_l += self.low_coef * (l - self.low_l) + 1e-20;
        self.low_r += self.low_coef * (r - self.low_r) + 1e-20;
        self.pre_l.write(l - self.low_l);
        self.pre_r.write(r - self.low_r);
        let mut vl = self.pre_l.read(self.predelay);
        let mut vr = self.pre_r.read(self.predelay);

        // ---- Reverb ----
        vl = self.diff_l0.diffuse(vl, self.diff_l[0], 0.75);
        vl = self.diff_l1.diffuse(vl, self.diff_l[1], 0.75);
        vl = self.diff_l2.diffuse(vl, self.diff_l[2], 0.625);
        vl = self.diff_l3.diffuse(vl, self.diff_l[3], 0.625);
        vr = self.diff_r0.diffuse(vr, self.diff_r[0], 0.75);
        vr = self.diff_r1.diffuse(vr, self.diff_r[1], 0.75);
        vr = self.diff_r2.diffuse(vr, self.diff_r[2], 0.625);
        vr = self.diff_r3.diffuse(vr, self.diff_r[3], 0.625);

        // Slow LFOs for the tank allpasses, updated every 16 samples.
        if self.tick & 15 == 0 {
            const RATES: [f32; 2] = [0.5, 0.31];
            for ((phase, value), rate) in self.lfo_phase.iter_mut().zip(self.lfo.iter_mut()).zip(RATES) {
                *phase += 16.0 * TWO_PI * rate / self.rate;
                if *phase > TWO_PI {
                    *phase -= TWO_PI;
                }
                *value = sin(*phase);
            }
        }
        self.tick = self.tick.wrapping_add(1);
        let s = self.size * self.scale;
        let excursion = EXCURSION * s * clamp(p.modulation, 0.0, 1.0);
        let decay = 0.1 + 0.88 * clamp(p.decay, 0.0, 1.0);
        let damping = clamp(p.damping, 0.0, 1.0) * 0.9;
        let dd1 = 0.70;
        let dd2 = clamp(decay + 0.15, 0.25, 0.5);

        let from_right = self.d2_r.read(D2_R * s);
        let from_left = self.d2_l.read(D2_L * s);

        // Left branch.
        let mut t = vl + decay * from_right;
        t = self.ap1_l.allpass(t, (AP1_L + EXCURSION) * s + excursion * self.lfo[0], -dd1);
        self.d1_l.write(t);
        let t = self.d1_l.read(D1_L * s);
        self.damp_l = t * (1.0 - damping) + self.damp_l * damping + 1e-20;
        let t = self.ap2_l.allpass(self.damp_l * decay, AP2_L * s, dd2);
        self.d2_l.write(t);

        // Right branch.
        let mut t = vr + decay * from_left;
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

        if abs(rv_l) < 8.0 && abs(rv_r) < 8.0 {
            (rv_l, rv_r)
        } else {
            (0.0, 0.0)
        }
    }
}
