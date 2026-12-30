//! The scene table: per scene and pad, the file name, level and mode, and
//! (0.6) the pad's fade in, fade out and EFX send, (0.9) the file's folder, kept
//! in `A:\SOUND_PAD\SCENEPAD.TXT` (fixed-size text) and applied on recall.
//!
//! Written without slicing or indexing that could panic: the payload may not
//! carry panic messages.

use core::ptr::addr_of_mut;

use super::{
    CHANGE_FADE, CHANGE_RESTART, PADS, alone, enabled, fade_in_ms, fade_out_and_wait, fade_out_ms, pad_playing,
    paused_mode, recall_alone, recall_pad_params, send_percent, set_pause, wait_assignments,
};
use super::files::{self, COMMON, NO_FOLDER};
use super::pad_ask::{self as ask, Ask};
use super::page::{Text, dialog};
use core::sync::atomic::{AtomicU32, Ordering::*};
use crate::firmware::rec_mode;
use crate::rust::prelude::*;

pub(crate) const SCENES: usize = 4;
/// Longest stored file name, in UTF-16 units (and UTF-8 bytes in the file).
const NAME_LEN: usize = 60;
/// Marks a slot that leaves the pad untouched.
const UNTOUCHED: u16 = 0xffff;
/// Level/mode/send "leave as it is".
const KEEP: u8 = 0xff;
/// Fade "leave as it is".
const KEEP16: u16 = 0xffff;
const MAX_FADE_MS: u32 = 5000;
/// Mode 3 = Pausa (stock one-shot underneath).
const MODE_PAUSE: u8 = 3;

const HEADER: &[u8] = b"# L6max Extended - pad per scena. A1..D4 = scena A-D, pad 1-4: cartella/file. '-' = non cambiare. L = livello 0-59, M = modo 0 one-shot 1 loop 2 hold 3 pausa, I/O = fade in/out 0-5000 ms, E = mandata EFX 0-100 %. A U=1 = scena A con i pad uno alla volta, U=0 normale\r\n";
/// Longest folder in front of the name: "COMUNE/".
const PREFIX_LEN: usize = 7;
const FIELD_LEN: usize = PREFIX_LEN + NAME_LEN;
/// "A1=" + folder/name + CR LF.
const LINE_LEN: usize = 3 + FIELD_LEN + 2;
/// "A1 L=49 M=1 I=0100 O=0300 E=050" + CR LF.
const PARAM_LEN: usize = 31 + 2;
/// "A U=1" + CR LF.
const SCENE_LEN: usize = 5 + 2;
const FILE_LEN: usize = HEADER.len() + SCENES * (PADS * (LINE_LEN + PARAM_LEN) + SCENE_LEN);

pub(super) const fn utf16<const N: usize>(text: &[u8]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < text.len() {
        out[i] = text[i] as u16;
        i += 1;
    }
    out
}
static FILE_PATH: [u16; 27] = utf16(b"A:\\SOUND_PAD\\SCENEPAD.TXT");

#[derive(Clone, Copy)]
struct Slot {
    name: [u16; NAME_LEN + 1],
    /// files::COMMON, 0-3 for PAD1-PAD4, or NO_FOLDER (a line of the 0.3-0.8:
    /// the pad's own folder first, then anywhere).
    folder: u8,
    level: u8,
    mode: u8,
    fade_in: u16,
    fade_out: u16,
    send: u8,
}

const EMPTY: Slot = Slot {
    name: [UNTOUCHED; NAME_LEN + 1],
    folder: NO_FOLDER as u8,
    level: KEEP,
    mode: KEEP,
    fade_in: KEEP16,
    fade_out: KEEP16,
    send: KEEP,
};

#[repr(C)]
struct Table {
    slots: [[Slot; PADS]; SCENES],
    /// Pads one at a time (1.0): 1 yes, 0 no, KEEP in tables without it.
    alone: [u8; SCENES],
    buffer: [u8; FILE_LEN],
}

#[unsafe(link_section = ".data.pad_per_scena")]
static mut TABLE: Table = Table { slots: [[EMPTY; PADS]; SCENES], alone: [KEEP; SCENES], buffer: [0; FILE_LEN] };

/// The table belongs to one task at a time: the panel's saves a scene, the pads'
/// own one changes it and does what the editor asks. Nobody keeps it while pads
/// fade.
#[unsafe(link_section = ".data.pad_per_scena")]
static TAKEN: AtomicU32 = AtomicU32::new(0);
/// Changes with the table's file.
#[unsafe(link_section = ".data.pad_per_scena")]
pub(crate) static MARK: AtomicU32 = AtomicU32::new(0);

fn with_table<T>(body: impl FnOnce(&mut Table) -> T) -> T {
    let mut waited = 0;
    // Longer than any card takes; then somebody is lost and the pads go on.
    while TAKEN.compare_exchange(0, 1, AcqRel, Acquire).is_err() && waited < 3000 {
        unsafe { task_delay(2) };
        waited += 2;
    }
    let out = body(unsafe { &mut *addr_of_mut!(TABLE) });
    TAKEN.store(0, Release);
    out
}

/// One at a time, as the scenes have it (KEEP: they do not say). Only to look at.
pub(crate) fn alone_of(scene: usize) -> u8 {
    let all = unsafe { core::ptr::addr_of!(TABLE.alone).read_volatile() };
    all.get(scene).copied().unwrap_or(KEEP)
}

// ---------------------------------------------------------------- text

/// UTF-16 (BMP) to UTF-8 into `out`; false when it does not fit.
fn encode(name: &[u16], out: core::slice::IterMut<'_, u8>) -> bool {
    // The line's CR LF stays free.
    let room = out.len().saturating_sub(2);
    let mut it = out.take(room);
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

/// A small decimal number, or `KEEP` for "-" / nothing.
fn number(text: &[u8]) -> u8 {
    let mut value: u32 = 0;
    let mut any = false;
    for &b in text {
        if b.is_ascii_digit() {
            value = value * 10 + (b - b'0') as u32;
            any = true;
            if value > 250 {
                return KEEP;
            }
        } else {
            break;
        }
    }
    if any { value as u8 } else { KEEP }
}

/// A decimal number up to 9999, or `KEEP16` for "-" / nothing.
fn number16(text: &[u8]) -> u16 {
    let mut value: u32 = 0;
    let mut any = false;
    for &b in text {
        if b.is_ascii_digit() {
            value = value * 10 + (b - b'0') as u32;
            any = true;
            if value > 9999 {
                return KEEP16;
            }
        } else {
            break;
        }
    }
    if any { value as u16 } else { KEEP16 }
}

/// Value after `key` ("L=", "M=", "I=", "O=" or "E=") in a parameter line.
fn field<'a>(mut text: &'a [u8], key: u8) -> &'a [u8] {
    while let [first, second, rest @ ..] = text {
        if *first == key && *second == b'=' {
            return rest;
        }
        text = match text {
            [_, rest @ ..] => rest,
            [] => &[],
        };
    }
    &[]
}

const COMMON_PREFIX: &[u8] = b"COMUNE/";

fn upper(b: u8) -> u8 {
    if b.is_ascii_lowercase() { b - 32 } else { b }
}

/// "PAD4/NAME.WAV" or "COMUNE/NAME.WAV" into folder and name; a line
/// without a folder keeps NO_FOLDER.
fn split_folder(value: &[u8]) -> (u8, &[u8]) {
    if let [p, a, d, n @ b'1'..=b'4', b'/' | b'\\', name @ ..] = value {
        if upper(*p) == b'P' && upper(*a) == b'A' && upper(*d) == b'D' {
            return (n - b'1', name);
        }
    }
    let mut rest = value;
    for &want in COMMON_PREFIX {
        match rest {
            [b, tail @ ..] if upper(*b) == want || (want == b'/' && *b == b'\\') => rest = tail,
            _ => return (NO_FOLDER as u8, value),
        }
    }
    (COMMON as u8, rest)
}

fn slot(table: &mut Table, scene: usize, pad: usize) -> Option<&mut Slot> {
    table.slots.get_mut(scene)?.get_mut(pad)
}

/// Read the table again each time (1.0.1): the card may have been changed, or
/// not ready the first time. Without the file what is known stays.
unsafe fn load(table: &mut Table) {
    let Ok(mut file) = (unsafe { File::open_read(FILE_PATH.as_ptr()) }) else {
        return;
    };
    let read = unsafe { file.read(&mut table.buffer) };
    let _ = unsafe { file.close() };
    let Ok(count) = read else { return };
    for slot in table.slots.iter_mut().flatten() {
        *slot = EMPTY;
    }
    table.alone = [KEEP; SCENES];
    // Read-only view of the buffer while the table is filled.
    let text = unsafe { core::slice::from_raw_parts(table.buffer.as_ptr(), count.min(FILE_LEN)) };
    for line in text.split(|&b| b == b'\n') {
        match trim(line) {
            [scene, pad, b'=', rest @ ..] => {
                let scene = scene.wrapping_sub(b'A') as usize;
                let pad = pad.wrapping_sub(b'1') as usize;
                let value = trim(rest);
                let Some(slot) = slot(table, scene, pad) else { continue };
                let (folder, name) = split_folder(value);
                slot.folder = folder;
                // The 0.3-0.8 wrote the stock words for a pad without a sample,
                // and recalling them left the pad as it was: still so.
                if value == b"-"
                    || value == b"NO ASSIGN"
                    || value == b"REMOVE ASSIGN"
                    || !decode(name, &mut slot.name) {
                    slot.name[0] = UNTOUCHED;
                }
            }
            [scene, b' ', b'U', b'=', v @ (b'0' | b'1'), ..] => {
                if let Some(alone) = table.alone.get_mut(scene.wrapping_sub(b'A') as usize) {
                    *alone = v - b'0';
                }
            }
            [scene, pad, b' ', rest @ ..] => {
                let scene = scene.wrapping_sub(b'A') as usize;
                let pad = pad.wrapping_sub(b'1') as usize;
                let Some(slot) = slot(table, scene, pad) else { continue };
                let level = number(field(rest, b'L'));
                let mode = number(field(rest, b'M'));
                slot.level = if level <= 59 { level } else { KEEP };
                slot.mode = if mode <= MODE_PAUSE { mode } else { KEEP };
                // 0.6 fields; tables of the 0.3-0.5 lack them (left as they are).
                let fade_in = number16(field(rest, b'I'));
                let fade_out = number16(field(rest, b'O'));
                let send = number(field(rest, b'E'));
                slot.fade_in = if (fade_in as u32) <= MAX_FADE_MS { fade_in } else { KEEP16 };
                slot.fade_out = if (fade_out as u32) <= MAX_FADE_MS { fade_out } else { KEEP16 };
                slot.send = if send <= 100 { send } else { KEEP };
            }
            _ => {}
        }
    }
}

fn put(out: &mut core::slice::IterMut<'_, u8>, bytes: &[u8]) {
    for &b in bytes {
        if let Some(slot) = out.next() {
            *slot = b;
        }
    }
}

fn digits<const N: usize>(v: u32, keep: bool) -> [u8; N] {
    let mut out = [b'-'; N];
    if !keep {
        let mut v = v;
        for b in out.iter_mut().rev() {
            *b = b'0' + (v % 10) as u8;
            v /= 10;
        }
    }
    out
}

fn two_digits(v: u8) -> [u8; 2] {
    if v == KEEP { *b"--" } else { [b'0' + (v / 10) % 10, b'0' + v % 10] }
}

unsafe fn store(table: &mut Table) -> bool {
    // Read the slots in place while the buffer is written (no 2 KB copy on
    // the caller's stack).
    let slots = unsafe { &*core::ptr::addr_of!(table.slots) };
    let mut out = table.buffer.iter_mut();
    put(&mut out, HEADER);
    for (scene, pads) in slots.iter().enumerate() {
        for (pad, slot) in pads.iter().enumerate() {
            let mut line = [b' '; LINE_LEN];
            line[0] = b'A' + scene as u8;
            line[1] = b'1' + pad as u8;
            line[2] = b'=';
            line[LINE_LEN - 2] = b'\r';
            line[LINE_LEN - 1] = b'\n';
            let written = slot.name[0] != UNTOUCHED && {
                let (_, field) = line.split_at_mut(3);
                // An empty name (pad without a sample) has no folder.
                let folder = if slot.name[0] == 0 { NO_FOLDER as u8 } else { slot.folder };
                let pad_prefix = [b'P', b'A', b'D', b'1' + (folder & 3), b'/'];
                let prefix: &[u8] = match folder {
                    0..=3 => &pad_prefix,
                    f if f as u32 == COMMON => COMMON_PREFIX,
                    _ => b"",
                };
                let mut out = field.iter_mut();
                put(&mut out, prefix);
                encode(&slot.name, out)
            };
            if !written {
                for b in line.iter_mut().skip(3).take(FIELD_LEN) {
                    *b = b' ';
                }
                line[3] = b'-';
            }
            put(&mut out, &line);
        }
    }
    for (scene, pads) in slots.iter().enumerate() {
        for (pad, slot) in pads.iter().enumerate() {
            let level = two_digits(slot.level);
            let mode = if slot.mode == KEEP { b'-' } else { b'0' + slot.mode };
            let fade_in: [u8; 4] = digits(slot.fade_in as u32, slot.fade_in == KEEP16);
            let fade_out: [u8; 4] = digits(slot.fade_out as u32, slot.fade_out == KEEP16);
            let send: [u8; 3] = digits(slot.send as u32, slot.send == KEEP);
            let line: [u8; PARAM_LEN] = [
                b'A' + scene as u8,
                b'1' + pad as u8,
                b' ',
                b'L',
                b'=',
                level[0],
                level[1],
                b' ',
                b'M',
                b'=',
                mode,
                b' ',
                b'I',
                b'=',
                fade_in[0],
                fade_in[1],
                fade_in[2],
                fade_in[3],
                b' ',
                b'O',
                b'=',
                fade_out[0],
                fade_out[1],
                fade_out[2],
                fade_out[3],
                b' ',
                b'E',
                b'=',
                send[0],
                send[1],
                send[2],
                b'\r',
                b'\n',
            ];
            put(&mut out, &line);
        }
    }
    for (scene, &alone) in table.alone.iter().enumerate() {
        let value = if alone == KEEP { b'-' } else { b'0' + (alone & 1) };
        put(&mut out, &[b'A' + scene as u8, b' ', b'U', b'=', value, b'\r', b'\n']);
    }
    let Ok(mut file) = (unsafe { File::create(FILE_PATH.as_ptr()) }) else {
        return false;
    };
    MARK.fetch_add(1, Relaxed);
    let written = unsafe { file.write_all(&table.buffer) };
    let closed = unsafe { file.close() };
    written.is_ok() && closed.is_ok()
}

// ---------------------------------------------------------------- pads

pub(super) fn len16(p: *const u16) -> usize {
    let mut n = 0;
    while n < 300 && unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    n
}

/// The file name of a pad, empty when it has none: the stock settings then
/// hold "NO ASSIGN" or "REMOVE ASSIGN", without a folder.
unsafe fn pad_file<'a>(pad: usize) -> &'a [u16] {
    let path = unsafe { sound_pad_settings_path(pad as u32) };
    let name = unsafe { basename(path) };
    if name.len() == len16(path) { &[] } else { name }
}

/// The file name part of a pad path (after the last backslash).
pub(super) unsafe fn basename<'a>(path: *const u16) -> &'a [u16] {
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

pub(super) fn lower(c: u16) -> u16 {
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

/// Stock mode (0-2) of a pad, as the editor command sets it.
pub(crate) unsafe fn apply_mode(pad: usize, mode: u8) {
    let pad = pad as u32;
    let mode = mode as u32;
    unsafe {
        if sound_pad_mode(pad) as u32 == mode {
            return;
        }
        sound_pad_stop(pad);
        sound_pad_store_mode(pad, mode);
        sound_pad_apply_loop(pad, (mode != 0) as u32);
        sound_pad_apply_mode(pad, mode);
    }
}

unsafe fn apply_level(pad: usize, level: u8) {
    let pad = pad as u32;
    unsafe {
        if sound_pad_level(pad) == level {
            return;
        }
        sound_pad_store_level(pad, level as u32);
        sound_pad_apply_level(pad, level as u32, 1);
    }
}

/// Does recalling this slot change the pad's file?
unsafe fn file_changes(slot: &Slot, pad: usize) -> bool {
    if slot.name[0] == UNTOUCHED {
        return false;
    }
    let current = unsafe { pad_file(pad) };
    if slot.name[0] == 0 {
        return !current.is_empty();
    }
    !same(current, &slot.name)
        || (slot.folder as u32 != NO_FOLDER
            && unsafe { files::folder_of(sound_pad_settings_path(pad as u32)) } != slot.folder as u32)
}

/// Put the slot's file on the pad (stock assignment worker, as the editor).
/// Returns true when an assignment was queued.
unsafe fn apply_file(slot: &Slot, pad: usize) -> bool {
    let pad = pad as u32;
    if slot.name[0] == 0 {
        unsafe { sound_pad_assign_request(2, core::ptr::null(), pad, 0, 0, 0) };
        return false;
    }
    let folder = if slot.folder as u32 == NO_FOLDER { pad } else { slot.folder as u32 };
    let index = files::find(folder, slot.name.as_ptr());
    if index < 0 {
        // The file is not on the card any more: the pad keeps what it has.
        dialog(Text::new().put(b"PAD ").number(pad + 1).get(), b"FILE ASSENTE");
        return false;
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
    true
}

/// Scene worker: change the pads for `scene`.
pub(crate) unsafe fn switch(scene: usize, change: u32) {
    let (pads, alone) = with_table(|table| {
        unsafe { load(table) };
        (table.slots.get(scene).copied(), table.alone.get(scene).copied())
    });
    let Some(pads) = pads else { return };
    match alone {
        Some(v) if v != KEEP => recall_alone(v != 0),
        _ => {}
    }
    unsafe { apply(&pads, 0b1111, change) };
}

/// Pads' own task: the pads of `mask` as their slots say.
unsafe fn apply(pads: &[Slot; PADS], mask: u32, change: u32) {
    let listed = || pads.iter().enumerate().filter(|(pad, _)| mask & 1 << *pad != 0);
    let mut changing = 0u32;
    let mut was_playing = 0u32;
    for (pad, slot) in listed() {
        if unsafe { file_changes(slot, pad) } {
            changing |= 1 << pad;
            if pad_playing(pad) {
                was_playing |= 1 << pad;
            }
        }
    }
    if change == CHANGE_FADE || change == CHANGE_RESTART {
        unsafe { fade_out_and_wait(was_playing) };
    }
    let mut queued = 0u32;
    for (pad, slot) in listed() {
        if slot.level != KEEP {
            unsafe { apply_level(pad, slot.level) };
        }
        if slot.mode != KEEP {
            let pause = slot.mode == MODE_PAUSE;
            if pause != paused_mode(pad) {
                set_pause(pad, pause);
            }
            unsafe { apply_mode(pad, if pause { 0 } else { slot.mode }) };
        }
        // After the fade out of the old scene: its own fades are used for it.
        recall_pad_params(
            pad,
            (slot.fade_in != KEEP16).then_some(slot.fade_in as u32),
            (slot.fade_out != KEEP16).then_some(slot.fade_out as u32),
            (slot.send != KEEP).then_some(slot.send as u32),
        );
        if changing & (1 << pad) != 0 && unsafe { apply_file(slot, pad) } {
            queued |= 1 << pad;
        }
    }
    if change == CHANGE_RESTART {
        let restart = was_playing & queued;
        if restart != 0 {
            unsafe { wait_assignments(restart) };
            for pad in 0..PADS {
                if restart & (1 << pad) != 0 {
                    unsafe { sound_pad_play(pad as u32, 0) };
                }
            }
        }
    }
}

/// Has the scene pads of its own?
pub(crate) unsafe fn has_pads(scene: usize) -> bool {
    with_table(|table| {
        unsafe { load(table) };
        table
            .slots
            .get(scene)
            .is_some_and(|pads| pads.iter().any(|slot| slot.name[0] != UNTOUCHED || slot.level != KEEP))
    })
}

/// After a scene save: remember the pads of that scene and write the file.
pub(crate) unsafe fn remember(scene: usize) {
    with_table(|table| {
        unsafe { load(table) };
        for pad in 0..PADS {
            if let Some(slot) = slot(table, scene, pad) {
                unsafe { current(pad, slot) };
            }
        }
        if let Some(slot) = table.alone.get_mut(scene) {
            *slot = u8::from(alone());
        }
        unsafe { store(table) };
    });
}

/// A pad as it is now.
unsafe fn current(pad: usize, slot: &mut Slot) {
    let name = unsafe { pad_file(pad) };
    let level = unsafe { sound_pad_level(pad as u32) };
    let mode = if paused_mode(pad) { MODE_PAUSE } else { unsafe { sound_pad_mode(pad as u32) } };
    slot.folder = unsafe { files::folder_of(sound_pad_settings_path(pad as u32)) } as u8;
    slot.level = if level <= 59 { level } else { KEEP };
    slot.mode = if mode <= MODE_PAUSE { mode } else { KEEP };
    slot.fade_in = fade_in_ms(pad).min(MAX_FADE_MS) as u16;
    slot.fade_out = fade_out_ms(pad).min(MAX_FADE_MS) as u16;
    slot.send = send_percent(pad).min(100) as u8;
    slot.set_name(name);
}

// ---------------------------------------------------------------- the editor

impl Slot {
    /// One too long leaves the pad as it is.
    fn set_name(&mut self, name: &[u16]) {
        let fits = name.len() <= NAME_LEN;
        let mut letters = name.iter().copied().take_while(|_| fits);
        for to in self.name.iter_mut() {
            *to = letters.next().unwrap_or(0);
        }
        if !fits {
            self.name[0] = UNTOUCHED;
        }
    }

    fn kind(&self) -> u32 {
        match self.name[0] {
            UNTOUCHED => ask::LEAVE,
            0 => ask::EMPTY,
            _ => ask::FILE,
        }
    }

    /// Where its file is in the list, under zero if it is not.
    fn index(&self, pad: usize) -> i32 {
        let folder = if u32::from(self.folder) == NO_FOLDER { pad as u32 } else { u32::from(self.folder) };
        files::find(folder, self.name.as_ptr())
    }
}

fn recording() -> bool {
    unsafe { rec_mode.read() != 0 }
}

/// Pads' own task: what the editor asked.
pub(crate) unsafe fn answer(ask: &mut Ask) {
    let (scene, pad) = (ask.scene as usize, ask.pad as usize);
    ask.result = ask::BAD;
    if (scene >= SCENES && ask.scene != ask::NOW) || pad >= PADS {
        return;
    }
    if ask.what == ask::READ {
        let mut slot = EMPTY;
        if ask.scene == ask::NOW {
            unsafe { current(pad, &mut slot) };
        } else {
            with_table(|table| {
                // The editor goes through a scene from its first pad.
                if pad == 0 && unsafe { fs_ready() } != 0 {
                    unsafe { load(table) };
                }
                if let Some(there) = table.slots.get(scene).and_then(|pads| pads.get(pad)) {
                    slot = *there;
                }
            });
        }
        let small = |v: u8| if v == KEEP { ask::NOTHING } else { u32::from(v) };
        let wide = |v: u16| if v == KEEP16 { ask::NOTHING } else { u32::from(v) };
        ask.kind = slot.kind();
        ask.found = u32::from(ask.kind != ask::FILE || slot.index(pad) >= 0);
        (ask.level, ask.mode, ask.send) = (small(slot.level), small(slot.mode), small(slot.send));
        (ask.fade_in, ask.fade_out) = (wide(slot.fade_in), wide(slot.fade_out));
        ask.folder = if u32::from(slot.folder) == NO_FOLDER { ask::NOTHING } else { u32::from(slot.folder) };
        for (to, from) in ask.name.iter_mut().zip(slot.name) {
            *to = if ask.kind == ask::FILE { from } else { 0 };
        }
        ask.result = ask::DONE;
        return;
    }
    if unsafe { fs_ready() } == 0 {
        ask.result = ask::NO_CARD;
        return;
    }
    // The card is the recorder's.
    if recording() {
        ask.result = ask::RECORDING;
        return;
    }
    let here = enabled() && super::scene_in_force() == Some(ask.scene);
    if ask.what == ask::ALONE {
        if scene >= SCENES {
            return;
        }
        let written = with_table(|table| {
            unsafe { load(table) };
            if let Some(to) = table.alone.get_mut(scene) {
                *to = if ask.kind <= 1 { ask.kind as u8 } else { KEEP };
            }
            unsafe { store(table) }
        });
        if here && ask.kind <= 1 {
            recall_alone(ask.kind != 0);
        }
        ask.result = if written { ask::DONE } else { ask::NO_CARD };
        return;
    }
    let small = |v: u32, most: u32| if v <= most { v as u8 } else { KEEP };
    let wide = |v: u32| if v <= MAX_FADE_MS { v as u16 } else { KEEP16 };
    let mut new = Slot {
        level: small(ask.level, 59),
        mode: small(ask.mode, u32::from(MODE_PAUSE)),
        fade_in: wide(ask.fade_in),
        fade_out: wide(ask.fade_out),
        send: small(ask.send, 100),
        folder: small(ask.folder, COMMON),
        ..EMPTY
    };
    match ask.kind {
        ask::LEAVE => {}
        ask::EMPTY => new.name = [0; NAME_LEN + 1],
        ask::FILE => {
            let len = ask.name.iter().position(|&c| c == 0).unwrap_or(ask::NAME + 2);
            let Some(name) = ask.name.get(..len).filter(|name| !name.is_empty() && name.len() <= NAME_LEN) else { return };
            new.set_name(name);
            let index = new.index(pad);
            if index < 0 {
                ask.result = ask::MISSING;
                return;
            }
            // The path is in a buffer all the pads share: taken from here at once.
            let path = unsafe { sound_pad_file_path(pad as u32, index as u32) };
            match unsafe { sound_pad_validate_file(path, pad as u32, index as u32) } {
                0 => {}
                4 => {
                    ask.result = ask::TO_CONVERT;
                    return;
                }
                _ => {
                    ask.result = ask::WRONG_FORMAT;
                    return;
                }
            }
            new.folder = unsafe { files::folder_of(path) } as u8;
            // As the card writes it.
            new.set_name(unsafe { basename(path) });
        }
        _ => return,
    }
    ask.result = ask::DONE;
    if ask.scene != ask::NOW {
        let written = with_table(|table| {
            unsafe { load(table) };
            if let Some(to) = slot(table, scene, pad) {
                *to = new;
            }
            unsafe { store(table) }
        });
        if !written {
            ask.result = ask::NO_CARD;
        }
        if !here {
            return;
        }
    }
    let mut pads = [EMPTY; PADS];
    if let Some(to) = pads.get_mut(pad) {
        *to = new;
    }
    unsafe { apply(&pads, 1 << pad, super::scene_change()) };
    if ask.scene == ask::NOW {
        super::save_pad_params();
    }
}
