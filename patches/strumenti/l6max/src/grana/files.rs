//! The samples of the card, from the list the pads use: the files of
//! SOUND_PAD/COMUNE and PAD1-PAD4 in one alphabetical list (pad-per-scena keeps
//! it in the stock list's memory). GRANA only reads it.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::super::presets::path;
use super::super::text::Text;
use crate::rust::prelude::*;

/// Folders 0-3 are PAD1-PAD4.
pub const COMMON: u32 = 4;
const MOST: usize = 1000;
const NODE: usize = 0x214;
const NODE_NAME: usize = 0x2a4;
const NODE_ATTRIBUTE: usize = 0x4b0;
const HEAD_COUNT: usize = 0x12;
const NAME_MAX: usize = 200;
pub const PATH: usize = 240;

static PAD: [u16; 18] = path(b"A:\\SOUND_PAD\\PAD1");
static COMMON_PATH: [u16; 20] = path(b"A:\\SOUND_PAD\\COMUNE");

fn list() -> *const u8 {
    sound_pad_file_lists.address() as *const u8
}

pub fn count() -> usize {
    let n = unsafe { list().add(HEAD_COUNT).cast::<i16>().read_volatile() };
    if n < 0 { 0 } else { (n as usize).min(MOST) }
}

/// One file of the card.
#[derive(Clone, Copy)]
pub struct File(usize);

fn lower(c: u16) -> u16 {
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&c) { c + 32 } else { c }
}

/// A number for a name, capitals or not.
pub const fn hash_of(name: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    let mut i = 0;
    while i < name.len() {
        hash = (hash ^ name[i].to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}

impl File {
    /// The `index`-th file in the shown order.
    pub fn at(index: usize) -> Option<Self> {
        if index >= count() {
            return None;
        }
        let slot = unsafe { file_list_slot(list(), index as i32) };
        (slot >= 0 && (slot as usize) < MOST).then_some(Self(slot as usize))
    }

    /// The file a preset or a layer remembers: in its folder, or any other
    /// with that name.
    pub fn find(folder: u32, hash: u32) -> Option<Self> {
        let mut other = None;
        for slot in 0..count() {
            let file = Self(slot);
            if file.hash() == hash {
                if file.folder() == folder {
                    return Some(file);
                }
                other = other.or(Some(file));
            }
        }
        other
    }

    pub fn index(self) -> usize {
        unsafe { file_list_order(list(), self.0 as i32) }.max(0) as usize
    }

    pub fn folder(self) -> u32 {
        let attribute = unsafe { list().add(NODE_ATTRIBUTE + NODE * self.0).cast::<u32>().read_volatile() };
        (attribute >> 8 & 0xff).min(COMMON)
    }

    pub fn letters(self) -> impl Iterator<Item = u16> {
        let name = unsafe { list().add(NODE_NAME + NODE * self.0) } as *const u16;
        (0..NAME_MAX).map(move |i| unsafe { name.add(i).read_volatile() }).take_while(|&c| c != 0)
    }

    pub fn hash(self) -> u32 {
        self.letters().fold(0x811c_9dc5, |hash, c| (hash ^ u32::from(lower(c))).wrapping_mul(0x0100_0193))
    }

    /// The name as the display writes it, without ".WAV".
    pub fn title(self) -> Text {
        let length = self.letters().count();
        let end = if length > 4 && self.letters().nth(length - 4) == Some(u16::from(b'.')) { length - 4 } else { length };
        let mut text = Text::new();
        for c in self.letters().take(end) {
            let c = match c {
                0x20..=0x7e => (c as u8).to_ascii_uppercase(),
                _ => b'_',
            };
            let known = c.is_ascii_alphanumeric() || b" -+.,_()&'#%".contains(&c);
            text = text.put(&[if known { c } else { b'_' }]);
        }
        text
    }

    pub fn path(self) -> [u16; PATH] {
        path_in(self.folder(), self.letters())
    }
}

/// Folder and name, NUL-terminated.
pub fn path_in(folder: u32, name: impl Iterator<Item = u16>) -> [u16; PATH] {
    let mut out = [0; PATH];
    let pad = [u16::from(b'1') + folder as u16];
    let (folder, last): (&[u16], &[u16]) =
        if folder >= COMMON { (&COMMON_PATH[..19], &[]) } else { (&PAD[..16], &pad) };
    let slash = [u16::from(b'\\')];
    let whole = folder.iter().chain(last).chain(&slash).copied().chain(name);
    for (to, from) in out[..PATH - 1].iter_mut().zip(whole) {
        *to = from;
    }
    out
}
