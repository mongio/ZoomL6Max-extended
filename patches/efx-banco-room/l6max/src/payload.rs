//! Banco Room (L6max Extended 0.9): anche lo slot Room tiene più effetti.
//!
//! - TIMELAG (Time Lag Accumulator), CORALE (coro leggero → riverbero) e la
//!   Room originale Zoom, scelti da Menu → Mixer → "Effetto Room".
//! - La scelta è salvata nelle preferenze e, tenendo premuto SCENE, anche
//!   nella scena, come nel banco Spring (efx-banco).
//! - Le scene salvate prima di questa versione non cambiano l'effetto.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering};

use crate::efx_loader::controls::Effect;
use crate::efx_loader::variants::Variants;
use crate::rust::config::Config;
use crate::rust::prelude::*;

// One math module for every effect, from efx-loader (the DSP files use it).
use crate::efx_loader::math;

#[path = "../../../efx-timelag/l6max/src/timelag.rs"]
mod timelag;
#[path = "../../../efx-timelag/l6max/src/controls.rs"]
mod timelag_controls;
#[path = "../../../comune/coro.rs"]
mod coro;
#[path = "corale.rs"]
mod corale;
#[path = "corale_controls.rs"]
mod corale_controls;

pub const TIMELAG: u32 = 0;
pub const CORALE: u32 = 1;
pub const STOCK: u32 = 2;
const NONE: u32 = 255;
const SCENES: usize = 4;

config_keys! {
    namespace "efx-banco-room";
    SELECTION: u32 = { id: 1, schema: 1, default: 0 };
    SCENE_A: u32 = { id: 2, schema: 1, default: 255 };
    SCENE_B: u32 = { id: 3, schema: 1, default: 255 };
    SCENE_C: u32 = { id: 4, schema: 1, default: 255 };
    SCENE_D: u32 = { id: 5, schema: 1, default: 255 };
}

menu_items! {
    MIXER => "Effetto Room" => submenu(open_menu);
    SUBMENU => "TIMELAG" => action(choose_timelag);
    SUBMENU => "CORALE" => action(choose_corale);
    SUBMENU => "Room originale" => action(choose_stock);
}

const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

const fn max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}

pub const EFFECT_STATE_BYTES: usize = max(
    core::mem::size_of::<timelag::TimeLag>(),
    core::mem::size_of::<corale::Corale>(),
);
/// The generated registry wants one `CONTROLS`; the router asks `VARIANTS`
/// for the running effect's own.
pub use timelag_controls::CONTROLS;

/// The chosen variant.
#[unsafe(no_mangle)]
static STANZA_CURRENT: AtomicU32 = AtomicU32::new(TIMELAG);
/// The variant whose state is in the workspace.
#[unsafe(no_mangle)]
static STANZA_RUNNING: AtomicU32 = AtomicU32::new(TIMELAG);
#[unsafe(no_mangle)]
static STANZA_LOADED: AtomicU32 = AtomicU32::new(0);

/// Scene diagnostics: recalls seen, last stored value read, saves done.
#[unsafe(no_mangle)]
static STANZA_SCENE_RECALLS: AtomicU32 = AtomicU32::new(0);
#[unsafe(no_mangle)]
static STANZA_SCENE_WANTED: AtomicU32 = AtomicU32::new(0);
#[unsafe(no_mangle)]
static STANZA_SCENE_SAVES: AtomicU32 = AtomicU32::new(0);

pub static VARIANTS: Variants = Variants { prepare, stock, controls, name, block };

unsafe fn prepare() {
    if STANZA_LOADED.load(Ordering::Acquire) == 1 {
        return;
    }
    match unsafe { Config::connect() } {
        Ok(config) => {
            let chosen = SELECTION.read(&config).unwrap_or(TIMELAG);
            STANZA_CURRENT.store(known(chosen).unwrap_or(TIMELAG), Ordering::Release);
            STANZA_LOADED.store(1, Ordering::Release);
        }
        Err(e) => {
            let code = match e {
                crate::rust::config::ConfigError::Unavailable => 0x10,
                crate::rust::config::ConfigError::InvalidValue => 0x20,
                crate::rust::config::ConfigError::Rejected => 0x30,
            };
            STANZA_LOADED.store(code, Ordering::Release);
        }
    }
}

/// A saved choice as a variant of today; None when nothing was saved.
fn known(saved: u32) -> Option<u32> {
    match saved {
        TIMELAG | CORALE | STOCK => Some(saved),
        _ => None,
    }
}

fn name() -> &'static [u8] {
    match STANZA_CURRENT.load(Ordering::Acquire) {
        CORALE => b"CORALE",
        STOCK => b"ROOM",
        _ => b"TIMELAG",
    }
}

fn block() -> Option<crate::efx_loader::variants::Block> {
    (STANZA_RUNNING.load(Ordering::Relaxed) == CORALE).then_some(corale_block)
}

unsafe fn corale_block(state: *mut u8, left: *mut f32, right: *mut f32, len: usize) {
    unsafe {
        let (left, right) = (core::slice::from_raw_parts_mut(left, len), core::slice::from_raw_parts_mut(right, len));
        (*state.cast::<corale::Corale>()).process_block(left, right);
    }
}

fn stock() -> bool {
    STANZA_CURRENT.load(Ordering::Acquire) == STOCK
}

fn controls() -> Option<&'static Effect> {
    match STANZA_RUNNING.load(Ordering::Acquire) {
        CORALE => Some(&corale_controls::CONTROLS),
        _ => Some(&timelag_controls::CONTROLS),
    }
}

/// Initialize the chosen effect in the stock shared effect workspace.
pub unsafe fn initialize_effect(state: *mut u8) {
    match STANZA_CURRENT.load(Ordering::Acquire) {
        CORALE => {
            let processor = unsafe { &mut *state.cast::<corale::Corale>() };
            unsafe { core::ptr::write_bytes(processor, 0, 1) };
            unsafe { corale_controls::initialize(state) };
            STANZA_RUNNING.store(CORALE, Ordering::Release);
        }
        _ => {
            let processor = unsafe { &mut *state.cast::<timelag::TimeLag>() };
            unsafe { core::ptr::write_bytes(processor, 0, 1) };
            unsafe { timelag_controls::initialize(state) };
            STANZA_RUNNING.store(TIMELAG, Ordering::Release);
        }
    }
}

/// Process one stereo send frame and return the wet stereo effect output.
pub unsafe fn process_sample(state: *mut u8, left: f32, right: f32) -> (f32, f32) {
    match STANZA_RUNNING.load(Ordering::Relaxed) {
        CORALE => unsafe { &mut *state.cast::<corale::Corale>() }.process_sample(left, right),
        _ => unsafe { &mut *state.cast::<timelag::TimeLag>() }.process_sample(left, right),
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

/// Task context: make `chosen` the Room effect, save it if asked, and
/// reselect the slot when it is on.
unsafe fn choose(chosen: u32, save: bool) -> bool {
    unsafe { prepare() };
    let previous = STANZA_CURRENT.swap(chosen, Ordering::AcqRel);
    STANZA_LOADED.store(1, Ordering::Release);
    let saved = !save
        || unsafe { Config::connect() }
            .and_then(|config| {
                SELECTION.stage(&config, chosen)?;
                config.request_save()
            })
            .is_ok();
    if previous != chosen {
        unsafe { crate::efx_loader::variant_changed(1) };
    }
    saved
}

/// The mark goes on the effect in force.
unsafe extern "C" fn open_menu() -> u32 {
    unsafe { prepare() };
    unsafe { menu_open_marked(STANZA_CURRENT.load(Ordering::Acquire)) }
}

unsafe fn menu_choice(chosen: u32) -> u32 {
    let ok = unsafe { choose(chosen, true) };
    unsafe { gui_notification_show(if ok { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

unsafe extern "C" fn choose_timelag() -> u32 {
    unsafe { menu_choice(TIMELAG) }
}

unsafe extern "C" fn choose_corale() -> u32 {
    unsafe { menu_choice(CORALE) }
}

unsafe extern "C" fn choose_stock() -> u32 {
    unsafe { menu_choice(STOCK) }
}

// ---------------------------------------------------------------- scenes

#[function_entry_hook(scene_recall)]
pub unsafe fn stanza_scene_recall(index: u32) -> i32 {
    // The scene's effect goes in before the stock recall selects the slot.
    let mut wanted = NONE;
    if (index as usize) < SCENES {
        unsafe { prepare() };
        if let Ok(config) = unsafe { Config::connect() } {
            wanted = scene_key(index as usize).read(&config).unwrap_or(NONE);
        }
    }
    STANZA_SCENE_RECALLS.fetch_add(1, Ordering::Relaxed);
    STANZA_SCENE_WANTED.store(wanted, Ordering::Relaxed);
    let stored = known(wanted);
    let wanted = stored.unwrap_or(TIMELAG);
    let changed = stored.is_some() && wanted != STANZA_CURRENT.load(Ordering::Acquire);
    if changed {
        STANZA_CURRENT.store(wanted, Ordering::Release);
    }
    let action = hook_continue(index);
    if changed {
        // Also when the slot stays on Room, which the stock recall
        // does not reselect; and remembered for the next power-on.
        unsafe { crate::efx_loader::variant_changed(1) };
        if let Ok(config) = unsafe { Config::connect() } {
            let _ = SELECTION.stage(&config, wanted).and_then(|_| config.request_save());
        }
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn stanza_scene_save(index: u32) {
    let action = hook_continue(index);
    if (index as usize) < SCENES {
        unsafe { prepare() };
        let chosen = STANZA_CURRENT.load(Ordering::Acquire);
        if let Ok(config) = unsafe { Config::connect() } {
            if scene_key(index as usize)
                .stage(&config, chosen)
                .and_then(|_| config.request_save())
                .is_ok()
            {
                STANZA_SCENE_SAVES.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    action
}
