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
use super::linea::{CHUNK, Chunk, blend, darken, glide, over_chunk, peak, tape, thin};
use super::math::{TWO_PI, clamp, exp2};

pub const MAX_TIME_MS: f32 = 3000.0;
pub const MIN_TIME_MS: f32 = 20.0;
/// The longest delay at 48 kHz.
const RING: usize = 144_064;
const _: () = assert!(RING % CHUNK == 0 && MAX_TIME_MS as usize * 48 + CHUNK < RING);
/// 40 ms, in chunks.
const FADE_CHUNKS: f32 = 120.0;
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
    tape_l: [i16; RING],
    tape_r: [i16; RING],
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
    tone: [f32; 2],
    low: [f32; 2],
}

/// Untouched up to 0.8, then rounded off towards 1 instead of a hard edge.
#[inline(always)]
fn ceiling(x: &mut Chunk) {
    if peak(x) <= 0.8 {
        return;
    }
    for x in x {
        let over = x.abs() - 0.8;
        if over > 0.0 {
            let y = 0.8 + over / (1.0 + 5.0 * over);
            *x = if *x < 0.0 { -y } else { y };
        }
    }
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

    /// Many samples in place, a multiple of `CHUNK`.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        // Once a block: clearing memory is slow here.
        let mut work = [[0.0; CHUNK]; 3];
        for (left, right) in left.as_chunks_mut().0.iter_mut().zip(right.as_chunks_mut().0) {
            self.process_chunk(left, right, &mut work);
        }
    }

    /// The tape `now` samples ago, or on its way over to `next`.
    #[inline(never)]
    fn repeat(ring: &[i16; RING], write: usize, now: usize, next: usize, fade: [f32; 2], out: &mut Chunk, work: &mut Chunk) {
        tape::read(ring, write, now as f32, now as f32, out);
        if next != now {
            tape::read(ring, write, next as f32, next as f32, work);
            let old = [1.0 - fade[0], 1.0 - fade[1]];
            for (n, (out, new)) in out.iter_mut().zip(work).enumerate() {
                let far = n as f32 * (1.0 / CHUNK as f32);
                let gain = old[0] + (old[1] - old[0]) * far;
                *out = *out * gain + *new * (1.0 - gain);
            }
        }
    }

    fn process_chunk(&mut self, left: &mut Chunk, right: &mut Chunk, work: &mut [Chunk; 3]) {
        let p = self.current;
        self.coro.process(left, right, p.chorus, p.rate_hz, work);
        const QUICK: f32 = over_chunk(0.001);
        let slide = |value: &mut f32, wanted: f32| {
            let from = *value;
            *value = glide(from, wanted, QUICK);
            [from, *value]
        };
        let feedback = slide(&mut self.feedback, clamp(p.feedback, 0.0, 1.0) * MAX_FEEDBACK);
        let direct = slide(&mut self.direct, clamp(p.direct, 0.0, 1.0));
        let cross = slide(&mut self.cross, if p.ping_pong { 1.0 } else { 0.0 });

        let [l, r, store] = work;
        let fade = [self.fade, self.fade + 1.0 / FADE_CHUNKS];
        Self::repeat(&self.tape_l, self.write, self.now, self.next, fade, l, store);
        Self::repeat(&self.tape_r, self.write, self.now, self.next, fade, r, store);
        if self.next != self.now {
            self.fade = fade[1];
            if self.fade >= 0.999 {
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
        darken(l, r, &mut self.tone, self.tone_coef);
        thin(l, r, &mut self.low, self.low_coef);

        // Ping-pong: the input goes in on the left only and the sides cross.
        // The repeats go in pairs, left and right equally loud (so one round
        // is heard on both sides even with RIPETIZIONI at 0); each pair is
        // down by what two plain repeats would be.
        let at = |n: usize| {
            let (c, f) = (cross[n], feedback[n]);
            let (fb_l, fb_r) = (f * (1.0 - c) + f * f * c, f * (1.0 - c) + c);
            [1.0 - 0.5 * c, 0.5 * c, 1.0 - c, fb_l * (1.0 - c), fb_l * c, fb_r * (1.0 - c), fb_r * c]
        };
        let (from, to) = (at(0), at(1));
        let g = |n: usize| [from[n], to[n]];
        blend(store, false, left, g(0), right, g(1));
        blend(store, true, l, g(3), r, g(4));
        ceiling(store);
        tape::write(&mut self.tape_l, self.write, store);
        blend(store, false, right, g(2), r, g(5));
        if to[6] != 0.0 || from[6] != 0.0 {
            blend(store, true, l, g(6), l, [0.0; 2]);
        }
        ceiling(store);
        self.write = tape::write(&mut self.tape_r, self.write, store);

        if direct == [0.0; 2] {
            (*left, *right) = (*l, *r);
        } else {
            *store = *left;
            blend(left, false, l, [1.0; 2], store, direct);
            *store = *right;
            blend(right, false, r, [1.0; 2], store, direct);
        }
    }
}
