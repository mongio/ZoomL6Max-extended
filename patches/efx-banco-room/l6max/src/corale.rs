//! CORALE: a light Roland/Boss-style chorus feeding a stereo plate reverb.
//!
//! Chorus: comune/coro.rs. Reverb: the published
//! figure-of-eight plate (J. Dattorro, "Effect Design, Part 1", JAES 1997)
//! with its own input diffusers for each side, so the width of the chorus
//! reaches the tail. Wet output only: the chorus is heard through the reverb.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub use super::coro::{MAX_RATE_HZ, MIN_RATE_HZ};
use super::coro::{At, CHUNK, Chunk, Coro, Line};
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

/// Every length of the tank at the size of now.
#[derive(Clone, Copy)]
#[repr(C)]
struct Lengths {
    ap1_l: At,
    d1_l: At,
    ap2_l: At,
    d2_l: At,
    ap1_r: At,
    d1_r: At,
    ap2_r: At,
    d2_r: At,
    /// The output taps, in the order they are summed.
    left: [usize; 7],
    right: [usize; 7],
}

const TAPS_L: [f32; 7] = [266.0, 2974.0, 1913.0, 1996.0, 1990.0, 187.0, 1066.0];
const TAPS_R: [f32; 7] = [353.0, 3627.0, 1228.0, 2673.0, 2111.0, 335.0, 121.0];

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
    // Worked out when a value changes, not at every sample.
    wanted_size: f32,
    wanted_predelay: f32,
    modulation: f32,
    decay: f32,
    damping: f32,
    pre: At,
    lengths: Lengths,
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
        self.pre = Line::<16384>::at(self.predelay);
        self.measure();
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let t = clamp(params.low_cut, 0.0, 1.0);
        let w = TWO_PI * (20.0 + 480.0 * t * t) / self.rate;
        self.low_coef = w / (1.0 + w);
        self.wanted_size = clamp(params.size, MIN_SIZE, MAX_SIZE);
        self.wanted_predelay = self.predelay_samples(params.predelay_ms);
        self.decay = 0.1 + 0.88 * clamp(params.decay, 0.0, 1.0);
        self.damping = clamp(params.damping, 0.0, 1.0) * 0.9;
        let modulation = clamp(params.modulation, 0.0, 1.0);
        if modulation != self.modulation {
            self.modulation = modulation;
            self.measure_moving();
        }
    }

    /// The size changed: every length again.
    #[inline(never)]
    fn measure(&mut self) {
        let s = self.size * self.scale;
        let k = |n: f32| ((n * s) as usize).max(1);
        let n = &mut self.lengths;
        n.d1_l = Line::<16384>::at(D1_L * s);
        n.ap2_l = Line::<8192>::at(AP2_L * s);
        n.d2_l = Line::<16384>::at(D2_L * s);
        n.d1_r = Line::<16384>::at(D1_R * s);
        n.ap2_r = Line::<8192>::at(AP2_R * s);
        n.d2_r = Line::<8192>::at(D2_R * s);
        n.left = TAPS_L.map(k);
        n.right = TAPS_R.map(k);
        self.measure_moving();
    }

    /// The two allpasses the LFOs move.
    #[inline(never)]
    fn measure_moving(&mut self) {
        let s = self.size * self.scale;
        let excursion = EXCURSION * s * self.modulation;
        self.lengths.ap1_l = Line::<2048>::at((AP1_L + EXCURSION) * s + excursion * self.lfo[0]);
        self.lengths.ap1_r = Line::<4096>::at((AP1_R + EXCURSION) * s + excursion * self.lfo[1]);
    }

    fn predelay_samples(&self, ms: f32) -> f32 {
        clamp(ms, 0.0, MAX_PREDELAY_MS) * self.per_ms + 1.0
    }

    /// Many samples in place, the same as one at a time: by chunks while no
    /// length is moving.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        // Once a block: clearing memory is slow here.
        let mut work = [[0.0; CHUNK]; 2];
        for (left, right) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)) {
            let still = self.tick & (CHUNK as u32 - 1) == 0 && self.predelay == self.wanted_predelay
                && self.size == self.wanted_size;
            if let (true, Ok(left), Ok(right)) =
                (still, <&mut Chunk>::try_from(&mut *left), <&mut Chunk>::try_from(&mut *right))
            {
                self.process_chunk(left, right, &mut work);
                continue;
            }
            for (left, right) in left.iter_mut().zip(right.iter_mut()) {
                (*left, *right) = self.process_sample(*left, *right);
            }
        }
    }

    fn process_chunk(&mut self, left: &mut Chunk, right: &mut Chunk, work: &mut [Chunk; 2]) {
        let [from_right, from_left] = work;
        // ---- Chorus and low cut ----
        for (left, right) in left.iter_mut().zip(right.iter_mut()) {
            let (l, r) = (audio_input(*left), audio_input(*right));
            let (l, r) = self.coro.process(l, r, self.current.chorus, self.current.rate_hz);
            self.low_l += self.low_coef * (l - self.low_l) + 1e-20;
            self.low_r += self.low_coef * (r - self.low_r) + 1e-20;
            (*left, *right) = (l - self.low_l, r - self.low_r);
        }
        self.pre_l.write_chunk(left);
        self.pre_r.write_chunk(right);
        self.pre_l.read_chunk(self.pre, 1, left);
        self.pre_r.read_chunk(self.pre, 1, right);

        // ---- Reverb ----
        let (l, r) = (self.diff_l, self.diff_r);
        self.diff_l0.diffuse_chunk(left, l[0], 0.75);
        self.diff_l1.diffuse_chunk(left, l[1], 0.75);
        self.diff_l2.diffuse_chunk(left, l[2], 0.625);
        self.diff_l3.diffuse_chunk(left, l[3], 0.625);
        self.diff_r0.diffuse_chunk(right, r[0], 0.75);
        self.diff_r1.diffuse_chunk(right, r[1], 0.75);
        self.diff_r2.diffuse_chunk(right, r[2], 0.625);
        self.diff_r3.diffuse_chunk(right, r[3], 0.625);
        self.step_lfos();
        self.tick = self.tick.wrapping_add(CHUNK as u32);
        let n = self.lengths;
        let (decay, damping) = (self.decay, self.damping);
        let dd1 = 0.70;
        let dd2 = clamp(decay + 0.15, 0.25, 0.5);
        self.d2_r.read_chunk(n.d2_r, 0, from_right);
        self.d2_l.read_chunk(n.d2_l, 0, from_left);

        // Left branch.
        for (t, v) in from_right.iter_mut().zip(left.iter()) {
            *t = *v + decay * *t;
        }
        let t = &mut *from_right;
        self.ap1_l.allpass_chunk(t, n.ap1_l, -dd1);
        self.d1_l.write_chunk(t);
        self.d1_l.read_chunk(n.d1_l, 1, t);
        for t in t.iter_mut() {
            self.damp_l = *t * (1.0 - damping) + self.damp_l * damping + 1e-20;
            *t = self.damp_l * decay;
        }
        self.ap2_l.allpass_chunk(t, n.ap2_l, dd2);
        self.d2_l.write_chunk(t);

        // Right branch.
        for (t, v) in from_left.iter_mut().zip(right.iter()) {
            *t = *v + decay * *t;
        }
        let t = &mut *from_left;
        self.ap1_r.allpass_chunk(t, n.ap1_r, -dd1);
        self.d1_r.write_chunk(t);
        self.d1_r.read_chunk(n.d1_r, 1, t);
        for t in t.iter_mut() {
            self.damp_r = *t * (1.0 - damping) + self.damp_r * damping + 1e-20;
            *t = self.damp_r * decay;
        }
        self.ap2_r.allpass_chunk(t, n.ap2_r, dd2);
        self.d2_r.write_chunk(t);

        // Output taps.
        let (rv_l, rv_r) = (from_right, from_left);
        (*rv_l, *rv_r) = ([-0.0; CHUNK], [-0.0; CHUNK]);
        let k = &n.left;
        self.d1_r.add_tap(k[0], 1.0, rv_l);
        self.d1_r.add_tap(k[1], 1.0, rv_l);
        self.ap2_r.add_tap(k[2], -1.0, rv_l);
        self.d2_r.add_tap(k[3], 1.0, rv_l);
        self.d1_l.add_tap(k[4], -1.0, rv_l);
        self.ap2_l.add_tap(k[5], -1.0, rv_l);
        self.d2_l.add_tap(k[6], -1.0, rv_l);
        let k = &n.right;
        self.d1_l.add_tap(k[0], 1.0, rv_r);
        self.d1_l.add_tap(k[1], 1.0, rv_r);
        self.ap2_l.add_tap(k[2], -1.0, rv_r);
        self.d2_l.add_tap(k[3], 1.0, rv_r);
        self.d1_r.add_tap(k[4], -1.0, rv_r);
        self.ap2_r.add_tap(k[5], -1.0, rv_r);
        self.d2_r.add_tap(k[6], -1.0, rv_r);
        for i in 0..CHUNK {
            let (l, r) = (rv_l[i] * 0.6, rv_r[i] * 0.6);
            let fine = abs(l) < 8.0 && abs(r) < 8.0;
            (left[i], right[i]) = if fine { (l, r) } else { (0.0, 0.0) };
        }
    }

    /// Slow LFOs for the tank allpasses, a step every 16 samples.
    #[inline(never)]
    fn step_lfos(&mut self) {
        const RATES: [f32; 2] = [0.5, 0.31];
        for ((phase, value), rate) in self.lfo_phase.iter_mut().zip(self.lfo.iter_mut()).zip(RATES) {
            *phase += 16.0 * TWO_PI * rate / self.rate;
            if *phase > TWO_PI {
                *phase -= TWO_PI;
            }
            *value = sin(*phase);
        }
        self.measure_moving();
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let left = audio_input(left);
        let right = audio_input(right);
        let resized = self.size != self.wanted_size;
        if resized {
            self.size = glide(self.size, self.wanted_size, 0.0002);
        }
        if self.predelay != self.wanted_predelay {
            self.predelay = glide(self.predelay, self.wanted_predelay, 0.0003);
            self.pre = Line::<16384>::at(self.predelay);
        }

        let (l, r) = self.coro.process(left, right, self.current.chorus, self.current.rate_hz);

        // ---- Low cut and predelay ----
        self.low_l += self.low_coef * (l - self.low_l) + 1e-20;
        self.low_r += self.low_coef * (r - self.low_r) + 1e-20;
        self.pre_l.write(l - self.low_l);
        self.pre_r.write(r - self.low_r);
        let mut vl = self.pre_l.read_at(self.pre);
        let mut vr = self.pre_r.read_at(self.pre);

        // ---- Reverb ----
        vl = self.diff_l0.diffuse(vl, self.diff_l[0], 0.75);
        vl = self.diff_l1.diffuse(vl, self.diff_l[1], 0.75);
        vl = self.diff_l2.diffuse(vl, self.diff_l[2], 0.625);
        vl = self.diff_l3.diffuse(vl, self.diff_l[3], 0.625);
        vr = self.diff_r0.diffuse(vr, self.diff_r[0], 0.75);
        vr = self.diff_r1.diffuse(vr, self.diff_r[1], 0.75);
        vr = self.diff_r2.diffuse(vr, self.diff_r[2], 0.625);
        vr = self.diff_r3.diffuse(vr, self.diff_r[3], 0.625);

        if self.tick & 15 == 0 {
            self.step_lfos();
        }
        self.tick = self.tick.wrapping_add(1);
        if resized {
            self.measure();
        }
        let decay = self.decay;
        let damping = self.damping;
        let dd1 = 0.70;
        let dd2 = clamp(decay + 0.15, 0.25, 0.5);

        let n = &self.lengths;
        let from_right = self.d2_r.read_at(n.d2_r);
        let from_left = self.d2_l.read_at(n.d2_l);

        // Left branch.
        let mut t = vl + decay * from_right;
        t = self.ap1_l.allpass_at(t, n.ap1_l, -dd1);
        self.d1_l.write(t);
        let t = self.d1_l.read_at(n.d1_l);
        self.damp_l = t * (1.0 - damping) + self.damp_l * damping + 1e-20;
        let t = self.ap2_l.allpass_at(self.damp_l * decay, n.ap2_l, dd2);
        self.d2_l.write(t);

        // Right branch.
        let mut t = vr + decay * from_left;
        t = self.ap1_r.allpass_at(t, n.ap1_r, -dd1);
        self.d1_r.write(t);
        let t = self.d1_r.read_at(n.d1_r);
        self.damp_r = t * (1.0 - damping) + self.damp_r * damping + 1e-20;
        let t = self.ap2_r.allpass_at(self.damp_r * decay, n.ap2_r, dd2);
        self.d2_r.write(t);

        // Output taps.
        let k = &n.left;
        let rv_l = self.d1_r.tap(k[0]) + self.d1_r.tap(k[1]) - self.ap2_r.tap(k[2]) + self.d2_r.tap(k[3])
            - self.d1_l.tap(k[4])
            - self.ap2_l.tap(k[5])
            - self.d2_l.tap(k[6]);
        let k = &n.right;
        let rv_r = self.d1_l.tap(k[0]) + self.d1_l.tap(k[1]) - self.ap2_l.tap(k[2]) + self.d2_l.tap(k[3])
            - self.d1_r.tap(k[4])
            - self.ap2_r.tap(k[5])
            - self.d2_r.tap(k[6]);
        let rv_l = rv_l * 0.6;
        let rv_r = rv_r * 0.6;

        if abs(rv_l) < 8.0 && abs(rv_r) < 8.0 {
            (rv_l, rv_r)
        } else {
            (0.0, 0.0)
        }
    }
}
