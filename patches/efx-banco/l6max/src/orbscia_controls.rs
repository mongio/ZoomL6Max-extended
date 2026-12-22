//! ORBITAL + SCIA: gli 8 encoder della L6max, da sinistra a destra.
use core::sync::atomic::AtomicU32;

use super::orbital::{MODE_NAMES, P_MOTION, P_SPEED};
use super::orbscia::OrbScia;
use super::scia::{MAX_TIME_MS, MIN_TIME_MS, Parameters};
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
    Parameter { title: b"OS MODO", kind: Kind::Choice { names: &MODE_NAMES } },
    number(b"OS VELOCITA", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"OS RISONANZA", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"OS MOTION", 0.02, 0.0, 1.0, 100.0, b" %"),
    number(b"OS TEMPO", 5.0, MIN_TIME_MS, MAX_TIME_MS, 1.0, b" ms"),
    number(b"OS RIPETIZIONI", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"OS DECADIMENTO", 0.01, 0.0, 1.0, 100.0, b" %"),
    number(b"OS SPAZIO", 0.02, 0.0, 1.0, 100.0, b" %"),
];
const PARAMETER_COUNT: usize = PARAMETERS.len();
static SAVED: [AtomicU32; PARAMETER_COUNT] = [const { AtomicU32::new(u32::MAX) }; PARAMETER_COUNT];

pub static CONTROLS: Effect = Effect {
    parameters: &PARAMETERS,
    editor_title: b"ORB+SCIA EDIT",
    saved: &SAVED,
    value,
    apply,
    dynamic_max: none,
    shown: scaled,
};

unsafe fn processor<'a>(state: *mut u8) -> &'a mut OrbScia {
    unsafe { &mut *state.cast::<OrbScia>() }
}

unsafe fn value(state: *mut u8, index: usize) -> f32 {
    let o = unsafe { processor(state) };
    let p = o.scia.current;
    match index {
        0 => o.orbital.mode as f32,
        1 => o.orbital.p[P_SPEED],
        2 => o.resonance,
        3 => o.orbital.p[P_MOTION],
        4 => p.time_ms,
        5 => p.feedback,
        6 => p.decay,
        7 => o.space,
        _ => 0.0,
    }
}

fn assign(o: &mut OrbScia, index: usize, v: f32) {
    match index {
        0 => {
            o.orbital.set_mode(if v > 0.0 { (v + 0.5) as u32 } else { 0 });
            o.apply_resonance();
        }
        1 => o.orbital.p[P_SPEED] = v.clamp(0.0, 1.0),
        2 => {
            o.resonance = v.clamp(0.0, 1.0);
            o.apply_resonance();
        }
        3 => o.orbital.p[P_MOTION] = v.clamp(0.0, 1.0),
        4..=6 => {
            let mut p = o.scia.current;
            match index {
                4 => p.time_ms = v,
                5 => p.feedback = v,
                _ => p.decay = v,
            }
            o.scia.set_parameters(p);
        }
        7 => {
            o.space = v.clamp(0.0, 1.0);
            o.apply_space();
        }
        _ => {}
    }
}

unsafe fn apply(state: *mut u8, index: usize, v: f32) {
    assign(unsafe { processor(state) }, index, v);
}

pub unsafe fn initialize(state: *mut u8) {
    let o = unsafe { processor(state) };
    o.init(Parameters::default());
    for index in 0..PARAMETER_COUNT {
        if let Some(v) = CONTROLS.saved(index) {
            assign(o, index, v);
        }
    }
}
