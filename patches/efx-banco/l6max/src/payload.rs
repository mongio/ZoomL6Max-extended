//! Banco Spring (L6max Extended): lo slot Spring tiene più effetti.
//!
//! - SCIA (delay + riverbero), ORBITAL (SUPERORBITAL di Mario Texture) e lo
//!   Spring originale Zoom, scelti da Menu → Mixer → "Effetto Spring"; dalla
//!   0.9 anche CORO DELAY (coro → delay digitale).
//!   ORBITAL + SCIA (0.6-0.8) è stato tolto nella 0.9: bloccava il mixer. Chi
//!   lo aveva salvato trova SCIA.
//! - "Tutti" (1.6): il pulsante dell'effetto passa per ognuno, in quest'ordine.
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
use crate::efx_loader::variants::{Bank, Block, Ours, Variants, blocks};
use crate::rust::prelude::*;

// One math module for every effect, from efx-loader (SCIA uses it).
use crate::efx_loader::math;

#[path = "../../../comune/linea.rs"]
mod linea;
#[path = "../../../comune/lastra.rs"]
mod lastra;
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
    SUBMENU => "Tutti" => action(choose_all);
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

static BANK: Bank = Bank {
    slot: 2,
    stock: STOCK,
    order: &[SCIA, ORBITAL, CORODELAY, STOCK],
    known,
    effects: &[
        Ours {
            id: SCIA,
            controls: &scia_controls::CONTROLS,
            initial: scia_controls::initial,
            time: Some(0),
            held: None,
        },
        Ours {
            id: ORBITAL,
            controls: &orbital_controls::CONTROLS,
            initial: orbital_controls::initial,
            time: None,
            held: None,
        },
        Ours {
            id: CORODELAY,
            controls: &corodelay_controls::CONTROLS,
            initial: corodelay_controls::initial,
            time: Some(2),
            held: None,
        },
    ],
    current: &BANCO_CURRENT,
    loaded: &BANCO_LOADED,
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

fn block() -> Option<Block> {
    Some(match BANCO_RUNNING.load(Ordering::Relaxed) {
        ORBITAL => blocks!(orbital::Orbital),
        CORODELAY => blocks!(corodelay::CoroDelay),
        _ => blocks!(scia::Scia),
    })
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
            BANCO_RUNNING.store(SCIA, Ordering::Release);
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

unsafe extern "C" fn choose_scia() -> u32 {
    unsafe { menu_choice(0) }
}

unsafe extern "C" fn choose_orbital() -> u32 {
    unsafe { menu_choice(1) }
}

unsafe extern "C" fn choose_corodelay() -> u32 {
    unsafe { menu_choice(2) }
}

unsafe extern "C" fn choose_stock() -> u32 {
    unsafe { menu_choice(3) }
}

unsafe extern "C" fn choose_all() -> u32 {
    unsafe { menu_choice(4) }
}
