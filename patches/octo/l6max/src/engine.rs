//! OCTO, the light engine for the L6max: four free generators in two pairs.
//!
//! Each: a triangle bent toward a square (FORMA), an envelope, a level, and
//! other voices' sound on its pitch (MOD). After them a resonant low-pass, a
//! pair of crossed delays whose times the double LFO moves, a distortion. Slow things
//! move once a block. Written from the OCTO of the FM-1 (integers) in `f32`.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub const VOICES: usize = 4;
pub const FRAMES: usize = 64;
const RATE: f32 = 48_000.0;
/// Where the voices stand with WIDTH all open: 1 = left.
const PLACE: [f32; VOICES] = [0.9, -0.9, 0.35, -0.35];
/// One delay line, 16-bit samples (1.36 s).
pub const LINE: usize = 65_536;
/// Loudest sample out, full scale 1.
pub const CEILING: f32 = 0.3;

#[derive(Clone, Copy)]
pub struct Parameters {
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

/// How much of the way a one-pole goes in a block with time `t` seconds.
#[inline(always)]
fn share(t: f32) -> f32 {
    const BLOCK: f32 = FRAMES as f32 / RATE;
    BLOCK / (t.max(0.0) + BLOCK)
}

/// 2^x, about 0.1 cents of error.
#[inline(always)]
pub fn exp2(x: f32) -> f32 {
    let x = x.max(-60.0).min(60.0);
    let whole = (x + 64.0) as i32 - 64;
    let f = x - whole as f32;
    let m = 1.0 + f * (0.693_147_2 + f * (0.240_226_5 + f * (0.055_803_3 + f * (0.009_010_2 + f * 0.001_812_8))));
    m * f32::from_bits(((whole + 127) as u32) << 23)
}

#[inline(always)]
fn triangle(phase: f32) -> f32 {
    let x = phase - 0.5;
    1.0 - 4.0 * if x < 0.0 { -x } else { x }
}

#[inline(always)]
fn clamp1(x: f32) -> f32 {
    if x > 1.0 { 1.0 } else if x < -1.0 { -1.0 } else { x }
}

/// Straight for soft sounds, flat at +-1 from +-1.5 on.
#[inline(always)]
fn soft(x: f32) -> f32 {
    let x = clamp1(x * (2.0 / 3.0));
    x * (1.5 - 0.5 * x * x)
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
        // The double LFO, once a block.
        self.lfo[0] = wrap(self.lfo[0] + p.lfo_hz * (FRAMES as f32 / RATE));
        self.lfo[1] = wrap(self.lfo[1] + p.lfo_hz * (0.37 * FRAMES as f32 / RATE));
        let lfo = 0.5 * (triangle(self.lfo[0]) + triangle(self.lfo[1]));
        self.swing += (lfo - self.swing) * 0.1;

        let mut inc = [0.0f32; VOICES];
        let mut env_step = [0.0f32; VOICES];
        let mut on = [false; VOICES];
        for n in 0..VOICES {
            let v = &mut self.voices[n];
            let target = p.level[n];
            let k = share(if target > v.env { p.attack_s } else { p.release_s });
            let mut next = v.env + (target - v.env) * k;
            if target == 0.0 && next < 4.0e-5 {
                next = 0.0;
            }
            env_step[n] = (next - v.env) * STEP;
            on[n] = v.env > 0.0 || next > 0.0;
            v.drift = wrap(v.drift + (0.05 + 0.017 * n as f32) * (FRAMES as f32 / RATE));
            // Asleep or new: straight to the note.
            let glide = if v.note == 0.0 || !on[n] { 1.0 } else { share(p.glide_s) };
            v.note += (p.note[n] - v.note) * glide;
            let wander = p.drift * triangle(v.drift) + 0.03 * lfo;
            inc[n] = (440.0 / RATE) * exp2((v.note + wander - 69.0) * (1.0 / 12.0));
        }
        let gain = 0.8 + p.shape * 3.0;
        let bend = p.shape;
        let fm = [p.modulation[0] * p.modulation[0] * 1.6, p.modulation[1] * p.modulation[1] * 1.6];

        // The filter, one pair of coefficients a block.
        self.cutoff += (p.cutoff + p.sweep * lfo - self.cutoff) * if self.cutoff == 0.0 { 1.0 } else { 0.15 };
        let x = (32.7 * core::f32::consts::PI / RATE) * exp2(self.cutoff.max(0.3).min(9.2));
        let x = x.min(1.2);
        // tan(x), good to 1.2.
        let g = x * (15.0 - x * x) / (15.0 - 6.0 * x * x);
        let damp = 1.7 - 1.55 * p.resonance;
        let a1 = 1.0 / (1.0 + g * (g + damp));
        let a2 = g * a1;
        // A sharp peak takes some level away from the rest.
        let trim = 1.0 - 0.35 * p.resonance;
        let width_step = (p.width - self.width) * (0.05 * STEP);

        let has_delay = lines.is_some();
        let mut read = [0.0f32; 2];
        let mut read_step = [0.0f32; 2];
        for c in 0..2 {
            let ratio = if c == 0 { 1.0 } else { 0.731 };
            let sway = if c == 0 { self.swing } else { -self.swing };
            let target = (p.delay_s * ratio * RATE * (1.0 + 0.012 * sway)).max(96.0).min(LINE as f32 - 200.0);
            if self.time[c] == 0.0 {
                self.time[c] = target;
            }
            let next = self.time[c] + (target - self.time[c]) * 0.015;
            read[c] = self.time[c];
            read_step[c] = (next - self.time[c]) * STEP;
            self.time[c] = next;
        }
        let wet_to = if has_delay { p.delay } else { 0.0 };
        let wet_step = (wet_to - self.wet) * (0.05 * STEP);
        let drive_step = (p.drive - self.drive) * (0.05 * STEP);

        for i in 0..FRAMES {
            self.width += width_step;
            let raw = [self.voices[0].raw, self.voices[1].raw, self.voices[2].raw, self.voices[3].raw];
            let sources = match p.source {
                0 => [raw[1], raw[0], raw[3], raw[2]],
                1 => [raw[2], raw[3], raw[0], raw[1]],
                _ => {
                    let all = raw[0] + raw[1] + raw[2] + raw[3];
                    [all - raw[0], all - raw[1], all - raw[2], all - raw[3]].map(|x| x * 0.6)
                }
            };
            let (mut mid, mut side) = (0.0f32, 0.0f32);
            for n in 0..VOICES {
                let v = &mut self.voices[n];
                if !on[n] {
                    v.raw = 0.0;
                    continue;
                }
                // The middle of the source kept at zero: two voices that
                // stop each other start again.
                v.dc += (sources[n] - v.dc) * 0.0005;
                v.phase = wrap(v.phase + inc[n] * (1.0 + fm[n / 2] * (sources[n] - v.dc)));
                let t = triangle(v.phase);
                let x = clamp1(t * gain);
                let square = x * (1.5 - 0.5 * x * x);
                let x = t + (square * 0.8 - t) * bend;
                v.env += env_step[n];
                v.raw = x;
                let x = x * v.env;
                mid += x;
                side += x * PLACE[n];
            }
            let mid = mid * 0.33;
            let side = side * 0.33 * self.width;
            let mut dry = [mid + side, mid - side];
            for (x, state) in dry.iter_mut().zip(self.filter.iter_mut()) {
                let v3 = *x * trim - state[1];
                let v1 = a1 * state[0] + a2 * v3;
                let v2 = state[1] + g * v1;
                // The resonance rounds off instead of running away.
                let band = 2.0 * v1 - state[0];
                state[0] = if band > 1.5 || band < -1.5 { 1.5 * soft(band * (1.0 / 1.5)) } else { band };
                state[1] = 2.0 * v2 - state[1];
                *x = v2;
            }

            self.wet += wet_step;
            let mut out = dry;
            if let Some(lines) = lines.as_deref_mut() {
                let mask = LINE as u32 - 1;
                let mut taps = [0.0f32; 2];
                for c in 0..2 {
                    read[c] += read_step[c];
                    let whole = read[c] as u32;
                    let f = read[c] - whole as f32;
                    let at = self.write.wrapping_sub(whole);
                    let base = c * LINE;
                    let s0 = lines[base + (at & mask) as usize] as f32;
                    let s1 = lines[base + (at.wrapping_sub(1) & mask) as usize] as f32;
                    taps[c] = (s0 + (s1 - s0) * f) * (1.0 / 32_000.0);
                }
                let feed = self.wet * 0.85;
                let at = (self.write & mask) as usize;
                lines[at] = (soft(dry[0] + taps[1] * feed) * 32_000.0) as i16;
                lines[LINE + at] = (soft(dry[1] + taps[0] * feed) * 32_000.0) as i16;
                self.write = self.write.wrapping_add(1);
                out[0] += taps[0] * self.wet;
                out[1] += taps[1] * self.wet;
            }

            self.drive += drive_step;
            let push = 1.0 + 9.0 * self.drive;
            // Off centre, darker, and not louder.
            let make_up = 1.0 / (1.0 + 1.4 * self.drive);
            for c in 0..2 {
                let d = soft(out[c] * push + 0.15 * self.drive) * make_up;
                self.tone[c] += (d - self.tone[c]) * (0.9 - 0.55 * self.drive);
                self.dc[c] += (self.tone[c] - self.dc[c]) * 0.0007;
                out[c] = (self.tone[c] - self.dc[c]) * 0.42;
            }
            // Limiter: instant up, 80 ms down.
            let peak = out[0].max(-out[0]).max(out[1].max(-out[1]));
            self.limit = if peak > self.limit { peak } else { self.limit * 0.999_74 };
            let g = if self.limit > CEILING { CEILING / self.limit } else { 1.0 };
            left[i] = out[0] * g;
            right[i] = out[1] * g;
        }
    }
}
