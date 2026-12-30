//! Where the filters of the channels are: the instruments' patch, which has them,
//! says it with `mixer_apply_channel_parameter(DIALOG_MAGIC, FILTERS, 0,
//! address, 0)`, which writes the address of `Filters` at `address`.
//!
//! The effects' patch keeps the knobs with the scenes, the LFOs move them.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::AtomicU32;

pub const FILTERS: u32 = 0x10c;
pub const CHANNELS: usize = 8;
/// In `knobs`, over the place 0-127: the channel has its filter.
pub const USED: u32 = 0x80;

#[repr(C)]
pub struct Filters {
    /// The switch of all of them.
    pub on: AtomicU32,
    pub knobs: [AtomicU32; CHANNELS],
    /// What the LFOs add, `f32` bits.
    pub moves: [AtomicU32; CHANNELS],
}
