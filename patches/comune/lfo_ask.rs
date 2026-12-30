//! What the instruments' patch asks of the LFOs, which aux-stereo has:
//! `mixer_apply_channel_parameter(DIALOG_MAGIC, LFOS, 0, address, what)`. The
//! editor's port and the page with its picture are the instruments' own; the menu's
//! two lines are aux-stereo's, which asks for the page with `OPEN`.
//!
//! An LFO is one word, as `Lfo` in aux-stereo packs it; `NOT_KEPT` is one a
//! scene leaves as it is.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub const LFOS: u32 = 0x10d;
/// The other way round: the page of LFO `what`, from the menu.
pub const OPEN: u32 = 0x10e;

// `what`.
/// At `address` a `Report`: the two LFOs now, then those of scenes A-D.
pub const REPORT: u32 = 0;
/// Three words: scene (4 = now), which one, the LFO.
pub const PUT: u32 = 1;
/// A `Knob`: where the ring is, in `row`.
pub const ROW: u32 = 2;
/// A `Knob`: turned by `delta`; `lfo` may be the other one then. What to say.
pub const TURN: u32 = 3;
/// A `Knob`: only what to say.
pub const LOOK: u32 = 4;
/// A `Sight` of LFO `lfo`.
pub const SIGHT: u32 = 5;

pub const NOW: u32 = 4;
pub const NOT_KEPT: u32 = u32::MAX;
pub type Report = [u32; 10];
/// Ended by a zero.
pub type Words = [u8; 24];

#[repr(C)]
pub struct Knob {
    pub lfo: u32,
    pub encoder: u32,
    pub delta: i32,
    pub row: u32,
    pub title: Words,
    pub value: Words,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sight {
    pub lfo: u32,
    /// 0-5, as the encoder has them.
    pub shape: u32,
    /// 0-100.
    pub depth: u32,
    /// Whole cycles so far, and where it is in this one.
    pub cycles: u32,
    pub phase: f32,
    /// The wave now, -1 to 1.
    pub wave: f32,
    /// What it moves, how fast, and why it would not be heard.
    pub target: Words,
    pub rate: Words,
    pub missing: Words,
}

pub fn words(text: &[u8]) -> Words {
    let mut out = [0; 24];
    for (to, from) in out.iter_mut().take(23).zip(text) {
        *to = *from;
    }
    out
}

pub fn ended(words: &Words) -> &[u8] {
    let end = words.iter().position(|&c| c == 0).unwrap_or(0);
    words.get(..end).unwrap_or(b"")
}
