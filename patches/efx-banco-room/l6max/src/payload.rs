//! Banco Room (L6max Extended 0.9): anche lo slot Room tiene più effetti.
//!
//! - TIMELAG (Time Lag Accumulator), CORALE (coro leggero → riverbero) e la
//!   Room originale Zoom, scelti da Menu → Mixer → "Effetto Room".
//! - "Tutti" (1.6): il pulsante dell'effetto passa per ognuno, in quest'ordine.
//! - La scelta è salvata nelle preferenze e, tenendo premuto SCENE, anche
//!   nella scena, come nel banco Spring (efx-banco).
//! - Le scene salvate prima di questa versione non cambiano l'effetto.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering};

use crate::efx_loader::controls::Effect;
use crate::efx_loader::variants::{Bank, Block, Ours, Variants, blocks};
use crate::rust::prelude::*;

// One math module for every effect, from efx-loader (the DSP files use it).
use crate::efx_loader::math;

#[path = "../../../comune/linea.rs"]
mod linea;
#[path = "../../../comune/lastra.rs"]
mod lastra;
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
    SUBMENU => "Tutti" => action(choose_all);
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

static BANK: Bank = Bank {
    slot: 1,
    stock: STOCK,
    order: &[TIMELAG, CORALE, STOCK],
    known,
    effects: &[
        Ours {
            id: TIMELAG,
            controls: &timelag_controls::CONTROLS,
            initial: timelag_controls::initial,
            time: Some(0),
            held: Some(timelag_controls::HOLD),
        },
        Ours {
            id: CORALE,
            controls: &corale_controls::CONTROLS,
            initial: corale_controls::initial,
            time: None,
            held: None,
        },
    ],
    current: &STANZA_CURRENT,
    loaded: &STANZA_LOADED,
    every: AtomicU32::new(0),
    stored: AtomicU32::new(u32::MAX),
    selection: SELECTION,
    scenes: [SCENE_A, SCENE_B, SCENE_C, SCENE_D],
};

pub static VARIANTS: Variants =
    Variants { prepare, stock: || BANK.is_stock(), controls, name, block, bank: Some(&BANK) };

unsafe fn prepare() {
    unsafe { BANK.prepare() }
}

/// A saved choice as a variant of today; None when nothing was saved.
fn known(saved: u32) -> Option<u32> {
    matches!(saved, TIMELAG | CORALE | STOCK).then_some(saved)
}

fn name() -> &'static [u8] {
    match STANZA_CURRENT.load(Ordering::Acquire) {
        CORALE => b"CORALE",
        STOCK => b"ROOM",
        _ => b"TIMELAG",
    }
}

fn block() -> Option<Block> {
    Some(match STANZA_RUNNING.load(Ordering::Relaxed) {
        CORALE => blocks!(corale::Corale),
        _ => blocks!(timelag::TimeLag),
    })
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

/// It works by blocks: `block` gives the running effect's.
pub unsafe fn process_sample(_: *mut u8, _: f32, _: f32) -> (f32, f32) {
    (0.0, 0.0)
}

/// The mark goes on the effect in force.
unsafe extern "C" fn open_menu() -> u32 {
    unsafe {
        BANK.prepare();
        menu_open_marked(BANK.row())
    }
}

unsafe fn menu_choice(row: usize) -> u32 {
    let ok = unsafe { BANK.menu(row) };
    unsafe { gui_notification_show(if ok { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

unsafe extern "C" fn choose_timelag() -> u32 {
    unsafe { menu_choice(0) }
}

unsafe extern "C" fn choose_corale() -> u32 {
    unsafe { menu_choice(1) }
}

unsafe extern "C" fn choose_stock() -> u32 {
    unsafe { menu_choice(2) }
}

unsafe extern "C" fn choose_all() -> u32 {
    unsafe { menu_choice(3) }
}
