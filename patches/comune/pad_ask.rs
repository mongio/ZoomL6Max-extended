//! What the web editor asks of the pads: the instruments' patch, which has the
//! editor's port, hands it to pad-per-scena with
//! `mixer_apply_channel_parameter(DIALOG_MAGIC, PADS, 0, address, what)`.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub const PADS: u32 = 0x10b;

// `what`.
/// At `address` the bytes of a `Report`.
pub const REPORT: u32 = 0;
/// An `Ask` to be done on the pads' own task; `done` comes back 1 if it was
/// taken, 0 while there is another one.
pub const POST: u32 = 1;
/// The last one posted, if `done` comes back 1.
pub const COLLECT: u32 = 2;
/// Two words: which option, its value.
pub const OPTION: u32 = 3;

/// A scene that is not one: the pads as they are now.
pub const NOW: u32 = 4;
/// Also what a value has when it is left as it is.
pub const NOTHING: u32 = u32::MAX;
pub const NAME: usize = 60;

// `Ask::what`.
pub const READ: u32 = 0;
pub const WRITE: u32 = 1;
/// The scene's pads one at a time: `kind` 0 no, 1 yes, NOTHING.
pub const ALONE: u32 = 2;

// `Ask::kind`.
pub const LEAVE: u32 = 0;
pub const EMPTY: u32 = 1;
pub const FILE: u32 = 2;

// `Ask::result`.
pub const DONE: u32 = 0;
pub const MISSING: u32 = 1;
pub const WRONG_FORMAT: u32 = 2;
pub const NO_CARD: u32 = 3;
pub const RECORDING: u32 = 4;
pub const BAD: u32 = 5;
pub const TO_CONVERT: u32 = 6;

// Options.
pub const FOLLOW_SCENES: u32 = 0;
pub const CHANGE: u32 = 1;
pub const ALONE_NOW: u32 = 2;
/// Plus the pad: 1 plays it, 0 stops it with its fade.
pub const PLAY: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ask {
    pub done: u32,
    pub what: u32,
    pub scene: u32,
    pub pad: u32,
    pub result: u32,
    pub kind: u32,
    /// The file is on the card.
    pub found: u32,
    pub level: u32,
    pub mode: u32,
    pub fade_in: u32,
    pub fade_out: u32,
    pub send: u32,
    pub folder: u32,
    pub name: [u16; NAME + 2],
}

impl Ask {
    pub const NEW: Self = Self {
        done: 0,
        what: READ,
        scene: 0,
        pad: 0,
        result: DONE,
        kind: LEAVE,
        found: 1,
        level: NOTHING,
        mode: NOTHING,
        fade_in: NOTHING,
        fade_out: NOTHING,
        send: NOTHING,
        folder: NOTHING,
        name: [0; NAME + 2],
    };
}

/// Follows the scenes, change, one at a time, scene (NOW: none), card and
/// recorder, four pads (0 still, 1 playing, 2 paused), one at a time of the four
/// scenes; for each pad level, mode, fades (16 bits), send; then two marks of 16
/// bits: they change with the table and with the pads' files.
pub type Report = [u8; 45];
