//! Banco Spring (L6max Extended): lo slot Spring tiene più effetti.
//!
//! - SCIA (delay + riverbero), ORBITAL (SUPERORBITAL di Mario Texture) e lo
//!   Spring originale Zoom, scelti da Menu → Mixer → "Effetto Spring"; dalla
//!   0.9 anche CORO DELAY (coro → delay digitale).
//!   ORBITAL + SCIA (0.6-0.8) è stato tolto nella 0.9: bloccava il mixer. Chi
//!   lo aveva salvato trova SCIA.
//! - La scelta è salvata nelle preferenze e, tenendo premuto SCENE, anche
//!   nella scena: richiamando la scena torna l'effetto che c'era.
//! - Le scene salvate prima di questa versione non cambiano l'effetto.
//!
//! Gli effetti nuovi usano lo stesso spazio di lavoro, uno alla volta;
//! efx-loader chiede a questo pacchetto quale variante gira (`VARIANTS`) e,
//! per lo Spring originale, lascia lavorare l'effetto di serie.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering};

use crate::efx_loader::controls::Effect;
use crate::efx_loader::variants::Variants;
use crate::rust::config::Config;
use crate::rust::prelude::*;

// One math module for every effect, from efx-loader (SCIA uses it).
use crate::efx_loader::math;

#[path = "../../../efx-scia/l6max/src/scia.rs"]
mod scia;
#[path = "../../../efx-scia/l6max/src/controls.rs"]
mod scia_controls;
#[path = "../../../efx-orbital/l6max/src/orbital.rs"]
mod orbital;
#[path = "../../../efx-orbital/l6max/src/controls.rs"]
mod orbital_controls;
#[path = "../../../comune/coro.rs"]
mod coro;
#[path = "corodelay.rs"]
mod corodelay;
#[path = "corodelay_controls.rs"]
mod corodelay_controls;

pub const SCIA: u32 = 0;
pub const ORBITAL: u32 = 1;
pub const STOCK: u32 = 2;
/// ORBITAL + SCIA of the 0.6-0.8, removed: a saved 3 is read as SCIA.
const REMOVED_ORBSCIA: u32 = 3;
/// CORO DELAY (0.9).
pub const CORODELAY: u32 = 4;
const NONE: u32 = 255;
const SCENES: usize = 4;

config_keys! {
    namespace "efx-banco";
    SELECTION: u32 = { id: 1, schema: 1, default: 0 };
    SCENE_A: u32 = { id: 2, schema: 1, default: 255 };
    SCENE_B: u32 = { id: 3, schema: 1, default: 255 };
    SCENE_C: u32 = { id: 4, schema: 1, default: 255 };
    SCENE_D: u32 = { id: 5, schema: 1, default: 255 };
}

menu_items! {
    MIXER => "Effetto Spring" => submenu(open_menu);
    SUBMENU => "SCIA" => action(choose_scia);
    SUBMENU => "ORBITAL" => action(choose_orbital);
    SUBMENU => "CORO DELAY" => action(choose_corodelay);
    SUBMENU => "Spring originale" => action(choose_stock);
}

const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

const fn max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}

pub const EFFECT_STATE_BYTES: usize = max(
    max(core::mem::size_of::<scia::Scia>(), core::mem::size_of::<orbital::Orbital>()),
    core::mem::size_of::<corodelay::CoroDelay>(),
);
/// The generated registry wants one `CONTROLS`; the router asks `VARIANTS`
/// for the running effect's own.
pub use scia_controls::CONTROLS;

/// The chosen variant.
#[unsafe(no_mangle)]
static BANCO_CURRENT: AtomicU32 = AtomicU32::new(SCIA);
/// The variant whose state is in the workspace.
#[unsafe(no_mangle)]
static BANCO_RUNNING: AtomicU32 = AtomicU32::new(SCIA);
#[unsafe(no_mangle)]
static BANCO_LOADED: AtomicU32 = AtomicU32::new(0);

/// Scene diagnostics: recalls seen, last stored value read, saves done.
#[unsafe(no_mangle)]
static BANCO_SCENE_RECALLS: AtomicU32 = AtomicU32::new(0);
#[unsafe(no_mangle)]
static BANCO_SCENE_WANTED: AtomicU32 = AtomicU32::new(0);
#[unsafe(no_mangle)]
static BANCO_SCENE_SAVES: AtomicU32 = AtomicU32::new(0);

pub static VARIANTS: Variants = Variants { prepare, stock, controls, name, block };

unsafe fn prepare() {
    if BANCO_LOADED.load(Ordering::Acquire) == 1 {
        return;
    }
    match unsafe { Config::connect() } {
        Ok(config) => {
            let chosen = SELECTION.read(&config).unwrap_or(SCIA);
            BANCO_CURRENT.store(known(chosen).unwrap_or(SCIA), Ordering::Release);
            BANCO_LOADED.store(1, Ordering::Release);
        }
        Err(e) => {
            let code = match e {
                crate::rust::config::ConfigError::Unavailable => 0x10,
                crate::rust::config::ConfigError::InvalidValue => 0x20,
                crate::rust::config::ConfigError::Rejected => 0x30,
            };
            BANCO_LOADED.store(code, Ordering::Release);
        }
    }
}

/// A saved choice as a variant of today; None when nothing was saved.
fn known(saved: u32) -> Option<u32> {
    match saved {
        SCIA | ORBITAL | STOCK | CORODELAY => Some(saved),
        REMOVED_ORBSCIA => Some(SCIA),
        _ => None,
    }
}

fn name() -> &'static [u8] {
    match BANCO_CURRENT.load(Ordering::Acquire) {
        ORBITAL => b"ORBITAL",
        CORODELAY => b"CORO DELAY",
        STOCK => b"SPRING",
        _ => b"SCIA",
    }
}

fn block() -> Option<crate::efx_loader::variants::Block> {
    let scia = BANCO_RUNNING.load(Ordering::Relaxed) == SCIA && !crate::efx_loader::heavy_paused();
    scia.then_some(scia_block)
}

unsafe fn scia_block(state: *mut u8, left: *mut f32, right: *mut f32, len: usize) {
    crate::efx_loader::heavy_ran();
    unsafe {
        let (left, right) = (core::slice::from_raw_parts_mut(left, len), core::slice::from_raw_parts_mut(right, len));
        (*state.cast::<scia::Scia>()).process_block(left, right);
    }
}

fn stock() -> bool {
    BANCO_CURRENT.load(Ordering::Acquire) == STOCK
}

fn controls() -> Option<&'static Effect> {
    match BANCO_RUNNING.load(Ordering::Acquire) {
        ORBITAL => Some(&orbital_controls::CONTROLS),
        CORODELAY => Some(&corodelay_controls::CONTROLS),
        _ => Some(&scia_controls::CONTROLS),
    }
}

/// Initialize the chosen effect in the stock shared effect workspace.
pub unsafe fn initialize_effect(state: *mut u8) {
    match BANCO_CURRENT.load(Ordering::Acquire) {
        ORBITAL => {
            let processor = unsafe { &mut *state.cast::<orbital::Orbital>() };
            unsafe { core::ptr::write_bytes(processor, 0, 1) };
            unsafe { orbital_controls::initialize(state) };
            BANCO_RUNNING.store(ORBITAL, Ordering::Release);
        }
        CORODELAY => {
            let processor = unsafe { &mut *state.cast::<corodelay::CoroDelay>() };
            unsafe { core::ptr::write_bytes(processor, 0, 1) };
            unsafe { corodelay_controls::initialize(state) };
            BANCO_RUNNING.store(CORODELAY, Ordering::Release);
        }
        _ => {
            let processor = unsafe { &mut *state.cast::<scia::Scia>() };
            unsafe { core::ptr::write_bytes(processor, 0, 1) };
            unsafe { scia_controls::initialize(state) };
            crate::efx_loader::heavy_starts();
            BANCO_RUNNING.store(SCIA, Ordering::Release);
        }
    }
}

/// Process one stereo send frame and return the wet stereo effect output.
pub unsafe fn process_sample(state: *mut u8, left: f32, right: f32) -> (f32, f32) {
    match BANCO_RUNNING.load(Ordering::Relaxed) {
        ORBITAL => unsafe { &mut *state.cast::<orbital::Orbital>() }.process_sample(left, right),
        CORODELAY => unsafe { &mut *state.cast::<corodelay::CoroDelay>() }.process_sample(left, right),
        // The processor was not enough for SCIA and OCTO or GRANA: the
        // instrument plays, SCIA waits.
        _ if crate::efx_loader::heavy_paused() => (0.0, 0.0),
        _ => unsafe { &mut *state.cast::<scia::Scia>() }.process_sample(left, right),
    }
}

fn scene_key(scene: usize) -> crate::rust::config::Preference<u32> {
    match scene {
        0 => SCENE_A,
        1 => SCENE_B,
        2 => SCENE_C,
        _ => SCENE_D,
    }
}

/// Task context: make `chosen` the Spring effect, save it if asked, and
/// reselect the slot when it is on.
unsafe fn choose(chosen: u32, save: bool) -> bool {
    unsafe { prepare() };
    let previous = BANCO_CURRENT.swap(chosen, Ordering::AcqRel);
    BANCO_LOADED.store(1, Ordering::Release);
    let saved = !save
        || unsafe { Config::connect() }
            .and_then(|config| {
                SELECTION.stage(&config, chosen)?;
                config.request_save()
            })
            .is_ok();
    if previous != chosen {
        unsafe { crate::efx_loader::variant_changed(2) };
    }
    saved
}

/// The mark goes on the effect in force.
unsafe extern "C" fn open_menu() -> u32 {
    unsafe { prepare() };
    let row = match BANCO_CURRENT.load(Ordering::Acquire) {
        ORBITAL => 1,
        CORODELAY => 2,
        STOCK => 3,
        _ => 0,
    };
    unsafe { menu_open_marked(row) }
}

unsafe fn menu_choice(chosen: u32) -> u32 {
    let ok = unsafe { choose(chosen, true) };
    unsafe { gui_notification_show(if ok { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

unsafe extern "C" fn choose_scia() -> u32 {
    unsafe { menu_choice(SCIA) }
}

unsafe extern "C" fn choose_orbital() -> u32 {
    unsafe { menu_choice(ORBITAL) }
}

unsafe extern "C" fn choose_corodelay() -> u32 {
    unsafe { menu_choice(CORODELAY) }
}

unsafe extern "C" fn choose_stock() -> u32 {
    unsafe { menu_choice(STOCK) }
}

// ---------------------------------------------------------------- scenes

#[function_entry_hook(scene_recall)]
pub unsafe fn banco_scene_recall(index: u32) -> i32 {
    // The scene's effect goes in before the stock recall selects the slot.
    let mut wanted = NONE;
    if (index as usize) < SCENES {
        unsafe { prepare() };
        if let Ok(config) = unsafe { Config::connect() } {
            wanted = scene_key(index as usize).read(&config).unwrap_or(NONE);
        }
    }
    BANCO_SCENE_RECALLS.fetch_add(1, Ordering::Relaxed);
    BANCO_SCENE_WANTED.store(wanted, Ordering::Relaxed);
    let stored = known(wanted);
    let wanted = stored.unwrap_or(SCIA);
    let changed = stored.is_some() && wanted != BANCO_CURRENT.load(Ordering::Acquire);
    if changed {
        BANCO_CURRENT.store(wanted, Ordering::Release);
    }
    let action = hook_continue(index);
    if changed {
        // Also when the slot stays on Spring, which the stock recall
        // does not reselect; and remembered for the next power-on.
        unsafe { crate::efx_loader::variant_changed(2) };
        if let Ok(config) = unsafe { Config::connect() } {
            let _ = SELECTION.stage(&config, wanted).and_then(|_| config.request_save());
        }
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn banco_scene_save(index: u32) {
    let action = hook_continue(index);
    if (index as usize) < SCENES {
        unsafe { prepare() };
        let chosen = BANCO_CURRENT.load(Ordering::Acquire);
        if let Ok(config) = unsafe { Config::connect() } {
            if scene_key(index as usize)
                .stage(&config, chosen)
                .and_then(|_| config.request_save())
                .is_ok()
            {
                BANCO_SCENE_SAVES.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    action
}
