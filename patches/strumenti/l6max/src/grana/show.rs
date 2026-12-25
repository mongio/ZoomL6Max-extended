//! GRANA's parameters as the display writes them.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::super::text::{Text, dialog};
use super::engine::*;
use super::{tempo_now, value};

const NAMES: [&[u8]; COUNT] = [
    b"POSIZIONE", b"AREA", b"SCAN", b"DIREZIONE", b"DIMENSIONE", b"DENSITA'", b"SPRAY", b"PITCH", //
    b"MOTORE", b"", b"", b"", b"", b"FINESTRA", b"REVERSE", b"JITTER", //
    b"ATTACCO", b"RILASCIO", b"FILTRO", b"RISONANZA", b"STEREO", b"SALTO", b"RIPARTENZA", b"TEMPO", //
    b"LFO 1 FORMA", b"LFO 1 VELOCITA'", b"LFO 1 INTENS.", b"LFO 1 VERSO", //
    b"LFO 2 FORMA", b"LFO 2 VELOCITA'", b"LFO 2 INTENS.", b"LFO 2 VERSO", //
    b"VOLUME 1", b"VOLUME 2", b"VOLUME 3", b"VOLUME 4", b"PITCH 1", b"PITCH 2", b"PITCH 3", b"PITCH 4", //
    b"PAN 1", b"PAN 2", b"PAN 3", b"PAN 4", b"INIZIO 1", b"INIZIO 2", b"INIZIO 3", b"INIZIO 4", //
    b"AREA 1", b"AREA 2", b"AREA 3", b"AREA 4",
];
const DIRECTIONS: [&[u8]; 4] = [b"AVANTI", b"INDIETRO", b"ALTERNATO", b"A CASO"];
const ENGINES: [&[u8]; 4] = [b"CLASSICO", b"STIRAMENTO", b"FORMANTI", b"RISONATORE"];
const KNOB_NAMES: [[&[u8]; 4]; 4] = [
    [b"RITMO", b"CAOS", b"INTERVALLI", b"GLISSANDO"],
    [b"VELOCITA'", b"SFOCATURA", b"ARMONICI", b"DERIVA"],
    [b"FORMANTE", b"LARGHEZZA", b"RESPIRO", b"VIBRATO"],
    [b"DECADIMENTO", b"TIMBRO", b"DISPERSIONE", b"MIX"],
];
const RHYTHMS: [&[u8]; 6] = [b"1/4", b"1/8", b"1/8T", b"1/16", b"1/16T", b"1/32"];
const LEAPS: [&[u8]; 3] = [b"OTT. ", b"QUINTE ", b"SCALA "];
const WINDOW_NAMES: [&[u8]; 4] = [b"MORBIDA", b"PIATTA", b"PERC", b"INVERSA"];
const WAVES: [&[u8]; 7] =
    [b"SINUSOIDE", b"TRIANGOLO", b"DENTE SU", b"DENTE GIU'", b"QUADRA", b"A GRADINI", b"A CASO"];
const CYCLES: [&[u8]; 7] = [b"4/1", b"2/1", b"1/1", b"1/2", b"1/4", b"1/8", b"1/16"];
const GOALS: [&[u8]; DESTINATIONS] = [
    b"POSIZIONE", b"AREA", b"SCAN", b"DIMENSIONE", b"DENSITA'", b"SPRAY", b"PITCH", b"FILTRO", //
    b"RISONANZA", b"VOLUME", b"STEREO", b"STRATI 1-2", b"GIRO STRATI", //
    b"MOTORE 1", b"MOTORE 2", b"MOTORE 3", b"MOTORE 4", //
    b"PITCH 1", b"PITCH 2", b"PITCH 3", b"PITCH 4", b"PAN 1", b"PAN 2", b"PAN 3", b"PAN 4", //
    b"VEL. LFO 1", b"INT. LFO 1",
];

fn pick(list: &[&'static [u8]], n: usize) -> Text {
    Text::new().put(list.get(n).copied().unwrap_or(b"-"))
}

fn whole(x: f32) -> u32 {
    (x.max(0.0) + 0.5) as u32
}

/// Hertz, with the decimals that say something.
fn hertz(x: f32) -> Text {
    let text = Text::new();
    if x >= 9_950.0 {
        return text.tenths(whole(x * 0.01)).put(b" KHZ");
    }
    match x {
        _ if x < 10.0 => text.hundredths(whole(x * 100.0)),
        _ if x < 100.0 => text.tenths(whole(x * 10.0)),
        _ => text.number(whole(x)),
    }
    .put(b" HZ")
}

/// Milliseconds, then seconds.
fn time(ms: f32) -> Text {
    if ms < 1000.0 { Text::new().number(whole(ms)).put(b" MS") } else { Text::new().hundredths(whole(ms * 0.1)).put(b" S") }
}

fn percent(v: u32) -> Text {
    Text::new().number(v).put(b" %")
}

/// Hundredths of a semitone.
fn semitones(cents: i32) -> Text {
    let sign: &[u8] = if cents < 0 { b"-" } else if cents > 0 { b"+" } else { b"" };
    let a = cents.unsigned_abs();
    let text = Text::new().put(sign);
    match a {
        1..=25 => text.number(a).put(b" CENT"),
        _ if a % 100 == 0 => text.number(a / 100).put(b" ST"),
        _ => text.hundredths(a).put(b" ST"),
    }
}

pub fn engine_name(engine: u8) -> &'static [u8] {
    ENGINES.get(usize::from(engine)).copied().unwrap_or(b"")
}

pub fn name(index: usize) -> &'static [u8] {
    if (KNOB..KNOB + 4).contains(&index) {
        let engine = usize::from(value(ENGINE) & 3);
        return KNOB_NAMES[engine][index - KNOB];
    }
    NAMES.get(index).copied().unwrap_or(b" ")
}

fn text(index: usize) -> Text {
    let v = u32::from(value(index));
    let n = v as usize;
    let f = v as f32;
    match index {
        POSITION => Text::new().tenths(v * 5).put(b" %"),
        AREA => Text::new().tenths((v * v + 20) / 40).put(b" %"),
        DIRECTION => pick(&DIRECTIONS, n),
        SIZE => time(size_ms(f)),
        DENSITY => {
            let hz = density_hz(f);
            let text = Text::new();
            if hz < 20.0 { text.tenths(whole(hz * 10.0)) } else { text.number(whole(hz)) }.put(b"/SEC")
        }
        PITCH => Text::new().signed(n as i32 - 24).put(b" ST"),
        ENGINE => pick(&ENGINES, n),
        _ if (KNOB..KNOB + 4).contains(&index) => match (value(ENGINE), index - KNOB) {
            (CLASSIC, 0) if v == 0 => Text::new().put(b"LIBERO"),
            (CLASSIC, 0) => pick(&RHYTHMS, (n - 1) * 6 / 100),
            (CLASSIC, 2) if v == 0 => Text::new().put(b"NO"),
            (CLASSIC, 2) => {
                let at = (v - 1).min(101);
                pick(&LEAPS, (at / 34).min(2) as usize).number(25 + at % 34 * 75 / 33).put(b" %")
            }
            (CLASSIC, 3) | (FORMANT, 0) => semitones((n as i32 - 50) * 24),
            _ => percent(v),
        },
        WINDOW => pick(&WINDOW_NAMES, n),
        JITTER => Text::new().put(if v == 0 { b"" } else { b"+-" }).number(v * 12).put(b" CENT"),
        ATTACK | RELEASE => time(envelope_ms(f)),
        CUTOFF if v == 200 => Text::new().put(b"APERTO"),
        CUTOFF => hertz(cutoff_hz(f)),
        RESTART => pick(&[b"NO", b"SI"], n),
        TEMPO => {
            let (bpm, clock) = tempo_now();
            Text::new().number(bpm).put(if clock { b" CLOCK" } else { b" BPM" })
        }
        _ if (LFO..LFO + 8).contains(&index) => match (index - LFO) % 4 {
            0 => pick(&WAVES, n),
            1 if v >= u32::from(IN_TIME) => pick(&CYCLES, n - usize::from(IN_TIME)),
            1 => hertz(lfo_hz(f)),
            2 => Text::new().signed(n as i32 - 100).put(b" %"),
            _ => pick(&GOALS, n),
        },
        _ if (PITCHES..PITCHES + 4).contains(&index) => semitones(layer_cents(v as u8)),
        _ if (PANS..PANS + 4).contains(&index) => match v {
            100 => Text::new().put(b"CENTRO"),
            0..100 => Text::new().put(b"L ").number(100 - v),
            _ => Text::new().put(b"R ").number(v - 100),
        },
        _ if (STARTS..STARTS + 4).contains(&index) => {
            let d = n as i32 - 100;
            Text::new().put(if d < 0 { b"-" } else if d > 0 { b"+" } else { b"" }).tenths(d.unsigned_abs() * 5).put(b" %")
        }
        _ => percent(v),
    }
}

pub fn show(index: usize) {
    dialog(name(index), text(index).get());
}
