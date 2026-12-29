//! The presets of an instrument, in sixteen banks of thirty-two. A bank is a file
//! of the card, `NAME.BIN`, `NAME02.BIN` ... `NAME16.BIN` (and a copy `.BAK`,
//! written first). The bank, the preset last used and the instrument's settings
//! are in a small file of their own, `NAME.SET`. Their page is AUX 1.
//!
//! Encoders: 1 choose, 2 load, 3 save, 4 empty (3 and 4 want a longer turn),
//! 5 place in the name, 6 letter, 7 bank. One bank at a time lives here; the
//! instruments' task alone touches the card, and writes only while the recorder
//! is still.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::text::{Text, choose, dialog, digit, row, slide};
use super::wire::Block;
use super::{edit, now, quiet};
use crate::firmware::rec_mode;
use crate::rust::file::File;
use crate::rust::prelude::*;

pub const COUNT: usize = 32;
pub const BANKS: usize = 16;
/// The longest preset: name, sound, one word that says it is there.
pub const WORDS: usize = 170;
/// 176 bytes, 202 packed: what goes in a message.
pub const PART: usize = 44;
const HEADER: usize = 8;
const VERSION: u32 = 1;
/// In the same place of the settings' file.
const SETTINGS: u32 = 0x101;
const LETTERS: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-+.";
/// How far an encoder turns to save or to empty.
const FIRM: u32 = 5;
const NONE: u32 = u32::MAX;
const NAME: usize = 12;

/// The file on its way in or out: the instruments' task only.
#[unsafe(link_section = ".data.octo")]
static BUFFER: [AtomicU32; HEADER + COUNT * WORDS] = [const { AtomicU32::new(0) }; HEADER + COUNT * WORDS];

pub const fn path<const N: usize>(text: &[u8]) -> [u16; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < text.len() {
        out[i] = text[i] as u16;
        i += 1;
    }
    out
}

type Words = [u32; WORDS];

/// What the bank keeps of an instrument, and what it does with it.
pub struct Bank {
    /// `COUNT` presets of `words` words.
    pub table: &'static [AtomicU32],
    pub words: usize,
    /// Words of the name, four letters each.
    pub name_words: usize,
    pub magic: u32,
    /// The files' name, up to five letters.
    pub stem: &'static [u8],
    /// Before a place's number, after how many there are, and only one.
    pub nouns: [&'static [u8]; 3],
    /// The sound under the hands into the words after the name, and back.
    pub take: fn(&mut [u32]),
    pub give: fn(&[u32]),
    /// The instrument is writing what a preset of this bank asks for.
    pub busy: fn() -> bool,
    /// The instrument's settings, kept with the presets.
    pub settings: fn() -> [u32; 4],
    pub set: fn([u32; 4]),
    /// The factory's presets; the one to start from.
    pub fill: fn(&Bank) -> usize,
    pub state: State,
}

/// All zeros but the name is the starting state.
pub struct State {
    // Shown on encoder 1; the one last loaded or saved, with its bank << 8.
    chosen: AtomicU32,
    current: AtomicU32,
    // The name of the sound under the hands.
    name: [AtomicU32; NAME / 4],
    place: AtomicU32,
    // The turn so far of encoder 3 (index 1) or 4 (index 2), and when.
    firm_which: AtomicU32,
    firm_turns: AtomicU32,
    firm_at: AtomicU32,
    // The bank in the table; the one the knob asks for, plus one, and when.
    bank: AtomicU32,
    turning: AtomicU32,
    turned_at: AtomicU32,
    // The bank MIDI chose last, plus one, until the knob chooses another.
    select: AtomicU32,
    // The card's file differs from the table since this tick (0 = no).
    changed: AtomicU32,
    // The same of the settings' file.
    moved: AtomicU32,
    // The user saved: write as soon as possible and say how it went.
    asked: AtomicU32,
    // The table is filled.
    ready: AtomicU32,
    // The card in the slot was looked at: its own presets come first.
    card_seen: AtomicU32,
    // A preset asked for by MIDI, plus one, and its bank << 8.
    wanted: AtomicU32,
}

impl State {
    pub const NEW: Self = {
        const ZERO: AtomicU32 = AtomicU32::new(0);
        const BLANK: AtomicU32 = AtomicU32::new(0x2020_2020);
        Self {
            chosen: ZERO,
            current: ZERO,
            name: [BLANK; NAME / 4],
            place: ZERO,
            firm_which: ZERO,
            firm_turns: ZERO,
            firm_at: ZERO,
            bank: ZERO,
            turning: ZERO,
            turned_at: ZERO,
            select: ZERO,
            changed: ZERO,
            moved: ZERO,
            asked: ZERO,
            ready: ZERO,
            card_seen: ZERO,
            wanted: ZERO,
        }
    };
}

fn trimmed(name: &[u8; NAME]) -> &[u8] {
    let end = name.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    name.get(..end).unwrap_or(b"")
}

fn checksum(words: &[AtomicU32]) -> u32 {
    words.iter().fold(0x811c_9dc5, |sum, w| (sum ^ w.load(Relaxed)).wrapping_mul(0x0100_0193).rotate_left(5))
}

fn word(n: usize) -> u32 {
    BUFFER.get(n).map_or(0, |w| w.load(Relaxed))
}

impl Bank {
    fn size(&self) -> usize {
        HEADER + COUNT * self.words
    }

    fn places(&self, n: usize) -> &[AtomicU32] {
        self.table.get(n * self.words..(n + 1) * self.words).unwrap_or(&[])
    }

    pub fn preset(&self, n: usize) -> Words {
        let mut out = [0; WORDS];
        for (to, from) in out.iter_mut().zip(self.places(n)) {
            *to = from.load(Relaxed);
        }
        out
    }

    pub fn put(&self, n: usize, words: &Words) {
        for (to, from) in self.places(n).iter().zip(words) {
            to.store(*from, Relaxed);
        }
    }

    /// A preset's words after its name.
    pub fn sound<'a>(&self, words: &'a mut Words) -> &'a mut [u32] {
        words.get_mut(self.name_words..self.words - 1).unwrap_or(&mut [])
    }

    pub fn used(&self, words: &Words) -> bool {
        words.get(self.words - 1) == Some(&1)
    }

    /// Fill place `n` of the factory.
    pub fn make(&self, n: usize, name: &[u8], sound: impl FnOnce(&mut [u32])) {
        let mut letters = [b' '; NAME];
        for (to, from) in letters.iter_mut().zip(name) {
            *to = *from;
        }
        let mut words = self.pack(&letters);
        sound(self.sound(&mut words));
        self.put(n, &words);
    }

    fn pack(&self, name: &[u8; NAME]) -> Words {
        let mut words = [0; WORDS];
        for (to, four) in words.iter_mut().zip(name.chunks_exact(4)).take(self.name_words) {
            *to = four.iter().rev().fold(0, |w, &c| w << 8 | u32::from(c));
        }
        if let Some(there) = words.get_mut(self.words - 1) {
            *there = 1;
        }
        words
    }

    fn name_of(&self, words: impl Iterator<Item = u32>) -> [u8; NAME] {
        let mut out = [b' '; NAME];
        let bytes = words.take(self.name_words).flat_map(u32::to_le_bytes);
        for (to, from) in out.iter_mut().zip(bytes) {
            *to = if LETTERS.contains(&from) { from } else { b' ' };
        }
        out
    }

    fn name(&self) -> [u8; NAME] {
        self.name_of(self.state.name.iter().map(|w| w.load(Relaxed)))
    }

    /// The name of the sound under the hands, for the display.
    pub fn name_now(&self) -> Text {
        Text::new().put(trimmed(&self.name()))
    }

    fn set_name(&self, name: &[u8; NAME]) {
        for (to, from) in self.state.name.iter().zip(self.pack(name)).take(self.name_words) {
            to.store(from, Relaxed);
        }
    }

    /// The settings, or the preset under the hands, are not those on the card.
    pub fn mark(&self) {
        self.state.moved.store(now().max(1), Release);
    }

    /// The same of the bank.
    pub fn edited(&self) {
        self.state.changed.store(now().max(1), Release);
    }

    fn bank(&self) -> usize {
        self.state.bank.load(Relaxed) as usize % BANKS
    }

    /// The bank as the knob has it, even if it is not read yet.
    fn shown_bank(&self) -> usize {
        match self.state.turning.load(Acquire) {
            0 => self.bank(),
            to => to as usize - 1,
        }
    }

    /// Preset `n` into the hands. An empty one changes nothing.
    fn load(&self, n: usize) -> bool {
        let mut words = self.preset(n);
        if !self.used(&words) {
            return false;
        }
        (self.give)(self.sound(&mut words));
        self.set_name(&self.name_of(words.into_iter()));
        self.state.chosen.store(n as u32, Relaxed);
        self.remember(n);
        edit::stale();
        true
    }

    /// Preset `n` of this bank is the one to start from next time.
    fn remember(&self, n: usize) {
        self.state.current.store((self.bank() << 8 | n) as u32, Relaxed);
        self.mark();
    }

    fn save(&self, n: usize) {
        let mut name = self.name();
        if trimmed(&name).is_empty() {
            name = [b' '; NAME];
            let number = n as u32 + 1;
            let text = Text::new().put(if self.nouns[0] == b"PRESET " { b"SUONO " } else { self.nouns[0] }).number(number);
            for (to, from) in name.iter_mut().zip(text.get()) {
                *to = *from;
            }
            self.set_name(&name);
        }
        let mut words = self.pack(&name);
        (self.take)(self.sound(&mut words));
        self.put(n, &words);
        self.state.asked.store(1, Release);
        self.edited();
        self.remember(n);
    }

    /// From MIDI, CC 0: the bank of the Program Changes to come.
    pub fn bank_select(&self, bank: u32) {
        if bank < BANKS as u32 {
            self.state.select.store(bank + 1, Release);
        }
    }

    /// From MIDI: the task loads it.
    pub fn program_change(&self, n: u32) {
        let bank = match self.state.select.load(Acquire) {
            0 => self.shown_bank() as u32,
            to => to - 1,
        };
        if n < COUNT as u32 {
            self.state.wanted.store(bank << 8 | n + 1, Release);
        }
    }

    // ------------------------------------------------------------ the card

    /// `NAME.BIN` in the card's root, or `NAME02.BIN` from the second bank on.
    fn path(&self, bank: usize, kind: &[u8; 4]) -> [u16; 16] {
        let number = bank as u32 + 1;
        let digits = [digit(number / 10), digit(number)];
        let digits: &[u8] = if bank == 0 { &[] } else { &digits };
        let mut out = [0; 16];
        let letters = b"A:\\".iter().chain(self.stem).chain(digits).chain(kind);
        for (to, from) in out.iter_mut().take(15).zip(letters) {
            *to = u16::from(*from);
        }
        out
    }

    unsafe fn read_file(&self, path: [u16; 16], size: usize, version: u32) -> bool {
        let Ok(mut file) = (unsafe { File::open_read(path.as_ptr()) }) else { return false };
        let data = unsafe { core::slice::from_raw_parts_mut(BUFFER.as_ptr() as *mut u8, 4 * size) };
        let length = unsafe { file.read(data) };
        let _ = unsafe { file.close() };
        length == Ok(4 * size)
            && word(0) == self.magic
            && word(1) == version
            && word(2) == checksum(BUFFER.get(3..size).unwrap_or(&[]))
    }

    /// `words` are the header (its sum is made here) and what follows.
    unsafe fn write_file(&self, paths: &[[u16; 16]], words: impl Iterator<Item = u32>) -> bool {
        let mut size = 0;
        for (to, from) in BUFFER.iter().zip(words) {
            to.store(from, Relaxed);
            size += 1;
        }
        if let Some(sum) = BUFFER.get(2) {
            sum.store(checksum(BUFFER.get(3..size).unwrap_or(&[])), Relaxed);
        }
        paths.iter().all(|path| {
            let Ok(mut file) = (unsafe { File::create(path.as_ptr()) }) else { return false };
            let data = unsafe { core::slice::from_raw_parts(BUFFER.as_ptr() as *const u8, 4 * size) };
            let written = unsafe { file.write_all(data) };
            let closed = unsafe { file.close() };
            written.is_ok() && closed.is_ok()
        })
    }

    /// A bank from its file, or from the copy, into the buffer.
    unsafe fn read(&self, bank: usize) -> bool {
        [b".BIN", b".BAK"].iter().any(|kind| unsafe { self.read_file(self.path(bank, kind), self.size(), VERSION) })
    }

    fn take_buffer(&self) {
        for (n, to) in self.table.iter().enumerate() {
            to.store(word(HEADER + n), Relaxed);
        }
    }

    fn clear(&self) {
        for word in self.table {
            word.store(0, Relaxed);
        }
    }

    /// Look at the card in the slot, once. A card with presets of its own keeps
    /// them, in place of ours: what was saved here without a card was reported
    /// as not saved, and is still under the hands.
    unsafe fn look(&self) -> bool {
        self.state.card_seen.store(1, Relaxed);
        let found = unsafe { self.read(self.bank()) };
        if found {
            self.take_buffer();
        }
        found
    }

    /// The bank on the card. One of the two files is whole whatever happens to
    /// the power.
    unsafe fn write(&self) -> bool {
        // The versions with one bank only start from here.
        let header = [self.magic, VERSION, 0, self.state.current.load(Relaxed) & 0xff];
        let words = header.into_iter().chain((self.settings)()).chain(self.table.iter().map(|w| w.load(Relaxed)));
        unsafe { self.write_file(&[self.path(self.bank(), b".BAK"), self.path(self.bank(), b".BIN")], words) }
    }

    /// Once, before the first sound: the card's presets or the factory's.
    pub unsafe fn start(&self) {
        self.clear();
        // A sound under the hands whatever the card has.
        let first = (self.fill)(self);
        let _ = self.load(first);
        if unsafe { fs_ready() } != 0 {
            let settings_here = || [word(4), word(5), word(6), word(7)];
            let (mut last, mut settings) = (None, None);
            if unsafe { self.read_file(self.path(0, b".SET"), HEADER, SETTINGS) } {
                (last, settings) = (Some(word(3)), Some(settings_here()));
            }
            self.state.bank.store((last.unwrap_or(0) >> 8) % BANKS as u32, Relaxed);
            if self.bank() != 0 && !unsafe { self.look() } {
                // Its file is gone.
                self.state.bank.store(0, Relaxed);
                last = None;
            }
            if self.bank() == 0 && unsafe { self.look() } {
                last = last.or(Some(word(3)));
                settings = settings.or(Some(settings_here()));
            }
            if let Some(settings) = settings {
                (self.set)(settings);
            }
            if let Some(last) = last {
                let _ = self.load((last & 0xff) as usize % COUNT);
            }
        }
        self.state.changed.store(0, Relaxed);
        self.state.moved.store(0, Relaxed);
        self.state.ready.store(1, Release);
    }

    pub fn ready(&self) -> bool {
        self.state.ready.load(Acquire) != 0
    }

    /// Bank `to` in place of the one here, which goes on the card first if it
    /// was changed. The sound under the hands stays.
    unsafe fn change(&self, to: usize) -> bool {
        let state = &self.state;
        let unsaved = state.changed.load(Acquire) != 0;
        let refused: Option<&[u8]> = if unsafe { fs_ready() } == 0 {
            Some(b"MANCA LA SD")
        } else if unsaved && unsafe { rec_mode.read() } != 0 {
            Some(b"ALLO STOP")
        } else if unsaved && !unsafe { self.write() } {
            Some(b"ERRORE SD")
        } else {
            None
        };
        if let Some(why) = refused {
            quiet(2000);
            dialog(Text::new().put(b"BANCO ").number(to as u32 + 1).get(), why);
            return false;
        }
        state.changed.store(0, Release);
        state.asked.store(0, Release);
        let found = unsafe { self.read(to) };
        state.bank.store(to as u32, Relaxed);
        if found {
            self.take_buffer();
        } else {
            self.clear();
            if to == 0 {
                let _ = (self.fill)(self);
            }
        }
        true
    }

    /// From the task, every 20 ms.
    pub unsafe fn step(&self) {
        let state = &self.state;
        let busy = (self.busy)();
        let turning = state.turning.load(Acquire);
        if turning != 0 && !busy && now().wrapping_sub(state.turned_at.load(Relaxed)) >= 250 {
            // The knob is still: read the file.
            let to = turning as usize - 1;
            let done = to == self.bank() || unsafe { self.change(to) };
            // Unless it moved again.
            if state.turning.compare_exchange(turning, 0, AcqRel, Acquire).is_ok() && done {
                quiet(1500);
                self.show_bank();
            }
        }
        let wanted = if busy { 0 } else { state.wanted.swap(0, AcqRel) };
        if wanted != 0 {
            let (bank, n) = ((wanted >> 8) as usize, (wanted & 0xff) as usize - 1);
            if bank == self.bank() || unsafe { self.change(bank) } {
                let _ = self.load(n);
                self.show_place(n);
            }
        }
        let card = unsafe { fs_ready() } != 0;
        let still = unsafe { rec_mode.read() } == 0;
        if !card {
            state.card_seen.store(0, Relaxed);
        } else if state.card_seen.load(Relaxed) == 0 && still {
            unsafe { self.look() };
        }
        let changed = state.changed.load(Acquire);
        let asked = state.asked.load(Acquire) != 0;
        if changed != 0 && !card && asked {
            // Kept here: a card without presets gets them as soon as it comes.
            state.asked.store(0, Release);
            quiet(2500);
            dialog(b"NON SALVATO", b"MANCA LA SD");
        }
        if !card || !still {
            return;
        }
        // Everything but a preset just saved waits for a quiet moment.
        if changed != 0 && (asked || now().wrapping_sub(changed) >= 5000) {
            state.changed.store(0, Release);
            state.asked.store(0, Release);
            let done = unsafe { self.write() };
            if asked || !done {
                let name = self.name();
                quiet(1500);
                dialog(
                    if done { b"SALVATO" } else { b"NON SALVATO" },
                    if done { trimmed(&name) } else { b"ERRORE SD" },
                );
            }
            return;
        }
        let moved = state.moved.load(Acquire);
        if moved != 0 && now().wrapping_sub(moved) >= 5000 {
            state.moved.store(0, Release);
            let words = [self.magic, SETTINGS, 0, state.current.load(Relaxed)].into_iter().chain((self.settings)());
            let _ = unsafe { self.write_file(&[self.path(0, b".SET")], words) };
        }
    }

    // ------------------------------------------------------------ the editor

    /// Settings, bank, place chosen, bank and preset last loaded, the places in
    /// use, a sum of the bank's words, the name under the hands.
    pub fn report(&self, out: &mut Block) {
        let [hold, channel, ..] = (self.settings)();
        let current = self.state.current.load(Relaxed);
        out.byte(hold);
        out.byte(channel);
        out.byte(self.shown_bank() as u32);
        out.byte(self.state.chosen.load(Relaxed));
        out.byte(current >> 8);
        out.byte(current & 0xff);
        let there = |n: usize| self.places(n).last().is_some_and(|w| w.load(Relaxed) == 1);
        out.word((0..COUNT).fold(0, |bits, n| bits | u32::from(there(n)) << n));
        out.word(checksum(self.table));
        for letter in self.name() {
            out.byte(u32::from(letter));
        }
    }

    /// 1: the card's bank is not this one yet. 2: another bank is on its way.
    pub fn pending(&self) -> u32 {
        let state = &self.state;
        u32::from(state.changed.load(Relaxed) != 0) | u32::from(state.turning.load(Relaxed) != 0) << 1
    }

    pub fn here(&self) -> u32 {
        self.bank() as u32
    }

    /// Load place `n` of this bank, as MIDI does.
    pub fn ask(&self, n: u32) {
        if n < COUNT as u32 {
            self.state.wanted.store((self.shown_bank() << 8) as u32 | n + 1, Release);
        }
    }

    fn at_rest(&self) -> bool {
        self.ready() && self.state.turning.load(Acquire) == 0
    }

    pub fn save_in(&self, n: usize) {
        if n < COUNT && self.at_rest() {
            self.state.chosen.store(n as u32, Relaxed);
            self.save(n);
        }
    }

    /// The name of the sound under the hands.
    pub fn rename(&self, letters: &[u8]) {
        let mut name = [b' '; NAME];
        for (to, from) in name.iter_mut().zip(letters) {
            *to = if LETTERS.contains(from) { *from } else { b' ' };
        }
        self.set_name(&name);
    }

    pub fn empty(&self, n: usize) {
        if n < COUNT && self.at_rest() {
            self.put(n, &[0; WORDS]);
            self.edited();
        }
    }

    /// Another bank, without waiting for a knob.
    pub fn go(&self, bank: u32) {
        if bank < BANKS as u32 && self.ready() {
            self.state.select.store(0, Release);
            self.state.turned_at.store(now().wrapping_sub(1000), Relaxed);
            self.state.turning.store(bank + 1, Release);
        }
    }

    /// A preset made elsewhere into place `n`, if the bank is still the one it
    /// was made for.
    pub fn accept(&self, bank: u32, n: usize, bytes: impl Iterator<Item = u8>) -> bool {
        if bank != self.here() || n >= COUNT || !self.at_rest() {
            return false;
        }
        let mut words = [0; WORDS];
        let mut got = 0;
        for (i, byte) in bytes.take(4 * self.words).enumerate() {
            if let Some(word) = words.get_mut(i / 4) {
                *word |= u32::from(byte) << (8 * (i % 4));
            }
            got += 1;
        }
        if got != 4 * self.words {
            return false;
        }
        if !self.used(&words) {
            words = [0; WORDS];
        }
        self.put(n, &words);
        self.edited();
        true
    }

    /// A long preset comes and goes in parts of `PART` words.
    pub fn parts(&self) -> usize {
        self.words.div_ceil(PART)
    }

    /// As `accept`, one part; with the last one, which says it is there, the
    /// preset is whole.
    pub fn accept_part(&self, bank: u32, n: usize, part: usize, bytes: impl Iterator<Item = u8>) -> bool {
        if bank != self.here() || n >= COUNT || part >= self.parts() || !self.at_rest() {
            return false;
        }
        let places = self.places(n);
        if part == 0 {
            if let Some(there) = places.last() {
                there.store(0, Relaxed);
            }
        }
        let mut words = [0; PART];
        for (i, byte) in bytes.take(4 * PART).enumerate() {
            if let Some(word) = words.get_mut(i / 4) {
                *word |= u32::from(byte) << (8 * (i % 4));
            }
        }
        for (to, from) in places.iter().skip(part * PART).zip(words) {
            to.store(from, Relaxed);
        }
        self.edited();
        true
    }

    /// The bank on the card without waiting for a quiet moment.
    pub fn keep(&self) {
        self.state.asked.store(1, Release);
        self.edited();
    }

    // ------------------------------------------------------------ the page

    /// The page opens on the place chosen.
    pub fn show(&self) {
        self.show_place(self.state.chosen.load(Relaxed) as usize);
    }

    pub fn show_place(&self, n: usize) {
        let words = self.preset(n);
        let name = self.name_of(words.into_iter());
        let bank = self.bank() as u32;
        let title = if bank == 0 { Text::new() } else { Text::new().put(b"B").number(bank + 1).put(b" ") };
        dialog(
            title.put(self.nouns[0]).number(n as u32 + 1).get(),
            if self.used(&words) { trimmed(&name) } else { b"- VUOTO -" },
        );
    }

    fn show_bank(&self) {
        let used = (0..COUNT).filter(|&n| self.used(&self.preset(n))).count() as u32;
        let value = match used {
            0 => Text::new().put(b"VUOTO"),
            1 => Text::new().put(self.nouns[2]),
            n => Text::new().number(n).put(self.nouns[1]),
        };
        dialog(self.bank_title().get(), value.get());
    }

    fn bank_title(&self) -> Text {
        Text::new().put(b"BANCO ").number(self.shown_bank() as u32 + 1)
    }

    fn letters(&self) -> usize {
        4 * self.name_words
    }

    fn show_name(&self) {
        let name = self.name();
        let place = self.state.place.load(Relaxed) as usize;
        // Eight letters fit: those around the place.
        let from = place.saturating_sub(5).min(self.letters().saturating_sub(8));
        let mut value = Text::new();
        for (i, &c) in name.iter().enumerate().skip(from).take(8) {
            let c = if c == b' ' && i != place { b'_' } else { c };
            value = if i == place { value.put(b"[").put(&[c]).put(b"]") } else { value.put(&[c]) };
        }
        dialog(b"NOME", value.get());
    }

    /// Save or empty: `FIRM` clicks to the right without stopping.
    fn firm(&self, which: u32, delta: i32, title: &[u8]) -> bool {
        let state = &self.state;
        let at = now();
        let same = state.firm_which.swap(which, Relaxed) == which;
        let before = if at.wrapping_sub(state.firm_at.swap(at, Relaxed)) < 1500 && same {
            state.firm_turns.load(Relaxed)
        } else {
            0
        };
        if before == NONE {
            // Done: wait until the hand stops.
            return false;
        }
        let turns = if delta > 0 { before + 1 } else { 0 };
        if turns >= FIRM {
            state.firm_turns.store(NONE, Relaxed);
            return true;
        }
        state.firm_turns.store(turns, Relaxed);
        let title = Text::new().put(title).number(state.chosen.load(Relaxed) + 1);
        dialog(title.get(), if turns == 0 { b"GIRA A DESTRA" } else { b"ANCORA..." });
        false
    }

    pub fn ring(&self, encoder: u32) -> u32 {
        let state = &self.state;
        match encoder {
            0 => row(state.chosen.load(Relaxed), COUNT as u32 - 1),
            2 | 3 if state.firm_which.load(Relaxed) == encoder - 1 => match state.firm_turns.load(Relaxed) {
                NONE => row(1, 1),
                turns => row(turns, FIRM),
            },
            4 => row(state.place.load(Relaxed), self.letters() as u32 - 1),
            5 => {
                let c = self.name().get(state.place.load(Relaxed) as usize).copied().unwrap_or(b' ');
                row(LETTERS.iter().position(|&l| l == c).unwrap_or(0) as u32, LETTERS.len() as u32 - 1)
            }
            6 => row(self.shown_bank() as u32, BANKS as u32 - 1),
            _ => 0,
        }
    }

    /// What an encoder does, without moving it.
    pub fn tell(&self, encoder: u32) {
        let place = |title: &[u8]| Text::new().put(title).number(self.state.chosen.load(Relaxed) + 1);
        match encoder {
            0 => self.show(),
            1 => dialog(place(b"CARICA ").get(), super::TO_THE_RIGHT),
            2 => dialog(place(b"SALVA SU ").get(), super::TO_THE_RIGHT),
            3 => dialog(place(b"SVUOTA ").get(), super::TO_THE_RIGHT),
            4 | 5 => self.show_name(),
            6 => self.show_bank(),
            _ => {}
        }
    }

    pub fn turn(&self, encoder: u32, delta: i32) {
        if !self.ready() {
            return;
        }
        let state = &self.state;
        let chosen = state.chosen.load(Relaxed) as usize;
        if encoder < 4 && state.turning.load(Acquire) != 0 {
            // The other bank is on its way.
            return dialog(self.bank_title().get(), b"...");
        }
        match encoder {
            0 => {
                state.chosen.store(choose(chosen as u32, delta, COUNT as u32), Relaxed);
                self.show();
            }
            1 if delta > 0 => {
                if self.load(chosen) {
                    dialog(b"CARICATO", trimmed(&self.name()));
                } else {
                    self.show_place(chosen);
                }
            }
            1 => self.show_place(chosen),
            2 if self.firm(1, delta, b"SALVA SU ") => {
                self.save(chosen);
                let busy = unsafe { fs_ready() != 0 && rec_mode.read() != 0 };
                dialog(b"SALVO", if busy { b"ALLO STOP" } else { b"..." });
            }
            3 if self.firm(2, delta, b"SVUOTA ") => {
                self.put(chosen, &[0; WORDS]);
                self.edited();
                self.show_place(chosen);
            }
            4 => {
                state.place.store(choose(state.place.load(Relaxed), delta, self.letters() as u32), Relaxed);
                self.show_name();
            }
            5 => {
                let mut name = self.name();
                if let Some(c) = name.get_mut(state.place.load(Relaxed) as usize) {
                    let at = LETTERS.iter().position(|l| l == c).unwrap_or(0) as u32;
                    *c = LETTERS.get(slide(at, delta, LETTERS.len() as i32 - 1) as usize).copied().unwrap_or(b' ');
                }
                self.set_name(&name);
                self.show_name();
            }
            6 => {
                let to = choose(self.shown_bank() as u32, delta, BANKS as u32);
                state.select.store(0, Release);
                state.turned_at.store(now(), Relaxed);
                state.turning.store(to + 1, Release);
                dialog(self.bank_title().get(), b"...");
            }
            _ => {}
        }
    }
}
