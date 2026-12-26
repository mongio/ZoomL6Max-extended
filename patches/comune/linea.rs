//! Building blocks shared by the effects (L6max Extended 1.33): delay lines
//! worked on sixteen samples at a time.
//!
//! The mixer's processor spends its time on two things: instructions, and
//! waiting for the slow memory where the lines are. Here every line is read
//! and written in runs of neighbours, and the arithmetic over them is written
//! by hand for the Cortex-M7, eight samples a pass. The same functions in
//! plain Rust, which say what each one does, are what runs on the computer.
//!
//! A length may move while it is read (a knob, an LFO): it goes straight from
//! one chunk's end to the next, so there is no slower way for that.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

/// Samples worked on at once: shorter than every length read here, and what
/// every line's size can be divided by.
pub const CHUNK: usize = 16;
pub type Chunk = [f32; CHUNK];

/// One step of a control towards `target`, once a chunk. It gets there: `f32`
/// has no room for the last steps, and the value would stand still just short
/// of it for ever.
#[inline(always)]
pub fn glide(current: f32, target: f32, k: f32) -> f32 {
    let way = target - current;
    let next = current + way * k;
    if next == current || way < 1.0e-6 && way > -1.0e-6 { target } else { next }
}

/// What a one-sample coefficient `k` is over a chunk.
pub const fn over_chunk(k: f32) -> f32 {
    let mut left = 1.0 - k;
    let mut n = CHUNK;
    while n > 1 {
        left *= left;
        n /= 2;
    }
    1.0 - left
}

/// A length a line is read at, taken apart once and used until it changes.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct At {
    whole: usize,
    frac: f32,
}

impl At {
    /// `CHUNK` samples at least; it must be shorter than the line.
    #[inline(always)]
    pub fn new(d: f32) -> At {
        let d = if d > CHUNK as f32 { d } else { CHUNK as f32 };
        let whole = d as usize;
        At { whole, frac: d - whole as f32 }
    }
}

/// A delay line, `N` a power of two. All zeros is an empty one.
#[repr(C, align(32))]
pub struct Line<const N: usize> {
    buf: [f32; N],
    /// The first ones again, so that a run may go past the end.
    again: Chunk,
    /// Always a multiple of `CHUNK`.
    w: usize,
}

impl<const N: usize> Line<N> {
    const MASK: usize = N - 1;

    /// Where the run starts that ends `d` samples before the next one to be
    /// written, `CHUNK` long (and the length of `again` more).
    #[inline(always)]
    fn run(&self, back: usize) -> *const f32 {
        let at = self.w.wrapping_sub(back) & Self::MASK;
        // Inside: `at` < N, and N + CHUNK samples follow each other.
        unsafe { self.buf.as_ptr().add(at) }
    }
    /// The next `CHUNK` places, now taken.
    #[inline(always)]
    fn next(&mut self) -> (*mut f32, bool) {
        let w = self.w & Self::MASK & !(CHUNK - 1);
        self.w = w + CHUNK;
        (unsafe { self.buf.as_mut_ptr().add(w) }, w == 0)
    }
    #[inline(always)]
    fn repeat(&mut self) {
        for (again, x) in self.again.iter_mut().zip(&self.buf) {
            *again = *x;
        }
    }
    #[inline(always)]
    pub fn write(&mut self, x: &Chunk) {
        let (to, first) = self.next();
        unsafe { copy(x, to) };
        if first {
            self.repeat();
        }
    }
    /// The chunk to come, as far back as `at` says.
    #[inline(always)]
    pub fn read(&self, at: At, out: &mut Chunk) {
        unsafe { between(self.run(at.whole + 1), at.frac, out) }
    }
    /// `read` for the chunk just written.
    #[inline(always)]
    pub fn read_written(&self, at: At, out: &mut Chunk) {
        unsafe { between(self.run(at.whole + CHUNK), at.frac, out) }
    }
    /// `read` while the length goes from `from` to `to`; `written` = for the
    /// chunk just written.
    #[inline(always)]
    pub fn read_moving(&self, from: f32, to: f32, written: bool, out: &mut Chunk) {
        let (start, step, whole) = places_of(from, to);
        let back = if written { whole + CHUNK } else { whole + 1 };
        let base = self.w.wrapping_sub(back) & Self::MASK;
        // `N + CHUNK` samples follow each other from the first one.
        if inside(start, step, base, N + CHUNK) {
            unsafe { floats(self.buf.as_ptr().add(base), start, step, out) };
            return;
        }
        let mut place = start;
        for out in out {
            let at = base.wrapping_add((place >> 16) as usize) & Self::MASK;
            let (a, b) = unsafe { (*self.buf.as_ptr().add(at), *self.buf.as_ptr().add(at + 1)) };
            *out = a + (b - a) * ((place & 0xffff) as f32 * (1.0 / 65536.0));
            place += step;
        }
    }
    /// The allpass around this line, over a chunk in place.
    #[inline(always)]
    pub fn allpass(&mut self, x: &mut Chunk, at: At, g: f32) {
        let from = self.run(at.whole + 1);
        let (to, first) = self.next();
        unsafe { allpass(from, at.frac, g, to, x) };
        if first {
            self.repeat();
        }
    }
    /// The same with what was read in `delayed` (a length that moves).
    #[inline(always)]
    pub fn allpass_with(&mut self, x: &mut Chunk, delayed: &Chunk, g: f32) {
        let (to, first) = self.next();
        unsafe { diffuse(delayed.as_ptr(), g, to, x) };
        if first {
            self.repeat();
        }
    }
    /// The same at a whole number of samples.
    #[inline(always)]
    pub fn diffuse(&mut self, x: &mut Chunk, d: usize, g: f32) {
        let from = self.run(d);
        let (to, first) = self.next();
        unsafe { diffuse(from, g, to, x) };
        if first {
            self.repeat();
        }
    }
    /// The chunk just written as it was `d` samples before.
    #[inline(always)]
    pub fn tap(&self, d: usize) -> *const f32 {
        self.run(d + CHUNK - 1)
    }
}

/// The places read by a chunk whose length goes from `from` to `to`, counted in
/// 65536ths of a sample from `whole` samples before the one before its first:
/// the first place, the step, `whole`.
#[inline(always)]
fn places_of(from: f32, to: f32) -> (i32, i32, usize) {
    let whole = from as i32;
    let delta = ((to - from) * (65536.0 / CHUNK as f32)) as i32;
    (65536 - ((from - whole as f32) * 65536.0) as i32 - delta, 65536 - delta, whole as usize)
}

/// Whether all of them, and their neighbours, are among `size` samples when
/// counted from `base`.
#[inline(always)]
fn inside(start: i32, step: i32, base: usize, size: usize) -> bool {
    let last = start + (CHUNK as i32 - 1) * step;
    let (low, high) = if last < start { (last, start) } else { (start, last) };
    base as i32 + (low >> 16) >= 0 && base as i32 + (high >> 16) + 1 < size as i32
}

/// A tape: a long delay line of 16-bit samples, any multiple of `CHUNK` long.
/// `write` is where the next chunk goes.
pub mod tape {
    use super::{CHUNK, Chunk};

    /// The chunk to come, while the length goes from `from` to `to` samples.
    #[inline(always)]
    pub fn read(ring: &[i16], write: usize, from: f32, to: f32, out: &mut Chunk) {
        let (start, step, whole) = super::places_of(from, to);
        let back = whole + 1;
        let base = if write >= back { write - back } else { write + ring.len() - back };
        if super::inside(start, step, base, ring.len()) {
            unsafe { super::places(ring.as_ptr().add(base), start, step, out) };
        } else {
            across(ring, base as i32, start, step, out);
        }
    }

    /// Over the end of the ring, seldom.
    #[inline(never)]
    fn across(ring: &[i16], base: i32, start: i32, step: i32, out: &mut Chunk) {
        let size = ring.len() as i32;
        let mut place = start;
        for out in out {
            let mut pair = [0i16; 2];
            for (n, x) in pair.iter_mut().enumerate() {
                let mut at = base + (place >> 16) + n as i32;
                if at < 0 {
                    at += size;
                } else if at >= size {
                    at -= size;
                }
                *x = ring.get(at as usize).copied().unwrap_or(0);
            }
            let part = (place & 0xffff) >> 2;
            *out = (i32::from(pair[0]) * (16384 - part) + i32::from(pair[1]) * part) as f32 * (1.0 / 536_870_912.0);
            place += step;
        }
    }

    /// Store a chunk, full scale at +-1, at `write`; gives the next place.
    #[inline(always)]
    pub fn write(ring: &mut [i16], write: usize, x: &Chunk) -> usize {
        if let Some(to) = ring.get_mut(write..write + CHUNK) {
            unsafe { super::store(x, to.as_mut_ptr()) };
        }
        if write + CHUNK >= ring.len() { 0 } else { write + CHUNK }
    }
}

#[allow(unused_imports)] // Each package uses its own.
pub use kernels::{darken, feed, peak, scale, soften, sum, thin, wear};
use kernels::{allpass, between, copy, diffuse, floats, mix, places, store};

/// `a` and `b` into `out`, each at its gain, which goes from the first value to
/// the second. `more` = on top of what is there.
#[inline(always)]
pub fn blend(out: &mut Chunk, more: bool, a: &Chunk, gain_a: [f32; 2], b: &Chunk, gain_b: [f32; 2]) {
    if gain_a[0] == gain_a[1] && gain_b[0] == gain_b[1] {
        mix(out, more, a, gain_a[1], b, gain_b[1]);
    } else {
        blend_moving(out, more, a, gain_a, b, gain_b);
    }
}

#[inline(never)]
fn blend_moving(out: &mut Chunk, more: bool, a: &Chunk, gain_a: [f32; 2], b: &Chunk, gain_b: [f32; 2]) {
    const STEP: f32 = 1.0 / CHUNK as f32;
    let (step_a, step_b) = ((gain_a[1] - gain_a[0]) * STEP, (gain_b[1] - gain_b[0]) * STEP);
    let (mut now_a, mut now_b) = (gain_a[0], gain_b[0]);
    for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
        now_a += step_a;
        now_b += step_b;
        let here = if more { *out } else { 0.0 };
        *out = here + *a * now_a + *b * now_b;
    }
}

/// The high pass of `wear`, a sample.
const RUMBLE: f32 = 1.0 - 0.9948;

/// What the loops do, for the computer.
#[cfg(not(target_arch = "arm"))]
mod kernels {
    use super::{CHUNK, Chunk};

    pub unsafe fn copy(x: &Chunk, to: *mut f32) {
        unsafe { to.cast::<Chunk>().write(*x) }
    }
    /// `from` holds `CHUNK + 1` samples: each one and `frac` of the one before.
    pub unsafe fn between(from: *const f32, frac: f32, out: &mut Chunk) {
        for (n, out) in out.iter_mut().enumerate() {
            let (b, a) = unsafe { (*from.add(n), *from.add(n + 1)) };
            *out = a + (b - a) * frac;
        }
    }
    pub unsafe fn allpass(from: *const f32, frac: f32, g: f32, to: *mut f32, x: &mut Chunk) {
        let mut delayed = [0.0; CHUNK];
        unsafe {
            between(from, frac, &mut delayed);
            diffuse(delayed.as_ptr(), g, to, x);
        }
    }
    pub unsafe fn diffuse(from: *const f32, g: f32, to: *mut f32, x: &mut Chunk) {
        for (n, x) in x.iter_mut().enumerate() {
            unsafe {
                let delayed = *from.add(n);
                let v = *x - g * delayed;
                *to.add(n) = v;
                *x = delayed + g * v;
            }
        }
    }
    /// `x + gain * t` into `t`.
    pub fn feed(t: &mut Chunk, x: &Chunk, gain: f32) {
        for (t, x) in t.iter_mut().zip(x) {
            *t = *x + gain * *t;
        }
    }
    /// `x` times `gain`.
    pub fn scale(x: &mut Chunk, gain: f32) {
        for x in x {
            *x *= gain;
        }
    }
    pub fn mix(out: &mut Chunk, more: bool, a: &Chunk, gain_a: f32, b: &Chunk, gain_b: f32) {
        for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
            let here = if more { *out } else { 0.0 };
            *out = here + *a * gain_a + *b * gain_b;
        }
    }
    /// The seven taps of a plate: + + - + - - -.
    pub unsafe fn sum(taps: &[*const f32; 7], out: &mut Chunk) {
        for (n, out) in out.iter_mut().enumerate() {
            let x = |k: usize| unsafe { *taps[k].add(n) };
            *out = x(0) + x(1) - x(2) + x(3) - x(4) - x(5) - x(6);
        }
    }
    /// `x` times `gain` through a cubic that is flat from +-1.5 on, times `after`.
    pub fn soften(x: &mut Chunk, gain: f32, after: f32) {
        for x in x {
            let y = (*x * gain).max(-1.5).min(1.5);
            *x = (y - y * (y * y * (4.0 / 27.0))) * after;
        }
    }
    /// The tape at `start`, `start + step`... in 65536ths of a sample.
    pub unsafe fn places(tape: *const i16, start: i32, step: i32, out: &mut Chunk) {
        let mut place = start;
        for out in out {
            let part = (place & 0xffff) >> 2;
            let at = unsafe { tape.offset((place >> 16) as isize) };
            let (a, b) = unsafe { (i32::from(*at), i32::from(*at.add(1))) };
            *out = (a * (16384 - part) + b * part) as f32 * (1.0 / 536_870_912.0);
            place += step;
        }
    }
    /// `places` for a line of `f32`.
    pub unsafe fn floats(line: *const f32, start: i32, step: i32, out: &mut Chunk) {
        let mut place = start;
        for out in out {
            let at = unsafe { line.offset((place >> 16) as isize) };
            let (a, b) = unsafe { (*at, *at.add(1)) };
            *out = a + (b - a) * ((place & 0xffff) as f32 * (1.0 / 65536.0));
            place += step;
        }
    }
    /// A one-pole low pass on each side.
    pub fn darken(left: &mut Chunk, right: &mut Chunk, held: &mut [f32; 2], k: f32) {
        for (x, held) in [left, right].into_iter().zip(held) {
            for x in x {
                *held += k * (*x - *held);
                *x = *held;
            }
        }
    }
    /// The same taken away: a high pass.
    pub fn thin(left: &mut Chunk, right: &mut Chunk, held: &mut [f32; 2], k: f32) {
        for (x, held) in [left, right].into_iter().zip(held) {
            for x in x {
                *held += k * (*x - *held);
                *x -= *held;
            }
        }
    }
    /// What a round on the tape does: `tone`, a low pass, then a high pass at
    /// about 40 Hz that keeps the low end from piling up.
    pub fn wear(left: &mut Chunk, right: &mut Chunk, tone: &mut [f32; 2], low: &mut [f32; 2], k: f32) {
        for ((x, tone), low) in [left, right].into_iter().zip(tone).zip(low) {
            for x in x {
                *tone += k * (*x - *tone);
                *x = *tone - *low;
                *low += super::RUMBLE * *x;
            }
        }
    }
    pub fn peak(x: &Chunk) -> f32 {
        x.iter().fold(0.0, |most, x| most.max(x.abs()))
    }
    pub unsafe fn store(x: &Chunk, to: *mut i16) {
        for (n, x) in x.iter().enumerate() {
            unsafe { *to.add(n) = (x * 32768.0).round() as i16 };
        }
    }
}

/// The same for the Cortex-M7. Eight samples a pass, so that no operation
/// waits for the one before it.
#[cfg(target_arch = "arm")]
mod kernels {
    use super::Chunk;
    use core::arch::asm;

    /// The same operation on rows of registers.
    macro_rules! row {
        ($op:literal: $($($r:literal)+),+) => {
            concat!($($op, row!(@ $($r)+)),+)
        };
        (@ $a:literal $b:literal) => { concat!(" s", $a, ", s", $b, "\n") };
        (@ $a:literal $b:literal $c:literal) => { concat!(" s", $a, ", s", $b, ", s", $c, "\n") };
    }
    macro_rules! kernel {
        ([$($line:expr),+ $(,)?] $($operands:tt)*) => {
            asm!($($line),+, $($operands)*
                out("s2") _, out("s3") _, out("s4") _, out("s5") _, out("s6") _, out("s7") _,
                out("s8") _, out("s9") _, out("s10") _, out("s11") _, out("s12") _, out("s13") _,
                out("s14") _, out("s15") _, out("s16") _, out("s17") _, out("s18") _, out("s19") _,
                out("s20") _, out("s21") _, out("s22") _, out("s23") _, out("s24") _, out("s25") _,
                out("s26") _, out("s27") _, options(nostack))
        };
    }

    #[inline(always)]
    pub unsafe fn copy(x: &Chunk, to: *mut f32) {
        unsafe {
            asm!("vldmia {x}, {{s0-s15}}", "vstmia {to}, {{s0-s15}}", x = in(reg) x.as_ptr(), to = in(reg) to,
                out("s0") _, out("s1") _, out("s2") _, out("s3") _, out("s4") _, out("s5") _,
                out("s6") _, out("s7") _, out("s8") _, out("s9") _, out("s10") _, out("s11") _,
                out("s12") _, out("s13") _, out("s14") _, out("s15") _, options(nostack))
        }
    }

    pub unsafe fn between(from: *const f32, frac: f32, out: &mut Chunk) {
        unsafe {
            kernel!([
                "pld [{from}, #96]",
                "vldmia {from}!, {{s3}}",
                "2:",
                "vldmia {from}!, {{s4-s11}}",
                row!("vsub.f32": 20 3 4, 21 4 5, 22 5 6, 23 6 7, 24 7 8, 25 8 9, 26 9 10, 27 10 11),
                "vmov.f32 s3, s11",
                row!("vmla.f32": 4 20 0, 5 21 0, 6 22 0, 7 23 0, 8 24 0, 9 25 0, 10 26 0, 11 27 0),
                "subs {n}, {n}, #1",
                "vstmia {out}!, {{s4-s11}}",
                "bne 2b"]
                from = inout(reg) from => _, out = inout(reg) out.as_mut_ptr() => _, n = inout(reg) 2 => _,
                in("s0") frac,)
        }
    }

    pub unsafe fn allpass(from: *const f32, frac: f32, g: f32, to: *mut f32, x: &mut Chunk) {
        unsafe {
            kernel!([
                "pld [{from}, #96]",
                "vldmia {from}!, {{s3}}",
                "2:",
                "vldmia {from}!, {{s4-s11}}",
                row!("vsub.f32": 20 3 4, 21 4 5, 22 5 6, 23 6 7, 24 7 8, 25 8 9, 26 9 10, 27 10 11),
                "vldmia {x}, {{s12-s19}}",
                "vmov.f32 s3, s11",
                row!("vmla.f32": 4 20 0, 5 21 0, 6 22 0, 7 23 0, 8 24 0, 9 25 0, 10 26 0, 11 27 0),
                row!("vmls.f32": 12 4 1, 13 5 1, 14 6 1, 15 7 1, 16 8 1, 17 9 1, 18 10 1, 19 11 1),
                "subs {n}, {n}, #1",
                "vstmia {to}!, {{s12-s19}}",
                row!("vmla.f32": 4 12 1, 5 13 1, 6 14 1, 7 15 1, 8 16 1, 9 17 1, 10 18 1, 11 19 1),
                "vstmia {x}!, {{s4-s11}}",
                "bne 2b"]
                from = inout(reg) from => _, to = inout(reg) to => _, x = inout(reg) x.as_mut_ptr() => _,
                n = inout(reg) 2 => _, in("s0") frac, in("s1") g,)
        }
    }

    pub unsafe fn diffuse(from: *const f32, g: f32, to: *mut f32, x: &mut Chunk) {
        unsafe {
            kernel!([
                "pld [{from}, #96]",
                "2:",
                "vldmia {from}!, {{s4-s11}}",
                "vldmia {x}, {{s12-s19}}",
                row!("vmls.f32": 12 4 1, 13 5 1, 14 6 1, 15 7 1, 16 8 1, 17 9 1, 18 10 1, 19 11 1),
                "subs {n}, {n}, #1",
                "vstmia {to}!, {{s12-s19}}",
                row!("vmla.f32": 4 12 1, 5 13 1, 6 14 1, 7 15 1, 8 16 1, 9 17 1, 10 18 1, 11 19 1),
                "vstmia {x}!, {{s4-s11}}",
                "bne 2b"]
                from = inout(reg) from => _, to = inout(reg) to => _, x = inout(reg) x.as_mut_ptr() => _,
                n = inout(reg) 2 => _, in("s1") g,)
        }
    }

    #[inline(always)]
    pub fn feed(t: &mut Chunk, x: &Chunk, gain: f32) {
        unsafe {
            kernel!([
                "2:",
                "vldmia {t}, {{s4-s11}}",
                "vldmia {x}!, {{s12-s19}}",
                "subs {n}, {n}, #1",
                row!("vmla.f32": 12 4 1, 13 5 1, 14 6 1, 15 7 1, 16 8 1, 17 9 1, 18 10 1, 19 11 1),
                "vstmia {t}!, {{s12-s19}}",
                "bne 2b"]
                t = inout(reg) t.as_mut_ptr() => _, x = inout(reg) x.as_ptr() => _, n = inout(reg) 2 => _,
                in("s1") gain,)
        }
    }

    #[inline(always)]
    pub fn scale(x: &mut Chunk, gain: f32) {
        unsafe {
            kernel!([
                "2:",
                "vldmia {x}, {{s4-s11}}",
                row!("vmul.f32": 4 4 1, 5 5 1, 6 6 1, 7 7 1, 8 8 1, 9 9 1, 10 10 1, 11 11 1),
                "subs {n}, {n}, #1",
                "vstmia {x}!, {{s4-s11}}",
                "bne 2b"]
                x = inout(reg) x.as_mut_ptr() => _, n = inout(reg) 2 => _, in("s1") gain,)
        }
    }

    pub fn mix(out: &mut Chunk, more: bool, a: &Chunk, gain_a: f32, b: &Chunk, gain_b: f32) {
        unsafe {
            kernel!([
                "2:",
                "vldmia {a}!, {{s4-s11}}",
                "vldmia {b}!, {{s12-s19}}",
                row!("vmul.f32": 4 4 0, 5 5 0, 6 6 0, 7 7 0, 8 8 0, 9 9 0, 10 10 0, 11 11 0),
                "cmp {more}, #0",
                "beq 3f",
                "vldmia {out}, {{s20-s27}}",
                row!("vadd.f32": 4 4 20, 5 5 21, 6 6 22, 7 7 23, 8 8 24, 9 9 25, 10 10 26, 11 11 27),
                "3:",
                row!("vmla.f32": 4 12 1, 5 13 1, 6 14 1, 7 15 1, 8 16 1, 9 17 1, 10 18 1, 11 19 1),
                "subs {n}, {n}, #1",
                "vstmia {out}!, {{s4-s11}}",
                "bne 2b"]
                out = inout(reg) out.as_mut_ptr() => _, a = inout(reg) a.as_ptr() => _, b = inout(reg) b.as_ptr() => _,
                more = in(reg) more as u32, n = inout(reg) 2 => _, in("s0") gain_a, in("s1") gain_b,)
        }
    }

    macro_rules! tap {
        ($op:literal) => {
            concat!("ldr {p}, [{taps}], #4\nvldmia {p}, {{s16-s31}}\n",
                row!($op: 0 0 16, 1 1 17, 2 2 18, 3 3 19, 4 4 20, 5 5 21, 6 6 22, 7 7 23,
                    8 8 24, 9 9 25, 10 10 26, 11 11 27, 12 12 28, 13 13 29, 14 14 30, 15 15 31))
        };
    }
    pub unsafe fn sum(taps: &[*const f32; 7], out: &mut Chunk) {
        unsafe {
            kernel!([
                "ldr {p}, [{taps}], #4",
                "vldmia {p}, {{s0-s15}}",
                tap!("vadd.f32"), tap!("vsub.f32"), tap!("vadd.f32"),
                tap!("vsub.f32"), tap!("vsub.f32"), tap!("vsub.f32"),
                "vstmia {out}, {{s0-s15}}"]
                taps = inout(reg) taps.as_ptr() => _, p = out(reg) _, out = in(reg) out.as_mut_ptr(),
                out("s0") _, out("s1") _, out("s28") _, out("s29") _, out("s30") _, out("s31") _,)
        }
    }

    pub fn soften(x: &mut Chunk, gain: f32, after: f32) {
        unsafe {
            kernel!([
                "2:",
                "vldmia {x}, {{s4-s11}}",
                row!("vmul.f32": 4 4 0, 5 5 0, 6 6 0, 7 7 0, 8 8 0, 9 9 0, 10 10 0, 11 11 0),
                row!("vmaxnm.f32": 4 4 28, 5 5 28, 6 6 28, 7 7 28, 8 8 28, 9 9 28, 10 10 28, 11 11 28),
                row!("vminnm.f32": 4 4 29, 5 5 29, 6 6 29, 7 7 29, 8 8 29, 9 9 29, 10 10 29, 11 11 29),
                row!("vmul.f32": 12 4 4, 13 5 5, 14 6 6, 15 7 7, 16 8 8, 17 9 9, 18 10 10, 19 11 11),
                row!("vmul.f32": 12 12 30, 13 13 30, 14 14 30, 15 15 30, 16 16 30, 17 17 30, 18 18 30, 19 19 30),
                row!("vmls.f32": 4 4 12, 5 5 13, 6 6 14, 7 7 15, 8 8 16, 9 9 17, 10 10 18, 11 11 19),
                row!("vmul.f32": 4 4 1, 5 5 1, 6 6 1, 7 7 1, 8 8 1, 9 9 1, 10 10 1, 11 11 1),
                "subs {n}, {n}, #1",
                "vstmia {x}!, {{s4-s11}}",
                "bne 2b"]
                x = inout(reg) x.as_mut_ptr() => _, n = inout(reg) 2 => _, in("s0") gain, in("s1") after,
                in("s28") -1.5f32, in("s29") 1.5f32, in("s30") 4.0f32 / 27.0,)
        }
    }

    pub unsafe fn places(tape: *const i16, start: i32, step: i32, out: &mut Chunk) {
        unsafe {
            asm!(
                "asr {a}, {place}, #16",
                "pld [{tape}, #64]",
                "2:",
                "ubfx {b}, {place}, #2, #14",
                "add {place}, {place}, {step}",
                "ldr {a}, [{tape}, {a}, lsl #1]",
                "asr {c}, {place}, #16",
                "rsb {b}, {b}, {b}, lsl #16",
                "ubfx {d}, {place}, #2, #14",
                "add {b}, {b}, #16384",
                "ldr {c}, [{tape}, {c}, lsl #1]",
                "smuad {a}, {a}, {b}",
                "rsb {d}, {d}, {d}, lsl #16",
                "add {place}, {place}, {step}",
                "add {d}, {d}, #16384",
                "subs {n}, {n}, #1",
                "smuad {c}, {c}, {d}",
                "vmov s0, s1, {a}, {c}",
                "asr {a}, {place}, #16",
                "vcvt.f32.s32 s0, s0, #29",
                "vcvt.f32.s32 s1, s1, #29",
                "vstmia {out}!, {{s0-s1}}",
                "bne 2b",
                a = out(reg) _, b = out(reg) _, c = out(reg) _, d = out(reg) _,
                place = inout(reg) start => _, step = in(reg) step, tape = in(reg) tape,
                out = inout(reg) out.as_mut_ptr() => _, n = inout(reg) 8 => _,
                out("s0") _, out("s1") _, options(nostack))
        }
    }

    pub unsafe fn floats(line: *const f32, start: i32, step: i32, out: &mut Chunk) {
        unsafe {
            asm!(
                "asr {a}, {place}, #16",
                "pld [{line}, #64]",
                "2:",
                "uxth {b}, {place}",
                "add {place}, {place}, {step}",
                "add {a}, {line}, {a}, lsl #2",
                "asr {c}, {place}, #16",
                "vldmia {a}, {{s2-s3}}",
                "uxth {d}, {place}",
                "add {c}, {line}, {c}, lsl #2",
                "vmov s0, s1, {b}, {d}",
                "vldmia {c}, {{s4-s5}}",
                "vcvt.f32.u32 s0, s0, #16",
                "vcvt.f32.u32 s1, s1, #16",
                "vsub.f32 s3, s3, s2",
                "vsub.f32 s5, s5, s4",
                "add {place}, {place}, {step}",
                "vmla.f32 s2, s3, s0",
                "vmla.f32 s4, s5, s1",
                "asr {a}, {place}, #16",
                "subs {n}, {n}, #1",
                "vstr s2, [{out}]",
                "vstr s4, [{out}, #4]",
                "add {out}, {out}, #8",
                "bne 2b",
                a = out(reg) _, b = out(reg) _, c = out(reg) _, d = out(reg) _,
                place = inout(reg) start => _, step = in(reg) step, line = in(reg) line,
                out = inout(reg) out.as_mut_ptr() => _, n = inout(reg) 8 => _,
                out("s0") _, out("s1") _, out("s2") _, out("s3") _, out("s4") _, out("s5") _, options(nostack))
        }
    }

    pub fn darken(left: &mut Chunk, right: &mut Chunk, held: &mut [f32; 2], k: f32) {
        unsafe {
            kernel!([
                "vldmia {held}, {{s2-s3}}",
                "2:",
                "vldmia {left}, {{s4-s7}}",
                "vldmia {right}, {{s8-s11}}",
                "vsub.f32 s12, s4, s2", "vsub.f32 s13, s8, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vmov.f32 s4, s2", "vmov.f32 s8, s3",
                "vsub.f32 s12, s5, s2", "vsub.f32 s13, s9, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vmov.f32 s5, s2", "vmov.f32 s9, s3",
                "vsub.f32 s12, s6, s2", "vsub.f32 s13, s10, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vmov.f32 s6, s2", "vmov.f32 s10, s3",
                "vsub.f32 s12, s7, s2", "vsub.f32 s13, s11, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vmov.f32 s7, s2", "vmov.f32 s11, s3",
                "subs {n}, {n}, #1",
                "vstmia {left}!, {{s4-s7}}",
                "vstmia {right}!, {{s8-s11}}",
                "bne 2b",
                "vstmia {held}, {{s2-s3}}"]
                left = inout(reg) left.as_mut_ptr() => _, right = inout(reg) right.as_mut_ptr() => _,
                held = in(reg) held.as_mut_ptr(), n = inout(reg) 4 => _, in("s1") k,)
        }
    }

    pub fn thin(left: &mut Chunk, right: &mut Chunk, held: &mut [f32; 2], k: f32) {
        unsafe {
            kernel!([
                "vldmia {held}, {{s2-s3}}",
                "2:",
                "vldmia {left}, {{s4-s7}}",
                "vldmia {right}, {{s8-s11}}",
                "vsub.f32 s12, s4, s2", "vsub.f32 s13, s8, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vsub.f32 s4, s4, s2", "vsub.f32 s8, s8, s3",
                "vsub.f32 s12, s5, s2", "vsub.f32 s13, s9, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vsub.f32 s5, s5, s2", "vsub.f32 s9, s9, s3",
                "vsub.f32 s12, s6, s2", "vsub.f32 s13, s10, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vsub.f32 s6, s6, s2", "vsub.f32 s10, s10, s3",
                "vsub.f32 s12, s7, s2", "vsub.f32 s13, s11, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1", "vsub.f32 s7, s7, s2", "vsub.f32 s11, s11, s3",
                "subs {n}, {n}, #1",
                "vstmia {left}!, {{s4-s7}}",
                "vstmia {right}!, {{s8-s11}}",
                "bne 2b",
                "vstmia {held}, {{s2-s3}}"]
                left = inout(reg) left.as_mut_ptr() => _, right = inout(reg) right.as_mut_ptr() => _,
                held = in(reg) held.as_mut_ptr(), n = inout(reg) 4 => _, in("s1") k,)
        }
    }

    pub fn wear(left: &mut Chunk, right: &mut Chunk, tone: &mut [f32; 2], low: &mut [f32; 2], k: f32) {
        unsafe {
            kernel!([
                "vldmia {held}, {{s2-s3}}",
                "vldmia {low}, {{s14-s15}}",
                "2:",
                "vldmia {left}, {{s4-s7}}",
                "vldmia {right}, {{s8-s11}}",
                "vsub.f32 s12, s4, s2", "vsub.f32 s13, s8, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1",
                "vsub.f32 s4, s2, s14", "vsub.f32 s8, s3, s15", "vmla.f32 s14, s4, s0", "vmla.f32 s15, s8, s0",
                "vsub.f32 s12, s5, s2", "vsub.f32 s13, s9, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1",
                "vsub.f32 s5, s2, s14", "vsub.f32 s9, s3, s15", "vmla.f32 s14, s5, s0", "vmla.f32 s15, s9, s0",
                "vsub.f32 s12, s6, s2", "vsub.f32 s13, s10, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1",
                "vsub.f32 s6, s2, s14", "vsub.f32 s10, s3, s15", "vmla.f32 s14, s6, s0", "vmla.f32 s15, s10, s0",
                "vsub.f32 s12, s7, s2", "vsub.f32 s13, s11, s3", "vmla.f32 s2, s12, s1", "vmla.f32 s3, s13, s1",
                "vsub.f32 s7, s2, s14", "vsub.f32 s11, s3, s15", "vmla.f32 s14, s7, s0", "vmla.f32 s15, s11, s0",
                "subs {n}, {n}, #1",
                "vstmia {left}!, {{s4-s7}}",
                "vstmia {right}!, {{s8-s11}}",
                "bne 2b",
                "vstmia {low}, {{s14-s15}}",
                "vstmia {held}, {{s2-s3}}"]
                left = inout(reg) left.as_mut_ptr() => _, right = inout(reg) right.as_mut_ptr() => _,
                held = in(reg) tone.as_mut_ptr(), n = inout(reg) 4 => _, in("s1") k, low = in(reg) low.as_mut_ptr(), in("s0") super::RUMBLE,)
        }
    }

    pub fn peak(x: &Chunk) -> f32 {
        let most: f32;
        unsafe {
            kernel!([
                "vldmia {x}, {{s12-s27}}",
                row!("vabs.f32": 12 12, 13 13, 14 14, 15 15, 16 16, 17 17, 18 18, 19 19,
                    20 20, 21 21, 22 22, 23 23, 24 24, 25 25, 26 26, 27 27),
                row!("vmaxnm.f32": 12 12 20, 13 13 21, 14 14 22, 15 15 23, 16 16 24, 17 17 25, 18 18 26, 19 19 27,
                    12 12 16, 13 13 17, 14 14 18, 15 15 19, 12 12 14, 13 13 15, 0 12 13)]
                x = in(reg) x.as_ptr(), out("s0") most,)
        }
        most
    }

    pub unsafe fn store(x: &Chunk, to: *mut i16) {
        unsafe {
            kernel!([
                "2:",
                "vldmia {x}!, {{s4-s11}}",
                row!("vmul.f32": 4 4 0, 5 5 0, 6 6 0, 7 7 0, 8 8 0, 9 9 0, 10 10 0, 11 11 0),
                row!("vcvta.s32.f32": 4 4, 5 5, 6 6, 7 7, 8 8, 9 9, 10 10, 11 11),
                "vmov {a}, {b}, s4, s5", "ssat {a}, #16, {a}", "ssat {b}, #16, {b}", "strh {a}, [{to}]", "strh {b}, [{to}, #2]",
                "vmov {a}, {b}, s6, s7", "ssat {a}, #16, {a}", "ssat {b}, #16, {b}", "strh {a}, [{to}, #4]", "strh {b}, [{to}, #6]",
                "vmov {a}, {b}, s8, s9", "ssat {a}, #16, {a}", "ssat {b}, #16, {b}", "strh {a}, [{to}, #8]", "strh {b}, [{to}, #10]",
                "vmov {a}, {b}, s10, s11", "ssat {a}, #16, {a}", "ssat {b}, #16, {b}", "strh {a}, [{to}, #12]", "strh {b}, [{to}, #14]",
                "subs {n}, {n}, #1",
                "add {to}, {to}, #16",
                "bne 2b"]
                x = inout(reg) x.as_ptr() => _, to = inout(reg) to => _, n = inout(reg) 2 => _,
                a = out(reg) _, b = out(reg) _, in("s0") 32768.0f32, out("s1") _,)
        }
    }
}
