// One math module for every effect, from efx-loader.
use crate::efx_loader::variants::{Variants, blocks};
use crate::efx_loader::math;
#[path = "controls.rs"]
mod controls;
#[path = "../../../comune/linea.rs"]
mod linea;
#[path = "timelag.rs"]
mod timelag;

pub const EFFECT_STATE_BYTES: usize = core::mem::size_of::<timelag::TimeLag>();
/// Knob editing, through efx-loader's shared controls.
pub use controls::CONTROLS;

/// Initialize TIMELAG's state in the stock shared effect workspace.
pub unsafe fn initialize_effect(state: *mut u8) {
    let processor = unsafe { &mut *state.cast::<timelag::TimeLag>() };
    unsafe { core::ptr::write_bytes(processor, 0, 1) };
    unsafe { controls::initialize(state) };
}

/// It works by blocks (`VARIANTS`): never asked for a sample alone.
pub unsafe fn process_sample(_: *mut u8, _: f32, _: f32) -> (f32, f32) {
    (0.0, 0.0)
}

pub static VARIANTS: Variants = Variants {
    prepare: nothing,
    stock: || false,
    controls: || Some(&CONTROLS),
    name: || b"TIMELAG",
    block: || Some(blocks!(timelag::TimeLag)),
    bank: None,
};

unsafe fn nothing() {}
