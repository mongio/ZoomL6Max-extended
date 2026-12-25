//! The web editor's messages, `F0 52 00 00 4D command ... F7`: whole bytes packed
//! seven at a time, the ring where they wait for the instruments' task, and the
//! block of values that is sent again when it changes. Nothing of the firmware
//! is here: the host tests use it as it is.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU8, AtomicU32, Ordering::*};

/// Our function number: the stock code knows 2B, 31, 45, 46, 52, 53 and 67.
pub const OURS: u8 = 0x4d;
const OPENING: [u8; 5] = [0xf0, 0x52, 0, 0, OURS];
/// A transfer to USB is 256 bytes at most, and a message goes in one.
pub const LONGEST: usize = 240;

/// A message on its way out.
pub struct Out {
    bytes: [u8; LONGEST],
    len: usize,
}

impl Out {
    pub fn new(command: u8) -> Self {
        let mut out = Self { bytes: [0; LONGEST], len: 0 };
        for byte in OPENING {
            out.put(byte);
        }
        out.plain(u32::from(command))
    }

    fn put(&mut self, byte: u8) {
        // One place is kept for the end.
        if self.len < LONGEST - 1 {
            if let Some(to) = self.bytes.get_mut(self.len) {
                *to = byte;
                self.len += 1;
            }
        }
    }

    /// Up to 127.
    pub fn plain(mut self, value: u32) -> Self {
        self.put((value & 0x7f) as u8);
        self
    }

    /// Fourteen bits, the low seven first.
    pub fn wide(self, value: u32) -> Self {
        self.plain(value).plain(value >> 7)
    }

    /// Whole bytes, the last thing of a message: seven of them follow one with
    /// their high bits, the first one's in bit 6.
    pub fn packed(mut self, bytes: impl Iterator<Item = u8>) -> Self {
        let mut at = 0;
        for (n, byte) in bytes.enumerate() {
            let place = n % 7;
            if place == 0 {
                at = self.len;
                self.put(0);
            }
            if let Some(high) = self.bytes.get_mut(at) {
                *high |= (byte >> 7) << (6 - place);
            }
            self.put(byte & 0x7f);
        }
        self
    }

    pub fn end(&mut self) -> &[u8] {
        if let Some(to) = self.bytes.get_mut(self.len) {
            *to = 0xf7;
        }
        self.bytes.get(..=self.len).unwrap_or(&[])
    }
}

/// The bytes `packed` was made of.
pub fn unpacked(packed: &[u8]) -> impl Iterator<Item = u8> + '_ {
    packed.chunks(8).flat_map(|eight| {
        let (high, low) = eight.split_first().map_or((0, eight), |(high, low)| (*high, low));
        low.iter().enumerate().map(move |(n, byte)| byte & 0x7f | (high << (n + 1) & 0x80))
    })
}

const ROOM: usize = 1024;

/// Messages from the port's own task to the instruments' one, each after its
/// length.
pub struct Queue {
    bytes: [AtomicU8; ROOM],
    written: AtomicU32,
    read: AtomicU32,
}

impl Queue {
    pub const NEW: Self =
        Self { bytes: [const { AtomicU8::new(0) }; ROOM], written: AtomicU32::new(0), read: AtomicU32::new(0) };

    fn cell(&self, at: u32) -> &AtomicU8 {
        &self.bytes[at as usize % ROOM]
    }

    /// False without room: the editor asks again.
    pub fn push(&self, message: &[u8]) -> bool {
        let at = self.written.load(Relaxed);
        let taken = at.wrapping_sub(self.read.load(Acquire)) as usize;
        if message.len() > 255 || taken + message.len() + 1 > ROOM {
            return false;
        }
        self.cell(at).store(message.len() as u8, Relaxed);
        for (n, byte) in message.iter().enumerate() {
            self.cell(at.wrapping_add(1 + n as u32)).store(*byte, Relaxed);
        }
        self.written.store(at.wrapping_add(1 + message.len() as u32), Release);
        true
    }

    pub fn pop<'a>(&self, to: &'a mut [u8; 256]) -> Option<&'a [u8]> {
        let at = self.read.load(Relaxed);
        if at == self.written.load(Acquire) {
            return None;
        }
        let length = self.cell(at).load(Relaxed);
        for (n, byte) in to.iter_mut().take(usize::from(length)).enumerate() {
            *byte = self.cell(at.wrapping_add(1 + n as u32)).load(Relaxed);
        }
        self.read.store(at.wrapping_add(1 + u32::from(length)), Release);
        to.get(..usize::from(length))
    }
}

/// What the editor shows, as one row of bytes, the low ones first.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Block {
    bytes: [u8; Self::ROOM],
    len: usize,
}

impl Block {
    pub const ROOM: usize = 168;
    pub const NEW: Self = Self { bytes: [0; Self::ROOM], len: 0 };

    pub fn byte(&mut self, value: u32) {
        if let Some(to) = self.bytes.get_mut(self.len) {
            *to = value as u8;
            self.len += 1;
        }
    }

    pub fn half(&mut self, value: u32) {
        self.byte(value);
        self.byte(value >> 8);
    }

    pub fn word(&mut self, value: u32) {
        self.half(value);
        self.half(value >> 16);
    }

    pub fn get(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or(&[])
    }
}
