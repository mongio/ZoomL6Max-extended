//! GRANA, the granular engine of the L6max: four voices of up to eight grains
//! each, taken from the sounds of four layers. Every grain picks one of the
//! layers that sound. Four engines: CLASSICO, STIRAMENTO, FORMANTI, RISONATORE.
//!
//! The rules and the curves are those of the FM-1's GRANA (integers, 44.1 kHz),
//! written again in `f32` at the mixer's rate without its effects. New here: layers
//! read from a sound still being recorded, each layer to a lane of its own,
//! volumes heard at once, a scan at each sound's own pace.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::exp2;
use super::tables::{POINTS, WINDOWS};

pub const VOICES: usize = 4;
pub const GRAINS: usize = 8;
pub const LAYERS: usize = 4;
pub const FRAMES: usize = 64;
/// The longest string of RISONATORE, samples (47 Hz at 48 kHz).
pub const STRING: usize = 1024;
/// Loudest sample out, full scale 1.
pub const CEILING: f32 = 0.3;
/// Before the limiter: grains have high peaks and little body.
const DRIVE: f32 = 3.2;
const BLOCK: f32 = FRAMES as f32;
/// The window moves in straight lines this long.
const LINE: usize = 8;
/// Places in a sound are frames in 1/4096.
const ONE: f32 = 4096.0;

// The parameters, one byte each, in the order they are stored (never to change).
pub const POSITION: usize = 0;
pub const AREA: usize = 1;
pub const SCAN: usize = 2;
pub const DIRECTION: usize = 3;
pub const SIZE: usize = 4;
pub const DENSITY: usize = 5;
pub const SPRAY: usize = 6;
pub const PITCH: usize = 7;
pub const ENGINE: usize = 8;
pub const KNOB: usize = 9;
pub const WINDOW: usize = 13;
pub const REVERSE: usize = 14;
pub const JITTER: usize = 15;
pub const ATTACK: usize = 16;
pub const RELEASE: usize = 17;
pub const CUTOFF: usize = 18;
pub const PEAK: usize = 19;
pub const SPREAD: usize = 20;
pub const LEAP: usize = 21;
pub const RESTART: usize = 22;
pub const TEMPO: usize = 23;
pub const LFO: usize = 24;
pub const VOLUMES: usize = 32;
pub const PITCHES: usize = 36;
pub const PANS: usize = 40;
pub const STARTS: usize = 44;
pub const AREAS: usize = 48;
pub const COUNT: usize = 52;
pub type Values = [u8; COUNT];

/// The highest value of each.
pub const TOP: Values = [
    200, 200, 200, 3, 63, 63, 100, 48, //
    3, 100, 100, 100, 100, 3, 100, 100, //
    63, 63, 200, 100, 100, 100, 1, 220, //
    6, 133, 200, DESTINATIONS as u8 - 1, 6, 133, 200, DESTINATIONS as u8 - 1, //
    100, 100, 100, 100, 240, 240, 240, 240, //
    200, 200, 200, 200, 200, 200, 200, 200, //
    100, 100, 100, 100,
];

pub const CLASSIC: u8 = 0;
pub const STRETCH: u8 = 1;
pub const FORMANT: u8 = 2;
pub const RESONATOR: u8 = 3;
/// Each engine's own four knobs when it is first chosen.
pub const KNOBS: [[u8; 4]; 4] = [[0, 0, 0, 50], [20, 30, 15, 20], [50, 40, 10, 25], [75, 55, 0, 80]];

/// From this speed on an LFO goes in time: a cycle in 16, 8 ... 1/4 beats.
pub const IN_TIME: u8 = 127;
// What an LFO may move.
const TO_CUTOFF: usize = 7;
const TO_PEAK: usize = 8;
const TO_VOLUME: usize = 9;
const TO_SPREAD: usize = 10;
const TO_CROSS: usize = 11;
const TO_ROUND: usize = 12;
const TO_KNOBS: usize = 13;
const TO_PITCHES: usize = 17;
const TO_PANS: usize = 21;
const TO_SPEED: usize = 25;
const TO_DEPTH: usize = 26;
pub const DESTINATIONS: usize = 27;

/// What a layer reads.
#[derive(Clone, Copy)]
pub struct Sound<'a> {
    /// `frames` samples and the first one again.
    pub data: &'a [i16],
    pub frames: u32,
    /// Frames of the sound a frame out, at its own pitch.
    pub rate: f32,
    pub gain: f32,
    /// A sound that goes round: `write` is where the next frame goes.
    pub live: bool,
    /// The live sound stands still.
    pub frozen: bool,
    pub write: u32,
    /// Another number, another sound.
    pub generation: u32,
    /// Its last block.
    pub closing: bool,
}

#[derive(Clone, Copy)]
pub struct Key {
    pub gate: bool,
    /// Another number: the note starts again.
    pub count: u32,
    /// Semitones from middle C.
    pub note: f32,
    pub velocity: f32,
}

#[derive(Clone, Copy)]
pub struct Now {
    /// Samples a second.
    pub rate: f32,
    pub keys: [Key; VOICES],
    /// Semitones.
    pub bend: f32,
    /// Quarter notes since the start, over sixteen, and a frame's worth.
    pub beats: f32,
    pub beat: f32,
    /// One bit a layer.
    pub muted: u32,
    /// How many of each may sound.
    pub voices: usize,
    pub grains: usize,
    /// A lane for each layer instead of left and right.
    pub separate: bool,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Grain {
    on: bool,
    layer: u8,
    delay: u16,
    generation: u32,
    place: i32,
    step: i32,
    /// What the step gains in a line of the window.
    bend: i32,
    phase: f32,
    speed: f32,
    level: f32,
    gain: [f32; 2],
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Voice {
    grains: [Grain; GRAINS],
    active: bool,
    count: u32,
    env: f32,
    /// Frames to the next grain.
    timer: f32,
    /// How far the scan went through each layer's area, 0-1.
    heads: [f32; LAYERS],
    period: f32,
    vibrato: f32,
    write: u32,
    low: f32,
    all: [f32; 2],
    /// The middle of what plucks the string, kept out of it.
    dc: f32,
    share: [f32; LAYERS],
}

/// All zeros is a valid state.
#[repr(C)]
pub struct Engine {
    voices: [Voice; VOICES],
    /// The scan every voice shares when RIPARTENZA is off.
    heads: [f32; LAYERS],
    leap: f32,
    seed: u32,
    /// Each layer's volume now.
    lanes: [f32; LAYERS],
    lfo: [f32; 2],
    steps: [[f32; 2]; 2],
    /// What the LFOs add, -1..1 of the range of each.
    moves: [f32; DESTINATIONS],
    cutoff: f32,
    filter: [[f32; 2]; LAYERS],
    dc: [f32; LAYERS],
    limit: [f32; LAYERS],
    /// For the display: where each layer's area starts and how long it is, and
    /// the way of the scan.
    shown: [[f32; 2]; LAYERS],
    way: u32,
    bus: [[f32; FRAMES]; LAYERS],
}

/// A block's numbers, from the parameters.
struct Shape {
    rate: f32,
    engine: u8,
    direction: u8,
    head: [f32; LAYERS],
    place: [f32; LAYERS],
    area: [f32; LAYERS],
    spray: [f32; LAYERS],
    tune: [f32; LAYERS],
    pan: [f32; LAYERS],
    volume: [f32; LAYERS],
    open: [bool; LAYERS],
    grain: f32,
    period: f32,
    pitch: f32,
    jitter: f32,
    window: usize,
    reverse: f32,
    attack: f32,
    release: f32,
    spread: f32,
    gain: f32,
    rhythm: f32,
    chaos: f32,
    leaps: u32,
    leap: f32,
    slide: f32,
    octaves: f32,
    formant: f32,
    breath: f32,
    vibrato: f32,
    feedback: f32,
    damp: f32,
    bell: f32,
    ring: f32,
    pluck: f32,
}

#[inline(always)]
fn fraction(x: f32) -> f32 {
    let f = x - x as i32 as f32;
    if f < 0.0 { f + 1.0 } else { f }
}

#[inline(always)]
fn root(x: f32) -> f32 {
    // Two steps of Newton after a guess from the exponent: 0.1 %.
    if x <= 0.0 {
        return 0.0;
    }
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1fbd_1df5);
    y = 0.5 * (y + x / y);
    0.5 * (y + x / y)
}

/// -1..1, a parabola bent to a sine.
fn sine(phase: f32) -> f32 {
    let x = 2.0 * phase - 1.0;
    let y = -4.0 * x * (1.0 - x.max(-x));
    y * (0.775 + 0.225 * y.max(-y))
}

fn random(seed: &mut u32) -> u32 {
    let mut x = if *seed == 0 { 0x1234_5678 } else { *seed };
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *seed = x;
    x
}

/// 0..1.
fn chance(seed: &mut u32) -> f32 {
    (random(seed) >> 8) as f32 * (1.0 / 16_777_216.0)
}

/// -1..1.
fn either(seed: &mut u32) -> f32 {
    2.0 * chance(seed) - 1.0
}

/// -ln(u) for `u` a chance.
fn wait(seed: &mut u32) -> f32 {
    let u = chance(seed).max(1.0e-5);
    let bits = u.to_bits();
    let whole = (bits >> 23) as i32 - 127;
    let m = f32::from_bits(bits & 0x7f_ffff | 0x3f80_0000) - 1.0;
    // log2(1 + m) within 0.01.
    -(whole as f32 + m * (1.3465 - 0.3465 * m)) * 0.693_147
}

// The knobs' own scales, as the screen writes them.
pub fn size_ms(value: f32) -> f32 {
    5.0 * exp2(value * (8.228_819 / 63.0))
}
pub fn density_hz(value: f32) -> f32 {
    exp2(value * (6.906_891 / 63.0))
}
pub fn envelope_ms(value: f32) -> f32 {
    2.0 * exp2(value * (10.965_784 / 63.0))
}
/// Cycles a second; from `IN_TIME` on it is in beats instead.
pub fn lfo_hz(value: f32) -> f32 {
    exp2(value * (10.228_819 / 126.0)) * (1.0 / 60.0)
}
pub fn lfo_beats(value: u8) -> f32 {
    16.0 / (1u32 << value.saturating_sub(IN_TIME).min(6)) as f32
}
/// A cent a click near the centre, then a quarter tone.
pub fn layer_cents(value: u8) -> i32 {
    let d = i32::from(value) - 120;
    let a = d.abs();
    let c = if a <= 25 { a } else { (25 * a - 600).min(2400) };
    if d < 0 { -c } else { c }
}
/// Hertz of FILTRO.
pub fn cutoff_hz(value: f32) -> f32 {
    30.0 * exp2(value * (9.0 / 200.0))
}

/// The gain that brings a sound, `peak` and `power` (its mean square) of full
/// scale 1, near the others.
pub fn even_gain(peak: f32, power: f32) -> f32 {
    (0.2 / root(power).max(1.0e-4)).min(1.6 / peak.max(1.0e-4)).min(12.0)
}

impl Engine {
    fn lfos(&mut self, v: &Values, now: &Now) {
        self.moves = [0.0; DESTINATIONS];
        // The second first: it may move the first one's speed or depth.
        for n in [1usize, 0] {
            let base = LFO + 4 * n;
            let (mut speed, mut depth) = (v[base + 1], f32::from(v[base + 2]) - 100.0);
            if n == 0 {
                speed = (f32::from(speed) + self.moves[TO_SPEED] * 133.0).max(0.0).min(133.0) as u8;
                depth = (depth + self.moves[TO_DEPTH] * 100.0).max(-100.0).min(100.0);
            }
            let before = self.lfo[n];
            let phase = if speed < IN_TIME {
                fraction(before + lfo_hz(f32::from(speed)) * (BLOCK / now.rate))
            } else {
                fraction(now.beats / lfo_beats(speed))
            };
            self.lfo[n] = phase;
            if phase < before {
                self.steps[n] = [self.steps[n][1], either(&mut self.seed)];
            }
            let [old, new] = self.steps[n];
            let wave = match v[base] {
                1 => if phase < 0.5 { 4.0 * phase - 1.0 } else { 3.0 - 4.0 * phase },
                2 => 2.0 * phase - 1.0,
                3 => 1.0 - 2.0 * phase,
                4 => if phase < 0.5 { 1.0 } else { -1.0 },
                5 => new,
                6 => old + (new - old) * phase,
                _ => sine(phase),
            };
            // Fine near zero.
            let depth = depth * depth.max(-depth) * 1.0e-4;
            if let Some(to) = self.moves.get_mut(usize::from(v[base + 3])) {
                *to = (*to + wave * depth).max(-1.0).min(1.0);
            }
        }
    }

    fn shape(&self, v: &Values, now: &Now, sounds: &[Sound; LAYERS]) -> Shape {
        // A value with its LFO, inside its range.
        let moved = |index: usize, to: usize| {
            let top = f32::from(TOP[index]);
            (f32::from(v[index]) + self.moves[to] * top).max(0.0).min(top)
        };
        let engine = v[ENGINE];
        let area = moved(AREA, 1) * (1.0 / 200.0);
        let area = area * area;
        let scan = moved(SCAN, 2) * 0.01;
        let size = size_ms(moved(SIZE, 3));
        let density = density_hz(moved(DENSITY, 4));
        let spray = moved(SPRAY, 5) * 0.01;
        let knob = |n: usize| moved(KNOB + n, TO_KNOBS + n) * 0.01;
        let [m1, m2, m3, m4] = [knob(0), knob(1), knob(2), knob(3)];
        let stretch = engine == STRETCH;
        let formant = engine == FORMANT;
        let direction = if stretch { 0 } else { v[DIRECTION] & 3 };

        let grain_ms = match engine {
            STRETCH => size.max(80.0).min(800.0),
            FORMANT => 2.0 + 28.0 * m2 * m2,
            _ => size,
        };
        let grain = grain_ms * (now.rate * 0.001);
        let period = if stretch { grain * 0.25 } else { now.rate / density };
        // About two at once in FORMANTI: `spawn` evens them out.
        let overlap = match engine {
            STRETCH => 4.0,
            FORMANT => 2.0,
            _ => (grain / period).max(1.0).min(now.grains as f32),
        };
        // The scan's speed, 1 = the sound's own.
        let speed = match engine {
            STRETCH => m1 * m1,
            FORMANT => 0.0,
            _ => scan,
        };

        let loss = (16.0 + 3277.0 * (1.0 - m1) * (1.0 - m1)) * (1.0 / 32_768.0);
        // The pluck: a grain's loudness when the string dies before the next
        // one, less as they pile up.
        let pluck = root(loss * 262.0 / (density * grain_ms * 0.001).max(0.001)).max(0.01).min(3.0);
        let classic = engine == CLASSIC;

        let mut s = Shape {
            rate: now.rate,
            engine,
            direction,
            head: [0.0; LAYERS],
            place: [0.0; LAYERS],
            area: [0.0; LAYERS],
            spray: [0.0; LAYERS],
            tune: [0.0; LAYERS],
            pan: [0.0; LAYERS],
            volume: [0.0; LAYERS],
            open: [false; LAYERS],
            grain,
            period,
            pitch: f32::from(v[PITCH]) - 24.0 + 24.0 * self.moves[6] + now.bend,
            jitter: match engine {
                STRETCH => 0.4 * m4,
                FORMANT => 0.0,
                _ => 0.12 * f32::from(v[JITTER]),
            },
            window: if stretch { 0 } else { usize::from(v[WINDOW] & 3) },
            reverse: if stretch { 0.0 } else { f32::from(v[REVERSE]) * 0.01 },
            attack: 1000.0 / (now.rate * envelope_ms(f32::from(v[ATTACK]))),
            release: 1000.0 / (now.rate * envelope_ms(f32::from(v[RELEASE]))),
            spread: moved(SPREAD, TO_SPREAD) * 0.01,
            gain: 1.2 * (1.0 + self.moves[TO_VOLUME]) / root(overlap),
            rhythm: 0.0,
            chaos: if classic { m2 } else { 0.0 },
            leaps: 0,
            leap: 0.0,
            slide: if classic { 24.0 * (m4 - 0.5) } else { 0.0 },
            octaves: m3,
            formant: 24.0 * (m1 - 0.5),
            breath: 0.031 * m3,
            vibrato: 0.5 * m4,
            feedback: 1.0 - loss,
            damp: 0.122 + 0.876 * m2,
            bell: 0.75 * m3 * m3,
            ring: m4,
            pluck,
        };
        if classic {
            if m1 > 0.0 {
                // 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32.
                const STEPS: [f32; 6] = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0];
                s.rhythm = STEPS[((m1 * 100.0 - 1.0).max(0.0) * 0.06) as usize % 6];
            }
            if m3 > 0.0 {
                // Three bands, each from now and then to always.
                let at = (m3 * 100.0 - 1.0).max(0.0) * (1.0 / 34.0);
                s.leaps = 1 + (at as u32).min(2);
                s.leap = 0.25 + 0.75 * (at - (s.leaps - 1) as f32).min(1.0);
            }
        }
        for n in 0..LAYERS {
            let sound = &sounds[n];
            let frames = sound.frames as f32;
            let start = f32::from(v[POSITION]) * (1.0 / 200.0)
                + self.moves[0]
                + (f32::from(v[STARTS + n]) - 100.0) * (1.0 / 200.0);
            let share = area * f32::from(v[AREAS + n]) * 0.01;
            s.area[n] = (share * frames).max(64.0);
            let start = fraction(start);
            let paced = speed * sound.rate;
            if sound.live {
                // Back in time from now: fine where it is recent.
                s.place[n] = start * start * frames;
                s.spray[n] = spray * spray * 2.0 * now.rate;
                // Its time already runs: STIRAMENTO holds it back.
                s.head[n] = if stretch && !sound.frozen { paced - sound.rate } else { paced };
            } else {
                s.place[n] = start * frames;
                s.spray[n] = spray * 0.5 * frames;
                s.head[n] = paced;
            }
            if stretch {
                s.spray[n] = m2 * m2 * 0.5 * now.rate * sound.rate;
            } else if formant {
                s.spray[n] = m3 * 0.003 * now.rate;
            }
            s.head[n] *= BLOCK / s.area[n];
            match direction {
                1 => s.head[n] = -s.head[n],
                2 => s.head[n] *= 0.5,
                _ => {}
            }
            s.tune[n] = layer_cents(v[PITCHES + n]) as f32 * 0.01 + 24.0 * self.moves[TO_PITCHES + n];
            s.pan[n] = ((f32::from(v[PANS + n]) - 100.0) * 0.01 + self.moves[TO_PANS + n]).max(-1.0).min(1.0);
            let volume = f32::from(v[VOLUMES + n]) * 0.01;
            let mut volume = volume * volume;
            let cross = self.moves[TO_CROSS];
            if n == 0 {
                volume *= 1.0 - cross.max(0.0);
            } else if n == 1 {
                volume *= 1.0 + cross.min(0.0);
            }
            if self.round(v) {
                // The four layers in a ring, one after the other.
                let at = fraction(0.5 * self.moves[TO_ROUND] + 1.0) * LAYERS as f32;
                let away = at - n as f32;
                let away = away.max(-away);
                volume *= (1.0 - away.min(LAYERS as f32 - away)).max(0.0);
            }
            if now.muted >> n & 1 != 0 {
                volume = 0.0;
            }
            s.open[n] = sound.frames >= 256 && !sound.closing && volume > 0.0;
            s.volume[n] = volume;
        }
        s
    }

    /// An LFO goes round the layers.
    fn round(&self, v: &Values) -> bool {
        [LFO, LFO + 4].iter().any(|&n| usize::from(v[n + 3]) == TO_ROUND && v[n + 2] != 100)
    }

    /// `strings` is RISONATORE's; the first two lanes of `out` are left and
    /// right, or each layer has its own.
    pub fn render(
        &mut self,
        v: &Values,
        now: &Now,
        sounds: &[Sound; LAYERS],
        strings: &mut [[f32; STRING]; VOICES],
        out: &mut [[f32; FRAMES]; LAYERS],
    ) {
        self.lfos(v, now);
        let s = self.shape(v, now, sounds);
        self.shown = core::array::from_fn(|n| [s.place[n], s.area[n]]);
        self.way = s.direction.into();
        let count = if now.separate { LAYERS } else { 2 };
        for lane in out.iter_mut() {
            *lane = [0.0; FRAMES];
        }
        for n in 0..LAYERS {
            self.heads[n] = fraction(self.heads[n] + s.head[n]);
        }
        // Volumes go where they go in about 5 ms; a closing sound at once.
        let from = self.lanes;
        for n in 0..LAYERS {
            let to = s.volume[n];
            let next = from[n] + (to - from[n]) * 0.3;
            self.lanes[n] = if sounds[n].closing || sounds[n].frames < 256 {
                0.0
            } else if to == 0.0 && next < 1.0e-3 {
                0.0
            } else {
                next
            };
        }

        for index in 0..VOICES {
            let key = now.keys[index];
            let gate = key.gate && index < now.voices;
            let voice = &mut self.voices[index];
            if gate && (!voice.active || voice.count != key.count) {
                // A new note: its first grain at once.
                voice.active = true;
                voice.timer = 0.0;
                voice.count = key.count;
                let again = v[RESTART] != 0;
                for n in 0..LAYERS {
                    voice.heads[n] = fraction(if again { self.leap } else { self.heads[n] + self.leap });
                }
                let leap = f32::from(v[LEAP]) * 0.01;
                self.leap = fraction(self.leap + leap * leap);
                if again {
                    voice.env = 0.0;
                }
                voice.vibrato = 0.0;
                voice.period = 0.0;
                if s.engine == RESONATOR {
                    strings[index] = [0.0; STRING];
                    voice.low = 0.0;
                    voice.all = [0.0; 2];
                    voice.dc = 0.0;
                }
            }
            if !voice.active {
                continue;
            }

            let base = s.pitch + key.note;
            if s.engine == FORMANT && voice.period == 0.0 {
                voice.period = now.rate / 261.626 * exp2(-base * (1.0 / 12.0));
            }
            while gate && voice.timer < BLOCK {
                let at = voice.timer.max(0.0);
                spawn(voice, &s, now, sounds, key.note, at as u16, &mut self.seed);
                let seed = &mut self.seed;
                voice.timer += if s.engine == FORMANT {
                    let note = base + s.vibrato * sine(voice.vibrato);
                    let period = now.rate / 261.626 * exp2(-note * (1.0 / 12.0));
                    voice.period = period * (1.0 + s.breath * either(seed));
                    voice.period
                } else if s.rhythm > 0.0 {
                    // The next step of a grid every voice shares.
                    let step = now.beat * s.rhythm;
                    let here = now.beats * s.rhythm + voice.timer * step;
                    let mut to = (here + 0.01) as i32 as f32 + 1.0;
                    let luck = chance(seed) * 3.0;
                    if luck < s.chaos {
                        to += 1.0; // one left out
                    } else if luck < 2.0 * s.chaos {
                        to -= 0.5; // one in between
                    }
                    let to = (to - here) / step.max(1.0e-7);
                    if to < 32.0 { to + 0.5 / step.max(1.0e-7) } else { to }
                } else {
                    // From even to bunches and gaps.
                    let even = 1.0 + 0.1 * either(seed);
                    let loose = if s.chaos > 0.0 { wait(seed) } else { 0.0 };
                    s.period * (even + (loose - even) * s.chaos) + 1.0
                }
                .max(16.0);
            }
            voice.timer -= BLOCK;
            voice.vibrato = fraction(voice.vibrato + 5.5 * BLOCK / now.rate);
            for n in 0..LAYERS {
                voice.heads[n] = fraction(voice.heads[n] + s.head[n]);
            }

            // Held, with nothing after the grains: straight into the mix.
            let level = key.velocity * s.gain;
            let straight = gate && voice.env == 1.0 && s.engine != RESONATOR;
            let (volume, bus) = if straight { (level, &mut *out) } else { (1.0, &mut self.bus) };
            if !straight {
                for x in bus.iter_mut().take(count).flatten() {
                    *x = 0.0;
                }
            }
            let window = &WINDOWS[s.window];
            for grain in voice.grains.iter_mut() {
                if !grain.on {
                    continue;
                }
                let n = grain.layer as usize % LAYERS;
                let sound = &sounds[n];
                let ramp = [from[n], self.lanes[n]];
                if grain.generation != sound.generation || sound.frames < 256 || (ramp[0] == 0.0 && ramp[1] == 0.0) {
                    grain.on = false;
                    continue;
                }
                if now.separate {
                    grain.play(sound, window, ramp, volume, &mut bus[n], None);
                } else {
                    let [left, right, ..] = &mut *bus;
                    grain.play(sound, window, ramp, volume, left, Some(right));
                }
            }

            if straight {
                continue;
            }
            if s.engine == RESONATOR {
                voice.ring(&s, base, count, now.separate, &mut strings[index], &mut self.bus);
            }

            // The envelope, frame by frame, and into the mix.
            let mut env = voice.env;
            let slope = if gate { s.attack } else { -s.release };
            let mut gain = || {
                env += slope;
                if env > 1.0 {
                    env = 1.0;
                } else if env < 0.0 {
                    env = 0.0;
                }
                env * level
            };
            if let ([left, right, ..], [a, b, ..], false) = (&mut *out, &self.bus, now.separate) {
                for (((l, r), a), b) in left.iter_mut().zip(right).zip(a).zip(b) {
                    let gain = gain();
                    *l += a * gain;
                    *r += b * gain;
                }
            } else {
                for i in 0..FRAMES {
                    let gain = gain();
                    for (lane, bus) in out.iter_mut().zip(self.bus.iter()).take(count) {
                        lane[i] += bus[i] * gain;
                    }
                }
            }
            voice.env = env;
            if !gate && env == 0.0 {
                voice.active = false;
                for grain in voice.grains.iter_mut() {
                    grain.on = false;
                }
            }
        }

        self.finish(v, now.rate, count, out);
    }

    /// The low-pass and the limiter.
    fn finish(&mut self, v: &Values, rate: f32, count: usize, out: &mut [[f32; FRAMES]; LAYERS]) {
        let to = (f32::from(v[CUTOFF]) + 200.0 * self.moves[TO_CUTOFF]).max(0.0).min(200.0);
        let before = self.cutoff;
        self.cutoff += (to - self.cutoff) * 0.2;
        if to == 200.0 && self.cutoff > 199.5 {
            self.cutoff = 200.0;
        }
        let through = before == 200.0 && self.cutoff == 200.0 && v[PEAK] == 0;
        let peak = (f32::from(v[PEAK]) * 0.01 + self.moves[TO_PEAK]).max(0.0).min(1.0);
        let x = (core::f32::consts::PI / rate * cutoff_hz(self.cutoff)).min(1.2);
        // tan(x), good to 1.2.
        let g = x * (15.0 - x * x) / (15.0 - 6.0 * x * x);
        let damp = 2.0 * exp2(-4.3 * peak);
        let a1 = 1.0 / (1.0 + g * (g + damp));
        let a2 = g * a1;
        let trim = 1.0 - 0.45 * peak;
        for ((lane, state), dc) in out.iter_mut().zip(self.filter.iter_mut()).zip(self.dc.iter_mut()).take(count) {
            // Nothing under 5 Hz.
            for x in lane.iter_mut() {
                *dc += (*x - *dc) * 0.0007;
                *x -= *dc;
            }
            if through {
                *state = [0.0, *lane.last().unwrap_or(&0.0)];
            } else {
                for x in lane.iter_mut() {
                    let v3 = *x * trim - state[1];
                    let band = a1 * state[0] + a2 * v3;
                    let low = state[1] + g * band;
                    state[0] = (2.0 * band - state[0]).max(-4.0).min(4.0);
                    state[1] = 2.0 * low - state[1];
                    *x = low;
                }
            }
        }
        // Limiters: instant up, 80 ms down. Left and right move together.
        let together = if count == 2 { 2 } else { 1 };
        for (lanes, limit) in out[..count].chunks_mut(together).zip(self.limit.iter_mut()) {
            let mut held = *limit;
            let mut limited = |peak: f32| {
                let peak = peak * DRIVE;
                held = if peak > held { peak } else { held * 0.999_74 };
                if held > 1.0 { DRIVE * CEILING / held } else { DRIVE * CEILING }
            };
            match lanes {
                [left, right] => {
                    for (l, r) in left.iter_mut().zip(right) {
                        let (a, b) = (size(*l), size(*r));
                        let gain = limited(if a > b { a } else { b });
                        *l *= gain;
                        *r *= gain;
                    }
                }
                _ => {
                    for x in lanes.iter_mut().flatten() {
                        *x *= limited(size(*x));
                    }
                }
            }
            *limit = held;
        }
    }

    /// True when nothing is left to hear.
    pub fn silent(&self) -> bool {
        self.voices.iter().all(|v| !v.active)
    }

    /// Grains that sound now.
    pub fn grains(&self) -> usize {
        self.voices.iter().map(|v| v.grains.iter().filter(|g| g.on).count()).sum()
    }
}

/// The engine as the display sees it, while the interrupt goes on writing it:
/// a grain out of its place in one picture is no harm.
#[derive(Clone, Copy)]
pub struct Sight(pub *const Engine);

impl Sight {
    fn voice(self, v: usize) -> *const Voice {
        unsafe { (&raw const (*self.0).voices).cast::<Voice>().add(v % VOICES) }
    }

    /// Layer `n`'s grains come from here: first frame and how many. Of a live
    /// sound the first is so much before the last one written.
    pub unsafe fn area(self, n: usize) -> [f32; 2] {
        unsafe { (&raw const (*self.0).shown).cast::<[f32; 2]>().add(n % LAYERS).read_volatile() }
    }

    /// The scan of voice `v` in layer `n`'s area, 0-1, if it goes anywhere.
    pub unsafe fn head(self, v: usize, n: usize, live: bool) -> Option<f32> {
        unsafe {
            let way = (&raw const (*self.0).way).read_volatile();
            let voice = self.voice(v);
            if way == 3 || !(&raw const (*voice).active).read_volatile() {
                return None;
            }
            let head = (&raw const (*voice).heads).cast::<f32>().add(n % LAYERS).read_volatile();
            Some(match way {
                2 => if head < 0.5 { 2.0 * head } else { 2.0 - 2.0 * head },
                _ if live => fraction(-head),
                _ => head,
            })
        }
    }

    /// Grain `g` of voice `v`: its layer, the frames where it is, it started
    /// and it will end, how loud it is.
    pub unsafe fn grain(self, v: usize, g: usize) -> Option<(usize, [f32; 3], f32)> {
        let grain = unsafe { (&raw const (*self.voice(v)).grains).cast::<Grain>().add(g % GRAINS).read_volatile() };
        if !grain.on || !(grain.speed > 0.0) {
            return None;
        }
        let place = grain.place as f32 * (1.0 / ONE);
        let whole = grain.step as f32 * (1.0 / ONE) / grain.speed;
        let start = place - whole * grain.phase;
        Some((grain.layer as usize % LAYERS, [place, start, start + whole], grain.level))
    }
}

fn spawn(
    voice: &mut Voice,
    s: &Shape,
    now: &Now,
    sounds: &[Sound; LAYERS],
    note: f32,
    at: u16,
    seed: &mut u32,
) {
    let layers = s.open.iter().filter(|&&open| open).count() as u32;
    let busy = voice.grains.iter().filter(|g| g.on).count();
    if layers == 0 || busy >= now.grains.min(GRAINS) {
        return;
    }
    let pick = random(seed) % layers;
    let Some((n, _)) = s.open.iter().enumerate().filter(|(_, open)| **open).nth(pick as usize) else { return };
    let sound = &sounds[n];
    let frames = sound.frames as f32;

    // The pitch.
    let mut tone = s.tune[n] + s.jitter * if s.jitter > 0.0 { either(seed) } else { 0.0 };
    tone += if s.engine == FORMANT { s.formant } else { s.pitch + note };
    if s.leaps != 0 && chance(seed) < s.leap {
        const OCTAVES: [i8; 2] = [12, -12];
        const FIFTHS: [i8; 6] = [12, -12, 7, 19, -5, 24];
        const FIVE: [i8; 10] = [-12, -9, -7, -5, -2, 3, 5, 7, 10, 12];
        let list: &[i8] = match s.leaps {
            1 => &OCTAVES,
            2 => &FIFTHS,
            _ => &FIVE,
        };
        tone += f32::from(list[random(seed) as usize % list.len()]);
    }
    if s.engine == STRETCH && chance(seed) < s.octaves {
        tone += [12.0, 12.0, -12.0, 19.02][random(seed) as usize & 3];
    }
    let ratio = |tone: f32| exp2(tone.max(-48.0).min(48.0) * (1.0 / 12.0)) * sound.rate;
    let mut step = ratio(tone);
    let end = if s.slide != 0.0 { ratio(tone + s.slide) } else { step };

    // The length, and in FORMANTI the loudness.
    let mut length = s.grain.max(32.0);
    let mut gain = sound.gain;
    if s.engine == FORMANT {
        // At most seven at once; about two sound as one.
        length = length.min(7.0 * voice.period);
        gain *= (2.0 * voice.period / length).min(2.0);
    }

    if sound.live {
        // It must fit between now and what is about to be written over.
        length = length.min(0.8 * frames / (step.max(end) + 1.0));
    }

    // The place.
    let head = if s.direction == 3 { chance(seed) } else { voice.heads[n] };
    let fold = |h: f32| match s.direction {
        2 => if h < 0.5 { 2.0 * h } else { 2.0 - 2.0 * h },
        _ => h,
    };
    let back = chance(seed) < s.reverse;
    let place = if sound.live {
        let head = if s.direction == 2 { fold(head) } else { fraction(-head) };
        let age = s.place[n] + s.area[n] * head + s.spray[n] * chance(seed);
        // Never over the point being written, nor round to it again.
        let fast = step.max(end);
        let runs = if sound.frozen { 0.0 } else { 1.0 };
        let (ahead, behind) = if back { (0.0, (fast + runs) * length) } else { ((fast - runs) * length, runs * length) };
        let age = (age + 160.0 + ahead.max(0.0)).min(frames - 160.0 - behind).max(160.0);
        sound.write as f32 - age
    } else {
        s.place[n] + s.area[n] * fold(head) + s.spray[n] * either(seed)
    };
    let mut place = place;
    while place < 0.0 {
        place += frames;
    }
    while place >= frames {
        place -= frames;
    }
    let mut bend = (end - step) * (LINE as f32 / length);
    if back {
        step = -step;
        bend = -bend;
    }

    let pan = (s.pan[n] + s.spread * if s.spread > 0.0 { either(seed) } else { 0.0 }).max(-1.0).min(1.0);
    let gains = if now.separate { [1.4 * gain, 0.0] } else { [0.5 * gain * (1.0 - pan), 0.5 * gain * (1.0 + pan)] };
    let Some(grain) = voice.grains.iter_mut().find(|g| !g.on) else { return };
    *grain = Grain {
        on: true,
        layer: n as u8,
        delay: at.min(FRAMES as u16 - 1),
        generation: sound.generation,
        place: ((place * ONE) as i32).min((sound.frames as i32) * 4096 - 1),
        step: (step * ONE) as i32,
        bend: (bend * ONE) as i32,
        phase: 0.0,
        speed: 1.0 / length,
        level: 0.0,
        gain: gains.map(|g| g * (1.0 / 32_768.0)),
    };
}

/// Two neighbours at `at`, weighed `4096 - part` and `part`: exact, and one
/// load and one multiplication on the mixer.
#[inline(always)]
unsafe fn between(at: *const i16, part: i32) -> f32 {
    #[cfg(target_arch = "arm")]
    unsafe {
        let pair = at.cast::<u32>().read_unaligned();
        let weights = (4096 - part) | part << 16;
        let sum: i32;
        core::arch::asm!("smuad {0}, {1}, {2}", out(reg) sum, in(reg) pair, in(reg) weights,
            options(pure, nomem, nostack));
        sum as f32
    }
    #[cfg(not(target_arch = "arm"))]
    unsafe {
        (i32::from(at.read()) * (4096 - part) + i32::from(at.add(1).read()) * part) as f32
    }
}

/// An even number of samples of a grain into left and right: the busiest loop of
/// all, up to thirty-two of them run at once. `level` is the window's, on its
/// way by `slope`; gives back where the sound got.
///
/// # Safety
/// Every place from `place` on must be inside the sound.
#[cfg(target_arch = "arm")]
#[inline(always)]
unsafe fn pairs(
    data: *const i16,
    place: i32,
    step: i32,
    level: f32,
    slope: f32,
    gains: [f32; 2],
    left: &mut [f32],
    right: &mut [f32],
) -> i32 {
    let mut place = place;
    let count = left.len().min(right.len());
    unsafe {
        core::arch::asm!(
            "2:",
            "asr {a}, {place}, #12",
            "ubfx {b}, {place}, #0, #12",
            "add {place}, {place}, {step}",
            "ldr {a}, [{data}, {a}, lsl #1]",
            "rsb {b}, {b}, {b}, lsl #16",
            "vldr d1, [{left}]",
            "asr {c}, {place}, #12",
            "add {b}, {b}, #4096",
            "ubfx {d}, {place}, #0, #12",
            "smuad {a}, {a}, {b}",
            "add {place}, {place}, {step}",
            "ldr {c}, [{data}, {c}, lsl #1]",
            "rsb {d}, {d}, {d}, lsl #16",
            "vadd.f32 s6, {level}, {slope}",
            "add {d}, {d}, #4096",
            "vldr d2, [{right}]",
            "smuad {c}, {c}, {d}",
            "vadd.f32 {level}, s6, {slope}",
            "vmov s0, s1, {a}, {c}",
            "vcvt.f32.s32 s0, s0",
            "vcvt.f32.s32 s1, s1",
            "vmul.f32 s0, s0, s6",
            "vmul.f32 s1, s1, {level}",
            "vmla.f32 s2, s0, {gl}",
            "vmla.f32 s4, s0, {gr}",
            "vmla.f32 s3, s1, {gl}",
            "vmla.f32 s5, s1, {gr}",
            "subs {count}, {count}, #2",
            "vstmia {left}!, {{d1}}",
            "vstmia {right}!, {{d2}}",
            "bne 2b",
            a = out(reg) _, b = out(reg) _, c = out(reg) _, d = out(reg) _,
            place = inout(reg) place,
            step = in(reg) step,
            data = in(reg) data,
            left = inout(reg) left.as_mut_ptr() => _,
            right = inout(reg) right.as_mut_ptr() => _,
            count = inout(reg) count => _,
            level = inout(sreg) level => _,
            slope = in(sreg) slope,
            gl = in(sreg) gains[0],
            gr = in(sreg) gains[1],
            out("s0") _, out("s1") _, out("s2") _, out("s3") _, out("s4") _, out("s5") _, out("s6") _,
            options(nostack),
        );
    }
    place
}

/// The size of a number, without its sign.
#[inline(always)]
fn size(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7fff_ffff)
}

/// The sound comes from the slow memory: ask for it before it is needed.
#[inline(always)]
fn ahead(at: *const i16) {
    #[cfg(target_arch = "arm")]
    unsafe {
        core::arch::asm!("pld [{0}]", in(reg) at, options(readonly, nostack, preserves_flags));
    }
    #[cfg(not(target_arch = "arm"))]
    let _ = at;
}

impl Grain {
    /// A block of the grain into one lane or two, `volume` times as loud.
    fn play(
        &mut self,
        sound: &Sound,
        window: &[i16; POINTS],
        ramp: [f32; 2],
        volume: f32,
        left: &mut [f32; FRAMES],
        mut right: Option<&mut [f32; FRAMES]>,
    ) {
        let end = sound.frames as i32 * 4096;
        // Every place below is under `frames`, and one more sample is there.
        if sound.data.len() <= sound.frames as usize || self.place < 0 || self.place >= end {
            self.on = false;
            return;
        }
        let data = sound.data.as_ptr();
        // `between` gives 4096 times the sample.
        let [to_left, to_right] = self.gain.map(|g| g * volume * (1.0 / ONE));
        // The window is made of 256 straight pieces: a line inside one of them
        // may be long, and a slide wants short ones.
        let long = if self.bend != 0 {
            LINE
        } else if self.speed <= 1.0 / 8192.0 {
            32
        } else if self.speed <= 1.0 / 4096.0 {
            16
        } else {
            LINE
        };
        let mut i = self.delay as usize;
        self.delay = 0;
        while i < FRAMES {
            let line = long.min(FRAMES - i);
            let next = self.phase + self.speed * line as f32;
            let last = next >= 1.0;
            let at = i + line;
            let to = if last {
                0.0
            } else {
                let x = next * (POINTS - 1) as f32;
                let k = (x as usize).min(POINTS - 2);
                let (a, b) = (f32::from(window[k]), f32::from(window[k + 1]));
                (a + (b - a) * (x - k as f32)) * (1.0 / 32_768.0)
            } * (ramp[0] + (ramp[1] - ramp[0]) * at as f32 * (1.0 / BLOCK));
            let slope = (to - self.level) * match line {
                32 => 1.0 / 32.0,
                16 => 1.0 / 16.0,
                LINE => 1.0 / LINE as f32,
                _ => 1.0 / line as f32,
            };
            let mut level = self.level;
            let mut place = self.place;
            let step = self.step;
            let over = place + step * line as i32;
            let (Some(left), right) = (left.get_mut(i..at), right.as_deref_mut().and_then(|r| r.get_mut(i..at))) else {
                return;
            };
            // The whole line inside the sound: nothing to look after.
            if over >= 0 && over < end {
                ahead(unsafe { data.offset((over >> 12) as isize) });
                let read = || {
                    let x = unsafe { between(data.add((place >> 12) as usize), place & 4095) };
                    place += step;
                    level += slope;
                    x * level
                };
                match right {
                    #[cfg(target_arch = "arm")]
                    Some(right) if line % 2 == 0 => {
                        place = unsafe { pairs(data, place, step, level, slope, [to_left, to_right], left, right) };
                    }
                    Some(right) => {
                        let mut read = read;
                        for (l, r) in left.iter_mut().zip(right) {
                            let x = read();
                            *l += x * to_left;
                            *r += x * to_right;
                        }
                    }
                    None => {
                        let mut read = read;
                        for l in left {
                            *l += read() * to_left;
                        }
                    }
                }
            } else {
                let mut right = right;
                for (n, l) in left.iter_mut().enumerate() {
                    let x = unsafe { between(data.add((place >> 12) as usize), place & 4095) };
                    place += step;
                    if place >= end {
                        place -= end;
                    } else if place < 0 {
                        place += end;
                    }
                    level += slope;
                    *l += x * level * to_left;
                    if let Some(r) = right.as_deref_mut().and_then(|r| r.get_mut(n)) {
                        *r += x * level * to_right;
                    }
                }
            }
            self.place = place;
            self.step += self.bend;
            self.level = to;
            self.phase = next;
            if last {
                self.on = false;
                return;
            }
            i = at;
        }
    }
}

impl Voice {
    /// RISONATORE: the grains pluck a string tuned to the note.
    fn ring(
        &mut self,
        s: &Shape,
        base: f32,
        count: usize,
        separate: bool,
        line: &mut [f32; STRING],
        bus: &mut [[f32; FRAMES]; LAYERS],
    ) {
        let mut length = s.rate / 261.626 * exp2(-base * (1.0 / 12.0));
        while length > STRING as f32 - 8.0 {
            length *= 0.5;
        }
        // Less what the loop's own filters take.
        let length = (length - (1.0 - s.damp) / s.damp - (1.0 - s.bell) / (1.0 + s.bell)).max(2.0);
        let whole = length as u32;
        let part = length - whole as f32;
        // The string goes where the grains that pluck it go.
        let mut out = [1.0f32; LAYERS];
        if separate {
            let mut sum = 0.0;
            for (share, lane) in self.share.iter_mut().zip(bus.iter()) {
                let energy: f32 = lane.iter().step_by(4).map(|x| x.max(-*x)).sum();
                *share += (energy - *share) * 0.02;
                sum += *share;
            }
            for (to, share) in out.iter_mut().zip(self.share.iter()) {
                *to = if sum > 1.0e-6 { 2.0 * share / sum } else { 0.0 };
            }
        }
        let scale = s.pluck * if separate { 0.36 } else { 0.5 };
        let dry = 1.0 - s.ring;
        let (mut write, mut dc, mut low, mut all) = (self.write, self.dc, self.low, self.all);
        let (damp, bell, feedback, ring) = (s.damp, s.bell, s.feedback, s.ring);
        let mut b = line[write.wrapping_sub(whole + 1) as usize % STRING];
        let mut string = |x: f32| {
            let x = x * scale;
            dc += (x - dc) * 0.004;
            let x = x - dc;
            let a = line[write.wrapping_sub(whole) as usize % STRING];
            let y = a + (b - a) * part;
            b = a;
            low += (y - low) * damp;
            let y = all[0] + bell * (all[1] - low);
            all = [low, y];
            let y = y * feedback + x;
            let y = if y > 1.0 { 1.0 } else if y < -1.0 { -1.0 } else { y };
            line[write as usize % STRING] = y;
            write = write.wrapping_add(1);
            y
        };
        if separate {
            for i in 0..FRAMES {
                let y = string(bus.iter().take(count).map(|lane| lane[i]).sum());
                for (lane, share) in bus.iter_mut().zip(out.iter()).take(count) {
                    lane[i] = lane[i] * dry + y * ring * share;
                }
            }
        } else {
            let [left, right, ..] = bus;
            for (l, r) in left.iter_mut().zip(right) {
                let y = string(*l + *r) * ring;
                *l = *l * dry + y;
                *r = *r * dry + y;
            }
        }
        (self.write, self.dc, self.low, self.all) = (write, dc, low, all);
    }
}
