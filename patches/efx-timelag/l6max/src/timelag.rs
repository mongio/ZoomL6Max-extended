//! TIMELAG: a Time Lag Accumulator for the L6max effect send.
//!
//! Two tape loops (left and right) up to 3.4 seconds long, in the spirit of
//! the Fripp/Eno two-machine setup: long echoes that pile up, a feedback that
//! can reach 100 % and hold the loop, tape tone and saturation in the
//! feedback path, wow and flutter, an optional ping-pong crossing and a HOLD
//! that freezes the loop without letting new sound in.
//!
//! Samples are stored as 16-bit integers so that 3.4 s of stereo audio fits
//! in the stock effect workspace (about 640 KB of its 750 KB).
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::linea::{CHUNK, Chunk, blend, glide, over_chunk, soften, tape, wear};
use super::math::{TWO_PI, clamp, sin};

/// Longest delay, in milliseconds.
pub const MAX_TIME_MS: f32 = 3400.0;
pub const MIN_TIME_MS: f32 = 20.0;
/// Ring length in samples: the longest delay at 48 kHz plus room for the
/// modulation and the fractional read.
pub const RING: usize = (MAX_TIME_MS as usize) * 48 + 512;
const _: () = assert!(RING % CHUNK == 0);

/// Values as the editor shows them, stored in their natural units.
#[derive(Clone, Copy)]
pub struct Parameters {
    /// Delay time, ms.
    pub time_ms: f32,
    /// Feedback, 0..=1. 1 keeps the loop going.
    pub feedback: f32,
    /// Tone of the repeats, 0 (dark) ..= 1 (bright).
    pub tone: f32,
    /// Wow and flutter, 0..=1.
    pub wear: f32,
    /// Tape drive, 0..=1.
    pub drive: f32,
    /// Ping-pong crossing of the two loops.
    pub ping_pong: bool,
    /// Right loop shorter than the left by this fraction, 0..=0.5.
    pub spread: f32,
    /// Freeze the loop: no input, feedback 1, no tone loss.
    pub hold: bool,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            time_ms: 1500.0,
            feedback: 0.6,
            tone: 0.6,
            wear: 0.25,
            drive: 0.3,
            ping_pong: false,
            spread: 0.0,
            hold: false,
        }
    }
}

#[repr(C)]
pub struct TimeLag {
    left: [i16; RING],
    right: [i16; RING],
    write: usize,
    pub current: Parameters,
    /// The mixer's sample rate: a second and a millisecond.
    rate: f32,
    per_ms: f32,
    // Smoothed delay lengths in samples (tape-style glide when changed).
    delay_l: f32,
    delay_r: f32,
    // Smoothed controls.
    feedback: f32,
    input_gain: f32,
    // Tone: one-pole low pass and high pass per side.
    lp_coef: f32,
    tone: [f32; 2],
    low: [f32; 2],
    // Modulation, and where it was at the end of the last chunk.
    modulation: f32,
    wow_phase: f32,
    flutter_phase: f32,
    wow_step: f32,
    flutter_step: f32,
    drift: f32,
    drift_target: f32,
    noise: u32,
    drift_chunks: u32,
}

impl TimeLag {
    /// Set up a zeroed processor with `params`, at `rate` samples a second.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        self.wow_step = CHUNK as f32 * TWO_PI * 0.55 / rate;
        self.flutter_step = CHUNK as f32 * TWO_PI * 6.3 / rate;
        self.write = 0;
        self.noise = 0x1234_5678;
        self.current = params;
        let (l, r) = self.delay_samples(&params);
        self.delay_l = l;
        self.delay_r = r;
        self.feedback = if params.hold { 1.0 } else { params.feedback };
        self.input_gain = if params.hold { 0.0 } else { 1.0 };
        self.lp_coef = self.tone_coef(params.tone);
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        self.lp_coef = self.tone_coef(params.tone);
    }

    fn delay_samples(&self, p: &Parameters) -> (f32, f32) {
        let base = clamp(p.time_ms, MIN_TIME_MS, MAX_TIME_MS) * self.per_ms;
        let right = base * (1.0 - clamp(p.spread, 0.0, 0.5));
        (base, right)
    }

    /// Low-pass coefficient for the repeats: about 900 Hz to 16 kHz.
    fn tone_coef(&self, tone: f32) -> f32 {
        let t = clamp(tone, 0.0, 1.0);
        // Exponential sweep of the cutoff.
        let cutoff = 900.0 * super::math::exp2(t * 4.15);
        let w = TWO_PI * cutoff / self.rate;
        // One-pole: y += a (x - y), a = 1 - e^-w ~ w / (1 + w).
        clamp(w / (1.0 + w), 0.0, 1.0)
    }

    #[inline(always)]
    fn random(&mut self) -> u32 {
        // xorshift32
        let mut x = self.noise;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.noise = x;
        x
    }

    /// Wow (0.55 Hz), flutter (6.3 Hz) and a slow random drift, in samples.
    fn sway(&mut self, wear: f32) -> f32 {
        self.wow_phase += self.wow_step;
        if self.wow_phase > TWO_PI {
            self.wow_phase -= TWO_PI;
        }
        self.flutter_phase += self.flutter_step;
        if self.flutter_phase > TWO_PI {
            self.flutter_phase -= TWO_PI;
        }
        self.drift_chunks += 1;
        if self.drift_chunks >= 4800 / CHUNK as u32 {
            self.drift_chunks = 0;
            self.drift_target = self.random() as f32 * (1.0 / 2_147_483_648.0) - 1.0;
        }
        const LAZY: f32 = over_chunk(0.00005);
        self.drift += (self.drift_target - self.drift) * LAZY;
        wear * (28.0 * sin(self.wow_phase) + 2.5 * sin(self.flutter_phase) + 14.0 * self.drift)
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
        let [rep_l, rep_r, store] = work;
        let p = self.current;

        // Smooth controls (about 20 ms) and delay times (about 0.15 s, so a
        // change of TEMPO glides like a tape speed change).
        const TAPE: f32 = over_chunk(0.00014);
        const QUICK: f32 = over_chunk(0.001);
        let (target_l, target_r) = self.delay_samples(&p);
        let slide = |value: &mut f32, wanted: f32, k: f32| {
            let from = *value;
            *value = glide(from, wanted, k);
            [from, *value]
        };
        let delay_l = slide(&mut self.delay_l, target_l, TAPE);
        let delay_r = slide(&mut self.delay_r, target_r, TAPE);
        let fb = slide(&mut self.feedback, if p.hold { 1.0 } else { clamp(p.feedback, 0.0, 1.0) }, QUICK);
        let gain = slide(&mut self.input_gain, if p.hold { 0.0 } else { 1.0 }, QUICK);

        let worn = if p.hold { 0.0 } else { clamp(p.wear, 0.0, 1.0) };
        let before = self.modulation;
        self.modulation = self.sway(worn);
        let after = self.modulation;
        let ago = |delay: f32, sway: f32| clamp(delay + sway + 2.0, CHUNK as f32 + 1.0, (RING - 2 * CHUNK) as f32);
        tape::read(&self.left, self.write, ago(delay_l[0], before), ago(delay_l[1], after), rep_l);
        tape::read(&self.right, self.write, ago(delay_r[0], before * 0.8), ago(delay_r[1], after * 0.8), rep_r);
        let (out_l, out_r) = (*rep_l, *rep_r);

        // Tape tone on the repeats (bypassed in HOLD so the loop does not fade).
        if !p.hold {
            wear(rep_l, rep_r, &mut self.tone, &mut self.low, self.lp_coef);
        }

        // Tape drive: more drive pushes into the soft clipper and back. In
        // HOLD the loop is copied unchanged.
        let drive = clamp(p.drive, 0.0, 1.0);
        let (pre, post) = (1.0 + drive * 3.0, 1.0 / (1.0 + drive * 1.5));
        // Gentle flutter noise as the tape wears (tiny hiss).
        let hiss = worn * 0.00025;
        let (gain_r, into_r) = if p.ping_pong {
            // Only in on the left, and the sides cross.
            let half = [0.5 * gain[0], 0.5 * gain[1]];
            blend(store, false, left, half, right, half);
            blend(store, true, rep_r, fb, rep_r, [0.0; 2]);
            ([0.0; 2], &*rep_l)
        } else {
            blend(store, false, left, gain, rep_l, fb);
            (gain, &*rep_r)
        };
        self.lay(store, !p.hold, pre, post, hiss);
        tape::write(&mut self.left, self.write, store);
        blend(store, false, right, gain_r, into_r, fb);
        self.lay(store, !p.hold, pre, post, -hiss);
        self.write = tape::write(&mut self.right, self.write, store);
        (*left, *right) = (out_l, out_r);
    }

    /// What the tape does to what is written on it.
    #[inline(never)]
    fn lay(&mut self, x: &mut Chunk, driven: bool, pre: f32, post: f32, hiss: f32) {
        if driven {
            soften(x, pre, post);
        }
        if hiss != 0.0 {
            let hiss = hiss * (1.0 / 32768.0);
            for [a, b] in x.as_chunks_mut().0 {
                let noise = self.random();
                *a += noise as i16 as f32 * hiss;
                *b += (noise >> 16) as i16 as f32 * hiss;
            }
        }
    }
}
