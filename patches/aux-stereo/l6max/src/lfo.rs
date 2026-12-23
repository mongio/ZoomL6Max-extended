//! Two LFOs on the mixer (0.8), saved with each scene.
//!
//! Mixer > "LFO 1" / "LFO 2" opens a page on the recorder screen: the channel
//! encoders set destination, channel, shape, speed, clock sync and depth; the
//! eighth goes from one LFO to the other. TAP, a mode button or MENU closes it.
//!
//! 0.9: besides the channels an LFO can move the whole MASTER or SUB OUT
//! (level or balance), or turn a channel around four speakers: front left,
//! front right, rear right, rear left. The front is the MASTER, the rear is
//! the SUB OUT (QUAD SUB) or the stereo AUX (QUAD AUX).
//!
//! An LFO moves around the value set on the channel and never writes it: a
//! task computes the channel's gains every 16 ms from the stored values plus
//! the LFO, with the stock laws, and posts them as the stock 16 ms ramps.
//! While a gain is moved here the stock updates of that gain are skipped
//! (the next step includes the new values). When an LFO stops or changes
//! target the stock recompute puts every gain back.
//!
//! A send or a level at 0 stays at 0: an LFO does not open a closed or muted
//! send.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::*;
use crate::rust::config::{Config, ConfigKey, Preference};
use crate::rust::sync::spawn_task;

const COUNT: usize = 2;
const SCENES: usize = 4;
const STEP_MS: u32 = 16;

const LEVEL_LAW: usize = 0x800a_5b38;
const REC_EFX: usize = 0x0c;
const LEVELS: usize = 0x8046_00a4;

// ------------------------------------------------------------- settings

/// One LFO packed in a word: destination 3 bits, channel 3, shape 3,
/// speed 7, sync 4, depth 7, and one more channel bit (0.9: 8 = MASTER,
/// 9 = SUB OUT).
#[derive(Clone, Copy, PartialEq)]
struct Lfo {
    dest: u32,
    channel: u32,
    shape: u32,
    speed: u32,
    sync: u32,
    depth: u32,
}

const PAN: u32 = 0;
const LEVEL: u32 = 1;
const AUX1: u32 = 2;
const AUX2: u32 = 3;
const EFX: u32 = 4;
const QUAD_SUB: u32 = 5;
const QUAD_AUX: u32 = 6;
const DESTS: u32 = 7;
/// The destinations that move a value of the channel (the others turn it).
const VALUES: usize = 5;

const TARGETS: u32 = 10;
const MASTER: u32 = 8;
const SUB_OUT: u32 = 9;

const SHAPES: [&[u8]; 6] = [b"SENO", b"TRIANGOLO", b"RAMPA SU", b"RAMPA GIU", b"QUADRA", b"CASUALE"];
/// Sync choices and their length in MIDI clocks (24 per quarter); 0 = off.
const SYNCS: [(&[u8], u32); 9] = [
    (b"OFF", 0),
    (b"1/16", 6),
    (b"1/8", 12),
    (b"1/4", 24),
    (b"1/2", 48),
    (b"1 BATT.", 96),
    (b"2 BATT.", 192),
    (b"4 BATT.", 384),
    (b"8 BATT.", 768),
];

/// Pan, channel 1, sine, about 0.5 Hz, no sync, depth 0 (off).
const DEFAULT: Lfo = Lfo { dest: PAN, channel: 0, shape: 0, speed: 66, sync: 0, depth: 0 };
/// Not stored (a scene saved before the 0.8): leave the LFO as it is.
const NONE: u32 = u32::MAX;

impl Lfo {
    fn pack(self) -> u32 {
        self.dest
            | (self.channel & 7) << 3
            | self.shape << 6
            | self.speed << 9
            | self.sync << 16
            | self.depth << 20
            | (self.channel >> 3) << 27
    }

    fn unpack(v: u32) -> Option<Self> {
        let lfo = Lfo {
            dest: v & 7,
            channel: v >> 3 & 7 | (v >> 27 & 1) << 3,
            shape: v >> 6 & 7,
            speed: v >> 9 & 127,
            sync: v >> 16 & 15,
            depth: v >> 20 & 127,
        };
        (v >> 28 == 0
            && lfo.dest < DESTS
            && lfo.channel < TARGETS
            && lfo.shape < SHAPES.len() as u32
            && lfo.sync < SYNCS.len() as u32
            && lfo.depth <= 100)
            .then_some(lfo)
    }
}

#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static LFO_SETTINGS: [AtomicU32; COUNT] =
    [AtomicU32::new(DEFAULT_WORD), AtomicU32::new(DEFAULT_WORD)];
const DEFAULT_WORD: u32 = DEFAULT.speed << 9;

/// Steps computed, for the emulator's checks.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static LFO_STEPS: AtomicU32 = ZERO;
/// Rows of each lane moved here (bit = stock row number, bit 5 = EFX).
#[unsafe(link_section = ".data.aux_stereo")]
static OWNED: [AtomicU32; LANES] = [ZERO; LANES];
/// 0 no task, 1 task created, 2 settings read.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static LFO_READY: AtomicU32 = ZERO;

fn setting(n: usize) -> Lfo {
    LFO_SETTINGS.get(n).and_then(|v| Lfo::unpack(v.load(Relaxed))).unwrap_or(DEFAULT)
}

fn key(id: u16) -> Preference<u32> {
    Preference::new(ConfigKey::new("aux-stereo", id, 1), NONE)
}
/// Ids 2-3: the LFOs as they are now. Ids 4-11: scenes A-D.
fn live_key(n: usize) -> Preference<u32> {
    key(2 + n as u16)
}
fn scene_key(scene: usize, n: usize) -> Preference<u32> {
    key(4 + (scene * COUNT + n) as u16)
}

pub fn save_live() -> bool {
    unsafe { Config::connect() }
        .and_then(|config| {
            for (n, v) in LFO_SETTINGS.iter().enumerate() {
                live_key(n).stage(&config, v.load(Relaxed))?;
            }
            config.request_save()
        })
        .is_ok()
}

// --------------------------------------------------------------- scenes

#[function_entry_hook(scene_recall)]
pub unsafe fn lfo_scene_recall(index: u32) -> i32 {
    let action = hook_continue(index);
    if (index as usize) < SCENES {
        let mut changed = false;
        if let Ok(config) = unsafe { Config::connect() } {
            for n in 0..COUNT {
                let stored = scene_key(index as usize, n).read(&config).unwrap_or(NONE);
                if Lfo::unpack(stored).is_some() {
                    changed |= LFO_SETTINGS[n].swap(stored, Relaxed) != stored;
                }
            }
        }
        if changed {
            save_live();
        }
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn lfo_scene_save(index: u32) {
    let action = hook_continue(index);
    if (index as usize) < SCENES {
        let _ = unsafe { Config::connect() }.and_then(|config| {
            for n in 0..COUNT {
                scene_key(index as usize, n).stage(&config, LFO_SETTINGS[n].load(Relaxed))?;
            }
            config.request_save()
        });
    }
    action
}

// ----------------------------------------------------------- MIDI clock

/// Clocks since the last Start.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static LFO_CLOCKS: AtomicU32 = ZERO;
/// Set by Start: the next clock is number 0.
#[unsafe(link_section = ".data.aux_stereo")]
static CLOCK_START: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.aux_stereo")]
static CLOCK_AT: AtomicU32 = ZERO;
/// Milliseconds between clocks, smoothed (f32 bits); 0 = no clock yet.
#[unsafe(link_section = ".data.aux_stereo")]
static CLOCK_PERIOD: AtomicU32 = ZERO;
/// 1 = MIDI IN, 2 = USB: the one in use, until it stops.
#[unsafe(link_section = ".data.aux_stereo")]
static CLOCK_SOURCE: AtomicU32 = ZERO;
const CLOCK_LOST_MS: u32 = 500;

fn now() -> u32 {
    unsafe { xTickCount.read() }
}

fn realtime(byte: u8, source: u32) {
    if byte != 0xf8 && byte != 0xfa {
        return;
    }
    let at = now();
    let since = at.wrapping_sub(CLOCK_AT.load(Relaxed));
    let running = CLOCK_SOURCE.load(Relaxed);
    if running != source {
        if running != 0 && since < CLOCK_LOST_MS {
            return;
        }
        CLOCK_SOURCE.store(source, Relaxed);
    }
    if byte == 0xfa {
        CLOCK_START.store(1, Relaxed);
        return;
    }
    if since < CLOCK_LOST_MS {
        let old = f32::from_bits(CLOCK_PERIOD.load(Relaxed));
        let new = if old == 0.0 { since as f32 } else { old + 0.1 * (since as f32 - old) };
        CLOCK_PERIOD.store(new.to_bits(), Relaxed);
    } else {
        CLOCK_PERIOD.store(0, Relaxed);
    }
    if CLOCK_START.swap(0, Relaxed) != 0 {
        LFO_CLOCKS.store(0, Relaxed);
    } else {
        LFO_CLOCKS.fetch_add(1, Relaxed);
    }
    CLOCK_AT.store(at, Release);
}

/// Every realtime byte of the MIDI IN jack passes here, with the byte in r0.
#[function_offset_hook(
    midi_uart_rcv_msg_task,
    at = 0x74,
    displaced_len = 6,
    guard_sha256 = "5f80612af7f22bf65e95d51947c764f9c764fd64a9118dfffa791ed79e42e05d"
)]
unsafe fn lfo_din_clock(frame: &mut OffsetHookFrame) {
    realtime(frame.r0 as u8, 1);
    hook_continue()
}

/// Route 0 is what the computer sends on USB cable 0.
#[function_entry_hook(din_midi_queue_send)]
unsafe fn lfo_usb_clock(data: *const u8, length: u32, route: u32) {
    if route == 0 && !data.is_null() {
        for index in 0..length as usize {
            realtime(unsafe { data.add(index).read() }, 2);
        }
    }
    hook_continue(data, length, route)
}

/// Position in the synced cycle, 0-1; None without a clock.
fn synced_phase(clocks: u32) -> Option<f32> {
    let since = now().wrapping_sub(CLOCK_AT.load(Acquire));
    let period = f32::from_bits(CLOCK_PERIOD.load(Relaxed));
    if since >= CLOCK_LOST_MS || period <= 0.0 {
        return None;
    }
    let within = (since as f32 / period).min(1.0);
    let phase = ((LFO_CLOCKS.load(Relaxed) % clocks) as f32 + within) / clocks as f32;
    Some(if phase >= 1.0 { phase - 1.0 } else { phase })
}

// --------------------------------------------------------------- waves

/// 0.02 Hz to 10 Hz over 0-127.
fn hertz(speed: u32) -> f32 {
    let mut f = 0.02f32;
    for _ in 0..speed.min(127) {
        f *= 1.050_153; // 500^(1/127)
    }
    f
}

/// -1..1 at `phase` 0-1. The sine is the usual parabola pair with its
/// correction (error under 0.1 %).
fn wave(shape: u32, phase: f32, random: f32) -> f32 {
    match shape {
        0 => {
            let x = 2.0 * phase - 1.0;
            let y = -4.0 * x * (1.0 - x.abs());
            // x runs from -1: flip so the cycle starts going up from 0.
            y * (0.775 + 0.225 * y.abs())
        }
        1 => {
            if phase < 0.25 {
                4.0 * phase
            } else if phase < 0.75 {
                2.0 - 4.0 * phase
            } else {
                4.0 * phase - 4.0
            }
        }
        2 => 2.0 * phase - 1.0,
        3 => 1.0 - 2.0 * phase,
        4 => {
            if phase < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        _ => random,
    }
}

struct Runner {
    phase: f32,
    random: f32,
    seed: u32,
    /// CASUALE around the speakers: the one it is on.
    speaker: u32,
}

/// One step: the wave (-1..1) and the place on the circle of speakers
/// (0 front left, 1 front right, 2 rear right, 3 rear left, 4 = 0).
#[derive(Clone, Copy)]
struct Step {
    value: f32,
    place: f32,
}

impl Runner {
    const fn new(seed: u32) -> Self {
        Self { phase: 0.0, random: 0.0, seed, speaker: 0 }
    }

    fn next_random(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed >> 8
    }

    fn step(&mut self, lfo: Lfo, ms: u32) -> Step {
        let clocks = SYNCS[lfo.sync as usize % SYNCS.len()].1;
        let next = if clocks != 0 { synced_phase(clocks) } else { None };
        let phase = next.unwrap_or_else(|| {
            let p = self.phase + hertz(lfo.speed) * ms as f32 * 0.001;
            if p >= 1.0 { (p - 1.0).min(0.999) } else { p }
        });
        if phase < self.phase {
            self.random = self.next_random() as f32 / 8_388_608.0 - 1.0;
        }
        let quarter = (phase * 4.0) as u32;
        if quarter != (self.phase * 4.0) as u32 {
            // Another speaker, never the same one twice.
            self.speaker = (self.speaker + 1 + self.next_random() % 3) & 3;
        }
        self.phase = phase;
        let value = wave(lfo.shape, phase, self.random);
        let place = match lfo.shape {
            // There and back: a whole turn one way, then the other.
            0 | 1 => 2.0 * (value + 1.0),
            2 => 4.0 * phase,
            3 => 4.0 * (1.0 - phase),
            4 => quarter as f32,
            _ => self.speaker as f32,
        };
        Step { value, place }
    }
}

/// How much of a sound at `place` goes to `speaker`: constant power between
/// neighbours, nothing further away.
fn at_speaker(place: f32, speaker: f32) -> f32 {
    let mut away = place - speaker;
    while away > 2.0 {
        away -= 4.0;
    }
    while away < -2.0 {
        away += 4.0;
    }
    let near = 1.0 - away.abs();
    if near <= 0.0 {
        return 0.0;
    }
    // sin(near * 90 degrees), as in `wave`.
    let y = near * (2.0 - near);
    y * (0.775 + 0.225 * y)
}

/// A channel turning around the speakers.
#[derive(Clone, Copy)]
struct Turn {
    place: f32,
    /// 0 = where the channel's own pan leaves it, 1 = on the circle.
    depth: f32,
    /// The rear is the stereo AUX, not the SUB OUT.
    aux: bool,
}

impl Turn {
    fn mix(self, lane: usize, speaker: f32, own: f32) -> f32 {
        // A stereo channel keeps its width: its right side is one speaker on.
        let place = self.place + if lane >= 4 && lane % 2 == 1 { 1.0 } else { 0.0 };
        own + (at_speaker(place, speaker) - own) * self.depth
    }
}

// --------------------------------------------------------------- gains

/// Like f32::clamp, without its assertion.
fn limit(x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else if x > 127.0 {
        127.0
    } else {
        x
    }
}

/// A stock law read between its entries.
fn law(base: usize, x: f32) -> f32 {
    let x = limit(x);
    let i = x as usize;
    let a = table(base, i);
    a + (table(base, i + 1) - a) * (x - i as f32)
}

/// `base` value 0-127 moved by `offset`; None keeps the stock gain.
fn moved(base: i8, offset: f32) -> Option<f32> {
    (offset != 0.0 && base > 0).then(|| limit(base as f32 + offset))
}

fn read_i8(address: usize) -> i8 {
    unsafe { (address as *const i8).read_volatile() }
}

unsafe fn ramp(target: usize, state: usize, value: f32) {
    unsafe { mixer_gain_ramp(target as *mut f32, STEP_MS, state as *mut u8, value) };
}

/// The rows of `lane` that change with a destination (as stock row bits).
fn rows_of(lane: usize, dest: u32) -> u32 {
    let post = |bus: usize| unsafe { ((C + 0x174 + 0x60 * bus + 8 * lane) as *const u8).read_volatile() } != 0;
    let both = stereo();
    match dest {
        PAN => 1 | if c_f32(0xe0 + 4 * lane) != 0.0 { 1 << 4 } else { 0 },
        LEVEL => {
            let first = post(0);
            let second = if both { first } else { post(1) };
            1 | u32::from(first) << 1 | u32::from(second) << 2 | 1 << 5
        }
        AUX1 => 1 << 1 | if both { 1 << 2 } else { 0 },
        AUX2 => 1 << 2 | if both { 1 << 1 } else { 0 },
        QUAD_SUB => 1 | 1 << 4,
        QUAD_AUX => 1 | if both { 1 << 1 | 1 << 2 } else { 0 },
        _ => 1 << 5,
    }
}

/// Post the gains of one lane with the LFO offsets (in value units).
unsafe fn move_lane(lane: usize, offsets: &[f32; VALUES], turn: Option<Turn>, rows: u32) {
    let record = if lane < 4 { lane } else { lane & !1 };
    let field = |f: usize| read_i8(RECORDS + RECORD * record + f);
    let level = moved(read_i8(LEVELS + record), offsets[LEVEL as usize])
        .map_or(c_f32(0xb0 + 4 * lane), |v| law(LEVEL_LAW, 127.0 - v))
        * c_f32(0x80 + 4 * lane);

    if rows & (1 | 1 << 4) != 0 {
        let offset = offsets[PAN as usize];
        let (left, right) = if offset == 0.0 {
            (c_f32(0x110 + 8 * lane), c_f32(0x114 + 8 * lane))
        } else {
            pan_factors(lane, field(REC_PAN) as f32 + offset)
        };
        let (rear_left, rear_right) = match turn {
            Some(t) if !t.aux => (t.mix(lane, 3.0, left), t.mix(lane, 2.0, right)),
            _ => (left, right),
        };
        let (left, right) = match turn {
            Some(t) => (t.mix(lane, 0.0, left), t.mix(lane, 1.0, right)),
            None => (left, right),
        };
        if rows & 1 != 0 {
            unsafe {
                ramp(B + 0x75a4 + 4 * lane, B + 0x7724 + 16 * lane, level * left);
                ramp(B + 0x75d4 + 4 * lane, B + 0x77e4 + 16 * lane, level * right);
            }
        }
        if rows & 1 << 4 != 0 {
            let submix = c_f32(0xe0 + 4 * lane);
            unsafe {
                ramp(B + 0x76c4 + 4 * lane, B + 0x7ba4 + 16 * lane, submix * rear_left);
                ramp(B + 0x76f4 + 4 * lane, B + 0x7c64 + 16 * lane, submix * rear_right);
            }
        }
    }

    if rows & (1 << 1 | 1 << 2) != 0 {
        let send = |bus: usize, dest: u32| {
            let gain = moved(field(0x0f + bus), offsets[dest as usize])
                .map_or(c_f32(0x170 + 0x60 * bus + 8 * lane), |v| law(SEND_LAW, 127.0 - v));
            let post = unsafe { ((C + 0x174 + 0x60 * bus + 8 * lane) as *const u8).read_volatile() } != 0;
            if post { gain * level } else { gain }
        };
        let (one, two) = if stereo() {
            let gain = send(0, AUX1);
            let (left, right) = pan_factors(lane, aux2_value(lane) as f32 + offsets[AUX2 as usize]);
            match turn {
                Some(t) if t.aux => (gain * t.mix(lane, 3.0, left), gain * t.mix(lane, 2.0, right)),
                _ => (gain * left, gain * right),
            }
        } else {
            (send(0, AUX1), send(1, AUX2))
        };
        unsafe {
            if rows & 1 << 1 != 0 {
                ramp(B + 0x7604 + 4 * lane, B + 0x78a4 + 16 * lane, one);
            }
            if rows & 1 << 2 != 0 {
                ramp(B + 0x7634 + 4 * lane, B + 0x7964 + 16 * lane, two);
            }
        }
    }

    if rows & 1 << 5 != 0 {
        let gain = moved(field(REC_EFX), offsets[EFX as usize])
            .map_or(c_f32(0x230 + 4 * lane), |v| law(SEND_LAW, 127.0 - v));
        unsafe { ramp(B + 0x7d70 + 8 * lane, B + 0x7dd0 + 16 * lane, gain * level) };
    }
}

/// Left and right factors at pan `p`, as the stock pan does for the lane.
fn pan_factors(lane: usize, p: f32) -> (f32, f32) {
    let p = limit(p);
    if lane < 4 {
        (law(PAN_LAW, p), law(PAN_LAW, 127.0 - p))
    } else if lane % 2 == 0 {
        (law(BALANCE_LAW, p), 0.0)
    } else {
        (0.0, law(BALANCE_LAW, 127.0 - p))
    }
}

// ------------------------------------------------------------- outputs

/// Stock output volumes: gain = mute x volume x trim, five outputs
/// (0 = MASTER, 4 = SUB OUT).
const OUT_GAIN: usize = B + 0x813c;
const OUT_STATE: usize = B + 0x8150;
const SUB_OUTPUT: usize = 4;
/// The MASTER / SUB-MIX switch of the SUB OUT: 0 = SUB-MIX.
const SUB_SOURCE: usize = B + 0x80d4;

/// Gains the audio task gives to the MASTER and SUB-MIX buses (f32 bits):
/// left and right of each. The volumes and mutes of the outputs come after.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static LFO_BUS_GAINS: [AtomicU32; 4] = [const { AtomicU32::new(0x3f80_0000) }; 4];
/// Where the audio task is with each of them.
#[unsafe(link_section = ".data.aux_stereo")]
static BUS_NOW: [AtomicU32; 4] = [const { AtomicU32::new(0x3f80_0000) }; 4];
/// The SUB OUT volume is being moved.
#[unsafe(link_section = ".data.aux_stereo")]
static SUB_LEVEL_MOVED: AtomicU32 = ZERO;

/// Tremolo of an output: 1 at the top of the wave, down to 0 at full depth.
fn tremolo(value: f32, depth: f32) -> f32 {
    let g = 1.0 - depth * 0.5 * (1.0 - value);
    g * g
}

unsafe fn move_outputs(levels: [Option<f32>; 2], pans: [f32; 2]) {
    let mut gains = [1.0f32; 4];
    let [ml, mr, sl, sr] = &mut gains;
    for (side, (left, right)) in [(ml, mr), (sl, sr)].into_iter().enumerate() {
        let pan = 64.0 + pans.get(side).copied().unwrap_or(0.0);
        if pan != 64.0 {
            *left = law(BALANCE_LAW, pan);
            *right = law(BALANCE_LAW, 127.0 - pan);
        }
        if let (0, Some(level)) = (side, levels[0]) {
            *left *= level;
            *right *= level;
        }
    }
    for (slot, gain) in LFO_BUS_GAINS.iter().zip(gains) {
        slot.store(gain.to_bits(), Relaxed);
    }
    // SUB OUT level: on its volume, so it also works when the SUB OUT switch
    // sends the master there.
    if let Some(level) = levels[1] {
        SUB_LEVEL_MOVED.store(1, Relaxed);
        let volume = c_f32(0x274 + 4 * SUB_OUTPUT) * c_f32(0x288 + 4 * SUB_OUTPUT) * c_f32(0x260 + 4 * SUB_OUTPUT);
        unsafe { ramp(OUT_GAIN + 4 * SUB_OUTPUT, OUT_STATE + 16 * SUB_OUTPUT, volume * level) };
    } else if SUB_LEVEL_MOVED.swap(0, Relaxed) != 0 {
        unsafe { mixer_recompute_gains(1) };
    }
}

/// Audio task, start of the output stage: the buses are complete and the
/// output volumes still to come. The stage calls this once per side.
#[function_entry_hook(dsp_live_ainr_veneer)]
pub unsafe fn lfo_buses(input: *mut f32, output: *mut f32, plane: u32) -> u32 {
    if input as usize == dsp_live_ainr_planes.address() {
        let buses = [
            dsp_live_ainr_planes.address(),
            dsp_live_ainr_planes.address() + 256,
            dsp_submix_planes.address(),
            dsp_submix_planes.address() + 256,
        ];
        for ((bus, target), now) in buses.into_iter().zip(&LFO_BUS_GAINS).zip(&BUS_NOW) {
            let target = f32::from_bits(target.load(Relaxed));
            let from = f32::from_bits(now.load(Relaxed));
            if target == 1.0 && from == 1.0 {
                continue;
            }
            // A quarter of the way each block (1.3 ms), in a straight line.
            let away = target - from;
            let to = if away.abs() < 1e-4 { target } else { from + 0.25 * away };
            now.store(to.to_bits(), Relaxed);
            let step = (to - from) / 64.0;
            let mut gain = from;
            for frame in 0..64 {
                gain += step;
                unsafe {
                    let at = (bus as *mut f32).add(frame);
                    at.write(at.read() * gain);
                }
            }
        }
    }
    hook_continue(input, output, plane)
}

/// True when the gain of `lane` on stock row `row` is moved by an LFO.
pub fn owns(lane: usize, row: u32) -> bool {
    row < 5 && OWNED.get(lane).is_some_and(|rows| rows.load(Acquire) & 1 << row != 0)
}

// ---------------------------------------------------------------- task

/// Start the task from the first hook that runs under the scheduler.
pub fn ensure_task() {
    if LFO_READY.load(Relaxed) != 0 || unsafe { xSchedulerRunning.read() } == 0 {
        return;
    }
    if LFO_READY.compare_exchange(0, 1, AcqRel, Acquire).is_ok()
        && unsafe { spawn_task(task, c"MixLfo", 768, core::ptr::null_mut(), 9) }.is_err()
    {
        LFO_READY.store(0, Release);
    }
}

unsafe extern "C" fn task(_: *mut u8) {
    // The settings come up a little after the first tasks.
    unsafe { task_delay(1000) };
    if let Ok(config) = unsafe { Config::connect() } {
        for (n, v) in LFO_SETTINGS.iter().enumerate() {
            let stored = live_key(n).read(&config).unwrap_or(NONE);
            if Lfo::unpack(stored).is_some() {
                v.store(stored, Relaxed);
            }
        }
    }
    LFO_READY.store(2, Release);

    let mut runners = [
        Runner::new(0x1234_5679),
        Runner::new(0x9e37_79b9),
    ];
    let mut last = now();
    loop {
        unsafe { task_delay(STEP_MS) };
        let at = now();
        let ms = at.wrapping_sub(last).min(200);
        last = at;

        let mut offsets = [[0.0f32; VALUES]; CHANNELS];
        let mut turns = [None::<Turn>; CHANNELS];
        let mut levels = [None::<f32>; 2];
        let mut pans = [0.0f32; 2];
        let mut wanted = [0u32; LANES];
        for (n, runner) in runners.iter_mut().enumerate() {
            let lfo = setting(n);
            let step = runner.step(lfo, ms);
            if lfo.depth == 0 {
                continue;
            }
            let depth = lfo.depth as f32 * 0.01;
            // Full depth moves the value by half of its range, up and down.
            let offset = 64.0 * step.value * depth;
            if lfo.channel >= MASTER {
                let out = (lfo.channel - MASTER) as usize & 1;
                match lfo.dest {
                    LEVEL => {
                        levels[out] = Some(levels[out].unwrap_or(1.0) * tremolo(step.value, depth));
                    }
                    PAN => pans[out] += offset,
                    _ => {}
                }
                continue;
            }
            let channel = lfo.channel as usize & 7;
            match lfo.dest {
                QUAD_SUB | QUAD_AUX => {
                    let aux = lfo.dest == QUAD_AUX;
                    if aux && !stereo() {
                        continue;
                    }
                    turns[channel] = Some(Turn { place: step.place, depth, aux });
                }
                dest => {
                    if let Some(sum) = offsets[channel].get_mut(dest as usize) {
                        *sum += offset;
                    }
                }
            }
            let (lane, other) = lanes(channel);
            for l in [Some(lane), other].into_iter().flatten() {
                wanted[l] |= rows_of(l, lfo.dest);
            }
        }
        let mut released = false;
        for (rows, &want) in OWNED.iter().zip(&wanted) {
            released |= rows.swap(want, AcqRel) & !want != 0;
        }
        if released {
            unsafe { mixer_recompute_gains(1) };
        }
        for (lane, &rows) in wanted.iter().enumerate() {
            if rows != 0 {
                let channel = if lane < 4 { lane } else { lane / 2 + 2 };
                unsafe { move_lane(lane, &offsets[channel], turns[channel], rows) };
            }
        }
        unsafe { move_outputs(levels, pans) };
        LFO_STEPS.fetch_add(1, Relaxed);
    }
}

// ---------------------------------------------------------------- page

pub fn ring_row(n: usize, encoder: u32) -> u32 {
    let lfo = setting(n);
    match encoder {
        0 => page::row(lfo.dest, DESTS - 1),
        1 => page::row(lfo.channel, TARGETS - 1),
        2 => page::row(lfo.shape, SHAPES.len() as u32 - 1),
        3 => page::row(lfo.speed, 127),
        4 => page::row(lfo.sync, SYNCS.len() as u32 - 1),
        5 => page::row(lfo.depth, 100),
        7 => page::row(n as u32, COUNT as u32 - 1),
        _ => 0,
    }
}

pub unsafe fn open(n: usize) -> u32 {
    ensure_task();
    unsafe { page::open(n) };
    show_depth(n);
    0
}

/// "LFO 1" with its depth: 0 is off.
fn show_depth(n: usize) {
    let text = page::Text::new().put(b"PROF. ").number(setting(n).depth).put(b" %");
    page::dialog(title(n, 6), text.get());
}

fn title(n: usize, parameter: usize) -> &'static [u8] {
    const TITLES: [[&[u8]; 7]; 2] = [
        [b"L1 DESTINAZIONE", b"L1 CANALE", b"L1 FORMA", b"L1 VELOCITA", b"L1 SYNC", b"L1 PROFONDITA", b"LFO 1"],
        [b"L2 DESTINAZIONE", b"L2 CANALE", b"L2 FORMA", b"L2 VELOCITA", b"L2 SYNC", b"L2 PROFONDITA", b"LFO 2"],
    ];
    TITLES[n & 1][parameter.min(6)]
}

fn dest_name(dest: u32) -> &'static [u8] {
    match (dest, stereo()) {
        (PAN, _) => b"PAN",
        (LEVEL, _) => b"LIVELLO",
        (AUX1, false) => b"AUX 1",
        (AUX1, true) => b"AUX",
        (AUX2, false) => b"AUX 2",
        (AUX2, true) => b"PAN AUX",
        (QUAD_SUB, _) => b"QUAD SUB",
        (QUAD_AUX, _) => b"QUAD AUX",
        _ => b"EFX",
    }
}

fn channel_name(channel: u32) -> &'static [u8] {
    const NAMES: [&[u8]; TARGETS as usize] =
        [b"1", b"2", b"3", b"4", b"5/6", b"7/8", b"9/10", b"11/12", b"MASTER", b"SUB OUT"];
    NAMES.get(channel as usize).copied().unwrap_or(b"")
}

/// Why this LFO would not be heard, in place of the parameter's title.
fn missing(lfo: Lfo) -> Option<&'static [u8]> {
    if lfo.channel >= MASTER {
        if lfo.dest != PAN && lfo.dest != LEVEL {
            return Some(b"SOLO PAN O LIVELLO");
        }
        // With its switch on MASTER the SUB OUT plays a copy of the master:
        // the balance belongs to that bus.
        let from_master = unsafe { (SUB_SOURCE as *const u32).read_volatile() } != 0;
        return (lfo.channel == SUB_OUT && lfo.dest == PAN && from_master).then_some(b"METTI SUB-MIX");
    }
    let (lane, _) = lanes(lfo.channel as usize & 7);
    match lfo.dest {
        QUAD_AUX if !stereo() => Some(b"SERVE AUX STEREO"),
        QUAD_AUX if c_f32(0x170 + 8 * lane) == 0.0 => Some(b"ALZA AUX 1"),
        QUAD_SUB if c_f32(0xe0 + 4 * lane) == 0.0 => Some(b"ALZA SUB-MIX"),
        _ => None,
    }
}

pub fn turn(n: usize, encoder: u32, delta: i32) {
    let mut lfo = setting(n);
    match encoder {
        0 => lfo.dest = page::choose(lfo.dest, delta, DESTS),
        1 => lfo.channel = page::choose(lfo.channel, delta, TARGETS),
        2 => lfo.shape = page::choose(lfo.shape, delta, SHAPES.len() as u32),
        3 => lfo.speed = page::slide(lfo.speed, if delta.abs() > 1 { delta.saturating_mul(3) } else { delta }, 127),
        4 => lfo.sync = page::choose(lfo.sync, delta, SYNCS.len() as u32),
        5 => lfo.depth = page::slide(lfo.depth, delta.saturating_mul(2), 100),
        7 => {
            // The other LFO.
            let other = usize::from(delta > 0);
            if other != n {
                unsafe { page::switch(other) };
            }
            return show_depth(other);
        }
        // Also keeps the stock level popup away.
        _ => return show_depth(n),
    }
    if let Some(slot) = LFO_SETTINGS.get(n) {
        slot.store(lfo.pack(), Relaxed);
    }
    let text = page::Text::new();
    let text = match encoder {
        0 => text.put(dest_name(lfo.dest)),
        1 => text.put(channel_name(lfo.channel)),
        2 => text.put(SHAPES.get(lfo.shape as usize).copied().unwrap_or(b"")),
        3 => speed_text(text, lfo.speed),
        4 => text.put(SYNCS.get(lfo.sync as usize).map_or(b"", |s| s.0)),
        _ => text.number(lfo.depth).put(b" %"),
    };
    let title = missing(lfo).filter(|_| encoder <= 1).unwrap_or(title(n, encoder as usize));
    page::dialog(title, text.get());
}

/// "0.35 Hz".
fn speed_text(text: page::Text, speed: u32) -> page::Text {
    let hundredths = (hertz(speed) * 100.0 + 0.5) as u32;
    text.number(hundredths / 100)
        .put(&[b'.', page::digit(hundredths / 10), page::digit(hundredths)])
        .put(b" Hz")
}
