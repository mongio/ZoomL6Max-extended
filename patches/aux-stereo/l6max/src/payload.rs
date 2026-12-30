//! AUX stereo (L6max Extended 0.7) and two LFOs (0.8-0.9, see lfo.rs).
//!
//! Mixer > "Modo AUX" > Stereo / Mono, saved in the preferences.
//!
//! - Mono: the stock two mono sends, nothing changes.
//! - Stereo: AUX SEND 1 is the left side and AUX SEND 2 the right side of one
//!   stereo send.
//!   - The AUX 1 knob of a channel sets how much of it goes to the stereo AUX
//!     (with the AUX 1 pre/post choice and the AUX 1 mute).
//!   - The AUX 2 knob of a channel is its position in the stereo AUX: a pan of
//!     its own, with the same law as the main pan. Entering stereo it starts
//!     from the channel's main pan. A stereo channel keeps its left and right
//!     apart and the knob works as a balance, as the main pan does.
//!   - One mute per channel: AUX 1 + mute and AUX 2 + mute both mute or
//!     unmute the channel in the stereo AUX, and both lights show it.
//!   - The AUX 2 value of each channel is the stock one, so scenes keep it.
//!
//! How: every AUX gain goes through the stock lane updater (0x8005fec0,
//! lane, row, ramp). In stereo its AUX 1 and AUX 2 rows are computed here:
//! gain = AUX 1 send (× level × mute when post), times the left or right
//! factor of the AUX 2 value read as a pan.
//!
//! The values the mono sends had are kept in RAM and come back when going
//! back to mono (until power-off; after a power cycle AUX 2 starts from 0).
//! The AUX pans are kept the same way when going back to stereo.
//!
//! Idea from fredguile/zoom-l6max-firmware (stereo AUX send); the code is
//! written for this toolkit.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use crate::rust::config::Config;
use crate::rust::prelude::*;

config_keys! {
    namespace "aux-stereo";
    STEREO: bool = { id: 1, schema: 1, default: false };
}

#[path = "lfo.rs"]
mod lfo;
#[path = "../../../comune/page.rs"]
mod page;
#[path = "../../../comune/filter_ask.rs"]
mod filter_ask;
#[path = "../../../comune/lfo_ask.rs"]
mod lfo_ask;

// What the page asks (one page per LFO).
const PAGES: usize = 2;
fn page_row(n: usize, encoder: u32) -> u32 {
    lfo::ring_row(n, encoder)
}
fn page_turn(n: usize, encoder: u32, delta: i32) {
    lfo::turn(n, encoder, delta)
}
fn page_touch() {
    lfo::ensure_task()
}
fn stock_ring(ring: u32) {
    lfo::ring_drawn(ring);
}
fn page_closed() {
    lfo::save_live();
}

menu_items! {
    MIXER => "LFO 1" => action(open_lfo_1);
    MIXER => "LFO 2" => action(open_lfo_2);
    MIXER => "Modo AUX" => submenu(open_menu);
    SUBMENU => "AUX stereo" => action(switch_stereo);
    SUBMENU => "AUX mono" => action(switch_mono);
}

const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

const AUX2_MODE: u32 = 5;
const LANES: usize = 12;
const CHANNELS: usize = 8;

// Mixer channel block C and gain block B in RAM.
const C: usize = 0x2001_6ad0;
const B: usize = 0x2000_e400;
/// Current mixer block: 12 records of 0x18 bytes.
const RECORDS: usize = 0x8045_ff84;
const RECORD: usize = 0x18;
const REC_PAN: usize = 0x08;
const REC_AUX2: usize = 0x10;
/// AUX 1 / AUX 2 mute flags.
const REC_AUX1_MUTE: usize = 0x11;
const REC_AUX2_MUTE: usize = 0x12;

// Stock tables in flash.
/// Mono pan: left = T[p], right = T[127 - p].
const PAN_LAW: usize = 0x800a_6ebc;
/// Stereo balance: left lane T[p], right lane T[127 - p].
const BALANCE_LAW: usize = 0x8009_486c;
/// AUX send value v -> gain T[127 - v].
const SEND_LAW: usize = 0x800a_70c4;

#[allow(clippy::declare_interior_mutable_const)]
const ZERO: AtomicU32 = AtomicU32::new(0);

/// 0 unknown, 1 mono, 2 stereo.
#[unsafe(link_section = ".data.aux_stereo")]
static MODE: AtomicU32 = ZERO;
/// Per channel: AUX 2 values of the other mode (bit 8 = valid).
#[unsafe(link_section = ".data.aux_stereo")]
static PARKED_MONO: [AtomicU32; CHANNELS] = [ZERO; CHANNELS];
#[unsafe(link_section = ".data.aux_stereo")]
static PARKED_STEREO: [AtomicU32; CHANNELS] = [ZERO; CHANNELS];
/// Diagnostics: AUX gains computed here.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.aux_stereo")]
pub static AUX_STEREO_UPDATES: AtomicU32 = ZERO;

const MONO: u32 = 1;
const STEREO_MODE: u32 = 2;

fn table(base: usize, index: usize) -> f32 {
    unsafe { ((base + 4 * index.min(127)) as *const f32).read_volatile() }
}

fn c_f32(offset: usize) -> f32 {
    unsafe { ((C + offset) as *const f32).read_volatile() }
}

fn record_ptr(record: usize, field: usize) -> *mut u8 {
    (RECORDS + RECORD * record + field) as *mut u8
}

fn stereo() -> bool {
    let mode = MODE.load(Acquire);
    if mode != 0 {
        return mode == STEREO_MODE;
    }
    match unsafe { Config::connect() }.and_then(|config| STEREO.read(&config)) {
        Ok(on) => {
            MODE.store(if on { STEREO_MODE } else { MONO }, Release);
            on
        }
        Err(_) => false,
    }
}

/// The AUX 2 value (0-127) the stock code last set for a lane, from its gain.
fn aux2_value(lane: usize) -> usize {
    let gain = c_f32(0x1d0 + 8 * lane);
    // SEND_LAW[127 - v] decreases with the index: find the closest entry.
    let mut best = 0usize;
    let mut best_err = f32::MAX;
    for v in 0..128usize {
        let d = table(SEND_LAW, 127 - v) - gain;
        let err = if d < 0.0 { -d } else { d };
        if err < best_err {
            best_err = err;
            best = v;
        }
    }
    best
}

/// Left and right factors of a lane in the stereo AUX.
fn aux_pan(lane: usize) -> (f32, f32) {
    let p = aux2_value(lane);
    if lane < 4 {
        (table(PAN_LAW, p), table(PAN_LAW, 127 - p))
    } else if lane % 2 == 0 {
        (table(BALANCE_LAW, p), 0.0)
    } else {
        (0.0, table(BALANCE_LAW, 127 - p))
    }
}

/// Stereo AUX gains of one lane, as the stock updater does for AUX 1.
unsafe fn update_stereo(lane: usize, ramp: u32) {
    let mut gain = c_f32(0x170 + 8 * lane);
    let post = unsafe { ((C + 0x174 + 8 * lane) as *const u8).read_volatile() } != 0;
    if post {
        gain *= c_f32(0x80 + 4 * lane) * c_f32(0xb0 + 4 * lane);
    }
    let (left, right) = aux_pan(lane);
    let rows = [
        (B + 0x7604 + 4 * lane, B + 0x78a4 + 16 * lane, gain * left),
        (B + 0x7634 + 4 * lane, B + 0x7964 + 16 * lane, gain * right),
    ];
    for (row, state, value) in rows {
        if ramp != 0 {
            unsafe { mixer_gain_ramp(row as *mut f32, 0x10, state as *mut u8, value) };
        } else {
            unsafe { (row as *mut f32).write_volatile(value) };
        }
    }
    AUX_STEREO_UPDATES.fetch_add(1, Relaxed);
}

#[function_entry_hook(mixer_update_lane_gain)]
pub unsafe fn aux_stereo_update(lane: u32, row: u32, ramp: u32) {
    if lfo::owns(lane as usize, row) {
        // An LFO moves this gain: its next step takes the new values.
        return hook_done();
    }
    if (row == 1 || row == 2) && (lane as usize) < LANES && stereo() {
        unsafe { update_stereo(lane as usize, ramp) };
        return hook_done();
    }
    hook_continue(lane, row, ramp)
}

/// In stereo a channel has one mute for the stereo AUX: AUX 1 + mute and
/// AUX 2 + mute both toggle it (the stock AUX 1 mute, which zeroes the send and
/// keeps it for the unmute) and both lights follow it (the AUX 2 flag mirrors
/// the AUX 1 flag; the AUX 2 value, the pan, is not touched).
#[function_entry_hook(mixer_aux_mute_toggle)]
pub unsafe fn aux_stereo_mute(bus: u32, channel: u32) {
    if bus <= 1 && (channel as usize) < CHANNELS && stereo() {
        let done = hook_continue(0, channel);
        mirror_mute(channel as usize);
        return done;
    }
    hook_continue(bus, channel)
}

fn mirror_mute(channel: usize) {
    let (lane, _) = lanes(channel);
    unsafe {
        let flag = record_ptr(lane, REC_AUX1_MUTE).read_volatile();
        record_ptr(lane, REC_AUX2_MUTE).write_volatile(flag);
    }
}

fn lanes(channel: usize) -> (usize, Option<usize>) {
    if channel < 4 {
        (channel, None)
    } else {
        let lane = 2 * channel - 4;
        (lane, Some(lane + 1))
    }
}

/// Sets the AUX 2 value of a panel channel, as the stock setter does
/// (record value and the gain of its lanes); the gains are recomputed later.
fn set_aux2(channel: usize, value: usize) {
    let value = value.min(127);
    let (lane, other) = lanes(channel);
    unsafe { record_ptr(lane, REC_AUX2).write_volatile(value as u8) };
    let gain = table(SEND_LAW, 127 - value);
    for l in [Some(lane), other].into_iter().flatten() {
        unsafe { ((C + 0x1d0 + 8 * l) as *mut f32).write_volatile(gain) };
    }
}

fn aux2_of(channel: usize) -> usize {
    let (lane, _) = lanes(channel);
    (unsafe { record_ptr(lane, REC_AUX2).read_volatile() } as i8).clamp(0, 127) as usize
}

fn pan_of(channel: usize) -> usize {
    let (lane, _) = lanes(channel);
    (unsafe { record_ptr(lane, REC_PAN).read_volatile() } as i8).clamp(0, 127) as usize
}

const VALID: u32 = 0x100;

fn switch(to_stereo: bool) -> u32 {
    let was_stereo = stereo();
    if was_stereo != to_stereo {
        for ch in 0..CHANNELS {
            let (lane, _) = lanes(ch);
            let flag2 = unsafe { record_ptr(lane, REC_AUX2_MUTE).read_volatile() } as u32;
            let current = aux2_of(ch) as u32 | VALID | ((flag2 & 1) << 9);
            let (keep, take) = if to_stereo {
                (&PARKED_MONO[ch], &PARKED_STEREO[ch])
            } else {
                (&PARKED_STEREO[ch], &PARKED_MONO[ch])
            };
            keep.store(current, Relaxed);
            let parked = take.load(Relaxed);
            let value = if parked & VALID != 0 {
                (parked & 0x7f) as usize
            } else if to_stereo {
                pan_of(ch)
            } else {
                0
            };
            set_aux2(ch, value);
            if to_stereo {
                // One mute: AUX 2's light shows the AUX 1 mute.
                mirror_mute(ch);
            } else {
                // Back to the stock AUX 2 mute of mono (none after a power cycle).
                let flag = if parked & VALID != 0 { ((parked >> 9) & 1) as u8 } else { 0 };
                unsafe { record_ptr(lane, REC_AUX2_MUTE).write_volatile(flag) };
            }
        }
        MODE.store(if to_stereo { STEREO_MODE } else { MONO }, Release);
        unsafe { mixer_recompute_gains(1) };
    }
    let result = unsafe { Config::connect() }.and_then(|config| {
        STEREO.stage(&config, to_stereo)?;
        config.request_save()
    });
    unsafe { gui_notification_show(if result.is_ok() { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

unsafe extern "C" fn open_menu() -> u32 {
    unsafe { menu_open_marked(u32::from(!stereo())) }
}

unsafe extern "C" fn switch_stereo() -> u32 {
    switch(true)
}

unsafe extern "C" fn switch_mono() -> u32 {
    switch(false)
}

unsafe extern "C" fn open_lfo_1() -> u32 {
    unsafe { lfo::open(0) }
}

unsafe extern "C" fn open_lfo_2() -> u32 {
    unsafe { lfo::open(1) }
}

/// In stereo the AUX 2 knob is a pan: show it as the main PAN shows
/// (0.9). Mode 5 = AUX 2.
#[function_entry_hook(mixer_apply_channel_parameter)]
pub unsafe fn aux_stereo_pan_text(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) {
    if channel == page::DIALOG_MAGIC && absolute == 0 && mode == 0x102 {
        // The instruments ask where the MIDI clock is kept.
        unsafe { (delta as u32 as *mut [u32; 3]).write_volatile(lfo::clock_places()) };
        return hook_done();
    }
    if channel == page::DIALOG_MAGIC && absolute == 0 && mode == 0x109 {
        // The sequencer's own clock.
        lfo::sequencer_clock(value);
        return hook_done();
    }
    if channel == page::DIALOG_MAGIC && absolute == 0 && mode == 0x10a {
        // The sequencer asks what came from outside.
        unsafe { (delta as u32 as *mut [u32; 5]).write_volatile(lfo::heard()) };
        return hook_done();
    }
    if channel == page::DIALOG_MAGIC && absolute == 0 && mode == lfo_ask::LFOS {
        // The web editor, through the instruments' patch.
        unsafe { lfo::asked(value, delta as u32) };
        return hook_done();
    }
    if channel == page::DIALOG_MAGIC && absolute == 0 && mode == 0x107 {
        // efx-loader asks what AUX 2 is, for the display.
        unsafe { (delta as u32 as *mut u32).write_volatile(u32::from(stereo())) };
        return hook_done();
    }
    let action = hook_continue(channel, mode, absolute, delta, value);
    if mode == AUX2_MODE && (channel as usize) < CHANNELS && delta != 0 && stereo() && page::PAGE.load(Acquire) == 0 {
        let pan = aux2_of(channel as usize) as u32;
        let text = page::Text::new();
        let text = match pan {
            63 | 64 => text.put(b"CENTER"),
            0..63 => text.put(b"L ").number(((63 - pan) * 100 + 31) / 63).put(b"%"),
            _ => text.put(b"R ").number(((pan - 64) * 100 + 31) / 63).put(b"%"),
        };
        page::dialog(b"PAN AUX", text.get());
    }
    action
}
