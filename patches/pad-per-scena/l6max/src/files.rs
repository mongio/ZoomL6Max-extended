//! One list of samples for the four pads (L6max Extended 0.9).
//!
//! The stock firmware keeps a list per pad folder (SOUND_PAD/PAD1-PAD4), so a
//! pad only sees its own folder. Here the first of those lists holds the files
//! of the common folder, SOUND_PAD/COMUNE, and of the four pad folders, and
//! every pad works on it: in Sound Assign each pad can take any sample. The
//! list keeps its stock limit, 1000 files in all.
//!
//! Each entry remembers its folder in spare bits of its attribute word.
//! Recordings with REC + pad still go to the pad's own folder; the stock code
//! reads the folders again after them.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::ptr::{addr_of_mut, null};
use core::sync::atomic::{AtomicU32, Ordering::*};

use super::PADS;
use super::table::{basename, len16, lower, utf16};
use crate::rust::prelude::*;

/// Folders 0-3 are PAD1-PAD4.
pub const COMMON: u32 = 4;
const FOLDERS: u32 = 5;
pub const NO_FOLDER: u32 = 0xff;

const FILES: usize = 1000;
const NODE: usize = 0x214;
const COUNT: usize = 0x12;
const NODE_NAME: usize = 0x2a4;
const NODE_ATTRIBUTE: usize = 0x4b0;
const FOLDER_SHIFT: u32 = 8;
/// Longest path, in UTF-16 units, as the stock code checks it.
const PATH_MAX: usize = 260;

static PATTERN: [u16; 4] = utf16(b"*.*");
static ANY: [u16; 1] = [0];
static ROOT: [u16; 13] = utf16(b"A:\\SOUND_PAD");
static COMMON_PATH: [u16; 20] = utf16(b"A:\\SOUND_PAD\\COMUNE");
static PAD_PATHS: [[u16; 18]; PADS] = [
    utf16(b"A:\\SOUND_PAD\\PAD1"),
    utf16(b"A:\\SOUND_PAD\\PAD2"),
    utf16(b"A:\\SOUND_PAD\\PAD3"),
    utf16(b"A:\\SOUND_PAD\\PAD4"),
];
/// Attribute mask of the stock pad lists: plain files.
const ATTRIBUTES: u32 = 0x2021;

#[repr(C)]
struct PathBuffer([u16; PATH_MAX + 1]);
#[unsafe(link_section = ".data.pad_per_scena")]
static mut PATH: PathBuffer = PathBuffer([0; PATH_MAX + 1]);
/// Nonzero while the stock restore puts files on the pads.
#[unsafe(link_section = ".data.pad_per_scena")]
static RESTORING: AtomicU32 = AtomicU32::new(0);
/// Files in the list, for the emulator's checks.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.pad_per_scena")]
pub static PAD_FILES: AtomicU32 = AtomicU32::new(0);

/// Nonzero = the stock lists, one per pad (for comparisons).
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.pad_per_scena")]
pub static PAD_FILES_STOCK: AtomicU32 = AtomicU32::new(0);

fn stock() -> bool {
    PAD_FILES_STOCK.load(Relaxed) != 0
}

fn list() -> *mut u8 {
    sound_pad_file_lists.address() as *mut u8
}

pub fn count() -> usize {
    let n = unsafe { list().add(COUNT).cast::<i16>().read_volatile() };
    if n < 0 { 0 } else { (n as usize).min(FILES) }
}

fn node_name(slot: usize) -> *const u16 {
    unsafe { list().add(NODE_NAME + NODE * slot) as *const u16 }
}

fn node_attribute(slot: usize) -> *mut u32 {
    unsafe { list().add(NODE_ATTRIBUTE + NODE * slot) as *mut u32 }
}

fn node_folder(slot: usize) -> u32 {
    let attribute = unsafe { node_attribute(slot).read_volatile() };
    attribute >> FOLDER_SHIFT & 0xff
}

/// The storage slot of the `index`-th file in the shown order.
fn slot(index: i32) -> Option<usize> {
    if index < 0 || index as usize >= count() {
        return None;
    }
    let slot = unsafe { file_list_slot(list(), index) };
    (slot >= 0 && (slot as usize) < FILES).then_some(slot as usize)
}

/// Full path of a folder, NUL-terminated.
fn folder_path(folder: u32) -> *const u16 {
    match PAD_PATHS.get(folder as usize) {
        Some(path) => path.as_ptr(),
        None => COMMON_PATH.as_ptr(),
    }
}

/// The folder a pad's stored path is in, or NO_FOLDER.
pub unsafe fn folder_of(path: *const u16) -> u32 {
    let whole = len16(path);
    let name = unsafe { basename(path) }.len();
    let parent = whole.saturating_sub(name + 1);
    (0..FOLDERS)
        .find(|&folder| {
            let candidate = folder_path(folder);
            len16(candidate) == parent
                && (0..parent).all(|i| unsafe { lower(*candidate.add(i)) == lower(*path.add(i)) })
        })
        .unwrap_or(NO_FOLDER)
}

fn same_name(a: *const u16, b: *const u16) -> bool {
    for i in 0..=PATH_MAX {
        let (x, y) = unsafe { (*a.add(i), *b.add(i)) };
        if lower(x) != lower(y) {
            return false;
        }
        if x == 0 {
            return true;
        }
    }
    false
}

/// The position in the shown order of file `name`: the one in `folder` if it
/// is there, or any other with that name; -1 without.
pub fn find(folder: u32, name: *const u16) -> i32 {
    let mut found = None;
    for slot in 0..count() {
        if same_name(node_name(slot), name) {
            if node_folder(slot) == folder {
                found = Some(slot);
                break;
            }
            found = found.or(Some(slot));
        }
    }
    found.map_or(-1, |slot| unsafe { file_list_order(list(), slot as i32) } as i32)
}

/// Read the five folders into the one list, sorted by name.
unsafe fn scan() {
    unsafe {
        sound_pad_current_list.write(list() as u32);
        let header = [PATTERN.as_ptr() as u32, ATTRIBUTES, (PATH_MAX - (COMMON_PATH.len() - 1)) as u32];
        file_list_reset(list(), header.as_ptr());
        // The common folder: made here the first time, so it is there to be
        // filled from the computer.
        fs_create_directory(ROOT.as_ptr(), fs_directory_defaults(), 0);
        fs_create_directory(COMMON_PATH.as_ptr(), fs_directory_defaults(), 0);
        for folder in (0..FOLDERS).rev() {
            let before = count();
            file_list_append(list(), folder_path(folder), null(), ANY.as_ptr(), 1);
            for slot in before..count() {
                let attribute = node_attribute(slot);
                attribute.write_volatile(attribute.read_volatile() & 0xff | folder << FOLDER_SHIFT);
            }
        }
        // The other three lists are not used any more.
        for pad in 1..PADS {
            file_list_reset(list().add(pad * 0x820c0), header.as_ptr());
        }
        sound_pad_current_list.write(list() as u32);
        if count() > 1 {
            sound_pad_sort_current_list();
        }
        PAD_FILES.store(count() as u32, Relaxed);
    }
}

#[function_entry_hook(sound_pad_scan_folders)]
pub unsafe fn pad_files_scan() {
    if stock() {
        return hook_continue();
    }
    unsafe { scan() };
    hook_done()
}

#[function_entry_hook(sound_pad_file_count)]
pub unsafe fn pad_files_count(pad: u32) -> i16 {
    if stock() {
        return hook_continue(pad);
    }
    hook_done(count() as i16)
}

#[function_entry_hook(sound_pad_file_index)]
pub unsafe fn pad_files_index(pad: u32, name: *const u16) -> i16 {
    if stock() {
        return hook_continue(pad, name);
    }
    // Same name in several folders: the one the pad has, or its own folder's.
    let stored = unsafe { sound_pad_settings_path(pad & 3) };
    let folder = if same_name(unsafe { basename(stored) }.as_ptr(), name) {
        unsafe { folder_of(stored) }
    } else {
        pad
    };
    hook_done(find(folder, name) as i16)
}

#[function_entry_hook(sound_pad_file_name)]
pub unsafe fn pad_files_name(pad: u32, index: u32) -> *const u16 {
    if stock() {
        return hook_continue(pad, index);
    }
    hook_done(slot(index as u16 as i16 as i32).map_or(ANY.as_ptr(), node_name))
}

#[function_entry_hook(sound_pad_file_path)]
pub unsafe fn pad_files_path(pad: u32, index: u32) -> *const u16 {
    if stock() {
        return hook_continue(pad, index);
    }
    let buffer = unsafe { &mut (*addr_of_mut!(PATH)).0 };
    let mut out = buffer.iter_mut();
    if let Some(slot) = slot(index as u16 as i16 as i32) {
        let folder = folder_path(node_folder(slot));
        let name = node_name(slot);
        let (a, b) = (len16(folder), len16(name));
        if a + 1 + b <= PATH_MAX {
            let mut put = |c: u16| {
                if let Some(o) = out.next() {
                    *o = c;
                }
            };
            for i in 0..a {
                put(unsafe { *folder.add(i) });
            }
            put(b'\\' as u16);
            for i in 0..b {
                put(unsafe { *name.add(i) });
            }
        }
    }
    if let Some(end) = out.next() {
        *end = 0;
    }
    hook_done(addr_of_mut!(PATH) as *const u16)
}

/// The stock restore gives a pad without a file the first good one of its
/// list. That stays the pad's own folder: files of the others are refused
/// here, unless it is the one the pad had.
#[function_entry_hook(sound_pad_restore_all)]
pub unsafe fn pad_files_restore() -> u32 {
    RESTORING.fetch_add(1, AcqRel);
    let action = hook_continue();
    RESTORING.fetch_sub(1, AcqRel);
    action
}

#[function_entry_hook(sound_pad_validate_file)]
pub unsafe fn pad_files_validate(path: *const u16, pad: u32, index: u32) -> i32 {
    if RESTORING.load(Acquire) != 0 {
        if let Some(slot) = slot(index as i32) {
            let folder = node_folder(slot);
            let stored = unsafe { sound_pad_settings_path(pad & 3) };
            let had = folder == unsafe { folder_of(stored) }
                && same_name(unsafe { basename(stored) }.as_ptr(), node_name(slot));
            if folder != pad && !had {
                return hook_done(1);
            }
        }
    }
    hook_continue(path, pad, index)
}
