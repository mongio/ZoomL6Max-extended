//! GRANA, the granulator of the FM-1 for the L6max: four layers, each a file of
//! the card, a sound taken from a channel, or a channel live; the FM-1's four
//! engines and its two LFOs, without its effects (the mixer has its own).
//!
//! Four mixer buttons are GRANA's, and pressing the one already lit turns its
//! page: SUB MIX the layers (three pages), EFX the grains (two), AUX 2 the
//! shape and the LFOs (two), AUX 1 the presets and the sampler.
//!
//! It sounds in channel 8, or a layer each on the four sides of channels 7 and
//! 8, or a layer each on MASTER L, R and SUB L, R.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, AtomicU8, Ordering::*};

use super::paper;
use super::presets::{self, Bank, State};
use super::text::{self, Text, dialog};
use super::wire::Block;
use super::{INSTRUMENT, LANES, guard, math, now, quiet};
use crate::firmware::rec_mode;
use crate::rust::prelude::*;

#[path = "engine.rs"]
mod engine;
#[path = "factory.rs"]
mod factory;
#[path = "files.rs"]
pub mod files;
#[path = "keys.rs"]
pub mod keys;
#[path = "screen.rs"]
pub mod screen;
#[path = "show.rs"]
pub mod show;
#[path = "slots.rs"]
mod slots;
#[path = "tables.rs"]
mod tables;
#[path = "view.rs"]
mod view;

use engine::{COUNT, Engine, FRAMES, KNOBS, LAYERS, Now, STRING, TOP, VOICES, Values};
pub use screen::{Viewer, nothing, say};
use slots::{Card, News, Source};

macro_rules! cells {
    ($($(#[$note:meta])* $name:ident = $value:expr;)*) => {$(
        $(#[$note])*
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    // The settings, kept with the presets.
    /// 0 stereo in channel 8, 1 MASTER and AUX (1.6; before, channels 7 and
    /// 8), 2 MASTER and SUB.
    OUTPUTS = 0;
    /// The four pads are the four layers.
    PADS = 0;
    /// How loud a channel goes into the sampler: decibels, 12 = as it is.
    INPUT_DB = 18;
    /// One bit a layer.
    MUTED = 0;
    /// The layer the sampler's page works on.
    CHOSEN = 0;
    /// The page of each button, SUB MIX, EFX, AUX 2, AUX 1.
    TURNED = 0;
    /// Layers whose take waits to be written, one bit each.
    TO_SAVE = 0;
    /// The knobs of the engines not in use come back with them.
    KNOWN = 0;
    /// The tempo as the interrupt has it: BPM, + 0x1_0000 from the MIDI clock.
    HEARD = 0;
    /// What the display said last about a take.
    TOLD = 0;
}

/// Where the MIDI clock is kept (aux-stereo's LFOs have it): clocks since
/// Start, tick of the last one, milliseconds between them (`f32` bits).
#[unsafe(link_section = ".data.octo")]
static CLOCK: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];

#[unsafe(link_section = ".data.octo")]
static VALUES: [AtomicU8; COUNT] = [const { AtomicU8::new(0) }; COUNT];
/// The layers' sounds as asked (`Source::word`, hash) and when.
#[unsafe(link_section = ".data.octo")]
static SOURCES: [[AtomicU32; 2]; LAYERS] = [const { [const { AtomicU32::new(0) }; 2] }; LAYERS];
#[unsafe(link_section = ".data.octo")]
static ASKED_AT: [AtomicU32; LAYERS] = [const { AtomicU32::new(0) }; LAYERS];
#[unsafe(link_section = ".data.octo")]
static KNOBS_KEPT: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];

pub fn on() -> bool {
    INSTRUMENT.load(Acquire) == super::GRANA
}

pub fn value(index: usize) -> u8 {
    VALUES.get(index).map_or(0, |v| v.load(Relaxed))
}

pub fn set_value(index: usize, to: u32) {
    let (Some(cell), Some(top)) = (VALUES.get(index), TOP.get(index)) else { return };
    let to = to.min(u32::from(*top)) as u8;
    let before = cell.swap(to, Relaxed);
    if index == engine::ENGINE && before != to {
        // Each engine keeps its own four knobs while you work.
        let (old, new) = (usize::from(before & 3), usize::from(to & 3));
        KNOBS_KEPT[old].store(u32::from_le_bytes([0, 1, 2, 3].map(|n| value(engine::KNOB + n))), Relaxed);
        let known = KNOWN.fetch_or(1 << old | 1 << new, Relaxed);
        let knobs =
            if known >> new & 1 != 0 { KNOBS_KEPT[new].load(Relaxed).to_le_bytes() } else { KNOBS[new] };
        for (n, knob) in knobs.into_iter().enumerate() {
            VALUES[engine::KNOB + n].store(knob, Relaxed);
        }
    }
}

fn source(n: usize) -> Source {
    let [word, hash] = &SOURCES[n % LAYERS];
    loop {
        let read = (word.load(Acquire), hash.load(Acquire));
        // Nobody changed one of the two in the middle.
        if read == (word.load(Acquire), hash.load(Acquire)) {
            return Source::from(read.0, read.1);
        }
    }
}

fn set_source(n: usize, to: Source) {
    let [word, hash] = &SOURCES[n % LAYERS];
    hash.store(to.hash, Release);
    word.store(to.word(), Release);
}

pub fn chosen() -> usize {
    CHOSEN.load(Relaxed) as usize % LAYERS
}

pub fn set_muted(n: usize, on: bool) {
    if on {
        MUTED.fetch_or(1 << n, Relaxed);
    } else {
        MUTED.fetch_and(!(1 << n), Relaxed);
    }
}

fn muted(n: usize) -> bool {
    MUTED.load(Relaxed) >> n & 1 != 0
}

/// BPM, and whether the MIDI clock gives it.
pub fn tempo_now() -> (u32, bool) {
    let heard = HEARD.load(Relaxed);
    if heard & 0x1_0000 != 0 { (heard & 0xffff, true) } else { (u32::from(value(engine::TEMPO)) + 20, false) }
}

// ---------------------------------------------------------------- sampler

/// Start or end a take on layer `n`.
pub fn take(n: usize, start: bool) {
    if start && slots::mode(n) != slots::TAKING {
        slots::set_input(n, source(n).input);
        set_source(n, slots::take(n));
        set_muted(n, false);
        TO_SAVE.fetch_and(!(1 << n), Relaxed);
    } else if !start {
        slots::stop_take(n);
    }
}

/// GRANA goes out: a take ends where it is.
pub fn stop_takes() {
    (0..LAYERS).for_each(slots::stop_take);
}

pub fn freeze_all(on: bool) {
    for n in 0..LAYERS {
        if slots::mode(n) == slots::LIVE {
            slots::freeze(n, on);
        }
    }
}

fn save_take(n: usize) -> bool {
    let there = source(n).kind == slots::TAKE && slots::mode(n) == slots::SAMPLE;
    if there {
        TO_SAVE.fetch_or(1 << n, Relaxed);
    }
    there
}

// ---------------------------------------------------------------- audio

/// Owned by the audio interrupt; all zeros is the starting state.
#[repr(C)]
pub struct Audio {
    engine: Engine,
    seen: [slots::Seen; LAYERS],
    out: [[f32; FRAMES]; LAYERS],
    mix: f32,
    /// Where it goes now (`OUTPUTS`).
    route: u32,
    beats: f32,
    clocked: bool,
}

/// The MASTER / SUB-MIX switch of the SUB OUT: 0 = SUB-MIX.
const SUB_OUT_SWITCH: u32 = 0x2001_64d4;

/// The layers of this block, on their way straight to the outputs.
#[repr(C)]
struct Buses([[f32; FRAMES]; LAYERS]);
#[unsafe(link_section = ".data.octo")]
static mut BUSES: Buses = Buses([[0.0; FRAMES]; LAYERS]);
#[unsafe(link_section = ".data.octo")]
static BUSES_READY: AtomicU32 = AtomicU32::new(0);

/// MASTER L, R, AUX 1, 2, SUB L, R.
const PLANES: usize = 6;
/// How much of each layer goes to each of them when an LFO turns the layers
/// (`aux-stereo` writes here, `f32` bits), and how many times it wrote:
/// 0 = no LFO does.
#[unsafe(link_section = ".data.octo")]
static GAINS: [[AtomicU32; PLANES]; LAYERS] = [const { [const { AtomicU32::new(0) }; PLANES] }; LAYERS];
#[unsafe(link_section = ".data.octo")]
static TURNS: AtomicU32 = AtomicU32::new(0);
/// An LFO writes every 16 ms: twelve blocks.
const TURN_BLOCKS: u32 = 12;

/// Where the audio is between two of those.
#[repr(C)]
struct Turning {
    now: [[f32; PLANES]; LAYERS],
    seen: u32,
    left: u32,
}
#[unsafe(link_section = ".data.octo")]
static mut TURNING: Turning = Turning { now: [[0.0; PLANES]; LAYERS], seen: 0, left: 0 };

/// For the LFOs (0x108): [bit 0 GRANA plays, outputs from bit 8; where the
/// gains and their count are; the function that puts the layers on the buses].
pub fn places() -> [u32; 4] {
    [
        u32::from(on()) | outputs() << 8,
        GAINS.as_ptr() as u32,
        TURNS.as_ptr() as u32,
        add_layers as unsafe extern "C" fn() as usize as u32,
    ]
}

/// Without an LFO: a layer to each output.
fn still(route: u32, layer: usize, plane: usize) -> f32 {
    let own = match layer {
        0 | 1 => layer,
        _ if route == 1 => layer,
        _ => layer + 2,
    };
    if own == plane { 1.0 } else { 0.0 }
}

/// Beats a frame, and the place in sixteen beats brought along.
fn tempo(audio: &mut Audio, rate: f32) -> f32 {
    let bpm = f32::from(value(engine::TEMPO)) + 20.0;
    let mut beat = bpm / (60.0 * rate);
    let cell = |n: usize| CLOCK[n].load(Relaxed) as *const AtomicU32;
    let mut heard = 0;
    if !cell(0).is_null() {
        let [clocks, at, period] = [0, 1, 2].map(|n| unsafe { (*cell(n)).load(Acquire) });
        let period = f32::from_bits(period);
        let since = now().wrapping_sub(at);
        if period > 4.0 && since < 500 {
            // 24 clocks a beat.
            beat = 1.0 / (24.0 * period * (rate / 1000.0));
            heard = 0x1_0000 | (beat * 60.0 * rate + 0.5) as u32 & 0xffff;
            let there = ((clocks % 384) as f32 + (since as f32 / period).min(1.0)) * (1.0 / 24.0);
            let mut away = there - audio.beats;
            if away > 8.0 {
                away -= 16.0;
            } else if away < -8.0 {
                away += 16.0;
            }
            // Ticks are a millisecond wide: follow them slowly.
            let near = audio.clocked && away < 0.25 && away > -0.25;
            audio.beats += if near { away * 0.02 } else { away };
        }
    }
    audio.clocked = heard != 0;
    HEARD.store(heard, Relaxed);
    let next = audio.beats + beat * FRAMES as f32;
    audio.beats = if next >= 16.0 { next - 16.0 } else if next < 0.0 { next + 16.0 } else { next };
    beat
}

/// A block. False when GRANA is out of it.
pub unsafe fn synth(audio: &mut Audio, on: bool, level: u32) -> bool {
    let on = on && level < guard::OFF;
    if audio.mix == 0.0 {
        audio.route = OUTPUTS.load(Relaxed);
        if !on {
            return false;
        }
    }
    let beats = audio.beats;
    let rate = super::hertz() as f32;
    let beat = tempo(audio, rate);
    let mine = [false, audio.route == 0];
    let db = INPUT_DB.load(Relaxed) as f32 - 12.0;
    let sounds = unsafe { slots::sounds(&mut audio.seen, math::exp2(db * (1.0 / 6.0206)), mine) };
    let mut values: Values = [0; COUNT];
    for (to, from) in values.iter_mut().zip(&VALUES) {
        *to = from.load(Relaxed);
    }
    let separate = audio.route != 0;
    let now = Now {
        rate,
        keys: keys::voices(),
        bend: keys::bend(),
        beats,
        beat,
        muted: MUTED.load(Relaxed),
        // The protection takes grains first, then voices.
        voices: if level >= 2 { 2 } else { VOICES },
        grains: if level >= 1 { 4 } else { engine::GRAINS },
        separate,
    };
    let strings = unsafe { &mut *(slots::STRINGS as *mut [[f32; STRING]; VOICES]) };
    audio.engine.render(&values, &now, &sounds, strings, &mut audio.out);
    // Another way out: silence first.
    let stays = on && OUTPUTS.load(Relaxed) == audio.route;
    let to = super::fade(audio.mix, stays, level);
    let out = &audio.out;
    match audio.route {
        0 => unsafe { super::lay(&[(LANES[2], &out[0]), (LANES[3], &out[1])], audio.mix, to) },
        _ => {
            let buses = unsafe { &mut (*core::ptr::addr_of_mut!(BUSES)).0 };
            let step = (to - audio.mix) * (1.0 / FRAMES as f32);
            for (bus, lane) in buses.iter_mut().zip(out) {
                let mut mix = audio.mix;
                for (to, x) in bus.iter_mut().zip(lane) {
                    mix += step;
                    // As loud as through a channel at 0 dB.
                    *to = x * mix * (2.0 * 2_147_483_648.0);
                }
            }
            BUSES_READY.store(audio.route, Release);
        }
    }
    audio.mix = to;
    true
}

/// The buses are complete and the output volumes still to come: the layers go
/// straight on them. Once a block, whoever calls first: `aux-stereo` does
/// before its LFOs on the outputs and the AUX limiters, which then hear them.
unsafe extern "C" fn add_layers() {
    let route = BUSES_READY.swap(0, AcqRel);
    if route == 0 {
        return;
    }
    let lanes = unsafe { &(*core::ptr::addr_of!(BUSES)).0 };
    let turning = unsafe { &mut *core::ptr::addr_of_mut!(TURNING) };
    let turns = TURNS.load(Acquire);
    if turns != turning.seen {
        turning.seen = turns;
        turning.left = TURN_BLOCKS;
    }
    let part = if turns == 0 { 0.25 } else { 1.0 / turning.left.max(1) as f32 };
    turning.left = turning.left.saturating_sub(1).max(1);
    let (master, sub) = (dsp_live_ainr_planes.address(), dsp_submix_planes.address());
    for (layer, ((gains, turned), lane)) in turning.now.iter_mut().zip(&GAINS).zip(lanes).enumerate() {
        for (plane, (gain, turned)) in gains.iter_mut().zip(turned).enumerate() {
            let target = if turns == 0 { still(route, layer, plane) } else { f32::from_bits(turned.load(Relaxed)) };
            let from = *gain;
            let away = target - from;
            let to = if away.abs() < 1e-4 { target } else { from + away * part };
            *gain = to;
            if from == 0.0 && to == 0.0 {
                continue;
            }
            // The AUX planes follow the master's.
            let at = if plane < 4 { master + 256 * plane } else { sub + 256 * (plane - 4) } as *mut f32;
            let step = (to - from) * (1.0 / FRAMES as f32);
            let mut gain = from;
            for (i, x) in lane.iter().enumerate() {
                gain += step;
                unsafe {
                    let to = at.add(i);
                    to.write(to.read() + x * gain);
                }
            }
        }
    }
}

#[function_entry_hook(dsp_live_ainr_veneer)]
pub unsafe fn grana_buses(input: *mut f32, output: *mut f32, plane: u32) -> u32 {
    if input as usize == dsp_live_ainr_planes.address() {
        unsafe { add_layers() };
    }
    hook_continue(input, output, plane)
}

// ---------------------------------------------------------------- task

/// What the task keeps for GRANA.
pub struct Keeper {
    card: Card,
    /// The card was in, and so many files were on it.
    ready: bool,
    files: usize,
    lamps: [Lamp; LAYERS],
}

/// A pad's lamp as the stock code left it, and as we did.
#[derive(Clone, Copy)]
struct Lamp {
    stock: u16,
    ours: Option<u16>,
}

impl Keeper {
    pub const NEW: Self = Self { card: Card::NEW, ready: false, files: 0, lamps: [Lamp { stock: 0, ours: None }; LAYERS] };

    /// Every 20 ms, while GRANA is on or has something to finish.
    pub unsafe fn step(&mut self) {
        let ready = unsafe { fs_ready() } != 0;
        let files = files::count();
        if ready && (!self.ready || files != self.files) {
            self.card.look_again();
        }
        (self.ready, self.files) = (ready, files);

        let wanted: [Source; LAYERS] = core::array::from_fn(source);
        // The knob that chooses must be still for a moment.
        let settled = core::array::from_fn(|n| now().wrapping_sub(ASKED_AT[n].load(Relaxed)) > 350);
        let news = unsafe { self.card.step(&wanted, &settled, chosen()) };
        self.tell(news);
        unsafe { self.save() };
        for n in 0..LAYERS {
            if slots::taken(n) {
                quiet(1500);
                dialog(layer_title(n).get(), Text::new().put(b"PRESA ").tenths(slots::tenths(n)).put(b" S").get());
            }
        }
        pads::step();
    }

    pub fn hurry(&self) -> bool {
        self.card.hurry()
    }

    /// Something to do with GRANA off too.
    pub fn busy(&self) -> bool {
        self.card.busy() || TO_SAVE.load(Relaxed) != 0
    }

    fn tell(&self, news: News) {
        if !on() {
            return;
        }
        let (n, what): (usize, &[u8]) = match news {
            News::None => return,
            News::Missing(n) => (n, if source(n).kind == slots::TAKE { b"PRESA PERSA" } else { b"FILE ASSENTE" }),
            News::Unreadable(n) => (n, b"NON LETTO"),
            News::Saved(n, name) => {
                quiet(2000);
                return dialog(Text::new().put(b"SALVATO ").number(n as u32 + 1).get(), name.get());
            }
            News::NotSaved => {
                quiet(2500);
                return dialog(b"NON SALVATO", b"ERRORE SD");
            }
        };
        quiet(1500);
        dialog(layer_title(n).get(), what);
    }

    unsafe fn save(&mut self) {
        let waiting = TO_SAVE.load(Relaxed);
        if waiting == 0 {
            return;
        }
        if unsafe { fs_ready() } == 0 {
            TO_SAVE.store(0, Relaxed);
            quiet(2500);
            return dialog(b"NON SALVATO", b"MANCA LA SD");
        }
        if unsafe { rec_mode.read() } != 0 {
            return;
        }
        let n = waiting.trailing_zeros() as usize % LAYERS;
        let before = source(n);
        let Some(news) = (unsafe { self.card.save(n) }) else { return };
        TO_SAVE.fetch_and(!(1 << n), Relaxed);
        if let News::Saved(..) = news {
            // The layer, and the presets saved with the take, have a file now.
            let file = slots::held(n);
            if source(n) == before {
                set_source(n, Source { input: before.input, ..file });
            }
            for place in 0..presets::COUNT {
                let mut words = BANK.preset(place);
                if !BANK.used(&words) {
                    continue;
                }
                let sound = BANK.sound(&mut words);
                let mut changed = false;
                for pair in sound.get_mut(VALUE_WORDS..).unwrap_or(&mut []).chunks_exact_mut(2) {
                    let old = Source::from(pair[0], pair[1]);
                    if old.kind == slots::TAKE && old.hash == before.hash {
                        let new = Source { input: old.input, ..file };
                        (pair[0], pair[1]) = (new.word(), new.hash);
                        changed = true;
                    }
                }
                if changed {
                    BANK.put(place, &words);
                    BANK.edited();
                }
            }
        }
        self.tell(news);
    }

    /// The pads' lamps, when the pads are the layers.
    pub fn light(&mut self) {
        let mine = on() && PADS.load(Relaxed) != 0;
        for (n, lamp) in self.lamps.iter_mut().enumerate() {
            let at = (sound_pad_lamps.address() + 2 * n) as *const u16;
            let is = unsafe { at.read_volatile() };
            let wanted = if mine {
                if lamp.ours != Some(is) {
                    lamp.stock = is;
                }
                let blink = |ms: u32| now() / ms % 2 == 0;
                let lit = match slots::mode(n) {
                    slots::TAKING => blink(100),
                    slots::EMPTY => false,
                    _ if muted(n) => false,
                    slots::LIVE if slots::frozen(n) => blink(400),
                    _ => true,
                };
                let wanted = if lit { 0x10 } else { 0 };
                lamp.ours = Some(wanted);
                wanted
            } else if lamp.ours.take() == Some(is) {
                lamp.stock
            } else {
                continue;
            };
            if is != wanted {
                let (value, mode) = (u32::from(wanted & 0xff), u32::from(wanted >> 8));
                unsafe { l6max_panel_led_value_store(0x1b + n as u32, mode, value) };
            }
        }
    }
}

/// The pads as layers: a touch turns the layer off or on; held, it freezes a
/// live layer or takes the channel into any other, as long as it is held.
pub mod pads {
    use super::*;

    const HELD_MS: u32 = 450;
    /// The tick a pad was pressed (0 = it is up), and what the hold did.
    #[unsafe(link_section = ".data.octo")]
    static DOWN: [AtomicU32; LAYERS] = [const { AtomicU32::new(0) }; LAYERS];
    #[unsafe(link_section = ".data.octo")]
    static DID: [AtomicU32; LAYERS] = [const { AtomicU32::new(0) }; LAYERS];
    const NOTHING: u32 = 0;
    const FROZE: u32 = 1;
    const TOOK: u32 = 2;

    /// True if the pad is GRANA's: the stock code does not hear of it.
    pub fn event(pad: usize, event: u32) -> bool {
        if !on() || PADS.load(Relaxed) == 0 || pad >= LAYERS {
            return false;
        }
        match event {
            1 => {
                DID[pad].store(NOTHING, Relaxed);
                DOWN[pad].store(now().max(1), Release);
                set_muted(pad, !muted(pad));
            }
            0 => {
                DOWN[pad].store(0, Release);
                if DID[pad].load(Relaxed) == TOOK {
                    take(pad, false);
                }
            }
            _ => {}
        }
        true
    }

    pub fn step() {
        for n in 0..LAYERS {
            let at = DOWN[n].load(Acquire);
            if at == 0 || DID[n].load(Relaxed) != NOTHING || now().wrapping_sub(at) < HELD_MS {
                continue;
            }
            // Not a touch after all.
            set_muted(n, !muted(n));
            CHOSEN.store(n as u32, Relaxed);
            if slots::mode(n) == slots::LIVE {
                DID[n].store(FROZE, Relaxed);
                freeze(n, !slots::frozen(n));
            } else {
                DID[n].store(TOOK, Relaxed);
                take(n, true);
                // Let go in the meantime.
                if DOWN[n].load(Acquire) == 0 {
                    take(n, false);
                }
            }
        }
    }
}

fn freeze(n: usize, on: bool) {
    slots::freeze(n, on);
    quiet(1500);
    dialog(layer_title(n).get(), if on { b"CONGELATO" } else { b"DAL VIVO" });
}

/// Ask aux-stereo where it keeps the MIDI clock.
pub unsafe fn find_clock() {
    let mut at = [0u32; 3];
    unsafe { mixer_apply_channel_parameter(text::DIALOG_MAGIC, 0x102, 0, at.as_mut_ptr() as usize as i32, 0) };
    for (cell, at) in CLOCK.iter().zip(&at) {
        cell.store(unsafe { (at as *const u32).read_volatile() }, Relaxed);
    }
}

// ---------------------------------------------------------------- pages

const LAYERS_1: usize = 0;
const LAYERS_2: usize = 1;
const LAYERS_3: usize = 2;
const GRAINS_1: usize = 3;
const GRAINS_2: usize = 4;
const SHAPE_1: usize = 5;
const SHAPE_2: usize = 6;
const PRESETS: usize = 7;
const SAMPLER: usize = 8;
pub const SETUP: usize = 9;

/// First page and pages of a mixer button (`mixer_parameter_mode`), and where
/// `TURNED` keeps the open one.
fn pages_of(mode: u32) -> Option<(usize, u32, u32)> {
    match mode {
        7 => Some((LAYERS_1, 3, 0)),  // SUB MIX
        6 => Some((GRAINS_1, 2, 8)),  // EFX
        5 => Some((SHAPE_1, 2, 16)),  // AUX 2
        4 => Some((PRESETS, 2, 24)),  // AUX 1
        // LEVEL, PAN and the EQ stay the mixer's.
        _ => None,
    }
}

pub fn page_of_mode(mode: u32) -> Option<usize> {
    let (first, count, at) = pages_of(mode)?;
    Some(first + ((TURNED.load(Relaxed) >> at & 0xff) % count) as usize)
}

/// The button of the open page again: the next one. Another button: its first.
pub fn turn_page(mode: u32, again: bool) {
    let Some((_, count, at)) = pages_of(mode) else { return };
    let turned = TURNED.load(Relaxed);
    let next = if again { ((turned >> at & 0xff) + 1) % count } else { 0 };
    TURNED.store(turned & !(0xff << at) | next << at, Relaxed);
}

/// The parameters of a page with eight of them.
fn first_value(page: usize) -> Option<usize> {
    match page {
        LAYERS_2 => Some(engine::PITCHES),
        LAYERS_3 => Some(engine::STARTS),
        GRAINS_1 => Some(engine::POSITION),
        GRAINS_2 => Some(engine::ENGINE),
        SHAPE_1 => Some(engine::ATTACK),
        SHAPE_2 => Some(engine::LFO),
        _ => None,
    }
}

/// The page in the picture's band.
fn page_title(page: usize) -> &'static [u8] {
    match page {
        LAYERS_1 => b"STRATI 1/3",
        LAYERS_2 => b"PITCH 2/3",
        LAYERS_3 => b"INIZIO 3/3",
        GRAINS_1 => b"GRANI 1/2",
        GRAINS_2 => b"MOTORE 2/2",
        SHAPE_1 => b"FORMA 1/2",
        SHAPE_2 => b"LFO 2/2",
        PRESETS => b"PRESET 1/2",
        SAMPLER => b"SAMPLER 2/2",
        _ => b"USCITE",
    }
}

/// The engine, for the display.
pub fn sight(audio: *const Audio) -> engine::Sight {
    engine::Sight(unsafe { &raw const (*audio).engine })
}

/// `arrived`: the encoders were somebody else's until now.
pub fn show_page(page: usize, arrived: bool) {
    let (title, name): (&[u8], &[u8]) = match page {
        LAYERS_1 => (b"GRANA 1/3", b"STRATI"),
        LAYERS_2 => (b"GRANA 2/3", b"PITCH E PAN"),
        LAYERS_3 => (b"GRANA 3/3", b"INIZIO, AREA"),
        GRAINS_1 => (b"GRANA 1/2", b"GRANI"),
        GRAINS_2 => (b"GRANA 2/2", b"MOTORE"),
        SHAPE_1 => (b"GRANA 1/2", b"FORMA"),
        SHAPE_2 => (b"GRANA 2/2", b"LFO 1 E 2"),
        PRESETS if !arrived => return BANK.show(),
        PRESETS => (b"GRANA 1/2", b"PRESET"),
        SAMPLER => (b"GRANA 2/2", b"SAMPLER"),
        _ => (b"GRANA", b"USCITE, CPU"),
    };
    dialog(if arrived { b"EDIT GRANA" } else { title }, name);
}

fn layer_title(n: usize) -> Text {
    Text::new().put(b"STRATO ").number(n as u32 + 1)
}

const SECTION_LAST: u32 = 255;

pub fn page_row(page: usize, encoder: u32) -> u32 {
    let at = encoder as usize;
    if let Some(first) = first_value(page) {
        let index = first + at;
        return text::row(u32::from(value(index)), u32::from(TOP[index % COUNT]));
    }
    match (page, at) {
        (LAYERS_1, 0..LAYERS) => text::row(choice(at), choices() - 1),
        (LAYERS_1, _) => text::row(u32::from(value(engine::VOLUMES + at - LAYERS)), 100),
        (PRESETS, 7) => text::row(u32::from(keys::hold()), 1),
        (PRESETS, _) => BANK.ring(encoder),
        (SAMPLER, 0) => text::row(chosen() as u32, LAYERS as u32 - 1),
        (SAMPLER, 1) => text::row(source(chosen()).input, 7),
        (SAMPLER, 2) => text::row(u32::from(slots::frozen(chosen())), 1),
        (SAMPLER, 3) => match slots::mode(chosen()) {
            slots::TAKING => text::row(slots::tenths(chosen()), 100),
            _ => 0,
        },
        (SAMPLER, 5) => text::row(source(chosen()).section, (slots::seconds(chosen()) / 5).max(1)),
        (SAMPLER, 6) => text::row(INPUT_DB.load(Relaxed), INPUT_LAST),
        (SAMPLER, 7) => text::row(u32::from((0..LAYERS).any(slots::frozen)), 1),
        _ => 0,
    }
}

/// -12 to +36 dB.
const INPUT_LAST: u32 = 48;

// The knob of a layer's sound: nothing, the eight channels, the files.
const FIRST_FILE: u32 = 9;

fn choices() -> u32 {
    FIRST_FILE + files::count() as u32
}

fn choice(n: usize) -> u32 {
    let source = source(n);
    match source.kind {
        slots::CHANNEL => 1 + source.input,
        slots::FILE => {
            files::File::find(source.folder, source.hash).map_or(0, |f| FIRST_FILE + f.index() as u32)
        }
        _ => 0,
    }
}

fn choose_source(n: usize, delta: i32) {
    // A slow turn goes one by one.
    let step = if delta > 1 || delta < -1 { delta.saturating_mul(2) } else { delta };
    let to = text::slide(choice(n), step, choices() as i32 - 1);
    let before = source(n);
    let next = match to {
        0 => Source { kind: slots::NOTHING, section: 0, ..before },
        1..FIRST_FILE => Source { kind: slots::CHANNEL, input: to - 1, section: 0, ..before },
        _ => match files::File::at((to - FIRST_FILE) as usize) {
            Some(f) => Source { kind: slots::FILE, folder: f.folder(), hash: f.hash(), section: 0, ..before },
            None => before,
        },
    };
    if next != before {
        ASKED_AT[n].store(now(), Relaxed);
        set_source(n, next);
        set_muted(n, false);
    }
    show_source(n);
}

pub fn show_source(n: usize) {
    let source = source(n);
    let text = match source.kind {
        slots::CHANNEL => Text::new().put(b"VIVO CAN ").number(source.input + 1),
        slots::TAKE => Text::new().put(b"PRESA ").tenths(slots::tenths(n)).put(b" S"),
        slots::FILE => match files::File::find(source.folder, source.hash) {
            Some(file) => file.title(),
            None => Text::new().put(b"FILE ASSENTE"),
        },
        _ => Text::new().put(b"NESSUNO"),
    };
    dialog(layer_title(n).get(), text.get());
}

pub fn page_turn(page: usize, encoder: u32, delta: i32) {
    let at = encoder as usize;
    quiet(1500);
    if let Some(first) = first_value(page) {
        return move_value(first + at, delta);
    }
    match (page, at) {
        (LAYERS_1, 0..LAYERS) => choose_source(at, delta),
        (LAYERS_1, _) => move_value(engine::VOLUMES + at - LAYERS, delta),
        (PRESETS, 7) => turn_hold(delta > 0),
        (PRESETS, _) => BANK.turn(encoder, delta),
        (SAMPLER, _) => sampler_turn(at, delta),
        _ => super::meter_turn(at),
    }
}

pub fn page_look(page: usize, encoder: u32) {
    let at = encoder as usize;
    if let Some(first) = first_value(page) {
        return show::show(first + at);
    }
    match (page, at) {
        (LAYERS_1, 0..LAYERS) => show_source(at),
        (LAYERS_1, _) => show::show(engine::VOLUMES + at - LAYERS),
        (PRESETS, 7) => super::octo::show_hold(keys::hold()),
        (PRESETS, _) => BANK.tell(encoder),
        (SAMPLER, _) => sampler_look(at),
        _ => super::meter_look(at),
    }
}

/// The mute button over `encoder`, held: on the layers' pages, the layer of
/// that encoder off or on.
pub fn page_hold(page: usize, encoder: u32) {
    if page <= LAYERS_3 {
        let n = encoder as usize % LAYERS;
        set_muted(n, !muted(n));
        show_muted(n);
    }
}

/// The mutes' lamps on a page: both buttons of a muted layer.
pub fn page_mutes(page: usize) -> u32 {
    if page <= LAYERS_3 { (MUTED.load(Relaxed) & 0xf) * 0x11 } else { 0 }
}

fn show_muted(n: usize) {
    quiet(1500);
    dialog(layer_title(n).get(), if muted(n) { b"SPENTO" } else { b"ACCESO" });
}

fn sampler_look(at: usize) {
    let n = chosen();
    match at {
        0 => show_source(n),
        1 => show_channel(n),
        2 if slots::mode(n) != slots::LIVE => dialog(layer_title(n).get(), b"NON E' VIVO"),
        2 => dialog(
            Text::new().put(b"CONGELA ").number(n as u32 + 1).get(),
            if slots::frozen(n) { b"SI" } else { b"NO" },
        ),
        3 if slots::mode(n) == slots::TAKING => show_taking(n),
        3 => dialog(Text::new().put(b"PRENDI ").number(n as u32 + 1).get(), super::TO_THE_RIGHT),
        4 => dialog(Text::new().put(b"SALVA ").number(n as u32 + 1).get(), super::TO_THE_RIGHT),
        5 => show_section(n),
        6 => show_input(),
        _ => dialog(b"CONGELA TUTTI", if (0..LAYERS).any(slots::frozen) { b"SI" } else { b"NO" }),
    }
}

fn show_channel(n: usize) {
    dialog(
        Text::new().put(b"INGRESSO ").number(n as u32 + 1).get(),
        Text::new().put(b"CANALE ").number(source(n).input + 1).get(),
    );
}

/// Where the piece of a long file starts.
fn show_section(n: usize) {
    let source = source(n);
    if source.kind != slots::FILE || slots::seconds(n).saturating_sub(6) / 5 == 0 {
        return dialog(b"SEZIONE", b"FILE CORTO");
    }
    let s = source.section * 5;
    dialog(
        b"SEZIONE DA",
        Text::new().number(s / 60).put(b":").put(&[text::digit(s % 60 / 10), text::digit(s % 10)]).get(),
    );
}

fn move_value(index: usize, delta: i32) {
    let top = u32::from(TOP[index % COUNT]);
    let v = u32::from(value(index));
    let to = if top < 40 { text::choose(v, delta, top + 1) } else { text::slide(v, text::hurry(delta, top), top as i32) };
    set_value(index, to);
    show::show(index);
}

fn sampler_turn(at: usize, delta: i32) {
    let n = chosen();
    let right = delta > 0;
    match at {
        0 => {
            CHOSEN.store(text::choose(n as u32, delta, LAYERS as u32), Relaxed);
            show_source(chosen());
        }
        1 => {
            let before = source(n);
            let input = text::choose(before.input, delta, 8);
            ASKED_AT[n].store(now(), Relaxed);
            set_source(n, Source { input, ..before });
            if before.kind != slots::CHANNEL {
                slots::set_input(n, input);
            }
            show_channel(n);
        }
        2 if slots::mode(n) == slots::LIVE => freeze(n, right),
        2 => dialog(layer_title(n).get(), b"NON E' VIVO"),
        3 if right => {
            take(n, true);
            show_taking(n);
        }
        3 => take(n, false),
        4 if right => {
            if save_take(n) {
                let busy = unsafe { rec_mode.read() } != 0;
                dialog(b"SALVO PRESA", if busy { b"ALLO STOP" } else { b"..." });
            } else {
                dialog(layer_title(n).get(), b"NIENTE PRESA");
            }
        }
        5 => {
            let before = source(n);
            let last = slots::seconds(n).saturating_sub(6) / 5;
            if before.kind == slots::FILE && last > 0 {
                let section = text::slide(before.section, delta, last.min(SECTION_LAST) as i32);
                if section != before.section {
                    ASKED_AT[n].store(now(), Relaxed);
                    set_source(n, Source { section, ..before });
                }
            }
            show_section(n);
        }
        6 => {
            INPUT_DB.store(text::slide(INPUT_DB.load(Relaxed), delta, INPUT_LAST as i32), Relaxed);
            BANK.mark();
            show_input();
        }
        7 => {
            freeze_all(right);
            dialog(b"DAL VIVO", if right { b"CONGELATI" } else { b"VIVI" });
        }
        _ => {}
    }
}

fn show_taking(n: usize) {
    dialog(Text::new().put(b"PRENDO ").number(n as u32 + 1).get(), Text::new().tenths(slots::tenths(n)).put(b" S").get());
}

/// While a take runs: how long it is. True if the display is busy with it.
pub fn follow_take() -> bool {
    let Some(n) = (0..LAYERS).find(|&n| slots::mode(n) == slots::TAKING) else { return false };
    let fifths = slots::tenths(n) / 2 + 1;
    if TOLD.swap(fifths, Relaxed) != fifths {
        show_taking(n);
    }
    true
}

/// On AUX 1 with the presets: it is for playing.
fn turn_hold(on: bool) {
    set_setting(0, u32::from(on));
    super::octo::show_hold(on);
}

/// From the menu: HOLD, MIDI channel, outputs, pads.
pub fn set_setting(which: u32, row: u32) {
    match which {
        0 => keys::set_hold(row != 0),
        1 => keys::set_channel(row.min(keys::ALL)),
        2 => OUTPUTS.store(row.min(2), Relaxed),
        _ => PADS.store(row.min(1), Relaxed),
    }
    BANK.mark();
}

pub fn outputs() -> u32 {
    OUTPUTS.load(Relaxed)
}

pub fn pads_play() -> u32 {
    PADS.load(Relaxed)
}

/// The outputs need the SUB OUT's switch on SUB-MIX, and it is on MASTER.
pub fn wants_sub_mix() -> bool {
    outputs() == 2 && unsafe { (SUB_OUT_SWITCH as *const u32).read_volatile() } != 0
}

// ---------------------------------------------------------------- the editor

/// The values in their stored order, the layers' sounds and how they are.
pub fn report(out: &mut Block) {
    (0..COUNT).for_each(|i| out.byte(u32::from(value(i))));
    for n in 0..LAYERS {
        let source = source(n);
        out.word(source.word());
        out.word(source.hash);
    }
    (0..LAYERS).for_each(|n| out.byte(slots::mode(n)));
    out.byte(MUTED.load(Relaxed));
    out.byte((0..LAYERS).fold(0, |bits, n| bits | u32::from(slots::frozen(n)) << n));
    out.byte(TO_SAVE.load(Relaxed));
    for n in 0..LAYERS {
        out.half(slots::tenths(n));
        out.half(slots::seconds(n));
    }
    out.byte(OUTPUTS.load(Relaxed));
    out.byte(PADS.load(Relaxed));
    out.byte(INPUT_DB.load(Relaxed));
    out.byte(chosen() as u32);
    let (bpm, clock) = tempo_now();
    out.half(bpm | u32::from(clock) << 15);
    out.half(files::count() as u32);
}

/// Layer `n` plays another sound. Of a take only the channel of the next one
/// can change.
pub fn give_source(n: usize, words: [u32; 2]) {
    if n >= LAYERS {
        return;
    }
    let (before, to) = (source(n), Source::from(words[0], words[1]));
    let to = match to.kind {
        slots::TAKE if before.kind != slots::TAKE => return,
        slots::TAKE => Source { input: to.input, ..before },
        _ => to,
    };
    ASKED_AT[n].store(now(), Relaxed);
    set_source(n, to);
    if to.kind != slots::CHANNEL {
        slots::set_input(n, to.input);
    }
    if (to.kind, to.hash) != (before.kind, before.hash) {
        set_muted(n, false);
    }
}

/// What the editor asks besides values and presets. A layer's orders have its
/// number in the low bits, 16 = on.
pub fn order(what: u32, value: u32) {
    let (n, on) = ((value & 0xf) as usize % LAYERS, value & 0x10 != 0);
    match what {
        3 => OUTPUTS.store(value.min(2), Relaxed),
        4 => PADS.store(value.min(1), Relaxed),
        5 => INPUT_DB.store(value.min(INPUT_LAST), Relaxed),
        6 => set_muted(n, on),
        7 => slots::freeze(n, on && slots::mode(n) == slots::LIVE),
        8 => take(n, on),
        9 => {
            save_take(n);
        }
        10 => CHOSEN.store(n as u32, Relaxed),
        _ => {}
    }
}

/// What the display says after `order`.
pub fn show_order(what: u32, value: u32) {
    let n = (value & 0xf) as usize % LAYERS;
    match what {
        3 if wants_sub_mix() => dialog(b"SUB OUT", b"METTI SUB-MIX"),
        3 => dialog(
            b"USCITE",
            [b"STEREO SU 8" as &[u8], b"MASTER + AUX", b"MASTER + SUB"].get(outputs() as usize).copied().unwrap_or(b"-"),
        ),
        4 => dialog(b"PAD", if pads_play() != 0 { b"STRATI" } else { b"NORMALI" }),
        5 => show_input(),
        6 => show_muted(n),
        7 => dialog(layer_title(n).get(), if slots::frozen(n) { b"CONGELATO" } else { b"DAL VIVO" }),
        _ => {}
    }
}

fn show_input() {
    let db = INPUT_DB.load(Relaxed) as i32 - 12;
    dialog(b"LIVELLO INGR.", Text::new().signed(db).put(b" DB").get());
}

// ---------------------------------------------------------------- presets

const VALUE_WORDS: usize = COUNT / 4;
/// Name 3 words, values 13, two a layer, 1 used.
const WORDS: usize = 3 + VALUE_WORDS + 2 * LAYERS + 1;
const _: () = assert!(WORDS <= presets::WORDS);
#[unsafe(link_section = ".data.octo")]
static TABLE: [AtomicU32; presets::COUNT * WORDS] = [const { AtomicU32::new(0) }; presets::COUNT * WORDS];

#[unsafe(link_section = ".data.octo")]
pub static BANK: Bank = Bank {
    table: &TABLE,
    words: WORDS,
    name_words: 3,
    magic: u32::from_le_bytes(*b"GRNA"),
    stem: b"GRANA",
    nouns: [b"PRESET ", b" SUONI", b"1 SUONO"],
    take: |words| {
        pack(words, value, source);
        // A take kept only here goes on the card with its preset.
        for n in 0..LAYERS {
            save_take(n);
        }
    },
    give,
    busy: || TO_SAVE.load(Relaxed) != 0,
    settings: || {
        let packed = OUTPUTS.load(Relaxed) | PADS.load(Relaxed) << 8 | INPUT_DB.load(Relaxed) << 16;
        [u32::from(keys::hold()), keys::channel(), packed, 0]
    },
    set: |[hold, channel, packed, _]| {
        keys::set_hold(hold != 0);
        keys::set_channel(channel.min(keys::ALL));
        OUTPUTS.store((packed & 0xff).min(2), Relaxed);
        PADS.store((packed >> 8 & 0xff).min(1), Relaxed);
        INPUT_DB.store((packed >> 16 & 0xff).min(INPUT_LAST), Relaxed);
    },
    fill,
    state: State::NEW,
};

fn pack(words: &mut [u32], values: impl Fn(usize) -> u8, sources: impl Fn(usize) -> Source) {
    let (numbers, sounds) = words.split_at_mut(words.len().min(VALUE_WORDS));
    for (n, to) in numbers.iter_mut().enumerate() {
        *to = u32::from_le_bytes([0, 1, 2, 3].map(|i| values(4 * n + i)));
    }
    for (n, pair) in sounds.chunks_exact_mut(2).enumerate() {
        let source = sources(n);
        (pair[0], pair[1]) = (source.word(), source.hash);
    }
}

fn give(words: &[u32]) {
    let word = |n: usize| words.get(n).copied().unwrap_or(0);
    // The other engines start from their own knobs again.
    KNOWN.store(0, Relaxed);
    for (n, (cell, top)) in VALUES.iter().zip(TOP).enumerate() {
        cell.store((word(n / 4) >> (8 * (n % 4))) as u8 & 0xff, Relaxed);
        if cell.load(Relaxed) > top {
            cell.store(top, Relaxed);
        }
    }
    for n in 0..LAYERS {
        set_source(n, Source::from(word(VALUE_WORDS + 2 * n), word(VALUE_WORDS + 2 * n + 1)));
    }
    MUTED.store(0, Relaxed);
}

fn fill(bank: &Bank) -> usize {
    for (n, (name, values, sources)) in factory::FACTORY.iter().enumerate() {
        let source = |i: usize| match &sources[i % LAYERS] {
            factory::Source::Nothing => Source::from(slots::NOTHING, 0),
            factory::Source::Live(input) => Source { kind: slots::CHANNEL, input: *input, ..Source::from(0, 0) },
            factory::Source::File(name) => {
                Source { kind: slots::FILE, folder: files::COMMON, hash: files::hash_of(name), ..Source::from(0, 0) }
            }
        };
        bank.make(n, *name, |words| pack(words, |i| values[i % COUNT], source));
    }
    // The first one, if its sound is on the card; else one that needs none.
    let there = files::File::find(files::COMMON, files::hash_of(b"GRANA VOCI.WAV")).is_some();
    if there { 0 } else { factory::ALIVE }
}
