//! CORO DELAY: a light Roland/Boss-style chorus feeding a clean digital
//! stereo delay (L6max Extended 0.9).
//!
//! The repeats keep their level and colour except for TONO and TAGLIO BASSI;
//! nothing saturates below full scale. A new time does not bend the pitch: the
//! delay fades over to it in 40 ms. PING-PONG crosses the two sides in the
//! feedback, starting from the left. The output is wet only: DIRETTO adds the
//! chorus itself, before the delay.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub use super::coro::{MAX_RATE_HZ, MIN_RATE_HZ};
use super::coro::Coro;
use super::math::{audio_input, clamp, exp2, TWO_PI};

pub const MAX_TIME_MS: f32 = 3000.0;
pub const MIN_TIME_MS: f32 = 20.0;
/// The longest delay at 48 kHz.
const RING: usize = 144_064;
const FADE_SAMPLES: f32 = 1920.0;
const MAX_FEEDBACK: f32 = 0.98;

#[derive(Clone, Copy)]
pub struct Parameters {
    /// Chorus amount, 0..=1.
    pub chorus: f32,
    /// Chorus speed, Hz.
    pub rate_hz: f32,
    pub time_ms: f32,
    /// Feedback, 0..=1.
    pub feedback: f32,
    /// High cut of the repeats, 0 (dark) ..= 1 (open).
    pub tone: f32,
    /// Low cut of the repeats, 0 (about 20 Hz) ..= 1 (about 500 Hz).
    pub low_cut: f32,
    pub ping_pong: bool,
    /// Level of the chorus in the output, 0..=1.
    pub direct: f32,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            chorus: 0.5,
            rate_hz: 0.6,
            time_ms: 375.0,
            feedback: 0.4,
            tone: 0.85,
            low_cut: 0.2,
            ping_pong: false,
            direct: 0.0,
        }
    }
}

#[repr(C)]
pub struct CoroDelay {
    ring_l: [i16; RING],
    ring_r: [i16; RING],
    coro: Coro,
    pub current: Parameters,
    /// The mixer's sample rate: a second and a millisecond.
    rate: f32,
    per_ms: f32,
    write: usize,
    /// Delay in use and the one it is fading to, in samples.
    now: usize,
    next: usize,
    fade: f32,
    feedback: f32,
    direct: f32,
    cross: f32,
    tone_coef: f32,
    low_coef: f32,
    tone_l: f32,
    tone_r: f32,
    low_l: f32,
    low_r: f32,
}

#[inline(always)]
fn to_i16(x: f32) -> i16 {
    let v = clamp(x, -1.0, 1.0) * 32767.0;
    (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i16
}

/// Untouched up to 0.8, then rounded off towards 1 instead of a hard edge.
#[inline(always)]
fn ceiling(x: f32) -> f32 {
    let size = x.abs();
    if size <= 0.8 {
        return x;
    }
    let over = size - 0.8;
    let y = 0.8 + over / (1.0 + 5.0 * over);
    if x < 0.0 { -y } else { y }
}

#[inline(always)]
fn glide(current: f32, target: f32, k: f32) -> f32 {
    let d = target - current;
    if d > -1e-6 && d < 1e-6 { target } else { current + d * k }
}

impl CoroDelay {
    /// At `rate` samples a second, 48000 at most.
    pub fn init(&mut self, params: Parameters, rate: f32) {
        self.rate = rate;
        self.per_ms = rate / 1000.0;
        self.set_parameters(params);
        self.coro.init(params.chorus, rate);
        self.now = self.samples(params.time_ms);
        self.next = self.now;
        self.feedback = clamp(params.feedback, 0.0, 1.0) * MAX_FEEDBACK;
        self.direct = clamp(params.direct, 0.0, 1.0);
        self.cross = if params.ping_pong { 1.0 } else { 0.0 };
    }

    pub fn set_parameters(&mut self, params: Parameters) {
        self.current = params;
        // 1 kHz to about 18 kHz.
        let w = TWO_PI * 1000.0 * exp2(clamp(params.tone, 0.0, 1.0) * 4.17) / self.rate;
        self.tone_coef = clamp(w / (1.0 + w), 0.0, 1.0);
        if params.tone >= 0.995 {
            self.tone_coef = 1.0;
        }
        let t = clamp(params.low_cut, 0.0, 1.0);
        let w = TWO_PI * (20.0 + 480.0 * t * t) / self.rate;
        self.low_coef = w / (1.0 + w);
    }

    fn samples(&self, ms: f32) -> usize {
        (clamp(ms, MIN_TIME_MS, MAX_TIME_MS) * self.per_ms + 0.5) as usize
    }

    #[inline(always)]
    fn read(ring: &[i16; RING], write: usize, delay: usize) -> f32 {
        let at = if write >= delay { write - delay } else { write + RING - delay };
        ring.get(at).copied().unwrap_or(0) as f32 * (1.0 / 32767.0)
    }

    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let p = self.current;
        let (left, right) = self.coro.process(audio_input(left), audio_input(right), p.chorus, p.rate_hz);
        self.feedback = glide(self.feedback, clamp(p.feedback, 0.0, 1.0) * MAX_FEEDBACK, 0.001);
        self.direct = glide(self.direct, clamp(p.direct, 0.0, 1.0), 0.001);
        self.cross = glide(self.cross, if p.ping_pong { 1.0 } else { 0.0 }, 0.001);

        let mut l = Self::read(&self.ring_l, self.write, self.now);
        let mut r = Self::read(&self.ring_r, self.write, self.now);
        if self.next != self.now {
            self.fade += 1.0 / FADE_SAMPLES;
            l += (Self::read(&self.ring_l, self.write, self.next) - l) * self.fade;
            r += (Self::read(&self.ring_r, self.write, self.next) - r) * self.fade;
            if self.fade >= 1.0 {
                self.now = self.next;
            }
        } else {
            let wanted = self.samples(p.time_ms);
            if wanted != self.now {
                self.next = wanted;
                self.fade = 0.0;
            }
        }

        // Feedback path: high cut, low cut.
        self.tone_l += self.tone_coef * (l - self.tone_l) + 1e-20;
        self.tone_r += self.tone_coef * (r - self.tone_r) + 1e-20;
        self.low_l += self.low_coef * (self.tone_l - self.low_l) + 1e-20;
        self.low_r += self.low_coef * (self.tone_r - self.low_r) + 1e-20;
        let echo_l = self.tone_l - self.low_l;
        let echo_r = self.tone_r - self.low_r;

        // Ping-pong: the input goes in on the left only and the sides cross.
        let c = self.cross;
        let middle = 0.5 * (left + right);
        let in_l = left + (middle - left) * c;
        let in_r = right * (1.0 - c);
        let back_l = echo_l + (echo_r - echo_l) * c;
        let back_r = echo_r + (echo_l - echo_r) * c;
        // The repeats go in pairs, left and right equally loud (so one round
        // is heard on both sides even with RIPETIZIONI at 0); each pair is
        // down by what two plain repeats would be.
        let (fb_l, fb_r) = (self.feedback * (1.0 - c) + self.feedback * self.feedback * c, self.feedback * (1.0 - c) + c);
        let store_l = to_i16(ceiling(in_l + fb_l * back_l));
        let store_r = to_i16(ceiling(in_r + fb_r * back_r));
        if let Some(slot) = self.ring_l.get_mut(self.write) {
            *slot = store_l;
        }
        if let Some(slot) = self.ring_r.get_mut(self.write) {
            *slot = store_r;
        }
        self.write += 1;
        if self.write >= RING {
            self.write = 0;
        }
        (echo_l + self.direct * left, echo_r + self.direct * right)
    }
}
