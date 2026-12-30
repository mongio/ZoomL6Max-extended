//! The sequencer: one line of up to 64 steps, a note or a chord each, for OCTO,
//! GRANA and MIDI OUT. LEVEL held opens it, LEVEL pressed closes it, and it goes
//! on playing. Open, it has all the mixer's buttons but PAN. The steps: SUB MIX
//! notes and chords, EFX how long and how loud, AUX 2 how often and how many
//! times, HIGH FREQ MID LOW a control each. AUX 1: what they have in common,
//! swing and arpeggio, the patterns. What is chosen once is in the menu: outputs,
//! clock, whose the tempo is, whether TAP beats it and the delays follow it.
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
use super::wire::Block;
use super::{GRANA, INSTRUMENT, LAST, OCTO, edit, grana, now, octo, paper, quiet};
use crate::rust::prelude::*;

#[path = "chords.rs"]
mod chords;
#[path = "player.rs"]
mod player;
#[path = "screen.rs"]
pub mod screen;
#[path = "view.rs"]
mod view;

use chords::{CHORDS, Key, SCALES};
use player::{
    CLOCK, Common, DIVISIONS, Event, Extra, Follower, LANES, Line, MUTED, Metronome, PLAYS, Player, RATES, SKIPPED, STEPS, Step, written,
};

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
    /// Which eight steps, and which page of SUB MIX, EFX, AUX 2 (0-1) and AUX 1
    /// (0-2).
    EIGHT = 0;
    STEP_SIDE = 0;
    FORCE_SIDE = 0;
    CHANCE_SIDE = 0;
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
    SWING = 50;
    ARPEGGIO = 0;
    RATE = 0;
    SMOOTH = 0;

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
    /// 1 = a pattern brings the tempo it was saved with.
    OWN_TEMPO = 0;
    /// 0 = on these pages TAP is the effect's.
    TAP_ON = 1;
    /// 1 = the steps shown are those that sound.
    CHASE = 0;
    /// The delays of the effects: 0 their own time, or a place of `FIGURES`, plus one.
    DELAY = 0;
    /// 1 = what the mixer says of itself goes to MIDI OUT too, as it does stock.
    MIXER_OUT = 0;
    /// The time they were last told, ms.
    DELAY_TOLD = 0;
    /// The clock from outside, a quarter at a time: clocks and tick it began with.
    QUARTER_FROM = 0;
    QUARTER_AT = 0;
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

/// How long, how loud, how often, how many times: a byte each.
#[unsafe(link_section = ".data.octo")]
static EXTRA: [AtomicU32; STEPS] = [const { AtomicU32::new(0) }; STEPS];
/// The four controls of a step, a byte each: value plus one, 0 = none.
#[unsafe(link_section = ".data.octo")]
static CONTROLS: [AtomicU32; STEPS] = [const { AtomicU32::new(0) }; STEPS];
/// Which controls they are: the filter, its peak, attack, release.
#[unsafe(link_section = ".data.octo")]
static NUMBERS: [AtomicU32; LANES] = [AtomicU32::new(74), AtomicU32::new(71), AtomicU32::new(73), AtomicU32::new(72)];

fn line(n: u32) -> Line {
    let word = |of: &[AtomicU32]| of.get(n as usize).map_or(0, |w| w.load(Relaxed));
    Line { step: step(n), extra: Extra::unpack(word(&EXTRA)), controls: word(&CONTROLS).to_le_bytes() }
}

fn set_extra(n: u32, to: Extra) {
    if let Some(word) = EXTRA.get(n as usize) {
        word.store(to.pack(), Relaxed);
    }
}

fn set_control(n: u32, lane: usize, to: u8) {
    if let Some(word) = CONTROLS.get(n as usize) {
        let mut bytes = word.load(Relaxed).to_le_bytes();
        if let Some(byte) = bytes.get_mut(lane) {
            *byte = to;
        }
        word.store(u32::from_le_bytes(bytes), Relaxed);
    }
}

fn number_of(lane: usize) -> u32 {
    NUMBERS.get(lane).map_or(1, |n| n.load(Relaxed))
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
        swing: SWING.load(Relaxed),
        arpeggio: ARPEGGIO.load(Relaxed),
        rate: RATES.get(RATE.load(Relaxed) as usize).map_or(0, |r| r.1),
        smooth: SMOOTH.load(Relaxed) != 0,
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

/// The knobs' Control Change, the notes of the pads (60, 62, 64 and 65 at first)
/// and the scenes' Program Change: on the jack they reach the synth that the
/// sequencer plays, and a pad's note lasts as long as its sound. USB has them
/// anyway.
#[function_entry_hook(mixer_midi_not_on_din)]
pub unsafe fn seq_mixer_midi() -> u32 {
    if MIXER_OUT.load(Relaxed) == 0 { hook_done(1) } else { hook_continue() }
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
            Event::Control(lane, value) => {
                let number = number_of(lane as usize);
                match self.instrument {
                    OCTO => octo::keys::turn(number, value),
                    GRANA => grana::keys::turn(number, value),
                    _ => {}
                }
                return;
            }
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
            Event::Control(lane, value) => out.put(&[0xb0 | channel, number_of(lane as usize) as u8, value as u8]),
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
            inside.rewind(at);
            outside.rewind(at);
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
                let place = inside.tick(&common, line, |e| places.inside(e));
                outside.tick(&common, line, |e| places.outside(&mut out, e));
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
    // On its pages the picture says it.
    if edit::active().is_none() {
        quiet(1500);
        dialog(b"SEQUENCER", if go { b"PLAY" } else { b"STOP" });
    }
}

/// The lamp of PLAY: the sequencer's while it is open.
fn lamp() {
    let recorder = unsafe { crate::firmware::rec_mode.read() } != 0;
    unsafe { l6max_play_lamp_set(u32::from(if open() { running() } else { recorder })) };
}

/// From the instruments' task, every 20 ms.
pub fn work(shown: &mut bool) {
    if open() && *shown != running() {
        *shown = running();
        lamp();
    }
    chase();
    tell_delays();
}

/// The eight steps that sound under the encoders, but not while a hand is on
/// them or has just chosen others.
fn chase() {
    let place = PLACE.load(Relaxed);
    let free = now().wrapping_sub(super::QUIET_UNTIL.load(Relaxed)) as i32 >= 0;
    if CHASE.load(Relaxed) == 0 || place == 0 || !free {
        return;
    }
    let eight = (place - 1) / 8;
    if EIGHT.swap(eight, Relaxed) != eight {
        edit::stale();
    }
}

/// The delays' times, in ticks. Their numbers are in the saved settings, so the
/// four of 1.47 are at the end: the menu goes by `BY_LENGTH`.
const FIGURES: [(u32, &[u8]); 12] = [
    (24, b"1/16"),
    (32, b"1/8 T"),
    (48, b"1/8"),
    (72, b"1/8 PUNTATO"),
    (64, b"1/4 T"),
    (96, b"1/4"),
    (144, b"1/4 PUNTATO"),
    (192, b"1/2"),
    (8, b"1/32 T"),
    (12, b"1/32"),
    (16, b"1/16 T"),
    (384, b"1 BATTUTA"),
];
/// `DELAY` for each row of the menu.
const BY_LENGTH: [u32; FIGURES.len() + 1] = [0, 9, 10, 11, 1, 2, 3, 4, 5, 6, 7, 8, 12];

pub fn delay_row() -> u32 {
    let delay = DELAY.load(Relaxed);
    BY_LENGTH.iter().position(|&d| d == delay).unwrap_or(0) as u32
}

pub fn choose_delay(row: u32) {
    choose(DELAY_AT, BY_LENGTH.get(row as usize).copied().unwrap_or(0));
}

/// The delays follow the sequencer, never the other way round. A clock from
/// outside is never still: it is measured over a quarter, and what moves by less
/// than half a hundredth stays.
fn tell_delays() {
    let told = DELAY_TOLD.load(Relaxed);
    let ticks = DELAY.load(Relaxed).checked_sub(1).and_then(|n| FIGURES.get(n as usize)).map(|f| f.0);
    let to = match ticks {
        None => 0,
        Some(ticks) if FOLLOW.load(Relaxed) != 0 => {
            let heard = hear();
            let at = now().wrapping_sub(heard.since);
            let clocks = heard.clocks.wrapping_sub(QUARTER_FROM.load(Relaxed));
            let ms = at.wrapping_sub(QUARTER_AT.load(Relaxed)).min(10_000);
            if heard.since < LOST_MS && clocks < 24 {
                return;
            }
            QUARTER_FROM.store(heard.clocks, Relaxed);
            QUARTER_AT.store(at, Relaxed);
            // The first quarter after a silence is not one.
            if heard.since >= LOST_MS || !(100..=3000).contains(&(ms * 24 / clocks.max(1))) || clocks > 48 {
                return;
            }
            // Four ticks a clock.
            let ms = (ms * ticks + clocks * 2) / (clocks * 4);
            if told != 0 && ms.abs_diff(told) * 200 <= told { told } else { ms }
        }
        Some(ticks) => (60_000 * ticks / 96 + TEMPO.load(Relaxed) / 2) / TEMPO.load(Relaxed).max(1),
    };
    if to != told {
        DELAY_TOLD.store(to, Relaxed);
        super::link::effects(5, to);
    }
}

pub fn tap_on() -> bool {
    TAP_ON.load(Relaxed) != 0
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
const GATE_PAGE: usize = 2;
const VELOCITY_PAGE: usize = 3;
const CHANCE_PAGE: usize = 4;
const REPEATS_PAGE: usize = 5;
/// The first control's; then the other three.
const CONTROLS_PAGE: usize = 6;
const COMMON_PAGE: usize = 10;
const GROOVE_PAGE: usize = 11;

/// The pages of the steps, an encoder each.
fn of_steps(page: usize) -> bool {
    page < COMMON_PAGE
}

// `mixer_parameter_mode`.
const HIGH: u32 = 0;
const LOW: u32 = 3;
const AUX_1: u32 = 4;
const AUX_2: u32 = 5;
const EFX: u32 = 6;
const SUB_MIX: u32 = 7;

/// A button's first page, which one is open and how many there are.
fn pages_of(mode: u32) -> Option<(usize, Option<&'static AtomicU32>, u32)> {
    Some(match mode {
        SUB_MIX => (NOTES_PAGE, Some(&STEP_SIDE), 2),
        EFX => (GATE_PAGE, Some(&FORCE_SIDE), 2),
        AUX_2 => (CHANCE_PAGE, Some(&CHANCE_SIDE), 2),
        AUX_1 => (COMMON_PAGE, Some(&COMMON_SIDE), 3),
        HIGH..=LOW => (CONTROLS_PAGE + mode as usize, None, 1),
        _ => return None,
    })
}

pub fn page_of_mode(mode: u32) -> Option<usize> {
    let (first, side, count) = pages_of(mode)?;
    Some(first + side.map_or(0, |s| s.load(Relaxed) % count) as usize)
}

/// `again`: the button of the page already open.
pub fn turn_page(mode: u32, again: bool) {
    if let Some((_, Some(side), count)) = pages_of(mode) {
        side.store(if again { (side.load(Relaxed) + 1) % count } else { 0 }, Relaxed);
    }
}

/// Some of the numbers have a name everybody knows.
fn control_name(number: u32) -> &'static [u8] {
    match number {
        1 => b"MODULAZIONE",
        2 => b"FIATO",
        5 => b"GLIDE",
        7 => b"VOLUME",
        10 => b"PAN",
        11 => b"ESPRESSIONE",
        64 => b"PEDALE",
        71 => b"RISONANZA",
        72 => b"RILASCIO",
        73 => b"ATTACCO",
        74 => b"CUTOFF",
        75 => b"DECADIMENTO",
        91 => b"RIVERBERO",
        93 => b"CHORUS",
        _ => b"",
    }
}

pub fn show_page(page: usize) {
    let steps = steps_shown();
    match page {
        NOTES_PAGE => dialog(b"NOTE", steps.get()),
        CHORDS_PAGE => dialog(b"ACCORDI", steps.get()),
        GATE_PAGE => dialog(b"DURATA", steps.get()),
        VELOCITY_PAGE => dialog(b"VELOCITY", steps.get()),
        CHANCE_PAGE => dialog(b"PROBABILITA'", steps.get()),
        REPEATS_PAGE => dialog(b"RATCHET", steps.get()),
        COMMON_PAGE => dialog(b"AUX 1:", b"GENERALI"),
        GROOVE_PAGE => dialog(b"AUX 1:", b"ARP E CC"),
        _ if of_steps(page) => {
            let number = number_of(page - CONTROLS_PAGE);
            let name = control_name(number);
            let title = Text::new().put(b"CC ").number(number);
            dialog(title.get(), if name.is_empty() { steps.get() } else { name });
        }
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
    // The step's number, and under it the notes.
    let mut title = Text::new().number(n + 1).put(b"\n");
    for (i, &note) in notes.get().iter().enumerate() {
        title = title.put(if i == 0 { b"" } else { b" " }).put(name(note));
    }
    let (root, chord) = (name(key().nearest(step.note as i32)), chord_name(step));
    let value = if root.len() + 1 + chord.len() <= FITS { Text::new().put(root).put(b" ") } else { Text::new() };
    dialog(title.get(), value.put(chord).get());
}

/// A step's own value on the pages after the chords.
fn show_value(page: usize, n: u32) {
    let line = line(n);
    let title = Text::new().put(b"PASSO ").number(n + 1);
    let Extra { gate, velocity, repeats, .. } = line.extra;
    let value = match page {
        // As the pattern: AUX 1 has it.
        GATE_PAGE if gate == 0 => gate_text(GATE.load(Relaxed)).put(b" *"),
        GATE_PAGE => gate_text(gate),
        VELOCITY_PAGE if velocity == 0 => Text::new().number(VELOCITY.load(Relaxed)).put(b" *"),
        VELOCITY_PAGE => Text::new().number(velocity),
        CHANCE_PAGE => Text::new().number(line.extra.percent()).put(b" %"),
        REPEATS_PAGE => Text::new().put(b"X ").number(repeats.max(1)),
        _ => {
            let lane = page - CONTROLS_PAGE;
            let title = title.put(b" CC ").number(number_of(lane));
            let value = match line.controls.get(lane) {
                Some(&v) if v != 0 => Text::new().number(u32::from(v) - 1),
                _ => Text::new().put(b"---"),
            };
            return dialog(title.get(), value.get());
        }
    };
    dialog(title.get(), value.get());
}

fn gate_text(v: u32) -> Text {
    if v >= 100 { Text::new().put(b"LEGATO") } else { Text::new().number(v).put(b" %") }
}

/// What the encoder of step `n` shows on those pages: value, last, and whether
/// it is the step's own.
fn measure(page: usize, n: u32) -> Option<(u32, u32, bool)> {
    let line = line(n);
    let Extra { gate, velocity, repeats, .. } = line.extra;
    Some(match page {
        GATE_PAGE => (if gate == 0 { GATE.load(Relaxed) } else { gate }, 100, gate != 0),
        VELOCITY_PAGE => (if velocity == 0 { VELOCITY.load(Relaxed) } else { velocity }, 127, velocity != 0),
        CHANCE_PAGE => (line.extra.percent(), 100, true),
        REPEATS_PAGE => (repeats.max(1), REPEATS, true),
        _ => {
            let v = line.controls.get(page.wrapping_sub(CONTROLS_PAGE)).copied().filter(|&v| v != 0)?;
            (u32::from(v) - 1, 127, true)
        }
    })
}

const REPEATS: u32 = 8;

fn turn_value(page: usize, n: u32, delta: i32) {
    let mut line = line(n);
    let extra = &mut line.extra;
    match page {
        // Under the lowest there is the pattern's own.
        GATE_PAGE => {
            let from = if extra.gate == 0 { GATE.load(Relaxed) } else { extra.gate };
            let to = text::slide(from.saturating_sub(4), text::hurry(delta, 100), 96);
            extra.gate = if to == 0 { 0 } else { to + 4 };
        }
        VELOCITY_PAGE => {
            let from = if extra.velocity == 0 { VELOCITY.load(Relaxed) } else { extra.velocity };
            extra.velocity = text::slide(from, text::hurry(delta, 127), 127);
        }
        CHANCE_PAGE => {
            let to = text::slide(extra.percent() / 5, delta, 20) * 5;
            extra.chance = if to == 100 { 0 } else { to + 1 };
        }
        REPEATS_PAGE => extra.repeats = text::slide(extra.repeats.max(1) - 1, delta.max(-1).min(1), REPEATS as i32 - 1) + 1,
        _ => {
            let lane = page - CONTROLS_PAGE;
            let was = line.controls.get(lane).map_or(0, |&v| u32::from(v));
            set_control(n, lane, text::slide(was, text::hurry(delta, 127), 128) as u8);
        }
    }
    set_extra(n, line.extra);
    show_value(page, n);
}

fn show_state(n: u32) {
    let value: &[u8] = match step(n).state {
        PLAYS => b"SUONA",
        MUTED => b"MUTO",
        _ => b"SALTATO",
    };
    dialog(Text::new().put(b"PASSO ").number(n + 1).get(), value);
}

/// The places of AUX 1, in common and groove, and then those of the menu; the
/// editor has them by number.
const LENGTH_AT: usize = 0;
const DIVISION_AT: usize = 1;
const TEMPO_AT: usize = 2;
const SCALE_AT: usize = 3;
const TONIC_AT: usize = 4;
const NEAR_AT: usize = 5;
const GATE_AT: usize = 6;
const TRANSPOSE_AT: usize = 7;
const SWING_AT: usize = 8;
const ARPEGGIO_AT: usize = 9;
const RATE_AT: usize = 10;
pub const SMOOTH_AT: usize = 11;
/// Four of them.
const NUMBER_AT: usize = 12;
pub const OUTPUT_AT: usize = 16;
pub const CHANNEL_AT: usize = 17;
pub const FOLLOW_AT: usize = 18;
pub const SEND_AT: usize = 19;
pub const WHOLE_AT: usize = 20;
const VELOCITY_AT: usize = 21;
pub const OWN_TEMPO_AT: usize = 22;
pub const TAP_AT: usize = 23;
pub const CHASE_AT: usize = 24;
pub const DELAY_AT: usize = 25;
pub const MIXER_AT: usize = 26;

/// What an encoder of the pages of AUX 1 turns.
fn spot(page: usize, encoder: u32) -> usize {
    match 8 * (page - COMMON_PAGE) + encoder as usize {
        // Stepped or smooth is in the menu.
        SMOOTH_AT => VELOCITY_AT,
        at => at,
    }
}

/// The menu's rows.
pub fn option(at: usize) -> u32 {
    place(at).map_or(0, |(cell, _, low, _)| cell.load(Relaxed).saturating_sub(low))
}

pub fn choose(at: usize, row: u32) {
    if let Some((_, _, low, _)) = place(at) {
        put_value(at, low + row);
    }
}

const TEMPO_LOW: u32 = 10;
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
        SWING_AT => (&SWING, b"SWING", 50, 75),
        ARPEGGIO_AT => (&ARPEGGIO, b"ARPEGGIO", 0, 4),
        RATE_AT => (&RATE, b"VELOCITA' ARP", 0, RATES.len() as u32 - 1),
        SMOOTH_AT => (&SMOOTH, b"CC", 0, 1),
        NUMBER_AT..OUTPUT_AT => {
            let titles: [&[u8]; LANES] = [b"HIGH", b"FREQ", b"MID", b"LOW"];
            (NUMBERS.get(at - NUMBER_AT)?, titles.get(at - NUMBER_AT)?, 1, 119)
        }
        OUTPUT_AT => (&OUTPUT, b"USCITA", 0, 2),
        CHANNEL_AT => (&CHANNEL, b"CANALE MIDI OUT", 1, 16),
        FOLLOW_AT => (&FOLLOW, b"CLOCK", 0, 1),
        SEND_AT => (&SEND_CLOCK, b"INVIA CLOCK", 0, 1),
        WHOLE_AT => (&WHOLE, b"NOTE MIDI", 0, 1),
        VELOCITY_AT => (&VELOCITY, b"VELOCITY", 1, 127),
        OWN_TEMPO_AT => (&OWN_TEMPO, b"TEMPO", 0, 1),
        TAP_AT => (&TAP_ON, b"TAP", 0, 1),
        CHASE_AT => (&CHASE, b"SEGUI I PASSI", 0, 1),
        DELAY_AT => (&DELAY, b"DELAY A TEMPO", 0, FIGURES.len() as u32),
        MIXER_AT => (&MIXER_OUT, b"MIXER SU MIDI", 0, 1),
        _ => return None,
    })
}

pub fn show_common(at: usize) {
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
        GATE_AT => gate_text(v),
        SWING_AT if v <= 50 => Text::new().put(b"DRITTO"),
        SWING_AT => Text::new().number(v).put(b" %"),
        ARPEGGIO_AT => {
            let names: [&[u8]; 5] = [b"SPENTO", b"SU", b"GIU'", b"SU E GIU'", b"A CASO"];
            Text::new().put(names.get(v as usize).copied().unwrap_or(b""))
        }
        RATE_AT => Text::new().put(RATES.get(v as usize).map_or(b"", |r| r.0)),
        SMOOTH_AT => two(b"A SCATTI", b"MORBIDI"),
        NUMBER_AT..OUTPUT_AT => {
            let text = Text::new().put(b"CC ").number(v);
            let name = control_name(v);
            if name.is_empty() || name.len() > 9 { text } else { text.put(b" ").put(name) }
        }
        TRANSPOSE_AT => Text::new().signed(v as i32 - 24),
        OUTPUT_AT => Text::new().put([&b"INTERNO"[..], b"MIDI OUT", b"TUTTI E DUE"].get(v as usize).copied().unwrap_or(b"")),
        FOLLOW_AT => two(b"INTERNO", b"ESTERNO"),
        SEND_AT => two(b"NO", b"SI"),
        WHOLE_AT => two(b"MAX 4", b"TUTTE"),
        OWN_TEMPO_AT => two(b"COMUNE", b"DEL PATTERN"),
        TAP_AT => two(b"SPENTO", b"ACCESO"),
        CHASE_AT | MIXER_AT => two(b"NO", b"SI"),
        DELAY_AT => {
            let figure = v.checked_sub(1).and_then(|n| FIGURES.get(n as usize));
            Text::new().put(figure.map_or(b"SPENTO", |f| f.1))
        }
        _ => Text::new().number(v),
    };
    dialog(title, value.get());
}

fn turn_common(at: usize, delta: i32) {
    let Some((cell, _, low, high)) = place(at) else { return };
    let v = cell.load(Relaxed);
    let to = match at {
        TEMPO_AT if FOLLOW.load(Relaxed) != 0 => v,
        LENGTH_AT | TEMPO_AT | GATE_AT | VELOCITY_AT | SWING_AT | NUMBER_AT..OUTPUT_AT => {
            low + text::slide(v.saturating_sub(low), text::hurry(delta, high - low), (high - low) as i32)
        }
        _ => low + text::choose(v.saturating_sub(low), delta, high - low + 1),
    };
    cell.store(to, Relaxed);
    keep(at);
    show_common(at);
}

/// The values that are not the pattern's are kept as they are.
fn keep(at: usize) {
    if at >= OUTPUT_AT && at != VELOCITY_AT || at == TEMPO_AT {
        BANK.mark();
    }
}

pub fn page_row(page: usize, encoder: u32) -> u32 {
    let n = at(encoder);
    match page {
        NOTES_PAGE => row((key().nearest(step(n).note as i32) - NOTE_LOW).max(0) as u32, (NOTE_HIGH - NOTE_LOW) as u32),
        CHORDS_PAGE => row(step(n).chord, CHORDS.len() as u32 - 1),
        _ if of_steps(page) => measure(page, n).map_or(0, |(value, last, _)| row(value, last)),
        COMMON_PAGE..=GROOVE_PAGE => {
            place(spot(page, encoder)).map_or(0, |(cell, _, low, high)| row(cell.load(Relaxed).saturating_sub(low), high - low))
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
        _ if of_steps(page) => turn_value(page, n, delta),
        COMMON_PAGE..=GROOVE_PAGE => turn_common(spot(page, encoder), delta),
        _ => BANK.turn(encoder, delta),
    }
}

pub fn page_look(page: usize, encoder: u32) {
    match page {
        NOTES_PAGE => show_note(at(encoder)),
        CHORDS_PAGE => show_chord(at(encoder)),
        _ if of_steps(page) => show_value(page, at(encoder)),
        COMMON_PAGE..=GROOVE_PAGE => show_common(spot(page, encoder)),
        _ => BANK.tell(encoder),
    }
}

/// How long a mute button is held to skip its step.
pub const HELD_MS: u32 = 600;

/// A mute button let go (`held` = false) or held: its step muted or skipped, or
/// playing again.
pub fn page_state(page: usize, encoder: u32, held: bool) {
    if !of_steps(page) {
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
    if !of_steps(page) {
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

// ---------------------------------------------------------------- the editor

/// How many values version 1.7 had; the later ones go last.
const PLACES: usize = 22;
const PLACES_NOW: usize = 27;
/// Bytes of a step: note, chord, state (16 bits); length, force, chance, times;
/// the four controls.
pub const STEP_BYTES: usize = 10;

/// The values of AUX 1 (16 bits each), the tempo heard from outside, then a sum
/// of every eight steps, then the values of after 1.7.
pub fn report(out: &mut Block) {
    for at in 0..PLACES {
        out.half(place(at).map_or(0, |(cell, ..)| cell.load(Relaxed)));
    }
    let heard = if FOLLOW.load(Relaxed) != 0 { hear() } else { Heard { clocks: 0, transport: 0, then: 0, since: LOST_MS, period: 0.0 } };
    out.half(if heard.since < LOST_MS && heard.period > 1.0 { (2500.0 / heard.period + 0.5) as u32 } else { 0 });
    for eight in 0..STEPS as u32 / 8 {
        let sum = (0..8).flat_map(|n| step_bytes(eight * 8 + n)).fold(0x811cu32, |s, b| (s ^ u32::from(b)).wrapping_mul(0x0193) & 0xffff);
        out.half(sum);
    }
    for at in PLACES..PLACES_NOW {
        out.half(place(at).map_or(0, |(cell, ..)| cell.load(Relaxed)));
    }
}

/// 1 while it goes, and the step that sounds, plus one.
pub fn beating() -> (u32, u32) {
    (RUNNING.load(Relaxed), PLACE.load(Relaxed))
}

pub fn step_bytes(n: u32) -> [u8; STEP_BYTES] {
    let line = line(n);
    let [a, b, ..] = line.step.pack().to_le_bytes();
    let [c, d, e, f] = line.extra.pack().to_le_bytes();
    let [g, h, i, j] = line.controls;
    [a, b, c, d, e, f, g, h, i, j]
}

/// A step made in the editor.
pub fn put_step(n: u32, bytes: [u8; STEP_BYTES]) {
    let [a, b, gate, velocity, chance, repeats, controls @ ..] = bytes.map(u32::from);
    let step = Step::unpack(a | b << 8);
    set_step(n, Step {
        note: step.note.max(NOTE_LOW as u32).min(NOTE_HIGH as u32),
        chord: step.chord.min(CHORDS.len() as u32 - 1),
        state: step.state.min(SKIPPED),
    });
    set_extra(n, Extra { gate: gate.min(100), velocity: velocity.min(127), chance: chance.min(100), repeats: repeats.min(REPEATS) });
    for (lane, v) in controls.into_iter().enumerate() {
        set_control(n, lane, v.min(128) as u8);
    }
}

pub fn put_value(at: usize, v: u32) {
    if let Some((cell, _, low, high)) = place(at) {
        cell.store(v.max(low).min(high), Relaxed);
        keep(at);
    }
}

pub fn play(on: bool) {
    ensure_task();
    ASKED.store(if on { 1 } else { 2 }, Release);
}

/// What the editor has just done to a step, as its page says it.
pub fn show_step(page: usize, n: u32) {
    match page {
        NOTES_PAGE => show_note(n),
        CHORDS_PAGE => show_chord(n),
        COMMON_PAGE => show_state(n),
        _ if of_steps(page) => show_value(page, n),
        _ => {}
    }
}

// ---------------------------------------------------------------- patterns

/// Name 3 words, the steps, four controls and length, force, chance and repeats
/// of each step, the common values (four words, then the tempo), 1 used.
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
        // TAP is on where nothing was stored.
        let bits = bits | OWN_TEMPO.load(Relaxed) << 5 | (TAP_ON.load(Relaxed) ^ 1) << 6 | CHASE.load(Relaxed) << 7 | DELAY.load(Relaxed) << 8;
        let bits = bits | MIXER_OUT.load(Relaxed) << 12;
        [TEMPO.load(Relaxed), CHANNEL.load(Relaxed), bits, LAST.load(Relaxed)]
    },
    set: |[tempo, channel, bits, last]| {
        LAST.store(last, Relaxed);
        TEMPO.store(tempo.max(TEMPO_LOW).min(TEMPO_HIGH), Relaxed);
        CHANNEL.store(channel.max(1).min(16), Relaxed);
        FOLLOW.store(bits & 1, Relaxed);
        OUTPUT.store((bits >> 1 & 3).min(2), Relaxed);
        SEND_CLOCK.store(bits >> 3 & 1, Relaxed);
        WHOLE.store(bits >> 4 & 1, Relaxed);
        OWN_TEMPO.store(bits >> 5 & 1, Relaxed);
        TAP_ON.store(bits >> 6 & 1 ^ 1, Relaxed);
        CHASE.store(bits >> 7 & 1, Relaxed);
        MIXER_OUT.store(bits >> 12 & 1, Relaxed);
        DELAY.store((bits >> 8 & 15).min(FIGURES.len() as u32), Relaxed);
    },
    fill,
    state: State::NEW,
};

/// The pattern's own values, a byte each, in the order they are stored. The
/// first eight are of the first version (1.39); after them 0 is what a pattern
/// of then has: straight, no arpeggio, the usual controls.
const OWN: [usize; 16] = [
    LENGTH_AT, DIVISION_AT, SCALE_AT, TONIC_AT, NEAR_AT, GATE_AT, TRANSPOSE_AT, VELOCITY_AT,
    SWING_AT, ARPEGGIO_AT, RATE_AT, SMOOTH_AT, NUMBER_AT, NUMBER_AT + 1, NUMBER_AT + 2, NUMBER_AT + 3,
];
const NUMBERS_AT_FIRST: [u32; LANES] = [74, 71, 73, 72];

fn take(words: &mut [u32]) {
    for (to, from) in words.iter_mut().zip(LINE.iter().chain(&CONTROLS).chain(&EXTRA)) {
        *to = from.load(Relaxed);
    }
    let own = OWN.map(|at| place(at).map_or(0, |(cell, ..)| cell.load(Relaxed)));
    for (to, four) in words.iter_mut().skip(STEP_WORDS + LATER).zip(own.chunks(4)) {
        *to = four.iter().rev().fold(0, |w, v| w << 8 | v & 0xff);
    }
    if let Some(to) = words.get_mut(TEMPO_WORD) {
        *to = TEMPO.load(Relaxed);
    }
}

/// Always saved; 0 in the patterns of before 1.43.
const TEMPO_WORD: usize = STEP_WORDS + LATER + OWN.len() / 4;

fn give(words: &[u32]) {
    let tempo = words.get(TEMPO_WORD).copied().unwrap_or(0);
    if OWN_TEMPO.load(Relaxed) != 0 && (TEMPO_LOW..=TEMPO_HIGH).contains(&tempo) {
        TEMPO.store(tempo, Relaxed);
    }
    for (to, from) in LINE.iter().chain(&CONTROLS).chain(&EXTRA).zip(words) {
        to.store(*from, Relaxed);
    }
    for (n, at) in OWN.iter().enumerate() {
        let word = words.get(STEP_WORDS + LATER + n / 4).copied().unwrap_or(0);
        let stored = word >> (8 * (n % 4)) & 0xff;
        let stored = match at.checked_sub(NUMBER_AT).and_then(|lane| NUMBERS_AT_FIRST.get(lane)) {
            Some(&number) if stored == 0 => number,
            _ => stored,
        };
        if let Some((cell, _, low, high)) = place(*at) {
            cell.store(stored.max(low).min(high), Relaxed);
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
