//! A page of values on the recorder screen (L6max Extended 0.9; first written
//! for the LFOs of the 0.8). While it is open the eight channel encoders and
//! their rings belong to it; TAP, a mode button or MENU closes it.
//!
//! Included by the patches that have a page (`#[path]`), which provide:
//! - `PAGES`: how many pages, `page_closed()`: called once on closing;
//! - `page_row(page, encoder) -> u32`: ring row 0-44;
//! - `page_turn(page, encoder, delta)`: an encoder moved;
//! - `stock_ring(ring)`: another hand drew a ring while the page was closed;
//! - `page_touch()`: runs in every hook, under the scheduler or not.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::{PAGES, page_closed, page_row, page_touch, page_turn, stock_ring};
use crate::rust::prelude::*;

/// efx-loader answers `mixer_apply_channel_parameter` on this channel: it
/// shows a text in the knob dialog, or (title length 0) learns that a page
/// owns the encoders. Without it the stock code ignores the call (mode > 9).
pub const DIALOG_MAGIC: u32 = 0x4c46_4f31;
const TAP_LED: u32 = 33;
const MENU_TITLE_WIDGET: u32 = 7;
const MENU_TITLE_TEXT: u32 = 10;
const NONE: u32 = u32::MAX;

/// 0 = closed, n = page n - 1.
#[unsafe(link_section = ".data.page")]
pub static PAGE: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.page")]
static DRAWING: AtomicU32 = AtomicU32::new(0);
#[unsafe(link_section = ".data.page")]
static STOCK_RING: [AtomicU32; 8] = [const { AtomicU32::new(NONE) }; 8];

/// Up to 23 characters each; about 12 fit the value line.
pub fn dialog(title: &[u8], value: &[u8]) {
    unsafe {
        mixer_apply_channel_parameter(
            DIALOG_MAGIC,
            title.as_ptr() as u32,
            title.len() as u32,
            value.as_ptr() as i32,
            value.len() as u32,
        )
    };
}

fn announce(open: bool) {
    unsafe { mixer_apply_channel_parameter(DIALOG_MAGIC, 0x100, 0, 0, u32::from(open)) };
}

fn page() -> Option<usize> {
    let n = PAGE.load(Acquire) as usize;
    (n >= 1 && n <= PAGES).then(|| n - 1)
}

/// Redraw every ring of the open page.
pub unsafe fn draw_rings() {
    let Some(n) = page() else { return };
    for ring in 0..8 {
        DRAWING.store(1, Release);
        unsafe { l6max_encoder_ring_pattern_apply(ring, 0, page_row(n, ring)) };
        DRAWING.store(0, Release);
    }
}

/// Draw a ring from outside the page without taking it for the stock one.
pub fn draw_moved(ring: u32, pattern: u32, row: u32) {
    const MOVE_MAGIC: u32 = 0x4c46_4f32;
    if page().is_some() {
        return;
    }
    DRAWING.store(1, Release);
    unsafe { mixer_apply_channel_parameter(MOVE_MAGIC, 4, ring, pattern as i32, row) };
    DRAWING.store(0, Release);
}

/// From a menu action: leave the menu and open page `n` (or switch to it).
pub unsafe fn open(n: usize) {
    page_touch();
    unsafe {
        announce(true);
        PAGE.store(n as u32 + 1, Release);
        // Leave the menu as its own way out does: main node, and the title
        // widget back to "Menu" (the knob dialog borrows it only then).
        menu_nav_set(0, 0, MENU_NODE_MAIN);
        gui_set_widget_resource(MENU_TITLE_WIDGET, MENU_TITLE_TEXT);
        gui_push_window(GUI_RECORDER_WINDOW);
        l6max_panel_led_value_store(TAP_LED, 0, 0x10);
        draw_rings();
    }
}

/// From an encoder of the open page: go to page `n`.
pub unsafe fn switch(n: usize) {
    PAGE.store(n as u32 + 1, Release);
    unsafe { draw_rings() };
}

unsafe fn close() -> bool {
    if PAGE.swap(0, AcqRel) == 0 {
        return false;
    }
    announce(false);
    for (ring, stock) in STOCK_RING.iter().enumerate() {
        let stock = stock.load(Relaxed);
        if stock != NONE {
            unsafe { l6max_encoder_ring_pattern_apply(ring as u32, stock >> 16, stock & 0xffff) };
        }
    }
    unsafe { l6max_panel_led_value_store(TAP_LED, 0, 0) };
    page_closed();
    true
}

#[function_entry_hook(l6max_encoder_ring_pattern_apply)]
pub unsafe fn page_ring(ring: u32, pattern: u32, value: u32) {
    page_touch();
    if DRAWING.load(Acquire) == 0 {
        if let Some(stock) = STOCK_RING.get(ring as usize) {
            stock.store((pattern & 0xff) << 16 | value & 0xffff, Relaxed);
            if let Some(n) = page() {
                return hook_continue(ring, 0, page_row(n, ring));
            }
            stock_ring(ring);
        }
    }
    hook_continue(ring, pattern, value)
}

#[function_entry_hook(l6max_tap_press_handler)]
pub unsafe fn page_tap() {
    if page().is_some() && unsafe { current_window.read() } == GUI_RECORDER_WINDOW {
        unsafe { close() };
        dialog(b"PAGINA", b"CHIUSA");
        return hook_done();
    }
    hook_continue()
}

#[function_entry_hook(l6max_panel_select_parameter_mode)]
pub unsafe fn page_mode_button(mode: u32, event: u32) {
    page_touch();
    if event == 1 {
        unsafe { close() };
    }
    hook_continue(mode, event)
}

#[function_entry_hook(menu_window_enter)]
pub unsafe fn page_menu_enter() -> u32 {
    unsafe { close() };
    hook_continue()
}

#[function_entry_hook(mixer_apply_channel_parameter)]
pub unsafe fn page_encoder(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) {
    let Some(n) = page() else {
        return hook_continue(channel, mode, absolute, delta, value);
    };
    if channel >= 8 || unsafe { current_window.read() } != GUI_RECORDER_WINDOW {
        return hook_continue(channel, mode, absolute, delta, value);
    }
    if delta != 0 {
        page_turn(n, channel, delta);
        if let Some(n) = page() {
            unsafe {
                DRAWING.store(1, Release);
                l6max_encoder_ring_pattern_apply(channel, 0, page_row(n, channel));
                DRAWING.store(0, Release);
            }
        }
    }
    hook_done()
}

// ---------------------------------------------------------------- values

/// Ring row 0-44 of `value` in 0..=last.
pub fn row(value: u32, last: u32) -> u32 {
    let last = last.max(1);
    (value.min(last) * 44 + last / 2) / last
}

pub fn choose(value: u32, delta: i32, count: u32) -> u32 {
    if delta > 0 { (value + 1).min(count - 1) } else { value.saturating_sub(1) }
}

pub fn slide(value: u32, delta: i32, max: i32) -> u32 {
    (value as i32 + delta.max(-100).min(100)).max(0).min(max) as u32
}

/// A short text built in place.
pub struct Text {
    bytes: [u8; 16],
    len: usize,
}

impl Text {
    pub fn new() -> Self {
        Self { bytes: [0; 16], len: 0 }
    }
    pub fn put(mut self, text: &[u8]) -> Self {
        for &byte in text {
            if let Some(slot) = self.bytes.get_mut(self.len) {
                *slot = byte;
                self.len += 1;
            }
        }
        self
    }
    /// Up to four digits.
    pub fn number(mut self, value: u32) -> Self {
        let value = value.min(9999);
        for unit in [1000, 100, 10, 1] {
            if value >= unit || unit == 1 {
                self = self.put(&[digit(value / unit)]);
            }
        }
        self
    }
    pub fn get(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or(b"")
    }
}

pub fn digit(value: u32) -> u8 {
    b'0' + (value % 10) as u8
}
