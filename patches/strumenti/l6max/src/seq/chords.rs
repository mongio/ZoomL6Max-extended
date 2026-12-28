//! The chords a step can play. Each is written twice: up to four notes, as the
//! voices of OCTO and GRANA are (from the ninth on the fifth is left out, or the
//! third of the elevenths), and whole, up to six, for MIDI OUT. Scales, and the inversion that moves the voices least. Nothing
//! of the firmware is here: the host tests use it as it is.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub const NOTES: usize = 6;

/// Semitones from the root.
pub struct Chord {
    pub name: &'static [u8],
    pub notes: &'static [u8],
    /// The whole of it; empty if `notes` already are.
    pub whole: &'static [u8],
}

macro_rules! chords {
    ($($name:literal [$($note:literal)*] $(+ [$($more:literal)*])?)*) => {
        &[$(Chord { name: $name, notes: &[$($note),*], whole: &[$($($more),*)?] }),*]
    };
}

/// The order is stored: new ones go at the end.
pub const CHORDS: &[Chord] = chords! {
    b"NOTA" [0]
    b"OTTAVA" [0 12]
    b"QUINTA" [0 7 12]
    b"MAGGIORE" [0 4 7]
    b"MINORE" [0 3 7]
    b"SUS2" [0 2 7]
    b"SUS4" [0 5 7]
    b"DIMINUITO" [0 3 6]
    b"AUMENTATO" [0 4 8]
    b"6" [0 4 7 9]
    b"m6" [0 3 7 9]
    b"7" [0 4 7 10]
    b"MAJ7" [0 4 7 11]
    b"m7" [0 3 7 10]
    b"m MAJ7" [0 3 7 11]
    b"m7 b5" [0 3 6 10]
    b"DIM7" [0 3 6 9]
    b"7 SUS4" [0 5 7 10]
    b"ADD9" [0 4 7 14]
    b"m ADD9" [0 3 7 14]
    b"9" [0 4 10 14] + [0 4 7 10 14]
    b"MAJ9" [0 4 11 14] + [0 4 7 11 14]
    b"m9" [0 3 10 14] + [0 3 7 10 14]
    b"6/9" [0 4 9 14] + [0 4 7 9 14]
    b"11" [0 10 14 17] + [0 4 7 10 14 17]
    b"m11" [0 3 10 17] + [0 3 7 10 14 17]
    b"MAJ7 #11" [0 4 11 18] + [0 4 7 11 14 18]
    b"13" [0 4 10 21] + [0 4 7 10 14 21]
    b"MAJ13" [0 4 11 21] + [0 4 7 11 14 21]
    b"m13" [0 3 10 21] + [0 3 7 10 14 21]
    b"7 b9" [0 4 10 13] + [0 4 7 10 13]
    b"7 #9" [0 4 10 15] + [0 4 7 10 15]
    b"7 b5" [0 4 6 10]
    b"7 #5" [0 4 8 10]
    b"QUARTE" [0 5 10 15] + [0 5 10 15 20 25]
    b"QUINTE" [0 7 14 21] + [0 7 14 21 28]
    b"TRISTANO" [0 6 10 15]
    b"MISTICO" [0 6 10 16] + [0 6 10 16 21 26]
    b"TONI INTERI" [0 2 4 6] + [0 2 4 6 8 10]
    b"CLUSTER" [0 1 2 3] + [0 1 2 3 4 5]
    // Of the scale: degrees, not semitones.
    b"TRIADE" [0 2 4]
    b"SETTIMA" [0 2 4 6]
    b"NONA" [0 2 6 8] + [0 2 4 6 8]
};
/// The first one that follows the scale.
pub const IN_SCALE: usize = 40;

pub struct Scale {
    pub name: &'static [u8],
    /// Which semitones from the tonic, a bit each.
    pub steps: u16,
}

const fn scale(name: &'static [u8], notes: &[u8]) -> Scale {
    let mut steps = 0;
    let mut i = 0;
    while i < notes.len() {
        steps |= 1 << notes[i];
        i += 1;
    }
    Scale { name, steps }
}

const MAJOR: u16 = 0b1010_1011_0101;

/// The order is stored: new ones go at the end.
pub const SCALES: &[Scale] = &[
    Scale { name: b"CROMATICA", steps: 0xfff },
    Scale { name: b"MAGGIORE", steps: MAJOR },
    scale(b"MINORE", &[0, 2, 3, 5, 7, 8, 10]),
    scale(b"DORICA", &[0, 2, 3, 5, 7, 9, 10]),
    scale(b"FRIGIA", &[0, 1, 3, 5, 7, 8, 10]),
    scale(b"LIDIA", &[0, 2, 4, 6, 7, 9, 11]),
    scale(b"MISOLIDIA", &[0, 2, 4, 5, 7, 9, 10]),
    scale(b"LOCRIA", &[0, 1, 3, 5, 6, 8, 10]),
    scale(b"MINORE ARM", &[0, 2, 3, 5, 7, 8, 11]),
    scale(b"PENTA MAGG", &[0, 2, 4, 7, 9]),
    scale(b"PENTA MIN", &[0, 3, 5, 7, 10]),
    scale(b"BLUES", &[0, 3, 5, 6, 7, 10]),
    scale(b"TONI INTERI", &[0, 2, 4, 6, 8, 10]),
    scale(b"DIMINUITA", &[0, 2, 3, 5, 6, 8, 9, 11]),
    scale(b"HIRAJOSHI", &[0, 2, 3, 7, 8]),
    scale(b"FRIGIA DOM", &[0, 1, 4, 5, 7, 8, 10]),
];

/// A scale on its tonic (0-11, DO = 0).
#[derive(Clone, Copy)]
pub struct Key {
    pub scale: u32,
    pub tonic: u32,
}

impl Key {
    fn steps(self) -> u16 {
        SCALES.get(self.scale as usize).map_or(0xfff, |s| s.steps)
    }

    fn has(self, steps: u16, note: i32) -> bool {
        steps >> (note + 120 - self.tonic as i32) as u32 % 12 & 1 != 0
    }

    /// The note of the scale nearest to `note`, the lower of two.
    pub fn nearest(self, note: i32) -> i32 {
        (0..12).flat_map(|d| [note - d, note + d]).find(|&n| self.has(self.steps(), n)).unwrap_or(note)
    }

    /// The next note of the scale, `up` or down.
    pub fn next(self, note: i32, up: bool) -> i32 {
        let one = if up { 1 } else { -1 };
        (1..=12).map(|d| note + d * one).find(|&n| self.has(self.steps(), n)).unwrap_or(note)
    }

    /// `degrees` above `note`, which is of the scale. All twelve notes are no
    /// scale to build a chord on: the major one is.
    fn above(self, note: i32, degrees: u8) -> i32 {
        let steps = if self.steps() == 0xfff { MAJOR } else { self.steps() };
        let mut at = note;
        for _ in 0..degrees {
            at = (1..=12).map(|d| at + d).find(|&n| self.has(steps, n)).unwrap_or(at + 1);
        }
        at
    }
}

/// Notes from the lowest up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Voicing {
    pub notes: [i32; NOTES],
    pub len: usize,
}

impl Voicing {
    pub const NONE: Self = Self { notes: [0; NOTES], len: 0 };

    pub fn get(&self) -> &[i32] {
        self.notes.get(..self.len).unwrap_or(&[])
    }

    /// Chord `chord` on `root`, as it is written: `whole` or for four voices.
    pub fn of(chord: usize, root: i32, key: Key, whole: bool) -> Self {
        let mut out = Self::NONE;
        let Some(shape) = CHORDS.get(chord) else { return out };
        let notes = if whole && !shape.whole.is_empty() { shape.whole } else { shape.notes };
        for (to, &step) in out.notes.iter_mut().zip(notes) {
            *to = if chord >= IN_SCALE { key.above(root, step) } else { root + i32::from(step) };
            out.len += 1;
        }
        out
    }

    fn sort(&mut self) {
        let len = self.len;
        let Some(notes) = self.notes.get_mut(..len) else { return };
        for _ in 0..NOTES {
            for i in 1..notes.len() {
                if let Some(pair) = notes.get_mut(i - 1..=i) {
                    if let [a, b] = pair {
                        if *a > *b {
                            core::mem::swap(a, b);
                        }
                    }
                }
            }
        }
    }

    /// Twice the middle of it.
    fn middle(&self) -> i32 {
        let notes = self.get();
        let sum: i32 = notes.iter().sum();
        2 * sum / notes.len().max(1) as i32
    }

    /// How far the voices go from `other`'s to these.
    fn far(&self, other: &Self) -> i32 {
        // With a voice more or less, each one from the nearest.
        let from = |a: &Self, b: &Self| -> i32 {
            a.get().iter().map(|x| b.get().iter().map(|y| (x - y).abs()).min().unwrap_or(0)).sum()
        };
        from(self, other) + from(other, self)
    }

    /// The inversion of this chord nearest to the voices of `last`. It stays
    /// around where it was written, so that a sequence never climbs away.
    pub fn near(self, last: &Self) -> Self {
        if self.len < 3 || last.len < 2 {
            return self;
        }
        let home = self.middle();
        let mut best = self;
        let mut score = i32::MAX;
        for ups in 0..3u32.pow(self.len as u32) {
            // Each voice an octave down, where it is, or an octave up.
            let mut tried = self;
            let mut digits = ups;
            for note in tried.notes.iter_mut().take(self.len) {
                *note += [0, -12, 12][(digits % 3) as usize];
                digits /= 3;
            }
            tried.sort();
            if (tried.middle() - home).abs() > 14 {
                continue;
            }
            // Of equals the closest to home, and no two on the same note.
            let same = tried.get().windows(2).any(|w| w[0] == w[1]);
            let far = tried.far(last) * 64 + (tried.middle() - home).abs() + if same { 100_000 } else { 0 };
            if far < score {
                score = far;
                best = tried;
            }
        }
        best
    }
}
