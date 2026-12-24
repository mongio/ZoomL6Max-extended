//! SysEx longer than 256 bytes from MIDI IN to USB (L6max Extended).
//!
//! The stock parser of MIDI IN hands a long SysEx over in blocks of 256
//! bytes through the ring of USB cable 0. The task that empties the ring
//! (`UsbMidiSendMsg`) notes "inside a SysEx" only when it finds more than 256
//! bytes waiting. A block that has just come in is exactly 256, so the note
//! stays off: the following blocks start with a data byte, are taken for
//! strays and thrown away, and the final F7 stays at the head of the ring,
//! where nothing removes it. From then on MIDI IN gives nothing to USB, until
//! the USB cable is unplugged.
//!
//! Here the note is set from what is really sent, right before each block
//! goes out: on after a SysEx without its end, off after F7 or when another
//! message cuts the SysEx short. Everything else stays stock; messages that
//! fit in one block take the same way as before.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use crate::rust::prelude::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[unsafe(link_section = ".data.sysex_lunghi")]
static INSIDE: AtomicU32 = AtomicU32::new(0);

/// What the task is about to send from the ring of MIDI IN.
#[function_call_pre_hook(usb_midi_endpoint_send, at = 0x8005_cc7c)]
pub unsafe fn sysex_block(_cable: u32, data: *const u8, length: u32) {
    let mut inside = INSIDE.load(Relaxed);
    for i in 0..(length.min(256) as usize) {
        match unsafe { data.add(i).read() } {
            0xf0 => inside = 1,
            // Data, and the real-time messages allowed inside a SysEx.
            0..=0x7f | 0xf8..=0xff => {}
            _ => inside = 0,
        }
    }
    INSIDE.store(inside, Relaxed);
    unsafe { usb_midi_din_inside_sysex.write(inside as u8) };
}
