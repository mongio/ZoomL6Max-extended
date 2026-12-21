//! Pad per scena: each mixer scene keeps its own four sound-pad files.
//!
//! - Saving a scene (holding SCENE A-D, or any stock path through
//!   `scene_save`) also stores the files assigned to the four pads.
//! - Recalling a scene (`scene_recall`: SCENE buttons, Program Change) puts
//!   those files back on the pads through the stock assignment worker, as the
//!   Zoom editor does.
//!
//! The table lives in `A:\SOUND_PAD\SCENEPAD.TXT` on the card, a fixed-size
//! text file (one line per scene and pad, "-" = leave the pad as it is).
//! Menu > Sound Pad > "Pad per scena" > Acceso / Spento switches the feature,
//! saved with config-loader; it starts on.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::ptr::addr_of_mut;

use crate::rust::config::Config;
use crate::rust::prelude::*;

config_keys! {
    namespace "pad-per-scena";
    ENABLED: bool = { id: 1, schema: 1, default: true };
}

menu_items! {
    SOUND_PAD => "Pad per scena" => submenu;
    SUBMENU => "Acceso" => action(switch_on);
    SUBMENU => "Spento" => action(switch_off);
}

const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

const SCENES: usize = 4;
const PADS: usize = 4;
/// Longest stored file name, in UTF-16 units (and UTF-8 bytes in the file).
const NAME_LEN: usize = 60;
/// Marks a slot that leaves the pad untouched.
const UNTOUCHED: u16 = 0xffff;

const HEADER: &[u8] = b"# L6max Extended - pad per scena. A1..D4 = scena A-D, pad 1-4. '-' = non cambiare\r\n";
/// "A1=" + name + CR LF.
const LINE_LEN: usize = 3 + NAME_LEN + 2;
const FILE_LEN: usize = HEADER.len() + SCENES * PADS * LINE_LEN;

const fn utf16<const N: usize>(text: &[u8]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < text.len() {
        out[i] = text[i] as u16;
        i += 1;
    }
    out
}
static FILE_PATH: [u16; 27] = utf16(b"A:\\SOUND_PAD\\SCENEPAD.TXT");

#[repr(C)]
struct State {
    loaded: bool,
    names: [[[u16; NAME_LEN + 1]; PADS]; SCENES],
    buffer: [u8; FILE_LEN],
}

#[unsafe(link_section = ".data.pad_per_scena")]
static mut STATE: State = State {
    loaded: false,
    names: [[[UNTOUCHED; NAME_LEN + 1]; PADS]; SCENES],
    buffer: [0; FILE_LEN],
};

fn enabled() -> bool {
    unsafe { Config::connect() }
        .and_then(|config| ENABLED.read(&config))
        .unwrap_or(true)
}

fn set(on: bool) -> u32 {
    let result = unsafe { Config::connect() }.and_then(|config| {
        ENABLED.stage(&config, on)?;
        config.request_save()
    });
    unsafe { gui_notification_show(if result.is_ok() { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

unsafe extern "C" fn switch_on() -> u32 {
    set(true)
}

unsafe extern "C" fn switch_off() -> u32 {
    set(false)
}

// ---------------------------------------------------------------- text file
// Written without slicing or indexing that could panic: the payload may not
// carry panic messages.

/// UTF-16 (BMP) to UTF-8 into `out`; false when it does not fit.
fn encode(name: &[u16], out: &mut [u8]) -> bool {
    let mut it = out.iter_mut();
    for &c in name {
        if c == 0 {
            break;
        }
        let c = c as u32;
        let mut put = |b: u8| match it.next() {
            Some(slot) => {
                *slot = b;
                true
            }
            None => false,
        };
        let ok = if c < 0x80 {
            put(c as u8)
        } else if c < 0x800 {
            put(0xc0 | (c >> 6) as u8) && put(0x80 | (c & 0x3f) as u8)
        } else {
            put(0xe0 | (c >> 12) as u8) && put(0x80 | ((c >> 6) & 0x3f) as u8) && put(0x80 | (c & 0x3f) as u8)
        };
        if !ok {
            return false;
        }
    }
    true
}

/// UTF-8 to UTF-16 (BMP), NUL-terminated; false when malformed or too long.
fn decode(text: &[u8], out: &mut [u16; NAME_LEN + 1]) -> bool {
    let mut bytes = text.iter().copied();
    let mut slots = out.iter_mut();
    while let Some(b) = bytes.next() {
        let b = b as u32;
        let c = if b < 0x80 {
            b
        } else if b & 0xe0 == 0xc0 {
            let Some(b1) = bytes.next() else { return false };
            ((b & 0x1f) << 6) | (b1 as u32 & 0x3f)
        } else if b & 0xf0 == 0xe0 {
            let (Some(b1), Some(b2)) = (bytes.next(), bytes.next()) else { return false };
            ((b & 0x0f) << 12) | ((b1 as u32 & 0x3f) << 6) | (b2 as u32 & 0x3f)
        } else {
            return false;
        };
        match slots.next() {
            Some(slot) => *slot = c as u16,
            None => return false,
        }
    }
    // Keep the last slot for the terminator.
    match slots.next() {
        Some(slot) => {
            *slot = 0;
            true
        }
        None => false,
    }
}

fn trim(mut s: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = s {
        if *first == b' ' || *first == b'\r' || *first == b'\t' {
            s = rest;
        } else {
            break;
        }
    }
    while let [rest @ .., last] = s {
        if *last == b' ' || *last == b'\r' || *last == b'\t' {
            s = rest;
        } else {
            break;
        }
    }
    s
}

fn slot(state: &mut State, scene: usize, pad: usize) -> Option<&mut [u16; NAME_LEN + 1]> {
    state.names.get_mut(scene)?.get_mut(pad)
}

unsafe fn load(state: &mut State) {
    if state.loaded {
        return;
    }
    state.loaded = true;
    let Ok(mut file) = (unsafe { File::open_read(FILE_PATH.as_ptr()) }) else {
        return;
    };
    let read = unsafe { file.read(&mut state.buffer) };
    let _ = unsafe { file.close() };
    let Ok(count) = read else { return };
    // Read-only view of the buffer while the table is filled.
    let text = unsafe { core::slice::from_raw_parts(state.buffer.as_ptr(), count.min(FILE_LEN)) };
    for line in text.split(|&b| b == b'\n') {
        let [scene, pad, b'=', rest @ ..] = trim(line) else { continue };
        let scene = scene.wrapping_sub(b'A') as usize;
        let pad = pad.wrapping_sub(b'1') as usize;
        let value = trim(rest);
        let Some(slot) = slot(state, scene, pad) else { continue };
        if value == b"-" || !decode(value, slot) {
            slot[0] = UNTOUCHED;
        }
    }
}

unsafe fn store(state: &mut State) -> bool {
    let mut out = state.buffer.iter_mut();
    for &b in HEADER {
        if let Some(slot) = out.next() {
            *slot = b;
        }
    }
    for scene in 0..SCENES {
        for pad in 0..PADS {
            let mut line = [b' '; LINE_LEN];
            line[0] = b'A' + scene as u8;
            line[1] = b'1' + pad as u8;
            line[2] = b'=';
            line[LINE_LEN - 2] = b'\r';
            line[LINE_LEN - 1] = b'\n';
            let name = state.names.get(scene).and_then(|s| s.get(pad));
            let written = match name {
                Some(name) if name[0] != UNTOUCHED => {
                    let (_, field) = line.split_at_mut(3);
                    let (field, _) = field.split_at_mut(NAME_LEN);
                    encode(name, field)
                }
                _ => false,
            };
            if !written {
                for b in line.iter_mut().skip(3).take(NAME_LEN) {
                    *b = b' ';
                }
                line[3] = b'-';
            }
            for &b in line.iter() {
                if let Some(slot) = out.next() {
                    *slot = b;
                }
            }
        }
    }
    let Ok(mut file) = (unsafe { File::create(FILE_PATH.as_ptr()) }) else {
        return false;
    };
    let written = unsafe { file.write_all(&state.buffer) };
    let closed = unsafe { file.close() };
    written.is_ok() && closed.is_ok()
}

// ---------------------------------------------------------------- pads

fn len16(p: *const u16) -> usize {
    let mut n = 0;
    while n < 300 && unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    n
}

/// The file name part of a pad path (after the last backslash).
unsafe fn basename<'a>(path: *const u16) -> &'a [u16] {
    let all = unsafe { core::slice::from_raw_parts(path, len16(path)) };
    let mut name = all;
    let mut rest = all;
    while let [first, tail @ ..] = rest {
        if *first == b'\\' as u16 {
            name = tail;
        }
        rest = tail;
    }
    name
}

fn lower(c: u16) -> u16 {
    if (b'A' as u16..=b'Z' as u16).contains(&c) { c + 32 } else { c }
}

/// Same file name, without case as on FAT.
fn same(name: &[u16], stored: &[u16; NAME_LEN + 1]) -> bool {
    let mut a = stored.iter().take_while(|&&c| c != 0);
    let mut b = name.iter();
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(&x), Some(&y)) if lower(x) == lower(y) => {}
            _ => return false,
        }
    }
}

unsafe fn apply_scene(state: &State, scene: usize) {
    let Some(names) = state.names.get(scene) else { return };
    for (pad, wanted) in names.iter().enumerate() {
        let pad = pad as u32;
        if wanted[0] == UNTOUCHED {
            continue;
        }
        let current = unsafe { basename(sound_pad_settings_path(pad)) };
        if wanted[0] == 0 {
            if !current.is_empty() {
                // Clear the pad, as the editor does.
                unsafe { sound_pad_assign_request(2, core::ptr::null(), pad, 0, 0, 0) };
            }
            continue;
        }
        if same(current, wanted) {
            continue;
        }
        let index = unsafe { sound_pad_file_index(pad, wanted.as_ptr()) };
        if index < 0 {
            continue; // the file is not on the card any more
        }
        unsafe {
            if sound_pad_playing(pad) != 0 {
                sound_pad_stop(pad);
            }
            // The file path comes back in a shared buffer that the next pad
            // reuses: keep it in the pad's settings slot and queue from there.
            let path = sound_pad_file_path(pad, index as u32);
            sound_pad_store_path(pad, path);
            let count = sound_pad_file_count(pad);
            sound_pad_assign_request(0, sound_pad_settings_path(pad), pad, index as u32, count as u32, 1);
        }
    }
}

unsafe fn remember_scene(state: &mut State, scene: usize) {
    for pad in 0..PADS {
        let name = unsafe { basename(sound_pad_settings_path(pad as u32)) };
        let Some(slot) = slot(state, scene, pad) else { continue };
        if name.len() > NAME_LEN {
            slot[0] = UNTOUCHED;
            continue;
        }
        let mut out = slot.iter_mut();
        for &c in name {
            if let Some(s) = out.next() {
                *s = c;
            }
        }
        if let Some(s) = out.next() {
            *s = 0;
        }
    }
}

#[function_entry_hook(scene_recall)]
pub unsafe fn pad_per_scena_recall(index: u32) -> i32 {
    // The stock recall runs first; then the pads follow the scene.
    let action = hook_continue(index);
    let result = match &action {
        crate::rust::EntryHookAction::Continue(v) | crate::rust::EntryHookAction::Done(v) => *v,
    };
    if result == 0 && (index as usize) < SCENES && enabled() && unsafe { fs_ready() } != 0 {
        let state = unsafe { &mut *addr_of_mut!(STATE) };
        unsafe {
            load(state);
            apply_scene(state, index as usize);
        }
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn pad_per_scena_save(index: u32) {
    let action = hook_continue(index);
    if (index as usize) < SCENES && enabled() && unsafe { fs_ready() } != 0 {
        let state = unsafe { &mut *addr_of_mut!(STATE) };
        unsafe {
            load(state);
            remember_scene(state, index as usize);
            store(state);
        }
    }
    action
}
