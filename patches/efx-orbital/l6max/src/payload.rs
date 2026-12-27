// One math module for every effect, from efx-loader.
use crate::efx_loader::variants::{Variants, blocks};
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

/// It works by blocks (`VARIANTS`): never asked for a sample alone.
pub unsafe fn process_sample(_: *mut u8, _: f32, _: f32) -> (f32, f32) {
    (0.0, 0.0)
}

pub static VARIANTS: Variants = Variants {
    prepare: nothing,
    stock: || false,
    controls: || Some(&CONTROLS),
    name: || b"ORBITAL",
    block: || Some(blocks!(orbital::Orbital)),
    bank: None,
};

unsafe fn nothing() {}
