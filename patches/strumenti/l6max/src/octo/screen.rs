//! OCTO's picture on the mixer's display, while it has the encoders: `view.rs`
//! draws it, GRANA's screen (`grana/screen.rs`) takes it there.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::super::grana::screen::{ended, publish, said, wanted};
use super::super::now;
use super::engine::{Sight, VOICES};
use super::view::{Figure, Top, draw};
use super::super::text::Text;
use super::{BANK, LEVELS, note_name, parameters, value};

/// Between two pictures.
const EVERY_MS: u32 = 60;

pub struct Viewer {
    told_at: u32,
    drawn_at: u32,
    figures: [Figure; 2],
}

impl Viewer {
    pub const NEW: Self = Self { told_at: 0, drawn_at: 0, figures: [Figure::NEW; 2] };

    /// Every 20 ms: `shown` if one of OCTO's pages has the encoders.
    pub unsafe fn step(&mut self, shown: bool, sight: Sight) {
        if !shown {
            self.figures = [Figure::NEW; 2];
            return;
        }
        unsafe { wanted(&mut self.told_at) };
        let at = now();
        let since = at.wrapping_sub(self.drawn_at);
        if since < EVERY_MS {
            return;
        }
        self.drawn_at = at;
        let (mut name, mut words) = ([0; 24], [0; 24]);
        let preset = BANK.name_now();
        let top = if said(&mut name, &mut words) {
            Top::Said(ended(&name), ended(&words))
        } else {
            Top::State(preset.get())
        };
        let seen = unsafe { sight.seen() };
        let names: [_; VOICES] = core::array::from_fn(|n| if value(LEVELS + n) == 0 { Text::new() } else { note_name(n) });
        let names = [names[0].get(), names[1].get(), names[2].get(), names[3].get()];
        let p = parameters(0);
        let seconds = since.min(200) as f32 * 0.001;
        unsafe { publish(|dots| draw(dots, &top, &mut self.figures, &seen, &p, &names, seconds)) };
    }
}
