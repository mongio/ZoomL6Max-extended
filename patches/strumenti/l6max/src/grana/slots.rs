//! The sounds of the four layers: ten seconds each (eleven at 44.1 kHz) in the part of the SDRAM no
//! stock code names. A slot holds a file of the card, a sound taken from a
//! channel, or the last ten seconds of a channel, always written on.
//!
//! The audio interrupt reads and writes the slots; the instruments' task fills
//! them from the card and saves them, and only while they are closed. A slot
//! is closed by its MODE: the interrupt fades it out over one block and does
//! not look at it again.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::text::{Text, digit};
use super::super::{UPPER, hertz, now};
use super::engine::{FRAMES, LAYERS, Sound, even_gain};
use super::files::{self, File as Sample};
use crate::firmware::rec_mode;
use crate::rust::file::File;
use crate::rust::prelude::*;

/// After the delay of OCTO: whole blocks, and one more sample.
const SLOTS: u32 = UPPER + 0x4_0000;
pub const FRAMES_MAX: u32 = 481_280;
const STRIDE: u32 = 2 * FRAMES_MAX + 64;
/// After the slots: RISONATORE's strings.
pub const STRINGS: u32 = 0x83ff_4000;
const _: () = assert!(SLOTS + STRIDE * LAYERS as u32 <= STRINGS);
/// Long files: a stretch of them, these seconds after another.
const SECTION_S: u32 = 5;

// What MODE says.
pub const EMPTY: u32 = 0;
pub const SAMPLE: u32 = 1;
pub const LIVE: u32 = 2;
pub const TAKING: u32 = 3;

macro_rules! fours {
    ($($(#[$note:meta])* $name:ident = $value:expr;)*) => {$(
        $(#[$note])*
        #[unsafe(link_section = ".data.octo")]
        static $name: [AtomicU32; LAYERS] = [const { AtomicU32::new($value) }; LAYERS];
    )*};
}

fours! {
    MODE = EMPTY;
    LENGTH = 0;
    /// `f32` bits: frames a frame, and gain.
    RATE = 0;
    GAIN = 0;
    GENERATION = 0;
    /// Where the interrupt writes next.
    WRITE = 0;
    FROZEN = 0;
    /// Channel 0-7 a live or a taken sound comes from.
    INPUT = 0;
    /// The end of a take was asked; a take ended.
    STOP = 0;
    TAKEN = 0;
    /// The source the slot holds (see `Source`), and its second word.
    HELD = 0;
    HELD_HASH = 0;
    /// Seconds of the file, for the display.
    LONG = 0;
    /// Of the file in the slot: the generation it came with, where its first
    /// frame is in the file (in the slot's frames).
    KEPT = u32::MAX;
    KEPT_FROM = 0;
}

fn get(cells: &[AtomicU32; LAYERS], n: usize) -> u32 {
    cells.get(n).map_or(0, |c| c.load(Acquire))
}

fn set(cells: &[AtomicU32; LAYERS], n: usize, to: u32) {
    if let Some(cell) = cells.get(n) {
        cell.store(to, Release);
    }
}

fn slot(n: usize) -> *mut i16 {
    (SLOTS + STRIDE * (n % LAYERS) as u32) as *mut i16
}

/// Where a layer's sound comes from: a word kept in the presets, and a second
/// one with the name's number of a file or the number of a take.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub kind: u32,
    /// Channel 0-7, for a live sound and for the next take.
    pub input: u32,
    pub folder: u32,
    pub section: u32,
    pub hash: u32,
}

pub const NOTHING: u32 = 0;
pub const CHANNEL: u32 = 1;
pub const TAKE: u32 = 2;
pub const FILE: u32 = 3;

impl Source {
    pub fn word(&self) -> u32 {
        self.kind & 0xf | (self.input & 0xf) << 4 | (self.folder & 0xff) << 8 | (self.section & 0xff) << 16
    }

    pub fn from(word: u32, hash: u32) -> Self {
        let kind = word & 0xf;
        Self {
            kind: if kind > FILE { NOTHING } else { kind },
            input: (word >> 4 & 0xf).min(7),
            folder: (word >> 8 & 0xff).min(files::COMMON),
            section: word >> 16 & 0xff,
            hash,
        }
    }

    /// The same sound, whatever channel the next take would come from.
    fn same(&self, other: &Self) -> bool {
        self.kind == other.kind
            && match self.kind {
                NOTHING => true,
                CHANNEL => self.input == other.input,
                TAKE => self.hash == other.hash,
                _ => (self.hash, self.folder, self.section) == (other.hash, other.folder, other.section),
            }
    }
}

pub fn held(n: usize) -> Source {
    Source::from(get(&HELD, n), get(&HELD_HASH, n))
}

fn hold(n: usize, source: &Source) {
    set(&HELD_HASH, n, source.hash);
    set(&HELD, n, source.word());
}

pub fn mode(n: usize) -> u32 {
    get(&MODE, n)
}

/// Percent of the file being read, by layer; 0 = none is.
#[unsafe(link_section = ".data.octo")]
static PROGRESS: AtomicU32 = AtomicU32::new(0);

/// The layer being read, and how much of it is there.
pub fn loading() -> Option<(usize, u32)> {
    let p = PROGRESS.load(Relaxed);
    (p != 0).then_some(((p >> 8) as usize - 1, p & 0xff))
}

pub fn seconds(n: usize) -> u32 {
    get(&LONG, n)
}

/// Frames the display spans with a slot's sound, and the next to be written.
pub fn span(n: usize) -> u32 {
    if mode(n) == SAMPLE { get(&LENGTH, n).min(FRAMES_MAX) } else { FRAMES_MAX }
}

pub fn written(n: usize) -> u32 {
    get(&WRITE, n).min(FRAMES_MAX - 1)
}

pub fn generation(n: usize) -> u32 {
    get(&GENERATION, n)
}

/// For the display: a sample of a slot, whatever is writing it.
pub fn sample(n: usize, frame: usize) -> i16 {
    unsafe { slot(n).add(frame.min(FRAMES_MAX as usize)).read_volatile() }
}

/// Tenths of a second in a slot, at the sound's own pace, or taken so far.
pub fn tenths(n: usize) -> u32 {
    let (frames, rate) = match mode(n) {
        TAKING => (get(&WRITE, n), 1.0),
        SAMPLE => (get(&LENGTH, n), f32::from_bits(get(&RATE, n)).max(0.01)),
        _ => (get(&LENGTH, n), 1.0),
    };
    (frames as f32 * 10.0 / (hertz() as f32 * rate) + 0.01) as u32
}

pub fn frozen(n: usize) -> bool {
    get(&FROZEN, n) != 0
}

pub fn freeze(n: usize, on: bool) {
    set(&FROZEN, n, u32::from(on));
}

pub fn set_input(n: usize, input: u32) {
    set(&INPUT, n, input.min(7));
}

/// Start to take the layer's channel into its slot. What it held goes.
pub fn take(n: usize) -> Source {
    if mode(n) == TAKING {
        return held(n);
    }
    set(&STOP, n, 0);
    set(&TAKEN, n, 0);
    set(&WRITE, n, 0);
    set(&LONG, n, 0);
    let source = Source { kind: TAKE, input: get(&INPUT, n), folder: 0, section: 0, hash: now() | 1 };
    hold(n, &source);
    set(&MODE, n, TAKING);
    source
}

pub fn stop_take(n: usize) {
    set(&STOP, n, 1);
}

/// A take of layer `n` ended since the last time.
pub fn taken(n: usize) -> bool {
    TAKEN.get(n).is_some_and(|t| t.swap(0, AcqRel) != 0)
}

// ---------------------------------------------------------------- interrupt

/// What the interrupt keeps of a slot; all zeros is the starting state.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Seen {
    frames: u32,
    rate: f32,
    gain: f32,
    generation: u32,
    write: u32,
    live: bool,
    frozen: bool,
    /// Of a take: its loudest sample, the sum of its squares.
    peak: f32,
    power: f32,
}

const FULL: f32 = 2_147_483_648.0;

/// The channels as they come, a block at `at`: `mine` says which of 7 and 8
/// carry the instruments, whose real inputs are still in the converters' words.
unsafe fn read(input: u32, i: usize, mine: [bool; 2]) -> f32 {
    let input = input as usize;
    let planes = dsp_live_input_planes.address() as *const f32;
    let own = input >= 6 && mine[input - 6];
    unsafe {
        if own {
            let words = super::super::LANES[2 * (input - 6)] as *const i32;
            // The mixer makes them twice as loud.
            (words.add(i).read() as f32 + words.add(i + 64).read() as f32) * (1.0 / FULL)
        } else if input < 4 {
            planes.add(64 * input + i).read() * (1.0 / FULL)
        } else {
            let left = planes.add(64 * (2 * input - 4) + i);
            (left.read() + left.add(64).read()) * (0.5 / FULL)
        }
    }
}

/// Write the channels into the slots that listen, then say what each layer
/// may read in this block.
pub unsafe fn sounds<'a>(seen: &mut [Seen; LAYERS], gain: f32, mine: [bool; 2]) -> [Sound<'a>; LAYERS] {
    let mut out = [Sound {
        data: &[],
        frames: 0,
        rate: 1.0,
        gain: 1.0,
        live: false,
        frozen: false,
        write: 0,
        generation: 0,
        closing: false,
    }; LAYERS];
    for (n, (seen, out)) in seen.iter_mut().zip(out.iter_mut()).enumerate() {
        let mode = mode(n);
        let frozen = frozen(n);
        let at = get(&WRITE, n).min(FRAMES_MAX - FRAMES as u32);
        if mode == TAKING || (mode == LIVE && !frozen) {
            let to = unsafe { slot(n).add(at as usize) };
            let input = get(&INPUT, n);
            if at == 0 {
                (seen.peak, seen.power) = (0.0, 0.0);
            }
            for i in 0..FRAMES {
                let x = (unsafe { read(input, i, mine) } * gain).max(-1.0).min(1.0);
                seen.peak = seen.peak.max(x).max(-x);
                seen.power += x * x;
                unsafe { to.add(i).write((x * 32_767.0) as i16) };
            }
            let next = at + FRAMES as u32;
            if at == 0 {
                unsafe { slot(n).add(FRAMES_MAX as usize).write(slot(n).read()) };
            }
            if mode == LIVE {
                set(&WRITE, n, if next >= FRAMES_MAX { 0 } else { next });
            } else {
                set(&WRITE, n, next);
                if next >= FRAMES_MAX || get(&STOP, n) != 0 {
                    unsafe { finish(slot(n), next) };
                    set(&LENGTH, n, next);
                    set(&RATE, n, 1.0f32.to_bits());
                    set(&GAIN, n, even_gain(seen.peak, seen.power / next as f32).to_bits());
                    set(&GENERATION, n, get(&GENERATION, n).wrapping_add(1));
                    set(&WRITE, n, 0);
                    set(&STOP, n, 0);
                    set(&TAKEN, n, 1);
                    set(&MODE, n, SAMPLE);
                }
            }
        }
        let closing = !matches!(mode, SAMPLE | LIVE);
        if !closing {
            seen.frames = if mode == LIVE { FRAMES_MAX } else { get(&LENGTH, n).min(FRAMES_MAX) };
            seen.rate = if mode == LIVE { 1.0 } else { f32::from_bits(get(&RATE, n)) };
            seen.gain = if mode == LIVE { 1.0 } else { f32::from_bits(get(&GAIN, n)) };
            seen.generation = get(&GENERATION, n);
            seen.live = mode == LIVE;
            seen.frozen = frozen;
            seen.write = get(&WRITE, n);
        }
        *out = Sound {
            data: unsafe { core::slice::from_raw_parts(slot(n), seen.frames as usize + 1) },
            frames: seen.frames,
            rate: seen.rate,
            gain: seen.gain,
            live: seen.live,
            frozen: seen.frozen,
            write: seen.write,
            generation: seen.generation,
            closing,
        };
        if closing {
            // Its last block. (A take writes over what was there: three blocks
            // of it at the start of the slot.)
            seen.frames = 0;
        }
    }
    out
}

/// The end of a sound goes down in 2 ms, and its first sample comes again.
unsafe fn finish(sound: *mut i16, frames: u32) {
    const TAIL: u32 = 96;
    unsafe {
        for i in 0..TAIL.min(frames) {
            let at = sound.add((frames - 1 - i) as usize);
            at.write((i32::from(at.read()) * i as i32 / TAIL as i32) as i16);
        }
        sound.add(frames as usize).write(sound.read());
    }
}

// ---------------------------------------------------------------- the card

/// From and to the card in pieces: the task only.
/// Large ones when nothing else reads the card, small ones otherwise.
const PIECE: usize = 32_768;
const SMALL: usize = 8192;
/// Before a piece: what the last one left of a frame.
const CARRY: usize = 128;
#[repr(C, align(32))]
struct Piece([u8; CARRY + PIECE]);
#[unsafe(link_section = ".data.octo")]
static mut BOUNCE: Piece = Piece([0; CARRY + PIECE]);

fn bounce() -> &'static mut [u8; CARRY + PIECE] {
    unsafe { &mut (*core::ptr::addr_of_mut!(BOUNCE)).0 }
}

/// How the card is used now.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// Nobody else reads or writes.
    Free,
    /// The pads play from it.
    Shared,
    /// The recorder runs.
    Recorder,
}

pub fn pace() -> Pace {
    if unsafe { rec_mode.read() } != 0 {
        Pace::Recorder
    } else if (0..4).any(|pad| unsafe { sound_pad_playing(pad) } != 0) {
        Pace::Shared
    } else {
        Pace::Free
    }
}

/// A WAV being read.
struct Reading {
    file: File,
    layer: usize,
    source: Source,
    /// Bytes a sample, samples a frame, frames averaged into one.
    width: usize,
    channels: usize,
    float: bool,
    thin: usize,
    /// Bytes of the file still to read, frames written.
    left: u32,
    done: u32,
    /// Where the next byte is in the file: whole sectors read faster.
    at: u32,
    carry: [u8; CARRY],
    carried: usize,
    /// Its first frame in the file, in the slot's frames, and the frames that
    /// were in the slot already: `kept` of them, after the ones to read or
    /// before.
    from: u32,
    kept: u32,
    kept_after: bool,
    /// Bytes to read in all.
    all: u32,
    rate: f32,
    peak: i32,
    power: f32,
}

/// A take being written.
struct Writing {
    file: File,
    layer: usize,
    generation: u32,
    gain: f32,
    done: u32,
    frames: u32,
    name: [u8; 12],
}

/// What the task is doing with the card.
pub struct Card {
    reading: Option<Reading>,
    writing: Option<Writing>,
    /// A slot was closed at this tick for a new source, and nothing else was
    /// put in it yet.
    closed_at: [u32; LAYERS],
    closed: [bool; LAYERS],
}

/// Worth a word on the display.
pub enum News {
    None,
    /// The file is not on the card, or it is not a sound GRANA reads.
    Missing(usize),
    Unreadable(usize),
    /// A take is on the card with this number for its name.
    Saved(usize, Text),
    NotSaved,
}

fn u16_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 2).map_or(0, |b| u32::from(b[0]) | u32::from(b[1]) << 8)
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u16_at(b, at) | u16_at(b, at + 2) << 16
}

/// Open a WAV at the wanted stretch.
unsafe fn open(layer: usize, source: Source, path: &[u16]) -> Option<Reading> {
    let mut file = unsafe { File::open_read(path.as_ptr()) }.ok()?;
    let reading = unsafe { header(&mut file) }.and_then(|(format, start, bytes)| {
        let [tag, channels, hertz, width] = format;
        let thin = if hertz > 50_000 { 2 } else { 1 };
        let frame = channels * width;
        let total = bytes / frame;
        // A long file: a stretch of it, the last one if there is not so much.
        let most = FRAMES_MAX * thin;
        let from = (source.section * SECTION_S * hertz).min(total.saturating_sub(most));
        let frames = (total - from).min(most) / thin * thin;
        set(&LONG, layer, total / hertz.max(1));
        if frames < 512 {
            return None;
        }
        // The next stretch, or the one before: half of it is here.
        let (from, frames) = (from / thin * thin, frames);
        let kept = unsafe { keep(layer, &source, from / thin, frames / thin) };
        let skip = if kept.1 { 0 } else { kept.0 * thin };
        let at = start + (from + skip) * frame;
        unsafe { file.seek_from_start(i32::try_from(at).ok()?) }.ok()?;
        Some((tag, channels, hertz, width, thin, (frames - kept.0 * thin) * frame, at, from / thin, kept))
    });
    match reading {
        Some((tag, channels, hertz, width, thin, left, at, from, (kept, kept_after))) => Some(Reading {
            file,
            layer,
            source,
            width: width as usize,
            channels: channels as usize,
            float: tag == 3,
            thin: thin as usize,
            left,
            done: if kept_after { 0 } else { kept },
            at,
            carry: [0; CARRY],
            carried: 0,
            from,
            kept,
            kept_after,
            all: left.max(1),
            rate: hertz as f32 / (super::super::hertz() * thin) as f32,
            peak: 0,
            power: 0.0,
        }),
        None => {
            let _ = unsafe { file.close() };
            None
        }
    }
}

/// Move what the slot, closed, already has of the `frames` from `from` of the
/// same file: how many, and whether they are the last ones.
unsafe fn keep(n: usize, source: &Source, from: u32, frames: u32) -> (u32, bool) {
    /// The end of what is there was faded by `finish`.
    const FADED: u32 = 128;
    let old = held(n);
    let same = KEPT.get(n).is_some_and(|k| k.swap(u32::MAX, AcqRel) == generation(n))
        && (old.kind, old.hash, old.folder) == (FILE, source.hash, source.folder);
    // Until the new one is there the slot holds nothing whole.
    hold(n, &Source { kind: NOTHING, ..old });
    let there = get(&LENGTH, n).min(FRAMES_MAX).saturating_sub(FADED);
    let was = get(&KEPT_FROM, n);
    let sound = slot(n);
    if !same || there == 0 {
        return (0, false);
    }
    if from >= was {
        let skip = from - was;
        let kept = there.saturating_sub(skip).min(frames.saturating_sub(1));
        unsafe { core::ptr::copy(sound.add(skip as usize), sound, kept as usize) };
        (kept, false)
    } else {
        // Up to the end, or they are of no use.
        let skip = was - from;
        let kept = frames.saturating_sub(skip);
        if kept == 0 || kept > there {
            return (0, false);
        }
        unsafe { core::ptr::copy(sound, sound.add(skip as usize), kept as usize) };
        (kept, true)
    }
}

/// Format (tag, channels, hertz, bytes a sample), where the sound starts and
/// its bytes.
unsafe fn header(file: &mut File) -> Option<([u32; 4], u32, u32)> {
    let b = &mut bounce()[..512];
    let got = unsafe { file.read(b) }.ok()?;
    if got < 44 || b.get(..4) != Some(b"RIFF") || b.get(8..12) != Some(b"WAVE") {
        return None;
    }
    let mut format = None;
    // Where `b` is in the file, and the chunk looked at.
    let (mut base, mut at) = (0u32, 12u32);
    for _ in 0..40 {
        if at + 48 > base + 512 || at < base {
            unsafe { file.seek_from_start(i32::try_from(at).ok()?) }.ok()?;
            base = at;
            if unsafe { file.read(b) }.ok()? < 8 {
                return None;
            }
        }
        let here = (at - base) as usize;
        let size = u32_at(b, here + 4);
        match b.get(here..here + 4)? {
            b"fmt " => {
                let mut tag = u16_at(b, here + 8);
                if tag == 0xfffe {
                    tag = u16_at(b, here + 32);
                }
                let (channels, hertz, bits) = (u16_at(b, here + 10), u32_at(b, here + 12), u16_at(b, here + 22));
                let known = matches!((tag, bits), (1, 16 | 24 | 32) | (3, 32));
                if !known || !(1..=16).contains(&channels) || !(4_000..=200_000).contains(&hertz) {
                    return None;
                }
                format = Some([tag, channels, hertz, bits / 8]);
            }
            b"data" => return Some((format?, at + 8, size)),
            _ => {}
        }
        at = at.checked_add(8)?.checked_add(size)?.checked_add(size & 1)?;
    }
    None
}

impl Reading {
    /// One piece of `most` bytes. `None` = an error, else whether it is over.
    unsafe fn step(&mut self, most: usize) -> Option<bool> {
        let group = self.width * self.channels * self.thin;
        // To the end of a sector, then whole ones.
        let want = (most - self.at as usize % 512).min(self.left as usize);
        let buffer = bounce();
        // A file cut short is good up to there.
        let got = match unsafe { self.file.read(buffer.get_mut(CARRY..CARRY + want)?) } {
            Ok(got) => got.min(want),
            Err(_) if self.done >= 512 => 0,
            Err(_) => return None,
        };
        self.at += got as u32;
        let first = CARRY - self.carried;
        for (to, from) in buffer.get_mut(first..CARRY)?.iter_mut().zip(self.carry) {
            *to = from;
        }
        let data = buffer.get(first..CARRY + got)?;
        let whole = data.len() / group * group;
        let (data, rest) = data.split_at(whole);
        self.carried = rest.len();
        for (to, from) in self.carry.iter_mut().zip(rest) {
            *to = *from;
        }
        let sound = slot(self.layer);
        let scale = 1.0 / (self.channels * self.thin) as f32;
        for group in data.chunks_exact(group) {
            if self.done >= FRAMES_MAX {
                break;
            }
            let mut sum = 0.0;
            for s in group.chunks_exact(self.width) {
                sum += match *s {
                    [a, b] => i16::from_le_bytes([a, b]) as f32,
                    [a, b, c] => (i32::from_le_bytes([0, a, b, c]) >> 8) as f32 * (1.0 / 256.0),
                    [a, b, c, d] if self.float => {
                        let x = f32::from_le_bytes([a, b, c, d]);
                        if x.is_finite() { x * 32_768.0 } else { 0.0 }
                    }
                    [a, b, c, d] => i32::from_le_bytes([a, b, c, d]) as f32 * (1.0 / 65_536.0),
                    _ => 0.0,
                };
            }
            let x = (sum * scale).max(-32_767.0).min(32_767.0);
            self.power += x * x * (1.0 / 1_073_741_824.0);
            let x = x as i16;
            self.peak = self.peak.max(i32::from(x)).max(-i32::from(x));
            unsafe { sound.add(self.done as usize).write(x) };
            self.done += 1;
        }
        self.left = self.left.saturating_sub(want as u32);
        let over = got < want || self.left == 0 || self.done >= FRAMES_MAX;
        if over && self.kept_after && self.left == 0 {
            self.done += self.kept;
        }
        Some(over)
    }

    /// How loud the frames are that did not come from the card.
    fn measure_kept(&mut self) {
        let from = if self.kept_after { self.all / (self.width * self.channels * self.thin) as u32 } else { 0 };
        for i in from..(from + self.kept).min(FRAMES_MAX) {
            let x = i32::from(unsafe { slot(self.layer).add(i as usize).read() });
            self.peak = self.peak.max(x).max(-x);
            self.power += (x * x) as f32 * (1.0 / 1_073_741_824.0);
        }
    }

    fn tell(&self) {
        let percent = (self.all - self.left.min(self.all)) / (self.all / 100 + 1);
        PROGRESS.store((self.layer as u32 + 1) << 8 | percent.min(99), Relaxed);
    }
}

impl Card {
    pub const NEW: Self = Self { reading: None, writing: None, closed_at: [0; LAYERS], closed: [false; LAYERS] };

    pub fn busy(&self) -> bool {
        self.reading.is_some() || self.writing.is_some()
    }

    /// Forget what is not on the card, to look for it again.
    pub fn look_again(&self) {
        for n in 0..LAYERS {
            if mode(n) == EMPTY && held(n).kind == FILE {
                hold(n, &Source::from(NOTHING, 0));
            }
        }
    }

    /// A piece of work for the layers, `wanted` as they are now. Short: the
    /// task has the encoders to follow too.
    /// `first` is the layer to look at before the others.
    pub unsafe fn step(&mut self, wanted: &[Source; LAYERS], settled: &[bool; LAYERS], first: usize) -> News {
        let from = now();
        let news = unsafe { self.work(wanted, settled, first, from) };
        match &self.reading {
            Some(reading) => reading.tell(),
            None => PROGRESS.store(0, Relaxed),
        }
        news
    }

    /// A file is being read and the card is free: the task may come back soon.
    pub fn hurry(&self) -> bool {
        self.reading.is_some() && pace() == Pace::Free
    }

    unsafe fn work(&mut self, wanted: &[Source; LAYERS], settled: &[bool; LAYERS], first: usize, from: u32) -> News {
        if let Some(mut reading) = self.reading.take() {
            let n = reading.layer;
            let wanted = &wanted[n % LAYERS];
            if !wanted.same(&reading.source) || mode(n) != EMPTY {
                // Another sound meanwhile.
                let _ = unsafe { reading.file.close() };
                return News::None;
            }
            // Alone on the card, most of the time; with the pads, eight
            // thousandths of a second; with the recorder on, two small pieces,
            // as four pads together read less.
            let (piece, time, rounds) = match pace() {
                Pace::Free => (PIECE, 14, 64),
                Pace::Shared => (SMALL, 8, 64),
                Pace::Recorder => (SMALL, 8, 2),
            };
            for round in 1..=64 {
                match unsafe { reading.step(piece) } {
                    Some(false) if round >= rounds || now().wrapping_sub(from) >= time => {
                        self.reading = Some(reading);
                        return News::None;
                    }
                    Some(false) => {}
                    Some(true) if reading.done >= 256 => {
                        let _ = unsafe { reading.file.close() };
                        unsafe { finish(slot(n), reading.done) };
                        let peak = reading.peak as f32 * (1.0 / 32_768.0);
                        set(&LENGTH, n, reading.done);
                        set(&RATE, n, reading.rate.to_bits());
                        set(&GAIN, n, even_gain(peak, reading.power / reading.done as f32).to_bits());
                        set(&GENERATION, n, get(&GENERATION, n).wrapping_add(1));
                        set(&KEPT_FROM, n, reading.from);
                        set(&KEPT, n, generation(n));
                        hold(n, &reading.source);
                        set(&MODE, n, SAMPLE);
                        return News::None;
                    }
                    _ => {
                        let _ = unsafe { reading.file.close() };
                        hold(n, &reading.source);
                        return News::Unreadable(n);
                    }
                }
            }
            self.reading = Some(reading);
            return News::None;
        }
        for n in (0..LAYERS).map(|n| (first + n) % LAYERS) {
            let wanted = wanted[n];
            // A take is made by `take`, not looked for.
            if mode(n) == TAKING || (wanted.same(&held(n)) && !self.closed[n]) || !settled[n] {
                continue;
            }
            if self.writing.as_ref().is_some_and(|w| w.layer == n) {
                continue;
            }
            if mode(n) != EMPTY && self.closed[n] {
                // Filled by a take in the meantime.
                self.closed[n] = false;
                continue;
            }
            if mode(n) != EMPTY {
                set(&MODE, n, EMPTY);
                self.closed_at[n] = from;
                self.closed[n] = true;
                return News::None;
            }
            if from.wrapping_sub(self.closed_at[n]) < 10 {
                continue;
            }
            if wanted.kind != FILE || unsafe { fs_ready() } != 0 {
                self.closed[n] = false;
            }
            match wanted.kind {
                CHANNEL => {
                    unsafe { core::ptr::write_bytes(slot(n), 0, FRAMES_MAX as usize + 1) };
                    set(&WRITE, n, 0);
                    set(&INPUT, n, wanted.input);
                    set(&FROZEN, n, 0);
                    set(&LENGTH, n, FRAMES_MAX);
                    set(&GENERATION, n, get(&GENERATION, n).wrapping_add(1));
                    hold(n, &wanted);
                    set(&MODE, n, LIVE);
                }
                FILE => {
                    if unsafe { fs_ready() } == 0 {
                        continue;
                    }
                    let Some(sample) = Sample::find(wanted.folder, wanted.hash) else {
                        hold(n, &wanted);
                        return News::Missing(n);
                    };
                    self.reading = unsafe { open(n, wanted, &sample.path()) };
                    if self.reading.is_none() {
                        hold(n, &wanted);
                        return News::Unreadable(n);
                    }
                    if let Some(reading) = &mut self.reading {
                        reading.measure_kept();
                    }
                }
                TAKE => {
                    // Gone: it was never saved.
                    hold(n, &wanted);
                    return News::Missing(n);
                }
                _ => hold(n, &wanted),
            }
            return News::None;
        }
        News::None
    }

    /// Write the take of layer `n` to SOUND_PAD/COMUNE, a piece at a time.
    /// `None` = still at it.
    pub unsafe fn save(&mut self, n: usize) -> Option<News> {
        let from = now();
        if self.writing.is_none() {
            if mode(n) != SAMPLE || held(n).kind != TAKE {
                return Some(News::None);
            }
            self.writing = unsafe { create(n) };
            if self.writing.is_none() {
                return Some(News::NotSaved);
            }
            return None;
        }
        let writing = self.writing.as_mut()?;
        let n = writing.layer;
        let whole = mode(n) == SAMPLE && get(&GENERATION, n) == writing.generation;
        let mut fine = whole;
        while fine && writing.done < writing.frames && now().wrapping_sub(from) < 8 {
            let count = (SMALL as u32 / 2).min(writing.frames - writing.done);
            let sound = unsafe { slot(n).add(writing.done as usize) };
            let out = bounce();
            for i in 0..count as usize {
                let x = f32::from(unsafe { sound.add(i).read() }) * writing.gain;
                let x = x.max(-32_767.0).min(32_767.0) as i16;
                // Within the piece, which is aligned.
                unsafe { out.as_mut_ptr().cast::<i16>().add(i).write(x) };
            }
            fine = unsafe { writing.file.write_all(out.get(..2 * count as usize).unwrap_or(&[])) }.is_ok();
            writing.done += count;
        }
        if fine && writing.done < writing.frames {
            return None;
        }
        let writing = self.writing.take()?;
        let closed = unsafe { writing.file.close() }.is_ok();
        if !fine || !closed {
            return Some(News::NotSaved);
        }
        // The pads see it too.
        unsafe { sound_pad_scan_folders() };
        hold(n, &Source { kind: FILE, folder: files::COMMON, section: 0, hash: files::hash_of(&writing.name), ..held(n) });
        Some(News::Saved(n, Text::new().put(writing.name.first_chunk::<8>().unwrap_or(b"PRESA   "))))
    }
}

/// The next free name in COMUNE, and the header of a mono 16-bit WAV.
unsafe fn create(n: usize) -> Option<Writing> {
    let frames = get(&LENGTH, n);
    // As loud as it goes without clipping, or 24 dB more.
    let peak = (0..frames as usize).map(|i| i32::from(unsafe { slot(n).add(i).read() }).abs()).max().unwrap_or(0);
    let gain = (31_000.0 / peak.max(1) as f32).min(16.0);
    let mut name = *b"PRESA000.WAV";
    for number in 1..1000u32 {
        name[5] = digit(number / 100);
        name[6] = digit(number / 10);
        name[7] = digit(number);
        if Sample::find(files::COMMON, files::hash_of(&name)).is_some() {
            continue;
        }
        let path = files::path_in(files::COMMON, name.iter().map(|&c| u16::from(c)));
        // The list may be behind the card.
        if let Ok(file) = unsafe { File::open_read(path.as_ptr()) } {
            let _ = unsafe { file.close() };
            continue;
        }
        let mut file = unsafe { File::create(path.as_ptr()) }.ok()?;
        let bytes = 2 * frames;
        let words = [
            u32::from_le_bytes(*b"RIFF"),
            36 + bytes,
            u32::from_le_bytes(*b"WAVE"),
            u32::from_le_bytes(*b"fmt "),
            16,
            1 | 1 << 16,
            hertz(),
            2 * hertz(),
            2 | 16 << 16,
            u32::from_le_bytes(*b"data"),
            bytes,
        ];
        let out = bounce();
        unsafe { out.as_mut_ptr().cast::<[u32; 11]>().write(words) };
        if unsafe { file.write_all(&out[..44]) }.is_err() {
            let _ = unsafe { file.close() };
            return None;
        }
        return Some(Writing {
            file,
            layer: n,
            generation: get(&GENERATION, n),
            gain,
            done: 0,
            frames,
            name,
        });
    }
    None
}
