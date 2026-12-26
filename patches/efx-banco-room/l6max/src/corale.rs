//! CORALE: a light Roland/Boss-style chorus feeding a stereo plate reverb.
//!
//! Chorus: comune/coro.rs. Reverb: the published
//! figure-of-eight plate (J. Dattorro, "Effect Design, Part 1", JAES 1997)
//! with its own input diffusers for each side, so the width of the chorus
//! reaches the tail. Wet output only: the chorus is heard through the reverb.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub use super::coro::{MAX_RATE_HZ, MIN_RATE_HZ};
pub use super::lastra::{MAX_SIZE, MIN_SIZE};
use super::coro::Coro;
use super::lastra::{MOST_RATE, Plate};
use super::linea::{CHUNK, Chunk, Line, glide, over_chunk, scale, thin};
use super::math::{TWO_PI, clamp};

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
const _: () = assert!((MAX_PREDELAY_MS * 48.0) as usize + 2 * CHUNK < 16384);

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
    plate: Plate,
    pub current: Parameters,
    /// The mixer's sample rate: a second, a millisecond, and the input
    /// diffusers there.
    rate: f32,
    per_ms: f32,
    diff_l: [usize; 4],
    diff_r: [usize; 4],
    predelay: f32,
    wanted_predelay: f32,
    low_coef: f32,
    low: [f32; 2],
}

impl Corale {
    /// At `rate` samples a second.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        let here = |n: usize| (n as f32 * (rate / MOST_RATE) + 0.5) as usize;
        self.diff_l = DIFF_L.map(here);
        self.diff_r = DIFF_R.map(here);
        self.set_parameters(params);
        self.coro.init(params.chorus, rate);
        self.plate.init(rate, params.size);
        self.predelay = self.wanted_predelay;
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let t = clamp(params.low_cut, 0.0, 1.0);
        let w = TWO_PI * (20.0 + 480.0 * t * t) / self.rate;
        self.low_coef = w / (1.0 + w);
        self.wanted_predelay = clamp(params.predelay_ms, 0.0, MAX_PREDELAY_MS) * self.per_ms + 1.0;
        self.plate.set(params.decay, params.damping, params.size, params.modulation);
    }

    /// Many samples in place, a multiple of `CHUNK`.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        // Once a block: clearing memory is slow here.
        let mut work = [[0.0; CHUNK]; 3];
        for (left, right) in left.as_chunks_mut().0.iter_mut().zip(right.as_chunks_mut().0) {
            self.process_chunk(left, right, &mut work);
        }
    }

    fn process_chunk(&mut self, left: &mut Chunk, right: &mut Chunk, work: &mut [Chunk; 3]) {
        // ---- Chorus, low cut and predelay ----
        self.coro.process(left, right, self.current.chorus, self.current.rate_hz, work);
        let [in_l, in_r, spare] = work;
        thin(left, right, &mut self.low, self.low_coef);
        self.pre_l.write(left);
        self.pre_r.write(right);
        const SLOW: f32 = over_chunk(0.0003);
        let from = self.predelay;
        self.predelay = glide(from, self.wanted_predelay, SLOW);
        self.pre_l.read_moving(from, self.predelay, true, in_l);
        self.pre_r.read_moving(from, self.predelay, true, in_r);

        // ---- Reverb ----
        let (l, r) = (self.diff_l, self.diff_r);
        self.diff_l0.diffuse(in_l, l[0], 0.75);
        self.diff_l1.diffuse(in_l, l[1], 0.75);
        self.diff_l2.diffuse(in_l, l[2], 0.625);
        self.diff_l3.diffuse(in_l, l[3], 0.625);
        self.diff_r0.diffuse(in_r, r[0], 0.75);
        self.diff_r1.diffuse(in_r, r[1], 0.75);
        self.diff_r2.diffuse(in_r, r[2], 0.625);
        self.diff_r3.diffuse(in_r, r[3], 0.625);
        self.plate.process(in_l, Some(in_r), left, right, spare);
        scale(left, 0.6);
        scale(right, 0.6);
    }
}
