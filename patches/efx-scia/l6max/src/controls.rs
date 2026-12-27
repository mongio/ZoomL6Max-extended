//! SCIA's knob parameters, edited through efx-loader's shared controls.
//! Encoders 1-8 of the mixer, from left to right.
use core::sync::atomic::AtomicU32;

use super::scia::{MAX_SIZE, MAX_TIME_MS, MIN_SIZE, MIN_TIME_MS, Parameters, Scia};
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
    number(b"SC TEMPO", 5.0, MIN_TIME_MS, MAX_TIME_MS, 1.0, b" ms"),
    number(b"SC RIPETIZIONI", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"SC TONO ECO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"SC DECADIMENTO", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"SC SMORZAMENTO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"SC DIMENSIONE", 0.02, MIN_SIZE, MAX_SIZE, 100.0, b" %"),
    number(b"SC MODULAZIONE", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"SC ECO > RIV", 0.02, 0.0, 1.0, 100.0, b" %"),
];
const PARAMETER_COUNT: usize = PARAMETERS.len();
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"SCIA EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut Scia {
    unsafe { &mut *state.cast::<Scia>() }
}

fn assign(p: &mut Parameters, index: usize, v: f32) {
    match index {
        0 => p.time_ms = v,
        1 => p.feedback = v,
        2 => p.tone = v,
        3 => p.decay = v,
        4 => p.damping = v,
        5 => p.size = v,
        6 => p.modulation = v,
        7 => p.mix = v,
        _ => {}
    }
}

fn read(p: &Parameters, index: usize) -> f32 {
    match index {
        0 => p.time_ms,
        1 => p.feedback,
        2 => p.tone,
        3 => p.decay,
        4 => p.damping,
        5 => p.size,
        6 => p.modulation,
        7 => p.mix,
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
