//! CORO DELAY's knob parameters, edited through efx-loader's shared controls.
//! Encoders 1-8 of the mixer, from left to right.
use core::sync::atomic::AtomicU32;

use super::corodelay::{CoroDelay, MAX_RATE_HZ, MAX_TIME_MS, MIN_RATE_HZ, MIN_TIME_MS, Parameters};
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
    number(b"CD CORO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"CD VELOCITA", 0.1, MIN_RATE_HZ, MAX_RATE_HZ, 1.0, b" Hz"),
    number(b"CD TEMPO", 5.0, MIN_TIME_MS, MAX_TIME_MS, 1.0, b" ms"),
    number(b"CD RIPETIZIONI", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"CD TONO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"CD TAGLIO BASSI", 0.02, 0.0, 1.0, 100.0, b" %"),
    Parameter { title: b"CD STEREO", kind: Kind::Toggle { on: b"PING-PONG", off: b"DRITTO" } },
    number(b"CD CORO DIRETTO", 0.02, 0.0, 1.0, 100.0, b" %"),
];
const PARAMETER_COUNT: usize = PARAMETERS.len();
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"CORO DELAY EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut CoroDelay {
    unsafe { &mut *state.cast::<CoroDelay>() }
}

fn flag(b: bool) -> f32 {
    if b { 1.0 } else { 0.0 }
}

fn assign(p: &mut Parameters, index: usize, v: f32) {
    match index {
        0 => p.chorus = v,
        1 => p.rate_hz = v,
        2 => p.time_ms = v,
        3 => p.feedback = v,
        4 => p.tone = v,
        5 => p.low_cut = v,
        6 => p.ping_pong = v != 0.0,
        7 => p.direct = v,
        _ => {}
    }
}

fn read(p: &Parameters, index: usize) -> f32 {
    match index {
        0 => p.chorus,
        1 => p.rate_hz,
        2 => p.time_ms,
        3 => p.feedback,
        4 => p.tone,
        5 => p.low_cut,
        6 => flag(p.ping_pong),
        7 => p.direct,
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
    for index in 0..PARAMETER_COUNT {
        if let Some(v) = CONTROLS.saved(index) {
            assign(&mut p, index, v);
        }
    }
    let rate = unsafe { crate::firmware::pad_mixer_rate() } as f32;
    unsafe { processor(state) }.init(p, rate);
}
