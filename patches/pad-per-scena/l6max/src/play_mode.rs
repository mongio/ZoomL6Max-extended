//! Pausa in Menu > Sound Pad > Play Mode, after One-shot, Loop and Hold
//! (L6max Extended 0.9). The four pads of that stock menu share one list of
//! three rows; here it becomes a list of four. A pad on Pausa runs the stock
//! one-shot underneath; choosing another mode takes Pausa off.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use super::{NOTICE_ERROR, PADS, paused_mode, set_pause};
use crate::rust::prelude::*;

/// The stock rows of the pads, and the row Hold.
const PAD_NODES: [u32; PADS] = [0x8020_2030, 0x8020_2058, 0x8020_2080, 0x8020_20a8];
const HOLD_NODE: usize = 0x8020_20e0;
const PAUSE_ROW: u16 = 3;

#[repr(C, align(4))]
struct Rows {
    children: [u32; 4],
    pause: [u32; MENU_NODE_LEN / 4],
}
#[unsafe(link_section = ".data.pad_per_scena")]
static mut ROWS: Rows = Rows { children: [0; 4], pause: [0; MENU_NODE_LEN / 4] };

unsafe fn half(node: usize, offset: usize) -> *mut u16 {
    (node + offset) as *mut u16
}
unsafe fn word(node: usize, offset: usize) -> *mut u32 {
    (node + offset) as *mut u32
}

/// Once, after menu-loader has made the text "Pausa".
unsafe fn install() {
    unsafe {
        let rows = addr_of_mut!(ROWS);
        let children = addr_of_mut!((*rows).children).cast::<u32>();
        if read_volatile(children) != 0 {
            return;
        }
        let title = menu_text_id(b"Pausa");
        let first = PAD_NODES[0] as usize;
        let stock = read_volatile(word(first, MENU_NODE_CHILDREN)) as *const u32;
        if title == 0 || stock.is_null() || read_volatile(half(first, MENU_NODE_CHILD_COUNT)) != 3 {
            return;
        }
        let pause = addr_of_mut!((*rows).pause).cast::<u32>();
        for i in 0..MENU_NODE_LEN / 4 {
            write_volatile(pause.add(i), read_volatile((HOLD_NODE as *const u32).add(i)));
        }
        let node = pause as usize;
        write_volatile(word(node, MENU_NODE_INDEX), PAUSE_ROW as u32);
        write_volatile(half(node, MENU_NODE_TITLE), title as u16);
        write_volatile(word(node, MENU_NODE_ACTION), choose_pause as *const () as u32);
        // The first entry is the installed mark: filled last.
        write_volatile(children.add(3), node as u32);
        for i in (0..3).rev() {
            write_volatile(children.add(i), read_volatile(stock.add(i)));
        }
        for pad in PAD_NODES {
            write_volatile(word(pad as usize, MENU_NODE_CHILDREN), addr_of!((*rows).children) as u32);
            write_volatile(half(pad as usize, MENU_NODE_CHILD_COUNT), 4);
        }
    }
}

#[function_entry_hook(menu_window_enter)]
pub unsafe fn play_mode_menu_enter() -> u32 {
    let action = hook_continue();
    unsafe { install() };
    action
}

/// The menu node in the active position.
unsafe fn current_node() -> usize {
    unsafe {
        let base = MENU_CONTROLLER as usize;
        let context = read_volatile((base + MENU_CONTROLLER_CONTEXT) as *const u8) as usize;
        let depth = read_volatile((base + MENU_CONTROLLER_DEPTHS + context) as *const u8) as usize;
        let entry = context * MENU_CONTROLLER_STACK_LEN + depth;
        read_volatile((base + MENU_CONTROLLER_STACKS + 4 * entry) as *const u32) as usize
    }
}

/// A pad's row was entered: as the stock code, with the mark on the pad's
/// mode, Pausa included.
#[function_entry_hook(menu_play_mode_pad)]
pub unsafe fn play_mode_pad() -> u32 {
    let pad = unsafe { half(current_node(), MENU_NODE_SELECTED).read_volatile() } as usize;
    match PAD_NODES.get(pad) {
        Some(&node) if paused_mode(pad) => unsafe {
            half(node as usize, MENU_NODE_SELECTED).write_volatile(PAUSE_ROW);
            menu_select_pad(pad as u32);
            hook_done(menu_open_submenu())
        },
        _ => hook_continue(),
    }
}

/// One-shot, Loop or Hold chosen: Pausa goes off first.
#[function_entry_hook(menu_play_mode_value)]
pub unsafe fn play_mode_value() -> u32 {
    let pad = unsafe { menu_selected_pad() };
    if (0..PADS as i32).contains(&pad) && paused_mode(pad as usize) {
        set_pause(pad as usize, false);
    }
    hook_continue()
}

unsafe extern "C" fn choose_pause() -> u32 {
    let pad = unsafe { menu_selected_pad() };
    if !(0..PADS as i32).contains(&pad) || !set_pause(pad as usize, true) {
        unsafe { gui_notification_show(NOTICE_ERROR) };
    }
    0
}
