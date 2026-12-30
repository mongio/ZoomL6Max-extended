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
//! 1.0: an LFO can also move a channel's EQ (FREQ, MID, HIGH, LOW) or, with
//! CANALE on EFFETTO, a parameter of the running effect. The latter goes
//! through efx-loader and belongs to the effect it was set on: it stops when
//! another one runs. The filters are designed here every 16 ms with the stock
//! routine and the audio task goes from one to the next in 12 small steps.
//!
//! A send or a level at 0 stays at 0: an LFO does not open a closed or muted
//! send.
//!
//! 1.6: ESA turns a channel around six speakers: MASTER in front, the stereo
//! AUX at the sides, the SUB OUT behind. With CANALE on GRANA its four layers,
//! when they go straight to the outputs, turn around the four of them or
//! around all six; the seventh encoder says how they follow one another.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::filter_ask::{FILTERS, Filters, USED};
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
/// speed 7, sync 4, depth 7, one more channel bit (0.9: 8 = MASTER,
/// 9 = SUB OUT) and 4 bits (1.0): on a channel the first is one more
/// destination bit, on EFFETTO they are the effect's number and the
/// destination is the parameter. 1.6: channel 11 = GRANA, whose destination is
/// 0 its own outputs or 1 all six, with two bits more for `layers`.
#[derive(Clone, Copy, PartialEq)]
struct Lfo {
    dest: u32,
    channel: u32,
    shape: u32,
    speed: u32,
    sync: u32,
    depth: u32,
    effect: u32,
    /// How GRANA's layers follow one another.
    layers: u32,
}

const PAN: u32 = 0;
const LEVEL: u32 = 1;
const AUX1: u32 = 2;
const AUX2: u32 = 3;
const EFX: u32 = 4;
const QUAD_SUB: u32 = 5;
const QUAD_AUX: u32 = 6;
const EQ_FREQ: u32 = 7;
const EQ_MID: u32 = 8;
const EQ_HIGH: u32 = 9;
const EQ_LOW: u32 = 10;
const HEX: u32 = 11;
/// The channel's own filter (1.9).
const FILTER: u32 = 12;
/// The order of the encoder: the numbers are in the saved settings.
const DESTS: [u32; 13] =
    [PAN, LEVEL, AUX1, AUX2, EFX, QUAD_SUB, QUAD_AUX, HEX, FILTER, EQ_FREQ, EQ_MID, EQ_HIGH, EQ_LOW];
/// The destinations that move a value of the channel (the others turn it).
const VALUES: usize = 5;

const TARGETS: u32 = 12;
const MASTER: u32 = 8;
const SUB_OUT: u32 = 9;
const EFFECT: u32 = 10;
const GRANA: u32 = 11;
/// GRANA's destinations: around its own four outputs, around six.
const OWN: u32 = 0;
const SIX: u32 = 1;

/// How the layers go: at equal distances; 1 and 3 one way, 2 and 4 the other;
/// close, one behind the other; all in one place.
const FOLLOW: [&[u8]; 4] = [b"IN CERCHIO", b"OPPOSTI", b"IN FILA", b"UNITI"];
const OPPOSITE: u32 = 1;
const IN_LINE: u32 = 2;
const TOGETHER: u32 = 3;
/// Parameters of an effect.
const PARAMETERS: usize = 8;

const SHAPES: [&[u8]; 6] = [b"SENO", b"TRIANGOLO", b"RAMPA SU", b"RAMPA GIU", b"QUADRA", b"CASUALE"];
/// Sync choices and their length in MIDI clocks (24 per quarter); 0 = off. The
/// numbers are in the saved settings: `SYNC_ORDER` is the encoder's.
const SYNCS: [(&[u8], u32); 14] = [
    (b"OFF", 0),
    (b"1/16", 6),
    (b"1/8", 12),
    (b"1/4", 24),
    (b"1/2", 48),
    (b"1 BATT.", 96),
    (b"2 BATT.", 192),
    (b"4 BATT.", 384),
    (b"8 BATT.", 768),
    (b"1/16 TERZ.", 4),
    (b"1/8 TERZ.", 8),
    (b"1/8 PUNT.", 18),
    (b"1/4 TERZ.", 16),
    (b"1/4 PUNT.", 36),
];
const SYNC_ORDER: [u32; SYNCS.len()] = [0, 9, 1, 10, 2, 11, 12, 3, 13, 4, 5, 6, 7, 8];

/// Pan, channel 1, sine, about 0.5 Hz, no sync, depth 0 (off).
const DEFAULT: Lfo = Lfo { dest: PAN, channel: 0, shape: 0, speed: 66, sync: 0, depth: 0, effect: 0, layers: 0 };
/// Not stored (a scene saved before the 0.8): leave the LFO as it is.
const NONE: u32 = u32::MAX;

impl Lfo {
    fn pack(self) -> u32 {
        let more = if self.channel == EFFECT { self.effect & 15 } else { self.dest >> 3 & 1 };
        self.dest & 7
            | (self.channel & 7) << 3
            | self.shape << 6
            | self.speed << 9
            | self.sync << 16
            | self.depth << 20
            | (self.channel >> 3) << 27
            | more << 28
            | if self.channel == GRANA { self.layers << 29 } else { 0 }
    }

    fn unpack(v: u32) -> Option<Self> {
        let channel = v >> 3 & 7 | (v >> 27 & 1) << 3;
        let on_effect = channel == EFFECT;
        let on_grana = channel == GRANA;
        let lfo = Lfo {
            dest: v & 7 | if on_effect { 0 } else { (v >> 28 & 1) << 3 },
            channel,
            shape: v >> 6 & 7,
            speed: v >> 9 & 127,
            sync: v >> 16 & 15,
            depth: v >> 20 & 127,
            effect: if on_effect { v >> 28 } else { 0 },
            layers: if on_grana { v >> 29 & 3 } else { 0 },
        };
        ((on_effect || v >> 29 == 0 || on_grana && v >> 31 == 0)
            && lfo.dest < if on_grana { 2 } else { DESTS.len() as u32 }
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

// ----------------------------------------------------------- the editor

/// See `comune/lfo_ask.rs`.
pub unsafe fn asked(what: u32, at: u32) {
    let at = at as *mut u32;
    let Ok(config) = (unsafe { Config::connect() }) else { return };
    match what {
        lfo_ask::REPORT => {
            for n in 0..COUNT {
                unsafe { at.add(n).write(LFO_SETTINGS[n].load(Relaxed)) };
                for scene in 0..SCENES {
                    let kept = scene_key(scene, n).read(&config).unwrap_or(NONE);
                    let kept = if Lfo::unpack(kept).is_some() { kept } else { NONE };
                    unsafe { at.add(COUNT + scene * COUNT + n).write(kept) };
                }
            }
        }
        lfo_ask::ROW => {
            let knob = unsafe { &mut *at.cast::<lfo_ask::Knob>() };
            knob.row = ring_row(knob.lfo as usize & 1, knob.encoder);
        }
        lfo_ask::TURN | lfo_ask::LOOK => {
            ensure_task();
            let knob = unsafe { &mut *at.cast::<lfo_ask::Knob>() };
            let n = knob.lfo as usize & 1;
            let (n, title, text) = if what == lfo_ask::TURN {
                turn(n, knob.encoder, knob.delta)
            } else {
                look(n, setting(n), knob.encoder)
            };
            knob.lfo = n as u32;
            knob.title = lfo_ask::words(title);
            knob.value = lfo_ask::words(text.get());
        }
        lfo_ask::SIGHT => {
            let sight = unsafe { &mut *at.cast::<lfo_ask::Sight>() };
            see(sight);
        }
        lfo_ask::PUT => {
            let [scene, n, word] = unsafe { at.cast::<[u32; 3]>().read() };
            let (Some(slot), true) = (LFO_SETTINGS.get(n as usize), Lfo::unpack(word).is_some()) else { return };
            if scene == lfo_ask::NOW {
                ensure_task();
                slot.store(word, Relaxed);
                LIVE_AT.store(now().max(1), Release);
            } else if (scene as usize) < SCENES {
                let _ = scene_key(scene as usize, n as usize).stage(&config, word).and_then(|_| config.request_save());
            }
        }
        _ => {}
    }
}

/// An LFO was changed: when, 0 = it is kept. It is when it has been still for a
/// while.
#[unsafe(link_section = ".data.aux_stereo")]
static LIVE_AT: AtomicU32 = ZERO;

/// From the task.
fn keep_changed() {
    let at = LIVE_AT.load(Acquire);
    if at != 0 && now().wrapping_sub(at) > 2000 && LIVE_AT.compare_exchange(at, 0, AcqRel, Relaxed).is_ok() {
        save_live();
    }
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
/// 1 = MIDI IN, 2 = USB, 3 = our own sequencer: the one in use, until it stops.
#[unsafe(link_section = ".data.aux_stereo")]
static CLOCK_SOURCE: AtomicU32 = ZERO;
const CLOCK_LOST_MS: u32 = 500;

/// For the instruments: clocks since Start, tick of the last one, milliseconds
/// between them (`f32` bits).
pub fn clock_places() -> [u32; 3] {
    [&LFO_CLOCKS, &CLOCK_AT, &CLOCK_PERIOD].map(|cell| cell.as_ptr() as u32)
}

fn now() -> u32 {
    unsafe { xTickCount.read() }
}

/// For the sequencer, only from outside: clocks so far; how many Start,
/// Continue and Stop came, << 8, and the last one; the clocks there were then.
#[unsafe(link_section = ".data.aux_stereo")]
static HEARD: [AtomicU32; 3] = [ZERO; 3];
const SEQUENCER: u32 = 3;

pub fn sequencer_clock(byte: u32) {
    realtime(byte as u8, SEQUENCER);
}

pub fn heard() -> [u32; 5] {
    let [clocks, transport, then] = &HEARD;
    // The transport first: what came with it is there already.
    let transport = transport.load(Acquire);
    [clocks.load(Acquire), transport, then.load(Relaxed), CLOCK_AT.load(Acquire), CLOCK_PERIOD.load(Relaxed)]
}

fn realtime(byte: u8, source: u32) {
    if !matches!(byte, 0xf8 | 0xfa | 0xfb | 0xfc) {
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
    if source != SEQUENCER {
        let [clocks, transport, then] = &HEARD;
        if byte == 0xf8 {
            clocks.fetch_add(1, Release);
        } else {
            then.store(clocks.load(Relaxed), Relaxed);
            let count = (transport.load(Relaxed) >> 8).wrapping_add(1);
            transport.store(count << 8 | u32::from(byte), Release);
        }
    }
    if byte > 0xfa {
        return;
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

/// Where each one is, for the picture: whole cycles, phase, wave (`f32` bits).
#[unsafe(link_section = ".data.aux_stereo")]
static SEEN: [[AtomicU32; 3]; COUNT] = [const { [ZERO; 3] }; COUNT];

fn see(sight: &mut lfo_ask::Sight) {
    let n = sight.lfo as usize & 1;
    let lfo = setting(n);
    let seen = |what: usize| SEEN.get(n).and_then(|s| s.get(what)).map_or(0, |cell| cell.load(Relaxed));
    let target = page::Text::new();
    let target = match lfo.channel {
        EFFECT => target.put(parameter_name(lfo)),
        GRANA => target.put(layers_name(lfo.dest)).put(b" GRANA"),
        channel => target.put(dest_name(lfo.dest)).put(b" ").put(channel_name(channel)),
    };
    let rate = match SYNCS.get(lfo.sync as usize) {
        Some((name, clocks)) if *clocks != 0 => page::Text::new().put(name),
        _ => speed_text(page::Text::new(), lfo.speed),
    };
    *sight = lfo_ask::Sight {
        lfo: n as u32,
        shape: lfo.shape,
        depth: lfo.depth,
        cycles: seen(0),
        phase: f32::from_bits(seen(1)),
        wave: f32::from_bits(seen(2)),
        target: lfo_ask::words(target.get()),
        rate: lfo_ask::words(rate.get()),
        missing: lfo_ask::words(missing(lfo).unwrap_or(b"")),
    };
}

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

/// One step: the wave (-1..1) and the place on the circle of speakers, each
/// one further to the right: 0 front left, 1 front right, 2 rear right, 3 rear
/// left; of six: MASTER L, R, AUX R, SUB R, SUB L, AUX L.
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

    fn step(&mut self, lfo: Lfo, ms: u32, speakers: u32) -> Step {
        let all = speakers as f32;
        let clocks = SYNCS[lfo.sync as usize % SYNCS.len()].1;
        let next = if clocks != 0 { synced_phase(clocks) } else { None };
        let phase = next.unwrap_or_else(|| {
            let p = self.phase + hertz(lfo.speed) * ms as f32 * 0.001;
            if p >= 1.0 { (p - 1.0).min(0.999) } else { p }
        });
        if phase < self.phase {
            self.random = self.next_random() as f32 / 8_388_608.0 - 1.0;
        }
        let jump = (phase * all) as u32;
        if jump != (self.phase * all) as u32 {
            // Another speaker, never the same one twice.
            self.speaker = (self.speaker + 1 + self.next_random() % (speakers - 1)) % speakers;
        }
        self.phase = phase;
        let value = wave(lfo.shape, phase, self.random);
        let place = match lfo.shape {
            // There and back: a whole turn one way, then the other.
            0 | 1 => 0.5 * all * (value + 1.0),
            2 => all * phase,
            3 => all * (1.0 - phase),
            4 => jump as f32,
            _ => self.speaker as f32,
        };
        Step { value, place }
    }
}

/// How much of a sound at `place` goes to `speaker`: constant power between
/// neighbours, nothing further away.
fn at_speaker(place: f32, speaker: f32, all: f32) -> f32 {
    let mut away = place - speaker;
    while away > 0.5 * all {
        away -= all;
    }
    while away < -0.5 * all {
        away += all;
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
    /// `QUAD_SUB`, `QUAD_AUX` or `HEX`.
    ring: u32,
}

/// Around how many speakers.
fn speakers(ring: u32) -> u32 {
    if ring == HEX { 6 } else { 4 }
}

/// Outputs of a turning channel, left and right.
const FRONT: usize = 0;
const AUX: usize = 1;
const SUB: usize = 2;

impl Turn {
    /// The gains of a pair of outputs, `own` where the channel's pan puts it.
    fn mix(self, lane: usize, pair: usize, own: (f32, f32)) -> (f32, f32) {
        let (left, right) = match (pair, self.ring) {
            (FRONT, _) => (0.0, 1.0),
            (AUX, HEX) => (5.0, 2.0),
            (SUB, HEX) => (4.0, 3.0),
            (AUX, QUAD_AUX) | (SUB, QUAD_SUB) => (3.0, 2.0),
            _ => return own,
        };
        // A stereo channel keeps its width: its right side is one speaker on.
        let place = self.place + if lane >= 4 && lane % 2 == 1 { 1.0 } else { 0.0 };
        let all = speakers(self.ring) as f32;
        let side = |speaker: f32, own: f32| own + (at_speaker(place, speaker, all) - own) * self.depth;
        (side(left, own.0), side(right, own.1))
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
        HEX => 1 | 1 << 4 | if both { 1 << 1 | 1 << 2 } else { 0 },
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
        let own = if offset == 0.0 {
            (c_f32(0x110 + 8 * lane), c_f32(0x114 + 8 * lane))
        } else {
            pan_factors(lane, field(REC_PAN) as f32 + offset)
        };
        let (rear_left, rear_right) = turn.map_or(own, |t| t.mix(lane, SUB, own));
        let (left, right) = turn.map_or(own, |t| t.mix(lane, FRONT, own));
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
            let own = pan_factors(lane, aux2_value(lane) as f32 + offsets[AUX2 as usize]);
            let (left, right) = turn.map_or(own, |t| t.mix(lane, AUX, own));
            (gain * left, gain * right)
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

// --------------------------------------------------------- GRANA's layers

const LAYERS: usize = 4;
/// The speakers of MASTER L, R, AUX 1, 2, SUB L, R on each circle.
const PLANES: usize = 6;
const ON_SIX: [f32; PLANES] = [0.0, 1.0, 5.0, 2.0, 4.0, 3.0];
/// The function that puts the layers on the buses, for the audio task.
#[unsafe(link_section = ".data.aux_stereo")]
static ADD_LAYERS: AtomicU32 = ZERO;

/// GRANA as `strumenti` tells it (0x108).
#[derive(Clone, Copy)]
struct Grana {
    on: bool,
    /// 0 in channel 8, 1 MASTER and AUX, 2 MASTER and SUB.
    outputs: u32,
    gains: u32,
    turns: u32,
}

fn grana() -> Option<Grana> {
    let mut answer = [0u32; 4];
    unsafe {
        mixer_apply_channel_parameter(page::DIALOG_MAGIC, 0x108, 0, answer.as_mut_ptr() as i32, 0);
        let [state, gains, turns, add] = core::ptr::read_volatile(&answer);
        ADD_LAYERS.store(add, Release);
        (gains != 0 && turns != 0).then_some(Grana { on: state & 1 != 0, outputs: state >> 8, gains, turns })
    }
}

/// The channels' filters, which the instruments' patch has.
fn filters() -> Option<&'static Filters> {
    #[unsafe(link_section = ".data.aux_stereo")]
    static PLACE: AtomicU32 = ZERO;
    let mut at = PLACE.load(Relaxed);
    if at == 0 {
        unsafe {
            mixer_apply_channel_parameter(page::DIALOG_MAGIC, FILTERS, 0, &raw mut at as i32, 0);
            at = (&raw const at).read_volatile();
        }
        PLACE.store(at, Relaxed);
    }
    unsafe { (at as *const Filters).as_ref() }
}

/// Where layer `n` is when the circle is at `place`.
fn layer_place(lfo: Lfo, n: usize, place: f32, all: f32) -> f32 {
    // On the circle the third is on the left, behind the first.
    let seat = [0.0, 1.0, 3.0, 2.0][n & 3];
    // Jumping they stay on the speakers.
    let jumps = lfo.shape >= 4;
    let distance = if jumps && all == 6.0 { [0.0, 1.0, 4.0, 3.0][n & 3] } else { seat * all * 0.25 };
    match lfo.layers {
        OPPOSITE if n % 2 == 1 => distance - place,
        IN_LINE => place - n as f32 * if jumps { 1.0 } else { 0.125 * all },
        TOGETHER => place,
        _ => distance + place,
    }
}

/// Write the gains of the four layers, or say that no LFO moves them.
unsafe fn turn_layers(grana: Grana, moving: Option<(Lfo, f32)>, turning: &mut bool) {
    let turns = grana.turns as *const AtomicU32;
    let Some((lfo, place)) = moving.filter(|_| grana.outputs != 0) else {
        if core::mem::replace(turning, false) {
            unsafe { (*turns).store(0, Release) };
        }
        return;
    };
    let six = lfo.dest == SIX;
    let all = if six { 6.0 } else { 4.0 };
    let depth = lfo.depth as f32 * 0.01;
    for n in 0..LAYERS {
        let at = layer_place(lfo, n, place, all);
        for plane in 0..PLANES {
            // The pair GRANA does not play on has no speaker of the four.
            let pair = plane / 2;
            let speaker = match (six, pair) {
                (true, _) => Some(ON_SIX[plane]),
                (_, 0) => Some(plane as f32),
                (_, pair) if pair as u32 == grana.outputs => Some([3.0, 2.0][plane & 1]),
                _ => None,
            };
            let own = plane == if n < 2 { n } else { 2 * grana.outputs as usize + n - 2 };
            let own = if own { 1.0 } else { 0.0 };
            let there = speaker.map_or(0.0, |speaker| at_speaker(at, speaker, all));
            let gain = own + (there - own) * depth;
            unsafe { (*(grana.gains as *const AtomicU32).add(n * PLANES + plane)).store(gain.to_bits(), Relaxed) };
        }
    }
    *turning = true;
    // Never 0, which stands for no LFO.
    unsafe { (*turns).store(LFO_STEPS.load(Relaxed) | 1 << 31, Release) };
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

// ----------------------------------------------------------------- EQ

/// HIGH, MID, LOW as the stock code numbers them.
const BANDS: usize = 3;
const EQ_GAIN_LAW: usize = 0x800a_5138;
const EQ_HIGH_LAW: usize = 0x800a_5338;
const EQ_LOW_LAW: usize = 0x800a_5538;
const EQ_FREQ_LAW: usize = 0x800a_5738;
const EQ_Q_LAW: usize = 0x800a_5938;
/// Audio blocks in a step of the LFO.
const EQ_BLOCKS: u32 = 12;

#[unsafe(link_section = ".data.aux_stereo")]
static EQ_TARGET: [[[AtomicU32; 5]; BANDS]; LANES] = [const { [const { [ZERO; 5] }; BANDS] }; LANES];
/// Blocks left to reach the target; 0 = the audio task leaves the band alone.
#[unsafe(link_section = ".data.aux_stereo")]
static EQ_LEFT: [[AtomicU32; BANDS]; LANES] = [const { [ZERO; BANDS] }; LANES];

/// The live coefficients of a band and how many they are.
fn eq_live(lane: usize, band: usize) -> (*mut f32, usize) {
    match band {
        0 => ((B + 0x7188 + 24 * lane) as *mut f32, 3),
        1 => ((B + 0x72a8 + 40 * lane) as *mut f32, 5),
        _ => ((B + 0x7488 + 24 * lane) as *mut f32, 3),
    }
}

/// Bands of a channel an LFO moves with `dest`.
fn eq_band(dest: u32) -> Option<usize> {
    match dest {
        EQ_FREQ | EQ_MID => Some(1),
        EQ_HIGH => Some(0),
        EQ_LOW => Some(2),
        _ => None,
    }
}

/// Offsets of a channel's EQ: gain of each band, frequency of MID.
type EqOffsets = [f32; BANDS + 1];

/// Design one band around the values set on the channel.
unsafe fn move_eq(lane: usize, band: usize, offsets: &EqOffsets) {
    let record = if lane < 4 { lane } else { lane & !1 };
    let field = |f: usize| read_i8(RECORDS + RECORD * record + f) as f32;
    let gain = limit(field(2 + 2 * band) + offsets.get(band).copied().unwrap_or(0.0));
    let db = law(EQ_GAIN_LAW, gain);
    let mut out = [0.0f32; 5];
    let (kind, hz, q) = match band {
        0 => (8, law(EQ_HIGH_LAW, gain), 0.0),
        1 => (10, law(EQ_FREQ_LAW, limit(field(3 + 2 * band) + offsets[BANDS])), law(EQ_Q_LAW, gain)),
        _ => (9, law(EQ_LOW_LAW, gain), 0.0),
    };
    unsafe { dsp_eq_design(out.as_mut_ptr(), kind, hz, db, 0.0, q) };
    if band != 1 {
        out[2] = out[3];
    }
    let (Some(targets), Some(left)) = (
        EQ_TARGET.get(lane).and_then(|t| t.get(band)),
        EQ_LEFT.get(lane).and_then(|t| t.get(band)),
    ) else {
        return;
    };
    left.store(0, Release);
    for (target, value) in targets.iter().zip(out) {
        target.store(value.to_bits(), Relaxed);
    }
    left.store(EQ_BLOCKS, Release);
}

/// Audio task: every moved band one step nearer to its target.
fn step_eq() {
    for (lane, bands) in EQ_LEFT.iter().enumerate() {
        for (band, left) in bands.iter().enumerate() {
            let blocks = left.load(Acquire);
            if blocks == 0 {
                continue;
            }
            let (live, count) = eq_live(lane, band);
            let Some(targets) = EQ_TARGET.get(lane).and_then(|t| t.get(band)) else { continue };
            for (n, target) in targets.iter().enumerate().take(count) {
                let target = f32::from_bits(target.load(Relaxed));
                unsafe {
                    let at = live.add(n);
                    let now = at.read();
                    at.write(if blocks == 1 { target } else { now + (target - now) / blocks as f32 });
                }
            }
            left.store(blocks - 1, Release);
        }
    }
}

// ------------------------------------------------------------- rings (1.1)
//
// On the panel's page of the parameter an LFO moves, that channel's ring
// follows it. After any drawing by the stock code (a knob turned, a page
// selected) it shows the set value for a while first.

const RING_REST_MS: u32 = 700;
/// Stock tables from a value 0-127 to a ring row: from the left, and pan.
const LEVEL_ROWS: usize = 0x800c_4218;
const PAN_ROWS: usize = 0x800c_4198;

/// When the stock code drew each ring last.
#[unsafe(link_section = ".data.aux_stereo")]
static RING_AT: [AtomicU32; CHANNELS] = [ZERO; CHANNELS];

pub fn ring_drawn(ring: u32) {
    if let Some(at) = RING_AT.get(ring as usize) {
        at.store(now(), Relaxed);
    }
}

/// The destination the encoders are on.
fn shown_dest(mode: u32) -> Option<u32> {
    Some(match mode {
        0 => EQ_HIGH,
        1 => EQ_FREQ,
        2 => EQ_MID,
        3 => EQ_LOW,
        4 => AUX1,
        5 => AUX2,
        6 => EFX,
        8 => PAN,
        9 => LEVEL,
        _ => return None,
    })
}

/// Pattern and row of a channel's ring for `dest`, moved by `offset`.
fn moved_ring(channel: usize, dest: u32, offset: f32) -> Option<(u32, u32)> {
    let (lane, _) = lanes(channel);
    let field = |f: usize| read_i8(RECORDS + RECORD * lane + f);
    let (pan, base) = match dest {
        PAN => (true, field(REC_PAN)),
        LEVEL => (false, read_i8(LEVELS + lane)),
        AUX1 => (false, field(0x0f)),
        // Also as the pan of the stereo AUX: the stock ring is a level's.
        AUX2 => (false, field(0x10)),
        EFX => (false, field(REC_EFX)),
        EQ_HIGH => (true, field(2)),
        EQ_MID => (true, field(4)),
        EQ_FREQ => (false, field(5)),
        EQ_LOW => (true, field(6)),
        _ => return None,
    };
    // A send or a level at 0 stays there (`moved`).
    if base == 0 && matches!(dest, LEVEL | AUX1 | EFX) || base == 0 && dest == AUX2 && !stereo() {
        return None;
    }
    let value = limit(base as f32 + offset) as usize;
    let rows = if pan { PAN_ROWS } else { LEVEL_ROWS };
    Some((u32::from(pan), unsafe { ((rows + value) as *const u8).read() } as u32))
}

/// One LFO step: draw the rings that moved.
fn follow_rings(moves: &[Option<f32>; CHANNELS], dest: Option<u32>, drawn: &mut [u32; CHANNELS]) {
    let time = now();
    for (channel, (&offset, drawn)) in moves.iter().zip(drawn.iter_mut()).enumerate() {
        let stock = RING_AT.get(channel).map_or(0, |at| at.load(Relaxed));
        if time.wrapping_sub(stock) < RING_REST_MS {
            *drawn = NONE;
            continue;
        }
        // The LFO left: once more, on the set value.
        let offset = match offset {
            Some(offset) => offset,
            None if *drawn != NONE => 0.0,
            None => continue,
        };
        if let Some((pattern, row)) = dest.and_then(|dest| moved_ring(channel, dest, offset)) {
            if *drawn != row {
                page::draw_moved(channel as u32, pattern, row);
                *drawn = row;
            }
        }
        if moves.get(channel).is_some_and(|m| m.is_none()) {
            *drawn = NONE;
        }
    }
}

// ----------------------------------------------------- effect parameters

/// efx-loader answers on this channel (see `move_message` there).
const MOVE_MAGIC: u32 = 0x4c46_4f32;

/// Parameter `index` of the running effect: the effect's number (0 = none of
/// ours), the title without its two-letter mark, whether it can be moved.
fn parameter(index: u32) -> (u32, &'static [u8], bool) {
    let mut answer = [0u32; 4];
    unsafe {
        mixer_apply_channel_parameter(MOVE_MAGIC, 0, index, 0, answer.as_mut_ptr() as u32);
        let [effect, title, length, movable] = core::ptr::read_volatile(&answer);
        if effect == 0 || title == 0 || length < 4 || length > 24 {
            return (0, b"", false);
        }
        let title = core::slice::from_raw_parts((title + 3) as *const u8, length as usize - 3);
        (effect, title, movable != 0)
    }
}

/// The next parameter that can be moved, `delta` steps from `index`.
fn choose_parameter(index: u32, delta: i32) -> u32 {
    let mut at = index as i32;
    loop {
        at += if delta < 0 { -1 } else { 1 };
        if at < 0 || at >= PARAMETERS as i32 {
            return index;
        }
        if parameter(at as u32).2 {
            return at as u32;
        }
    }
}

/// Bind an LFO to the running effect, on its first parameter that moves.
fn bind(lfo: &mut Lfo) {
    lfo.effect = parameter(0).0;
    lfo.dest = if parameter(0).2 { 0 } else { choose_parameter(0, 1) };
}

/// Stereo AUX (1.0): one gain for both limiters, so a peak on one side does
/// not move the image. The stock limiters look 48 samples ahead; before they
/// run on a block, both envelopes are raised to the loudest side of it.
/// Never in mono.
const AUX_LIMITERS: [usize; 2] = [B + 0x81c4, B + 0x81f4];

unsafe fn link_aux_limiters() {
    if !stereo() {
        return;
    }
    let mut top = 0.0f32;
    for (bus, state) in AUX_LIMITERS.into_iter().enumerate() {
        let plane = (dsp_live_ainr_planes.address() + 0x200 + 0x100 * bus) as *const f32;
        let gain = unsafe { ((OUT_GAIN + 4 + 4 * bus) as *const f32).read_volatile() };
        for frame in 0..64 {
            let x = (unsafe { plane.add(frame).read() } * gain).abs();
            if x > top {
                top = x;
            }
        }
        let envelope = unsafe { ((state + 0xc) as *const f32).read_volatile() };
        if envelope > top {
            top = envelope;
        }
    }
    // Samples are 32-bit integers as floats: full scale is 2^31. Never spread
    // a bad value.
    if top < 1e13 {
        for state in AUX_LIMITERS {
            unsafe { ((state + 0xc) as *mut f32).write_volatile(top) };
        }
    }
}

/// Audio task, start of the output stage: the buses are complete and the
/// output volumes still to come. The stage calls this once per side.
#[function_entry_hook(dsp_live_ainr_veneer)]
pub unsafe fn lfo_buses(input: *mut f32, output: *mut f32, plane: u32) -> u32 {
    if input as usize == dsp_live_ainr_planes.address() {
        step_eq();
        let add = ADD_LAYERS.load(Acquire);
        if add != 0 {
            // GRANA first: an LFO on MASTER or SUB OUT moves it too.
            unsafe { core::mem::transmute::<usize, unsafe extern "C" fn()>(add as usize)() };
        }
        unsafe { link_aux_limiters() };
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
    // Bands moved in the last two steps (they need one to come back), and
    // parameters of the effect.
    let mut eq_before = [0u32; CHANNELS];
    let mut eq_older = [0u32; CHANNELS];
    let mut parameters_before = 0u32;
    let mut drawn = [NONE; CHANNELS];
    let mut turning = false;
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
        let mut eq = [[0.0f32; BANDS + 1]; CHANNELS];
        let mut eq_now = [0u32; CHANNELS];
        let mut parameters = [None::<f32>; PARAMETERS];
        let mut effect = 0;
        let filters = filters();
        let mut filter = [0.0f32; CHANNELS];
        // With the filters on, FREQ's rings are theirs.
        let shown = shown_dest(unsafe { mixer_parameter_mode() })
            .filter(|dest| *dest != EQ_FREQ || !filters.is_some_and(|f| f.on.load(Relaxed) != 0));
        let mut rings = [None::<f32>; CHANNELS];
        let grana = grana();
        let mut layers = None;
        for (n, runner) in runners.iter_mut().enumerate() {
            let lfo = setting(n);
            let six = if lfo.channel == GRANA { lfo.dest == SIX } else { lfo.dest == HEX };
            let before = runner.phase;
            let step = runner.step(lfo, ms, if six && lfo.channel != EFFECT { 6 } else { 4 });
            if let Some([cycles, phase, wave]) = SEEN.get(n) {
                if runner.phase < before {
                    cycles.fetch_add(1, Relaxed);
                }
                phase.store(runner.phase.to_bits(), Relaxed);
                wave.store(step.value.to_bits(), Relaxed);
            }
            if lfo.depth == 0 {
                continue;
            }
            let depth = lfo.depth as f32 * 0.01;
            // Full depth moves the value by half of its range, up and down.
            let offset = 64.0 * step.value * depth;
            if lfo.channel == EFFECT {
                if lfo.effect != 0 && parameter(lfo.dest).0 == lfo.effect {
                    effect = lfo.effect;
                    if let Some(sum) = parameters.get_mut(lfo.dest as usize) {
                        *sum = Some(sum.unwrap_or(0.0) + 0.5 * step.value * depth);
                    }
                }
                continue;
            }
            if lfo.channel == GRANA {
                layers = Some((lfo, step.place));
                continue;
            }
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
            if lfo.dest == FILTER {
                filter[channel] += offset;
                continue;
            }
            if shown == Some(lfo.dest) {
                rings[channel] = Some(rings[channel].unwrap_or(0.0) + offset);
            }
            if let Some(band) = eq_band(lfo.dest) {
                eq_now[channel] |= 1 << band;
                eq[channel][if lfo.dest == EQ_FREQ { BANDS } else { band }] += offset;
                continue;
            }
            match lfo.dest {
                QUAD_SUB | QUAD_AUX | HEX => {
                    if lfo.dest != QUAD_SUB && !stereo() {
                        continue;
                    }
                    turns[channel] = Some(Turn { place: step.place, depth, ring: lfo.dest });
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
        if let Some(filters) = filters {
            for (to, offset) in filters.moves.iter().zip(filter) {
                to.store(offset.to_bits(), Relaxed);
            }
        }
        if let Some(grana) = grana {
            unsafe { turn_layers(grana, layers, &mut turning) };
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
        for channel in 0..CHANNELS {
            let bands = eq_now[channel] | eq_before[channel] | eq_older[channel];
            let (lane, other) = lanes(channel);
            for l in [Some(lane), other].into_iter().flatten() {
                for band in 0..BANDS {
                    if bands & 1 << band != 0 {
                        unsafe { move_eq(l, band, &eq[channel]) };
                    }
                }
            }
        }
        eq_older = eq_before;
        eq_before = eq_now;
        let mut parameters_now = 0;
        for (index, value) in parameters.iter().enumerate() {
            let (operation, value) = match value {
                Some(v) => {
                    parameters_now |= 1 << index;
                    (1, v.to_bits())
                }
                None if parameters_before & 1 << index != 0 => (2, 0),
                None => continue,
            };
            unsafe { mixer_apply_channel_parameter(MOVE_MAGIC, operation, index as u32, effect as i32, value) };
        }
        if parameters_now | parameters_before != 0 {
            // The rings of the effect's editor, if it is open.
            unsafe { mixer_apply_channel_parameter(MOVE_MAGIC, 3, 0, 0, 0) };
        }
        parameters_before = parameters_now;
        follow_rings(&rings, shown, &mut drawn);
        unsafe { move_outputs(levels, pans) };
        keep_changed();
        LFO_STEPS.fetch_add(1, Relaxed);
    }
}

// ---------------------------------------------------------------- page

/// Where a destination is on the encoder.
fn place_of(dest: u32) -> u32 {
    DESTS.iter().position(|d| *d == dest).unwrap_or(0) as u32
}

fn sync_place(sync: u32) -> u32 {
    SYNC_ORDER.iter().position(|s| *s == sync).unwrap_or(0) as u32
}

pub fn ring_row(n: usize, encoder: u32) -> u32 {
    let lfo = setting(n);
    match encoder {
        0 if lfo.channel == EFFECT => page::row(lfo.dest, PARAMETERS as u32 - 1),
        0 if lfo.channel == GRANA => page::row(lfo.dest, SIX),
        0 => page::row(place_of(lfo.dest), DESTS.len() as u32 - 1),
        1 => page::row(lfo.channel, TARGETS - 1),
        2 => page::row(lfo.shape, SHAPES.len() as u32 - 1),
        3 => page::row(lfo.speed, 127),
        4 => page::row(sync_place(lfo.sync), SYNCS.len() as u32 - 1),
        5 => page::row(lfo.depth, 100),
        6 if lfo.channel == GRANA => page::row(lfo.layers, FOLLOW.len() as u32 - 1),
        7 => page::row(n as u32, COUNT as u32 - 1),
        _ => 0,
    }
}

pub unsafe fn open(n: usize) -> u32 {
    ensure_task();
    // The page is the instruments'.
    unsafe { mixer_apply_channel_parameter(page::DIALOG_MAGIC, lfo_ask::OPEN, 0, 0, n as u32) };
    0
}

fn title(n: usize, parameter: usize) -> &'static [u8] {
    const TITLES: [[&[u8]; 7]; 2] = [
        [b"L1 DESTINAZIONE", b"L1 CANALE", b"L1 FORMA", b"L1 VELOCITA", b"L1 SYNC", b"L1 PROFONDITA", b"LFO 1"],
        [b"L2 DESTINAZIONE", b"L2 CANALE", b"L2 FORMA", b"L2 VELOCITA", b"L2 SYNC", b"L2 PROFONDITA", b"LFO 2"],
    ];
    TITLES[n & 1][parameter.min(6)]
}

/// The parameter's title, or the reason why there is none.
fn parameter_name(lfo: Lfo) -> &'static [u8] {
    match parameter(lfo.dest) {
        (effect, title, _) if effect != 0 && effect == lfo.effect => title,
        _ => b"---",
    }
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
        (HEX, _) => b"ESA",
        (FILTER, _) => b"FILTRO",
        (EQ_FREQ, _) => b"EQ FREQ",
        (EQ_MID, _) => b"EQ MID",
        (EQ_HIGH, _) => b"EQ HIGH",
        (EQ_LOW, _) => b"EQ LOW",
        _ => b"EFX",
    }
}

/// GRANA turns around the outputs chosen in its own menu.
fn layers_name(dest: u32) -> &'static [u8] {
    match (dest, grana().map_or(0, |grana| grana.outputs)) {
        (SIX, _) => b"ESA",
        (_, 1) => b"QUAD AUX",
        (_, 2) => b"QUAD SUB",
        _ => b"QUAD",
    }
}

fn channel_name(channel: u32) -> &'static [u8] {
    const NAMES: [&[u8]; TARGETS as usize] =
        [b"1", b"2", b"3", b"4", b"5/6", b"7/8", b"9/10", b"11/12", b"MASTER", b"SUB OUT", b"EFFETTO", b"GRANA"];
    NAMES.get(channel as usize).copied().unwrap_or(b"")
}

/// Why this LFO would not be heard, in place of the parameter's title.
fn missing(lfo: Lfo) -> Option<&'static [u8]> {
    if lfo.channel == EFFECT {
        return match parameter(0).0 {
            0 => Some(b"SOLO EFFETTI NUOVI"),
            effect if effect != lfo.effect => Some(b"ALTRO EFFETTO"),
            _ => None,
        };
    }
    // With its switch on MASTER the SUB OUT plays a copy of the master.
    let from_master = unsafe { (SUB_SOURCE as *const u32).read_volatile() } != 0;
    if lfo.channel == GRANA {
        return match grana() {
            Some(Grana { on: false, .. }) | None => Some(b"ACCENDI GRANA"),
            Some(Grana { outputs: 0, .. }) => Some(b"USCITE DI GRANA"),
            Some(grana) if from_master && (lfo.dest == SIX || grana.outputs == 2) => Some(b"METTI SUB-MIX"),
            _ => None,
        };
    }
    if lfo.channel >= MASTER {
        if lfo.dest != PAN && lfo.dest != LEVEL {
            return Some(b"SOLO PAN O LIVELLO");
        }
        // The balance belongs to the SUB-MIX bus.
        return (lfo.channel == SUB_OUT && lfo.dest == PAN && from_master).then_some(b"METTI SUB-MIX");
    }
    let (lane, _) = lanes(lfo.channel as usize & 7);
    let record = if lane < 4 { lane } else { lane & !1 };
    match lfo.dest {
        FILTER if !filters().is_some_and(|f| f.on.load(Relaxed) != 0 && f.knobs[lfo.channel as usize & 7].load(Relaxed) & USED != 0) => {
            Some(b"FILTRO SPENTO")
        }
        EQ_FREQ if read_i8(RECORDS + RECORD * record + 4) == 64 => Some(b"ALZA MID"),
        QUAD_AUX | HEX if !stereo() => Some(b"SERVE AUX STEREO"),
        QUAD_SUB | HEX if from_master => Some(b"METTI SUB-MIX"),
        QUAD_AUX | HEX if c_f32(0x170 + 8 * lane) == 0.0 => Some(b"ALZA AUX 1"),
        QUAD_SUB | HEX if c_f32(0xe0 + 4 * lane) == 0.0 => Some(b"ALZA SUB-MIX"),
        _ => None,
    }
}

/// An encoder of the page turned: the LFO to show then, and what to say.
fn turn(n: usize, encoder: u32, delta: i32) -> (usize, &'static [u8], page::Text) {
    let mut lfo = setting(n);
    match encoder {
        0 if lfo.channel == EFFECT => {
            if parameter(0).0 != lfo.effect || lfo.effect == 0 {
                bind(&mut lfo);
            } else {
                lfo.dest = choose_parameter(lfo.dest, delta);
            }
        }
        0 if lfo.channel == GRANA => lfo.dest = page::choose(lfo.dest, delta, SIX + 1),
        0 => {
            let place = page::choose(place_of(lfo.dest), delta, DESTS.len() as u32);
            lfo.dest = DESTS.get(place as usize).copied().unwrap_or(PAN);
        }
        1 => {
            let before = lfo.channel;
            lfo.channel = page::choose(before, delta, TARGETS);
            if lfo.channel == EFFECT && before != EFFECT {
                bind(&mut lfo);
            } else if lfo.channel == GRANA && before != GRANA {
                (lfo.dest, lfo.layers) = (OWN, 0);
            } else if before >= EFFECT && lfo.channel != before {
                lfo.dest = PAN;
            }
        }
        2 => lfo.shape = page::choose(lfo.shape, delta, SHAPES.len() as u32),
        3 => lfo.speed = page::slide(lfo.speed, if delta.abs() > 1 { delta.saturating_mul(3) } else { delta }, 127),
        4 => {
            let place = page::choose(sync_place(lfo.sync), delta, SYNCS.len() as u32);
            lfo.sync = SYNC_ORDER.get(place as usize).copied().unwrap_or(0);
        }
        5 => lfo.depth = page::slide(lfo.depth, delta.saturating_mul(2), 100),
        7 => {
            // The other LFO.
            let other = usize::from(delta > 0);
            return look(other, setting(other), 7);
        }
        6 if lfo.channel == GRANA => lfo.layers = page::choose(lfo.layers, delta, FOLLOW.len() as u32),
        _ => return look(n, lfo, encoder),
    }
    if let Some(slot) = LFO_SETTINGS.get(n) {
        slot.store(lfo.pack(), Relaxed);
        LIVE_AT.store(now().max(1), Release);
    }
    look(n, lfo, encoder)
}

/// What an encoder does and where it is.
fn look(n: usize, lfo: Lfo, encoder: u32) -> (usize, &'static [u8], page::Text) {
    let text = page::Text::new();
    let text = match encoder {
        0 if lfo.channel == EFFECT => text.put(parameter_name(lfo)),
        0 if lfo.channel == GRANA => text.put(layers_name(lfo.dest)),
        0 => text.put(dest_name(lfo.dest)),
        1 => text.put(channel_name(lfo.channel)),
        2 => text.put(SHAPES.get(lfo.shape as usize).copied().unwrap_or(b"")),
        3 => speed_text(text, lfo.speed),
        4 => text.put(SYNCS.get(lfo.sync as usize).map_or(b"", |s| s.0)),
        5 => text.number(lfo.depth).put(b" %"),
        6 if lfo.channel != GRANA => text.put(b"---"),
        7 => text.number(n as u32 + 1),
        _ => text.put(FOLLOW.get(lfo.layers as usize).copied().unwrap_or(b"")),
    };
    // The picture says by itself why it would not be heard.
    let title: &'static [u8] = match (encoder, n) {
        (6, 0) => b"L1 STRATI",
        (6, _) => b"L2 STRATI",
        (7, _) => b"LFO",
        _ => title(n, encoder as usize),
    };
    (n, title, text)
}

/// "0.35 HZ".
fn speed_text(text: page::Text, speed: u32) -> page::Text {
    let hundredths = (hertz(speed) * 100.0 + 0.5) as u32;
    text.number(hundredths / 100)
        .put(&[b'.', page::digit(hundredths / 10), page::digit(hundredths)])
        .put(b" HZ")
}
