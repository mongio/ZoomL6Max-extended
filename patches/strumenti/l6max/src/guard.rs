//! The meter and the protection: how much of each block's time the mixer
//! uses, and how much of OCTO may stay. Pure arithmetic.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

/// Over this (per mille of the block's time, smoothed) one step less.
const HIGH: u32 = 800;
/// Two blocks over this close together take the instrument out at once.
const DANGER: u32 = 920;
/// Under this for `CALM` blocks, one step back.
const LOW: u32 = 640;
const CALM: u32 = 3_750; // 5 s
/// Out, OCTO comes back when the rest and its own cost stay under this.
const ROOM: u32 = 720;
const RETURN: u32 = 2_250; // 3 s
const SETTLE: u32 = 150; // 0.2 s between two steps down
/// 0 everything, 1 no delay, 2 half the voices, 3 out.
pub const OFF: u32 = 3;

/// All zeros is the starting state.
#[repr(C)]
pub struct Guard {
    pub level: u32,
    average: u32,
    calm: u32,
    wait: u32,
    danger: u32,
    /// What OCTO took when it last played.
    cost: u32,
    /// A heavy effect must stop: before anything is taken from the instrument.
    pub shed: bool,
}

impl Guard {
    pub const NEW: Self = Self { level: 0, average: 0, calm: 0, wait: 0, danger: 0, cost: 0, shed: false };

    /// One block that took `load` per mille of its time, `own` of it OCTO;
    /// `heavy`: an effect that can stop ran in it.
    pub fn step(&mut self, load: u32, own: u32, heavy: bool) -> u32 {
        let load = load.min(2000);
        // Average over about 16 blocks.
        self.average = self.average - self.average / 16 + load;
        let average = self.average / 16;
        // Every other block too long is as bad as all of them.
        self.danger = if load > DANGER { self.danger + 2 } else { self.danger.saturating_sub(1) };
        self.wait = self.wait.saturating_sub(1);
        if self.level >= OFF {
            self.calm = if average + self.cost < ROOM { self.calm + 1 } else { 0 };
            if self.calm > RETURN {
                self.level = 2;
                self.calm = 0;
                self.wait = SETTLE;
            }
            return self.level;
        }
        if own > 0 {
            // Up at once, down slowly; one stray block does not count.
            self.cost = if own > self.cost {
                self.cost + (own - self.cost + 15) / 16
            } else {
                self.cost - (self.cost - own) / 256
            };
        }
        if heavy && own > 0 && (self.danger >= 3 || (average > HIGH && self.wait == 0)) {
            self.shed = true;
            self.danger = 0;
            self.calm = 0;
            self.wait = SETTLE;
        } else if self.danger >= 3 {
            self.danger = 0;
            self.level = OFF;
            self.calm = 0;
        } else if average > HIGH {
            self.calm = 0;
            if self.wait == 0 {
                self.level += 1;
                self.wait = SETTLE;
            }
        } else if average < LOW {
            self.calm += 1;
            if self.calm > CALM && self.level > 0 {
                self.level -= 1;
                self.calm = 0;
            }
        } else {
            self.calm = 0;
        }
        self.level
    }

    pub fn average(&self) -> u32 {
        self.average / 16
    }
}
