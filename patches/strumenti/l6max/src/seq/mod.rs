//! The sequencer: one line of up to 64 steps, a note or a chord each, for OCTO,
//! GRANA and MIDI OUT. LEVEL held opens it, LEVEL pressed closes it, and it goes
//! on playing. Open, SUB MIX has the steps' notes and, pressed again, their
//! chords; AUX 1 what the steps have in common, the outputs, the patterns.
//! A mute button silences its step, held it skips it. SCENE A-D are steps 1-32,
//! pressed again 33-64. PLAY/STOP starts and stops, TAP beats the tempo.
//!
//! A task of its own keeps the time, over the display's and the card's. What
//! goes to MIDI OUT takes the way of the mixer's own messages, which the stock
//! code never puts inside a long message on its way from USB.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::presets::{Bank, COUNT, State, WORDS as LONGEST};
use super::text::{self, DIALOG_MAGIC, Text, dialog, row};
use super::{GRANA, INSTRUMENT, OCTO, edit, grana, now, octo, quiet};
use crate::rust::prelude::*;

#[path = "chords.rs"]
mod chords;
#[path = "player.rs"]
mod player;

use chords::{CHORDS, Key, SCALES};
use player::{CLOCK, Common, DIVISIONS, Event, Follower, MUTED, Metronome, PLAYS, Player, SKIPPED, STEPS, Step, written};

macro_rules! cells {
    ($($(#[$note:meta])* $name:ident = $value:expr;)*) => {$(
        $(#[$note])*
        #[unsafe(link_section = ".data.octo")]
        static $name: AtomicU32 = AtomicU32::new($value);
    )*};
}

cells! {
    TASK = 0;
    /// The panel is the sequencer's.
    OPEN = 0;
    /// Which eight steps, and which page of SUB MIX (0-1) and AUX 1 (0-2).
    EIGHT = 0;
    STEP_SIDE = 0;
    COMMON_SIDE = 0;
    /// What PLAY asks: 1 = go, 2 = stop.
    ASKED = 0;
    RUNNING = 0;
    /// The step that sounds, plus one; the first quarter of a beat.
    PLACE = 0;
    BEAT = 0;
    TAPPED_AT = 0;
    TAP_MEAN = 0;

    // The pattern's own.
    LENGTH = 16;
    DIVISION = 6;
    SCALE = 0;
    TONIC = 0;
    NEAR = 0;
    GATE = 50;
    /// Semitones, 24 = none.
    TRANSPOSE = 24;
    VELOCITY = 100;

    // For all of them.
    TEMPO = 120;
    /// 1 = the clock of MIDI IN or USB.
    FOLLOW = 0;
    /// 0 the instrument inside, 1 MIDI OUT, 2 both.
    OUTPUT = 2;
    CHANNEL = 1;
    SEND_CLOCK = 1;
    /// Whole chords on MIDI OUT.
    WHOLE = 1;
}

const START_NOTE: u32 = 60;
const EMPTY: Step = Step { note: START_NOTE, chord: 0, state: PLAYS };
const STEP_WORDS: usize = STEPS / 2;

/// Two steps a word.
#[unsafe(link_section = ".data.octo")]
static LINE: [AtomicU32; STEP_WORDS] = [const { AtomicU32::new(EMPTY.pack() | EMPTY.pack() << 16) }; STEP_WORDS];

fn step(n: u32) -> Step {
    let word = LINE.get(n as usize / 2).map_or(0, |w| w.load(Relaxed));
    Step::unpack(word >> (16 * (n % 2)) & 0xffff)
}

fn set_step(n: u32, to: Step) {
    if let Some(word) = LINE.get(n as usize / 2) {
        let at = 16 * (n % 2);
        word.store(word.load(Relaxed) & !(0xffff << at) | to.pack() << at, Relaxed);
    }
}

fn key() -> Key {
    Key { scale: SCALE.load(Relaxed), tonic: TONIC.load(Relaxed) }
}

fn common() -> Common {
    Common {
        length: LENGTH.load(Relaxed),
        division: DIVISIONS.get(DIVISION.load(Relaxed) as usize).map_or(24, |d| d.1),
        key: key(),
        near: NEAR.load(Relaxed) != 0,
        gate: GATE.load(Relaxed),
        transpose: TRANSPOSE.load(Relaxed) as i32 - 24,
        velocity: VELOCITY.load(Relaxed),
    }
}

pub fn open() -> bool {
    OPEN.load(Acquire) != 0
}

pub fn set_open(on: bool) {
    OPEN.store(u32::from(on), Release);
    if on {
        ensure_task();
    }
    lamp();
}

pub fn running() -> bool {
    RUNNING.load(Relaxed) != 0
}

// ---------------------------------------------------------------- time

fn ensure_task() {
    if TASK.load(Relaxed) != 0 || unsafe { xSchedulerRunning.read() } == 0 {
        return;
    }
    if TASK.compare_exchange(0, 1, AcqRel, Acquire).is_ok()
        && unsafe { spawn_task(task, c"Sequencer", 1024, core::ptr::null_mut(), 14) }.is_err()
    {
        TASK.store(0, Release);
    }
}

/// Bytes for MIDI OUT, together.
struct Out {
    bytes: [u8; 96],
    len: usize,
}

impl Out {
    const NEW: Self = Self { bytes: [0; 96], len: 0 };

    fn put(&mut self, message: &[u8]) {
        if self.len + message.len() > self.bytes.len() {
            self.send();
        }
        for byte in message {
            if let Some(to) = self.bytes.get_mut(self.len) {
                *to = *byte;
                self.len += 1;
            }
        }
    }

    fn send(&mut self) {
        if self.len != 0 {
            // Route 1: whole messages, after any long one from the computer.
            unsafe { din_midi_queue_send(self.bytes.as_ptr(), self.len as u32, 1) };
            self.len = 0;
        }
    }
}

/// Where the notes go. A change of it closes the ones that sound where they
/// were opened.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Where {
    instrument: u32,
    /// MIDI channel from 1, 0 = no MIDI OUT.
    channel: u32,
    whole: bool,
}

impl Where {
    fn now() -> Self {
        let output = OUTPUT.load(Relaxed);
        Self {
            instrument: if output == 1 { 0 } else { INSTRUMENT.load(Relaxed) },
            channel: if output == 0 { 0 } else { CHANNEL.load(Relaxed).max(1).min(16) },
            whole: WHOLE.load(Relaxed) != 0,
        }
    }

    fn inside(self, event: Event) {
        let (note, velocity) = match event {
            Event::On(note, velocity) => (note, velocity),
            Event::Off(note) => (note, 0),
        };
        match self.instrument {
            OCTO => octo::keys::play(note, velocity),
            GRANA => grana::keys::play(note, velocity),
            _ => {}
        }
    }

    fn outside(self, out: &mut Out, event: Event) {
        if self.channel == 0 {
            return;
        }
        let channel = (self.channel - 1) as u8;
        match event {
            Event::On(note, velocity) => out.put(&[0x90 | channel, note as u8, velocity as u8]),
            Event::Off(note) => out.put(&[0x80 | channel, note as u8, 0]),
        }
    }
}

/// aux-stereo hears every clock that comes in: how many so far, the last Start,
/// Continue or Stop with a count of them, the clocks there were then, when the
/// last clock came and how far they are.
#[derive(Clone, Copy)]
struct Heard {
    clocks: u32,
    transport: u32,
    then: u32,
    since: u32,
    period: f32,
}

fn hear() -> Heard {
    let mut words = [0u32; 5];
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x10a, 0, words.as_mut_ptr() as usize as i32, 0) };
    let [clocks, transport, then, at, period] = unsafe { (&raw const words).read_volatile() };
    Heard { clocks, transport, then, since: now().wrapping_sub(at), period: f32::from_bits(period) }
}

/// The LFOs and GRANA's tempo follow the sequencer's clock.
fn tell_clock(byte: u32) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x109, 0, 0, byte) };
}

const LOST_MS: u32 = 500;

unsafe extern "C" fn task(_: *mut u8) {
    let mut inside = Player::NEW;
    let mut outside = Player::NEW;
    let mut metronome = Metronome::NEW;
    let mut follower = Follower::NEW;
    let mut out = Out::NEW;
    let mut places = Where::now();
    outside.whole = places.whole;
    let mut last = now();
    let mut transport = hear().transport;
    let mut running = false;
    // Ticks since the start.
    let mut count = 0u32;
    // The clock's bytes go out: decided at the start.
    let mut sending = false;
    loop {
        let follow = FOLLOW.load(Relaxed) != 0;
        unsafe { task_delay(if running || follow { 1 } else { 5 }) };
        let at = now();
        let ms = at.wrapping_sub(last);
        last = at;

        let to = Where::now();
        if to != places {
            inside.silence(|e| places.inside(e));
            outside.silence(|e| places.outside(&mut out, e));
            places = to;
            outside.whole = to.whole;
        }

        let heard = if follow { hear() } else { Heard { clocks: 0, transport, then: 0, since: 0, period: 0.0 } };
        let (mut go, mut stop) = (false, false);
        if heard.transport != transport {
            transport = heard.transport;
            match transport & 0xff {
                0xfa => {
                    go = true;
                    follower.rewind(heard.then);
                }
                0xfb if !running => {
                    follower.rewind(heard.then);
                    running = true;
                }
                0xfc => stop = true,
                _ => {}
            }
        }
        match ASKED.swap(0, AcqRel) {
            1 => {
                go = true;
                follower.rewind(heard.clocks);
            }
            2 => stop = true,
            _ => {}
        }
        if stop || go {
            inside.silence(|e| places.inside(e));
            outside.silence(|e| places.outside(&mut out, e));
            if stop && running && sending {
                out.put(&[0xfc]);
            }
            running = false;
        }
        if go {
            inside.rewind();
            outside.rewind();
            metronome.rewind();
            count = 0;
            running = true;
            sending = !follow && SEND_CLOCK.load(Relaxed) != 0;
            if sending {
                out.put(&[0xfa]);
            }
            if !follow {
                tell_clock(0xfa);
            }
        }
        RUNNING.store(u32::from(running), Relaxed);
        if running {
            let ticks = if follow {
                if heard.since > LOST_MS && (inside.sounds() || outside.sounds()) {
                    // The master went away.
                    inside.silence(|e| places.inside(e));
                    outside.silence(|e| places.outside(&mut out, e));
                }
                follower.ticks(heard.clocks, heard.since, heard.period)
            } else {
                metronome.ticks(if go { 0 } else { ms }, TEMPO.load(Relaxed))
            };
            let common = common();
            for _ in 0..ticks {
                if !follow && count % CLOCK == 0 {
                    if sending {
                        out.put(&[0xf8]);
                    }
                    tell_clock(0xf8);
                }
                let place = inside.tick(&common, step, |e| places.inside(e));
                outside.tick(&common, step, |e| places.outside(&mut out, e));
                if let Some(place) = place {
                    PLACE.store(place + 1, Relaxed);
                }
                BEAT.store(u32::from(count % 96 < 24), Relaxed);
                count = count.wrapping_add(1);
            }
        } else {
            PLACE.store(0, Relaxed);
            BEAT.store(0, Relaxed);
        }
        out.send();
    }
}

// ---------------------------------------------------------------- panel

/// PLAY/STOP while the sequencer is open.
pub fn play_button() {
    let go = !running();
    ASKED.store(if go { 1 } else { 2 }, Release);
    quiet(1500);
    dialog(b"SEQUENCER", if go { b"PLAY" } else { b"STOP" });
}

/// The lamp of PLAY: the sequencer's while it is open.
fn lamp() {
    let recorder = unsafe { crate::firmware::rec_mode.read() } != 0;
    unsafe { l6max_play_lamp_set(u32::from(if open() { running() } else { recorder })) };
}

/// From the instruments' task, every 20 ms.
pub fn step_lamps(shown: &mut bool) {
    if open() && *shown != running() {
        *shown = running();
        lamp();
    }
}

/// SCENE A-D: which steps are under the encoders.
pub fn scene_button(n: u32) {
    let was = EIGHT.load(Relaxed);
    EIGHT.store(if was == n { n + 4 } else { n }, Relaxed);
    quiet(1500);
    dialog(b"SEQUENCER", steps_shown().get());
    edit::stale();
}

fn steps_shown() -> Text {
    let first = EIGHT.load(Relaxed) * 8 + 1;
    Text::new().put(b"PASSI ").number(first).put(b"-").number(first + 7)
}

/// TAP on the sequencer's pages.
pub fn tap_button() {
    quiet(1500);
    if FOLLOW.load(Relaxed) != 0 {
        return show_common(TEMPO_AT);
    }
    let at = now();
    let since = at.wrapping_sub(TAPPED_AT.swap(at, Relaxed));
    if (200..=2000).contains(&since) {
        // Hundredths of a millisecond; the first taps count more.
        let mean = TAP_MEAN.load(Relaxed);
        let mean = if mean == 0 { since * 100 } else { (mean * 2 + since * 100) / 3 };
        TAP_MEAN.store(mean, Relaxed);
        TEMPO.store(((6_000_000 + mean / 2) / mean).max(TEMPO_LOW).min(TEMPO_HIGH), Relaxed);
        BANK.mark();
    } else {
        TAP_MEAN.store(0, Relaxed);
    }
    show_common(TEMPO_AT);
}

pub fn beat() -> bool {
    BEAT.load(Relaxed) != 0
}

// ---------------------------------------------------------------- pages

const NOTES_PAGE: usize = 0;
const CHORDS_PAGE: usize = 1;
const COMMON_PAGE: usize = 2;
const OUTPUTS_PAGE: usize = 3;
const PATTERNS_PAGE: usize = 4;

const SUB_MIX: u32 = 7;
const AUX_1: u32 = 4;

pub fn page_of_mode(mode: u32) -> Option<usize> {
    match mode {
        SUB_MIX => Some(NOTES_PAGE + STEP_SIDE.load(Relaxed) as usize % 2),
        AUX_1 => Some(COMMON_PAGE + COMMON_SIDE.load(Relaxed) as usize % 3),
        _ => None,
    }
}

/// `again`: the button of the page already open.
pub fn turn_page(mode: u32, again: bool) {
    let (side, count) = match mode {
        SUB_MIX => (&STEP_SIDE, 2),
        AUX_1 => (&COMMON_SIDE, 3),
        _ => return,
    };
    side.store(if again { (side.load(Relaxed) + 1) % count } else { 0 }, Relaxed);
}

pub fn show_page(page: usize) {
    match page {
        NOTES_PAGE => dialog(b"SEQ NOTE", steps_shown().get()),
        CHORDS_PAGE => dialog(b"SEQ ACCORDI", steps_shown().get()),
        COMMON_PAGE => dialog(b"SEQUENCER", b"GENERALI"),
        OUTPUTS_PAGE => dialog(b"SEQUENCER", b"USCITE"),
        _ => BANK.show(),
    }
}

fn at(encoder: u32) -> u32 {
    EIGHT.load(Relaxed) * 8 + encoder
}

const NOTE_LOW: i32 = 12;
const NOTE_HIGH: i32 = 115;

const NAMES: [&[u8]; 12] =
    [b"DO", b"DO#", b"RE", b"RE#", b"MI", b"FA", b"FA#", b"SOL", b"SOL#", b"LA", b"LA#", b"SI"];

fn name(note: i32) -> &'static [u8] {
    NAMES.get(note.rem_euclid(12) as usize).copied().unwrap_or(b"")
}

fn chord_name(step: Step) -> &'static [u8] {
    CHORDS.get(step.chord as usize).map_or(b"", |c| c.name)
}

/// About what fits the value's line.
const FITS: usize = 13;

fn show_note(n: u32) {
    let step = step(n);
    let title = Text::new().put(b"PASSO ").number(n + 1);
    let title = if step.chord == 0 { title } else { title.put(b" ").put(chord_name(step)) };
    let note = key().nearest(step.note as i32);
    dialog(title.get(), Text::new().put(name(note)).number((note / 12 - 1).max(0) as u32).get());
}

/// The chord, and above it its notes.
fn show_chord(n: u32) {
    let step = step(n);
    let notes = written(step, &common(), false);
    let mut title = Text::new().number(n + 1).put(b":");
    for &note in notes.get() {
        title = title.put(b" ").put(name(note));
    }
    let (root, chord) = (name(key().nearest(step.note as i32)), chord_name(step));
    let value = if root.len() + 1 + chord.len() <= FITS { Text::new().put(root).put(b" ") } else { Text::new() };
    dialog(title.get(), value.put(chord).get());
}

fn show_state(n: u32) {
    let value: &[u8] = match step(n).state {
        PLAYS => b"SUONA",
        MUTED => b"MUTO",
        _ => b"SALTATO",
    };
    dialog(Text::new().put(b"PASSO ").number(n + 1).get(), value);
}

/// The places of AUX 1: eight in common, then the outputs.
const LENGTH_AT: usize = 0;
const DIVISION_AT: usize = 1;
const TEMPO_AT: usize = 2;
const SCALE_AT: usize = 3;
const TONIC_AT: usize = 4;
const NEAR_AT: usize = 5;
const GATE_AT: usize = 6;
const TRANSPOSE_AT: usize = 7;
const OUTPUT_AT: usize = 8;
const CHANNEL_AT: usize = 9;
const FOLLOW_AT: usize = 10;
const SEND_AT: usize = 11;
const WHOLE_AT: usize = 12;
const VELOCITY_AT: usize = 13;

const TEMPO_LOW: u32 = 30;
const TEMPO_HIGH: u32 = 300;

/// Its cell, name, lowest and highest value.
fn place(at: usize) -> Option<(&'static AtomicU32, &'static [u8], u32, u32)> {
    Some(match at {
        LENGTH_AT => (&LENGTH, b"LUNGHEZZA", 1, STEPS as u32),
        DIVISION_AT => (&DIVISION, b"DIVISIONE", 0, DIVISIONS.len() as u32 - 1),
        TEMPO_AT => (&TEMPO, b"TEMPO", TEMPO_LOW, TEMPO_HIGH),
        SCALE_AT => (&SCALE, b"SCALA", 0, SCALES.len() as u32 - 1),
        TONIC_AT => (&TONIC, b"TONICA", 0, 11),
        NEAR_AT => (&NEAR, b"RIVOLTI", 0, 1),
        GATE_AT => (&GATE, b"DURATA", 5, 100),
        TRANSPOSE_AT => (&TRANSPOSE, b"TRASPOSTA", 0, 48),
        OUTPUT_AT => (&OUTPUT, b"USCITA", 0, 2),
        CHANNEL_AT => (&CHANNEL, b"CANALE MIDI OUT", 1, 16),
        FOLLOW_AT => (&FOLLOW, b"CLOCK", 0, 1),
        SEND_AT => (&SEND_CLOCK, b"INVIA CLOCK", 0, 1),
        WHOLE_AT => (&WHOLE, b"NOTE MIDI", 0, 1),
        VELOCITY_AT => (&VELOCITY, b"VELOCITY", 1, 127),
        _ => return None,
    })
}

fn show_common(at: usize) {
    let Some((cell, title, ..)) = place(at) else { return };
    let v = cell.load(Relaxed);
    let two = |off: &'static [u8], on: &'static [u8]| Text::new().put(if v == 0 { off } else { on });
    let value = match at {
        LENGTH_AT => Text::new().number(v).put(if v == 1 { b" PASSO" } else { b" PASSI" }),
        DIVISION_AT => Text::new().put(DIVISIONS.get(v as usize).map_or(b"", |d| d.0)),
        TEMPO_AT if FOLLOW.load(Relaxed) != 0 => {
            let heard = hear();
            if heard.since < LOST_MS && heard.period > 1.0 {
                Text::new().put(b"EXT ").number((2500.0 / heard.period + 0.5) as u32)
            } else {
                Text::new().put(b"EXT ---")
            }
        }
        TEMPO_AT => Text::new().number(v).put(b" BPM"),
        SCALE_AT => Text::new().put(SCALES.get(v as usize).map_or(b"", |s| s.name)),
        TONIC_AT => Text::new().put(name(v as i32)),
        NEAR_AT => two(b"FERMI", b"AUTO"),
        GATE_AT if v >= 100 => Text::new().put(b"LEGATO"),
        GATE_AT => Text::new().number(v).put(b" %"),
        TRANSPOSE_AT => Text::new().signed(v as i32 - 24),
        OUTPUT_AT => Text::new().put([&b"INTERNO"[..], b"MIDI OUT", b"TUTTI E DUE"].get(v as usize).copied().unwrap_or(b"")),
        FOLLOW_AT => two(b"INTERNO", b"ESTERNO"),
        SEND_AT => two(b"NO", b"SI"),
        WHOLE_AT => two(b"MAX 4", b"TUTTE"),
        _ => Text::new().number(v),
    };
    dialog(title, value.get());
}

fn turn_common(at: usize, delta: i32) {
    let Some((cell, _, low, high)) = place(at) else { return };
    let v = cell.load(Relaxed);
    let to = match at {
        TEMPO_AT if FOLLOW.load(Relaxed) != 0 => v,
        LENGTH_AT | TEMPO_AT | GATE_AT | VELOCITY_AT => {
            low + text::slide(v.saturating_sub(low), text::hurry(delta, high - low), (high - low) as i32)
        }
        _ => low + text::choose(v.saturating_sub(low), delta, high - low + 1),
    };
    cell.store(to, Relaxed);
    if at >= OUTPUT_AT && at != VELOCITY_AT || at == TEMPO_AT {
        BANK.mark();
    }
    show_common(at);
}

pub fn page_row(page: usize, encoder: u32) -> u32 {
    let n = at(encoder);
    match page {
        NOTES_PAGE => row((key().nearest(step(n).note as i32) - NOTE_LOW).max(0) as u32, (NOTE_HIGH - NOTE_LOW) as u32),
        CHORDS_PAGE => row(step(n).chord, CHORDS.len() as u32 - 1),
        COMMON_PAGE | OUTPUTS_PAGE => {
            let at = encoder as usize + if page == OUTPUTS_PAGE { 8 } else { 0 };
            place(at).map_or(0, |(cell, _, low, high)| row(cell.load(Relaxed).saturating_sub(low), high - low))
        }
        _ => BANK.ring(encoder),
    }
}

pub fn page_turn(page: usize, encoder: u32, delta: i32) {
    quiet(1500);
    let n = at(encoder);
    let mut step = step(n);
    match page {
        NOTES_PAGE => {
            let key = key();
            let mut note = key.nearest(step.note as i32);
            for _ in 0..delta.unsigned_abs().min(12) {
                let next = key.next(note, delta > 0);
                if (NOTE_LOW..=NOTE_HIGH).contains(&next) {
                    note = next;
                }
            }
            step.note = note as u32;
            set_step(n, step);
            show_note(n);
        }
        CHORDS_PAGE => {
            step.chord = text::slide(step.chord, delta, CHORDS.len() as i32 - 1);
            set_step(n, step);
            show_chord(n);
        }
        COMMON_PAGE => turn_common(encoder as usize, delta),
        OUTPUTS_PAGE => turn_common(8 + encoder as usize, delta),
        _ => BANK.turn(encoder, delta),
    }
}

pub fn page_look(page: usize, encoder: u32) {
    match page {
        NOTES_PAGE => show_note(at(encoder)),
        CHORDS_PAGE => show_chord(at(encoder)),
        COMMON_PAGE => show_common(encoder as usize),
        OUTPUTS_PAGE => show_common(8 + encoder as usize),
        _ => BANK.tell(encoder),
    }
}

/// How long a mute button is held to skip its step.
pub const HELD_MS: u32 = 600;

/// A mute button let go (`held` = false) or held: its step muted or skipped, or
/// playing again.
pub fn page_state(page: usize, encoder: u32, held: bool) {
    if page > CHORDS_PAGE {
        return;
    }
    let n = at(encoder);
    let mut step = step(n);
    step.state = match step.state {
        PLAYS => if held { SKIPPED } else { MUTED },
        MUTED if held => SKIPPED,
        _ => PLAYS,
    };
    set_step(n, step);
    quiet(1500);
    show_state(n);
}

/// The mutes' lamps: lit a muted step, blinking a skipped one; the step that
/// sounds the other way round.
pub fn page_mutes(page: usize) -> u32 {
    if page > CHORDS_PAGE {
        return 0;
    }
    let sounds = PLACE.load(Relaxed);
    let blink = now() / 200 & 1;
    (0..8).fold(0, |bits, encoder| {
        let n = at(encoder);
        let lit = match step(n).state {
            PLAYS => 0,
            MUTED => 1,
            _ => blink,
        };
        bits | (lit ^ u32::from(sounds == n + 1)) << encoder
    })
}

// ---------------------------------------------------------------- patterns

/// Name 3 words, the steps, room for four controls and for length, force,
/// chance and repeats of each step, the common values, 1 used.
const LATER: usize = 2 * STEPS;
const COMMON_WORDS: usize = 6;
const WORDS: usize = 3 + STEP_WORDS + LATER + COMMON_WORDS + 1;
const _: () = assert!(WORDS <= LONGEST);

#[unsafe(link_section = ".data.octo")]
static TABLE: [AtomicU32; COUNT * WORDS] = [const { AtomicU32::new(0) }; COUNT * WORDS];

#[unsafe(link_section = ".data.octo")]
pub static BANK: Bank = Bank {
    table: &TABLE,
    words: WORDS,
    name_words: 3,
    magic: u32::from_le_bytes(*b"SEQ1"),
    stem: b"SEQ",
    nouns: [b"PATTERN ", b" PATTERN", b"1 PATTERN"],
    take,
    give,
    busy: || false,
    settings: || {
        let bits = FOLLOW.load(Relaxed) | OUTPUT.load(Relaxed) << 1 | SEND_CLOCK.load(Relaxed) << 3 | WHOLE.load(Relaxed) << 4;
        [TEMPO.load(Relaxed), CHANNEL.load(Relaxed), bits, 0]
    },
    set: |[tempo, channel, bits, _]| {
        TEMPO.store(tempo.max(TEMPO_LOW).min(TEMPO_HIGH), Relaxed);
        CHANNEL.store(channel.max(1).min(16), Relaxed);
        FOLLOW.store(bits & 1, Relaxed);
        OUTPUT.store((bits >> 1 & 3).min(2), Relaxed);
        SEND_CLOCK.store(bits >> 3 & 1, Relaxed);
        WHOLE.store(bits >> 4 & 1, Relaxed);
    },
    fill,
    state: State::NEW,
};

/// The pattern's own values, a byte each, in the order they are stored.
const OWN: [usize; 8] = [LENGTH_AT, DIVISION_AT, SCALE_AT, TONIC_AT, NEAR_AT, GATE_AT, TRANSPOSE_AT, VELOCITY_AT];

fn take(words: &mut [u32]) {
    for (to, from) in words.iter_mut().zip(&LINE) {
        *to = from.load(Relaxed);
    }
    let own = OWN.map(|at| place(at).map_or(0, |(cell, ..)| cell.load(Relaxed)));
    for (to, four) in words.iter_mut().skip(STEP_WORDS + LATER).zip(own.chunks(4)) {
        *to = four.iter().rev().fold(0, |w, v| w << 8 | v & 0xff);
    }
}

fn give(words: &[u32]) {
    for (to, from) in LINE.iter().zip(words) {
        to.store(*from, Relaxed);
    }
    for (n, at) in OWN.iter().enumerate() {
        let word = words.get(STEP_WORDS + LATER + n / 4).copied().unwrap_or(0);
        if let Some((cell, _, low, high)) = place(*at) {
            cell.store((word >> (8 * (n % 4)) & 0xff).max(low).min(high), Relaxed);
        }
    }
}

/// A few to start from: note, chord, state of each step; the rest stays as an
/// empty pattern has it.
type Made = (&'static [u8], &'static [(u8, u8, u8)], [u8; 8]);
const FACTORY: [Made; 5] = [
    (b"INIZIO", &[], [16, 6, 0, 0, 0, 50, 24, 100]),
    // LA m9, FA MAJ9, DO ADD9, SOL 13.
    (b"QUATTRO", &[(57, 22, 0), (53, 21, 0), (48, 18, 0), (55, 27, 0)], [4, 0, 0, 0, 1, 95, 24, 90]),
    // RE m11, MISTICO, TRISTANO, QUARTE: for OCTO.
    (b"NEBBIA", &[(50, 25, 0), (49, 37, 0), (53, 36, 0), (52, 34, 0), (48, 26, 0), (46, 20, 0)], [6, 0, 0, 0, 1, 100, 24, 80]),
    (
        b"PENTA",
        &[
            (57, 0, 0), (64, 0, 0), (60, 0, 0), (67, 0, 0), (69, 0, 0), (64, 0, 1), (72, 0, 0), (60, 0, 0),
            (57, 0, 0), (62, 0, 0), (67, 0, 1), (64, 0, 0), (74, 0, 0), (69, 0, 0), (60, 0, 2), (62, 0, 0),
        ],
        [16, 6, 10, 9, 0, 45, 24, 100],
    ),
    // Chords of the scale: LA minore armonica.
    (b"IN SCALA", &[(57, 41, 0), (62, 41, 0), (55, 41, 0), (60, 41, 0), (53, 41, 0), (59, 41, 0), (52, 41, 0), (57, 40, 0)], [8, 2, 2, 9, 1, 90, 24, 95]),
];

fn fill(bank: &Bank) -> usize {
    for (n, (name, steps, own)) in FACTORY.iter().enumerate() {
        bank.make(n, name, |words| {
            for (i, to) in words.iter_mut().take(STEP_WORDS).enumerate() {
                let bits = |n: usize| {
                    steps.get(n).map_or(EMPTY, |&(note, chord, state)| Step { note: note.into(), chord: chord.into(), state: state.into() }).pack()
                };
                *to = bits(2 * i) | bits(2 * i + 1) << 16;
            }
            for (to, four) in words.iter_mut().skip(STEP_WORDS + LATER).zip(own.chunks(4)) {
                *to = four.iter().rev().fold(0, |w, &v| w << 8 | u32::from(v));
            }
        });
    }
    0
}
