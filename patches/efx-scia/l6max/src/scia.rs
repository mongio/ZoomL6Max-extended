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
//! output taps, scaled to the mixer's rate and by the DIMENSIONE control
//! (comune/lastra.rs).
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub use super::lastra::{MAX_SIZE, MIN_SIZE};
use super::lastra::{MOST_SCALE, Plate, REFERENCE};
use super::linea::{At, CHUNK, Chunk, Line, blend, glide, over_chunk, soften, tape, wear};
use super::math::{TWO_PI, clamp, cos, exp2, sin};

pub const MAX_TIME_MS: f32 = 2000.0;
pub const MIN_TIME_MS: f32 = 20.0;
/// Delay ring in samples (16-bit stereo).
const DL_RING: usize = 96_512;
const _: () = assert!(DL_RING % CHUNK == 0 && MAX_TIME_MS as usize * 48 + CHUNK < DL_RING);

/// The input diffusers, at 29761 Hz.
const IN_DIFF: [f32; 4] = [142.0, 107.0, 379.0, 277.0];
const _: () = assert!((IN_DIFF[2] * MOST_SCALE) as usize + CHUNK + 1 < 1024);
const _: () = assert!((IN_DIFF[0] * MOST_SCALE) as usize + CHUNK + 1 < 512);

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
    tape_l: [i16; DL_RING],
    tape_r: [i16; DL_RING],
    diff0: Line<512>,
    diff1: Line<512>,
    diff2: Line<1024>,
    diff3: Line<1024>,
    diffusers: [At; 4],
    plate: Plate,
    write: usize,
    pub current: Parameters,
    /// The mixer's sample rate: a second and a millisecond.
    rate: f32,
    per_ms: f32,
    // Smoothed values.
    delay_len: f32,
    feedback: f32,
    mix: f32,
    blend: Blend,
    tone_coef: f32,
    tone: [f32; 2],
    low: [f32; 2],
    wanted_delay: f32,
}

impl Scia {
    /// At `rate` samples a second.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        self.set_parameters(params);
        self.plate.init(rate, params.size);
        self.delay_len = self.wanted_delay;
        self.feedback = clamp(params.feedback, 0.0, 1.0);
        self.mix = clamp(params.mix, 0.0, 1.0);
        self.diffusers = IN_DIFF.map(|d| At::new(d * (rate / REFERENCE)));
        self.blend = Self::blend_at(self.mix);
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        let t = clamp(params.tone, 0.0, 1.0);
        let cutoff = 900.0 * exp2(t * 4.15);
        let w = TWO_PI * cutoff / self.rate;
        self.tone_coef = clamp(w / (1.0 + w), 0.0, 1.0);
        self.wanted_delay = clamp(params.time_ms, MIN_TIME_MS, MAX_TIME_MS) * self.per_ms;
        self.plate.set(params.decay, params.damping, params.size, params.modulation);
    }

    #[inline(never)]
    fn blend_at(x: f32) -> Blend {
        // Equal-power output blend.
        let angle = x * (TWO_PI * 0.25);
        Blend {
            delay: cos(angle),
            // The plate's own level is 0.6.
            reverb: sin(angle) * 0.6,
            // Reverb input: echoes in the first half, the send signal joins in
            // the second half while the echoes leave. Two sides make one.
            echoes: 0.5 * clamp(2.0 - 2.0 * x, 0.0, 1.0),
            dry: 0.5 * clamp(2.0 * x - 1.0, 0.0, 1.0),
        }
    }

    /// Many samples in place, a multiple of `CHUNK`.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        // Once a block: clearing memory is slow here.
        let mut work = [[0.0; CHUNK]; 6];
        for (left, right) in left.as_chunks_mut().0.iter_mut().zip(right.as_chunks_mut().0) {
            self.process_chunk(left, right, &mut work);
        }
    }

    fn process_chunk(&mut self, left: &mut Chunk, right: &mut Chunk, work: &mut [Chunk; 6]) {
        let [echo_l, echo_r, v, tail_l, tail_r, work] = work;
        // ---- Controls ----
        const SLOW: f32 = over_chunk(0.0002);
        const QUICK: f32 = over_chunk(0.001);
        let times = [self.delay_len, glide(self.delay_len, self.wanted_delay, SLOW)];
        self.delay_len = times[1];
        let feedback = [self.feedback, glide(self.feedback, clamp(self.current.feedback, 0.0, 1.0), QUICK)];
        self.feedback = feedback[1];
        let from = self.blend;
        let wanted_mix = clamp(self.current.mix, 0.0, 1.0);
        if self.mix != wanted_mix {
            self.mix = glide(self.mix, wanted_mix, QUICK);
            self.blend = Self::blend_at(self.mix);
        }
        let to = self.blend;

        // ---- Delay ----
        tape::read(&self.tape_l, self.write, times[0], times[1], echo_l);
        tape::read(&self.tape_r, self.write, times[0], times[1], echo_r);
        (*tail_l, *tail_r) = (*echo_l, *echo_r);
        wear(tail_l, tail_r, &mut self.tone, &mut self.low, self.tone_coef);
        blend(v, false, left, [1.0; 2], tail_l, feedback);
        soften(v, 1.0, 1.0);
        tape::write(&mut self.tape_l, self.write, v);
        blend(v, false, right, [1.0; 2], tail_r, feedback);
        soften(v, 1.0, 1.0);
        self.write = tape::write(&mut self.tape_r, self.write, v);
        let (echoes, dry) = ([from.echoes, to.echoes], [from.dry, to.dry]);
        blend(v, false, echo_l, echoes, echo_r, echoes);
        blend(v, true, left, dry, right, dry);

        // ---- Reverb ----
        let d = self.diffusers;
        self.diff0.allpass(v, d[0], 0.75);
        self.diff1.allpass(v, d[1], 0.75);
        self.diff2.allpass(v, d[2], 0.625);
        self.diff3.allpass(v, d[3], 0.625);
        self.plate.process(v, None, tail_l, tail_r, work);
        let (delay, reverb) = ([from.delay, to.delay], [from.reverb, to.reverb]);
        blend(left, false, tail_l, reverb, echo_l, delay);
        blend(right, false, tail_r, reverb, echo_r, delay);
    }
}
