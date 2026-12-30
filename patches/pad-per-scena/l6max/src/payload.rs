//! Pad Extended (pacchetto pad-per-scena): sound pads that follow the
//! scenes, with fades and a play/pause mode.
//!
//! - Each mixer scene keeps its four pad files, levels and modes. Holding
//!   SCENE to save the scene stores them; recalling the scene puts them back.
//! - Changing scene can stop the pads at once, fade them out, or fade them
//!   out and start the new sample with a fade in ("sfuma e riparti").
//! - Fade in and fade out on the pads, set from the page for all pads or
//!   for one, and saved with each scene.
//! - EFX send for each pad (0.6), saved with each scene: the pad goes into the
//!   effect selected on the mixer, as the channels do.
//! - One list of samples for the four pads (0.9, files.rs): the common folder
//!   SOUND_PAD/COMUNE and the four pad folders together.
//! - Page "Pad EFX e fade" (0.9): the channel encoders set the EFX sends and
//!   the fades.
//! - "Uno alla volta" (1.0): starting a pad sends the one that plays away with
//!   its fade out, a Pausa pad into its pause, the others to a stop.
//! - "Pausa" mode (0.8; in the stock Play Mode menu since 0.9): press starts; the next press pauses at once; the
//!   release of the press after that resumes from the same point (with the
//!   fades). Holding the pad 1.3 s, playing or paused, stops and rewinds it
//!   while it is still held; no repeat at the end.
//!
//! The pad renderer already multiplies every sample by a per-pad envelope
//! with a per-sample step (the stock 4 ms stop ramp); this patch drives that
//! envelope and, from the start of the live mixer (right after the pads are
//! rendered), finishes fades and holds paused pads in place.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicPtr, AtomicU32, Ordering::*};

use crate::firmware::rec_mode;
use crate::rust::config::{Config, ConfigError};
use crate::rust::prelude::*;

#[path = "table.rs"]
mod table;
#[path = "files.rs"]
mod files;
#[path = "play_mode.rs"]
mod play_mode;
#[path = "../../../comune/page.rs"]
mod page;
#[path = "../../../comune/pad_ask.rs"]
mod pad_ask;
use pad_ask::{Ask, Report};

config_keys! {
    namespace "pad-per-scena";
    ENABLED: bool = { id: 1, schema: 1, default: true };
    FADE_IN_MS: u32 = { id: 2, schema: 1, default: 0 };
    FADE_OUT_MS: u32 = { id: 3, schema: 1, default: 0 };
    SCENE_CHANGE: u32 = { id: 4, schema: 1, default: 0 };
    PAUSE_MASK: u32 = { id: 5, schema: 1, default: 0 };
    // 0.6: per pad, fade in and out in tens of ms ((in << 16) | out);
    // all ones = the fades of all pads (FADE_IN_MS / FADE_OUT_MS).
    PAD_FADES_1: u32 = { id: 6, schema: 1, default: 0xffff_ffff };
    PAD_FADES_2: u32 = { id: 7, schema: 1, default: 0xffff_ffff };
    PAD_FADES_3: u32 = { id: 8, schema: 1, default: 0xffff_ffff };
    PAD_FADES_4: u32 = { id: 9, schema: 1, default: 0xffff_ffff };
    // 0.6: EFX send of pads 1-4, one byte each (0-100 %), pad 1 lowest.
    PAD_SENDS: u32 = { id: 10, schema: 1, default: 0 };
    // 1.0: one pad at a time.
    PAD_ALONE: bool = { id: 11, schema: 1, default: false };
}

menu_items! {
    SOUND_PAD => "Pad per scena" => submenu(open_enabled);
    SUBMENU => "Acceso" => action(scene_on);
    SUBMENU => "Spento" => action(scene_off);
    SOUND_PAD => "Pad al cambio" => submenu(open_change);
    SUBMENU => "Ferma" => action(change_stop);
    SUBMENU => "Sfuma" => action(change_fade);
    SUBMENU => "Sfuma e riparti" => action(change_restart);
    SOUND_PAD => "Pad EFX e fade" => action(open_page);
    SOUND_PAD => "Pad insieme" => submenu(open_alone);
    SUBMENU => "Normale" => action(alone_off);
    SUBMENU => "Uno alla volta" => action(alone_on);
    TEXT => "Pausa" => info;
}

const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

pub(crate) const PADS: usize = 4;
const BLOCK: f32 = 64.0;
/// A press held this long (ms) stops and rewinds a Pausa pad.
const LONG_PRESS_TICKS: u32 = 1300;
// What a Pausa pad's held press did, in PRESS_KIND.
const PRESS_PAUSED: u32 = 2;
const PRESS_RESUMES: u32 = 3;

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
/// 0 = nothing pending, PRESS_PAUSED = the press paused the pad,
/// PRESS_RESUMES = the pad was paused and resumes on release. The audio hook
/// takes it back to 0 when the press becomes a long one.
#[unsafe(link_section = ".data.pad_per_scena")]
static PRESS_KIND: [AtomicU32; PADS] = [ZERO; PADS];
/// Cached preferences, so the audio hook never reads the settings.
#[unsafe(link_section = ".data.pad_per_scena")]
static FADE_IN: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.pad_per_scena")]
static FADE_OUT: AtomicU32 = ZERO;
#[unsafe(link_section = ".data.pad_per_scena")]
static PAUSE_PADS: AtomicU32 = ZERO;
/// 0.6: fades (ms) and EFX send (0-100 %) of each pad, as they are now.
#[unsafe(link_section = ".data.pad_per_scena")]
static PAD_IN: [AtomicU32; PADS] = [ZERO; PADS];
#[unsafe(link_section = ".data.pad_per_scena")]
static PAD_OUT: [AtomicU32; PADS] = [ZERO; PADS];
#[unsafe(link_section = ".data.pad_per_scena")]
static PAD_SEND: [AtomicU32; PADS] = [ZERO; PADS];
/// 1.0: nonzero = one pad at a time.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.pad_per_scena")]
pub static PADS_ALONE: AtomicU32 = ZERO;
/// Whose fades the page sets: 0 = all pads, 1-4 = that pad.
#[unsafe(link_section = ".data.pad_per_scena")]
static TARGET: AtomicU32 = ZERO;
/// Set when the pads of a live block are rendered; the effect stream takes it.
#[unsafe(link_section = ".data.pad_per_scena")]
static SEND_READY: AtomicU32 = ZERO;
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
    (ms * (unsafe { pad_mixer_rate() } / 100) / 10).max(1) as f32
}

fn phase(pad: usize) -> u32 {
    PHASE.get(pad).map_or(NORMAL, |p| p.load(Acquire))
}
fn set_phase(pad: usize, v: u32) {
    if let Some(p) = PHASE.get(pad) {
        p.store(v, Release);
    }
}

pub(crate) fn fade_in_ms(pad: usize) -> u32 {
    PAD_IN.get(pad).map_or(0, |v| v.load(Relaxed))
}
pub(crate) fn fade_out_ms(pad: usize) -> u32 {
    PAD_OUT.get(pad).map_or(0, |v| v.load(Relaxed))
}
pub(crate) fn send_percent(pad: usize) -> u32 {
    PAD_SEND.get(pad).map_or(0, |v| v.load(Relaxed))
}

/// Fade the pad out from where its envelope is now.
fn start_fade_out(pad: usize, then: u32) {
    let ms = fade_out_ms(pad);
    // No fade out set: a short ramp (~1.3 ms) instead of a click.
    let length = if ms == 0 { BLOCK } else { frames(ms) };
    let level = env(pad).max(0.001);
    set_step(pad, -level / length);
    set_phase(pad, then);
}

/// Bring the pad in from silence (start of a sample).
fn start_fade_in(pad: usize) {
    let ms = fade_in_ms(pad);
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
    let ms = fade_in_ms(pad);
    let level = env(pad).max(0.0);
    if ms == 0 {
        set_step(pad, ((1.0 - level) / BLOCK).max(0.0));
        set_phase(pad, LANDING);
    } else {
        set_step(pad, ((1.0 - level) / frames(ms)).max(0.0));
        set_phase(pad, FADING_IN);
    }
}

/// One at a time: `pad` starts (or resumes), whatever else plays leaves.
fn send_others_away(pad: usize) {
    if PADS_ALONE.load(Relaxed) == 0 {
        return;
    }
    for other in 0..PADS {
        if other == pad || state(other) == 0 {
            continue;
        }
        let current = phase(other);
        if paused_mode(other) {
            if current != PAUSED && current != FADING_TO_PAUSE && current != FADING_TO_STOP {
                start_fade_out(other, FADING_TO_PAUSE);
            }
        } else if current != FADING_TO_STOP {
            start_fade_out(other, FADING_TO_STOP);
        }
    }
}

/// Audio task: a Pausa press held long enough stops and rewinds the pad
/// while the button is still down; its release then does nothing.
fn long_press(pad: usize) {
    let (Some(kind), Some(tick)) = (PRESS_KIND.get(pad), PRESS_TICK.get(pad)) else {
        return;
    };
    let pending = kind.load(Acquire);
    if pending == 0
        || unsafe { xTickCount.read() }.wrapping_sub(tick.load(Relaxed)) < LONG_PRESS_TICKS
        || kind.compare_exchange(pending, 0, AcqRel, Acquire).is_err()
        || state(pad) == 0
    {
        return;
    }
    match phase(pad) {
        PAUSED => {
            set_step(pad, 0.0);
            set_state(pad, 0);
            set_phase(pad, NORMAL);
        }
        // Still going down to the pause: the same fade ends in the stop.
        FADING_TO_PAUSE => set_phase(pad, FADING_TO_STOP),
        FADING_TO_STOP => {}
        _ => start_fade_out(pad, FADING_TO_STOP),
    }
}

/// Audio task, once per 64-frame block, after the pads are rendered and
/// before the mixer uses them.
#[function_entry_hook(dsp_live_frame_mixer)]
unsafe fn pad_extended_block() {
    for pad in 0..PADS {
        long_press(pad);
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
    SEND_READY.store(1, Release);
    hook_continue()
}

/// Audio task, right before the effect stream copies the mixer's EFX send
/// bus into the effect: add each pad, at its send, to the bus. Once per live
/// block (the stream helper is also used by an offline path).
#[function_entry_hook(dsp_stream_callback)]
unsafe fn pad_extended_send() {
    if SEND_READY.swap(0, AcqRel) != 0 {
        let mut gains = [0.0f32; PADS];
        let mut any = false;
        for (pad, gain) in gains.iter_mut().enumerate() {
            let percent = send_percent(pad);
            if percent != 0 && state(pad) != 0 {
                // Mono bus: half of left plus right, so 100 % keeps the level.
                *gain = percent.min(100) as f32 * 0.005;
                any = true;
            }
        }
        if any {
            let planes = dsp_pad_planes.address() as *const f32;
            let bus = dsp_effect_send_bus.address() as *mut f32;
            for frame in 0..64 {
                let mut sum = 0.0f32;
                for (pad, &gain) in gains.iter().enumerate() {
                    if gain != 0.0 {
                        let left = unsafe { planes.add(pad * 128 + frame).read_volatile() };
                        let right = unsafe { planes.add(pad * 128 + 64 + frame).read_volatile() };
                        sum += gain * (left + right);
                    }
                }
                unsafe {
                    let at = bus.add(frame);
                    at.write_volatile(at.read_volatile() + sum);
                }
            }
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
    for pad in 0..PADS {
        let packed = pad_fades_key(pad).read(&config).unwrap_or(u32::MAX);
        let (fade_in, fade_out) = if packed == u32::MAX {
            (FADE_IN.load(Relaxed), FADE_OUT.load(Relaxed))
        } else {
            (((packed >> 16) * 10).min(5000), ((packed & 0xffff) * 10).min(5000))
        };
        PAD_IN[pad].store(fade_in, Relaxed);
        PAD_OUT[pad].store(fade_out, Relaxed);
    }
    if let Ok(v) = PAD_SENDS.read(&config) {
        for pad in 0..PADS {
            PAD_SEND[pad].store(((v >> (8 * pad)) & 0xff).min(100), Relaxed);
        }
    }
    if let Ok(v) = PAD_ALONE.read(&config) {
        PADS_ALONE.store(u32::from(v), Relaxed);
    }
    CACHED.store(1, Release);
}

fn pad_fades_key(pad: usize) -> crate::rust::config::Preference<u32> {
    match pad {
        0 => PAD_FADES_1,
        1 => PAD_FADES_2,
        2 => PAD_FADES_3,
        _ => PAD_FADES_4,
    }
}

fn packed_fades(pad: usize) -> u32 {
    ((fade_in_ms(pad) / 10) << 16) | (fade_out_ms(pad) / 10)
}

fn packed_sends() -> u32 {
    (0..PADS).fold(0, |acc, pad| acc | (send_percent(pad).min(100) << (8 * pad)))
}

/// Recall of a scene (scene worker): the pad's fades and send, not saved as
/// the pad's own preference. `None` leaves the value as it is.
pub(crate) fn recall_pad_params(pad: usize, fade_in: Option<u32>, fade_out: Option<u32>, send: Option<u32>) {
    if pad >= PADS {
        return;
    }
    ensure_cache();
    if let Some(v) = fade_in {
        PAD_IN[pad].store(v.min(5000), Relaxed);
    }
    if let Some(v) = fade_out {
        PAD_OUT[pad].store(v.min(5000), Relaxed);
    }
    if let Some(v) = send {
        PAD_SEND[pad].store(v.min(100), Relaxed);
    }
}

pub(crate) fn alone() -> bool {
    ensure_cache();
    PADS_ALONE.load(Relaxed) != 0
}

/// Recall of a scene: as the fades, not saved as the preference.
pub(crate) fn recall_alone(on: bool) {
    ensure_cache();
    PADS_ALONE.store(u32::from(on), Relaxed);
}

fn set_alone(on: bool) -> bool {
    recall_alone(on);
    unsafe { Config::connect() }
        .and_then(|config| {
            PAD_ALONE.stage(&config, on)?;
            config.request_save()
        })
        .is_ok()
}

/// The page closed: fades and sends of every pad into the preferences.
fn save_pad_params() -> bool {
    unsafe { Config::connect() }
        .and_then(|config| {
            for pad in 0..PADS {
                pad_fades_key(pad).stage(&config, packed_fades(pad))?;
            }
            PAD_SENDS.stage(&config, packed_sends())?;
            PAD_ALONE.stage(&config, PADS_ALONE.load(Relaxed) != 0)?;
            config.request_save()
        })
        .is_ok()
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

unsafe extern "C" fn open_enabled() -> u32 {
    unsafe { menu_open_marked(u32::from(!enabled())) }
}
unsafe extern "C" fn open_change() -> u32 {
    unsafe { menu_open_marked(scene_change()) }
}
unsafe extern "C" fn open_alone() -> u32 {
    unsafe { menu_open_marked(u32::from(alone())) }
}

fn notify(ok: bool) -> u32 {
    unsafe { gui_notification_show(if ok { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

/// A preference, and keep it.
fn keep(stage: impl FnOnce(&Config) -> Result<(), ConfigError>) -> bool {
    unsafe { Config::connect() }
        .and_then(|config| {
            stage(&config)?;
            config.request_save()
        })
        .is_ok()
}

fn save_change(v: u32) -> u32 {
    notify(keep(|config| SCENE_CHANGE.stage(config, v)))
}

fn set_enabled(on: bool) -> u32 {
    notify(keep(|config| ENABLED.stage(config, on)))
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

// ---------------------------------------------------------------- page

const PAGES: usize = 1;
/// Fade times the encoders go through, in ms.
const FADES: [u32; 15] =
    [0, 20, 50, 100, 200, 300, 500, 750, 1000, 1500, 2000, 2500, 3000, 4000, 5000];

fn fade_step(ms: u32) -> u32 {
    FADES.iter().take_while(|&&f| f < ms).count().min(FADES.len() - 1) as u32
}

/// The pad whose fades the page shows (pad 1 for all of them).
fn shown_pad() -> usize {
    (TARGET.load(Relaxed) as usize).saturating_sub(1).min(PADS - 1)
}

fn page_row(_: usize, encoder: u32) -> u32 {
    match encoder {
        0..=3 => page::row(send_percent(encoder as usize), 100),
        4 => page::row(TARGET.load(Relaxed), PADS as u32),
        5 => page::row(fade_step(fade_in_ms(shown_pad())), FADES.len() as u32 - 1),
        6 => page::row(fade_step(fade_out_ms(shown_pad())), FADES.len() as u32 - 1),
        7 => page::row(PADS_ALONE.load(Relaxed), 1),
        _ => 0,
    }
}

fn target_text(text: page::Text) -> page::Text {
    match TARGET.load(Relaxed) {
        0 => text.put(b"TUTTI"),
        pad => text.put(b"PAD ").number(pad),
    }
}

fn fade_text(ms: u32) -> page::Text {
    let text = page::Text::new();
    if ms < 1000 {
        text.number(ms).put(b" ms")
    } else {
        text.number(ms / 1000).put(&[b'.', page::digit(ms / 100)]).put(b" s")
    }
}

fn page_turn(_: usize, encoder: u32, delta: i32) {
    match encoder {
        0..=3 => {
            let pad = encoder as usize;
            let percent = page::slide(send_percent(pad), delta.saturating_mul(2), 100);
            recall_pad_params(pad, None, None, Some(percent));
            let title = page::Text::new().put(b"EFX PAD ").number(encoder + 1);
            page::dialog(title.get(), page::Text::new().number(percent).put(b" %").get());
        }
        4 => {
            TARGET.store(page::choose(TARGET.load(Relaxed), delta, PADS as u32 + 1), Relaxed);
            page::dialog(b"FADE DI", target_text(page::Text::new()).get());
            // The fade rings follow the pad.
            unsafe { page::draw_rings() };
        }
        5 | 6 => {
            let shown = shown_pad();
            let now = if encoder == 5 { fade_in_ms(shown) } else { fade_out_ms(shown) };
            let step = page::choose(fade_step(now), delta, FADES.len() as u32);
            let ms = FADES.get(step as usize).copied().unwrap_or(0);
            let target = TARGET.load(Relaxed) as usize;
            for pad in 0..PADS {
                if target == 0 || target == pad + 1 {
                    if encoder == 5 {
                        recall_pad_params(pad, Some(ms), None, None);
                    } else {
                        recall_pad_params(pad, None, Some(ms), None);
                    }
                }
            }
            let title = page::Text::new().put(if encoder == 5 { b"FADE IN " } else { b"FADE OUT " });
            page::dialog(target_text(title).get(), fade_text(ms).get());
        }
        _ => {
            recall_alone(delta > 0);
            page::dialog(b"PAD INSIEME", if delta > 0 { b"UNO ALLA V." } else { b"NORMALE" });
        }
    }
}

fn page_touch() {}

fn stock_ring(_: u32) {}

fn page_closed() {
    save_pad_params();
}

unsafe extern "C" fn open_page() -> u32 {
    ensure_cache();
    unsafe { page::open(0) };
    page::dialog(b"PAD", b"EFX E FADE");
    0
}

macro_rules! actions {
    ($($name:ident => $body:expr;)*) => {
        $(unsafe extern "C" fn $name() -> u32 { $body })*
    };
}

actions! {
    scene_on => set_enabled(true);
    scene_off => set_enabled(false);
    alone_off => notify(set_alone(false));
    alone_on => notify(set_alone(true));
    change_stop => save_change(CHANGE_STOP);
    change_fade => save_change(CHANGE_FADE);
    change_restart => save_change(CHANGE_RESTART);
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
        send_others_away(index);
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
            && fade_out_ms(index) != 0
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
    // With GRANA's layers on the pads the button is not the pad's.
    let mut ask = [pad, event, 0];
    unsafe { mixer_apply_channel_parameter(page::DIALOG_MAGIC, 0x103, 0, ask.as_mut_ptr() as u32 as i32, 0) };
    if unsafe { (&raw const ask[2]).read_volatile() } != 0 {
        return hook_done();
    }
    ensure_cache();
    let index = pad as usize;
    if let (true, Some(tick), Some(kind)) =
        (index < PADS && paused_mode(index), PRESS_TICK.get(index), PRESS_KIND.get(index))
    {
        let now = unsafe { xTickCount.read() };
        match event {
            1 => {
                if state(index) == 0 {
                    kind.store(0, Release);
                    IN_EVENT.fetch_add(1, AcqRel);
                    let action = hook_continue(pad, arg, event);
                    IN_EVENT.fetch_sub(1, AcqRel);
                    return action;
                }
                tick.store(now, Relaxed);
                let current = phase(index);
                if current == PAUSED || current == FADING_TO_PAUSE {
                    kind.store(PRESS_RESUMES, Release);
                } else {
                    start_fade_out(index, FADING_TO_PAUSE);
                    kind.store(PRESS_PAUSED, Release);
                }
            }
            0 => {
                if kind.swap(0, AcqRel) == PRESS_RESUMES && state(index) != 0 {
                    start_fade_in_from_here(index);
                    send_others_away(index);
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

/// The scene the pads belong to: recalled or saved last.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".data.pad_per_scena")]
pub static PAD_SCENE: AtomicU32 = AtomicU32::new(u32::MAX);

/// Before a save: the scene in force, or none.
fn scene_in_force() -> Option<u32> {
    let mine = PAD_SCENE.load(Acquire);
    let scene = if (mine as usize) < table::SCENES { mine } else { unsafe { mixer_current_scene() } };
    ((scene as usize) < table::SCENES).then_some(scene)
}

#[function_entry_hook(scene_recall)]
pub unsafe fn pad_per_scena_recall(index: u32) -> i32 {
    // The stock recall runs first; then the pads follow the scene.
    let action = hook_continue(index);
    let result = match &action {
        crate::rust::EntryHookAction::Continue(v) | crate::rust::EntryHookAction::Done(v) => *v,
    };
    if result == 0 && (index as usize) < table::SCENES && enabled() && unsafe { fs_ready() } != 0 {
        ensure_cache();
        PAD_SCENE.store(index, Release);
        unsafe { wake_worker(index) };
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn pad_per_scena_save(index: u32) {
    let before = scene_in_force();
    let action = hook_continue(index);
    if (index as usize) < table::SCENES && enabled() && unsafe { fs_ready() } != 0 {
        PAD_SCENE.store(index, Release);
        match before {
            // Saved over another scene (1.0.1): the mixer is copied, the pads
            // of that scene stay its own, and come on with it.
            // Right after power-on none is in force (1.6): a scene with pads of its
            // own keeps them, too.
            scene if scene.map_or_else(|| unsafe { table::has_pads(index as usize) }, |scene| scene != index) => {
                let title = [b'P', b'A', b'D', b' ', b'S', b'C', b'E', b'N', b'A', b' ', b'A' + index as u8];
                page::dialog(&title, b"NON COPIATI");
                ensure_cache();
                unsafe { wake_worker(index) };
            }
            _ => unsafe { table::remember(index as usize) },
        }
    }
    action
}

/// The pads change on a worker task, so fades never block the panel.
unsafe fn wake_worker(scene: u32) {
    PENDING_SCENE.store(scene, Release);
    if !unsafe { wake() } {
        // No task: change the pads here, without fades.
        unsafe { table::switch(scene as usize, CHANGE_STOP) };
    }
}

/// False if there is no worker.
unsafe fn wake() -> bool {
    let mut wake = WAKE.load(Acquire);
    if wake.is_null() {
        let Some(semaphore) = (unsafe { Semaphore::new_empty() }) else { return false };
        wake = unsafe { core::mem::transmute::<Semaphore, *mut u8>(semaphore) };
        WAKE.store(wake, Release);
        if unsafe { spawn_task(worker, c"PadScena", 1024, core::ptr::null_mut(), 10) }.is_err() {
            WAKE.store(core::ptr::null_mut(), Release);
            return false;
        }
    }
    let semaphore = unsafe { core::mem::transmute::<*mut u8, Semaphore>(wake) };
    unsafe { semaphore.give() };
    core::mem::forget(semaphore);
    true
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
        if MAIL_STATE.compare_exchange(POSTED, WORKING, AcqRel, Acquire).is_ok() {
            ensure_cache();
            unsafe { table::answer(&mut *core::ptr::addr_of_mut!(MAIL)) };
            MAIL_STATE.store(ANSWERED, Release);
        }
    }
}

// ---------------------------------------------------------------- the editor

/// What the editor asked last (`comune/pad_ask.rs`), and how far it is.
#[unsafe(link_section = ".data.pad_per_scena")]
static mut MAIL: Ask = Ask::NEW;
#[unsafe(link_section = ".data.pad_per_scena")]
static MAIL_STATE: AtomicU32 = ZERO;
const FREE: u32 = 0;
const WORKING: u32 = 1;
const POSTED: u32 = 2;
const ANSWERED: u32 = 3;

#[function_entry_hook(mixer_apply_channel_parameter)]
unsafe fn pad_editor(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) {
    if channel != page::DIALOG_MAGIC || mode != pad_ask::PADS || absolute != 0 {
        return hook_continue(channel, mode, absolute, delta, value);
    }
    ensure_cache();
    unsafe {
        match value {
            pad_ask::REPORT => report(&mut *(delta as *mut Report)),
            pad_ask::POST => {
                let ask = delta as *mut Ask;
                let free = MAIL_STATE.compare_exchange(FREE, WORKING, AcqRel, Acquire).is_ok();
                if free {
                    core::ptr::addr_of_mut!(MAIL).write(ask.read());
                    MAIL_STATE.store(POSTED, Release);
                    if !wake() {
                        MAIL_STATE.store(FREE, Release);
                    }
                }
                (&raw mut (*ask).done).write_volatile(u32::from(free));
            }
            pad_ask::COLLECT => {
                let ask = delta as *mut Ask;
                let ready = MAIL_STATE.load(Acquire) == ANSWERED;
                if ready {
                    ask.write(core::ptr::addr_of!(MAIL).read());
                    MAIL_STATE.store(FREE, Release);
                }
                (&raw mut (*ask).done).write_volatile(u32::from(ready));
            }
            _ => {
                let [option, value] = (delta as *const [u32; 2]).read();
                set_option(option, value);
            }
        }
    }
    hook_done()
}

unsafe fn set_option(option: u32, value: u32) {
    let pad = option.wrapping_sub(pad_ask::PLAY);
    match option {
        pad_ask::FOLLOW_SCENES => {
            keep(|config| ENABLED.stage(config, value != 0));
        }
        pad_ask::CHANGE => {
            keep(|config| SCENE_CHANGE.stage(config, value.min(CHANGE_RESTART)));
        }
        pad_ask::ALONE_NOW => {
            set_alone(value != 0);
        }
        _ if pad >= PADS as u32 => {}
        _ if value != 0 => unsafe { sound_pad_play(pad, 0) },
        // As its button does, with the fade.
        _ => {
            IN_EVENT.fetch_add(1, AcqRel);
            unsafe { sound_pad_stop(pad) };
            IN_EVENT.fetch_sub(1, AcqRel);
        }
    }
}

unsafe fn report(out: &mut Report) {
    let card = u32::from(unsafe { fs_ready() } != 0) | u32::from(unsafe { rec_mode.read() } != 0) << 1;
    let mut out = out.iter_mut();
    let mut put = |value: u32| {
        if let Some(to) = out.next() {
            *to = value as u8;
        }
    };
    [u32::from(enabled()), scene_change(), PADS_ALONE.load(Relaxed), scene_in_force().unwrap_or(pad_ask::NOW), card]
        .into_iter()
        .for_each(&mut put);
    for pad in 0..PADS {
        put(if state(pad) == 0 { 0 } else { 1 + u32::from(phase(pad) == PAUSED) });
    }
    for scene in 0..table::SCENES {
        put(u32::from(table::alone_of(scene)));
    }
    let mut mark = files::count() as u32;
    for pad in 0..PADS {
        put(u32::from(unsafe { sound_pad_level(pad as u32) }));
        put(if paused_mode(pad) { 3 } else { u32::from(unsafe { sound_pad_mode(pad as u32) }) });
        for value in [fade_in_ms(pad), fade_out_ms(pad)] {
            put(value);
            put(value >> 8);
        }
        put(send_percent(pad));
        let path = unsafe { sound_pad_settings_path(pad as u32) };
        for n in 0..table::len16(path) {
            mark = (mark ^ u32::from(unsafe { *path.add(n) })).wrapping_mul(0x0100_0193);
        }
        mark = mark.wrapping_mul(0x0100_0193);
    }
    for mark in [table::MARK.load(Relaxed), mark ^ mark >> 16] {
        put(mark);
        put(mark >> 8);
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
    let longest = (0..PADS).filter(|pad| mask & (1 << pad) != 0).map(fade_out_ms).max().unwrap_or(0);
    let limit = longest + 300;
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
