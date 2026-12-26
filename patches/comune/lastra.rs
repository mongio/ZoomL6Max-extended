//! The plate reverb of SCIA and CORALE (L6max Extended 1.33): the published
//! figure-of-eight tank (J. Dattorro, "Effect Design, Part 1", JAES 1997),
//! two cross-coupled branches with modulated allpasses, damping and output
//! taps, scaled to the mixer's rate and by the size.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::linea::{At, CHUNK, Chunk, Line, darken, feed, glide, over_chunk, scale, sum};
use super::math::{TWO_PI, clamp, sin};

/// The fastest rate: the lines are long enough for it.
pub const MOST_RATE: f32 = 48000.0;
/// Dattorro's lengths were given at 29761 Hz.
pub const REFERENCE: f32 = 29761.0;
pub const MOST_SCALE: f32 = MOST_RATE / REFERENCE;
pub const MIN_SIZE: f32 = 0.5;
pub const MAX_SIZE: f32 = 1.5;

const EXCURSION: f32 = 16.0;
/// First allpass, first delay, second allpass, second delay.
const LEFT: [f32; 4] = [672.0 + EXCURSION, 4453.0, 1800.0, 3720.0];
const RIGHT: [f32; 4] = [908.0 + EXCURSION, 4217.0, 2656.0, 3163.0];
const TAPS_L: [f32; 7] = [266.0, 2974.0, 1913.0, 1996.0, 1990.0, 187.0, 1066.0];
const TAPS_R: [f32; 7] = [353.0, 3627.0, 1228.0, 2673.0, 2111.0, 335.0, 121.0];
const RATES: [f32; 2] = [0.5, 0.31];

const fn most(d: f32) -> usize {
    (d * MOST_SCALE * MAX_SIZE) as usize + 64
}
const _: () = assert!(most(LEFT[0] + EXCURSION) < 2048 && most(RIGHT[0] + EXCURSION) < 4096);
const _: () = assert!(most(LEFT[1]) < 16384 && most(RIGHT[1]) < 16384);
const _: () = assert!(most(LEFT[2]) < 8192 && most(RIGHT[2]) < 8192);
const _: () = assert!(most(LEFT[3]) < 16384 && most(RIGHT[3]) < 8192);

/// One branch: its four lines (allpass, delay, allpass, delay).
#[repr(C)]
struct Branch<const A: usize, const B: usize> {
    ap1: Line<A>,
    d1: Line<16384>,
    ap2: Line<8192>,
    d2: Line<B>,
    /// The lengths, at the end of the last chunk, and the same taken apart.
    lengths: [f32; 4],
    at: [At; 4],
}

impl<const A: usize, const B: usize> Branch<A, B> {
    /// New lengths; gives the ones of before.
    #[inline(always)]
    fn resize(&mut self, base: &[f32; 4], scale: f32, away: f32) -> [f32; 4] {
        let before = self.lengths;
        for ((length, at), base) in self.lengths.iter_mut().zip(&mut self.at).zip(base) {
            *length = base * scale;
            *at = At::new(*length);
        }
        self.sway(base, scale, away);
        before
    }

    /// The allpass the LFO moves.
    #[inline(always)]
    fn sway(&mut self, base: &[f32; 4], scale: f32, away: f32) {
        self.lengths[0] = base[0] * scale + away;
        self.at[0] = At::new(self.lengths[0]);
    }

    /// What comes out of the last delay, on its way into the other branch.
    #[inline(always)]
    fn leaving(&self, before: Option<&[f32; 4]>, out: &mut Chunk) {
        match before {
            None => self.d2.read(self.at[3], out),
            Some(before) => self.d2.read_moving(before[3], self.lengths[3], false, out),
        }
    }

    /// Up to the damping. `t`: the other branch's end coming in.
    #[inline(never)]
    fn first(&mut self, t: &mut Chunk, input: &Chunk, before: Option<&[f32; 4]>, decay: f32, work: &mut Chunk) {
        feed(t, input, decay);
        match before {
            None => {
                self.ap1.allpass(t, self.at[0], -0.70);
                self.d1.write(t);
                self.d1.read_written(self.at[1], t);
            }
            Some(before) => {
                self.ap1.read_moving(before[0], self.lengths[0], false, work);
                self.ap1.allpass_with(t, work, -0.70);
                self.d1.write(t);
                self.d1.read_moving(before[1], self.lengths[1], true, t);
            }
        }
    }

    /// And after it.
    #[inline(never)]
    fn second(&mut self, t: &mut Chunk, before: Option<&[f32; 4]>, decay: f32, work: &mut Chunk) {
        scale(t, decay);
        let g = clamp(decay + 0.15, 0.25, 0.5);
        match before {
            None => self.ap2.allpass(t, self.at[2], g),
            Some(before) => {
                self.ap2.read_moving(before[2], self.lengths[2], false, work);
                self.ap2.allpass_with(t, work, g);
            }
        }
        self.d2.write(t);
    }
}

/// The lengths at the end of the last chunk, when all of them are moving.
struct Before {
    left: [f32; 4],
    right: [f32; 4],
    scale: f32,
}

/// All zeros, then `init`.
#[repr(C)]
pub struct Plate {
    left: Branch<2048, 16384>,
    right: Branch<4096, 8192>,
    /// The mixer's sample rate against Dattorro's, and a chunk in seconds.
    pub scale: f32,
    chunk_s: f32,
    size: f32,
    wanted_size: f32,
    modulation: f32,
    decay: f32,
    damping: f32,
    damp: [f32; 2],
    lfo_phase: [f32; 2],
    lfo: [f32; 2],
    /// The output taps, in the order they are summed.
    taps_l: [usize; 7],
    taps_r: [usize; 7],
}

impl Plate {
    /// At `rate` samples a second, 48000 at most.
    pub fn init(&mut self, rate: f32, size: f32) {
        self.scale = rate / REFERENCE;
        self.chunk_s = CHUNK as f32 / rate;
        self.size = clamp(size, MIN_SIZE, MAX_SIZE);
        self.wanted_size = self.size;
        self.measure();
    }

    /// `decay`, `damping` and `modulation` 0..=1.
    pub fn set(&mut self, decay: f32, damping: f32, size: f32, modulation: f32) {
        self.wanted_size = clamp(size, MIN_SIZE, MAX_SIZE);
        self.decay = 0.1 + 0.88 * clamp(decay, 0.0, 1.0);
        self.damping = clamp(damping, 0.0, 1.0) * 0.9;
        self.modulation = clamp(modulation, 0.0, 1.0);
    }

    fn away(&self) -> [f32; 2] {
        let most = EXCURSION * self.size * self.scale * self.modulation;
        [most * self.lfo[0], most * self.lfo[1]]
    }

    /// The size changed: every length again. Gives the ones of before.
    #[inline(never)]
    fn measure(&mut self) -> ([f32; 4], [f32; 4]) {
        let scale = self.size * self.scale;
        let away = self.away();
        let tap = |d: f32| ((d * scale) as usize).max(1);
        self.taps_l = TAPS_L.map(tap);
        self.taps_r = TAPS_R.map(tap);
        (self.left.resize(&LEFT, scale, away[0]), self.right.resize(&RIGHT, scale, away[1]))
    }

    /// The slow LFOs, a step every chunk, and the size.
    #[inline(never)]
    fn step(&mut self) -> Option<Before> {
        for ((phase, value), rate) in self.lfo_phase.iter_mut().zip(self.lfo.iter_mut()).zip(RATES) {
            *phase += self.chunk_s * TWO_PI * rate;
            if *phase > TWO_PI {
                *phase -= TWO_PI;
            }
            *value = sin(*phase);
        }
        if self.size != self.wanted_size {
            const K: f32 = over_chunk(0.0002);
            let scale = self.size * self.scale;
            self.size = glide(self.size, self.wanted_size, K);
            let (left, right) = self.measure();
            return Some(Before { left, right, scale });
        }
        let scale = self.size * self.scale;
        let away = self.away();
        self.left.sway(&LEFT, scale, away[0]);
        self.right.sway(&RIGHT, scale, away[1]);
        None
    }

    /// The tail of a chunk of each side into `left` and `right`; no `other` =
    /// both sides get `input`.
    pub fn process(&mut self, input: &Chunk, other: Option<&Chunk>, left: &mut Chunk, right: &mut Chunk, work: &mut Chunk) {
        let before = self.step();
        let (before_l, before_r) = match &before {
            Some(before) => (Some(&before.left), Some(&before.right)),
            None => (None, None),
        };
        self.right.leaving(before_r, left);
        self.left.leaving(before_l, right);
        self.left.first(left, input, before_l, self.decay, work);
        self.right.first(right, other.unwrap_or(input), before_r, self.decay, work);
        darken(left, right, &mut self.damp, 1.0 - self.damping);
        self.left.second(left, before_l, self.decay, work);
        self.right.second(right, before_r, self.decay, work);
        if let Some(before) = &before {
            self.taps_moving(before.scale, left, right);
            return;
        }
        let (l, r) = (&self.left, &self.right);
        let k = &self.taps_l;
        let taps = [
            r.d1.tap(k[0]), r.d1.tap(k[1]), r.ap2.tap(k[2]), r.d2.tap(k[3]),
            l.d1.tap(k[4]), l.ap2.tap(k[5]), l.d2.tap(k[6]),
        ];
        // Runs of written samples, inside their lines.
        unsafe { sum(&taps, left) };
        let k = &self.taps_r;
        let taps = [
            l.d1.tap(k[0]), l.d1.tap(k[1]), l.ap2.tap(k[2]), l.d2.tap(k[3]),
            r.d1.tap(k[4]), r.ap2.tap(k[5]), r.d2.tap(k[6]),
        ];
        unsafe { sum(&taps, right) };
    }

    /// The output taps while the size goes from `scale` to its own of now: they
    /// slide with it, a jump every chunk would be heard.
    #[inline(never)]
    fn taps_moving(&self, scale: f32, left: &mut Chunk, right: &mut Chunk) {
        let to = self.size * self.scale;
        let mut heard = [[0.0; CHUNK]; 7];
        for (out, base, a, b) in [(left, &TAPS_L, 1, 0), (right, &TAPS_R, 0, 1)] {
            for (n, (heard, d)) in heard.iter_mut().zip(base).enumerate() {
                let (from, to) = (d * scale - 1.0, d * to - 1.0);
                // + + - + from one branch, - - - from the other.
                let (side, line) = if n < 4 { (a, [1, 1, 2, 3][n]) } else { (b, n - 3) };
                match (side, line) {
                    (0, 1) => self.left.d1.read_moving(from, to, true, heard),
                    (0, 2) => self.left.ap2.read_moving(from, to, true, heard),
                    (0, _) => self.left.d2.read_moving(from, to, true, heard),
                    (_, 1) => self.right.d1.read_moving(from, to, true, heard),
                    (_, 2) => self.right.ap2.read_moving(from, to, true, heard),
                    (_, _) => self.right.d2.read_moving(from, to, true, heard),
                }
            }
            let taps = [0, 1, 2, 3, 4, 5, 6].map(|n: usize| heard[n].as_ptr());
            unsafe { sum(&taps, out) };
        }
    }
}
