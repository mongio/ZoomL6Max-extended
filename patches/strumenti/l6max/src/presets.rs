//! Thirty-two presets of an instrument in one file of the card (and a copy,
//! written first), with the last one used and the instrument's settings. Their
//! page is AUX 1.
//!
//! Encoders: 1 choose, 2 load, 3 save, 4 empty (3 and 4 want a longer turn),
//! 5 place in the name, 6 letter. The table lives here; the instruments' task
//! alone touches the card, and not while the recorder runs.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::text::{Text, choose, dialog, row, slide};
use super::{now, quiet};
use crate::firmware::rec_mode;
use crate::rust::file::File;
use crate::rust::prelude::*;

pub const COUNT: usize = 32;
/// The longest preset: name, sound, one word that says it is there.
pub const WORDS: usize = 25;
const HEADER: usize = 8;
const VERSION: u32 = 1;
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
    pub file: &'static [u16; 14],
    pub copy: &'static [u16; 14],
    /// The sound under the hands into the words after the name, and back.
    pub take: fn(&mut [u32]),
    pub give: fn(&[u32]),
    /// The instrument's settings, kept with the presets.
    pub settings: fn() -> [u32; 4],
    pub set: fn([u32; 4]),
    /// The factory's presets; the one to start from.
    pub fill: fn(&Bank) -> usize,
    pub state: State,
}

/// All zeros but the name is the starting state.
pub struct State {
    // Shown on encoder 1, and the one last loaded or saved.
    chosen: AtomicU32,
    current: AtomicU32,
    // The name of the sound under the hands.
    name: [AtomicU32; NAME / 4],
    place: AtomicU32,
    // The turn so far of encoder 3 (index 1) or 4 (index 2), and when.
    firm_which: AtomicU32,
    firm_turns: AtomicU32,
    firm_at: AtomicU32,
    // The card's file differs from the table since this tick (0 = no).
    changed: AtomicU32,
    // The user saved: write as soon as possible and say how it went.
    asked: AtomicU32,
    // The table is filled.
    ready: AtomicU32,
    // The card in the slot was looked at: its own presets come first.
    card_seen: AtomicU32,
    // A preset asked for by MIDI, plus one.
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
            changed: ZERO,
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

    fn set_name(&self, name: &[u8; NAME]) {
        for (to, from) in self.state.name.iter().zip(self.pack(name)).take(self.name_words) {
            to.store(from, Relaxed);
        }
    }

    pub fn mark(&self) {
        self.state.changed.store(now().max(1), Release);
    }

    /// Preset `n` into the hands. An empty one changes nothing.
    fn load(&self, n: usize) -> bool {
        let mut words = self.preset(n);
        if !self.used(&words) {
            return false;
        }
        (self.give)(self.sound(&mut words));
        self.set_name(&self.name_of(words.into_iter()));
        self.state.current.store(n as u32, Relaxed);
        self.state.chosen.store(n as u32, Relaxed);
        self.mark();
        true
    }

    fn save(&self, n: usize) {
        let mut name = self.name();
        if trimmed(&name).is_empty() {
            name = [b' '; NAME];
            let number = n as u32 + 1;
            let text = Text::new().put(b"SUONO ").number(number);
            for (to, from) in name.iter_mut().zip(text.get()) {
                *to = *from;
            }
            self.set_name(&name);
        }
        let mut words = self.pack(&name);
        (self.take)(self.sound(&mut words));
        self.put(n, &words);
        self.state.current.store(n as u32, Relaxed);
        self.state.asked.store(1, Release);
        self.mark();
    }

    /// From MIDI: the task loads it.
    pub fn program_change(&self, n: u32) {
        if n < COUNT as u32 {
            self.state.wanted.store(n + 1, Release);
        }
    }

    // ------------------------------------------------------------ the card

    unsafe fn read_file(&self, path: &[u16; 14]) -> bool {
        let Ok(mut file) = (unsafe { File::open_read(path.as_ptr()) }) else { return false };
        let size = self.size();
        let data = unsafe { core::slice::from_raw_parts_mut(BUFFER.as_ptr() as *mut u8, 4 * size) };
        let length = unsafe { file.read(data) };
        let _ = unsafe { file.close() };
        length == Ok(4 * size)
            && word(0) == self.magic
            && word(1) == VERSION
            && word(2) == checksum(BUFFER.get(3..size).unwrap_or(&[]))
    }

    unsafe fn write_file(&self, path: &[u16; 14]) -> bool {
        let Ok(mut file) = (unsafe { File::create(path.as_ptr()) }) else { return false };
        let data = unsafe { core::slice::from_raw_parts(BUFFER.as_ptr() as *const u8, 4 * self.size()) };
        let written = unsafe { file.write_all(data) };
        let closed = unsafe { file.close() };
        written.is_ok() && closed.is_ok()
    }

    /// Look at the card in the slot, once. A card with presets of its own keeps
    /// them, in place of ours: what was saved here without a card was reported
    /// as not saved, and is still under the hands.
    unsafe fn look(&self) -> bool {
        self.state.card_seen.store(1, Relaxed);
        let found = unsafe { self.read_file(self.file) || self.read_file(self.copy) };
        if found {
            for (n, to) in self.table.iter().enumerate() {
                to.store(word(HEADER + n), Relaxed);
            }
        }
        found
    }

    unsafe fn write(&self) -> bool {
        let settings = (self.settings)();
        let header = [self.magic, VERSION, 0, self.state.current.load(Relaxed)];
        let words = header.into_iter().chain(settings).chain(self.table.iter().map(|w| w.load(Relaxed)));
        for (to, from) in BUFFER.iter().zip(words) {
            to.store(from, Relaxed);
        }
        if let Some(sum) = BUFFER.get(2) {
            sum.store(checksum(BUFFER.get(3..self.size()).unwrap_or(&[])), Relaxed);
        }
        // One of the two is whole whatever happens to the power.
        unsafe { self.write_file(self.copy) && self.write_file(self.file) }
    }

    /// Once, before the first sound: the card's presets or the factory's.
    pub unsafe fn start(&self) {
        for n in 0..COUNT {
            self.put(n, &[0; WORDS]);
        }
        let mut current = (self.fill)(self);
        if unsafe { fs_ready() != 0 && self.look() } {
            current = word(3).min(COUNT as u32 - 1) as usize;
            (self.set)([word(4), word(5), word(6), word(7)]);
        }
        let _ = self.load(current);
        self.state.changed.store(0, Relaxed);
        self.state.ready.store(1, Release);
    }

    pub fn ready(&self) -> bool {
        self.state.ready.load(Acquire) != 0
    }

    /// From the task, every 20 ms.
    pub unsafe fn step(&self) {
        let state = &self.state;
        let wanted = state.wanted.swap(0, AcqRel);
        if wanted != 0 {
            let n = wanted as usize - 1;
            if self.load(n) {
                self.show_place(n);
            }
        }
        let card = unsafe { fs_ready() } != 0;
        if !card {
            state.card_seen.store(0, Relaxed);
        } else if state.card_seen.load(Relaxed) == 0 && unsafe { rec_mode.read() } == 0 {
            unsafe { self.look() };
        }
        let changed = state.changed.load(Acquire);
        if changed == 0 {
            return;
        }
        let asked = state.asked.load(Acquire) != 0;
        // The last preset and the settings wait for a quiet moment.
        if !asked && now().wrapping_sub(changed) < 5000 {
            return;
        }
        if !card {
            // Kept here: a card without presets gets them as soon as it comes.
            if asked {
                state.asked.store(0, Release);
                quiet(2500);
                dialog(b"NON SALVATO", b"MANCA LA SD");
            }
            return;
        }
        if unsafe { rec_mode.read() } != 0 {
            return;
        }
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
    }

    // ------------------------------------------------------------ the page

    /// The page opens on the place chosen.
    pub fn show(&self) {
        self.show_place(self.state.chosen.load(Relaxed) as usize);
    }

    fn show_place(&self, n: usize) {
        let words = self.preset(n);
        let name = self.name_of(words.into_iter());
        dialog(
            Text::new().put(b"PRESET ").number(n as u32 + 1).get(),
            if self.used(&words) { trimmed(&name) } else { b"- VUOTO -" },
        );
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
            _ => 0,
        }
    }

    pub fn turn(&self, encoder: u32, delta: i32) {
        if !self.ready() {
            return;
        }
        let state = &self.state;
        let chosen = state.chosen.load(Relaxed) as usize;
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
                self.mark();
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
            _ => {}
        }
    }
}
