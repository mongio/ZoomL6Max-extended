// One math module for every effect, from efx-loader.
use crate::efx_loader::variants::{Variants, blocks};
use crate::efx_loader::math;
#[path = "controls.rs"]
mod controls;
#[path = "../../../comune/linea.rs"]
mod linea;
#[path = "../../../comune/lastra.rs"]
mod lastra;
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

/// It works by blocks (`VARIANTS`): never asked for a sample alone.
pub unsafe fn process_sample(_: *mut u8, _: f32, _: f32) -> (f32, f32) {
    (0.0, 0.0)
}

pub static VARIANTS: Variants = Variants {
    prepare: nothing,
    stock: || false,
    controls: || Some(&CONTROLS),
    name: || b"SCIA",
    block: || Some(blocks!(scia::Scia)),
    bank: None,
};

unsafe fn nothing() {}
