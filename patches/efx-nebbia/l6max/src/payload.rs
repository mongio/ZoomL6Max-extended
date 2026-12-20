// One math module for every effect, from efx-loader.
use crate::efx_loader::math;
#[path = "controls.rs"]
mod controls;
#[path = "nebbia.rs"]
mod nebbia;

pub const EFFECT_STATE_BYTES: usize = core::mem::size_of::<nebbia::Nebbia>();
/// Knob editing, through efx-loader's shared controls.
pub use controls::CONTROLS;

/// Initialize NEBBIA's state in the stock shared effect workspace.
pub unsafe fn initialize_effect(state: *mut u8) {
    let processor = unsafe { &mut *state.cast::<nebbia::Nebbia>() };
    unsafe { core::ptr::write_bytes(processor, 0, 1) };
    unsafe { controls::initialize(state) };
}

/// Process one stereo send frame and return the wet stereo effect output.
pub unsafe fn process_sample(state: *mut u8, left: f32, right: f32) -> (f32, f32) {
    unsafe { &mut *state.cast::<nebbia::Nebbia>() }.process_sample(left, right)
}
