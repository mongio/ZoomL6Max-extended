//! ORBITAL's knob parameters, edited through efx-loader's shared controls.
//! Encoders 1-8 of the mixer, from left to right. MIX is fixed at 100% (send
//! effect) and Q at ORBITAL14's starting value.
use core::sync::atomic::AtomicU32;

use super::orbital::{
    MODE_NAMES, Orbital, P_DEPTH, P_EQAMT, P_MOTION, P_PEAK, P_SPEED, P_SPREAD, P_SWEEP,
};
use crate::efx_loader::controls::{Effect, Kind, Parameter, none, scaled};

const fn percent(title: &'static [u8], step: f32) -> Parameter {
    Parameter {
        title,
        kind: Kind::Number {
            step,
            min: 0.0,
            max: 1.0,
            scale: 100.0,
            unit: b" %",
            ring_min: 0.0,
            ring_max: 100.0,
        },
    }
}

const PARAMETERS: [Parameter; 8] = [
    Parameter { title: b"OR MODO", kind: Kind::Choice { names: &MODE_NAMES } },
    percent(b"OR VELOCITA", 0.01),
    percent(b"OR SPREAD", 0.02),
    percent(b"OR EQ AMT", 0.02),
    percent(b"OR MOTION", 0.02),
    percent(b"OR DEPTH", 0.02),
    percent(b"OR SWEEP", 0.02),
    percent(b"OR PEAK EQ", 0.02),
];
const PARAMETER_COUNT: usize = PARAMETERS.len();
/// Encoder → ORBITAL parameter (encoder 1 is MODE).
const TARGET: [usize; PARAMETER_COUNT] =
    [usize::MAX, P_SPEED, P_SPREAD, P_EQAMT, P_MOTION, P_DEPTH, P_SWEEP, P_PEAK];
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"ORBITAL EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut Orbital {
    unsafe { &mut *state.cast::<Orbital>() }
}

unsafe fn value(state: *mut u8, index: usize) -> f32 {
    let o = unsafe { processor(state) };
    match index {
        0 => o.mode as f32,
        1..=7 => o.p[TARGET[index]],
        _ => 0.0,
    }
}

/// What a parameter is until it is turned, as `Orbital::init` sets it.
pub fn initial(index: usize) -> f32 {
    const VALUES: [f32; PARAMETER_COUNT] = [1.0, 0.4, 0.9, 0.85, 0.7, 0.45, 0.8, 0.85];
    VALUES.get(index).copied().unwrap_or(0.0)
}

fn assign(o: &mut Orbital, index: usize, v: f32) {
    match index {
        0 => o.set_mode(if v > 0.0 { (v + 0.5) as u32 } else { 0 }),
        1..=7 => o.p[TARGET[index]] = v.clamp(0.0, 1.0),
        _ => {}
    }
}

unsafe fn apply(state: *mut u8, index: usize, v: f32) {
    assign(unsafe { processor(state) }, index, v);
}

pub unsafe fn initialize(state: *mut u8) {
    let o = unsafe { processor(state) };
    o.init(unsafe { crate::firmware::pad_mixer_rate() } as f32);
    for index in 0..PARAMETER_COUNT {
        if let Some(v) = CONTROLS.saved(index) {
            assign(o, index, v);
        }
    }
}
