//! NEBBIA: a long modulated reverb for the L6max effect send.
//!
//! Eight delay lines in a feedback delay network mixed by a Hadamard matrix,
//! four input allpass diffusers, a predelay, a damping filter in each line,
//! slow modulation of the line lengths, an octave-up shimmer fed back into
//! the tank and a FREEZE that holds the tail.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::{abs, audio_input, clamp, exp2, pow10, sin, soft_clip, TWO_PI};

pub const SAMPLE_RATE: f32 = 48000.0;
const LINES: usize = 8;
/// Line lengths at size 1.0, in samples (mutually prime).
const BASE: [f32; LINES] = [1447.0, 1693.0, 1949.0, 2203.0, 2477.0, 2729.0, 3001.0, 3307.0];
const MAX_SIZE: f32 = 2.4;
/// Each line's ring: longest line at the biggest size plus modulation room.
const LINE_RING: usize = 8192;
pub const MAX_PREDELAY_MS: f32 = 250.0;
const PRE_RING: usize = 16_384;
const DIFFUSERS: usize = 4;
const DIFF_LEN: [usize; DIFFUSERS] = [142, 107, 379, 277];
const DIFF_RING: usize = 512;
const SHIM_RING: usize = 4096;
const _: () = assert!(
    LINE_RING.is_power_of_two() && PRE_RING.is_power_of_two() && DIFF_RING.is_power_of_two() && SHIM_RING.is_power_of_two()
);
const _: () = assert!((3307.0 * MAX_SIZE) as usize + 64 < LINE_RING);
/// Pitch-shifter window, in samples.
const SHIM_WINDOW: f32 = 2400.0;

#[derive(Clone, Copy)]
pub struct Parameters {
    /// Room size, 0.1..=1.
    pub size: f32,
    /// Reverb time (T60), seconds.
    pub decay_s: f32,
    /// Damping, 0 (bright) ..= 1 (dark).
    pub damping: f32,
    pub predelay_ms: f32,
    /// Modulation, 0..=1.
    pub modulation: f32,
    /// Shimmer, 0..=1.
    pub shimmer: f32,
    /// Input diffusion, 0..=1.
    pub diffusion: f32,
    pub freeze: bool,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            size: 0.7,
            decay_s: 4.0,
            damping: 0.4,
            predelay_ms: 20.0,
            modulation: 0.3,
            shimmer: 0.0,
            diffusion: 0.7,
            freeze: false,
        }
    }
}

#[repr(C)]
pub struct Nebbia {
    lines: [[f32; LINE_RING]; LINES],
    pre: [f32; PRE_RING],
    diff: [[f32; DIFF_RING]; DIFFUSERS],
    shim: [f32; SHIM_RING],
    line_write: usize,
    pre_write: usize,
    diff_write: [usize; DIFFUSERS],
    shim_write: usize,
    pub current: Parameters,
    // Smoothed values.
    length: [f32; LINES],
    gain: [f32; LINES],
    target_gain: [f32; LINES],
    damp: [f32; LINES],
    damp_coef: f32,
    predelay: f32,
    input_gain: f32,
    shimmer: f32,
    phase: [f32; 4],
    shim_phase: f32,
    feedback: [f32; LINES],
    /// Level of the tank, to keep the shimmer from running away.
    envelope: f32,
    lfo: [f32; 4],
    tick: u32,
}

#[inline(always)]
fn hadamard(x: &mut [f32; LINES]) {
    let mut h = 1;
    while h < LINES {
        let mut i = 0;
        while i < LINES {
            for j in i..i + h {
                let a = x[j];
                let b = x[j + h];
                x[j] = a + b;
                x[j + h] = a - b;
            }
            i += h * 2;
        }
        h *= 2;
    }
    // 1 / sqrt(8)
    for v in x.iter_mut() {
        *v *= 0.353_553_4;
    }
}

#[inline(always)]
fn read_frac(ring: &[f32], write: usize, delay: f32) -> f32 {
    // Every ring is a power of two long, so wrapping is a mask.
    let len = ring.len();
    let mask = len - 1;
    let delay = clamp(delay, 1.0, (len - 3) as f32);
    let whole = delay as usize;
    let frac = delay - whole as f32;
    let a = (write.wrapping_sub(whole)) & mask;
    let b = (a.wrapping_sub(1)) & mask;
    ring[a] + (ring[b] - ring[a]) * frac
}

impl Nebbia {
    pub fn init(&mut self, params: Parameters) {
        self.set_parameters(params);
        for i in 0..LINES {
            self.length[i] = BASE[i] * Self::size_scale(params.size);
            self.gain[i] = self.target_gain[i];
        }
        self.predelay = Self::predelay_samples(params.predelay_ms);
        self.input_gain = if params.freeze { 0.0 } else { 1.0 };
        self.shimmer = params.shimmer;
    }

    fn size_scale(size: f32) -> f32 {
        clamp(size, 0.1, 1.0) * MAX_SIZE
    }

    fn predelay_samples(ms: f32) -> f32 {
        clamp(ms, 0.0, MAX_PREDELAY_MS) * (SAMPLE_RATE / 1000.0) + 1.0
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let scale = Self::size_scale(params.size);
        let t60 = clamp(params.decay_s, 0.2, 30.0);
        for i in 0..LINES {
            // Gain per pass so the line decays 60 dB in t60 seconds.
            let len = BASE[i] * scale;
            self.target_gain[i] = pow10(-3.0 * len / (t60 * SAMPLE_RATE));
        }
        // Damping low pass from about 18 kHz (bright) to 1.2 kHz (dark).
        let cutoff = 18000.0 * exp2(-clamp(params.damping, 0.0, 1.0) * 3.9);
        let w = TWO_PI * cutoff / SAMPLE_RATE;
        self.damp_coef = clamp(w / (1.0 + w), 0.0, 1.0);
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let left = audio_input(left);
        let right = audio_input(right);
        let p = self.current;

        // Smooth controls.
        let in_target = if p.freeze { 0.0 } else { 1.0 };
        self.input_gain += (in_target - self.input_gain) * 0.002;
        self.shimmer += (clamp(p.shimmer, 0.0, 1.0) - self.shimmer) * 0.001;
        let pre_target = Self::predelay_samples(p.predelay_ms);
        self.predelay += (pre_target - self.predelay) * 0.0005;
        let scale = Self::size_scale(p.size);

        // Predelay of the mid signal; the side goes straight in.
        let mid = 0.5 * (left + right) * self.input_gain;
        let side = 0.5 * (left - right) * self.input_gain;
        self.pre[self.pre_write] = mid;
        let mut x = read_frac(&self.pre, self.pre_write, self.predelay);
        self.pre_write = (self.pre_write + 1) & (PRE_RING - 1);

        // Input diffusion: four allpass filters.
        let g = clamp(p.diffusion, 0.0, 1.0) * 0.7;
        for d in 0..DIFFUSERS {
            let w = self.diff_write[d];
            let delayed = self.diff[d][(w + DIFF_RING - DIFF_LEN[d]) & (DIFF_RING - 1)];
            let v = x + g * delayed;
            self.diff[d][w] = v;
            x = delayed - g * v;
            self.diff_write[d] = (w + 1) & (DIFF_RING - 1);
        }

        // Shimmer: octave up of the tank output, two crossfaded heads.
        let tank_sum = 0.25 * (self.feedback[0] + self.feedback[3] + self.feedback[5] + self.feedback[6]);
        self.shim[self.shim_write] = tank_sum;
        self.shim_phase += 1.0 / SHIM_WINDOW;
        if self.shim_phase >= 1.0 {
            self.shim_phase -= 1.0;
        }
        let ph2 = if self.shim_phase + 0.5 >= 1.0 { self.shim_phase - 0.5 } else { self.shim_phase + 0.5 };
        // Delay shrinks by one sample per sample: read speed 2 = one octave up.
        let d1 = (1.0 - self.shim_phase) * SHIM_WINDOW + 2.0;
        let d2 = (1.0 - ph2) * SHIM_WINDOW + 2.0;
        let w1 = 1.0 - abs(2.0 * self.shim_phase - 1.0);
        let w2 = 1.0 - abs(2.0 * ph2 - 1.0);
        let shifted = if self.shimmer > 0.0001 {
            w1 * read_frac(&self.shim, self.shim_write, d1)
                + w2 * read_frac(&self.shim, self.shim_write, d2)
        } else {
            0.0
        };
        self.shim_write = (self.shim_write + 1) & (SHIM_RING - 1);
        // Follow the tank level and back the shimmer off when it gets loud.
        let level = abs(tank_sum);
        if level > self.envelope {
            self.envelope += (level - self.envelope) * 0.01;
        } else {
            self.envelope += (level - self.envelope) * 0.00005;
        }
        let excess = if self.envelope > 0.12 { (self.envelope - 0.12) * 12.0 } else { 0.0 };
        let shimmer_in = shifted * self.shimmer * 0.45 * self.input_gain / (1.0 + excess);

        // Modulation LFOs (0.13, 0.21, 0.29, 0.37 Hz).
        const RATES: [f32; 4] = [0.13, 0.21, 0.29, 0.37];
        // No modulation in FREEZE: it would smear and slowly lose the tail.
        let depth = if p.freeze { 0.0 } else { clamp(p.modulation, 0.0, 1.0) * 14.0 };
        // The LFOs are slow: work them out every 16 samples.
        if self.tick & 15 == 0 {
            for k in 0..4 {
                self.phase[k] += 16.0 * TWO_PI * RATES[k] / SAMPLE_RATE;
                if self.phase[k] > TWO_PI {
                    self.phase[k] -= TWO_PI;
                }
                self.lfo[k] = sin(self.phase[k]) * depth;
            }
        }
        self.tick = self.tick.wrapping_add(1);
        let lfo = self.lfo;

        // Read the lines.
        let mut out = [0.0f32; LINES];
        for i in 0..LINES {
            self.length[i] += (BASE[i] * scale - self.length[i]) * 0.0002;
            let target = if p.freeze { 1.0 } else { self.target_gain[i] };
            self.gain[i] += (target - self.gain[i]) * 0.001;
            let m = if i < 4 { lfo[i] } else { -lfo[i - 4] * 0.7 };
            let len = if p.freeze {
                // Whole samples: an interpolated read would low-pass the tail.
                (self.length[i] + 16.5) as usize as f32
            } else {
                self.length[i] + m + 16.0
            };
            out[i] = read_frac(&self.lines[i], self.line_write, len);
        }

        // Feedback through damping, Hadamard mix, then inject the input.
        let mut fb = [0.0f32; LINES];
        for i in 0..LINES {
            let v = if p.freeze {
                out[i]
            } else {
                self.damp[i] += self.damp_coef * (out[i] - self.damp[i]) + 1e-20;
                self.damp[i]
            };
            fb[i] = v * self.gain[i];
        }
        self.feedback = out;
        hadamard(&mut fb);
        const MID_SIGN: [f32; LINES] = [1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0];
        const SIDE_SIGN: [f32; LINES] = [1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0];
        let w = self.line_write;
        for i in 0..LINES {
            let v = fb[i] + 0.5 * (MID_SIGN[i] * (x + shimmer_in) + SIDE_SIGN[i] * side);
            // Keep the tank bounded: gentle limiting above about 0.5.
            self.lines[i][w] = if p.freeze { clamp(v, -2.0, 2.0) } else { 2.0 * soft_clip(0.5 * v) };
        }
        self.line_write = (w + 1) & (LINE_RING - 1);

        let out_l = 0.35 * (out[0] - out[2] + out[4] - out[6] + out[1] + out[7]);
        let out_r = 0.35 * (out[1] - out[3] + out[5] - out[7] + out[2] + out[6]);
        if abs(out_l) < 8.0 && abs(out_r) < 8.0 {
            (out_l, out_r)
        } else {
            (0.0, 0.0)
        }
    }
}
