//! NEBBIA's knob parameters, edited through efx-loader's shared controls.
//! Encoders 1-8 of the mixer, from left to right.
use core::sync::atomic::AtomicU32;

use super::nebbia::{MAX_PREDELAY_MS, Nebbia, Parameters};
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
    number(b"NB DIMENSIONE", 0.02, 0.1, 1.0, 100.0, b" %"),
    number(b"NB DECADIMENTO", 0.1, 0.2, 20.0, 1.0, b" s"),
    number(b"NB SMORZAMENTO", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"NB PREDELAY", 2.0, 0.0, MAX_PREDELAY_MS, 1.0, b" ms"),
    number(b"NB MODULAZIONE", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"NB SHIMMER", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"NB DIFFUSIONE", 0.02, 0.0, 1.0, 100.0, b" %"),
    Parameter { title: b"NB FREEZE", kind: Kind::Toggle { on: b"BLOCCATO", off: b"LIBERO" } },
];
const PARAMETER_COUNT: usize = PARAMETERS.len();
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"NEBBIA EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut Nebbia {
    unsafe { &mut *state.cast::<Nebbia>() }
}

fn assign(p: &mut Parameters, index: usize, v: f32) {
    match index {
        0 => p.size = v,
        1 => p.decay_s = v,
        2 => p.damping = v,
        3 => p.predelay_ms = v,
        4 => p.modulation = v,
        5 => p.shimmer = v,
        6 => p.diffusion = v,
        7 => p.freeze = v != 0.0,
        _ => {}
    }
}

unsafe fn value(state: *mut u8, index: usize) -> f32 {
    let p = unsafe { processor(state) }.current;
    match index {
        0 => p.size,
        1 => p.decay_s,
        2 => p.damping,
        3 => p.predelay_ms,
        4 => p.modulation,
        5 => p.shimmer,
        6 => p.diffusion,
        7 => {
            if p.freeze { 1.0 } else { 0.0 }
        }
        _ => 0.0,
    }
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
    unsafe { processor(state) }.init(p);
}
