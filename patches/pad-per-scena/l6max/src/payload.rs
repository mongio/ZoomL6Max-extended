//! Pad Extended (pacchetto pad-per-scena): sound pads that follow the
//! scenes, with fades and a play/pause mode.
//!
//! - Each mixer scene keeps its four pad files, levels and modes. Holding
//!   SCENE to save the scene stores them; recalling the scene puts them back.
//! - Changing scene can stop the pads at once, fade them out, or fade them
//!   out and start the new sample with a fade in ("sfuma e riparti").
//! - Fade in and fade out on the pads, set from the Sound Pad menu.
//! - "Pausa" mode: press starts, a short press pauses and resumes from the
//!   same point (with the fades), a long press stops; no repeat at the end.
//!
//! The pad renderer already multiplies every sample by a per-pad envelope
//! with a per-sample step (the stock 4 ms stop ramp); this patch drives that
//! envelope and, from the start of the live mixer (right after the pads are
//! rendered), finishes fades and holds paused pads in place.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicPtr, AtomicU32, Ordering::*};

use crate::rust::config::Config;
use crate::rust::prelude::*;

#[path = "table.rs"]
mod table;

config_keys! {
    namespace "pad-per-scena";
    ENABLED: bool = { id: 1, schema: 1, default: true };
    FADE_IN_MS: u32 = { id: 2, schema: 1, default: 0 };
    FADE_OUT_MS: u32 = { id: 3, schema: 1, default: 0 };
    SCENE_CHANGE: u32 = { id: 4, schema: 1, default: 0 };
    PAUSE_MASK: u32 = { id: 5, schema: 1, default: 0 };
}

menu_items! {
    SOUND_PAD => "Pad per scena" => submenu;
    SUBMENU => "Acceso" => action(scene_on);
    SUBMENU => "Spento" => action(scene_off);
    SUBMENU => "Cambio: ferma" => action(change_stop);
    SUBMENU => "Cambio: sfuma" => action(change_fade);
    SUBMENU => "Cambio: sfuma e riparti" => action(change_restart);
    SOUND_PAD => "Fade pad" => submenu;
    SUBMENU => "Fade in 0" => action(fade_in_0);
    SUBMENU => "Fade in 20 ms" => action(fade_in_20);
    SUBMENU => "Fade in 100 ms" => action(fade_in_100);
    SUBMENU => "Fade in 300 ms" => action(fade_in_300);
    SUBMENU => "Fade in 1 s" => action(fade_in_1000);
    SUBMENU => "Fade in 2 s" => action(fade_in_2000);
    SUBMENU => "Fade out 0" => action(fade_out_0);
    SUBMENU => "Fade out 20 ms" => action(fade_out_20);
    SUBMENU => "Fade out 100 ms" => action(fade_out_100);
    SUBMENU => "Fade out 300 ms" => action(fade_out_300);
    SUBMENU => "Fade out 1 s" => action(fade_out_1000);
    SUBMENU => "Fade out 2 s" => action(fade_out_2000);
    SOUND_PAD => "Modo Pausa" => submenu;
    SUBMENU => "Pad 1 Pausa" => action(pause_1_on);
    SUBMENU => "Pad 1 normale" => action(pause_1_off);
    SUBMENU => "Pad 2 Pausa" => action(pause_2_on);
    SUBMENU => "Pad 2 normale" => action(pause_2_off);
    SUBMENU => "Pad 3 Pausa" => action(pause_3_on);
    SUBMENU => "Pad 3 normale" => action(pause_3_off);
    SUBMENU => "Pad 4 Pausa" => action(pause_4_on);
    SUBMENU => "Pad 4 normale" => action(pause_4_off);
}

const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

pub(crate) const PADS: usize = 4;
const BLOCK: f32 = 64.0;
const RATE_PER_MS: u32 = 48;
/// A press held this long (ms) stops a Pausa pad.
const LONG_PRESS_TICKS: u32 = 600;

// Scene change behaviour.
pub(crate) const CHANGE_STOP: u32 = 0;
pub(crate) const CHANGE_FADE: u32 = 1;
pub(crate) const CHANGE_RESTART: u32 = 2;

// Per-pad phases, driven from task context and finished in the audio hook.
const NORMAL: u32 = 0;
const FADING_IN: u32 = 1;
const LANDING: u32 = 2;
const FADING_TO_STOP: u32 = 3;
const FADING_TO_PAUSE: u32 = 4;
const PAUSED: u32 = 5;

#[allow(clippy::declare_interior_mutable_const)]
const ZERO: AtomicU32 = AtomicU32::new(0);

#[unsafe(link_section = ".data.pad_per_scena")]
static PHASE: [AtomicU32; PADS] = [ZERO; PADS];
#[unsafe(link_section = ".data.pad_per_scena")]
static SAVED_INDEX: [AtomicU32; PADS] = [ZERO; PADS];
#[unsafe(link_section = ".data.pad_per_scena")]
static SAVED_FRAME: [AtomicU32; PADS] = [ZERO; PADS];
#[unsafe(link_section = ".data.pad_per_scena")]
static PRESS_TICK: [AtomicU32; PADS] = [ZERO; PADS];
/// 1 = the press started the pad, 2 = the press was taken for pause/stop.
#[unsafe(link_section = ".data.pad_per_scena")]
static PRESS_KIND: [AtomicU32; PADS] = [ZERO; PADS];
/// Cached preferences, so the audio hook never reads the settings.
#[unsafe(link_section = ".data.pad_per_scena")]
static FADE_IN: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.pad_per_scena")]
static FADE_OUT: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.pad_per_scena")]
static PAUSE_PADS: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.pad_per_scena")]
static CACHED: AtomicU32 = ZERO;
/// Nonzero while a pad button event, or a pad start, runs the stock code.
#[unsafe(link_section = ".data.pad_per_scena")]
static IN_EVENT: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.pad_per_scena")]
static IN_PLAY: AtomicU32 = ZERO;
// Scene worker.
#[unsafe(link_section = ".data.pad_per_scena")]
static WAKE: AtomicPtr<u8> = AtomicPtr::new(core::ptr::null_mut());
#[unsafe(link_section = ".data.pad_per_scena")]
static PENDING_SCENE: AtomicU32 = AtomicU32::new(u32::MAX);

// ---------------------------------------------------------------- players

const PLAYERS: usize = 0x2001_4b6c;

fn player(pad: usize) -> *mut u8 {
    // Pad players in OCRAM (sound_pad_players in the API).
    (PLAYERS + pad * 0x48) as *mut u8
}
fn state(pad: usize) -> u32 {
    unsafe { player(pad).cast::<u32>().read_volatile() }
}
fn set_state(pad: usize, v: u32) {
    unsafe { player(pad).cast::<u32>().write_volatile(v) }
}
fn word(pad: usize, offset: usize) -> u32 {
    unsafe { player(pad).add(offset).cast::<u32>().read_volatile() }
}
fn set_word(pad: usize, offset: usize, v: u32) {
    unsafe { player(pad).add(offset).cast::<u32>().write_volatile(v) }
}
fn env(pad: usize) -> f32 {
    unsafe { player(pad).add(0x24).cast::<f32>().read_volatile() }
}
fn step(pad: usize) -> f32 {
    unsafe { player(pad).add(0x28).cast::<f32>().read_volatile() }
}
fn set_env(pad: usize, v: f32) {
    unsafe { player(pad).add(0x24).cast::<f32>().write_volatile(v) }
}
fn set_step(pad: usize, v: f32) {
    unsafe { player(pad).add(0x28).cast::<f32>().write_volatile(v) }
}

fn frames(ms: u32) -> f32 {
    (ms * RATE_PER_MS).max(1) as f32
}

fn phase(pad: usize) -> u32 {
    PHASE.get(pad).map_or(NORMAL, |p| p.load(Acquire))
}
fn set_phase(pad: usize, v: u32) {
    if let Some(p) = PHASE.get(pad) {
        p.store(v, Release);
    }
}

/// Fade the pad out from where its envelope is now.
fn start_fade_out(pad: usize, then: u32) {
    let ms = FADE_OUT.load(Relaxed);
    // No fade out set: a short ramp (~1.3 ms) instead of a click.
    let length = if ms == 0 { BLOCK } else { frames(ms) };
    let level = env(pad).max(0.001);
    set_step(pad, -level / length);
    set_phase(pad, then);
}

/// Bring the pad in from silence (start of a sample).
fn start_fade_in(pad: usize) {
    let ms = FADE_IN.load(Relaxed);
    if ms == 0 {
        set_env(pad, 1.0);
        set_step(pad, 0.0);
        set_phase(pad, NORMAL);
    } else {
        set_env(pad, 0.0);
        set_step(pad, 1.0 / frames(ms));
        set_phase(pad, FADING_IN);
    }
}

/// Resume: fade in from the current envelope without moving the position.
fn start_fade_in_from_here(pad: usize) {
    let ms = FADE_IN.load(Relaxed);
    let level = env(pad).max(0.0);
    if ms == 0 {
        set_step(pad, ((1.0 - level) / BLOCK).max(0.0));
        set_phase(pad, LANDING);
    } else {
        set_step(pad, ((1.0 - level) / frames(ms)).max(0.0));
        set_phase(pad, FADING_IN);
    }
}

/// Audio task, once per 64-frame block, after the pads are rendered and
/// before the mixer uses them.
#[function_entry_hook(dsp_live_frame_mixer)]
unsafe fn pad_extended_block() {
    for pad in 0..PADS {
        let current = phase(pad);
        if current == NORMAL {
            continue;
        }
        if state(pad) == 0 {
            // Stopped meanwhile (end of the file, stock stop): back to normal.
            set_step(pad, 0.0);
            set_phase(pad, NORMAL);
            continue;
        }
        let level = env(pad);
        match current {
            FADING_IN => {
                // The renderer adds the step per sample and only clamps at
                // 0: land exactly on 1 over the next block.
                if level + step(pad) * BLOCK >= 1.0 {
                    set_step(pad, ((1.0 - level) / BLOCK).max(0.0));
                    set_phase(pad, LANDING);
                }
            }
            LANDING => {
                set_env(pad, 1.0);
                set_step(pad, 0.0);
                set_phase(pad, NORMAL);
            }
            FADING_TO_STOP => {
                if level <= 0.0 {
                    set_step(pad, 0.0);
                    set_state(pad, 0);
                    set_phase(pad, NORMAL);
                }
            }
            FADING_TO_PAUSE => {
                if level <= 0.0 {
                    set_step(pad, 0.0);
                    if let (Some(i), Some(f)) = (SAVED_INDEX.get(pad), SAVED_FRAME.get(pad)) {
                        i.store(word(pad, 0x10), Relaxed);
                        f.store(word(pad, 0x18), Relaxed);
                    }
                    set_phase(pad, PAUSED);
                }
            }
            PAUSED => {
                // Hold the read position: the block just rendered was silent.
                if let (Some(i), Some(f)) = (SAVED_INDEX.get(pad), SAVED_FRAME.get(pad)) {
                    set_word(pad, 0x10, i.load(Relaxed));
                    set_word(pad, 0x18, f.load(Relaxed));
                }
            }
            _ => set_phase(pad, NORMAL),
        }
    }
    hook_continue()
}

// ---------------------------------------------------------------- preferences

fn refresh_cache() {
    let Ok(config) = (unsafe { Config::connect() }) else { return };
    if let Ok(v) = FADE_IN_MS.read(&config) {
        FADE_IN.store(v.min(5000), Relaxed);
    }
    if let Ok(v) = FADE_OUT_MS.read(&config) {
        FADE_OUT.store(v.min(5000), Relaxed);
    }
    if let Ok(v) = PAUSE_MASK.read(&config) {
        PAUSE_PADS.store(v & 0xf, Relaxed);
    }
    CACHED.store(1, Release);
}

fn ensure_cache() {
    if CACHED.load(Acquire) == 0 {
        refresh_cache();
    }
}

pub(crate) fn enabled() -> bool {
    unsafe { Config::connect() }
        .and_then(|config| ENABLED.read(&config))
        .unwrap_or(true)
}

pub(crate) fn scene_change() -> u32 {
    unsafe { Config::connect() }
        .and_then(|config| SCENE_CHANGE.read(&config))
        .unwrap_or(CHANGE_STOP)
}

fn notify(ok: bool) -> u32 {
    unsafe { gui_notification_show(if ok { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

fn save_fade_in(v: u32) -> u32 {
    let result = unsafe { Config::connect() }.and_then(|config| {
        FADE_IN_MS.stage(&config, v)?;
        config.request_save()
    });
    refresh_cache();
    notify(result.is_ok())
}

fn save_fade_out(v: u32) -> u32 {
    let result = unsafe { Config::connect() }.and_then(|config| {
        FADE_OUT_MS.stage(&config, v)?;
        config.request_save()
    });
    refresh_cache();
    notify(result.is_ok())
}

fn save_change(v: u32) -> u32 {
    let result = unsafe { Config::connect() }.and_then(|config| {
        SCENE_CHANGE.stage(&config, v)?;
        config.request_save()
    });
    notify(result.is_ok())
}

fn set_enabled(on: bool) -> u32 {
    let result = unsafe { Config::connect() }.and_then(|config| {
        ENABLED.stage(&config, on)?;
        config.request_save()
    });
    notify(result.is_ok())
}

/// Pausa mode needs the stock one-shot mode underneath.
pub(crate) fn set_pause(pad: usize, on: bool) -> bool {
    ensure_cache();
    let mask = PAUSE_PADS.load(Relaxed);
    let mask = if on { mask | 1 << pad } else { mask & !(1 << pad) };
    let saved = unsafe { Config::connect() }.and_then(|config| {
        PAUSE_MASK.stage(&config, mask)?;
        config.request_save()
    });
    PAUSE_PADS.store(mask, Relaxed);
    if on {
        unsafe { table::apply_mode(pad, 0) };
    }
    saved.is_ok()
}

pub(crate) fn paused_mode(pad: usize) -> bool {
    ensure_cache();
    PAUSE_PADS.load(Relaxed) & (1 << pad) != 0
}

macro_rules! actions {
    ($($name:ident => $body:expr;)*) => {
        $(unsafe extern "C" fn $name() -> u32 { $body })*
    };
}

actions! {
    scene_on => set_enabled(true);
    scene_off => set_enabled(false);
    change_stop => save_change(CHANGE_STOP);
    change_fade => save_change(CHANGE_FADE);
    change_restart => save_change(CHANGE_RESTART);
    fade_in_0 => save_fade_in(0);
    fade_in_20 => save_fade_in(20);
    fade_in_100 => save_fade_in(100);
    fade_in_300 => save_fade_in(300);
    fade_in_1000 => save_fade_in(1000);
    fade_in_2000 => save_fade_in(2000);
    fade_out_0 => save_fade_out(0);
    fade_out_20 => save_fade_out(20);
    fade_out_100 => save_fade_out(100);
    fade_out_300 => save_fade_out(300);
    fade_out_1000 => save_fade_out(1000);
    fade_out_2000 => save_fade_out(2000);
    pause_1_on => notify(set_pause(0, true));
    pause_1_off => notify(set_pause(0, false));
    pause_2_on => notify(set_pause(1, true));
    pause_2_off => notify(set_pause(1, false));
    pause_3_on => notify(set_pause(2, true));
    pause_3_off => notify(set_pause(2, false));
    pause_4_on => notify(set_pause(3, true));
    pause_4_off => notify(set_pause(3, false));
}

// ---------------------------------------------------------------- pad hooks

/// Every pad start: the stock code stops a playing pad first, quickly; then
/// the fade in begins.
#[function_entry_hook(sound_pad_play)]
unsafe fn pad_extended_play(pad: u32, arg: u32) {
    ensure_cache();
    IN_PLAY.fetch_add(1, AcqRel);
    set_phase(pad as usize, NORMAL);
    let action = hook_continue(pad, arg);
    IN_PLAY.fetch_sub(1, AcqRel);
    let index = pad as usize;
    if index < PADS && state(index) != 0 {
        start_fade_in(index);
    }
    action
}

/// Stops asked by a pad button fade out instead of cutting; the audio hook
/// clears the player when the envelope reaches zero. Other stops (pad start,
/// assignment, scene worker after its own fade) stay stock.
#[function_entry_hook(sound_pad_halt)]
unsafe fn pad_extended_halt(pad: u32) {
    let index = pad as usize;
    if index < PADS {
        let current = phase(index);
        let deferred = IN_EVENT.load(Acquire) != 0
            && IN_PLAY.load(Acquire) == 0
            && FADE_OUT.load(Relaxed) != 0
            && state(index) != 0
            && current != PAUSED;
        if deferred {
            if current != FADING_TO_STOP {
                start_fade_out(index, FADING_TO_STOP);
            }
            return hook_done();
        }
        set_phase(index, NORMAL);
    }
    hook_continue(pad)
}

/// Pad button events. Pausa pads are handled here; the others run stock
/// (with the fade out on their stops).
#[function_entry_hook(sound_pad_event)]
unsafe fn pad_extended_event(pad: u32, arg: u32, event: u32) {
    ensure_cache();
    let index = pad as usize;
    if let (true, Some(tick), Some(kind)) =
        (index < PADS && paused_mode(index), PRESS_TICK.get(index), PRESS_KIND.get(index))
    {
        let now = unsafe { xTickCount.read() };
        match event {
            1 => {
                if state(index) == 0 {
                    kind.store(1, Relaxed);
                    IN_EVENT.fetch_add(1, AcqRel);
                    let action = hook_continue(pad, arg, event);
                    IN_EVENT.fetch_sub(1, AcqRel);
                    return action;
                }
                tick.store(now, Relaxed);
                kind.store(2, Relaxed);
            }
            0 => {
                if kind.swap(0, Relaxed) == 2 {
                    let held = now.wrapping_sub(tick.load(Relaxed));
                    let current = phase(index);
                    if held >= LONG_PRESS_TICKS {
                        if current == PAUSED {
                            set_step(index, 0.0);
                            set_state(index, 0);
                            set_phase(index, NORMAL);
                        } else {
                            start_fade_out(index, FADING_TO_STOP);
                        }
                    } else if current == PAUSED || current == FADING_TO_PAUSE {
                        start_fade_in_from_here(index);
                    } else {
                        start_fade_out(index, FADING_TO_PAUSE);
                    }
                }
            }
            _ => {}
        }
        return hook_done();
    }
    IN_EVENT.fetch_add(1, AcqRel);
    let action = hook_continue(pad, arg, event);
    IN_EVENT.fetch_sub(1, AcqRel);
    action
}

// ---------------------------------------------------------------- scenes

#[function_entry_hook(scene_recall)]
pub unsafe fn pad_per_scena_recall(index: u32) -> i32 {
    // The stock recall runs first; then the pads follow the scene.
    let action = hook_continue(index);
    let result = match &action {
        crate::rust::EntryHookAction::Continue(v) | crate::rust::EntryHookAction::Done(v) => *v,
    };
    if result == 0 && (index as usize) < table::SCENES && enabled() && unsafe { fs_ready() } != 0 {
        ensure_cache();
        unsafe { wake_worker(index) };
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn pad_per_scena_save(index: u32) {
    let action = hook_continue(index);
    if (index as usize) < table::SCENES && enabled() && unsafe { fs_ready() } != 0 {
        unsafe { table::remember(index as usize) };
    }
    action
}

/// The pads change on a worker task, so fades never block the panel.
unsafe fn wake_worker(scene: u32) {
    PENDING_SCENE.store(scene, Release);
    let mut wake = WAKE.load(Acquire);
    if wake.is_null() {
        let Some(semaphore) = (unsafe { Semaphore::new_empty() }) else {
            unsafe { table::switch(scene as usize, CHANGE_STOP) };
            return;
        };
        wake = unsafe { core::mem::transmute::<Semaphore, *mut u8>(semaphore) };
        WAKE.store(wake, Release);
        if unsafe { spawn_task(worker, c"PadScena", 1024, core::ptr::null_mut(), 10) }.is_err() {
            WAKE.store(core::ptr::null_mut(), Release);
            // No task: change the pads here, without fades.
            unsafe { table::switch(scene as usize, CHANGE_STOP) };
            return;
        }
    }
    let semaphore = unsafe { core::mem::transmute::<*mut u8, Semaphore>(wake) };
    unsafe { semaphore.give() };
    core::mem::forget(semaphore);
}

unsafe extern "C" fn worker(_: *mut u8) {
    loop {
        let wake = WAKE.load(Acquire);
        let semaphore = unsafe { core::mem::transmute::<*mut u8, Semaphore>(wake) };
        let woke = unsafe { semaphore.take(u32::MAX) };
        core::mem::forget(semaphore);
        if !woke {
            continue;
        }
        let scene = PENDING_SCENE.swap(u32::MAX, AcqRel);
        if (scene as usize) < table::SCENES {
            unsafe { table::switch(scene as usize, scene_change()) };
        }
    }
}

// ---------------------------------------------------------------- for table.rs

pub(crate) fn pad_playing(pad: usize) -> bool {
    state(pad) != 0 && phase(pad) != PAUSED
}

/// Fade the listed pads out and wait (at most the fade plus a margin).
pub(crate) unsafe fn fade_out_and_wait(mask: u32) {
    if mask == 0 {
        return;
    }
    for pad in 0..PADS {
        if mask & (1 << pad) != 0 {
            start_fade_out(pad, FADING_TO_STOP);
        }
    }
    let limit = FADE_OUT.load(Relaxed) + 300;
    let mut waited = 0;
    while waited < limit {
        if (0..PADS).all(|pad| mask & (1 << pad) == 0 || state(pad) == 0) {
            return;
        }
        unsafe { task_delay(5) };
        waited += 5;
    }
}

pub(crate) unsafe fn wait_assignments(mask: u32) {
    let mut waited = 0;
    while waited < 3000 {
        let pending = unsafe { sound_pad_assignment_pending.read() };
        if pending.iter().enumerate().all(|(pad, &p)| mask & (1 << pad) == 0 || p == 0) {
            return;
        }
        unsafe { task_delay(10) };
        waited += 10;
    }
}
