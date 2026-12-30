//! What the web editor asks of the LFOs: the instruments' patch, which has the
//! editor's port, hands it to aux-stereo with
//! `mixer_apply_channel_parameter(DIALOG_MAGIC, LFOS, 0, address, what)`.
//!
//! An LFO is one word, as `Lfo` in aux-stereo packs it; `NOT_KEPT` is one a
//! scene leaves as it is.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub const LFOS: u32 = 0x10d;

// `what`.
/// At `address` a `Report`: the two LFOs now, then those of scenes A-D.
pub const REPORT: u32 = 0;
/// Three words: scene (4 = now), which one, the LFO.
pub const PUT: u32 = 1;

pub const NOW: u32 = 4;
pub const NOT_KEPT: u32 = u32::MAX;
pub type Report = [u32; 10];
