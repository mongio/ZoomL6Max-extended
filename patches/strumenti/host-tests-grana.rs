//! Prove sul computer del motore di GRANA.
use crate::grana::*;
use crate::math::exp2;

pub fn zeroed<T>() -> Box<T> { unsafe { Box::from_raw(std::alloc::alloc_zeroed(std::alloc::Layout::new::<T>()) as *mut T) } }
struct Rnd(u32);
impl Rnd {
    fn next(&mut self) -> u32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0 }
    fn to(&mut self, top: u32) -> u32 { (self.next() >> 8) % (top + 1) }
}
fn values() -> Values {
    let mut v: Values = [0; COUNT];
    v[AREA] = 100; v[SIZE] = 40; v[DENSITY] = 44; v[PITCH] = 24; v[KNOB + 3] = 50; v[ATTACK] = 10; v[RELEASE] = 30;
    v[CUTOFF] = 200; v[TEMPO] = 100; v[RESTART] = 1;
    v[LFO + 1] = 20; v[LFO + 2] = 100; v[LFO + 5] = 20; v[LFO + 6] = 100;
    for n in 0..4 { v[VOLUMES + n] = 100; v[PITCHES + n] = 120; v[PANS + n] = 100; v[STARTS + n] = 100; v[AREAS + n] = 100; }
    v
}
fn now() -> Now {
    let off = Key { gate: false, count: 0, note: 0.0, velocity: 1.0 };
    Now { rate: 48000.0, keys: [Key { gate: true, count: 1, ..off }, off, off, off], bend: 0.0, beats: 0.0, beat: 2.0 / 48000.0, muted: 0, voices: 4, grains: 8, separate: false }
}
pub const NO: Sound = Sound { data: &[], frames: 0, rate: 1.0, gain: 1.0, live: false, frozen: false, write: 0, generation: 0, closing: false };
pub fn sound(data: &[i16]) -> Sound<'_> { Sound { data, frames: data.len() as u32 - 1, ..NO } }
fn tone(hz: f32, frames: usize) -> Vec<i16> {
    let mut d: Vec<i16> = (0..frames).map(|i| ((i as f64 * hz as f64 / 48000.0 * std::f64::consts::TAU).sin() * 20000.0) as i16).collect();
    d.push(d[0]); d
}
pub struct Run { pub e: Box<Engine>, s: Box<[[f32; STRING]; 4]>, pub now: Now }
impl Run {
    pub fn new() -> Self { Run { e: zeroed(), s: zeroed(), now: now() } }
    pub fn block(&mut self, v: &Values, sounds: &[Sound; 4]) -> [[f32; 64]; 4] {
        let mut out = [[0.0; 64]; 4];
        self.e.render(v, &self.now, sounds, &mut self.s, &mut out);
        self.now.beats = (self.now.beats + self.now.beat * 64.0) % 16.0;
        out
    }
    fn many(&mut self, v: &Values, sounds: &[Sound; 4], blocks: usize) -> [Vec<f32>; 4] {
        let mut all: [Vec<f32>; 4] = Default::default();
        for _ in 0..blocks { for (a, o) in all.iter_mut().zip(self.block(v, sounds)) { a.extend(o); } }
        all
    }
}
fn rms(a: &[f32]) -> f32 { (a.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / a.len() as f64).sqrt() as f32 }
/// La frequenza piu' forte fra `lo` e `hi`, a passi di 1 Hz.
fn loudest(a: &[f32], lo: usize, hi: usize, rate: f32) -> usize {
    (lo..hi).map(|f| {
        let w = f as f64 * std::f64::consts::TAU / rate as f64; let (mut c, mut s) = (0.0, 0.0);
        for (i, x) in a.iter().enumerate() { let h = 0.5 - 0.5 * (i as f64 / a.len() as f64 * std::f64::consts::TAU).cos(); c += *x as f64 * h * (w * i as f64).cos(); s += *x as f64 * h * (w * i as f64).sin(); }
        (f, c * c + s * s)
    }).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
}

#[test] fn grana_in_tune() {
    let data = tone(500.0, 96_000);
    // FORMANTI e RISONATORE suonano la nota, non il campione.
    let noise: Vec<i16> = { let mut r = Rnd(5); (0..48001).map(|_| (r.next() >> 17) as i16).collect() };
    for rate in crate::RATES {
        let at = |rate: f32| { let mut r = Run::new(); r.now.rate = rate; r };
        // I file sono a 48 kHz.
        let file = |d| Sound { rate: 48000.0 / rate, ..sound(d) };
        for (note, want) in [(0.0, 500.0), (12.0, 1000.0), (-12.0, 250.0), (7.0, 749.2)] {
            let mut r = at(rate); r.now.keys[0].note = note; let mut v = values(); v[SIZE] = 55;
            let a = r.many(&v, &[file(&data), NO, NO, NO], 750);
            let f = loudest(&a[0][24000..], 200, 1100, rate) as f32;
            println!("a {rate}, nota {note}: {f} Hz"); assert!((f - want).abs() <= 2.0, "{f} {want}");
        }
        for (engine, d) in [(FORMANT, &data), (RESONATOR, &noise)] {
            let mut r = at(rate); let mut v = values(); v[ENGINE] = engine; v[KNOB..KNOB + 4].copy_from_slice(&KNOBS[engine as usize]);
            if engine == FORMANT { v[KNOB + 2] = 0; v[KNOB + 3] = 0; } else { v[KNOB] = 95; v[KNOB + 3] = 100; v[SIZE] = 5; v[DENSITY] = 60; }
            let a = r.many(&v, &[file(d), NO, NO, NO], 1500);
            let peak = loudest(&a[0][48000..], 100, 1000, rate) as f32; let turns = peak / 261.63;
            println!("a {rate}, motore {engine}: {peak} Hz, armonica {turns}"); assert!((turns - turns.round()).abs() < 0.02 && turns > 0.9);
        }
    }
}

fn wild(rnd: &mut Rnd) -> Values { let mut v = values(); for (n, x) in v.iter_mut().enumerate() { *x = rnd.to(TOP[n] as u32) as u8; } v }

#[test] fn grana_bounded() {
    let mut rnd = Rnd(77); let noise: Vec<i16> = (0..480_001).map(|_| (rnd.next() >> 16) as i16).collect();
    let mut loud = 0.0f32; let mut most = 0;
    for turn in 0..400 {
        let mut r = Run::new(); r.now.separate = turn % 3 == 0;
        let mut v = wild(&mut rnd);
        for block in 0..600 {
            if block % 97 == 0 { v = wild(&mut rnd); }
            if block % 41 == 0 { let n = rnd.to(3) as usize; r.now.keys[n] = Key { gate: rnd.to(2) != 0, count: block, note: rnd.to(72) as f32 - 36.0, velocity: 1.0 }; }
            let live = |n: usize, w: u32| Sound { live: true, frozen: n == 1, write: w, rate: 1.0, ..sound(&noise) };
            let w = (block * 64 + turn * 991) % 480_000;
            let sounds = [sound(&noise[..(300 + 1200 * turn as usize).min(480_001)]), live(1, 777), live(0, w), Sound { rate: 2.0, generation: block / 50, closing: block % 50 == 49, ..sound(&noise[..20_001]) }];
            let out = r.block(&v, &sounds);
            most = most.max(r.e.grains());
            for x in out.iter().flatten() { assert!(x.is_finite() && x.abs() <= CEILING * 1.001, "{x}"); loud = loud.max(x.abs()); }
        }
    }
    println!("picco {loud} grani {most}"); assert!(loud > 0.1 && most > 20);
}

/// Dal vivo: nessun grano passa sul punto che si sta scrivendo.
#[test] fn grana_live_never_crosses() {
    let mut rnd = Rnd(9); let frames = 96_000usize;
    for turn in 0..300 {
        let mut ring = vec![100i16; frames + 1]; let mut w = 0usize; let frozen = turn % 4 == 0;
        let mut r = Run::new(); let mut v = wild(&mut rnd); if v[ENGINE] == RESONATOR { v[ENGINE] = CLASSIC; }
        v[SIZE] = v[SIZE].min(45); v[CUTOFF] = 200; v[PEAK] = 0; v[LFO + 2] = 100; v[LFO + 6] = 100; v[PITCH] = v[PITCH].min(36);
        for n in 0..4 { v[PITCHES + n] = 120; }
        for block in 0..900 {
            if !frozen || block == 0 { for i in 0..64 { ring[(w + i) % frames] = 100; } w = (w + 64) % frames; }
            // La cucitura: chi la tocca si sente.
            let keep: Vec<i16> = (0..100).map(|i| ring[(w + i) % frames]).collect();
            for i in 0..100 { ring[(w + i) % frames] = 32000; }
            ring[frames] = ring[0];
            let s = Sound { data: &ring, frames: frames as u32, live: true, frozen, write: w as u32, ..NO };
            for x in r.block(&v, &[s, NO, NO, NO]).iter().flatten() { assert!(x.abs() < 0.06, "turno {turn} blocco {block}: {x} motore {} dir {} rev {}", v[ENGINE], v[DIRECTION], v[REVERSE]); }
            for i in 0..100 { ring[(w + i) % frames] = keep[i]; }
        }
    }
}

#[test] fn grana_volumes_and_silence() {
    let data = tone(500.0, 96_000); let s = [sound(&data); 4];
    let mut r = Run::new(); let mut v = values(); let a = rms(&r.many(&v, &s, 1500)[0][48000..]);
    r.now.muted = 15; r.many(&v, &s, 20); let b = rms(&r.many(&v, &s, 100)[0]);
    println!("acceso {a} muto {b}"); assert!(a > 0.03 && b < 1e-4 && r.e.grains() == 0);
    // Ognuno la sua uscita, e solo lui.
    r.now.muted = 0; r.now.separate = true; v[VOLUMES + 2] = 0; let o = r.many(&v, &s, 800); let l: Vec<f32> = o.iter().map(|x| rms(&x[24000..])).collect();
    println!("separati {l:?}"); assert!(l[0] > 0.01 && l[1] > 0.01 && l[2] < 1e-4 && l[3] > 0.01);
    for e in 0..4 { v[ENGINE] = e; r.many(&v, &s, 200); r.now.keys[0].gate = false; r.many(&v, &s, 1500); assert!(r.e.silent()); r.now.keys[0].gate = true; r.now.keys[0].count += 1; }
}

/// RITMO: i grani partono sulla griglia dei sedicesimi.
#[test] fn grana_on_the_grid() {
    let data = tone(500.0, 96_000); let mut r = Run::new(); let mut v = values(); v[KNOB] = 55; v[SIZE] = 8;
    let a = r.many(&v, &[sound(&data), NO, NO, NO], 3000); let a = &a[0]; let mut starts = vec![]; let mut quiet = 0;
    for (i, x) in a.iter().enumerate() { if x.abs() > 1.0e-4 { if quiet > 1000 { starts.push(i as f32 / 6000.0); } quiet = 0; } else { quiet += 1; } }
    println!("{} partenze, le prime {:?}", starts.len(), &starts[..8]);
    assert!(starts.len() > 28 && starts.iter().all(|s| (s - s.round()).abs() < 0.03));
}

#[test] fn grana_scales() {
    for (v, ms) in [(0.0, 5.0), (40.0, 187.0), (63.0, 1500.0)] { assert!((size_ms(v) / ms - 1.0).abs() < 0.01); }
    for (v, hz) in [(0.0, 1.0), (44.0, 28.3), (63.0, 120.0)] { assert!((density_hz(v) / hz - 1.0).abs() < 0.01); }
    for (v, ms) in [(63.0, 4000.0), (30.0, 75.0)] { assert!((envelope_ms(v) / ms - 1.0).abs() < 0.01); }
    assert!((lfo_hz(126.0) - 20.0).abs() < 0.1 && lfo_beats(127) == 16.0 && lfo_beats(133) == 0.25);
    assert!((exp2(1.0) - 2.0).abs() < 1e-4);
}

#[test] fn grana_cost() {
    let noise: Vec<i16> = { let mut r = Rnd(5); (0..480_001).map(|_| (r.next() >> 17) as i16).collect() };
    for (name, engine, voices, size, density) in [("1 voce, 5 grani", 0, 1, 40, 44), ("4 voci, 32 grani", 0, 4, 55, 55), ("4 voci STIRAMENTO", 1, 4, 40, 44), ("4 voci FORMANTI", 2, 4, 40, 44), ("4 voci RISONATORE pieno", 3, 4, 55, 55)] {
        let mut best = f64::MAX; let mut grains = 0;
        for _ in 0..4 {
            let mut r = Run::new(); let mut v = values(); v[ENGINE] = engine; v[KNOB..KNOB + 4].copy_from_slice(&KNOBS[engine as usize]); v[SIZE] = size; v[DENSITY] = density; v[CUTOFF] = 150; v[SPRAY] = 50;
            for n in 0..voices { r.now.keys[n] = Key { gate: true, count: 1, note: n as f32 * 4.0, velocity: 1.0 }; }
            let s = [sound(&noise); 4]; for _ in 0..1000 { r.block(&v, &s); }
            let t = std::time::Instant::now(); for _ in 0..7500 { std::hint::black_box(r.block(&v, &s)); }
            best = best.min(t.elapsed().as_nanos() as f64 / 480000.0); grains = r.e.grains();
        }
        println!("GRANA {name}: {best:.1} ns a campione ({grains} grani)");
    }
}

/// Che cosa suona uno strato di un preset.
pub enum Da { Niente, Vivo, File(u32) }
/// I preset di fabbrica, poi quelli del banco pronto (`banchi/`), letti come li legge il mixer.
pub fn suoni() -> Vec<(String, Values, [Da; 4])> {
    use crate::grana_factory::{FACTORY, Source};
    let mut all: Vec<_> = FACTORY.iter().map(|(name, v, s)| (String::from_utf8_lossy(*name).trim().to_string(), *v, s.each_ref().map(|s| match s { Source::Nothing => Da::Niente, Source::Live(_) => Da::Vivo, Source::File(n) => Da::File(numero(n)) }))).collect();
    for w in crate::banco("GRANA02.BIN", b"GRNA", 25) {
        let bytes: Vec<u8> = w.iter().flat_map(|w| w.to_le_bytes()).collect();
        let da = [0, 1, 2, 3].map(|n| match w[16 + 2 * n] & 15 { 0 => Da::Niente, 1 => Da::Vivo, 3 => Da::File(w[17 + 2 * n]), x => panic!("sorgente {x}") });
        all.push((String::from_utf8_lossy(&bytes[..12]).trim().to_string(), bytes[12..64].try_into().unwrap(), da));
    }
    all
}
/// Il numero di un nome, come files.rs.
pub fn numero(name: &[u8]) -> u32 { name.iter().fold(0x811c_9dc5u32, |h, c| (h ^ c.to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193)) }
/// I preset con i loro suoni (GRANA_WAV = la cartella dei WAV): livello e picco. DUMP = dove scriverli.
#[test] fn grana_factory_levels() {
    let Ok(dir) = std::env::var("GRANA_WAV") else { return };
    let wavs: Vec<(u32, Vec<i16>)> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap()).filter(|f| f.file_name().to_string_lossy().ends_with(".WAV")).map(|f| {
        let b = std::fs::read(f.path()).unwrap(); let mut d: Vec<i16> = b[44..].chunks(2).map(|x| i16::from_le_bytes([x[0], x[1]])).collect(); d.push(d[0]);
        (numero(f.file_name().to_string_lossy().as_bytes()), d)
    }).collect();
    let wav = |n: u32| &wavs.iter().find(|w| w.0 == n).unwrap_or_else(|| panic!("manca un campione")).1;
    let live = wav(numero(b"GRANA ARPA.WAV"));
    for (name, v, from) in suoni() {
        assert!(v.iter().zip(TOP).all(|(a, b)| *a <= b), "{name}");
        for (what, keys, rate) in [("una nota", 1, 48000.0), ("accordo", 4, 48000.0), ("accordo a 44,1", 4, 44100.0f32)] {
            let sounds: Vec<Sound> = from.iter().map(|s| match s {
                Da::Niente => NO,
                Da::Vivo => Sound { live: true, ..sound(live) },
                Da::File(n) => { let d = wav(*n); let f = |x: &i16| *x as f32 / 32768.0; let peak = d.iter().map(f).fold(0.0f32, |p, x| p.max(x.abs())); let power = d.iter().map(f).map(|x| x * x).sum::<f32>() / d.len() as f32; Sound { gain: even_gain(peak, power), rate: 48000.0 / rate, ..sound(d) } }
            }).collect();
            let mut sounds: [Sound; 4] = sounds.try_into().ok().unwrap();
            let mut r = Run::new(); r.now.rate = rate; r.now.beat = (v[TEMPO] as f32 + 20.0) / 60.0 / rate;
            for n in 0..keys { r.now.keys[n] = Key { gate: true, count: 1, note: [0.0, 4.0, 7.0, 12.0][n], velocity: 0.9 }; }
            // Il suono dal vivo si scrive mentre si legge.
            let mut a: [Vec<f32>; 2] = Default::default();
            for block in 0..15000u32 {
                for s in sounds.iter_mut().filter(|s| s.live) { s.write = block * 64 % s.frames; }
                let out = r.block(&v, &sounds); for (a, o) in a.iter_mut().zip(out) { a.extend(o); }
            }
            let all: Vec<f32> = a[0].iter().chain(&a[1]).copied().collect();
            let peak = all.iter().fold(0.0f32, |p, x| p.max(x.abs()));
            println!("{name:12} {what}: rms {:.1} dB picco {:.2} grani {}", 20.0 * rms(&all).log10(), peak, r.e.grains());
            if let Ok(to) = std::env::var("DUMP") { std::fs::write(format!("{to}/{name}_{keys}{}.f32", if rate < 48000.0 { "_44" } else { "" }), a[0].iter().zip(&a[1]).flat_map(|(l, r)| [l.to_le_bytes(), r.to_le_bytes()].concat()).collect::<Vec<u8>>()).unwrap(); }
            assert!(rms(&all) > 0.004, "{name}");
        }
    }
}
