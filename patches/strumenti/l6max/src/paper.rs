//! Letters and dots for the pictures on the mixer's display, black and white,
//! 128 x 64: GRANA's and the sequencer's. Pure drawing.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

pub const WIDTH: usize = 128;
pub const HEIGHT: usize = 64;
/// Eight dots a byte, one under the other, the top one in bit 0.
pub type Dots = [u8; WIDTH * HEIGHT / 8];
/// What is said is as tall as this.
pub const BAND: i32 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    White,
    Black,
    /// The other way round.
    Flip,
}

/// Letters of 5 x 7 dots; twice as high; twice as high and bold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Small,
    Tall,
    Big,
}

impl Size {
    pub fn high(self) -> i32 {
        if self == Size::Small { 1 } else { 2 }
    }

    /// How wide a letter's column is, and where it starts: the upright strokes
    /// of a big one, columns 0, 2 and 4, take two dots.
    pub fn column(self, n: i32) -> (i32, i32) {
        if self == Size::Big { (2 - (n & 1), n + (n + 1) / 2) } else { (1, n) }
    }

    pub fn pitch(self) -> i32 {
        if self == Size::Big { 9 } else { 6 }
    }

    pub fn width(self, text: &[u8]) -> i32 {
        (text.len() as i32 * self.pitch() - 1).max(0)
    }
}

pub struct Paper<'a>(pub &'a mut Dots);

impl Paper<'_> {
    pub fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return;
        }
        if let Some(byte) = self.0.get_mut((y as usize >> 3) * WIDTH + x as usize) {
            let bit = 1 << (y & 7);
            match ink {
                Ink::White => *byte |= bit,
                Ink::Black => *byte &= !bit,
                Ink::Flip => *byte ^= bit,
            }
        }
    }

    pub fn lit(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && self.0.get((y as usize >> 3) * WIDTH + x as usize).is_some_and(|byte| byte >> (y & 7) & 1 != 0)
    }

    pub fn line(&mut self, x: i32, from: i32, to: i32, ink: Ink) {
        for y in from..=to {
            self.dot(x, y, ink);
        }
    }

    pub fn text(&mut self, mut x: i32, y: i32, text: &[u8], size: Size, ink: Ink) {
        let high = size.high();
        for letter in text {
            let at = LETTERS.iter().position(|l| l == letter).unwrap_or(0);
            for (column, bits) in FONT.get(at).into_iter().flatten().enumerate() {
                let (wide, from) = size.column(column as i32);
                for row in (0..7).filter(|row| bits >> row & 1 != 0) {
                    for right in 0..wide {
                        self.line(x + from + right, y + row * high, y + row * high + high - 1, ink);
                    }
                }
            }
            x += size.pitch();
        }
    }

    /// A band, white or not: the name on the left, in two lines if it is long,
    /// the value on the right as big as it fits.
    pub fn said(&mut self, name: &[u8], value: &[u8], white: bool) {
        for x in (0..WIDTH as i32).filter(|_| white) {
            self.line(x, 0, BAND - 1, Ink::White);
        }
        let space = name.iter().position(|&c| c == b'\n');
        let cut = space.is_some();
        let space = space.or_else(|| name.iter().rposition(|&c| c == b' '));
        let first = space.and_then(|at| name.get(..at)).unwrap_or(b"");
        let last = space.and_then(|at| name.get(at + 1..)).unwrap_or(name);
        let two = if space.is_some() { [first, last] } else { [name, b""] };
        // A name far too long leaves its last word. One already in two lines
        // stays so.
        let ways = [
            (if cut { two } else { [name, b""] }, Size::Big),
            (two, Size::Big),
            (if cut { two } else { [name, b""] }, Size::Tall),
            (two, Size::Tall),
            ([last, b""], Size::Tall),
        ];
        let room = WIDTH as i32 - 2;
        let fits = |([a, b], size): &([&[u8]; 2], Size)| {
            let apart = if *size == Size::Big { 4 } else { 2 };
            Size::Small.width(a).max(Size::Small.width(b)) + apart + size.width(value) <= room
        };
        let (lines, size) = *ways.iter().find(|way| fits(way)).unwrap_or(&([b"", b""], Size::Tall));
        let y = if lines[1].is_empty() { 5 } else { 1 };
        self.text(1, y, lines[0], Size::Small, Ink::Flip);
        self.text(1, 9, lines[1], Size::Small, Ink::Flip);
        self.text((WIDTH as i32 - 1 - size.width(value)).max(1), 1, value, size, Ink::Flip);
    }
}

/// The letters of `FONT`, in its order.
const LETTERS: &[u8; 56] = b" !#%&'()*+,-./0123456789:ABCDEFGHIJKLMNOPQRSTUVWXYZ[]_mb";
/// Five columns a letter, the top dot in bit 0.
#[rustfmt::skip]
static FONT: [[u8; 5]; 56] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], [0x00, 0x00, 0x5f, 0x00, 0x00], [0x14, 0x7f, 0x14, 0x7f, 0x14], [0x63, 0x13, 0x08, 0x64, 0x63],
    [0x36, 0x49, 0x55, 0x22, 0x50], [0x00, 0x04, 0x03, 0x00, 0x00], [0x00, 0x1c, 0x22, 0x41, 0x00], [0x00, 0x41, 0x22, 0x1c, 0x00],
    [0x14, 0x08, 0x3e, 0x08, 0x14], [0x08, 0x08, 0x3e, 0x08, 0x08], [0x00, 0x50, 0x30, 0x00, 0x00], [0x00, 0x08, 0x08, 0x08, 0x00],
    [0x00, 0x60, 0x60, 0x00, 0x00], [0x60, 0x10, 0x08, 0x04, 0x03], [0x3e, 0x51, 0x49, 0x45, 0x3e], [0x00, 0x42, 0x7f, 0x40, 0x00],
    [0x62, 0x51, 0x49, 0x49, 0x46], [0x22, 0x41, 0x49, 0x49, 0x36], [0x18, 0x14, 0x12, 0x7f, 0x10], [0x27, 0x45, 0x45, 0x45, 0x39],
    [0x3c, 0x4a, 0x49, 0x49, 0x30], [0x01, 0x61, 0x19, 0x05, 0x03], [0x36, 0x49, 0x49, 0x49, 0x36], [0x06, 0x49, 0x49, 0x29, 0x1e],
    [0x00, 0x36, 0x36, 0x00, 0x00], [0x7e, 0x09, 0x09, 0x09, 0x7e], [0x7f, 0x49, 0x49, 0x49, 0x36], [0x3e, 0x41, 0x41, 0x41, 0x22],
    [0x7f, 0x41, 0x41, 0x41, 0x3e], [0x7f, 0x49, 0x49, 0x49, 0x41], [0x7f, 0x09, 0x09, 0x09, 0x01], [0x3e, 0x41, 0x49, 0x49, 0x3a],
    [0x7f, 0x08, 0x08, 0x08, 0x7f], [0x00, 0x41, 0x7f, 0x41, 0x00], [0x20, 0x40, 0x41, 0x3f, 0x01], [0x7f, 0x08, 0x14, 0x22, 0x41],
    [0x7f, 0x40, 0x40, 0x40, 0x40], [0x7f, 0x02, 0x0c, 0x02, 0x7f], [0x7f, 0x02, 0x0c, 0x10, 0x7f], [0x3e, 0x41, 0x41, 0x41, 0x3e],
    [0x7f, 0x09, 0x09, 0x09, 0x06], [0x3e, 0x41, 0x51, 0x21, 0x5e], [0x7f, 0x09, 0x19, 0x29, 0x46], [0x46, 0x49, 0x49, 0x49, 0x31],
    [0x01, 0x01, 0x7f, 0x01, 0x01], [0x3f, 0x40, 0x40, 0x40, 0x3f], [0x0f, 0x30, 0x40, 0x30, 0x0f], [0x7f, 0x20, 0x18, 0x20, 0x7f],
    [0x63, 0x14, 0x08, 0x14, 0x63], [0x03, 0x04, 0x78, 0x04, 0x03], [0x61, 0x51, 0x49, 0x45, 0x43], [0x00, 0x7f, 0x41, 0x41, 0x00],
    [0x00, 0x41, 0x41, 0x7f, 0x00], [0x40, 0x40, 0x40, 0x40, 0x40],
    [0x7c, 0x04, 0x78, 0x04, 0x78], [0x7f, 0x48, 0x44, 0x44, 0x38],
];
