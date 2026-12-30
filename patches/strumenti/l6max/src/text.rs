//! Texts in the knob dialog and values of rings (as patches/comune/page.rs).
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::{edit, grana, grana_page, lfo_page, octo_page, seq_page};
use crate::rust::prelude::*;

/// efx-loader answers `mixer_apply_channel_parameter` on this channel.
pub const DIALOG_MAGIC: u32 = 0x4c46_4f31;

/// Up to 23 characters each; about 12 fit the value line. On the pages
/// with a picture they go into the picture, which nothing covers.
pub fn dialog(title: &[u8], value: &[u8]) {
    // The meter's page has no picture while GRANA is out.
    let page = edit::active();
    if page.and_then(seq_page).is_some() || page.and_then(lfo_page).is_some() || page.is_some_and(octo_page) || page.and_then(grana_page).is_some_and(|page| page != grana::SETUP || grana::on()) {
        return grana::say(title, value);
    }
    unsafe {
        mixer_apply_channel_parameter(
            DIALOG_MAGIC,
            title.as_ptr() as u32,
            title.len() as u32,
            value.as_ptr() as i32,
            value.len() as u32,
        )
    };
}

/// Ring row 0-44 of `value` in 0..=last.
pub fn row(value: u32, last: u32) -> u32 {
    let last = last.max(1);
    (value.min(last) * 44 + last / 2) / last
}

pub fn choose(value: u32, delta: i32, count: u32) -> u32 {
    if delta > 0 { (value + 1).min(count - 1) } else { value.saturating_sub(1) }
}

pub fn slide(value: u32, delta: i32, max: i32) -> u32 {
    (value as i32 + delta.max(-100).min(100)).max(0).min(max) as u32
}

/// More for fast turns when there are many values.
pub fn hurry(delta: i32, last: u32) -> i32 {
    let fast = delta > 1 || delta < -1;
    match last {
        _ if !fast => delta,
        0..64 => delta,
        64..150 => delta.saturating_mul(2),
        _ => delta.saturating_mul(3),
    }
}

/// A short text built in place.
pub struct Text {
    bytes: [u8; 23],
    len: usize,
}

impl Text {
    pub fn new() -> Self {
        Self { bytes: [0; 23], len: 0 }
    }
    pub fn put(mut self, text: &[u8]) -> Self {
        for &byte in text {
            if let Some(slot) = self.bytes.get_mut(self.len) {
                *slot = byte;
                self.len += 1;
            }
        }
        self
    }
    /// Up to four digits.
    pub fn number(mut self, value: u32) -> Self {
        let value = value.min(9999);
        for unit in [1000, 100, 10, 1] {
            if value >= unit || unit == 1 {
                self = self.put(&[digit(value / unit)]);
            }
        }
        self
    }
    /// With its sign, unless it is zero.
    pub fn signed(self, value: i32) -> Self {
        let text = match value {
            0 => self,
            1.. => self.put(b"+"),
            _ => self.put(b"-"),
        };
        text.number(value.unsigned_abs())
    }
    /// `value` tenths, the last one only if it says something.
    pub fn tenths(self, value: u32) -> Self {
        let text = self.number(value / 10);
        if value % 10 == 0 { text } else { text.put(b".").put(&[digit(value)]) }
    }
    /// `value` hundredths, always both.
    pub fn hundredths(self, value: u32) -> Self {
        self.number(value / 100).put(b".").put(&[digit(value / 10), digit(value)])
    }
    pub fn get(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or(b"")
    }
}

pub fn digit(value: u32) -> u8 {
    b'0' + (value % 10) as u8
}
