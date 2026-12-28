//! What the display shows of GRANA: the shape of each layer's sound, the part
//! its grains come from, the scan, the grains, and over them a band with what
//! is being turned, so that nothing covers the sounds. Black and white, 128 x
//! 64; pure drawing.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::engine::{GRAINS, LAYERS, Sight, VOICES};

pub const WIDTH: usize = 128;
pub const HEIGHT: usize = 64;
/// Columns of a sound's shape; its number is on their left.
pub const COLUMNS: usize = 120;
const LEFT: i32 = (WIDTH - COLUMNS) as i32;
/// Eight dots a byte, one under the other, the top one in bit 0.
pub type Dots = [u8; WIDTH * HEIGHT / 8];
/// The lowest and the highest sample of a column.
pub type Shape = [[i16; 2]; COLUMNS];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Empty,
    Sample,
    Live,
    Frozen,
    Taking,
}

/// A layer; places are 0-1 of what its columns span.
#[derive(Clone, Copy)]
pub struct Layer {
    pub state: State,
    pub muted: bool,
    /// Where its grains come from, and how much of it. It goes round.
    pub from: f32,
    pub length: f32,
    /// Where the next frame goes, if the sound is being written.
    pub write: f32,
    /// Each voice's scan; under zero = none.
    pub heads: [f32; VOICES],
}

/// A grain: where it is, where it started, where it goes, how loud (0-1).
#[derive(Clone, Copy)]
pub struct Grain {
    pub layer: u8,
    pub at: f32,
    pub start: f32,
    pub end: f32,
    pub level: f32,
}

pub struct Picture {
    pub layers: [Layer; LAYERS],
    /// By voice, then by grain.
    pub grains: [Option<Grain>; VOICES * GRAINS],
    /// Lamps that blink are on.
    pub blink: bool,
}

/// What a slot holds; `frames` is what its columns span.
#[derive(Clone, Copy)]
pub struct Slot {
    pub state: State,
    pub muted: bool,
    pub frames: u32,
    pub write: u32,
}

impl Picture {
    /// Of the engine as it is in this moment.
    pub unsafe fn of(sight: Sight, slots: &[Slot; LAYERS], blink: bool) -> Self {
        let share = |n: usize| 1.0 / slots.get(n).map_or(1, |s| s.frames).max(1) as f32;
        let mut layers = [Layer {
            state: State::Empty,
            muted: false,
            from: 0.0,
            length: 0.0,
            write: 0.0,
            heads: [-1.0; VOICES],
        }; LAYERS];
        for (n, (layer, slot)) in layers.iter_mut().zip(slots).enumerate() {
            let live = matches!(slot.state, State::Live | State::Frozen);
            let [place, area] = unsafe { sight.area(n) }.map(|x| x * share(n));
            let write = slot.write as f32 * share(n);
            // Of a live sound places go back from now.
            let at = |within: f32| if live { write - place - area * within } else { place + area * within };
            layer.state = slot.state;
            layer.muted = slot.muted;
            layer.write = write;
            if slot.state != State::Taking {
                layer.from = at(if live { 1.0 } else { 0.0 });
                layer.length = area;
                for (v, to) in layer.heads.iter_mut().enumerate() {
                    if let Some(head) = unsafe { sight.head(v, n, live) } {
                        *to = fraction(at(head));
                    }
                }
            }
        }
        let grains = core::array::from_fn(|i| {
            let (n, places, level) = unsafe { sight.grain(i / GRAINS, i % GRAINS) }?;
            let [at, start, end] = places.map(|x| x * share(n));
            Some(Grain { layer: n as u8, at, start, end, level })
        });
        Self { layers, grains, blink }
    }
}

/// The band over the sounds.
pub enum Band<'a> {
    /// Nobody turns: a line on the left and one on the right, twice.
    Still([[&'a [u8]; 2]; 2]),
    /// A name and its value, black on white.
    Said(&'a [u8], &'a [u8]),
}
/// As tall as this.
const BAND: i32 = 16;

/// `shapes` as `column` makes them.
/// `loading` is a line on the file on its way, or nothing.
pub fn draw(dots: &mut Dots, picture: &Picture, shapes: &[Shape; LAYERS], band: &Band, loading: &[u8]) {
    let mut paper = Paper(dots);
    paper.0.fill(0);
    match band {
        Band::Still(lines) => {
            for (y, [left, right]) in [1, 9].into_iter().zip(lines) {
                paper.text(1, y, left, Size::Small, Ink::White);
                paper.text(WIDTH as i32 - 1 - Size::Small.width(right), y, right, Size::Small, Ink::White);
            }
        }
        Band::Said(name, value) => paper.said(name, value),
    }
    let top = BAND + 1;
    let count = picture.layers.iter().filter(|l| l.state != State::Empty).count() as i32;
    if count == 0 {
        let lines: [(i32, &[u8]); 2] = if loading.is_empty() {
            [(30, b"NESSUN SUONO"), (44, b"SUB MIX: ENCODER 1-4")]
        } else {
            [(36, loading), (44, b"")]
        };
        for (y, line) in lines {
            paper.text((WIDTH as i32 - Size::Small.width(line)) / 2, y, line, Size::Small, Ink::White);
        }
        return;
    }
    // As tall as they fit, a line apart.
    let height = (HEIGHT as i32 - top + 1) / count - 1;
    let mut y = top;
    for (n, (layer, shape)) in picture.layers.iter().zip(shapes).enumerate() {
        if layer.state != State::Empty {
            paper.layer(y, height, n, layer, shape, picture);
            y += height + 1;
        }
    }
}

/// Column `c` of a sound of `frames`; `at` reads one of them. It looks at five
/// hundred of them at most.
pub fn column(c: usize, frames: usize, at: impl Fn(usize) -> i16) -> [i16; 2] {
    let from = c * frames / COLUMNS;
    let to = ((c + 1) * frames / COLUMNS).max(from + 1);
    let step = ((to - from) / 500).max(1);
    let (mut low, mut high) = (i16::MAX, i16::MIN);
    let mut i = from;
    while i < to {
        let x = at(i);
        low = low.min(x);
        high = high.max(x);
        i += step;
    }
    [low, high]
}

fn fraction(x: f32) -> f32 {
    let f = x - x as i32 as f32;
    if f < 0.0 { f + 1.0 } else { f }
}

/// The column of a place.
fn place(x: f32) -> i32 {
    ((fraction(x) * COLUMNS as f32) as i32).min(COLUMNS as i32 - 1)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ink {
    White,
    Black,
    /// The other way round.
    Flip,
}

/// Letters of 5 x 7 dots; twice as high; twice as high and bold.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Size {
    Small,
    Tall,
    Big,
}

impl Size {
    fn high(self) -> i32 {
        if self == Size::Small { 1 } else { 2 }
    }

    /// How wide a letter's column is, and where it starts: the upright strokes
    /// of a big one, columns 0, 2 and 4, take two dots.
    fn column(self, n: i32) -> (i32, i32) {
        if self == Size::Big { (2 - (n & 1), n + (n + 1) / 2) } else { (1, n) }
    }

    fn pitch(self) -> i32 {
        if self == Size::Big { 9 } else { 6 }
    }

    fn width(self, text: &[u8]) -> i32 {
        (text.len() as i32 * self.pitch() - 1).max(0)
    }
}

struct Paper<'a>(&'a mut Dots);

impl Paper<'_> {
    fn dot(&mut self, x: i32, y: i32, ink: Ink) {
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

    fn lit(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && self.0.get((y as usize >> 3) * WIDTH + x as usize).is_some_and(|byte| byte >> (y & 7) & 1 != 0)
    }

    fn line(&mut self, x: i32, from: i32, to: i32, ink: Ink) {
        for y in from..=to {
            self.dot(x, y, ink);
        }
    }

    fn text(&mut self, mut x: i32, y: i32, text: &[u8], size: Size, ink: Ink) {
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

    /// A white band: the name on the left, in two lines if it is long, the value
    /// on the right as big as it fits.
    fn said(&mut self, name: &[u8], value: &[u8]) {
        for x in 0..WIDTH as i32 {
            self.line(x, 0, BAND - 1, Ink::White);
        }
        let space = name.iter().rposition(|&c| c == b' ');
        let first = space.and_then(|at| name.get(..at)).unwrap_or(b"");
        let last = space.and_then(|at| name.get(at + 1..)).unwrap_or(name);
        let two = if space.is_some() { [first, last] } else { [name, b""] };
        // A name far too long leaves its last word.
        let ways = [
            ([name, b""], Size::Big),
            (two, Size::Big),
            ([name, b""], Size::Tall),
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

    fn layer(&mut self, top: i32, height: i32, n: usize, layer: &Layer, shape: &Shape, picture: &Picture) {
        self.text(0, top, &[b'1' + n as u8], Size::Small, Ink::White);
        self.lamp(top + 8, layer.state, picture.blink);
        // The last line is the area's.
        let bottom = top + height - 2;
        let half = (height - 2) / 2;
        let middle = top + half;
        // As tall as it goes; under -40 dB it stays small.
        let most = shape.iter().flatten().fold(300, |m, x| i32::from(*x).abs().max(m));
        let first = place(layer.from);
        for (c, [low, high]) in shape.iter().enumerate() {
            let x = LEFT + c as i32;
            let up = middle - (i32::from(*high) * half + most / 2).div_euclid(most);
            let down = middle - (i32::from(*low) * half + most / 2).div_euclid(most);
            let from = fraction((c as f32 + 0.5) / COLUMNS as f32 - layer.from);
            let inside = layer.length >= 1.0 || from < layer.length || c as i32 == first;
            if inside && !(layer.muted && x & 1 == 0) {
                self.dot(x, top + height - 1, Ink::White);
            }
            // Grey is every other dot, and one in four if the layer is off.
            for y in up..=down {
                if (inside && !layer.muted) || (if layer.muted { x & y & 1 == 1 } else { (x + y) & 1 == 0 }) {
                    self.dot(x, y, Ink::White);
                }
            }
        }
        if matches!(layer.state, State::Live | State::Taking) {
            let x = LEFT + place(layer.write);
            self.line(x, top, bottom, Ink::White);
            self.line(x + 1, top, bottom, Ink::White);
        }
        if layer.muted {
            return;
        }
        for head in layer.heads.iter().filter(|h| **h >= 0.0) {
            let x = LEFT + place(*head);
            for y in (top..=bottom).filter(|y| y & 3 != 3) {
                self.across(x, y);
            }
        }
        for (i, grain) in picture.grains.iter().enumerate() {
            if let Some(grain) = grain.filter(|g| usize::from(g.layer) == n) {
                self.grain(top, bottom, i as i32, &grain);
            }
        }
    }

    /// A dot to be seen on anything: black on white, white on black and grey.
    fn across(&mut self, x: i32, y: i32) {
        let white = self.lit(x, y) && self.lit(x + 1, y);
        self.dot(x, y, if white { Ink::Black } else { Ink::White });
    }

    /// A spot, and where there is room its whole way too.
    fn grain(&mut self, top: i32, bottom: i32, i: i32, grain: &Grain) {
        let room = bottom - top + 1;
        let tall = room >= 18;
        let y = top + 1 + i * 7 % (room - 3).max(1);
        let at = LEFT + place(grain.at);
        if tall {
            let (a, b) = if grain.start < grain.end { (grain.start, grain.end) } else { (grain.end, grain.start) };
            let columns = (((b - a) * COLUMNS as f32) as i32).min(COLUMNS as i32 - 1);
            for c in 0..=columns {
                self.across(LEFT + (place(a) + c) % COLUMNS as i32, y);
            }
        }
        // White with a black edge.
        let loud = i32::from(tall && grain.level > 0.4);
        for x in at - 1..at + 3 {
            self.line(x, y - 1 - loud, y + 2, Ink::Black);
        }
        for x in at..at + 2 {
            self.line(x, y - loud, y + 1, Ink::White);
        }
    }

    /// Under the number: a dot for a live sound, two bars if it stands still.
    fn lamp(&mut self, y: i32, state: State, blink: bool) {
        for x in 0..3 {
            for down in 0..3 {
                let lit = match state {
                    State::Live => x == 1 || down == 1,
                    State::Taking => blink,
                    State::Frozen => x != 1,
                    _ => false,
                };
                if lit {
                    self.dot(1 + x, y + down, Ink::White);
                }
            }
        }
    }
}

/// The letters of `FONT`, in its order.
const LETTERS: &[u8; 54] = b" !#%&'()*+,-./0123456789:ABCDEFGHIJKLMNOPQRSTUVWXYZ[]_";
/// Five columns a letter, the top dot in bit 0.
#[rustfmt::skip]
static FONT: [[u8; 5]; 54] = [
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
];
