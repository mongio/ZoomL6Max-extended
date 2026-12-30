//! OCTO, the light engine for the L6max: four free generators in two pairs.
//!
//! Each: a triangle bent toward a square (FORMA), an envelope, a level, and
//! other voices' sound on its pitch (MOD). After them a resonant low-pass, a
//! pair of crossed delays whose times the double LFO moves, a distortion. Slow things
//! move once a block. Written from the OCTO of the FM-1 (integers) in `f32`.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::linea::{CHUNK, blend, soften, tape};
use super::math::exp2;
use super::view::Seen;

pub const VOICES: usize = 4;
pub const FRAMES: usize = 64;
/// Where the voices stand with WIDTH all open: 1 = left.
const PLACE: [f32; VOICES] = [0.9, -0.9, 0.35, -0.35];
/// One delay line, 16-bit samples (1.36 s at 48 kHz).
pub const LINE: usize = 65_536;
/// Loudest sample out, full scale 1.
pub const CEILING: f32 = 0.3;

#[derive(Clone, Copy)]
pub struct Parameters {
    /// Samples a second.
    pub rate: f32,
    /// MIDI note, with cents.
    pub note: [f32; VOICES],
    /// Where each voice's envelope goes: 0 = let go.
    pub level: [f32; VOICES],
    /// Of voices 1-2 and 3-4.
    pub modulation: [f32; 2],
    /// Who modulates: 0 the partner, 1 the other pair, 2 all the others.
    pub source: u32,
    pub shape: f32,
    /// Cutoff in octaves over 32.7 Hz (0-9.2).
    pub cutoff: f32,
    pub resonance: f32,
    /// LFO on the cutoff, octaves each way.
    pub sweep: f32,
    pub lfo_hz: f32,
    pub drive: f32,
    pub delay_s: f32,
    /// Repeats and how much of them is heard, 0-1.
    pub delay: f32,
    pub attack_s: f32,
    pub release_s: f32,
    /// How far the voices wander by themselves, semitones.
    pub drift: f32,
    pub width: f32,
    pub glide_s: f32,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Voice {
    phase: f32,
    raw: f32,
    env: f32,
    dc: f32,
    drift: f32,
    /// Where the glide is, MIDI note; 0 = not set yet.
    note: f32,
}

/// All zeros is a valid state.
#[repr(C)]
pub struct Engine {
    voices: [Voice; VOICES],
    lfo: [f32; 2],
    swing: f32,
    /// Smoothed cutoff (octaves) and the two filters' states.
    cutoff: f32,
    filter: [[f32; 2]; 2],
    time: [f32; 2],
    wet: f32,
    drive: f32,
    width: f32,
    tone: [f32; 2],
    dc: [f32; 2],
    limit: f32,
    write: u32,
}

/// How much of the way a one-pole with time `t` goes in a block, both in
/// seconds.
#[inline(always)]
fn share(t: f32, block: f32) -> f32 {
    block / (t.max(0.0) + block)
}

#[inline(always)]
fn triangle(phase: f32) -> f32 {
    let x = phase - 0.5;
    1.0 - 4.0 * if x < 0.0 { -x } else { x }
}

/// Within +-1. On the mixer two instructions, without the comparisons.
#[inline(always)]
fn clamp1(x: f32) -> f32 {
    #[cfg(target_arch = "arm")]
    {
        let y: f32;
        unsafe {
            core::arch::asm!("vminnm.f32 {y}, {x}, {one}", "vmaxnm.f32 {y}, {y}, {minus}",
                y = lateout(sreg) y, x = in(sreg) x, one = in(sreg) 1.0f32, minus = in(sreg) -1.0f32,
                options(pure, nomem, nostack));
        }
        y
    }
    #[cfg(not(target_arch = "arm"))]
    if x > 1.0 { 1.0 } else if x < -1.0 { -1.0 } else { x }
}

/// Straight for soft sounds, flat at +-1 from +-1.5 on.
#[inline(always)]
fn soft(x: f32) -> f32 {
    let x = clamp1(x * (2.0 / 3.0));
    x * (1.5 - 0.5 * x * x)
}

/// `wrap` for the voices.
#[inline(always)]
fn turn(phase: f32) -> f32 {
    #[cfg(target_arch = "arm")]
    {
        let whole: f32;
        unsafe {
            core::arch::asm!("vrintm.f32 {whole}, {phase}", whole = lateout(sreg) whole, phase = in(sreg) phase,
                options(pure, nomem, nostack));
        }
        phase - whole
    }
    #[cfg(not(target_arch = "arm"))]
    wrap(phase)
}

/// A value on its way: no way left when it is this near.
#[inline(always)]
fn near(from: f32, to: f32) -> f32 {
    let way = to - from;
    if way < 1.0e-4 && way > -1.0e-4 { to } else { from + way * 0.05 }
}

#[inline(always)]
fn wrap(phase: f32) -> f32 {
    if phase >= 1.0 { phase - 1.0 } else if phase < 0.0 { phase + 1.0 } else { phase }
}

impl Engine {
    /// True when nothing is left to hear and the engine may stay off.
    pub fn silent(&self) -> bool {
        self.voices.iter().all(|v| v.env == 0.0) && self.limit < 1.0e-4
    }

    /// `lines` is 2 * LINE samples; `None` = no delay.
    pub fn render(
        &mut self,
        p: &Parameters,
        mut lines: Option<&mut [i16; 2 * LINE]>,
        left: &mut [f32; FRAMES],
        right: &mut [f32; FRAMES],
    ) {
        const STEP: f32 = 1.0 / FRAMES as f32;
        let block = FRAMES as f32 / p.rate;
        // The double LFO, once a block.
        self.lfo[0] = wrap(self.lfo[0] + p.lfo_hz * block);
        self.lfo[1] = wrap(self.lfo[1] + p.lfo_hz * (0.37 * FRAMES as f32 / p.rate));
        let lfo = 0.5 * (triangle(self.lfo[0]) + triangle(self.lfo[1]));
        self.swing += (lfo - self.swing) * 0.1;

        let mut inc = [0.0f32; VOICES];
        let mut env_step = [0.0f32; VOICES];
        let mut on = [false; VOICES];
        for n in 0..VOICES {
            let v = &mut self.voices[n];
            let target = p.level[n];
            let k = share(if target > v.env { p.attack_s } else { p.release_s }, block);
            let mut next = v.env + (target - v.env) * k;
            if target == 0.0 && next < 4.0e-5 {
                next = 0.0;
            }
            env_step[n] = (next - v.env) * STEP;
            on[n] = v.env > 0.0 || next > 0.0;
            v.drift = wrap(v.drift + (0.05 + 0.017 * n as f32) * block);
            // Asleep or new: straight to the note.
            let glide = if v.note == 0.0 || !on[n] { 1.0 } else { share(p.glide_s, block) };
            v.note += (p.note[n] - v.note) * glide;
            let wander = p.drift * triangle(v.drift) + 0.03 * lfo;
            inc[n] = (440.0 / p.rate) * exp2((v.note + wander - 69.0) * (1.0 / 12.0));
        }
        let gain = 0.8 + p.shape * 3.0;
        let bend = p.shape;
        let fm = [p.modulation[0] * p.modulation[0] * 1.6, p.modulation[1] * p.modulation[1] * 1.6];

        // The filter, one pair of coefficients a block.
        self.cutoff += (p.cutoff + p.sweep * lfo - self.cutoff) * if self.cutoff == 0.0 { 1.0 } else { 0.15 };
        let x = (32.7 * core::f32::consts::PI / p.rate) * exp2(self.cutoff.max(0.3).min(9.2));
        let x = x.min(1.2);
        // tan(x), good to 1.2.
        let g = x * (15.0 - x * x) / (15.0 - 6.0 * x * x);
        let damp = 1.7 - 1.55 * p.resonance;
        let a1 = 1.0 / (1.0 + g * (g + damp));
        let a2 = g * a1;
        // A sharp peak takes some level away from the rest.
        let trim = 1.0 - 0.35 * p.resonance;
        let has_delay = lines.is_some();
        let mut read = [0.0f32; 2];
        let mut read_step = [0.0f32; 2];
        for c in 0..2 {
            let ratio = if c == 0 { 1.0 } else { 0.731 };
            let sway = if c == 0 { self.swing } else { -self.swing };
            let target = (p.delay_s * ratio * p.rate * (1.0 + 0.012 * sway)).max(96.0).min(LINE as f32 - 200.0);
            if self.time[c] == 0.0 {
                self.time[c] = target;
            }
            let next = self.time[c] + (target - self.time[c]) * 0.015;
            read[c] = self.time[c];
            read_step[c] = (next - self.time[c]) * STEP;
            self.time[c] = next;
        }
        let wet_to = if has_delay { p.delay } else { 0.0 };
        // From here to there in this block.
        let way = |from: &mut f32, to: f32| {
            let was = *from;
            *from = near(was, to);
            (was, (*from - was) * STEP)
        };
        let (mut width, width_step) = way(&mut self.width, p.width);
        let (wet, wet_step) = way(&mut self.wet, wet_to);
        let (drive, drive_step) = way(&mut self.drive, p.drive);

        let mut taps = [[0.0f32; CHUNK]; 2];
        let mut line = [0.0f32; CHUNK];
        let chunks = left.as_chunks_mut::<CHUNK>().0.iter_mut().zip(right.as_chunks_mut::<CHUNK>().0);
        for (chunk, (left, right)) in chunks.enumerate() {
            // ---- Voices ----
            match p.source {
                0 => self.voices(left, right, &inc, &fm, &env_step, &on, gain, bend, |r| [r[1], r[0], r[3], r[2]]),
                1 => self.voices(left, right, &inc, &fm, &env_step, &on, gain, bend, |r| [r[2], r[3], r[0], r[1]]),
                _ => self.voices(left, right, &inc, &fm, &env_step, &on, gain, bend, |r| {
                    let all = r[0] + r[1] + r[2] + r[3];
                    [all - r[0], all - r[1], all - r[2], all - r[3]].map(|x| x * 0.6)
                }),
            }

            // ---- Filter ----
            let [[mut la, mut lb], [mut ra, mut rb]] = self.filter;
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                width += width_step;
                let side = *r * width;
                let (l3, r3) = ((*l + side) * trim - lb, (*l - side) * trim - rb);
                let (l1, r1) = (a1 * la + a2 * l3, a1 * ra + a2 * r3);
                let (l2, r2) = (lb + g * l1, rb + g * r1);
                // The resonance rounds off instead of running away.
                let (lband, rband) = (2.0 * l1 - la, 2.0 * r1 - ra);
                la = if lband > 1.5 || lband < -1.5 { 1.5 * soft(lband * (1.0 / 1.5)) } else { lband };
                ra = if rband > 1.5 || rband < -1.5 { 1.5 * soft(rband * (1.0 / 1.5)) } else { rband };
                lb = 2.0 * l2 - lb;
                rb = 2.0 * r2 - rb;
                (*l, *r) = (l2, r2);
            }
            self.filter = [[la, lb], [ra, rb]];

            // ---- Delay ----
            let at = |n: usize| (chunk + n) as f32 * CHUNK as f32;
            if let Some((one, two)) = lines.as_deref_mut().and_then(|lines| lines.split_at_mut_checked(LINE)) {
                let write = self.write as usize & (LINE - 1) & !(CHUNK - 1);
                for ((line, taps), (read, step)) in [&*one, &*two].into_iter().zip(&mut taps).zip(read.iter().zip(&read_step)) {
                    tape::read(line, write, read + step * at(0), read + step * at(1), taps);
                }
                let wet = [wet + wet_step * at(0), wet + wet_step * at(1)];
                let feed = wet.map(|wet| wet * 0.85);
                blend(&mut line, false, left, [1.0; 2], &taps[1], feed);
                soften(&mut line, 1.0, 1.0);
                tape::write(one, write, &line);
                blend(&mut line, false, right, [1.0; 2], &taps[0], feed);
                soften(&mut line, 1.0, 1.0);
                tape::write(two, write, &line);
                self.write = (write + CHUNK) as u32;
                line = *left;
                blend(left, false, &line, [1.0; 2], &taps[0], wet);
                line = *right;
                blend(right, false, &line, [1.0; 2], &taps[1], wet);
            }

            // ---- Drive and limiter ----
            // Off centre, darker, and not louder. Bent lines are as good as
            // straight ones over a third of a millisecond.
            let here = |n: usize| {
                let drive = drive + drive_step * at(n);
                [1.0 + 9.0 * drive, 0.15 * drive, 1.0 / (1.0 + 1.4 * drive), 0.9 - 0.55 * drive]
            };
            let [mut push, mut off, mut make_up, dark] = here(0);
            let mut to = [0.0; 3];
            if drive_step != 0.0 {
                let there = here(1);
                to = [there[0] - push, there[1] - off, there[2] - make_up].map(|way| way * (1.0 / CHUNK as f32));
            }
            let ([mut tl, mut tr], [mut dl, mut dr], mut limit) = (self.tone, self.dc, self.limit);
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                push += to[0];
                off += to[1];
                make_up += to[2];
                tl += (soft(*l * push + off) * make_up - tl) * dark;
                tr += (soft(*r * push + off) * make_up - tr) * dark;
                dl += (tl - dl) * 0.0007;
                dr += (tr - dr) * 0.0007;
                let (x, y) = ((tl - dl) * 0.42, (tr - dr) * 0.42);
                // Instant up, 80 ms down.
                let (a, b) = (size(x), size(y));
                let peak = if a > b { a } else { b };
                limit = if peak > limit { peak } else { limit * 0.999_74 };
                let g = if limit > CEILING { CEILING / limit } else { 1.0 };
                (*l, *r) = (x * g, y * g);
            }
            (self.tone, self.dc, self.limit) = ([tl, tr], [dl, dr], limit);
        }
    }

    /// A chunk of the four voices: the middle into `mid`, the sides into `side`.
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn voices(
        &mut self,
        mid: &mut [f32; CHUNK],
        side: &mut [f32; CHUNK],
        inc: &[f32; VOICES],
        fm: &[f32; 2],
        env_step: &[f32; VOICES],
        on: &[bool; VOICES],
        gain: f32,
        bend: f32,
        sources: impl Fn([f32; VOICES]) -> [f32; VOICES],
    ) {
        /// What a voice needs at every sample, side by side.
        #[derive(Clone, Copy, Default)]
        struct Run {
            source: usize,
            dc: f32,
            phase: f32,
            inc: f32,
            fm: f32,
            env: f32,
            env_step: f32,
            place: f32,
        }
        let mut runs = [Run::default(); VOICES];
        let mut count = 0;
        for (n, (v, on)) in self.voices.iter_mut().zip(on).enumerate() {
            if !on {
                v.raw = 0.0;
                continue;
            }
            runs[count] = Run {
                source: n,
                dc: v.dc,
                phase: v.phase,
                inc: inc[n],
                fm: inc[n] * fm[n / 2] * (1.0 - 0.0005),
                env: v.env,
                env_step: env_step[n],
                place: PLACE[n] * 0.33,
            };
            count += 1;
        }
        let runs = &mut runs[..count.min(VOICES)];
        let mut raw = self.voices.map(|v| v.raw);
        for (out_mid, out_side) in mid.iter_mut().zip(side) {
            let from = sources(raw);
            let (mut mid, mut side) = (0.0f32, 0.0f32);
            for v in runs.iter_mut() {
                let n = v.source & (VOICES - 1);
                // The middle of the source kept at zero: two voices that
                // stop each other start again.
                let away = from[n] - v.dc;
                v.dc += away * 0.0005;
                v.phase = turn(v.phase + v.inc + v.fm * away);
                let t = 1.0 - 4.0 * size(v.phase - 0.5);
                let x = clamp1(t * gain);
                let square = (x * 0.8) * (1.5 - 0.5 * x * x);
                let x = t + (square - t) * bend;
                v.env += v.env_step;
                raw[n] = x;
                let x = x * v.env;
                mid += x;
                side += x * v.place;
            }
            (*out_mid, *out_side) = (mid * 0.33, side);
        }
        for v in runs {
            let to = &mut self.voices[v.source & (VOICES - 1)];
            (to.dc, to.phase, to.env) = (v.dc, v.phase, v.env);
        }
        for (v, raw) in self.voices.iter_mut().zip(raw) {
            v.raw = raw;
        }
    }
}

#[inline(always)]
fn size(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7fff_ffff)
}

/// A voice's sound at a point of its turn, before its envelope.
#[inline(always)]
pub fn raw(phase: f32, shape: f32) -> f32 {
    let t = triangle(phase);
    let x = clamp1(t * (0.8 + shape * 3.0));
    let square = (x * 0.8) * (1.5 - 0.5 * x * x);
    t + (square - t) * shape
}

/// The square root.
#[inline(always)]
pub fn root(x: f32) -> f32 {
    #[cfg(target_arch = "arm")]
    {
        let y: f32;
        unsafe {
            core::arch::asm!("vsqrt.f32 {y}, {x}", y = lateout(sreg) y, x = in(sreg) x, options(pure, nomem, nostack));
        }
        y
    }
    #[cfg(not(target_arch = "arm"))]
    x.sqrt()
}

/// The engine as the display sees it, while the interrupt goes on writing it.
#[derive(Clone, Copy)]
pub struct Sight(pub *const Engine);

impl Sight {
    /// The voices, all of the same block.
    pub unsafe fn seen(self) -> Seen {
        let read = || unsafe {
            let voices = (&raw const (*self.0).voices).cast::<Voice>();
            let mut seen = Seen::default();
            for n in 0..VOICES {
                let v = voices.add(n).read_volatile();
                (seen.phase[n], seen.env[n], seen.dc[n], seen.note[n]) = (v.phase, v.env, v.dc, v.note);
            }
            seen
        };
        let mut seen = read();
        for _ in 0..3 {
            let again = read();
            if again.phase == seen.phase {
                break;
            }
            seen = again;
        }
        seen
    }
}
