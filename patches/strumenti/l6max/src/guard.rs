//! The meter and the protection: how much of each block's time the mixer
//! uses, and what must stop when it is not enough. Pure arithmetic.
//!
//! The instrument plays and the effect gives way: first the effect stops, and
//! only if that was not enough something is taken from the instrument. What
//! stopped comes back by itself when there is room for it again. A block too
//! long now and then (the recorder starting, the USB opening, another effect
//! chosen) is nobody's fault and stops nothing.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

/// Over this (per mille of the block's time, smoothed) for `LONG` blocks,
/// something must stop.
const HIGH: u32 = 840;
const LONG: u32 = 40; // 50 ms
/// A block over this is too long: three in a row, or every other one for a
/// while, and something stops at once.
const DANGER: u32 = 930;
const TOO_MANY: u32 = 6;
/// The same just after an effect was changed: its memory is being cleared.
const FRESH: u32 = 150; // 0.2 s
const TOO_MANY_FRESH: u32 = 20;
/// Under this for `CALM` blocks, one step back.
const LOW: u32 = 700;
const CALM: u32 = 2_250; // 3 s
/// Who is out comes back when the rest and what it took stay under this.
const ROOM: u32 = 770;
const RETURN: u32 = 1_500; // 2 s
/// Every time it has to stop again soon after, it waits twice as long.
const LONGEST: u32 = 4; // times doubled: 32 s
const STEADY: u32 = 22_500; // 30 s
const SETTLE: u32 = 150; // 0.2 s between two steps down
/// 0 everything, 1 no delay, 2 half the voices, 3 out.
pub const OFF: u32 = 3;

/// One block: how long it took, per mille of its time, and who was in it.
#[derive(Clone, Copy)]
pub struct Block {
    pub load: u32,
    /// The instrument's part; 0 = it is off.
    pub own: u32,
    /// An effect of ours played, or stands still because it was told to.
    pub effect: bool,
    pub paused: bool,
    /// The effect was changed since the last block.
    pub changed: bool,
}

/// What the effect must do now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    AsItIs,
    Stop,
    Return,
}

/// All zeros is the starting state.
#[repr(C)]
pub struct Guard {
    pub level: u32,
    average: u32,
    /// Blocks in a row with the average over `HIGH`, or under what is wanted.
    long: u32,
    calm: u32,
    wait: u32,
    danger: u32,
    fresh: u32,
    /// What the instrument took when it last played whole.
    cost: u32,
    /// The average when the effect stopped, then what it took.
    before: u32,
    effect_cost: u32,
    since_stop: u32,
    /// Blocks left in which stopping again counts as too soon, and how often.
    trial: u32,
    again: u32,
}

impl Guard {
    pub const NEW: Self = Self {
        level: 0,
        average: 0,
        long: 0,
        calm: 0,
        wait: 0,
        danger: 0,
        fresh: 0,
        cost: 0,
        before: 0,
        effect_cost: 0,
        since_stop: 0,
        trial: 0,
        again: 0,
    };

    pub fn step(&mut self, block: Block) -> Effect {
        let load = block.load.min(2000);
        // Average over about 16 blocks.
        self.average = self.average - self.average / 16 + load;
        let average = self.average / 16;
        self.fresh = if block.changed { FRESH } else { self.fresh.saturating_sub(1) };
        self.wait = self.wait.saturating_sub(1);
        self.danger = if load > DANGER { self.danger + 2 } else { self.danger.saturating_sub(1) };
        self.long = if average > HIGH { self.long + 1 } else { 0 };
        let danger = self.danger >= if self.fresh > 0 { TOO_MANY_FRESH } else { TOO_MANY };
        let too_much = danger || self.long >= LONG && self.wait == 0;
        if block.own > 0 && self.level == 0 {
            // Up at once, down slowly; one stray block does not count.
            self.cost = if block.own > self.cost {
                self.cost + (block.own - self.cost + 15) / 16
            } else {
                self.cost - (self.cost - block.own) / 256
            };
        }
        if !block.paused {
            self.since_stop = 0;
            self.trial = self.trial.saturating_sub(1);
        }

        if too_much && (block.own > 0 || self.level > 0 && self.level < OFF) {
            self.danger = 0;
            self.long = 0;
            self.calm = 0;
            self.wait = SETTLE;
            if block.effect && !block.paused {
                self.again = if self.trial > 0 { (self.again + 1).min(LONGEST) } else { 0 };
                self.before = average.max(HIGH);
                return Effect::Stop;
            }
            // Blocks too long: at once to the least that plays, then out.
            self.level = if danger { if self.level < 2 { 2 } else { OFF } } else { self.level + 1 };
            return Effect::AsItIs;
        }

        // Who comes back: the instrument first.
        let wanted = match self.level {
            0 => None,
            OFF => Some((ROOM.saturating_sub(self.cost * 5 / 8), RETURN)),
            _ => Some((LOW, CALM)),
        };
        if let Some((under, time)) = wanted {
            self.calm = if average < under { self.calm + 1 } else { 0 };
            if self.calm > time {
                self.level -= 1;
                self.calm = 0;
                self.wait = SETTLE;
            }
            return Effect::AsItIs;
        }
        if !block.paused {
            self.calm = 0;
            return Effect::AsItIs;
        }
        self.since_stop = self.since_stop.saturating_add(1);
        if self.since_stop < SETTLE {
            return Effect::AsItIs;
        }
        if self.since_stop == SETTLE {
            self.effect_cost = self.before.saturating_sub(average);
        }
        self.calm = if average + self.effect_cost < ROOM { self.calm + 1 } else { 0 };
        if self.calm > RETURN << self.again {
            self.calm = 0;
            self.trial = STEADY;
            self.wait = SETTLE;
            return Effect::Return;
        }
        Effect::AsItIs
    }

    pub fn average(&self) -> u32 {
        self.average / 16
    }
}
