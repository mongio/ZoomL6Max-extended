//! ORBITAL + SCIA: ORBITAL (phaser, flanger, orbite) seguito in serie dal
//! delay e dal riverbero di SCIA, nello stesso slot.
//!
//! Il segnale di ORBITAL esce sempre; SPAZIO decide quanto delay e
//! riverbero ci si aggiungono:
//! - 0: solo ORBITAL;
//! - fino a metà: entrano gli echi (solo delay);
//! - da metà a fine: gli echi passano nel riverbero (crossfade di SCIA),
//!   a fine corsa solo riverbero dietro ORBITAL.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::orbital::{M_XPHASER, Orbital, P_EQAMT, P_Q};
use super::scia::{Parameters, Scia};

#[repr(C)]
pub struct OrbScia {
    /// SCIA per primo, all'inizio dello spazio di lavoro come quando è da solo
    /// (dopo ORBITAL, sul computer, costava tre volte tanto).
    pub scia: Scia,
    pub orbital: Orbital,
    /// SPAZIO, 0..=1.
    pub space: f32,
    /// RISONANZA, 0..=1: Q delle campane, o retroazione nei modi X.
    pub resonance: f32,
    level: f32,
}

impl OrbScia {
    pub fn init(&mut self, scia: Parameters) {
        self.orbital.init();
        self.orbital.set_mode(M_XPHASER);
        self.scia.init(scia);
        self.space = 0.4;
        self.resonance = 0.6;
        self.apply_resonance();
        self.apply_space();
        self.level = self.space_level();
    }

    fn space_level(&self) -> f32 {
        (2.0 * self.space).clamp(0.0, 1.0)
    }

    pub fn apply_space(&mut self) {
        let mut p = self.scia.current;
        p.mix = (2.0 * self.space - 1.0).clamp(0.0, 1.0);
        self.scia.set_parameters(p);
    }

    /// Nei modi X (phaser e flanger) la risonanza è la retroazione
    /// (EQ AMT di ORBITAL); negli altri è la Q delle due campane.
    pub fn apply_resonance(&mut self) {
        let r = self.resonance.clamp(0.0, 1.0);
        if self.orbital.mode >= M_XPHASER {
            self.orbital.p[P_EQAMT] = r;
            self.orbital.p[P_Q] = 0.65;
        } else {
            self.orbital.p[P_Q] = r;
            self.orbital.p[P_EQAMT] = 0.85;
        }
    }

    #[inline(always)]
    pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
        let (ol, or) = self.orbital.process_sample(left, right);
        let (sl, sr) = self.scia.process_sample(ol, or);
        self.level += (self.space_level() - self.level) * 0.001;
        let l = ol + self.level * sl;
        let r = or + self.level * sr;
        // Stesso limitatore morbido di ORBITAL, per la somma.
        (l / (1.0 + 0.18 * l.abs()), r / (1.0 + 0.18 * r.abs()))
    }
}
