//! Two LFOs on the mixer (0.8), saved with each scene.
//!
//! Mixer > "LFO 1" / "LFO 2" opens a page on the recorder screen: the channel
//! encoders set destination, channel, shape, speed, clock sync and depth.
//! TAP, a mode button or MENU closes it.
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
/// speed 7, sync 4, depth 7.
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
const DESTS: u32 = 5;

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
        self.dest | self.channel << 3 | self.shape << 6 | self.speed << 9 | self.sync << 16 | self.depth << 20
    }

    fn unpack(v: u32) -> Option<Self> {
        let lfo = Lfo {
            dest: v & 7,
            channel: v >> 3 & 7,
            shape: v >> 6 & 7,
            speed: v >> 9 & 127,
            sync: v >> 16 & 15,
            depth: v >> 20 & 127,
        };
        (v >> 27 == 0
            && lfo.dest < DESTS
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

/// 0 = closed, 1-2 = the LFO on the page.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static LFO_PAGE: AtomicU32 = ZERO;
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

fn save_live() -> bool {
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
}

impl Runner {
    fn step(&mut self, lfo: Lfo, ms: u32) -> f32 {
        let clocks = SYNCS[lfo.sync as usize % SYNCS.len()].1;
        let next = if clocks != 0 { synced_phase(clocks) } else { None };
        let phase = next.unwrap_or_else(|| {
            let p = self.phase + hertz(lfo.speed) * ms as f32 * 0.001;
            if p >= 1.0 { (p - 1.0).min(0.999) } else { p }
        });
        if phase < self.phase {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            self.random = (self.seed >> 8) as f32 / 8_388_608.0 - 1.0;
        }
        self.phase = phase;
        wave(lfo.shape, phase, self.random)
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
        _ => 1 << 5,
    }
}

/// Post the gains of one lane with the LFO offsets (in value units).
unsafe fn move_lane(lane: usize, offsets: &[f32; DESTS as usize], rows: u32) {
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
        if rows & 1 != 0 {
            unsafe {
                ramp(B + 0x75a4 + 4 * lane, B + 0x7724 + 16 * lane, level * left);
                ramp(B + 0x75d4 + 4 * lane, B + 0x77e4 + 16 * lane, level * right);
            }
        }
        if rows & 1 << 4 != 0 {
            let submix = c_f32(0xe0 + 4 * lane);
            unsafe {
                ramp(B + 0x76c4 + 4 * lane, B + 0x7ba4 + 16 * lane, submix * left);
                ramp(B + 0x76f4 + 4 * lane, B + 0x7c64 + 16 * lane, submix * right);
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
        Runner { phase: 0.0, random: 0.0, seed: 0x1234_5679 },
        Runner { phase: 0.0, random: 0.0, seed: 0x9e37_79b9 },
    ];
    let mut last = now();
    loop {
        unsafe { task_delay(STEP_MS) };
        let at = now();
        let ms = at.wrapping_sub(last).min(200);
        last = at;

        let mut offsets = [[0.0f32; DESTS as usize]; CHANNELS];
        let mut wanted = [0u32; LANES];
        for (n, runner) in runners.iter_mut().enumerate() {
            let lfo = setting(n);
            let value = runner.step(lfo, ms);
            if lfo.depth == 0 {
                continue;
            }
            // Full depth moves the value by half of its range, up and down.
            offsets[lfo.channel as usize][lfo.dest as usize] += value * lfo.depth as f32 * 0.64;
            let (lane, other) = lanes(lfo.channel as usize);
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
                unsafe { move_lane(lane, &offsets[channel], rows) };
            }
        }
        LFO_STEPS.fetch_add(1, Relaxed);
    }
}

// ---------------------------------------------------------------- page

/// efx-loader answers `mixer_apply_channel_parameter` on this channel: it
/// shows a text in the knob dialog, or (length 0) learns that another page
/// owns the encoders. Without it the stock code ignores the call (mode > 9).
const DIALOG_MAGIC: u32 = 0x4c46_4f31;
const TAP_LED: u32 = 33;
const MENU_TITLE_WIDGET: u32 = 7;
const MENU_TITLE_TEXT: u32 = 10;

const PARAMETERS: u32 = 6;

#[unsafe(link_section = ".data.aux_stereo")]
static DRAWING: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.aux_stereo")]
static STOCK_RING: [AtomicU32; 8] = [const { AtomicU32::new(NONE) }; 8];

fn dialog(title: &[u8], value: &[u8]) {
    unsafe {
        mixer_apply_channel_parameter(
            DIALOG_MAGIC,
            title.as_ptr() as u32,
            title.len() as u32,
            value.as_ptr() as i32,
            value.len() as u32,
        )
    };
}

fn announce(open: bool) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x100, 0, 0, u32::from(open)) };
}

fn page() -> Option<usize> {
    match LFO_PAGE.load(Acquire) {
        n @ 1..=2 => Some(n as usize - 1),
        _ => None,
    }
}

fn ring_row(lfo: Lfo, parameter: u32) -> u32 {
    let (value, last) = match parameter {
        0 => (lfo.dest, DESTS - 1),
        1 => (lfo.channel, 7),
        2 => (lfo.shape, SHAPES.len() as u32 - 1),
        3 => (lfo.speed, 127),
        4 => (lfo.sync, SYNCS.len() as u32 - 1),
        5 => (lfo.depth, 100),
        _ => return 0,
    };
    (value * 44 + last / 2) / last
}

unsafe fn draw_rings(lfo: Lfo) {
    for ring in 0..8 {
        DRAWING.store(1, Release);
        unsafe { l6max_encoder_ring_pattern_apply(ring, 0, ring_row(lfo, ring)) };
        DRAWING.store(0, Release);
    }
}

#[function_entry_hook(l6max_encoder_ring_pattern_apply)]
pub unsafe fn lfo_ring(ring: u32, pattern: u32, value: u32) {
    ensure_task();
    if DRAWING.load(Acquire) == 0 {
        if let Some(stock) = STOCK_RING.get(ring as usize) {
            stock.store((pattern & 0xff) << 16 | value & 0xffff, Relaxed);
            if let Some(n) = page() {
                return hook_continue(ring, 0, ring_row(setting(n), ring));
            }
        }
    }
    hook_continue(ring, pattern, value)
}

unsafe fn open(n: usize) -> u32 {
    ensure_task();
    unsafe {
        announce(true);
        LFO_PAGE.store(n as u32 + 1, Release);
        // Leave the menu as its own way out does: main node, and the title
        // widget back to "Menu" (the knob dialog borrows it only then).
        menu_nav_set(0, 0, MENU_NODE_MAIN);
        gui_set_widget_resource(MENU_TITLE_WIDGET, MENU_TITLE_TEXT);
        gui_push_window(GUI_RECORDER_WINDOW);
        l6max_panel_led_value_store(TAP_LED, 0, 0x10);
        draw_rings(setting(n));
    }
    dialog(title(n, 6), if setting(n).depth == 0 { b"OFF" } else { b"ON" });
    0
}

unsafe extern "C" fn open_1() -> u32 {
    unsafe { open(0) }
}
unsafe extern "C" fn open_2() -> u32 {
    unsafe { open(1) }
}
pub const OPEN: [unsafe extern "C" fn() -> u32; 2] = [open_1, open_2];

unsafe fn close() {
    if LFO_PAGE.swap(0, AcqRel) == 0 {
        return;
    }
    announce(false);
    for (ring, stock) in STOCK_RING.iter().enumerate() {
        let stock = stock.load(Relaxed);
        if stock != NONE {
            unsafe { l6max_encoder_ring_pattern_apply(ring as u32, stock >> 16, stock & 0xffff) };
        }
    }
    unsafe { l6max_panel_led_value_store(TAP_LED, 0, 0) };
    save_live();
}

#[function_entry_hook(l6max_tap_press_handler)]
pub unsafe fn lfo_tap() {
    if page().is_some() && unsafe { current_window.read() } == GUI_RECORDER_WINDOW {
        unsafe { close() };
        dialog(b"LFO", b"CHIUSO");
        return hook_done();
    }
    hook_continue()
}

#[function_entry_hook(l6max_panel_select_parameter_mode)]
pub unsafe fn lfo_mode_button(mode: u32, event: u32) {
    ensure_task();
    if event == 1 {
        unsafe { close() };
    }
    hook_continue(mode, event)
}

#[function_entry_hook(menu_window_enter)]
pub unsafe fn lfo_menu_enter() -> u32 {
    unsafe { close() };
    hook_continue()
}

fn title(n: usize, parameter: usize) -> &'static [u8] {
    const TITLES: [[&[u8]; 7]; 2] = [
        [b"L1 DESTINAZIONE", b"L1 CANALE", b"L1 FORMA", b"L1 VELOCITA", b"L1 SYNC", b"L1 PROFONDITA", b"LFO 1"],
        [b"L2 DESTINAZIONE", b"L2 CANALE", b"L2 FORMA", b"L2 VELOCITA", b"L2 SYNC", b"L2 PROFONDITA", b"LFO 2"],
    ];
    TITLES[n & 1][parameter.min(6)]
}

fn choose(value: u32, delta: i32, count: u32) -> u32 {
    if delta > 0 { (value + 1).min(count - 1) } else { value.saturating_sub(1) }
}

fn slide(value: u32, delta: i32, max: i32) -> u32 {
    (value as i32 + delta.max(-100).min(100)).max(0).min(max) as u32
}

#[function_entry_hook(mixer_apply_channel_parameter)]
pub unsafe fn lfo_encoder(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) {
    let Some(n) = page() else {
        return hook_continue(channel, mode, absolute, delta, value);
    };
    if channel >= 8 || unsafe { current_window.read() } != GUI_RECORDER_WINDOW {
        return hook_continue(channel, mode, absolute, delta, value);
    }
    if channel >= PARAMETERS || delta == 0 {
        return hook_done();
    }
    let mut lfo = setting(n);
    match channel {
        0 => lfo.dest = choose(lfo.dest, delta, DESTS),
        1 => lfo.channel = choose(lfo.channel, delta, 8),
        2 => lfo.shape = choose(lfo.shape, delta, SHAPES.len() as u32),
        3 => lfo.speed = slide(lfo.speed, if delta.abs() > 1 { delta.saturating_mul(3) } else { delta }, 127),
        4 => lfo.sync = choose(lfo.sync, delta, SYNCS.len() as u32),
        _ => lfo.depth = slide(lfo.depth, delta.saturating_mul(2), 100),
    }
    LFO_SETTINGS[n].store(lfo.pack(), Relaxed);
    unsafe {
        DRAWING.store(1, Release);
        l6max_encoder_ring_pattern_apply(channel, 0, ring_row(lfo, channel));
        DRAWING.store(0, Release);
    }
    let mut buffer = [0u8; 12];
    let text: &[u8] = match channel {
        0 => match (lfo.dest, stereo()) {
            (PAN, _) => b"PAN",
            (LEVEL, _) => b"LIVELLO",
            (AUX1, false) => b"AUX 1",
            (AUX1, true) => b"AUX",
            (AUX2, false) => b"AUX 2",
            (AUX2, true) => b"PAN AUX",
            _ => b"EFX",
        },
        1 => {
            const NAMES: [&[u8]; 8] = [b"1", b"2", b"3", b"4", b"5/6", b"7/8", b"9/10", b"11/12"];
            NAMES[lfo.channel as usize & 7]
        }
        2 => SHAPES[lfo.shape as usize],
        3 => speed_text(&mut buffer, lfo.speed),
        4 => SYNCS[lfo.sync as usize].0,
        _ if lfo.depth == 0 => b"OFF",
        _ => {
            let mut at = number(&mut buffer, 0, lfo.depth);
            at = put(&mut buffer, at, b" %");
            buffer.get(..at).unwrap_or(b"")
        }
    };
    dialog(title(n, channel as usize), text);
    hook_done()
}

/// "0.35 Hz".
fn speed_text(out: &mut [u8; 12], speed: u32) -> &[u8] {
    let hundredths = (hertz(speed) * 100.0 + 0.5) as u32;
    let mut at = number(out, 0, hundredths / 100);
    at = put(out, at, &[b'.', digit(hundredths / 10), digit(hundredths)]);
    at = put(out, at, b" Hz");
    out.get(..at).unwrap_or(b"")
}

fn digit(value: u32) -> u8 {
    b'0' + (value % 10) as u8
}

fn put(out: &mut [u8; 12], mut at: usize, text: &[u8]) -> usize {
    for &byte in text {
        if let Some(slot) = out.get_mut(at) {
            *slot = byte;
            at += 1;
        }
    }
    at
}

/// Up to three digits.
fn number(out: &mut [u8; 12], mut at: usize, value: u32) -> usize {
    let value = value.min(999);
    for unit in [100, 10, 1] {
        if value >= unit || unit == 1 {
            at = put(out, at, &[digit(value / unit)]);
        }
    }
    at
}
