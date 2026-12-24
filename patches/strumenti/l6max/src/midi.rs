//! MIDI IN (TRS) and USB for the instrument that is on.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::Ordering::*;

use super::text::{Text, dialog};
use super::{GRANA, INSTRUMENT, OCTO, grana, octo};
use crate::rust::prelude::*;

/// Channel setting: 0 none, 1-16, 17 all.
pub const ALL: u32 = 17;

pub fn show_channel(channel: u32) {
    let value = Text::new();
    let value = match channel {
        0 => value.put(b"SPENTO"),
        ALL => value.put(b"TUTTI"),
        n => value.number(n),
    };
    dialog(b"CANALE MIDI", value.get());
}

/// A channel message for channel setting `wanted`: true if it is exactly that
/// channel. With "all", controls may well be the mixer's.
pub fn ours(wanted: u32, status: u32) -> Option<bool> {
    if wanted == 0 || !(0x80..0xf0).contains(&status) {
        return None;
    }
    let exact = wanted == (status & 0x0f) + 1;
    (exact || wanted == ALL).then_some(exact)
}

unsafe fn read(message_at: *const u8) -> bool {
    let byte = |n: usize| u32::from(unsafe { message_at.add(4 + n).read() });
    let (status, a, b) = (byte(0), byte(1) & 0x7f, byte(2) & 0x7f);
    match INSTRUMENT.load(Relaxed) {
        OCTO => octo::keys::message(status, a, b),
        GRANA => grana::keys::message(status, a, b),
        _ => false,
    }
}

/// The mixer's own MIDI control: what is the instrument's goes no further, so
/// its keys do not start the sound pads.
#[function_entry_hook(midi_in)]
pub unsafe fn octo_midi_in(message: *const u8) {
    if INSTRUMENT.load(Relaxed) != 0 && unsafe { read(message) } {
        return hook_done();
    }
    hook_continue(message)
}

/// MIDI IN, right after its parser: whatever the mixer's MIDI settings say.
/// A little after the places of midi-in-mixer and Looper (one hook each); all ways
/// of the stock code meet here with the message still whole.
#[function_offset_hook(
    midi_uart_rcv_msg_task,
    at = 0x23e,
    displaced_len = 4,
    guard_sha256 = "5a39e968ae1510752ffcdac1f22ceff1b4764c6148598fdedbaa0a1f9b915afb"
)]
pub unsafe fn octo_din() {
    if INSTRUMENT.load(Relaxed) != 0 && (2..=3).contains(&unsafe { midi_message_length.read() }) {
        unsafe { read(midi_message_buffer.address() as *const u8) };
    }
    hook_continue()
}
