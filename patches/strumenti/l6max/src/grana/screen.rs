//! GRANA's picture on the mixer's display, while GRANA has the encoders. The
//! instruments' task draws it ten times a second (`view.rs`); the knob dialog
//! (knob-dialog, changed by toolkit.patch) keeps it on its own layer, in place of its
//! big values. What GRANA has to say goes into the picture's band. The sequencer
//! (`seq/screen.rs`) shows its own through the same functions.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::text::{DIALOG_MAGIC, Text};
use super::super::{LOAD, PERIOD, now};
use super::engine::{self, LAYERS, Sight};
use super::paper::{Dots, HEIGHT, WIDTH};
use super::view::{Band, COLUMNS, Picture, Shape, Slot, State, column, draw};
use super::{BANK, SAMPLER, chosen, muted, page_title, show, slots, value};
use crate::rust::prelude::*;

/// The knob dialog's layer.
const LAYER: u32 = 4;
const MESSAGE: u32 = 0x104;
/// How long a value stays in the band.
const SAID_MS: u32 = 1400;
/// Columns looked at in a step of the task, 20 ms.
const COLUMNS_A_STEP: usize = 24;

// The task's.
#[unsafe(link_section = ".data.octo")]
static mut DOTS: Dots = [0; WIDTH * HEIGHT / 8];
#[unsafe(link_section = ".data.octo")]
static mut SHAPES: [Shape; LAYERS] = [[[0; 2]; COLUMNS]; LAYERS];
/// As the display wants it: eight dots a word, the high byte opaque, the low
/// one black. Whose it is, READY says.
#[unsafe(link_section = ".data.octo")]
static mut SCREEN: [u16; WIDTH * HEIGHT / 8] = [0xffff; WIDTH * HEIGHT / 8];

macro_rules! cells {
    ($($(#[$note:meta])* $name:ident = $value:expr;)*) => {$(
        $(#[$note])*
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    /// There is a picture to show.
    WANTED = 0;
    READY = DRAWING;
    /// The display's task asked for it at this tick.
    ASKED_AT = 0;
    /// The band has something new: before any other text.
    NEWS = 0;
    /// The words in the band: when, and odd while they change.
    SAID_AT = 0;
    TURN = 0;
}
// SCREEN is being drawn, is what the display has, is new, is on its way there.
const DRAWING: u32 = 0;
const SHOWN: u32 = 1;
const NEW: u32 = 2;
const GOING: u32 = 3;

/// Name and value, 24 letters each, ended by a zero.
#[unsafe(link_section = ".data.octo")]
static SAID: [AtomicU32; 12] = [const { AtomicU32::new(0) }; 12];

/// Into the band, for a moment.
pub fn say(name: &[u8], value: &[u8]) {
    let turn = TURN.load(Relaxed);
    if turn & 1 != 0 || TURN.compare_exchange(turn, turn + 1, AcqRel, Acquire).is_err() {
        // Somebody else is writing.
        return;
    }
    for (half, text) in SAID.chunks_exact(6).zip([name, value]) {
        for (n, word) in half.iter().enumerate() {
            let letter = |i: usize| if 4 * n + i < 23 { text.get(4 * n + i).copied().unwrap_or(0) } else { 0 };
            word.store(u32::from_le_bytes([0, 1, 2, 3].map(letter)), Relaxed);
        }
    }
    SAID_AT.store(now().max(1), Relaxed);
    TURN.store(turn.wrapping_add(2), Release);
    NEWS.store(1, Release);
}

/// What was said, if it is still time.
pub fn said(name: &mut [u8; 24], value: &mut [u8; 24]) -> bool {
    let turn = TURN.load(Acquire);
    let at = SAID_AT.load(Relaxed);
    if turn & 1 != 0 || at == 0 || now().wrapping_sub(at) >= SAID_MS {
        return false;
    }
    for (half, text) in SAID.chunks_exact(6).zip([name, value]) {
        for (four, word) in text.chunks_exact_mut(4).zip(half) {
            for (to, from) in four.iter_mut().zip(word.load(Relaxed).to_le_bytes()) {
                *to = from;
            }
        }
    }
    TURN.load(Acquire) == turn
}

pub fn ended(text: &[u8; 24]) -> &[u8] {
    let end = text.iter().position(|&c| c == 0).unwrap_or(0);
    text.get(..end).unwrap_or(b"")
}

/// Nobody has a picture.
pub fn nothing() {
    WANTED.store(0, Release);
    NEWS.store(0, Relaxed);
}

/// Somebody has: the dialog is told who draws, if it does not ask.
pub unsafe fn wanted(told_at: &mut u32) {
    let at = now();
    WANTED.store(1, Release);
    if at.wrapping_sub(ASKED_AT.load(Relaxed)) > 1000 && at.wrapping_sub(*told_at) > 300 {
        *told_at = at;
        unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, MESSAGE, 0, painter as *const () as usize as i32, 0) };
    }
}

/// Draw a new one, unless the last is just on its way to the display.
pub unsafe fn publish(draw: impl FnOnce(&mut Dots)) -> bool {
    let ready = READY.load(Acquire);
    if ready == GOING || READY.compare_exchange(ready, DRAWING, AcqRel, Acquire).is_err() {
        return false;
    }
    let dots = unsafe { &mut *core::ptr::addr_of_mut!(DOTS) };
    draw(dots);
    let mut new = ready == NEW;
    let screen = unsafe { &mut *core::ptr::addr_of_mut!(SCREEN) };
    for (to, from) in screen.iter_mut().zip(dots.iter()) {
        let word = 0xff00 | u16::from(!from);
        new |= *to != word;
        *to = word;
    }
    READY.store(if new { NEW } else { SHOWN }, Release);
    true
}

/// What a layer's columns were made from.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Made {
    mode: u32,
    generation: u32,
    frames: u32,
}

/// The task's part.
pub struct Viewer {
    hidden: bool,
    drawn_at: u32,
    told_at: u32,
    load: u32,
    load_at: u32,
    made: [Option<Made>; LAYERS],
    /// The next column to make, and the last one a live sound went through.
    next: [usize; LAYERS],
    live: [usize; LAYERS],
}

impl Viewer {
    pub const NEW: Self = Self {
        hidden: true,
        drawn_at: 0,
        told_at: 0,
        load: 0,
        load_at: 0,
        made: [None; LAYERS],
        next: [0; LAYERS],
        live: [0; LAYERS],
    };

    /// Every 20 ms: `page` is the one of GRANA that has the encoders, if it is
    /// GRANA that shows itself.
    pub unsafe fn step(&mut self, page: Option<usize>, sight: Sight) {
        let Some(page) = page else {
            self.hidden = true;
            return;
        };
        let at = now();
        if self.hidden {
            // The live sounds went on in the meantime.
            self.hidden = false;
            self.made = [None; LAYERS];
        }
        unsafe { wanted(&mut self.told_at) };
        let shapes = unsafe { &mut *core::ptr::addr_of_mut!(SHAPES) };
        let mut left = COLUMNS_A_STEP;
        for (n, shape) in shapes.iter_mut().enumerate() {
            self.look(n, shape, &mut left);
        }
        if at.wrapping_sub(self.drawn_at) < 90 {
            return;
        }
        if READY.load(Acquire) == GOING {
            return;
        }
        self.drawn_at = at;
        if at.wrapping_sub(self.load_at) >= 1000 {
            self.load_at = at;
            self.load = (LOAD.load(Relaxed) + 5) / 10;
        }

        let slots: [Slot; LAYERS] = core::array::from_fn(|n| {
            let alone = page != SAMPLER || n == chosen();
            let mode = slots::mode(n);
            Slot {
                state: match mode {
                    _ if !alone => State::Empty,
                    slots::SAMPLE => State::Sample,
                    slots::LIVE if slots::frozen(n) => State::Frozen,
                    slots::LIVE => State::Live,
                    slots::TAKING => State::Taking,
                    _ => State::Empty,
                },
                muted: muted(n),
                frames: slots::span(n),
                write: slots::written(n),
            }
        });
        let picture = unsafe { Picture::of(sight, &slots, at / 256 % 2 == 0) };
        let (mut name, mut words) = ([0; 24], [0; 24]);
        let preset = BANK.name_now();
        let processor = Text::new().put(b"CPU ").number(self.load).put(b"%");
        let loading = match slots::loading() {
            Some((n, percent)) => Text::new().put(b"CARICO ").number(n as u32 + 1).put(b" ").number(percent).put(b"%"),
            None => Text::new(),
        };
        let band = if said(&mut name, &mut words) {
            Band::Said(ended(&name), ended(&words))
        } else {
            let right = if !loading.get().is_empty() {
                loading.get()
            } else if PERIOD.load(Relaxed) < 100_000 {
                b""
            } else {
                processor.get()
            };
            Band::Still([[page_title(page), show::engine_name(value(engine::ENGINE))], [preset.get(), right]])
        };
        unsafe { publish(|dots| draw(dots, &picture, shapes, &band, loading.get())) };
    }

    /// Bring a layer's columns up to date, a few at a time.
    fn look(&mut self, n: usize, shape: &mut Shape, left: &mut usize) {
        let mode = slots::mode(n);
        if n >= LAYERS || mode == slots::EMPTY {
            return;
        }
        let frames = slots::span(n);
        let made = Some(Made { mode, generation: slots::generation(n), frames });
        if self.made[n] != made {
            self.made[n] = made;
            self.next[n] = 0;
            self.live[n] = 0;
            *shape = [[0; 2]; COLUMNS];
        }
        let sample = |i: usize| slots::sample(n, i);
        let mut make = |c: usize| {
            if let Some(to) = shape.get_mut(c) {
                *to = column(c, frames as usize, sample);
            }
        };
        let here = (slots::written(n) as usize * COLUMNS / frames.max(1) as usize).min(COLUMNS - 1);
        // Of a take only what is there.
        let all = if mode == slots::TAKING { here } else { COLUMNS };
        while self.next[n] < all && *left > 0 {
            make(self.next[n]);
            self.next[n] += 1;
            *left -= 1;
        }
        if mode == slots::LIVE {
            for _ in 0..4 {
                make(self.live[n]);
                if self.live[n] == here {
                    break;
                }
                self.live[n] = (self.live[n] + 1) % COLUMNS;
            }
        }
    }
}

/// Called by the knob dialog in the display's own task: 0 asks if there is a
/// picture (1), even in place of a text (3); 1 shows it if it changed, 2 in
/// any case, and the answer is whether it is there.
unsafe extern "C" fn painter(what: u32) -> u32 {
    ASKED_AT.store(now(), Relaxed);
    if WANTED.load(Acquire) == 0 {
        return 0;
    }
    if what == 0 {
        return if NEWS.load(Acquire) != 0 { 3 } else { 1 };
    }
    let ready = READY.load(Acquire);
    let go = ready == NEW || (what == 2 && ready == SHOWN);
    if !go || READY.compare_exchange(ready, GOING, AcqRel, Acquire).is_err() {
        return u32::from(what == 1);
    }
    let command = GuiBitmapCommand {
        opcode: 0,
        pixels: core::ptr::addr_of!(SCREEN).cast(),
        layer: LAYER,
        x: 0,
        y: 0,
        right: WIDTH as u32,
        bottom: HEIGHT as u32,
        source_right: WIDTH as u32,
        reserved: 0,
    };
    unsafe {
        // They come back when the display's task has done. White stays white on
        // a layer until it is cleared; nothing is seen before `gui_publish`.
        gui_clear_layer_rect(LAYER, 0, 0, WIDTH as u32, HEIGHT as u32);
        gui_display_command(&command);
        gui_publish(0);
    }
    NEWS.store(0, Release);
    READY.store(SHOWN, Release);
    1
}
