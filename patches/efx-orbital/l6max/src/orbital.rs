//! ORBITAL (SUPERORBITAL v0.2 di Mario Texture) per la L6max.
//!
//! Porta fedele di `sorgenti/superorbital/orbital.h` (NTS-1 mkII): il suono è
//! diviso in 4 bande complementari che si muovono nello stereo, con due
//! campane di EQ parametrico animate (i sei modi di ORBITAL14: DEEP, ORBIT,
//! GALAXY, QUANT, EQ WAVE, EQ RAND), più DOPPLER, ROTARY, XPHASER, XFLANGE e
//! XJET. Stesse formule e stesse approssimazioni del C (seno di 9° grado,
//! 2^x polinomiale), stesso controllo ogni 32 campioni. Dalla 1.33 lavora otto
//! campioni alla volta: i valori che scorrono (parametri, ritardi) vanno in linea
//! retta da un gruppo al successivo.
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
/// Campioni lavorati insieme: meno del ritardo più corto (0,3 ms a 44,1 kHz) e
/// dei due che la lettura vuole più avanti.
const PACK: usize = 8;
type Pack = [f32; PACK];
const STEP: f32 = 1.0 / PACK as f32;
/// Gruppi fra un controllo e l'altro.
const CONTROL: u32 = 32 / PACK as u32;
const DN: usize = 1024;
/// I primi campioni di ogni linea sono ripetuti in fondo: una lettura può
/// passare la fine.
const MORE: usize = 2 * PACK;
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
    /// Quanto di ogni banda va a sinistra e a destra, per ogni ingresso; e, sotto,
    /// lo stesso contato sui filtri da cui le bande vengono.
    gains: [[[f32; 2]; 2]; 4],
    folded: [[f32; 4]; 4],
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
    packs: u32,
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
    dl: [[f32; DN + MORE]; 8],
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
        self.packs = 0;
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

    /// Un blocco della mandata, a gruppi di `PACK`: resta solo il trattato.
    pub fn process_block(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (left, right) in left.as_chunks_mut().0.iter_mut().zip(right.as_chunks_mut().0) {
            self.process_pack(left, right);
        }
    }

    fn process_pack(&mut self, left: &mut Pack, right: &mut Pack) {
        let mode = self.mode;
        const K: f32 = over_pack(0.002);
        let peak = self.sm[P_PEAK];
        for (now, wanted) in self.sm.iter_mut().zip(&self.p) {
            let next = *now + (*wanted - *now) * K;
            // Arriva sul valore: da solo si fermerebbe un soffio prima.
            *now = if next == *now { *wanted } else { next };
        }
        let s = self.sm;
        if self.packs % CONTROL == 0 {
            self.control(
                mode, s[P_SPEED], s[P_SPREAD], s[P_EQAMT], s[P_MOTION], s[P_DEPTH], s[P_SWEEP], s[P_Q], s[P_PEAK],
            );
            self.weigh();
        }
        self.packs = self.packs.wrapping_add(1);

        let [first, second] = &mut self.peak;
        peaks(first, second, [peak, s[P_PEAK]], left, right);
        if mode == M_XPHASER {
            self.phaser(left, right);
        } else if mode >= M_XFLANGE {
            self.flanger(left, right);
        }
        if mode == M_DOPPLER || mode == M_ROTARY {
            self.turning(left, right);
        } else {
            self.still(left, right);
        }
        for (l, r) in left.iter_mut().zip(right) {
            (*l, *r) = (*l * 0.78, *r * 0.78);
            (*l, *r) = (lim(*l / (1.0 + 0.18 * absf(*l))), lim(*r / (1.0 + 0.18 * absf(*r))));
        }
    }

    /// I guadagni delle bande dopo un controllo. Le bande sono differenze fra i
    /// filtri: tanto vale pesare direttamente i filtri.
    fn weigh(&mut self) {
        for ((gains, pan), eq) in self.gains.iter_mut().zip(self.pan).zip(self.eq) {
            let left = 0.4 * (1.0 - pan);
            let right = 0.8 - left;
            *gains = [[eq * (left + 0.2), eq * right], [eq * left, eq * (right + 0.2)]];
        }
        for (n, folded) in self.folded.iter_mut().enumerate() {
            let mut next = 0.0;
            for (folded, gains) in folded.iter_mut().zip(&self.gains).rev() {
                let here = gains[n >> 1][n & 1];
                *folded = here - next;
                next = here;
            }
        }
    }

    /// Le quattro bande ai loro posti.
    #[inline(never)]
    fn still(&mut self, left: &mut Pack, right: &mut Pack) {
        let g = &self.folded;
        let [k0, k1, k2] = self.bands;
        let ([mut a0, mut a1, mut a2], [mut b0, mut b1, mut b2]) = (self.lp[0], self.lp[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let (x, y) = (*l, *r);
            a0 += k0 * (x - a0);
            b0 += k0 * (y - b0);
            a1 += k1 * (x - a1);
            b1 += k1 * (y - b1);
            a2 += k2 * (x - a2);
            b2 += k2 * (y - b2);
            *l = a0 * g[0][0] + a1 * g[0][1] + a2 * g[0][2] + x * g[0][3]
                + b0 * g[2][0] + b1 * g[2][1] + b2 * g[2][2] + y * g[2][3];
            *r = a0 * g[1][0] + a1 * g[1][1] + a2 * g[1][2] + x * g[1][3]
                + b0 * g[3][0] + b1 * g[3][1] + b2 * g[3][2] + y * g[3][3];
        }
        self.lp = [[a0, a1, a2], [b0, b1, b2]];
    }

    /// DOPPLER e ROTARY: ogni banda sulla sua linea, letta a una distanza che si
    /// muove, e più scura quando si allontana.
    #[inline(never)]
    fn turning(&mut self, left: &mut Pack, right: &mut Pack) {
        let w = self.dw as usize & DM;
        let [k0, k1, k2] = self.bands;
        let [low_a, low_b, mid_a, mid_b, high_a, high_b, top_a, top_b] = &mut self.dl;
        let into = [low_a, low_b, mid_a, mid_b, high_a, high_b, top_a, top_b].map(|line| run(line, w));
        for (c, x) in [&*left, &*right].into_iter().enumerate() {
            let [mut a0, mut a1, mut a2] = self.lp[c];
            for (n, x) in x.iter().enumerate() {
                a0 += k0 * (x - a0);
                a1 += k1 * (x - a1);
                a2 += k2 * (x - a2);
                into[c][n] = a0;
                into[2 + c][n] = a1 - a0;
                into[4 + c][n] = a2 - a1;
                into[6 + c][n] = x - a2;
            }
            self.lp[c] = [a0, a1, a2];
        }
        self.advance(8);
        const K: f32 = over_pack(0.02);
        // Copiare costa meno che azzerare: la prima banda scrive sopra.
        let mut out = [*left, *right];
        let mut keep = 0.0;
        for b in 0..4 {
            let from = self.dly[b];
            self.dly[b] = from + (self.dly_t[b] - from) * K;
            if let Some([one, two]) = self.dl.as_chunks::<2>().0.get(b) {
                hermite([one, two], w, [from, self.dly[b]], &mut out);
            }
            let (dark, [mut a, mut z]) = (self.dark[b], self.blp[b]);
            let [[al, ar], [zl, zr]] = self.gains[b];
            for (((l, r), x), y) in left.iter_mut().zip(right.iter_mut()).zip(&out[0]).zip(&out[1]) {
                a += (*x - a) * dark;
                z += (*y - z) * dark;
                *l = *l * keep + a * al + z * zl;
                *r = *r * keep + a * ar + z * zr;
            }
            keep = 1.0;
            self.blp[b] = [a, z];
        }
    }

    /// Le prime `lines` linee hanno un gruppo in più.
    #[inline(always)]
    fn advance(&mut self, lines: usize) {
        let w = self.dw as usize & DM;
        if w < MORE {
            for line in self.dl.iter_mut().take(lines) {
                let written: Pack = *run(line, w);
                *run(line, DN + w) = written;
            }
        }
        self.dw = (self.dw + PACK as u32) & DM as u32;
    }

    #[inline(never)]
    fn phaser(&mut self, left: &mut Pack, right: &mut Pack) {
        // (SP - 1) * 0.15, SP = 1, 1.07, 0.94, 1.12, 0.9, 1.05, 0.97, 1.1, 0.92, 1.03, 0.96...
        const APART: [f32; 16] = [
            0.0, 0.0105, -0.009, 0.018, -0.015, 0.0075, -0.0045, 0.015, -0.012, 0.0045, -0.006, 0.012, -0.0075, 0.009,
            -0.003, 0.006,
        ];
        let stages = self.xst.clamp(0, 16) as usize;
        let makeup = 0.5 * self.xmk();
        let [states_l, states_r] = &mut self.xs;
        for (l, r) in left.iter_mut().zip(right) {
            self.xa[0] += self.xas[0];
            self.xa[1] += self.xas[1];
            let ([a, b], [sa, sb]) = (self.xa, self.xfbs);
            let (wide_a, wide_b) = (1.0 - absf(a), 1.0 - absf(b));
            let (mut v, mut w) = (*l + soft(sa) * self.xfb, *r + soft(sb) * self.xfb);
            for ((s, t), apart) in states_l.iter_mut().zip(states_r.iter_mut()).zip(&APART).take(stages) {
                let (ka, kb) = (a + apart * wide_a, b + apart * wide_b);
                let (y, z) = (*s + ka * v, *t + kb * w);
                *s = v - ka * y;
                *t = w - kb * z;
                (v, w) = (y, z);
            }
            self.xfbs = [v, w];
            *l = (*l + v) * makeup;
            *r = (*r + w) * makeup;
        }
    }

    #[inline(never)]
    fn flanger(&mut self, left: &mut Pack, right: &mut Pack) {
        const K: f32 = over_pack(0.01);
        let w = self.dw as usize & DM;
        let makeup = 0.5 * self.xmk();
        for (c, x) in [left, right].into_iter().enumerate() {
            let from = self.xd[c];
            self.xd[c] = from + (self.xd_t[c] - from) * K;
            // Never nearer than what is written, with the two samples ahead.
            let near = |d: f32| if d < PACK as f32 + 2.0 { PACK as f32 + 2.0 } else { d };
            let mut back = [*x, *x];
            hermite([&self.dl[c]; 2], w, [near(from), near(self.xd[c])], &mut back);
            for ((x, y), into) in x.iter_mut().zip(&back[0]).zip(run(&mut self.dl[c], w)) {
                *into = soft(*x + y * self.xfb);
                *x = (*x + y) * makeup;
            }
        }
        self.advance(2);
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

/// Quello che un coefficiente per campione diventa in un gruppo.
const fn over_pack(k: f32) -> f32 {
    let mut left = 1.0 - k;
    let mut n = PACK;
    while n > 1 {
        left *= left;
        n /= 2;
    }
    1.0 - left
}

/// Le due campane in fila su tutti e due i lati, mescolate con l'ingresso di
/// `amount`. In una campana `b1` e `a1` sono lo stesso numero.
#[inline(never)]
fn peaks(first: &mut Biquad, second: &mut Biquad, amount: [f32; 2], left: &mut Pack, right: &mut Pack) {
    let step = (amount[1] - amount[0]) * STEP;
    let mut wet = amount[0];
    let mut filtered = [*left, *right];
    for f in [first, second] {
        let (b0, a1, b2, a2) = (f.b0, f.a1, f.b2, f.a2);
        let ([mut la, mut ra], [mut lb, mut rb]) = (f.z1, f.z2);
        let [l, r] = &mut filtered;
        for (l, r) in l.iter_mut().zip(r) {
            let (y, z) = (la + b0 * *l, ra + b0 * *r);
            la = lb + a1 * (*l - y);
            ra = rb + a1 * (*r - z);
            lb = b2 * *l - a2 * y;
            rb = b2 * *r - a2 * z;
            (*l, *r) = (y, z);
        }
        (f.z1, f.z2) = ([la, ra], [lb, rb]);
    }
    let [l, r] = &filtered;
    for (((left, right), l), r) in left.iter_mut().zip(right).zip(l).zip(r) {
        wet += step;
        *left += (*l - *left) * wet;
        *right += (*r - *right) * wet;
    }
}

/// `PACK` posti di fila da `at`, sempre dentro la linea.
#[inline(always)]
fn run(line: &mut [f32; DN + MORE], at: usize) -> &mut Pack {
    let at = if at > DN + MORE - PACK { 0 } else { at };
    unsafe { &mut *line.as_mut_ptr().add(at).cast::<Pack>() }
}

/// Un gruppo da due linee alla stessa distanza, che va da `d[0]` a `d[1]`
/// campioni, con la lettura cubica; `w` è dove il gruppo è scritto.
#[inline(always)]
fn hermite(lines: [&[f32; DN + MORE]; 2], w: usize, d: [f32; 2], out: &mut [Pack; 2]) {
    let whole = d[0] as i32;
    let delta = ((d[1] - d[0]) * (65536.0 / PACK as f32)) as i32;
    // In 65536esimi di campione, da due campioni prima.
    let step = 65536 - delta;
    let start = 65536 - ((d[0] - whole as f32) * 65536.0) as i32 - delta;
    let base = (w as i32 - whole - 2) & DM as i32;
    let last = start + (PACK as i32 - 1) * step;
    let (low, high) = if last < start { (last, start) } else { (start, last) };
    if base + (low >> 16) >= 0 && base + (high >> 16) + 3 < (DN + MORE) as i32 {
        unsafe { cubic(lines.map(|line| line.as_ptr().add(base as usize)), start, step, out) };
        return;
    }
    let mut place = start;
    for n in 0..PACK {
        let f = (place & 0xffff) as f32 * (1.0 / 65536.0);
        for (line, out) in lines.iter().zip(out.iter_mut()) {
            let at = |k: i32| line[((base + (place >> 16) + k) & DM as i32) as usize];
            out[n] = curve([at(0), at(1), at(2), at(3)], f);
        }
        place += step;
    }
}

/// La curva fra il secondo e il terzo di quattro campioni.
#[inline(always)]
fn curve([xm1, x0, x1, x2]: [f32; 4], f: f32) -> f32 {
    let c1 = 0.5 * (x1 - xm1);
    let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
    let c2 = xm1 - x0 + c1 - c3;
    ((c3 * f + c2) * f + c1) * f + x0
}

/// Il giro di `hermite`; ogni posto e i tre dopo devono stare nelle linee.
#[cfg(not(target_arch = "arm"))]
unsafe fn cubic(lines: [*const f32; 2], start: i32, step: i32, out: &mut [Pack; 2]) {
    let mut place = start;
    for n in 0..PACK {
        let f = (place & 0xffff) as f32 * (1.0 / 65536.0);
        for (line, out) in lines.iter().zip(out.iter_mut()) {
            out[n] = curve(unsafe { *line.offset((place >> 16) as isize).cast::<[f32; 4]>() }, f);
        }
        place += step;
    }
}

/// Lo stesso per il Cortex-M7, le due linee intrecciate.
#[cfg(target_arch = "arm")]
#[inline(never)]
unsafe fn cubic(lines: [*const f32; 2], start: i32, step: i32, out: &mut [Pack; 2]) {
    let [a, b] = out;
    unsafe {
        core::arch::asm!(
            "2:",
            "asr {t}, {place}, #16",
            "uxth {f}, {place}",
            "add {p}, {la}, {t}, lsl #2",
            "add {q}, {lb}, {t}, lsl #2",
            "vmov s0, {f}",
            "vldmia {p}, {{s4-s7}}",
            "vcvt.f32.u32 s0, s0, #16",
            "vldmia {q}, {{s8-s11}}",
            "vsub.f32 s12, s6, s4",
            "vsub.f32 s15, s10, s8",
            "vsub.f32 s13, s7, s4",
            "vsub.f32 s16, s11, s8",
            "vsub.f32 s14, s5, s6",
            "vsub.f32 s17, s9, s10",
            "vmul.f32 s12, s12, s2",
            "vmul.f32 s15, s15, s2",
            "vmul.f32 s13, s13, s2",
            "vmul.f32 s16, s16, s2",
            "vmla.f32 s13, s14, s3",
            "vmla.f32 s16, s17, s3",
            "vsub.f32 s14, s4, s5",
            "vsub.f32 s17, s8, s9",
            "vadd.f32 s14, s14, s12",
            "vadd.f32 s17, s17, s15",
            "vsub.f32 s14, s14, s13",
            "vsub.f32 s17, s17, s16",
            "add {place}, {place}, {step}",
            "vmla.f32 s14, s13, s0",
            "vmla.f32 s17, s16, s0",
            "subs {n}, {n}, #1",
            "vmla.f32 s12, s14, s0",
            "vmla.f32 s15, s17, s0",
            "vmla.f32 s5, s12, s0",
            "vmla.f32 s9, s15, s0",
            "vstmia {a}!, {{s5}}",
            "vstmia {b}!, {{s9}}",
            "bne 2b",
            t = out(reg) _, f = out(reg) _, p = out(reg) _, q = out(reg) _,
            la = in(reg) lines[0], lb = in(reg) lines[1],
            place = inout(reg) start => _, step = in(reg) step, n = inout(reg) PACK => _,
            a = inout(reg) a.as_mut_ptr() => _, b = inout(reg) b.as_mut_ptr() => _,
            in("s2") 0.5f32, in("s3") 1.5f32, out("s0") _,
            out("s4") _, out("s5") _, out("s6") _, out("s7") _, out("s8") _, out("s9") _, out("s10") _, out("s11") _,
            out("s12") _, out("s13") _, out("s14") _, out("s15") _, out("s16") _, out("s17") _, options(nostack))
    }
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
