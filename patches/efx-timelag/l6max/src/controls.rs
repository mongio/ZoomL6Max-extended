//! TIMELAG's knob parameters, edited through efx-loader's shared controls.
//! Encoders 1-8 of the mixer, from left to right.
use core::sync::atomic::{AtomicU32, Ordering};

use super::timelag::{MAX_TIME_MS, MIN_TIME_MS, Parameters, TimeLag};
use crate::efx_loader::controls::{Effect, Kind, Parameter, none, scaled};

const fn number(
    title: &'static [u8],
    step: f32,
    min: f32,
    max: f32,
    scale: f32,
    unit: &'static [u8],
) -> Parameter {
    Parameter {
        title,
        kind: Kind::Number { step, min, max, scale, unit, ring_min: min * scale, ring_max: max * scale },
    }
}

const PARAMETERS: [Parameter; 8] = [
    number(b"TL TEMPO", 20.0, MIN_TIME_MS, MAX_TIME_MS, 1.0, b" ms"),
    number(b"TL RIPETIZIONI", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"TL TONO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"TL USURA", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"TL SATURAZIONE", 0.02, 0.0, 1.0, 100.0, b" %"),
    Parameter { title: b"TL STEREO", kind: Kind::Toggle { on: b"PING-PONG", off: b"DRITTO" } },
    number(b"TL LARGHEZZA", 0.01, 0.0, 0.5, 100.0, b" %"),
    Parameter { title: b"TL HOLD", kind: Kind::Toggle { on: b"BLOCCATO", off: b"LIBERO" } },
];
/// HOLD, which is never kept.
pub const HOLD: usize = 7;
const PARAMETER_COUNT: usize = PARAMETERS.len();
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"TIMELAG EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut TimeLag {
    unsafe { &mut *state.cast::<TimeLag>() }
}

fn flag(b: bool) -> f32 {
    if b { 1.0 } else { 0.0 }
}

fn assign(p: &mut Parameters, index: usize, v: f32) {
    match index {
        0 => p.time_ms = v,
        1 => p.feedback = v,
        2 => p.tone = v,
        3 => p.wear = v,
        4 => p.drive = v,
        5 => p.ping_pong = v != 0.0,
        6 => p.spread = v,
        7 => p.hold = v != 0.0,
        _ => {}
    }
}

fn read(p: &Parameters, index: usize) -> f32 {
    match index {
        0 => p.time_ms,
        1 => p.feedback,
        2 => p.tone,
        3 => p.wear,
        4 => p.drive,
        5 => flag(p.ping_pong),
        6 => p.spread,
        7 => flag(p.hold),
        _ => 0.0,
    }
}

unsafe fn value(state: *mut u8, index: usize) -> f32 {
    read(unsafe { &processor(state).current }, index)
}

/// What a parameter is until it is turned.
pub fn initial(index: usize) -> f32 {
    read(&Parameters::default(), index)
}

unsafe fn apply(state: *mut u8, index: usize, v: f32) {
    let processor = unsafe { processor(state) };
    let mut p = processor.current;
    assign(&mut p, index, v);
    processor.set_parameters(p);
}

pub unsafe fn initialize(state: *mut u8) {
    let mut p = Parameters::default();
    // The tape starts empty: held, it would be silence for ever.
    SAVED[HOLD].store(u32::MAX, Ordering::Release);
    for index in 0..PARAMETER_COUNT {
        if let Some(v) = CONTROLS.saved(index) {
            assign(&mut p, index, v);
        }
    }
    let rate = unsafe { crate::firmware::pad_mixer_rate() } as f32;
    unsafe { processor(state) }.init(p, rate);
}
