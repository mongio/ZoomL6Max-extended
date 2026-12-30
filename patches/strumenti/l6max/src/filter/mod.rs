//! A filter for each channel, as on a DJ's mixer (1.9).
//!
//! FREQ held turns them all on and off, and its lamp blinks while they are on.
//! Then on FREQ's page the encoders are the filters' knobs and the mute buttons
//! put the filter on a channel or take it away; everywhere else the buttons are
//! the usual ones and the filters go on. The menu has how much they ring.
//!
//! The knobs and their channels go with the scenes and stay after power-off, in
//! the effects' file (efx-loader's `keeper.rs`); the switch is off at every
//! power-on and no scene moves it.
//!
//! They work on the mixer's own input planes, in place, before its EQ.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::edit;
use super::filter_ask::{CHANNELS, Filters, USED};
use super::text::{Text, dialog, hurry};
use super::{ensure_task, hertz, math, now, quiet};
use crate::rust::config::Config;
use crate::rust::prelude::*;

#[path = "engine.rs"]
mod engine;
use engine::{CENTRE, Channel, FRAMES, RINGS, Travel, cutoff};

/// The page of FREQ, as the mixer numbers its modes.
pub const MODE: u32 = 1;
const MIDDLE: u32 = CENTRE as u32;

#[unsafe(link_section = ".data.octo")]
static STATE: Filters = Filters {
    on: AtomicU32::new(0),
    knobs: [const { AtomicU32::new(MIDDLE) }; CHANNELS],
    moves: [const { AtomicU32::new(0) }; CHANNELS],
};
/// How much they ring, one of the menu's three, and in bits 4-5 how the knobs
/// travel; read from the settings with the first use.
#[unsafe(link_section = ".data.octo")]
static RING: AtomicU32 = AtomicU32::new(1);
/// The audio's own.
#[unsafe(link_section = ".data.octo")]
static mut RUNNING: [Channel; CHANNELS] = [Channel::NEW; CHANNELS];
/// A channel is still on its way out.
#[unsafe(link_section = ".data.octo")]
static BUSY: AtomicU32 = AtomicU32::new(0);

/// For the other patches.
pub fn place() -> u32 {
    &raw const STATE as u32
}

pub fn on() -> bool {
    STATE.on.load(Acquire) != 0
}

pub fn set_on(on: bool) {
    if on {
        // The mixer's rate is read with the task.
        ensure_task();
    }
    STATE.on.store(u32::from(on), Release);
}

pub fn knob(channel: usize) -> u32 {
    STATE.knobs.get(channel).map_or(MIDDLE, |k| k.load(Relaxed))
}

/// Place and whether the channel has it, as one number.
pub fn set_knob(channel: usize, to: u32) {
    if let Some(knob) = STATE.knobs.get(channel) {
        knob.store(to & 0xff, Relaxed);
    }
}

/// Both choices, as they are kept.
pub fn ways() -> u32 {
    RING.load(Relaxed)
}

pub fn ring() -> u32 {
    ways() & 15
}

pub fn travel() -> u32 {
    ways() >> 4
}

pub fn choose_ring(which: u32) {
    choose(which, travel());
}

pub fn choose_travel(which: u32) {
    choose(ring(), which);
}

pub fn choose(ring: u32, travel: u32) {
    let both = ring.min(2) | travel.min(2) << 4;
    if RING.swap(both, Relaxed) != both {
        edit::stale();
        let _ = unsafe { Config::connect() }.and_then(|config| {
            super::FILTER_RING.stage(&config, both)?;
            config.request_save()
        });
    }
}

fn travels() -> Travel {
    [Travel::Even, Travel::Quick, Travel::Snappy].get(travel() as usize).copied().unwrap_or(Travel::Even)
}

/// With the task.
pub fn read_settings() {
    let kept = unsafe { Config::connect() }.and_then(|config| super::FILTER_RING.read(&config));
    // The place was another setting's once.
    if let Ok(both) = kept.map_err(|_| ()) {
        if both & 15 <= 2 && both >> 4 <= 2 {
            RING.store(both, Relaxed);
        }
    }
}

// ---------------------------------------------------------------- audio

fn moved(channel: usize) -> f32 {
    STATE.moves.get(channel).map_or(0.0, |m| f32::from_bits(m.load(Relaxed)))
}

/// Once a block, after the inputs are in their planes and before the mixer.
#[function_entry_hook(dsp_live_frame_mixer)]
unsafe fn filters_block() {
    let on = STATE.on.load(Relaxed) != 0;
    if on || BUSY.load(Relaxed) != 0 {
        let running = unsafe { &mut *core::ptr::addr_of_mut!(RUNNING) };
        let planes = dsp_live_input_planes.address() as *mut [f32; FRAMES];
        let ring = RINGS.get(self::ring() as usize).copied().unwrap_or(1.0);
        let (travel, hertz) = (travels(), hertz() as f32);
        let mut busy = false;
        for (n, channel) in running.iter_mut().enumerate() {
            let knob = knob(n);
            let at = (knob & 0x7f) as f32 + moved(n);
            let wanted = on && knob & USED != 0;
            busy |= if n < 4 {
                let one = unsafe { &mut *planes.add(n) };
                channel.run(wanted, at, ring, travel, hertz, &mut [one])
            } else {
                let (left, right) = unsafe { (&mut *planes.add(2 * n - 4), &mut *planes.add(2 * n - 3)) };
                channel.run(wanted, at, ring, travel, hertz, &mut [left, right])
            };
        }
        BUSY.store(u32::from(busy), Relaxed);
    }
    hook_continue()
}

// ---------------------------------------------------------------- the page

/// The stock table from a value to a ring drawn from its middle.
const ROWS: usize = 0x800c_4198;
/// After a turn the ring stays on what was set.
const REST_MS: u32 = 700;
#[unsafe(link_section = ".data.octo")]
static TURNED_AT: [AtomicU32; CHANNELS] = [const { AtomicU32::new(0) }; CHANNELS];
/// The rows the rings are on.
#[unsafe(link_section = ".data.octo")]
static DRAWN: [AtomicU32; CHANNELS] = [const { AtomicU32::new(0) }; CHANNELS];

pub fn row(channel: u32) -> u32 {
    let n = channel as usize;
    let resting = TURNED_AT.get(n).is_some_and(|at| now().wrapping_sub(at.load(Relaxed)) < REST_MS);
    let offset = if resting { 0.0 } else { moved(n) };
    let value = ((knob(n) & 0x7f) as f32 + offset).max(0.0).min(127.0) as usize;
    let row = u32::from(unsafe { ((ROWS + value) as *const u8).read() });
    if let Some(drawn) = DRAWN.get(n) {
        drawn.store(row, Relaxed);
    }
    row
}

/// An LFO, a scene or the editor moved a knob: its ring has to follow.
pub fn rings_moved() -> bool {
    DRAWN.iter().enumerate().any(|(n, drawn)| {
        let before = drawn.load(Relaxed);
        row(n as u32) != before
    })
}

/// The mutes' lamps: the channels with the filter.
pub fn lamps() -> u32 {
    (0..CHANNELS).fold(0, |bits, n| bits | u32::from(knob(n) & USED != 0) << n)
}

pub fn turn(channel: u32, delta: i32) {
    let n = channel as usize;
    let knob = knob(n);
    let from = (knob & 0x7f) as i32;
    let to = (from + hurry(delta, 127)).max(0).min(127);
    // It stops in the middle, whichever way it comes.
    let middle = MIDDLE as i32;
    let to = if (from - middle) * (to - middle) < 0 { middle } else { to };
    set_knob(n, knob & USED | to as u32);
    if let Some(at) = TURNED_AT.get(n) {
        at.store(now(), Relaxed);
    }
    show(n);
}

pub fn mute_button(channel: u32) {
    let n = channel as usize;
    set_knob(n, knob(n) ^ USED);
    show(n);
}

const NAMES: [&[u8]; CHANNELS] = [b"1", b"2", b"3", b"4", b"5/6", b"7/8", b"9/10", b"11/12"];

/// "FILTRO 3", "LP 800 HZ".
pub fn show(n: usize) {
    let knob = knob(n);
    let title = Text::new().put(b"FILTRO ").put(NAMES.get(n).copied().unwrap_or(b""));
    let title = if knob & USED != 0 { title } else { title.put(b" OFF") };
    let (hz, above) = cutoff((knob & 0x7f) as f32, travels());
    let hz = (hz + 0.5) as u32;
    let text = Text::new();
    let text = match knob & 0x7f {
        0 => text.put(b"CHIUSO"),
        MIDDLE => text.put(b"APERTO"),
        _ => {
            let text = text.put(if above { b"HP " } else { b"LP " });
            match hz {
                0..1000 => text.number(hz).put(b" Hz"),
                1000..10_000 => text.tenths((hz + 50) / 100).put(b" kHz"),
                _ => text.number((hz + 500) / 1000).put(b" kHz"),
            }
        }
    };
    quiet(1500);
    dialog(title.get(), text.get());
}

/// What the switch did; the first time also what comes next.
pub fn show_switch() {
    quiet(1500);
    let text: &[u8] = match (on(), lamps()) {
        (false, _) => b"SPENTO",
        (true, 0) => b"USA I MUTE",
        _ => b"ACCESO",
    };
    dialog(b"FILTRO", text);
}

// ---------------------------------------------------------------- the lamp

const BLINK_MS: u32 = 400;

/// FREQ's lamp while the filters are on: lit or not.
pub fn beat() -> bool {
    now() / BLINK_MS % 2 == 0
}

/// Held: the switch.
pub fn held() {
    set_on(!on());
    edit::refresh();
    show_switch();
}
