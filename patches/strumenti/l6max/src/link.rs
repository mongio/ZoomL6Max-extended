//! The web editor: OCTO, GRANA, the sequencer, their presets and the mixer's own values over
//! the Editor port, in messages of ours (`wire.rs`). The stock code looks at them,
//! does not know the number and lets them be.
//!
//! A value moves at once. The rest waits for the instruments' task, which also
//! sends what has changed, as long as the editor goes on asking: a mixer
//! without an editor never says a word.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::lfo_ask;
use super::pad_ask::{self, Ask};
use super::presets::{BANKS, Bank, COUNT, PART};
use super::text::{DIALOG_MAGIC, Text, dialog};
use super::wire::{Block, LONGEST, OURS, Out, Queue, unpacked};
use super::{AUDIO_ON, GRANA, INSTRUMENT, LEVEL, LOAD, LOAD_MAX, OCTO, OWN_LOAD, edit, ensure_task, filter, grana, hertz, megahertz, now, octo, quiet, seq, switch};
use crate::firmware::rec_mode;
use crate::rust::prelude::*;
use core::sync::atomic::{AtomicU32, Ordering::*};

/// Another number, another way to talk.
const VERSION: u32 = 1;

// The commands; the answer has the same number.
const HELLO: u8 = 0x00;
/// Which one [, 1 = all of it now]: its values, now and when they change.
const FOLLOW: u8 = 0x01;
/// Which one, value, 14 bits.
const SET: u8 = 0x02;
/// Which one, preset.
const LOAD_PRESET: u8 = 0x03;
const SAVE_PRESET: u8 = 0x04;
/// Which one, twelve letters.
const RENAME: u8 = 0x05;
const EMPTY_PRESET: u8 = 0x06;
/// Which one, bank.
const BANK: u8 = 0x07;
/// Which one, first preset, how many (eight at most).
const READ: u8 = 0x08;
/// Which one, bank, preset, its words packed.
const WRITE: u8 = 0x09;
/// Which one, what, 14 bits.
const ORDER: u8 = 0x0a;
/// First file, 14 bits: eight of the samples' list.
const FILES: u8 = 0x0b;
/// Layer, its two words packed.
const SOURCE: u8 = 0x0c;
/// Which one: the bank goes on the card now.
const KEEP: u8 = 0x0d;
/// The effects of ours (1.6). 1: effect, parameter, value (14 bits); 2: type,
/// variant; 3: slot, 1 = the effect button goes through all of them.
const EFFECT: u8 = 0x10;
/// A control of the mixer the editor has just moved, by its place in the Control
/// Change map: only for the display.
const MOVED: u8 = 0x11;
/// The sequencer's steps (1.7). Which eight; the answer has their bytes packed.
const STEPS: u8 = 0x12;
/// First step, the page that says it (0x7f: none), then their bytes packed:
/// sixteen at most.
const PUT_STEPS: u8 = 0x13;
/// Only from here: 1 while it goes, the step that sounds plus one.
const BEATING: u8 = 0x14;
/// The pads (1.8, `comune/pad_ask.rs`). Scene (4: now), pad; the answer has both, what
/// it has (0 leave, 1 nothing, 2 a file), whether the file is there, level, mode,
/// fades (14 bits), send, folder and the name packed, 16 bits a letter. 0x7f and
/// 0x3fff: left as it is.
const PAD: u8 = 0x15;
/// The same without "there"; the answer: scene, pad, how it went. With pad 0x7f the
/// scene's "one at a time" instead: 0, 1, 0x7f.
const PUT_PAD: u8 = 0x16;
/// Which option, value.
const PAD_OPTION: u8 = 0x17;
/// The channels' filters (1.9): what, value (14 bits). 0 the switch, 1 how much they
/// ring, 2-9 a channel's knob, 0-127, with 128 more if it has its filter.
const FILTER: u8 = 0x18;
/// The LFOs (1.9, `comune/lfo_ask.rs`). Scene (4: now), which one, its word packed.
const LFO: u8 = 0x19;
/// Only from here: how the processor is.
const METER: u8 = 0x0f;

/// The third one that can be followed: the mixer.
const MIXER: u32 = 3;
/// And the effects: type, Room's and Spring's choice (16 bits, 0x100 = all), then
/// eight values (16 bits) for each: TIMELAG, CORALE, SCIA, ORBITAL, CORO DELAY.
const EFFECTS: u32 = 4;
/// And the sequencer. Its presets are long: READ and WRITE have a part of them
/// after the place, and one that is not there is a part 0 without words.
const SEQUENCER: u32 = 5;
/// And the pads: `pad_ask::Report`.
const PADS: u32 = 6;
/// And the filters and the LFOs: the switch, how much they ring, the eight knobs;
/// then `lfo_ask::Report`.
const MOVERS: u32 = 7;
const FOLLOWED: usize = 7;
const AT_ONCE: usize = 8;

#[unsafe(link_section = ".data.octo")]
static QUEUE: Queue = Queue::NEW;

/// What was sent last of each. The task's.
#[unsafe(link_section = ".data.octo")]
static mut SENT: [Block; FOLLOWED] = [Block::NEW; FOLLOWED];

/// A SysEx of the Editor port, whole: its length, then its bytes from F0 to F7.
#[function_call_pre_hook(editor_message, at = 0x8003_e688)]
pub unsafe fn octo_editor(message: *const u8) {
    let length = unsafe { (message as *const u32).read() } as usize;
    if !(7..=LONGEST).contains(&length) {
        return;
    }
    let bytes = unsafe { core::slice::from_raw_parts(message.add(4), length) };
    let (Some(0x52), Some(&OURS), Some(body)) = (bytes.get(1), bytes.get(4), bytes.get(5..length - 1)) else { return };
    ensure_task();
    AUDIO_ON.store(1, Release);
    match *body {
        [SET, which, index, low, high] => {
            let (index, value) = (usize::from(index), u32::from(low) | u32::from(high) << 7);
            match u32::from(which) {
                OCTO => octo::set(index, value),
                GRANA => grana::set_value(index, value),
                SEQUENCER => seq::put_value(index, value),
                _ => return,
            }
            news(VALUE, which.into(), index as u32);
            edit::stale();
        }
        [PUT_STEPS, first, page, ref packed @ ..] => {
            let mut bytes = unpacked(packed);
            let mut n = u32::from(first);
            while n < 64 {
                let mut step = [0; seq::STEP_BYTES];
                let got = step.iter_mut().zip(&mut bytes).map(|(to, from)| *to = from).count();
                if got < seq::STEP_BYTES {
                    break;
                }
                seq::put_step(n, step);
                n += 1;
            }
            if page < 0x7f {
                news(STEP, page.into(), first.into());
            }
            edit::stale();
        }
        _ => {
            QUEUE.push(body);
        }
    }
}

/// What the display has to say of the last thing the editor did, 0 = nothing:
/// a kind, then two small numbers (8 bits each).
#[unsafe(link_section = ".data.octo")]
static NEWS: AtomicU32 = AtomicU32::new(0);
/// Which one, value.
const VALUE: u32 = 1;
/// Which one, what; the order's value is in `NEWS_VALUE`.
const ORDERED: u32 = 2;
const PLACE: u32 = 3;
const NAMED: u32 = 4;
const LAYER: u32 = 5;
/// The sequencer's page, step.
const STEP: u32 = 6;
/// What of the filters.
const FILTERED: u32 = 7;
/// The effects' patch says these: `what` (1-4), its two numbers.
const FROM_EFFECTS: u32 = 8;
#[unsafe(link_section = ".data.octo")]
static NEWS_VALUE: AtomicU32 = AtomicU32::new(0);

fn bank_of(which: u32) -> Option<&'static Bank> {
    match which {
        OCTO => Some(&octo::BANK),
        GRANA => Some(&grana::BANK),
        SEQUENCER => Some(&seq::BANK),
        _ => None,
    }
}

fn news(kind: u32, a: u32, b: u32) {
    NEWS.store(kind << 16 | (a & 0xff) << 8 | b & 0xff, Release);
}

/// The display follows the editor as it does the knobs. From the task, a step
/// after what it tells: a page that opened is already there.
fn tell_display() {
    let news = NEWS.swap(0, AcqRel);
    if news == 0 || !edit::recorder() {
        return;
    }
    let (kind, a, b) = (news >> 16, news >> 8 & 0xff, news & 0xff);
    let bank = bank_of(a).unwrap_or(&octo::BANK);
    quiet(1500);
    match kind {
        VALUE if a == SEQUENCER => seq::show_common(b as usize),
        STEP => seq::show_step(a as usize, b),
        VALUE if a == GRANA => grana::show::show(b as usize),
        VALUE => octo::show(b as usize),
        ORDERED => tell_order(a, b, NEWS_VALUE.load(Relaxed)),
        PLACE => bank.show_place(b as usize),
        NAMED => {
            let name = bank.name_now();
            dialog(b"NOME", if name.get().is_empty() { b"-" } else { name.get() });
        }
        LAYER => grana::show_source(b as usize),
        FILTERED => match a {
            0 => filter::show_switch(),
            2.. => filter::show(a as usize - 2),
            _ => {}
        },
        _ => {
            let mut said = [0u8; 48];
            let words = [kind.wrapping_sub(FROM_EFFECTS), a, b, said.as_mut_ptr() as u32];
            effects(4, words.as_ptr() as u32);
            // Written behind the compiler's back.
            let said = unsafe { (&raw const said).read_volatile() };
            let [title, value, texts @ ..] = &said;
            let (first, second) = texts.split_at(23);
            let (Some(title), Some(value)) = (first.get(..usize::from(*title)), second.get(..usize::from(*value))) else {
                return;
            };
            if !title.is_empty() && !value.is_empty() {
                dialog(title, value);
            }
        }
    }
}

fn tell_order(which: u32, what: u32, value: u32) {
    let on: &[u8] = if value != 0 { b"ACCESO" } else { b"SPENTO" };
    if which == SEQUENCER {
        // Its own pages show it.
        if !seq::open() {
            dialog(b"SEQUENCER", if value != 0 { b"PLAY" } else { b"STOP" });
        }
        return;
    }
    match what {
        0 => dialog(if which == GRANA { b"GRANA" } else { b"OCTO" }, on),
        1 => dialog(b"HOLD", on),
        2 => {
            let text = match value {
                0 => Text::new().put(b"SPENTO"),
                1..=16 => Text::new().number(value),
                _ => Text::new().put(b"TUTTI"),
            };
            dialog(b"CANALE MIDI", text.get());
        }
        _ if which == GRANA => grana::show_order(what, value),
        _ => {}
    }
}

fn send(mut out: Out) {
    let bytes = out.end();
    // The Editor port is cable 2.
    unsafe { usb_midi_queue_send(bytes.as_ptr(), bytes.len() as u32, 2) };
}

/// The task's part.
pub struct Link {
    /// When the editor asked for each last, and whether it wants all of it.
    asked_at: [Option<u32>; FOLLOWED],
    whole: [bool; FOLLOWED],
    sent_at: [u32; FOLLOWED],
    metered_at: u32,
    beat: (u32, u32),
    /// The pads' task is at something, for an answer with this number.
    waiting: Option<u8>,
}

impl Link {
    pub const NEW: Self = Self { asked_at: [None; FOLLOWED], whole: [false; FOLLOWED], sent_at: [0; FOLLOWED], metered_at: 0, beat: (0, 0), waiting: None };

    /// Every 20 ms.
    pub unsafe fn step(&mut self) {
        tell_display();
        if self.waiting.is_some() {
            let mut ask = Ask::NEW;
            if posted(pad_ask::COLLECT, &mut ask) {
                self.tell_pad(&ask);
                self.waiting = None;
            }
        }
        let mut buffer = [0; 256];
        for _ in 0..4 {
            let Some(message) = QUEUE.pop(&mut buffer) else { break };
            unsafe { self.answer(message) };
        }
        let mut playing = false;
        for n in 0..FOLLOWED {
            let Some(at) = self.asked_at[n] else { continue };
            if now().wrapping_sub(at) > 4000 {
                self.asked_at[n] = None;
                continue;
            }
            playing |= n < 2;
            if n as u32 + 1 == SEQUENCER {
                let beat = seq::beating();
                if self.whole[n] || beat != self.beat {
                    self.beat = beat;
                    send(Out::new(BEATING).plain(beat.0).plain(beat.1));
                }
            }
            unsafe { self.tell(n) };
        }
        if playing && now().wrapping_sub(self.metered_at) >= 500 {
            self.metered_at = now();
            send(
                Out::new(METER)
                    .plain(INSTRUMENT.load(Relaxed))
                    .plain(LEVEL.load(Relaxed))
                    .wide(OWN_LOAD.load(Relaxed) / 16)
                    .wide(LOAD.load(Relaxed))
                    .wide(LOAD_MAX.load(Relaxed))
                    .wide(megahertz()),
            );
        }
    }

    /// Send what is followed, if it changed.
    unsafe fn tell(&mut self, n: usize) {
        if now().wrapping_sub(self.sent_at[n]) < 40 {
            return;
        }
        let which = n as u32 + 1;
        let mut block = Block::NEW;
        if which == MIXER {
            unsafe { mixer_values(&mut block) };
        } else if which == PADS {
            let mut report: pad_ask::Report = [0; 45];
            pads(pad_ask::REPORT, report.as_mut_ptr() as u32);
            let report = unsafe { (&raw const report).read_volatile() };
            report.into_iter().for_each(|byte| block.byte(byte.into()));
        } else if which == MOVERS {
            block.byte(u32::from(filter::on()));
            block.byte(filter::ring());
            (0..8).for_each(|n| block.byte(filter::knob(n)));
            let mut report: lfo_ask::Report = [lfo_ask::NOT_KEPT; 10];
            lfos(lfo_ask::REPORT, report.as_mut_ptr() as u32);
            let report = unsafe { (&raw const report).read_volatile() };
            report.into_iter().for_each(|word| block.word(word));
        } else if which == EFFECTS {
            let mut halves = [0u16; 3 + 5 * 8];
            effects(0, halves.as_mut_ptr() as u32);
            for half in halves {
                block.half(u32::from(half));
            }
        } else {
            let Some(bank) = bank_of(which) else { return };
            block.byte(INSTRUMENT.load(Relaxed));
            let card = u32::from(unsafe { fs_ready() } != 0);
            let recording = u32::from(unsafe { rec_mode.read() } != 0);
            block.byte(card | recording << 1 | bank.pending() << 2);
            bank.report(&mut block);
            match which {
                GRANA => grana::report(&mut block),
                SEQUENCER => seq::report(&mut block),
                _ => octo::report(&mut block),
            }
        }
        let sent = unsafe { &mut (*core::ptr::addr_of_mut!(SENT))[n] };
        if !self.whole[n] && *sent == block {
            return;
        }
        self.whole[n] = false;
        self.sent_at[n] = now();
        send(Out::new(FOLLOW).plain(which).packed(block.get().iter().copied()));
        *sent = block;
    }

    fn tell_pad(&self, ask: &Ask) {
        let small = |v: u32| v.min(0x7f);
        let wide = |v: u32| v.min(0x3fff);
        if self.waiting == Some(PUT_PAD) {
            let pad = if ask.what == pad_ask::ALONE { 0x7f } else { ask.pad };
            return send(Out::new(PUT_PAD).plain(ask.scene).plain(pad).plain(ask.result));
        }
        let name = ask.name.iter().take_while(|&&c| c != 0).flat_map(|c| c.to_le_bytes());
        send(
            Out::new(PAD)
                .plain(ask.scene)
                .plain(ask.pad)
                .plain(ask.kind)
                .plain(ask.found)
                .plain(small(ask.level))
                .plain(small(ask.mode))
                .wide(wide(ask.fade_in))
                .wide(wide(ask.fade_out))
                .plain(small(ask.send))
                .plain(small(ask.folder))
                .packed(name),
        );
    }

    /// To the pads' own task: what it says comes back in a later step.
    fn ask_pads(&mut self, command: u8, mut ask: Ask) {
        if self.waiting.is_none() && posted(pad_ask::POST, &mut ask) {
            self.waiting = Some(command);
        }
        // Or else the editor asks again: it waits for each answer.
    }

    unsafe fn answer(&mut self, message: &[u8]) {
        let Some((&command, rest)) = message.split_first() else { return };
        let number = |n: usize| rest.get(n).map_or(0, |b| u32::from(*b));
        let which = number(0);
        match (command, bank_of(which)) {
            (READ, Some(bank)) if which == SEQUENCER => {
                let n = number(1) as usize;
                if n >= COUNT {
                    return;
                }
                let words = bank.preset(n);
                let there = bank.used(&words);
                for (part, words) in words.chunks(PART).take(if there { bank.parts() } else { 1 }).enumerate() {
                    let words = if there { words } else { &[] };
                    let out = Out::new(READ).plain(which).plain(bank.here()).plain(n as u32).plain(part as u32);
                    send(out.packed(words.iter().flat_map(|w| w.to_le_bytes())));
                }
            }
            (WRITE, Some(bank)) if which == SEQUENCER => {
                let taken = bank.accept_part(number(1), number(2) as usize, number(3) as usize, unpacked(rest.get(4..).unwrap_or(&[])));
                send(Out::new(WRITE).plain(which).plain(number(1)).plain(number(2)).plain(u32::from(taken)).plain(number(3)));
            }
            (STEPS, _) => {
                let eight = which % 8;
                send(Out::new(STEPS).plain(eight).packed((0..8).flat_map(|n| seq::step_bytes(eight * 8 + n))));
            }
            (PAD, _) => self.ask_pads(PAD, Ask { scene: which, pad: number(1), ..Ask::NEW }),
            (PUT_PAD, _) if number(1) == 0x7f => {
                self.ask_pads(PUT_PAD, Ask { what: pad_ask::ALONE, scene: which, kind: number(2), ..Ask::NEW });
            }
            (PUT_PAD, _) => {
                let wide = |n: usize| number(n) | number(n + 1) << 7;
                let mut ask = Ask {
                    what: pad_ask::WRITE,
                    scene: which,
                    pad: number(1),
                    kind: number(2),
                    level: number(3),
                    mode: number(4),
                    fade_in: wide(5),
                    fade_out: wide(7),
                    send: number(9),
                    folder: number(10),
                    ..Ask::NEW
                };
                let mut bytes = unpacked(rest.get(11..).unwrap_or(&[]));
                for to in &mut ask.name {
                    let (Some(low), Some(high)) = (bytes.next(), bytes.next()) else { break };
                    *to = u16::from_le_bytes([low, high]);
                }
                self.ask_pads(PUT_PAD, ask);
            }
            (PAD_OPTION, _) => {
                let words = [which, number(1)];
                pads(pad_ask::OPTION, words.as_ptr() as u32);
            }
            (HELLO, _) => send(
                Out::new(HELLO)
                    .plain(VERSION)
                    .plain(u32::from(hertz() == 44_100))
                    .plain(INSTRUMENT.load(Relaxed))
                    .plain(BANKS as u32)
                    .plain(COUNT as u32),
            ),
            (FOLLOW, _) => {
                let n = which.wrapping_sub(1) as usize;
                if n < FOLLOWED {
                    self.whole[n] |= self.asked_at[n].is_none() || number(1) != 0;
                    self.asked_at[n] = Some(now());
                }
            }
            (LOAD_PRESET, Some(bank)) => bank.ask(number(1)),
            (SAVE_PRESET, Some(bank)) => bank.save_in(number(1) as usize),
            (RENAME, Some(bank)) => {
                bank.rename(rest.get(1..).unwrap_or(&[]));
                news(NAMED, which, 0);
            }
            (EMPTY_PRESET, Some(bank)) => {
                bank.empty(number(1) as usize);
                news(PLACE, which, number(1).min(COUNT as u32 - 1));
            }
            (BANK, Some(bank)) => bank.go(number(1)),
            (READ, Some(bank)) => {
                let from = number(1) as usize;
                for n in (from..COUNT).take((number(2) as usize).min(AT_ONCE)) {
                    let words = bank.preset(n);
                    let bytes = words.iter().take(bank.words).flat_map(|w| w.to_le_bytes());
                    send(Out::new(READ).plain(which).plain(bank.here()).plain(n as u32).packed(bytes));
                }
            }
            (WRITE, Some(bank)) => {
                let taken = bank.accept(number(1), number(2) as usize, unpacked(rest.get(3..).unwrap_or(&[])));
                send(Out::new(WRITE).plain(which).plain(number(1)).plain(number(2)).plain(u32::from(taken)));
            }
            (KEEP, Some(bank)) => bank.keep(),
            (ORDER, Some(bank)) => {
                let (what, value) = (number(1), number(2) | number(3) << 7);
                match (which, what) {
                    (SEQUENCER, 1) => seq::play(value != 0),
                    (SEQUENCER, _) => {}
                    (_, 0) => switch(which, value != 0),
                    (OCTO, 1) => octo::keys::set_hold(value != 0),
                    (OCTO, 2) => octo::keys::set_channel(value.min(octo::keys::ALL)),
                    (GRANA, 1) => grana::keys::set_hold(value != 0),
                    (GRANA, 2) => grana::keys::set_channel(value.min(grana::keys::ALL)),
                    (GRANA, _) => grana::order(what, value),
                    _ => {}
                }
                if (1..=5).contains(&what) && which != SEQUENCER {
                    bank.mark();
                }
                if what < 8 {
                    NEWS_VALUE.store(value, Relaxed);
                    news(ORDERED, which, what);
                }
                edit::stale();
            }
            (EFFECT, _) => {
                let words = [number(1), number(2), number(3) | number(4) << 7];
                effects(which, words.as_ptr() as u32);
                if (1..=3).contains(&which) {
                    news(FROM_EFFECTS + which, number(1), number(2));
                }
            }
            (FILTER, _) => {
                let value = number(1) | number(2) << 7;
                match which {
                    0 => filter::set_on(value != 0),
                    1 => filter::choose_ring(value),
                    2..=9 => filter::set_knob(which as usize - 2, value),
                    _ => return,
                }
                news(FILTERED, which, 0);
                edit::stale();
            }
            (LFO, _) => {
                let mut bytes = unpacked(rest.get(2..).unwrap_or(&[]));
                let word = [(); 4].map(|()| bytes.next().unwrap_or(0xff));
                let words = [which, number(1), u32::from_le_bytes(word)];
                lfos(lfo_ask::PUT, words.as_ptr() as u32);
            }
            (MOVED, _) => news(FROM_EFFECTS + 4, which, 0),
            (FILES, _) => {
                let (from, count) = ((number(0) | number(1) << 7) as usize, grana::files::count());
                if from >= count {
                    send(Out::new(FILES).wide(from as u32).wide(count as u32));
                }
                for n in (from..count).take(AT_ONCE) {
                    let out = Out::new(FILES).wide(n as u32).wide(count as u32);
                    send(match grana::files::File::at(n) {
                        Some(file) => {
                            let name = file.letters().take(64).flat_map(u16::to_le_bytes);
                            out.plain(file.folder()).packed(file.hash().to_le_bytes().into_iter().chain(name))
                        }
                        None => out,
                    });
                }
            }
            (SOURCE, _) => {
                let mut words = [0u32; 2];
                for (n, byte) in unpacked(rest.get(1..).unwrap_or(&[])).take(8).enumerate() {
                    words[n / 4 % 2] |= u32::from(byte) << (8 * (n % 4));
                }
                grana::give_source(which as usize, words);
                news(LAYER, GRANA, which % 4);
                edit::stale();
            }
            _ => {}
        }
    }
}

/// pad-per-scena answers: see `comune/pad_ask.rs`.
fn pads(what: u32, at: u32) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, pad_ask::PADS, 0, at as i32, what) };
}

/// aux-stereo answers: see `comune/lfo_ask.rs`.
fn lfos(what: u32, at: u32) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, lfo_ask::LFOS, 0, at as i32, what) };
}

fn posted(what: u32, ask: &mut Ask) -> bool {
    pads(what, &raw mut *ask as u32);
    // Written behind the compiler's back.
    unsafe { (&raw const ask.done).read_volatile() != 0 }
}

/// The effects' own patch answers (0x106): see `keeper.rs` in efx-loader.
pub fn effects(what: u32, at: u32) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x106, 0, at as i32, what) };
}

/// The mixer's 94 values in the order of its Control Change map, 0-127 each, and
/// the scene (over 3: none).
unsafe fn mixer_values(block: &mut Block) {
    unsafe {
        for what in 0..11 {
            for channel in 0..8 {
                let audio = mixer_channel_index(channel);
                let value = match what {
                    _ if audio > 11 => 0xff,
                    0 => mixer_get_eq_gain(audio, 0),
                    1 => mixer_get_eq_frequency(audio, 1),
                    2 => mixer_get_eq_gain(audio, 1),
                    3 => mixer_get_eq_gain(audio, 2),
                    4 => mixer_get_submix(audio),
                    5 => mixer_get_aux(audio, 0),
                    6 => mixer_get_aux(audio, 1),
                    7 => mixer_get_efx(audio, 0),
                    8 => mixer_get_pan(audio),
                    9 => mixer_get_level(audio),
                    _ => mixer_get_mute(audio),
                };
                block.byte(value.min(0xff));
            }
        }
        for slot in [4, 6, 8, 10] {
            block.byte(mixer_get_channel_flag(slot).min(0xff));
        }
        block.byte(mixer_get_efx_type(0).min(0xff));
        block.byte(mixer_get_compressor().min(0xff));
        block.byte(mixer_current_scene().min(0xff));
    }
}
