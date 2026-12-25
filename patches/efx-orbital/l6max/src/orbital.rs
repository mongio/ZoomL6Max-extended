//! ORBITAL (SUPERORBITAL v0.2 di Mario Texture) per la L6max.
//!
//! Porta fedele di `sorgenti/superorbital/orbital.h` (NTS-1 mkII): il suono è
//! diviso in 4 bande complementari che si muovono nello stereo, con due
//! campane di EQ parametrico animate (i sei modi di ORBITAL14: DEEP, ORBIT,
//! GALAXY, QUANT, EQ WAVE, EQ RAND), più DOPPLER, ROTARY, XPHASER, XFLANGE e
//! XJET. Stesse formule e stesse approssimazioni del C (seno di 9° grado,
//! 2^x polinomiale), stesso controllo ogni 32 campioni.
//!
//! Differenze dovute alla L6max (e una piccolissima: la levigatura dei
//! parametri si ferma sul valore quando manca meno di 1e-6):
//! - è un effetto di mandata: esce solo il segnale trattato (MIX fisso al
//!   100%), il diretto resta sul canale;
//! - 8 encoder invece di 10 parametri: MIX non serve e Q resta al valore di
//!   partenza di ORBITAL14 (650).
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

/// I filtri che dividono le bande, a 48 kHz (come nel C) e a 44,1: le stesse
/// frequenze.
const BANDS: [f32; 3] = [0.0233, 0.1053, 0.3594];
const BANDS_44K1: [f32; 3] = [0.025_334, 0.114_061, 0.384_139];
const DN: usize = 1024;
const DM: usize = DN - 1;
const NMUL: usize = 6;

pub const P_SPEED: usize = 0;
pub const P_SPREAD: usize = 1;
pub const P_MODE: usize = 2;
pub const P_EQAMT: usize = 3;
pub const P_MOTION: usize = 4;
pub const P_DEPTH: usize = 5;
pub const P_SWEEP: usize = 6;
pub const P_Q: usize = 7;
pub const P_PEAK: usize = 8;
pub const P_MIX: usize = 9;
pub const P_NUM: usize = 10;

pub const M_DEEP: u32 = 0;
pub const M_ORBIT: u32 = 1;
pub const M_GALAXY: u32 = 2;
pub const M_QUANT: u32 = 3;
pub const M_EQWAVE: u32 = 4;
pub const M_EQRAND: u32 = 5;
pub const M_DOPPLER: u32 = 6;
pub const M_ROTARY: u32 = 7;
pub const M_XPHASER: u32 = 8;
pub const M_XFLANGE: u32 = 9;
pub const M_XJET: u32 = 10;
pub const M_NUM: u32 = 11;

pub const MODE_NAMES: [&[u8]; M_NUM as usize] = [
    b"DEEP", b"ORBIT", b"GALAXY", b"QUANT", b"EQ WAVE", b"EQ RAND", b"DOPPLER", b"ROTARY",
    b"XPHASER", b"XFLANGE", b"XJET",
];

const TWO_PI: f32 = 6.28318530718;

#[derive(Clone, Copy)]
#[repr(C)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: [f32; 2],
    z2: [f32; 2],
}

impl Biquad {
    const NEW: Biquad = Biquad { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: [0.0; 2], z2: [0.0; 2] };
}

/// Lo stato completo, nello spazio di lavoro degli effetti (azzerato e poi
/// inizializzato da `init`).
#[repr(C)]
pub struct Orbital {
    /// Valori dei parametri come in ORBITAL14 (0..1; MODE a parte).
    pub p: [f32; P_NUM],
    sm: [f32; P_NUM],
    pub mode: u32,
    /// Frequenza di campionamento del mixer, e i filtri delle bande.
    rate: f32,
    bands: [f32; 3],
    lp: [[f32; 3]; 2],
    phase: f32,
    pan: [f32; 4],
    eq: [f32; 4],
    rpos: [f32; 4],
    req: [f32; 4],
    tpos: [f32; 4],
    teq: [f32; 4],
    pw: [f32; 2],
    dly: [f32; 4],
    dly_t: [f32; 4],
    dark: [f32; 4],
    blp: [[f32; 2]; 4],
    mph: [f32; NMUL],
    dw: u32,
    samples: u32,
    rng: u32,
    horn_ph: f32,
    drum_ph: f32,
    horn_hz: f32,
    drum_hz: f32,
    peak: [Biquad; 2],
    xst: i32,
    xfb: f32,
    xa: [f32; 2],
    xas: [f32; 2],
    xs: [[f32; 16]; 2],
    xfbs: [f32; 2],
    xd: [f32; 2],
    xd_t: [f32; 2],
    /// Linee del Doppler e del flanger: 4 bande x 2 canali.
    dl: [[f32; DN]; 8],
}

impl Orbital {
    /// Valori iniziali di ORBITAL14 (SPEED 409, SPREAD 921, MODE ORBIT, EQ AMT 850,
    /// MOTION 700, DEPTH 450, SWEEP 800, Q 650, PEAK 850, MIX 1000).
    /// `rate`: campioni al secondo, 48000 o 44100.
    pub fn init(&mut self, rate: f32) {
        self.rate = rate;
        self.bands = if rate < 46_000.0 { BANDS_44K1 } else { BANDS };
        self.p = [0.0; P_NUM];
        self.p[P_SPEED] = 409.0 / 1023.0;
        self.p[P_SPREAD] = 921.0 / 1023.0;
        self.p[P_EQAMT] = 0.85;
        self.p[P_MOTION] = 0.7;
        self.p[P_DEPTH] = 0.45;
        self.p[P_SWEEP] = 0.8;
        self.p[P_Q] = 0.65;
        self.p[P_PEAK] = 0.85;
        self.p[P_MIX] = 1.0;
        self.mode = M_ORBIT;
        self.sm = self.p;
        self.xst = 8;
        self.xfb = 0.0;
        self.xa = [0.0; 2];
        self.xas = [0.0; 2];
        self.xs = [[0.0; 16]; 2];
        self.xfbs = [0.0; 2];
        self.xd = [rate / 500.0; 2];
        self.xd_t = [rate / 500.0; 2];
        self.pw = [0.0; 2];
        self.clear();
    }

    pub fn clear(&mut self) {
        self.lp = [[0.0; 3]; 2];
        self.phase = 0.0;
        self.samples = 0;
        self.mph = [0.0; NMUL];
        for k in 0..4 {
            self.pan[k] = 0.0;
            self.eq[k] = 1.0;
            self.rpos[k] = 0.0;
            self.req[k] = 0.0;
            self.tpos[k] = 0.0;
            self.teq[k] = 0.0;
            self.dly[k] = 6.0 * (self.rate / 1000.0);
            self.dly_t[k] = 6.0 * (self.rate / 1000.0);
            self.dark[k] = 1.0;
            self.blp[k] = [0.0; 2];
        }
        for line in self.dl.iter_mut() {
            for s in line.iter_mut() {
                *s = 0.0;
            }
        }
        self.dw = 0;
        for b in 0..2 {
            self.peak[b] = Biquad::NEW;
            update_peak(&mut self.peak[b], if b != 0 { 1800.0 } else { 450.0 }, 0.0, 1.0, self.rate);
        }
        self.horn_ph = 0.0;
        self.drum_ph = 0.0;
        self.horn_hz = 0.8;
        self.drum_hz = 0.67;
        self.rng = 0x53A4_1F21;
    }

    pub fn set_mode(&mut self, mode: u32) {
        self.mode = if mode >= M_NUM { M_NUM - 1 } else { mode };
    }

    /// Un campione stereo della mandata; restituisce solo il trattato.
    #[inline(never)]
    pub fn process_sample(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        let mode = self.mode;
        let dop = mode == M_DOPPLER || mode == M_ROTARY;
        for i in 0..P_NUM {
            // Lands on the value: no denormals left behind with a knob at 0
            // (the only difference from the C, below 1e-6).
            let d = self.p[i] - self.sm[i];
            self.sm[i] = if d > -1e-6 && d < 1e-6 { self.p[i] } else { self.sm[i] + d * 0.002 };
        }
        let s = self.sm;
        let (speed, width, amount, motion, mix, depth) =
            (s[P_SPEED], s[P_SPREAD], s[P_EQAMT], s[P_MOTION], s[P_MIX], s[P_DEPTH]);
        let (sweep, resonance, eqmix) = (s[P_SWEEP], s[P_Q], s[P_PEAK]);
        let n = self.samples;
        self.samples = n.wrapping_add(1);
        if n & 31 == 0 {
            self.control(mode, speed, width, amount, motion, depth, sweep, resonance, eqmix);
        }
        if dop {
            for b in 0..4 {
                self.dly[b] += (self.dly_t[b] - self.dly[b]) * 0.02;
            }
        }
        let input = [in_l, in_r];
        let mut wet_l = 0.0f32;
        let mut wet_r = 0.0f32;
        let dw = self.dw as usize;
        for c in 0..2 {
            let mut x = input[c];
            let mut filtered = run_peak(&mut self.peak[0], c, x);
            filtered = run_peak(&mut self.peak[1], c, filtered);
            x = x * (1.0 - eqmix) + filtered * eqmix;
            if mode >= M_XPHASER {
                x = self.xfx(c, x, mode);
            }
            for k in 0..3 {
                self.lp[c][k] += self.bands[k] * (x - self.lp[c][k]);
            }
            let lp = self.lp[c];
            let band = [lp[0], lp[1] - lp[0], lp[2] - lp[1], x - lp[2]];
            for b in 0..4 {
                let mut v = band[b];
                if dop {
                    let line = b * 2 + c;
                    self.dl[line][dw] = v;
                    v = read_h(&self.dl[line], self.dw, self.dly[b]);
                    self.blp[b][c] += (v - self.blp[b][c]) * self.dark[b];
                    v = self.blp[b][c];
                }
                v *= self.eq[b];
                let left = 0.5 * (1.0 - self.pan[b]);
                let right = 1.0 - left;
                wet_l += v * (0.8 * left + if c == 0 { 0.2 } else { 0.0 });
                wet_r += v * (0.8 * right + if c == 1 { 0.2 } else { 0.0 });
            }
        }
        if dop || mode >= M_XFLANGE {
            self.dw = (self.dw + 1) & DM as u32;
        }
        wet_l *= 0.78;
        wet_r *= 0.78;
        let l = in_l * (1.0 - mix) + wet_l * mix;
        let r = in_r * (1.0 - mix) + wet_r * mix;
        (lim(l / (1.0 + 0.18 * absf(l))), lim(r / (1.0 + 0.18 * absf(r))))
    }

    #[allow(clippy::too_many_arguments)]
    fn control(
        &mut self,
        mode: u32,
        speed: f32,
        width: f32,
        amount: f32,
        motion: f32,
        depth: f32,
        sweep: f32,
        resonance: f32,
        eqmix: f32,
    ) {
        let hz = 0.012 * fpow2(speed * 11.3807);
        let dph = hz * 32.0 / self.rate;
        self.phase += dph;
        const MUL: [f32; NMUL] = [0.35, 0.27, 0.7, 1.25, 0.8, 1.6];
        for k in 0..NMUL {
            self.mph[k] += dph * MUL[k];
            if self.mph[k] >= 1.0 {
                self.mph[k] -= 1.0;
            }
        }
        if self.phase >= 1.0 {
            self.phase -= (self.phase as i32) as f32;
            for b in 0..4 {
                self.tpos[b] = self.rnd();
                self.teq[b] = self.rnd();
            }
            self.pw[0] = self.rnd();
            self.pw[1] = self.rnd();
        }
        for b in 0..4 {
            self.rpos[b] += 0.09 * (self.tpos[b] - self.rpos[b]);
            self.req[b] += 0.09 * (self.teq[b] - self.req[b]);
        }
        let t = TWO_PI * self.phase;
        let t035 = TWO_PI * self.mph[0];
        let t027 = TWO_PI * self.mph[1];
        let t07 = TWO_PI * self.mph[2];
        if mode >= M_XPHASER {
            self.xcontrol(mode, t, width, amount, motion, depth, sweep, resonance, eqmix);
            return;
        }
        let q = 0.65 + 17.35 * resonance * resonance;
        for k in 0..2 {
            let offset = if k != 0 { 2.0943951 } else { 0.0 };
            let mut wave = fsin(t + offset);
            if mode == M_EQRAND {
                wave = 0.65 * self.req[k] + 0.35 * fsin(t + offset);
            } else if mode == M_QUANT {
                wave = 0.5 * self.req[k] + 0.5 * fsin(2.0 * t + offset);
            }
            let center = (if k != 0 { 2400.0 } else { 480.0 }) * fpow2(5.0 * sweep * wave);
            let mut envelope = fcos(t + if k != 0 { 1.6 } else { 0.0 });
            if mode == M_EQRAND {
                envelope = self.req[k];
            }
            if mode == M_GALAXY {
                envelope = fcos(t * 2.0 + offset);
            }
            let db = 24.0 * amount * eqmix * envelope;
            update_peak(&mut self.peak[k], clipf(center, 55.0, 12500.0), db, q, self.rate);
        }
        if mode == M_DOPPLER {
            self.doppler(hz, width, amount, motion, depth);
            return;
        }
        if mode == M_ROTARY {
            self.rotary(speed, width, amount, motion, depth);
            return;
        }
        for b in 0..4 {
            let bf = b as f32;
            let a = t + bf * 1.570796327;
            let sign = if b & 1 != 0 { -1.0 } else { 1.0 };
            let (pos, env) = match mode {
                M_DEEP => (fsin(t035 + bf * 1.57), fcos(t027 + bf * 1.5)),
                M_ORBIT => (fsin(t * sign + bf * 0.87), fcos(t + bf * 1.57)),
                M_GALAXY => {
                    let expand = 0.5 + 0.5 * fsin(t07);
                    (sign * expand * fsin(t + bf * 0.51), fcos(t * 2.0 + bf * 0.9))
                }
                M_QUANT => (
                    0.8 * self.rpos[b] + 0.2 * fsin(t * 3.0 + bf),
                    0.8 * self.req[b] + 0.2 * fsin(t * 2.0 + bf),
                ),
                M_EQWAVE => (fsin(a), fsin(a)),
                _ => (self.rpos[b], self.req[b]),
            };
            let anchor = if b == 0 { 0.25 } else if b == 1 { 0.65 } else { 1.0 };
            self.pan[b] = clipf(pos * width * motion * anchor, -1.0, 1.0);
            let db = (if mode >= M_EQWAVE { 18.0 } else { 12.0 }) * amount * env;
            self.eq[b] = fpow2(db * 0.05 * 3.3219281);
            if mode < M_EQWAVE {
                self.eq[b] *= 1.0 - 0.55 * depth * (0.5 + 0.5 * fcos(t07 + bf));
            }
        }
    }

    fn doppler(&mut self, hz: f32, width: f32, amount: f32, motion: f32, depth: f32) {
        const RATIO: [f32; 4] = [1.0, -1.25, 0.8, 1.6];
        const OFF: [f32; 4] = [0.0, 1.9, 3.6, 5.1];
        const IDX: [i8; 4] = [-1, 3, 4, 5];
        for b in 0..4 {
            let ph = if IDX[b] < 0 { self.phase } else { self.mph[IDX[b] as usize] };
            let th = TWO_PI * ph * (if RATIO[b] < 0.0 { -1.0 } else { 1.0 }) + OFF[b];
            let x = fcos(th);
            let z = fsin(th);
            let anchor = if b == 0 { 0.35 } else if b == 1 { 0.7 } else { 1.0 };
            self.pan[b] = clipf(x * width * anchor, -1.0, 1.0);
            let dist = 1.0 + z * motion * 0.75;
            let mut g = 1.0 / dist;
            if g > 2.5 {
                g = 2.5;
            }
            self.eq[b] = g * (1.0 + amount * 0.3 * (1.0 - dist));
            let fc = 16000.0 * fpow2(-z * motion * 2.2 - 0.6);
            let xx = 6.2831853 * (if fc > 18000.0 { 18000.0 } else { fc }) / self.rate;
            self.dark[b] = xx / (1.0 + xx);
            let w = 6.2831853 * hz * absf(RATIO[b]);
            let mut amp = depth * 0.06 / (if w > 0.01 { w } else { 0.01 });
            if amp > 0.0045 {
                amp = 0.0045;
            }
            self.dly_t[b] = (0.0062 + z * amp) * self.rate;
        }
    }

    fn rotary(&mut self, speed: f32, width: f32, amount: f32, motion: f32, depth: f32) {
        let veloce = speed >= 0.5;
        let horn_t = if veloce { 6.8 } else { 0.8 };
        let drum_t = if veloce { 5.9 } else { 0.67 };
        let dt = 32.0 / self.rate;
        self.horn_hz += (horn_t - self.horn_hz) * (dt / 0.8);
        self.drum_hz += (drum_t - self.drum_hz) * (dt / 3.0);
        self.horn_ph += self.horn_hz * dt;
        if self.horn_ph >= 1.0 {
            self.horn_ph -= 1.0;
        }
        self.drum_ph += self.drum_hz * dt;
        if self.drum_ph >= 1.0 {
            self.drum_ph -= 1.0;
        }
        for b in 0..4 {
            let horn = b >= 2;
            let th = TWO_PI * (if horn { self.horn_ph } else { self.drum_ph })
                + if b & 1 != 0 { 0.35 } else { 0.0 };
            let s = fsin(th);
            let c = fcos(th);
            self.pan[b] = clipf(s * width * (if horn { 0.9 } else { 0.6 }), -1.0, 1.0);
            let am = 1.0 - motion * (if horn { 0.45 } else { 0.3 }) * (0.5 - 0.5 * c);
            self.eq[b] = am * (1.0 + amount * 0.15 * c) * 2.0;
            let xx = 6.2831853 * (if horn { 9000.0 + 6000.0 * c } else { 5000.0 + 2000.0 * c })
                / self.rate;
            self.dark[b] = xx / (1.0 + xx);
            self.dly_t[b] =
                (if horn { 1.2 + depth * 0.9 * s } else { 1.0 + depth * 0.35 * s }) * (self.rate / 1000.0);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn xcontrol(
        &mut self,
        mode: u32,
        t: f32,
        width: f32,
        amount: f32,
        motion: f32,
        depth: f32,
        sweep: f32,
        resonance: f32,
        eqmix: f32,
    ) {
        let off_r = TWO_PI * width * 0.5;
        let l_l = fsin(t);
        let l_r = fsin(t + off_r);
        let q = 0.65 + 17.35 * resonance * resonance;
        let bdb = 24.0 * eqmix;
        if mode == M_XPHASER {
            self.xst = 4 + 2 * ((depth * 6.0 + 0.5) as i32);
            self.xfb = amount * 0.95;
            let fc0 = 90.0 * fpow2(sweep * 5.6);
            let oct = motion * 3.0;
            let f_l = clipf(fc0 * fpow2(oct * l_l), 30.0, 16000.0);
            let f_r = clipf(fc0 * fpow2(oct * l_r), 30.0, 16000.0);
            let a_l = coef_a(f_l, self.rate);
            let a_r = coef_a(f_r, self.rate);
            self.xas[0] = (a_l - self.xa[0]) * (1.0 / 32.0);
            self.xas[1] = (a_r - self.xa[1]) * (1.0 / 32.0);
            let fm = (f_l + f_r) * 0.5;
            update_peak(&mut self.peak[0], clipf(fm, 55.0, 12500.0), bdb, q, self.rate);
            update_peak(&mut self.peak[1], clipf(fm * 2.2, 55.0, 12500.0), bdb * 0.8, q, self.rate);
        } else {
            let jet = mode == M_XJET;
            self.xfb = amount * 0.97 * if jet { -1.0 } else { 1.0 };
            let man = (0.3 + sweep * 9.7) * 0.001;
            let dep = motion * 0.008;
            let d_l = man + dep * (0.5 + 0.5 * l_l);
            let d_r = man + dep * (0.5 + 0.5 * l_r);
            self.xd_t[0] = d_l * self.rate;
            self.xd_t[1] = d_r * self.rate;
            let dm = (d_l + d_r) * 0.5;
            let f1 = if jet { 0.5 / dm } else { 1.0 / dm };
            update_peak(&mut self.peak[0], clipf(f1, 55.0, 12500.0), bdb, q, self.rate);
            update_peak(
                &mut self.peak[1],
                clipf(f1 * if jet { 3.0 } else { 2.0 }, 55.0, 12500.0),
                bdb * 0.8,
                q,
                self.rate,
            );
        }
        for b in 0..4 {
            let sign = if b & 1 != 0 { -1.0 } else { 1.0 };
            let pos = fsin(t * sign + b as f32 * 0.87);
            let anchor = if b == 0 { 0.25 } else if b == 1 { 0.65 } else { 1.0 };
            self.pan[b] = clipf(pos * width * 0.85 * anchor, -1.0, 1.0);
            self.eq[b] = 1.0;
        }
    }

    fn xfx(&mut self, c: usize, x: f32, mode: u32) -> f32 {
        if mode == M_XPHASER {
            self.xa[c] += self.xas[c];
            let base = self.xa[c];
            const SP: [f32; 16] = [
                1.0, 1.07, 0.94, 1.12, 0.9, 1.05, 0.97, 1.1, 0.92, 1.03, 0.96, 1.08, 0.95, 1.06,
                0.98, 1.04,
            ];
            let ab = 1.0 - absf(base);
            let mut v = x + soft(self.xfbs[c]) * self.xfb;
            let stages = (self.xst.clamp(0, 16)) as usize;
            for k in 0..stages {
                let a = base + (SP[k] - 1.0) * 0.15 * ab;
                let y = a * v + self.xs[c][k];
                self.xs[c][k] = v - a * y;
                v = y;
            }
            self.xfbs[c] = v;
            return (x + v) * 0.5 * self.xmk();
        }
        self.xd[c] += (self.xd_t[c] - self.xd[c]) * 0.01;
        let d = if self.xd[c] < 2.0 { 2.0 } else { self.xd[c] };
        let y = read_h(&self.dl[c], self.dw, d);
        let dw = self.dw as usize;
        self.dl[c][dw] = soft(x + y * self.xfb);
        (x + y) * 0.5 * self.xmk()
    }

    #[inline(always)]
    fn xmk(&self) -> f32 {
        1.6 / (1.0 + absf(self.xfb) * 0.55)
    }

    fn rnd(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 65535) as f32 * (2.0 / 65535.0) - 1.0
    }
}

fn update_peak(f: &mut Biquad, hz: f32, db: f32, q: f32, rate: f32) {
    let w = 6.28318530718 * hz / rate;
    let sh = fsin(w * 0.5);
    let cs = 1.0 - 2.0 * sh * sh;
    let sn = fsin(w);
    let a = fpow2(db * 0.025 * 3.3219281);
    let alpha = sn / (2.0 * q);
    let inv = 1.0 / (1.0 + alpha / a);
    f.b0 = (1.0 + alpha * a) * inv;
    f.b1 = (-2.0 * cs) * inv;
    f.b2 = (1.0 - alpha * a) * inv;
    f.a1 = (-2.0 * cs) * inv;
    f.a2 = (1.0 - alpha / a) * inv;
}

#[inline(always)]
fn run_peak(f: &mut Biquad, c: usize, x: f32) -> f32 {
    let y = f.b0 * x + f.z1[c];
    f.z1[c] = f.b1 * x - f.a1 * y + f.z2[c];
    f.z2[c] = f.b2 * x - f.a2 * y;
    y
}

#[inline(always)]
fn coef_a(f: f32, rate: f32) -> f32 {
    let x = 3.14159265 * f / rate;
    let x2 = x * x;
    let t = x * (1.0 + x2 * (0.3333333 + x2 * (0.1333333 + x2 * 0.0539683)));
    (t - 1.0) / (t + 1.0)
}

#[inline(always)]
fn soft(x: f32) -> f32 {
    if x > 1.5 {
        1.0
    } else if x < -1.5 {
        -1.0
    } else {
        x - x * x * x * (4.0 / 27.0)
    }
}

#[inline(always)]
fn read_h(b: &[f32; DN], dw: u32, d: f32) -> f32 {
    let rp = dw as f32 - d;
    let mut i = rp as i32;
    if rp < 0.0 && i as f32 != rp {
        i -= 1;
    }
    let f = rp - i as f32;
    let at = |k: i32| b[(k as u32 as usize) & DM];
    let xm1 = at(i - 1);
    let x0 = at(i);
    let x1 = at(i + 1);
    let x2 = at(i + 2);
    let c1 = 0.5 * (x1 - xm1);
    let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
    let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
    ((c3 * f + c2) * f + c1) * f + x0
}

#[inline(always)]
fn absf(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

#[inline(always)]
fn lim(y: f32) -> f32 {
    let a = absf(y);
    if a <= 0.8 {
        return y;
    }
    let e = (a - 0.8) * 5.0;
    let l = 0.8 + 0.2 * e / (1.0 + e);
    if y < 0.0 { -l } else { l }
}

#[inline(always)]
fn clipf(x: f32, lo: f32, hi: f32) -> f32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// Seno con riduzione dell'argomento e polinomio di 9° grado (come in C).
#[inline(always)]
pub fn fsin(x: f32) -> f32 {
    let inv2pi = 0.159154943f32;
    let mut q = x * inv2pi;
    q -= (if q >= 0.0 { q + 0.5 } else { q - 0.5 }) as i32 as f32;
    let mut y = q * 6.28318530718;
    if y > 1.5707963 {
        y = 3.14159265 - y;
    } else if y < -1.5707963 {
        y = -3.14159265 - y;
    }
    let y2 = y * y;
    y * (1.0 - y2 * (0.16666667 - y2 * (0.0083333333 - y2 * (0.00019841270 - y2 * 0.0000027557319))))
}

#[inline(always)]
fn fcos(x: f32) -> f32 {
    fsin(x + 1.5707963)
}

/// 2^x per |x| < 30 (come in C).
#[inline(always)]
pub fn fpow2(x: f32) -> f32 {
    let neg = x < 0.0;
    let x = if neg { -x } else { x };
    let ip = x as i32;
    let f = x - ip as f32;
    let shift = if ip > 30 { 30 } else { ip };
    let r = (1u32 << shift) as f32
        * (1.0 + f * (0.69314718 + f * (0.24022651 + f * (0.05550411 + f * 0.00961813))));
    if neg { 1.0 / r } else { r }
}
