//! The page of AUX 1: thirty-two presets in A:\OCTO.BIN (and a copy, OCTO.BAK,
//! written first), with the last one used, HOLD and the MIDI channel.
//!
//! Encoders: 1 choose, 2 load, 3 save, 4 empty (3 and 4 want a longer turn),
//! 5 place in the name, 6 letter. The table lives here; OCTO's task alone
//! touches the card, and not while the recorder runs.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::factory::FACTORY;
use super::text::{Text, choose, dialog, row, slide};
use super::{NOTE_HIGH, NOTE_LOW, SOUNDS, VOICES, keys, last, note, now, old_sound, quiet, set_note, set_value, value};
use crate::firmware::rec_mode;
use crate::rust::file::File;
use crate::rust::prelude::*;

const COUNT: usize = 32;
/// A preset: name 2 words, sound 5, notes 2, 1 used.
const WORDS: usize = 10;
const HEADER: usize = 8;
const FILE_WORDS: usize = HEADER + COUNT * WORDS;
const MAGIC: u32 = u32::from_le_bytes(*b"OCTO");
const VERSION: u32 = 1;
const LETTERS: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-+.";
/// How far an encoder turns to save or to empty.
const FIRM: u32 = 5;
const NONE: u32 = u32::MAX;

macro_rules! cells {
    ($($name:ident = $value:expr;)*) => {$(
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    // Shown on encoder 1, and the one last loaded or saved.
    CHOSEN = 0;
    CURRENT = 0;
    // The name of the sound under the hands.
    NAME_A = 0x2020_2020;
    NAME_B = 0x2020_2020;
    PLACE = 0;
    // The turn so far of encoder 3 (index 1) or 4 (index 2), and when.
    FIRM_WHICH = 0;
    FIRM_TURNS = 0;
    FIRM_AT = 0;
    // The card's file differs from the table since this tick (0 = no).
    CHANGED = 0;
    // The user saved: write as soon as possible and say how it went.
    ASKED = 0;
    // The table is filled.
    READY = 0;
    // The card in the slot was looked at: its own presets come first.
    CARD_SEEN = 0;
    // A preset asked for by MIDI, plus one.
    WANTED = 0;
}

#[unsafe(link_section = ".data.octo")]
static TABLE: [[AtomicU32; WORDS]; COUNT] = [const { [const { AtomicU32::new(0) }; WORDS] }; COUNT];
/// The file on its way in or out: OCTO's task only.
#[unsafe(link_section = ".data.octo")]
static BUFFER: [AtomicU32; FILE_WORDS] = [const { AtomicU32::new(0) }; FILE_WORDS];

const fn path<const N: usize>(text: &[u8]) -> [u16; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < text.len() {
        out[i] = text[i] as u16;
        i += 1;
    }
    out
}
static FILE: [u16; 12] = path(b"A:\\OCTO.BIN");
static COPY: [u16; 12] = path(b"A:\\OCTO.BAK");

type Words = [u32; WORDS];

fn slot(n: usize) -> Words {
    let mut out = [0; WORDS];
    if let Some(words) = TABLE.get(n) {
        for (to, from) in out.iter_mut().zip(words.iter()) {
            *to = from.load(Relaxed);
        }
    }
    out
}

fn put(n: usize, words: &Words) {
    if let Some(to) = TABLE.get(n) {
        for (to, from) in to.iter().zip(words.iter()) {
            to.store(*from, Relaxed);
        }
    }
}

fn used(words: &Words) -> bool {
    words[9] == 1
}

fn name_of(words: &Words) -> [u8; 8] {
    let mut out = [b' '; 8];
    let bytes = words[0].to_le_bytes().into_iter().chain(words[1].to_le_bytes());
    for (to, from) in out.iter_mut().zip(bytes) {
        *to = if LETTERS.contains(&from) { from } else { b' ' };
    }
    out
}

fn trimmed(name: &[u8; 8]) -> &[u8] {
    let end = name.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    name.get(..end).unwrap_or(b"")
}

fn name() -> [u8; 8] {
    name_of(&[NAME_A.load(Relaxed), NAME_B.load(Relaxed), 0, 0, 0, 0, 0, 0, 0, 0])
}

fn set_name(name: &[u8; 8]) {
    let [a, b, c, d, e, f, g, h] = *name;
    NAME_A.store(u32::from_le_bytes([a, b, c, d]), Relaxed);
    NAME_B.store(u32::from_le_bytes([e, f, g, h]), Relaxed);
}

fn pack(name: &[u8; 8], sound: impl Fn(usize) -> u32, notes: impl Fn(usize) -> u32) -> Words {
    let mut out = [0; WORDS];
    let [a, b, c, d, e, f, g, h] = *name;
    out[0] = u32::from_le_bytes([a, b, c, d]);
    out[1] = u32::from_le_bytes([e, f, g, h]);
    for n in 0..SOUNDS {
        out[2 + n / 4] |= (sound(n) & 0xff) << (8 * (n % 4));
    }
    for n in 0..VOICES {
        out[7 + n / 2] |= (notes(n) & 0xffff) << (16 * (n % 2));
    }
    out[9] = 1;
    out
}

/// The factory's presets, and the one sound the test versions kept inside.
fn fill() {
    for n in 0..COUNT {
        put(n, &[0; WORDS]);
    }
    for (n, (name, sound, notes)) in FACTORY.iter().enumerate() {
        put(n, &pack(name, |i| sound[i % SOUNDS].into(), |i| notes[i % VOICES].into()));
    }
    if let Some((sound, notes)) = old_sound() {
        put(FACTORY.len(), &pack(b"SALVATO ", |i| sound[i % SOUNDS], |i| notes[i % VOICES]));
        CURRENT.store(FACTORY.len() as u32, Relaxed);
    }
}

fn mark() {
    CHANGED.store(now().max(1), Release);
}

/// HOLD or the MIDI channel changed.
pub fn setup_changed() {
    mark();
}

/// Preset `n` into the hands. An empty one changes nothing.
fn load(n: usize) -> bool {
    let words = slot(n);
    if !used(&words) {
        return false;
    }
    for i in 0..SOUNDS {
        let v = words[2 + i / 4] >> (8 * (i % 4)) & 0xff;
        set_value(i, v.min(last(i)));
    }
    // A key held down keeps its note.
    for i in (0..VOICES).filter(|&i| !keys::held(i)) {
        let v = words[7 + i / 2] >> (16 * (i % 2)) & 0xffff;
        set_note(i, v.max(NOTE_LOW).min(NOTE_HIGH));
    }
    set_name(&name_of(&words));
    CURRENT.store(n as u32, Relaxed);
    CHOSEN.store(n as u32, Relaxed);
    mark();
    true
}

fn save(n: usize) {
    let mut name = name();
    if trimmed(&name).is_empty() {
        name = *b"SUONO   ";
        let number = n as u32 + 1;
        name[6] = if number >= 10 { super::text::digit(number / 10) } else { super::text::digit(number) };
        name[7] = if number >= 10 { super::text::digit(number) } else { b' ' };
        set_name(&name);
    }
    put(n, &pack(&name, value, note));
    CURRENT.store(n as u32, Relaxed);
    ASKED.store(1, Release);
    mark();
}

/// From MIDI: the task loads it.
pub fn program_change(n: u32) {
    if n < COUNT as u32 {
        WANTED.store(n + 1, Release);
    }
}

// ---------------------------------------------------------------- the card

fn checksum(words: &[AtomicU32]) -> u32 {
    words.iter().fold(0x811c_9dc5, |sum, w| (sum ^ w.load(Relaxed)).wrapping_mul(0x0100_0193).rotate_left(5))
}

fn bytes(words: &[AtomicU32; FILE_WORDS]) -> *mut u8 {
    words.as_ptr() as *mut u8
}

unsafe fn read_file(path: &[u16; 12]) -> bool {
    let Ok(mut file) = (unsafe { File::open_read(path.as_ptr()) }) else { return false };
    let data = unsafe { core::slice::from_raw_parts_mut(bytes(&BUFFER), 4 * FILE_WORDS) };
    let length = unsafe { file.read(data) };
    let _ = unsafe { file.close() };
    let word = |n: usize| BUFFER.get(n).map_or(0, |w| w.load(Relaxed));
    length == Ok(4 * FILE_WORDS)
        && word(0) == MAGIC
        && word(1) == VERSION
        && word(2) == checksum(BUFFER.get(3..).unwrap_or(&[]))
}

unsafe fn write_file(path: &[u16; 12]) -> bool {
    let Ok(mut file) = (unsafe { File::create(path.as_ptr()) }) else { return false };
    let data = unsafe { core::slice::from_raw_parts(bytes(&BUFFER), 4 * FILE_WORDS) };
    let written = unsafe { file.write_all(data) };
    let closed = unsafe { file.close() };
    written.is_ok() && closed.is_ok()
}

/// The table from the file just read, in place of ours: what was saved here
/// without a card was reported as not saved, and is still under the hands.
fn take() {
    let word = |n: usize| BUFFER.get(n).map_or(0, |w| w.load(Relaxed));
    for n in 0..COUNT {
        let mut words = [0; WORDS];
        for (i, to) in words.iter_mut().enumerate() {
            *to = word(HEADER + n * WORDS + i);
        }
        put(n, &words);
    }
}

/// Look at the card in the slot, once. A card with presets of its own keeps
/// them: ours never go over a file nobody read.
unsafe fn look() -> bool {
    CARD_SEEN.store(1, Relaxed);
    let found = unsafe { read_file(&FILE) || read_file(&COPY) };
    if found {
        take();
    }
    found
}

unsafe fn write() -> bool {
    for (n, words) in TABLE.iter().enumerate() {
        for (i, from) in words.iter().enumerate() {
            if let Some(to) = BUFFER.get(HEADER + n * WORDS + i) {
                to.store(from.load(Relaxed), Relaxed);
            }
        }
    }
    let header = [MAGIC, VERSION, 0, CURRENT.load(Relaxed), u32::from(keys::hold()), keys::channel(), 0, 0];
    for (to, from) in BUFFER.iter().zip(header) {
        to.store(from, Relaxed);
    }
    if let Some(sum) = BUFFER.get(2) {
        sum.store(checksum(BUFFER.get(3..).unwrap_or(&[])), Relaxed);
    }
    // One of the two is whole whatever happens to the power.
    unsafe { write_file(&COPY) && write_file(&FILE) }
}

/// Once, before the first sound: the card's presets or the factory's.
pub unsafe fn start() {
    fill();
    if unsafe { fs_ready() != 0 && look() } {
        let word = |n: usize| BUFFER.get(n).map_or(0, |w| w.load(Relaxed));
        CURRENT.store(word(3).min(COUNT as u32 - 1), Relaxed);
        keys::set_hold(word(4) != 0);
        keys::set_channel(word(5).min(keys::ALL));
    }
    let _ = load(CURRENT.load(Relaxed) as usize);
    CHANGED.store(0, Relaxed);
    READY.store(1, Release);
}

/// From OCTO's task, every 20 ms.
pub unsafe fn step() {
    let wanted = WANTED.swap(0, AcqRel);
    if wanted != 0 {
        let n = wanted as usize - 1;
        if load(n) {
            show_slot(n);
        }
    }
    let card = unsafe { fs_ready() } != 0;
    if !card {
        CARD_SEEN.store(0, Relaxed);
    } else if CARD_SEEN.load(Relaxed) == 0 && unsafe { rec_mode.read() } == 0 {
        unsafe { look() };
    }
    let changed = CHANGED.load(Acquire);
    if changed == 0 {
        return;
    }
    let asked = ASKED.load(Acquire) != 0;
    // The last preset and the settings wait for a quiet moment.
    if !asked && now().wrapping_sub(changed) < 5000 {
        return;
    }
    if !card {
        // Kept here: a card without presets gets them as soon as it comes.
        if asked {
            ASKED.store(0, Release);
            quiet(2500);
            dialog(b"NON SALVATO", b"MANCA LA SD");
        }
        return;
    }
    if unsafe { rec_mode.read() } != 0 {
        return;
    }
    CHANGED.store(0, Release);
    ASKED.store(0, Release);
    let done = unsafe { write() };
    if asked || !done {
        let name = name();
        quiet(1500);
        dialog(
            if done { b"SALVATO" } else { b"NON SALVATO" },
            if done { trimmed(&name) } else { b"ERRORE SD" },
        );
    }
}

// ---------------------------------------------------------------- the page

/// The page opens on the place chosen.
pub fn show() {
    show_slot(CHOSEN.load(Relaxed) as usize);
}

fn show_slot(n: usize) {
    let words = slot(n);
    let name = name_of(&words);
    dialog(
        Text::new().put(b"PRESET ").number(n as u32 + 1).get(),
        if used(&words) { trimmed(&name) } else { b"- VUOTO -" },
    );
}

fn show_name() {
    let name = name();
    let place = PLACE.load(Relaxed) as usize;
    let mut value = Text::new();
    for (i, &c) in name.iter().enumerate() {
        let c = if c == b' ' && i != place { b'_' } else { c };
        value = if i == place { value.put(b"[").put(&[c]).put(b"]") } else { value.put(&[c]) };
    }
    dialog(b"NOME", value.get());
}

/// Save or empty: `FIRM` clicks to the right without stopping.
fn firm(which: u32, delta: i32, title: &[u8]) -> bool {
    let at = now();
    let before = if FIRM_WHICH.swap(which, Relaxed) == which && at.wrapping_sub(FIRM_AT.swap(at, Relaxed)) < 1500 {
        FIRM_TURNS.load(Relaxed)
    } else {
        FIRM_AT.store(at, Relaxed);
        0
    };
    if before == NONE {
        // Done: wait until the hand stops.
        return false;
    }
    let turns = if delta > 0 { before + 1 } else { 0 };
    if turns >= FIRM {
        FIRM_TURNS.store(NONE, Relaxed);
        return true;
    }
    FIRM_TURNS.store(turns, Relaxed);
    let title = Text::new().put(title).number(CHOSEN.load(Relaxed) + 1);
    dialog(title.get(), if turns == 0 { b"GIRA A DESTRA" } else { b"ANCORA..." });
    false
}

pub fn ring(encoder: u32) -> u32 {
    match encoder {
        0 => row(CHOSEN.load(Relaxed), COUNT as u32 - 1),
        2 | 3 if FIRM_WHICH.load(Relaxed) == encoder - 1 => match FIRM_TURNS.load(Relaxed) {
            NONE => row(1, 1),
            turns => row(turns, FIRM),
        },
        4 => row(PLACE.load(Relaxed), 7),
        5 => {
            let c = name().get(PLACE.load(Relaxed) as usize).copied().unwrap_or(b' ');
            row(LETTERS.iter().position(|&l| l == c).unwrap_or(0) as u32, LETTERS.len() as u32 - 1)
        }
        _ => 0,
    }
}

pub fn turn(encoder: u32, delta: i32) {
    if READY.load(Acquire) == 0 {
        return;
    }
    let chosen = CHOSEN.load(Relaxed) as usize;
    match encoder {
        0 => {
            CHOSEN.store(choose(chosen as u32, delta, COUNT as u32), Relaxed);
            show_slot(CHOSEN.load(Relaxed) as usize);
        }
        1 if delta > 0 => {
            if load(chosen) {
                dialog(b"CARICATO", trimmed(&name()));
            } else {
                show_slot(chosen);
            }
        }
        1 => show_slot(chosen),
        2 if firm(1, delta, b"SALVA SU ") => {
            save(chosen);
            let busy = unsafe { fs_ready() != 0 && rec_mode.read() != 0 };
            dialog(b"SALVO", if busy { b"ALLO STOP" } else { b"..." });
        }
        3 if firm(2, delta, b"SVUOTA ") => {
            put(chosen, &[0; WORDS]);
            mark();
            show_slot(chosen);
        }
        4 => {
            PLACE.store(choose(PLACE.load(Relaxed), delta, 8), Relaxed);
            show_name();
        }
        5 => {
            let mut name = name();
            if let Some(c) = name.get_mut(PLACE.load(Relaxed) as usize) {
                let at = LETTERS.iter().position(|l| l == c).unwrap_or(0) as u32;
                *c = LETTERS.get(slide(at, delta, LETTERS.len() as i32 - 1) as usize).copied().unwrap_or(b' ');
            }
            set_name(&name);
            show_name();
        }
        _ => {}
    }
}
