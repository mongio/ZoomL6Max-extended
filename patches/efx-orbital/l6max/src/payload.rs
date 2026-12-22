// One math module for every effect, from efx-loader.
#[path = "controls.rs"]
mod controls;
#[path = "orbital.rs"]
mod orbital;

pub const EFFECT_STATE_BYTES: usize = core::mem::size_of::<orbital::Orbital>();
/// Knob editing, through efx-loader's shared controls.
pub use controls::CONTROLS;

/// Initialize ORBITAL's state in the stock shared effect workspace.
pub unsafe fn initialize_effect(state: *mut u8) {
    let processor = unsafe { &mut *state.cast::<orbital::Orbital>() };
    unsafe { core::ptr::write_bytes(processor, 0, 1) };
    unsafe { controls::initialize(state) };
}

/// Process one stereo send frame and return the wet stereo effect output.
pub unsafe fn process_sample(state: *mut u8, left: f32, right: f32) -> (f32, f32) {
    unsafe { &mut *state.cast::<orbital::Orbital>() }.process_sample(left, right)
}
