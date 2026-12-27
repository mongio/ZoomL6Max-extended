//! CORALE's knob parameters, edited through efx-loader's shared controls.
//! Encoders 1-8 of the mixer, from left to right.
use core::sync::atomic::AtomicU32;

use super::corale::{Corale, MAX_PREDELAY_MS, MAX_RATE_HZ, MAX_SIZE, MIN_RATE_HZ, MIN_SIZE, Parameters};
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
    number(b"CO CORO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"CO VELOCITA", 0.1, MIN_RATE_HZ, MAX_RATE_HZ, 1.0, b" Hz"),
    number(b"CO DECADIMENTO", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"CO SMORZAMENTO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"CO DIMENSIONE", 0.02, MIN_SIZE, MAX_SIZE, 100.0, b" %"),
    number(b"CO PRE-DELAY", 2.0, 0.0, MAX_PREDELAY_MS, 1.0, b" ms"),
    number(b"CO TAGLIO BASSI", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"CO MODULAZIONE", 0.02, 0.0, 1.0, 100.0, b" %"),
];
const PARAMETER_COUNT: usize = PARAMETERS.len();
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"CORALE EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut Corale {
    unsafe { &mut *state.cast::<Corale>() }
}

fn assign(p: &mut Parameters, index: usize, v: f32) {
    match index {
        0 => p.chorus = v,
        1 => p.rate_hz = v,
        2 => p.decay = v,
        3 => p.damping = v,
        4 => p.size = v,
        5 => p.predelay_ms = v,
        6 => p.low_cut = v,
        7 => p.modulation = v,
        _ => {}
    }
}

fn read(p: &Parameters, index: usize) -> f32 {
    match index {
        0 => p.chorus,
        1 => p.rate_hz,
        2 => p.decay,
        3 => p.damping,
        4 => p.size,
        5 => p.predelay_ms,
        6 => p.low_cut,
        7 => p.modulation,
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
