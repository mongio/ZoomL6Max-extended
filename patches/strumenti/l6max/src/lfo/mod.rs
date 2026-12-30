//! The page of the two LFOs (1.47): the LFOs are aux-stereo's, their knobs, words and
//! picture come here (`comune/lfo_ask.rs`), so that the page is like the others:
//! its picture, the mute buttons that say what is under them, HIGH held.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::grana::screen::{publish, said, wanted};
use super::lfo_ask::{self, Knob, Sight, ended};
use super::text::{DIALOG_MAGIC, dialog};
use super::{now, paper, quiet};
use crate::rust::prelude::*;

#[path = "view.rs"]
mod view;
use view::{PAST, Top, draw};

/// HIGH, as the mixer numbers its modes.
pub const MODE: u32 = 0;
/// The one the page was on last.
#[unsafe(link_section = ".data.octo")]
static LAST: AtomicU32 = AtomicU32::new(0);

pub fn last() -> usize {
    LAST.load(Relaxed) as usize & 1
}

pub fn set_last(n: usize) {
    LAST.store(n as u32 & 1, Relaxed);
}

pub fn ask(what: u32, at: u32) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, lfo_ask::LFOS, 0, at as i32, what) };
}

fn knob(what: u32, n: usize, encoder: u32, delta: i32) -> Knob {
    let mut knob = Knob { lfo: n as u32, encoder, delta, row: 0, title: [0; 24], value: [0; 24] };
    ask(what, &raw mut knob as u32);
    // Written behind the compiler's back.
    unsafe { (&raw const knob).read_volatile() }
}

pub fn row(n: usize, encoder: u32) -> u32 {
    knob(lfo_ask::ROW, n, encoder, 0).row
}

/// The LFO to show then: the last encoder goes from one to the other.
pub fn turn(n: usize, encoder: u32, delta: i32) -> usize {
    let knob = knob(lfo_ask::TURN, n, encoder, delta);
    tell(&knob);
    knob.lfo as usize & 1
}

pub fn look(n: usize, encoder: u32) {
    tell(&knob(lfo_ask::LOOK, n, encoder, 0));
}

fn tell(knob: &Knob) {
    quiet(1500);
    dialog(ended(&knob.title), ended(&knob.value));
}

pub fn show_page(n: usize) {
    quiet(1500);
    dialog(b" ", if n == 0 { b"LFO 1" } else { b"LFO 2" });
}

fn sight(n: usize) -> Sight {
    let nothing = [0; 24];
    let mut sight =
        Sight { lfo: n as u32, shape: 0, depth: 0, cycles: 0, phase: 0.0, wave: 0.0, target: nothing, rate: nothing, missing: nothing };
    ask(lfo_ask::SIGHT, &raw mut sight as u32);
    unsafe { (&raw const sight).read_volatile() }
}

/// Between two pictures.
const EVERY_MS: u32 = 50;

/// The task's part.
pub struct Viewer {
    told_at: u32,
    drawn_at: u32,
    /// CASUALE's last values, and which LFO and cycle the last one is of.
    past: [f32; PAST],
    of: (u32, u32),
}

impl Viewer {
    pub const NEW: Self = Self { told_at: 0, drawn_at: 0, past: [0.0; PAST], of: (u32::MAX, 0) };

    /// Every 20 ms: the LFO whose page has the encoders.
    pub unsafe fn step(&mut self, shown: Option<usize>) {
        let Some(n) = shown else { return };
        unsafe { wanted(&mut self.told_at) };
        let at = now();
        if at.wrapping_sub(self.drawn_at) < EVERY_MS {
            return;
        }
        self.drawn_at = at;
        let (own, other) = (sight(n), sight(n ^ 1));
        if self.of.0 != own.lfo {
            self.past = [own.wave; PAST];
        } else if self.of.1 != own.cycles {
            self.past.copy_within(1.., 0);
        }
        self.of = (own.lfo, own.cycles);
        if let Some(newest) = self.past.last_mut() {
            *newest = own.wave;
        }
        let (mut name, mut words) = ([0; 24], [0; 24]);
        let top = if said(&mut name, &mut words) { Top::Said(ended(&name), ended(&words)) } else { Top::State };
        unsafe { publish(|dots| draw(dots, &top, &own, &other, &self.past)) };
    }
}
