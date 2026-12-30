//! Whose the encoders are. While the instrument has them, SUB MIX, EFX, AUX 2
//! and AUX 1 choose its page; the other buttons are the mixer's. On those TAP
//! gives the encoders to the mixer and back; on the others, and on EFX when
//! it is the mixer's, TAP is the usual one.
//!
//! The pages of the other patches (LFO, pads) and the effects' editor come
//! first: the instrument waits until they close. One of its buttons closes the
//! effects' editor and goes straight to its page.
//!
//! SUB MIX held goes to the instrument, as LEVEL to the sequencer: on if it was
//! out (the one used last), on its first page. Held longer on its own pages it
//! gives way to the other one.
//!
//! HIGH held opens and closes the LFOs' page (`lfo/`), pressed there it goes from one
//! to the other. FREQ held turns the channels' filters on and off (`filter/`); while they are on
//! its page is theirs, whoever has the others.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::text::{DIALOG_MAGIC, dialog};
use super::{FILTER_PAGE, LFO_PAGE, GRANA, INSTRUMENT, OCTO, ensure_task, last_used, name, start, filter, filter_ask, lfo, lfo_ask, lfo_page, grana, now, page_hold, page_hold_ms, page_look, page_mutes, page_of_mode, page_pattern, page_row, page_tap, page_turn, quiet, seq, seq_page, show_page, somebody, turn_page};
use crate::rust::prelude::*;

const TAP_LED: u32 = 33;
const MENU_TITLE_WIDGET: u32 = 7;
const MENU_TITLE_TEXT: u32 = 10;
const NONE: u32 = u32::MAX;
const EFX_MODE: u32 = 6;
const SUB_MIX: u32 = 7;

/// The instrument wants the encoders.
#[unsafe(link_section = ".data.octo")]
static OWN: AtomicU32 = AtomicU32::new(0);
/// The page of settings that is open, plus one.
#[unsafe(link_section = ".data.octo")]
static SETUP_OPEN: AtomicU32 = AtomicU32::new(0);
/// 0 = the mixer has the encoders, n = page n - 1.
#[unsafe(link_section = ".data.octo")]
static ACTIVE: AtomicU32 = AtomicU32::new(0);
/// What efx-loader was told last.
#[unsafe(link_section = ".data.octo")]
static TOLD: AtomicU32 = AtomicU32::new(0);
/// When the task last saw the effects' editor open (0 = never): on another
/// button's press efx-loader closes it before this patch is asked.
#[unsafe(link_section = ".data.octo")]
static EFFECT_OPEN: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static DRAWING: AtomicU32 = AtomicU32::new(0);
/// Values moved without the encoders: MIDI, a preset, the editor.
#[unsafe(link_section = ".data.octo")]
static STALE: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static STOCK_RING: [AtomicU32; 8] = [const { AtomicU32::new(NONE) }; 8];

/// Bits of efx-loader's note on the encoders.
const EFFECT: u32 = 1 << 8;
const OTHER: u32 = 1 | EFFECT;
const MINE: u32 = 2;
const TAP_MINE: u32 = 4;
/// The encoders are mine, TAP is the effect's.
const TAP_EFFECT: u32 = 16;

fn note() -> u32 {
    let mut state = 0u32;
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x101, 0, &raw mut state as usize as i32, 0) };
    unsafe { (&raw const state).read_volatile() }
}

fn others() -> bool {
    note() & OTHER != 0
}

fn tell(state: u32) {
    if TOLD.swap(state, AcqRel) != state {
        unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x100, 0, 0, state) };
    }
}

pub fn active() -> Option<usize> {
    (ACTIVE.load(Acquire) as usize).checked_sub(1)
}

/// The rings follow at the next step of the task.
pub fn stale() {
    STALE.store(1, Release);
}

pub fn recorder() -> bool {
    unsafe { current_window.read() == GUI_RECORDER_WINDOW }
}

/// Bring encoders, rings and light to who should have them now.
pub fn refresh() {
    if !somebody() && ACTIVE.load(Relaxed) == 0 && SETUP_OPEN.load(Relaxed) == 0 {
        if TOLD.load(Relaxed) != 0 && !others() {
            tell(0);
        }
        return;
    }
    let note = if recorder() { note() } else { 0 };
    if note & OTHER == EFFECT {
        EFFECT_OPEN.store(now().max(1), Relaxed);
    }
    if !recorder() {
        return change(None);
    }
    if note & OTHER != 0 {
        // Another page wrote its own note over ours.
        TOLD.store(0, Release);
        return change(None);
    }
    let mode = unsafe { mixer_parameter_mode() };
    let setup = SETUP_OPEN.load(Relaxed) as usize;
    let page = if setup != 0 {
        Some(setup - 1)
    } else if somebody() && (seq::open() || OWN.load(Relaxed) != 0 || mode == filter::MODE) {
        page_of_mode(mode)
    } else {
        None
    };
    tell(match page {
        Some(n) if !tap_here(n) => MINE | TAP_EFFECT,
        Some(_) => MINE,
        None if somebody() && tap_takes(mode) => TAP_MINE,
        None => 0,
    });
    change(page);
}

/// TAP and its lamp belong to the page: always, unless the sequencer leaves them
/// to the effect, as the filters do.
fn tap_here(page: usize) -> bool {
    page != FILTER_PAGE && (seq_page(page).is_none() || seq::tap_on())
}

fn effect_was_open() -> bool {
    let at = EFFECT_OPEN.swap(0, AcqRel);
    at != 0 && now().wrapping_sub(at) < 300
}

/// On these mixer pages TAP takes the encoders for the instrument.
fn tap_takes(mode: u32) -> bool {
    mode != EFX_MODE && mode != filter::MODE && page_of_mode(mode).is_some()
}

fn change(page: Option<usize>) {
    let to = page.map_or(0, |n| n as u32 + 1);
    let from = ACTIVE.swap(to, AcqRel);
    let stale = STALE.swap(0, AcqRel) != 0 && page.is_some() || page == Some(FILTER_PAGE) && filter::rings_moved();
    if from == to {
        mute_step(page);
        if !stale {
            return;
        }
    }
    for ring in 0..8u32 {
        match page {
            Some(n) => draw(ring, page_pattern(n), page_row(n, ring)),
            None => {
                let stock = STOCK_RING.get(ring as usize).map_or(NONE, |s| s.load(Relaxed));
                if stock != NONE {
                    draw(ring, stock >> 16, stock & 0xffff);
                }
            }
        }
    }
    // The sequencer's lights are not the instrument's, nor the filters', which
    // leave TAP's alone.
    let kind = |n: u32| match n.checked_sub(1) {
        None => 0,
        Some(n) if n as usize == FILTER_PAGE => 1,
        Some(n) => 2 + u32::from(seq_page(n as usize).is_some()),
    };
    let (before, after) = (kind(from), kind(to));
    if before != after {
        if before > 1 || after > 1 {
            unsafe { l6max_panel_led_value_store(TAP_LED, 0, if after > 1 { 0x10 } else { 0 }) };
            BEATING.store(1, Relaxed);
        }
        mute_lamps(to != 0);
    }
    mute_step(page);
}

fn draw(ring: u32, pattern: u32, row: u32) {
    DRAWING.store(1, Release);
    unsafe { l6max_encoder_ring_pattern_apply(ring, pattern, row) };
    DRAWING.store(0, Release);
}

/// From the menu: back to the mixer's screen with the encoders the
/// instrument's, on its settings or on the page of the lit button.
pub unsafe fn leave_menu(setup: Option<usize>) {
    if INSTRUMENT.load(Relaxed) != 0 {
        OWN.store(1, Release);
    }
    seq::set_open(false);
    SETUP_OPEN.store(setup.map_or(0, |page| page as u32 + 1), Release);
    unsafe { back_to_mixer() };
    refresh();
}

unsafe fn back_to_mixer() {
    unsafe {
        // As the menu's own way out does: main node, and the title widget
        // back to "Menu" (the knob dialog borrows it only then).
        menu_nav_set(0, 0, MENU_NODE_MAIN);
        gui_set_widget_resource(MENU_TITLE_WIDGET, MENU_TITLE_TEXT);
        gui_push_window(GUI_RECORDER_WINDOW);
    }
}

/// The LFO whose page is open.
fn open_lfo() -> Option<usize> {
    (SETUP_OPEN.load(Relaxed) as usize).checked_sub(1).and_then(lfo_page)
}

/// On the mixer's screen: whoever had the encoders gets them back after.
pub fn show_lfo(n: usize) {
    ensure_task();
    lfo::set_last(n);
    SETUP_OPEN.store((LFO_PAGE + n) as u32 + 1, Release);
    refresh();
    if let Some(n) = active() {
        show_page(n, true);
    }
}

/// From the menu.
unsafe fn open_lfo_page(n: usize) {
    unsafe { back_to_mixer() };
    show_lfo(n);
}

/// Just turned on: SUB MIX, the first page.
pub fn show_first() {
    if unsafe { mixer_parameter_mode() } == SUB_MIX {
        turn_page(SUB_MIX, false);
        refresh();
        if let Some(n) = active() {
            show_page(n, true);
        }
    } else {
        // Through our own hook, which shows the page's name.
        unsafe { l6max_panel_select_parameter_mode(SUB_MIX, 1) };
    }
}

/// Turned on by the editor: the encoders are the instrument's on its buttons.
pub fn own() {
    OWN.store(1, Release);
    stale();
}

/// The instrument turned off.
pub fn give_back() {
    OWN.store(0, Release);
    SETUP_OPEN.store(0, Release);
    refresh();
}

#[function_entry_hook(l6max_encoder_ring_pattern_apply)]
pub unsafe fn octo_ring(ring: u32, pattern: u32, value: u32) {
    if DRAWING.load(Acquire) == 0 {
        if let Some(stock) = STOCK_RING.get(ring as usize) {
            stock.store((pattern & 0xff) << 16 | value & 0xffff, Relaxed);
            if let Some(n) = active() {
                return hook_continue(ring, page_pattern(n), page_row(n, ring));
            }
        }
    }
    hook_continue(ring, pattern, value)
}

#[function_entry_hook(l6max_tap_press_handler)]
pub unsafe fn octo_tap() {
    refresh();
    if !recorder() || others() {
        return hook_continue();
    }
    if SETUP_OPEN.swap(0, AcqRel) != 0 {
        refresh();
        dialog(b"PAGINA", b"CHIUSA");
        return hook_done();
    }
    if active().is_some_and(|n| !tap_here(n)) {
        return hook_continue();
    }
    if active().and_then(seq_page).is_some() {
        seq::tap_button();
        return hook_done();
    }
    if active().is_some() {
        OWN.store(0, Release);
        refresh();
        dialog(b"ENCODER", b"MIXER");
        return hook_done();
    }
    if INSTRUMENT.load(Relaxed) != 0 && tap_takes(unsafe { mixer_parameter_mode() }) {
        OWN.store(1, Release);
        refresh();
        if let Some(n) = active() {
            show_page(n, true);
        }
        return hook_done();
    }
    hook_continue()
}

/// The first of the eight mute buttons, one above each encoder.
const FIRST_MUTE: u32 = 1;
/// Those that were pressed for the instrument: their release is its own too.
#[unsafe(link_section = ".data.octo")]
static LOOKED: AtomicU32 = AtomicU32::new(0);

/// The mutes' lamps, panel slots 0-7, as the mixer wants them: mode, light.
#[unsafe(link_section = ".data.octo")]
static STOCK_LAMP: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
/// The lamps that are lit for the instrument, a bit each.
#[unsafe(link_section = ".data.octo")]
static LIT: AtomicU32 = AtomicU32::new(0);
/// When a mute button went down (0 = it is up, or it did its work), and on
/// which page.
#[unsafe(link_section = ".data.octo")]
static HELD_AT: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
#[unsafe(link_section = ".data.octo")]
static HELD_ON: AtomicU32 = AtomicU32::new(0);
/// TAP's lamp on the sequencer's pages.
#[unsafe(link_section = ".data.octo")]
static BEATING: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static LIGHTING: AtomicU32 = AtomicU32::new(0);

/// While the encoders are the instrument's the mutes' lamps are out; on the
/// pages of GRANA's layers they say which layers are muted.
#[function_entry_hook(l6max_panel_led_value_store)]
pub unsafe fn octo_mute_lamp(slot: u32, mode: u32, light: u32) {
    if LIGHTING.load(Acquire) == 0 {
        if let Some(stock) = STOCK_LAMP.get(slot as usize) {
            stock.store((mode & 0xff) << 8 | light & 0xff, Relaxed);
            if active().is_some() {
                return hook_done();
            }
        } else if let Some(beacon) = BEACONS.iter().find(|b| b.led == slot) {
            beacon.stock.store((mode & 0xff) << 8 | light & 0xff, Relaxed);
            if beacon.blinks.load(Relaxed) != 0 {
                return hook_done();
            }
        }
    }
    hook_continue(slot, mode, light)
}

/// A mixer button's lamp that blinks for one of ours.
struct Beacon {
    led: u32,
    /// As the mixer wants it.
    stock: AtomicU32,
    /// 0 = it is the mixer's, 1 out, 2 lit.
    blinks: AtomicU32,
}
/// HIGH while the LFOs' page is open, FREQ while the filters are on.
#[unsafe(link_section = ".data.octo")]
static BEACONS: [Beacon; 2] = [
    Beacon { led: 0x11, stock: AtomicU32::new(0), blinks: AtomicU32::new(0) },
    Beacon { led: 0x12, stock: AtomicU32::new(0), blinks: AtomicU32::new(0) },
];

/// At every step of the task.
pub fn blink() {
    for (beacon, on) in BEACONS.iter().zip([active().is_some_and(|n| lfo_page(n).is_some()), filter::on()]) {
        let to = if on { 1 + u32::from(filter::beat()) } else { 0 };
        if beacon.blinks.swap(to, AcqRel) != to {
            lamp(beacon.led as usize, match to {
                0 => beacon.stock.load(Relaxed),
                1 => 0,
                _ => 0x10,
            });
        }
    }
}

/// TAP's lamp in the panel's matrix, and its slot among the stock code's: light,
/// mode.
const TAP_PLACE: (u32, u32) = (1, 0x16);
const TAP_SLOT: *const [u8; 2] = (0x805d_b2e8 + 2 * TAP_LED) as *const [u8; 2];

/// Zoom's Delay, Echo and AI NR blink TAP by themselves, past the slots: on the
/// pages here that would be a second beat over ours.
#[function_entry_hook(l6max_panel_led_send)]
pub unsafe fn octo_tap_lamp(row: u32, bit: u32, mode: u32, light: u32) {
    if (row, bit) == TAP_PLACE && active().is_some_and(tap_here) {
        let [ours, how] = unsafe { TAP_SLOT.read_volatile() };
        if (light, mode) != (u32::from(ours), u32::from(how)) {
            return hook_done();
        }
    }
    hook_continue(row, bit, mode, light)
}

fn lamp(slot: usize, state: u32) {
    LIGHTING.store(1, Release);
    unsafe { l6max_panel_led_value_store(slot as u32, state >> 8, state & 0xff) };
    LIGHTING.store(0, Release);
}

/// All out, or as the mixer wants them.
fn mute_lamps(mine: bool) {
    LIT.store(0, Relaxed);
    for (slot, stock) in STOCK_LAMP.iter().enumerate() {
        lamp(slot, if mine { 0 } else { stock.load(Relaxed) });
    }
}

/// At every step of the task: the buttons held long enough, while they are
/// still down, and the lamps of the page.
fn mute_step(page: Option<usize>) {
    let Some(n) = page else { return };
    for (ring, at) in HELD_AT.iter().enumerate() {
        let since = at.load(Acquire);
        if since == 0 {
            continue;
        }
        if HELD_ON.load(Relaxed) != n as u32 {
            at.store(0, Relaxed);
        } else if now().wrapping_sub(since) >= page_hold_ms(n) && at.compare_exchange(since, 0, AcqRel, Relaxed).is_ok() {
            page_hold(n, ring as u32);
        }
    }
    if seq_page(n).is_some() {
        // TAP's lamp beats with the sequencer.
        let light = u32::from(seq::tap_on() && seq::beat());
        if BEATING.swap(light, AcqRel) != light {
            unsafe { l6max_panel_led_value_store(TAP_LED, 0, light * 0x10) };
        }
    }
    let to = page_mutes(n);
    let from = LIT.swap(to, AcqRel);
    for slot in (0..8).filter(|slot| (from ^ to) >> slot & 1 != 0) {
        lamp(slot, if to >> slot & 1 != 0 { 0x10 } else { 0 });
    }
}

/// On the instrument's pages a mute button says what the encoder below it
/// does, and leaves it where it is. Held, on a layer's encoder, it mutes the
/// layer.
#[function_entry_hook(panel_handle_main_button_event)]
pub unsafe fn octo_mute_button(event: *const u32, context: *mut u32) {
    let [route, kind, key] = [0, 1, 2].map(|n| unsafe { event.add(n).read() });
    if route == 0 && sequencer_key(kind, key) {
        return hook_done();
    }
    if route == 0 && kind <= 1 {
        let ring = key.wrapping_sub(FIRST_MUTE);
        if let Some(held) = HELD_AT.get(ring as usize) {
            let bit = 1 << ring;
            if kind == 1 {
                let short = held.swap(0, AcqRel) != 0;
                if let (true, Some(n)) = (short, active()) {
                    if HELD_ON.load(Relaxed) == n as u32 {
                        page_tap(n, ring);
                    }
                }
                if LOOKED.fetch_and(!bit, AcqRel) & bit != 0 {
                    return hook_done();
                }
            } else if let (Some(n), true) = (active(), recorder()) {
                LOOKED.fetch_or(bit, AcqRel);
                page_look(n, ring);
                HELD_ON.store(n as u32, Relaxed);
                held.store(now().max(1), Release);
                return hook_done();
            }
        }
    }
    hook_continue(event, context)
}

const KEY_HIGH: u32 = 0x15;
const KEY_FREQ: u32 = 0x16;
const KEY_SUB_MIX: u32 = 0x1c;
const KEY_LEVEL: u32 = 0x1e;
/// Sent to the panel's own task: the sequencer opens, the instrument goes on.
const EVENT_OPEN: u32 = 0x5345_5131;
const EVENT_ENTER: u32 = 0x5345_5132;
const EVENT_OTHER: u32 = 0x5345_5133;
/// The filters, all on or all off.
const EVENT_FILTERS: u32 = 0x5345_5134;
/// The LFOs' page, open or closed.
const EVENT_LFOS: u32 = 0x5345_5135;
const LONG_MS: u32 = 700;
/// To the other instrument: the sound changes, so not by mistake.
const LONGER_MS: u32 = 1500;
/// LEVEL, SUB MIX went down at this tick; 0 = it is up.
#[unsafe(link_section = ".data.octo")]
static LEVEL_AT: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static SUB_MIX_AT: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static FREQ_AT: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.octo")]
static HIGH_AT: AtomicU32 = AtomicU32::new(0);
/// This press of HIGH began on the LFOs' page.
#[unsafe(link_section = ".data.octo")]
static HIGH_WITHIN: AtomicU32 = AtomicU32::new(0);
/// The same press, for the other instrument: it began on the pages of the one
/// that is on.
#[unsafe(link_section = ".data.octo")]
static OTHER_AT: AtomicU32 = AtomicU32::new(0);
/// SCENE A-D and PLAY pressed for the sequencer: a bit each.
#[unsafe(link_section = ".data.octo")]
static TAKEN: AtomicU32 = AtomicU32::new(0);

/// LEVEL, SUB MIX, and while the sequencer is open SCENE A-D and PLAY/STOP. True
/// if the event stops here.
fn sequencer_key(kind: u32, key: u32) -> bool {
    if key == EVENT_OPEN {
        if recorder() && !others() {
            open_sequencer();
        }
        return true;
    }
    if key == EVENT_ENTER || key == EVENT_OTHER {
        if recorder() && !others() {
            enter_instrument(key == EVENT_OTHER);
        }
        return true;
    }
    if key == EVENT_FILTERS {
        if recorder() && !others() && !seq::open() {
            filter::held();
        }
        return true;
    }
    if key == EVENT_LFOS {
        if !recorder() || others() {
        } else if HIGH_WITHIN.load(Relaxed) == 0 {
            show_lfo(lfo::last());
        } else if open_lfo().is_some() {
            SETUP_OPEN.store(0, Release);
            refresh();
            quiet(1500);
            dialog(b"PAGINA", b"CHIUSA");
        }
        return true;
    }
    if key == KEY_FREQ || key == KEY_HIGH {
        // The page turns at once, as with a short press; the sequencer has its own
        // there.
        let within = open_lfo().is_some();
        let at = if kind == 0 && recorder() && (!seq::open() || within) { now().max(1) } else { 0 };
        if kind <= 1 {
            if key == KEY_FREQ {
                FREQ_AT.store(at, Release);
            } else if kind == 0 {
                HIGH_WITHIN.store(u32::from(within), Relaxed);
                HIGH_AT.store(at, Release);
            } else if HIGH_AT.swap(0, AcqRel) != 0 && HIGH_WITHIN.load(Relaxed) != 0 {
                // Short, on the LFOs' page: the other one.
                if let Some(n) = open_lfo() {
                    show_lfo(n ^ 1);
                }
            }
            ensure_task();
        }
        return false;
    }
    if key == KEY_SUB_MIX {
        // The page turns at once, as with a short press.
        if kind == 0 && recorder() {
            let at = now().max(1);
            let inside = active().is_some_and(|n| seq_page(n).is_none()) && INSTRUMENT.load(Relaxed) != 0;
            OTHER_AT.store(if inside { at } else { 0 }, Relaxed);
            SUB_MIX_AT.store(at, Release);
            ensure_task();
        } else if kind == 1 {
            SUB_MIX_AT.store(0, Release);
            OTHER_AT.store(0, Release);
        }
        return false;
    }
    if key == KEY_LEVEL {
        // The stock code goes to its LEVEL page all the same.
        if kind == 0 && recorder() {
            seq::set_open(false);
            LEVEL_AT.store(now().max(1), Release);
            ensure_task();
        } else if kind == 1 {
            LEVEL_AT.store(0, Release);
        }
        return false;
    }
    let which = if key == UI_EVENT_PLAY_STOP { 4 } else { key.wrapping_sub(UI_EVENT_SCENE_A) };
    if which > 4 {
        return false;
    }
    let bit = 1 << which;
    if kind != 0 {
        // A press of ours has its own release.
        let ours = TAKEN.load(Acquire) & bit != 0;
        if kind == 1 {
            TAKEN.fetch_and(!bit, AcqRel);
        }
        return ours;
    }
    TAKEN.fetch_and(!bit, AcqRel);
    if !seq::open() || !recorder() {
        return false;
    }
    TAKEN.fetch_or(bit, AcqRel);
    if which == 4 { seq::play_button() } else { seq::scene_button(which) }
    true
}

/// From the task: LEVEL, SUB MIX, FREQ or HIGH is still down.
pub fn long_step() {
    let held = [(&LEVEL_AT, LONG_MS, EVENT_OPEN), (&SUB_MIX_AT, LONG_MS, EVENT_ENTER), (&OTHER_AT, LONGER_MS, EVENT_OTHER), (&FREQ_AT, LONG_MS, EVENT_FILTERS), (&HIGH_AT, LONG_MS, EVENT_LFOS)];
    for (at, long, event) in held {
        let since = at.load(Acquire);
        if since != 0 && now().wrapping_sub(since) >= long && at.compare_exchange(since, 0, AcqRel, Relaxed).is_ok() {
            unsafe { panel_ui_event_queue_send(0, 1, event, 0, 0) };
        }
    }
}

/// The sequencer goes on playing.
fn enter_instrument(other: bool) {
    let on = INSTRUMENT.load(Acquire);
    if other || on == 0 {
        start(match on {
            0 => last_used(),
            OCTO => GRANA,
            _ => OCTO,
        });
    }
    if seq::open() {
        seq::set_open(false);
    }
    SETUP_OPEN.store(0, Release);
    OWN.store(1, Release);
    show_first();
    // In place of the page's name.
    quiet(1500);
    dialog(b" ", name());
}

/// On its first page, SUB MIX.
pub fn open_sequencer() {
    seq::set_open(true);
    show_first();
    quiet(1500);
    dialog(b" ", b"SEQUENCER");
}

#[function_entry_hook(l6max_panel_select_parameter_mode)]
pub unsafe fn octo_mode_button(mode: u32, event: u32) {
    if !somebody() && SETUP_OPEN.load(Relaxed) == 0 {
        return hook_continue(mode, event);
    }
    let mut arrived = false;
    if event == 1 && somebody() && mode != filter::MODE && page_of_mode(mode).is_some() && effect_was_open() {
        // From the effect's values straight to the instrument's.
        TOLD.store(0, Release);
        tell(MINE);
        OWN.store(1, Release);
        arrived = true;
    }
    if let (lfo::MODE, Some(_)) = (mode, open_lfo()) {
        // HIGH on the LFOs' page: what it does is known when it is let go.
        let result = hook_continue(mode, event);
        refresh();
        return result;
    }
    if event == 1 {
        // The button of the page already open turns it.
        let again = SETUP_OPEN.swap(0, AcqRel) == 0 && active().is_some() && mode == unsafe { mixer_parameter_mode() };
        turn_page(mode, again);
    }
    let result = hook_continue(mode, event);
    refresh();
    if event == 1 {
        if let Some(n) = active() {
            show_page(n, arrived);
        }
    }
    result
}

#[function_entry_hook(menu_window_enter)]
pub unsafe fn octo_menu_enter() -> u32 {
    SETUP_OPEN.store(0, Release);
    change(None);
    hook_continue()
}

#[function_entry_hook(mixer_apply_channel_parameter)]
pub unsafe fn octo_encoder(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) {
    if channel == DIALOG_MAGIC && absolute == 0 && mode == 0x103 {
        // The pads ask whether a pad is a layer of GRANA: [pad, event, yes].
        unsafe {
            let ask = value_of(delta);
            ask.add(2).write_volatile(u32::from(grana::pads::event(ask.read() as usize, ask.add(1).read())));
        }
        return hook_done();
    }
    if channel == DIALOG_MAGIC && absolute == 0 && mode == 0x108 {
        // The LFOs ask where GRANA's layers go.
        unsafe { (value_of(delta) as *mut [u32; 4]).write_volatile(grana::places()) };
        return hook_done();
    }
    if channel == DIALOG_MAGIC && absolute == 0 && mode == filter_ask::FILTERS {
        unsafe { value_of(delta).write_volatile(filter::place()) };
        return hook_done();
    }
    if channel == DIALOG_MAGIC && absolute == 0 && mode == lfo_ask::OPEN {
        unsafe { open_lfo_page(value as usize & 1) };
        return hook_done();
    }
    let Some(n) = active() else {
        return hook_continue(channel, mode, absolute, delta, value);
    };
    if channel >= 8 || !recorder() {
        return hook_continue(channel, mode, absolute, delta, value);
    }
    if delta != 0 {
        page_turn(n, channel, delta);
        let n = active().unwrap_or(n);
        draw(channel, page_pattern(n), page_row(n, channel));
    }
    hook_done()
}

fn value_of(address: i32) -> *mut u32 {
    address as u32 as *mut u32
}
