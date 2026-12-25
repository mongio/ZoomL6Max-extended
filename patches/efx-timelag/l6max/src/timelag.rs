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

use super::math::{abs, audio_input, clamp, sin, soft_clip, TWO_PI};

/// Longest delay, in milliseconds.
pub const MAX_TIME_MS: f32 = 3400.0;
pub const MIN_TIME_MS: f32 = 20.0;
/// Ring length in samples: the longest delay at 48 kHz plus room for the
/// modulation and the fractional read.
pub const RING: usize = (MAX_TIME_MS as usize) * 48 + 512;

const I16_SCALE: f32 = 32767.0;
const I16_INV: f32 = 1.0 / 32767.0;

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
    lp_l: f32,
    lp_r: f32,
    hp_l: f32,
    hp_r: f32,
    // Modulation.
    wow_phase: f32,
    flutter_phase: f32,
    wow_step: f32,
    flutter_step: f32,
    drift: f32,
    drift_target: f32,
    noise: u32,
    drift_counter: u32,
}

#[inline(always)]
fn to_i16(x: f32) -> i16 {
    let v = clamp(x, -1.0, 1.0) * I16_SCALE;
    // Round to nearest so the loop does not lose level on every pass.
    (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i16
}

impl TimeLag {
    /// Set up a zeroed processor with `params`, at `rate` samples a second.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        self.wow_step = TWO_PI * 0.55 / rate;
        self.flutter_step = TWO_PI * 6.3 / rate;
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
    fn random(&mut self) -> f32 {
        // xorshift32
        let mut x = self.noise;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.noise = x;
        (x as f32) * (1.0 / 4_294_967_296.0) * 2.0 - 1.0
    }

    #[inline(always)]
    fn read(ring: &[i16; RING], write: usize, delay: f32) -> f32 {
        let delay = clamp(delay, 1.0, (RING - 4) as f32);
        let whole = delay as usize;
        let frac = delay - whole as f32;
        let a = (write + RING - whole) % RING;
        let b = (a + RING - 1) % RING;
        let sa = ring[a] as f32;
        let sb = ring[b] as f32;
        (sa + (sb - sa) * frac) * I16_INV
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let left = audio_input(left);
        let right = audio_input(right);
        let p = self.current;

        // Smooth controls (about 20 ms) and delay times (about 0.15 s, so a
        // change of TEMPO glides like a tape speed change).
        let (target_l, target_r) = self.delay_samples(&p);
        self.delay_l += (target_l - self.delay_l) * 0.00014;
        self.delay_r += (target_r - self.delay_r) * 0.00014;
        let fb_target = if p.hold { 1.0 } else { clamp(p.feedback, 0.0, 1.0) };
        self.feedback += (fb_target - self.feedback) * 0.001;
        let in_target = if p.hold { 0.0 } else { 1.0 };
        self.input_gain += (in_target - self.input_gain) * 0.001;

        // Wow (0.55 Hz), flutter (6.3 Hz) and a slow random drift.
        let wear = if p.hold { 0.0 } else { clamp(p.wear, 0.0, 1.0) };
        self.wow_phase += self.wow_step;
        if self.wow_phase > TWO_PI {
            self.wow_phase -= TWO_PI;
        }
        self.flutter_phase += self.flutter_step;
        if self.flutter_phase > TWO_PI {
            self.flutter_phase -= TWO_PI;
        }
        self.drift_counter += 1;
        if self.drift_counter >= 4800 {
            self.drift_counter = 0;
            self.drift_target = self.random();
        }
        self.drift += (self.drift_target - self.drift) * 0.00005;
        let modulation = wear
            * (28.0 * sin(self.wow_phase) + 2.5 * sin(self.flutter_phase) + 14.0 * self.drift);

        let read_l = Self::read(&self.left, self.write, self.delay_l + modulation + 2.0);
        let read_r = Self::read(&self.right, self.write, self.delay_r + modulation * 0.8 + 2.0);

        // Tape tone on the repeats (bypassed in HOLD so the loop does not fade).
        let (mut rep_l, mut rep_r) = (read_l, read_r);
        if !p.hold {
            self.lp_l += self.lp_coef * (rep_l - self.lp_l) + 1e-20;
            self.lp_r += self.lp_coef * (rep_r - self.lp_r) + 1e-20;
            // 40 Hz high pass to keep the low end from piling up.
            const HP: f32 = 0.9948;
            let hl = self.lp_l - self.hp_l;
            self.hp_l = self.hp_l * HP + self.lp_l * (1.0 - HP);
            let hr = self.lp_r - self.hp_r;
            self.hp_r = self.hp_r * HP + self.lp_r * (1.0 - HP);
            rep_l = hl;
            rep_r = hr;
        }

        let fb = self.feedback;
        let gain = self.input_gain;
        let (into_l, into_r) = if p.ping_pong {
            let mono = 0.5 * (left + right);
            (gain * mono + fb * rep_r, fb * rep_l)
        } else {
            (gain * left + fb * rep_l, gain * right + fb * rep_r)
        };

        // Tape drive: more drive pushes into the soft clipper and back.
        let drive = if p.hold { 0.0 } else { clamp(p.drive, 0.0, 1.0) };
        let pre = 1.0 + drive * 3.0;
        let post = 1.0 / (1.0 + drive * 1.5);
        // In HOLD the loop is copied unchanged, so it does not fade.
        let (store_l, store_r) = if p.hold {
            (into_l, into_r)
        } else {
            (soft_clip(into_l * pre) * post, soft_clip(into_r * pre) * post)
        };
        // Gentle flutter noise as the tape wears (tiny hiss).
        let hiss = wear * 0.00025 * self.random();

        self.left[self.write] = to_i16(store_l + hiss);
        self.right[self.write] = to_i16(store_r - hiss);
        self.write += 1;
        if self.write >= RING {
            self.write = 0;
        }

        let out_l = read_l;
        let out_r = read_r;
        if abs(out_l) < 4.0 && abs(out_r) < 4.0 {
            (out_l, out_r)
        } else {
            (0.0, 0.0)
        }
    }
}
