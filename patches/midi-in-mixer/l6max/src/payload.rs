//! Mixer control from the physical MIDI IN jack, with its own switch.
//!
//! Same hook as derekstavis' din-mixer-control (right after the DIN UART
//! parser `MidiUartRcvMsg` completes a message), but the forwarding is gated
//! by a saved preference of this patch instead of the stock "Mixer Control
//! via MIDI" setting, which also governs USB. The switch is
//! Mixer > "Mixer da MIDI IN" > Acceso / Spento, saved, and starts off.
//!
//! Author: Mario (mongio), GPL-3.0-or-later. Hook from din-mixer-control.

use crate::rust::config::Config;
use crate::rust::prelude::*;

config_keys! {
    namespace "midi-in-mixer";
    ENABLED: bool = { id: 1, schema: 1, default: false };
}

menu_items! {
    MIXER => "Mixer da MIDI IN" => submenu(open_menu);
    SUBMENU => "Acceso" => action(switch_on);
    SUBMENU => "Spento" => action(switch_off);
}

/// Stock notifications: done and error.
const NOTICE_DONE: u32 = 0x0f;
const NOTICE_ERROR: u32 = 0x14;

fn enabled() -> bool {
    unsafe { Config::connect() }
        .and_then(|config| ENABLED.read(&config))
        .unwrap_or(false)
}

#[function_offset_hook(
    midi_uart_rcv_msg_task,
    at = 0x21e,
    displaced_len = 4,
    guard_sha256 = "c2b6e5432110b5d81a061afa4b39ab08a7c9240f645c0478ecf64fc058abba27"
)]
pub unsafe fn midi_in_mixer_forward() {
    unsafe {
        let length = midi_message_length.read();
        if length == 3 && enabled() {
            apply_mixer_cc(midi_message_buffer.address() as *const u8);
        }
    }
    hook_continue()
}

fn set(on: bool) -> u32 {
    let result = unsafe { Config::connect() }.and_then(|config| {
        ENABLED.stage(&config, on)?;
        config.request_save()
    });
    unsafe { gui_notification_show(if result.is_ok() { NOTICE_DONE } else { NOTICE_ERROR }) };
    0
}

unsafe extern "C" fn open_menu() -> u32 {
    unsafe { menu_open_marked(u32::from(!enabled())) }
}

unsafe extern "C" fn switch_on() -> u32 {
    set(true)
}

unsafe extern "C" fn switch_off() -> u32 {
    set(false)
}
