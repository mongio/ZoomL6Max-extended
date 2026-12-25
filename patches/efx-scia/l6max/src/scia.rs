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

/// Samples worked on at once: the LFOs' step, and shorter than every length of
/// the reverb, so that each part of it can go over the whole chunk.
const CHUNK: usize = 16;
type Chunk = [f32; CHUNK];

/// A length a line is read at, taken apart once and used until it changes.
#[derive(Clone, Copy)]
struct At {
    whole: usize,
    frac: f32,
}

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
    /// `read` at this length.
    #[inline(always)]
    fn at(d: f32) -> At {
        let d = clamp(d, 1.0, (N - 2) as f32);
        let whole = d as usize;
        At { whole, frac: d - whole as f32 }
    }
    #[inline(always)]
    fn read(&self, at: At) -> f32 {
        let a = self.tap(at.whole);
        let b = self.tap(at.whole + 1);
        a + (b - a) * at.frac
    }
    /// `CHUNK` samples in a row, read at this length (`CHUNK` at least).
    /// `after` 1 = each one after its own sample was written: write the chunk
    /// first, then the length is counted from there.
    #[inline(always)]
    fn read_chunk(&self, at: At, after: usize, out: &mut Chunk) {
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
    fn write_chunk(&mut self, x: &Chunk) {
        let mut w = self.w;
        for x in x {
            self.buf[w & Self::MASK] = *x;
            w += 1;
        }
        self.w = w & Self::MASK;
    }
    /// The allpass over a chunk in place.
    #[inline(always)]
    fn allpass_chunk(&mut self, x: &mut Chunk, at: At, g: f32) {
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
    /// Add the tap `d` of the chunk just written, times `sign`.
    #[inline(always)]
    fn add_tap(&self, d: usize, sign: f32, out: &mut Chunk) {
        let mut from = self.w.wrapping_add(1).wrapping_sub(CHUNK).wrapping_sub(d);
        for out in out {
            *out += sign * self.buf[from & Self::MASK];
            from = from.wrapping_add(1);
        }
    }
    /// Allpass around this line with delay `d` and coefficient `g`.
    #[inline(always)]
    fn allpass(&mut self, x: f32, at: At, g: f32) -> f32 {
        let delayed = self.read(at);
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

/// What MIX gives: the two outputs, the echoes and the send into the reverb.
#[derive(Clone, Copy)]
#[repr(C)]
struct Blend {
    delay: f32,
    reverb: f32,
    echoes: f32,
    dry: f32,
}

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
    // Worked out when a value changes, not at every sample: this used to be
    // most of the cost.
    wanted_delay: f32,
    wanted_feedback: f32,
    wanted_mix: f32,
    wanted_size: f32,
    modulation: f32,
    decay: f32,
    damping: f32,
    echo: At,
    blend: Blend,
    diffusers: [At; 4],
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
        let q = self.scale;
        self.diffusers = [
            Line::<512>::at(IN_DIFF[0] * q),
            Line::<512>::at(IN_DIFF[1] * q),
            Line::<1024>::at(IN_DIFF[2] * q),
            Line::<1024>::at(IN_DIFF[3] * q),
        ];
        self.echo = Self::echo_at(self.delay_len);
        self.blend = Self::blend_at(self.mix);
        self.measure();
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let t = clamp(params.tone, 0.0, 1.0);
        let cutoff = 900.0 * exp2(t * 4.15);
        let w = TWO_PI * cutoff / self.rate;
        self.tone_coef = clamp(w / (1.0 + w), 0.0, 1.0);
        self.wanted_delay = self.delay_samples(params.time_ms);
        self.wanted_feedback = clamp(params.feedback, 0.0, 1.0);
        self.wanted_mix = clamp(params.mix, 0.0, 1.0);
        self.wanted_size = clamp(params.size, MIN_SIZE, MAX_SIZE);
        self.decay = 0.1 + 0.88 * clamp(params.decay, 0.0, 1.0);
        self.damping = clamp(params.damping, 0.0, 1.0) * 0.9;
        let modulation = clamp(params.modulation, 0.0, 1.0);
        if modulation != self.modulation {
            self.modulation = modulation;
            self.measure_moving();
        }
    }

    fn echo_at(delay: f32) -> At {
        let delay = clamp(delay, 1.0, (DL_RING - 4) as f32);
        let whole = delay as usize;
        At { whole, frac: delay - whole as f32 }
    }

    #[inline(never)]
    fn blend_at(x: f32) -> Blend {
        // Equal-power output blend.
        let angle = x * (TWO_PI * 0.25);
        Blend {
            delay: cos(angle),
            reverb: sin(angle),
            // Reverb input: echoes in the first half, the send signal joins in
            // the second half while the echoes leave.
            echoes: clamp(2.0 - 2.0 * x, 0.0, 1.0),
            dry: clamp(2.0 * x - 1.0, 0.0, 1.0),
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

    fn delay_samples(&self, ms: f32) -> f32 {
        clamp(ms, MIN_TIME_MS, MAX_TIME_MS) * self.per_ms
    }

    #[inline(always)]
    fn dl_read(ring: &[i16; DL_RING], write: usize, at: At) -> f32 {
        let a = if write >= at.whole { write - at.whole } else { write + DL_RING - at.whole };
        let b = if a > 0 { a - 1 } else { DL_RING - 1 };
        let sa = ring[a] as f32;
        let sb = ring[b] as f32;
        (sa + (sb - sa) * at.frac) * I16_INV
    }

    /// Many samples in place, the same as one at a time: by chunks while no
    /// length is moving.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        // Once a block: clearing memory is slow here.
        let mut work = [[0.0; CHUNK]; 5];
        for (left, right) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)) {
            let still = self.tick & (CHUNK as u32 - 1) == 0 && self.delay_len == self.wanted_delay
                && self.mix == self.wanted_mix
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

    fn process_chunk(&mut self, left: &mut Chunk, right: &mut Chunk, work: &mut [Chunk; 5]) {
        let [echo_l, echo_r, v, from_right, from_left] = work;
        // ---- Delay ----
        let blend = self.blend;
        for i in 0..CHUNK {
            let (l, r) = (audio_input(left[i]), audio_input(right[i]));
            self.feedback = glide(self.feedback, self.wanted_feedback, 0.001);
            (echo_l[i], echo_r[i]) = self.echoes(l, r);
            v[i] = 0.5 * (blend.echoes * (echo_l[i] + echo_r[i]) + blend.dry * (l + r));
        }

        // ---- Reverb ----
        let d = self.diffusers;
        self.diff0.allpass_chunk(v, d[0], 0.75);
        self.diff1.allpass_chunk(v, d[1], 0.75);
        self.diff2.allpass_chunk(v, d[2], 0.625);
        self.diff3.allpass_chunk(v, d[3], 0.625);
        self.step_lfos();
        self.tick = self.tick.wrapping_add(CHUNK as u32);
        let n = self.lengths;
        let (decay, damping) = (self.decay, self.damping);
        let dd1 = 0.70;
        let dd2 = clamp(decay + 0.15, 0.25, 0.5);
        self.d2_r.read_chunk(n.d2_r, 0, from_right);
        self.d2_l.read_chunk(n.d2_l, 0, from_left);

        // Left branch.
        for (t, v) in from_right.iter_mut().zip(v.iter()) {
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
        for (t, v) in from_left.iter_mut().zip(v.iter()) {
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
            let out_l = blend.delay * echo_l[i] + blend.reverb * (rv_l[i] * 0.6);
            let out_r = blend.delay * echo_r[i] + blend.reverb * (rv_r[i] * 0.6);
            let fine = abs(out_l) < 8.0 && abs(out_r) < 8.0;
            (left[i], right[i]) = if fine { (out_l, out_r) } else { (0.0, 0.0) };
        }
    }

    /// Slow LFOs for the tank allpasses, a step every 16 samples.
    #[inline(never)]
    fn step_lfos(&mut self) {
        const RATES: [f32; 2] = [0.5, 0.31];
        for k in 0..2 {
            self.lfo_phase[k] += 16.0 * TWO_PI * RATES[k] / self.rate;
            if self.lfo_phase[k] > TWO_PI {
                self.lfo_phase[k] -= TWO_PI;
            }
            self.lfo[k] = sin(self.lfo_phase[k]);
        }
        self.measure_moving();
    }

    /// The two echoes of one sample, which goes in with the feedback.
    #[inline(always)]
    fn echoes(&mut self, left: f32, right: f32) -> (f32, f32) {
        let echo_l = Self::dl_read(&self.dl_l, self.dl_write, self.echo);
        let echo_r = Self::dl_read(&self.dl_r, self.dl_write, self.echo);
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
        (echo_l, echo_r)
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let left = audio_input(left);
        let right = audio_input(right);

        // Smoothing (it lands on the target, so a knob at 0 never leaves
        // denormal values behind: on the computer they tripled the cost).
        if self.delay_len != self.wanted_delay {
            self.delay_len = glide(self.delay_len, self.wanted_delay, 0.0002);
            self.echo = Self::echo_at(self.delay_len);
        }
        self.feedback = glide(self.feedback, self.wanted_feedback, 0.001);
        if self.mix != self.wanted_mix {
            self.mix = glide(self.mix, self.wanted_mix, 0.001);
            self.blend = Self::blend_at(self.mix);
        }
        let resized = self.size != self.wanted_size;
        if resized {
            self.size = glide(self.size, self.wanted_size, 0.0002);
        }

        // ---- Delay ----
        let (echo_l, echo_r) = self.echoes(left, right);

        // ---- Crossfade law ----
        let blend = self.blend;
        let rv_in = 0.5 * (blend.echoes * (echo_l + echo_r) + blend.dry * (left + right));

        // ---- Reverb ----
        // Input diffusion (fixed lengths).
        let mut v = rv_in;
        v = self.diff0.allpass(v, self.diffusers[0], 0.75);
        v = self.diff1.allpass(v, self.diffusers[1], 0.75);
        v = self.diff2.allpass(v, self.diffusers[2], 0.625);
        v = self.diff3.allpass(v, self.diffusers[3], 0.625);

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
        let from_right = self.d2_r.read(n.d2_r);
        let from_left = self.d2_l.read(n.d2_l);

        // Left branch.
        let mut t = v + decay * from_right;
        t = self.ap1_l.allpass(t, n.ap1_l, -dd1);
        self.d1_l.write(t);
        let t = self.d1_l.read(n.d1_l);
        self.damp_l = t * (1.0 - damping) + self.damp_l * damping + 1e-20;
        let t = self.ap2_l.allpass(self.damp_l * decay, n.ap2_l, dd2);
        self.d2_l.write(t);

        // Right branch.
        let mut t = v + decay * from_left;
        t = self.ap1_r.allpass(t, n.ap1_r, -dd1);
        self.d1_r.write(t);
        let t = self.d1_r.read(n.d1_r);
        self.damp_r = t * (1.0 - damping) + self.damp_r * damping + 1e-20;
        let t = self.ap2_r.allpass(self.damp_r * decay, n.ap2_r, dd2);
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

        let out_l = blend.delay * echo_l + blend.reverb * rv_l;
        let out_r = blend.delay * echo_r + blend.reverb * rv_r;
        if abs(out_l) < 8.0 && abs(out_r) < 8.0 {
            (out_l, out_r)
        } else {
            (0.0, 0.0)
        }
    }
}
