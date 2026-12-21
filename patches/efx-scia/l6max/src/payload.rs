// One math module for every effect, from efx-loader.
use crate::efx_loader::math;
#[path = "controls.rs"]
mod controls;
#[path = "scia.rs"]
mod scia;

pub const EFFECT_STATE_BYTES: usize = core::mem::size_of::<scia::Scia>();
/// Knob editing, through efx-loader's shared controls.
pub use controls::CONTROLS;

/// Initialize SCIA's state in the stock shared effect workspace.
pub unsafe fn initialize_effect(state: *mut u8) {
    let processor = unsafe { &mut *state.cast::<scia::Scia>() };
    unsafe { core::ptr::write_bytes(processor, 0, 1) };
    unsafe { controls::initialize(state) };
}

/// Process one stereo send frame and return the wet stereo effect output.
pub unsafe fn process_sample(state: *mut u8, left: f32, right: f32) -> (f32, f32) {
    unsafe { &mut *state.cast::<scia::Scia>() }.process_sample(left, right)
}
