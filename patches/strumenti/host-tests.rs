#![allow(dead_code, unused_imports)]
//! Prove sul computer dei motori di OCTO e GRANA e della protezione (non entra
//! nel mixer).
#[path = "../comune/linea.rs"]
mod linea;
#[path = "l6max/src/math.rs"]
mod math;
#[path = "l6max/src/octo/engine.rs"]
mod engine;
#[path = "l6max/src/paper.rs"]
mod paper;
#[path = "l6max/src/octo/view.rs"]
mod view;
#[path = "l6max/src/octo/factory.rs"]
mod factory;
#[path = "l6max/src/grana/engine.rs"]
mod grana;
#[path = "l6max/src/grana/tables.rs"]
mod tables;
#[path = "l6max/src/grana/factory.rs"]
mod grana_factory;
#[path = "l6max/src/guard.rs"]
mod guard;
#[path = "l6max/src/wire.rs"]
mod wire;
#[path = "host-tests-grana.rs"]
mod grana_tests;
#[path = "host-tests-view.rs"]
mod view_tests;
#[path = "host-tests-octo.rs"]
mod octo_view_tests;
#[path = "host-tests-seq.rs"]
mod seq_tests;
#[path = "l6max/src/filter/engine.rs"]
mod filter;
#[path = "host-tests-filter.rs"]
mod filter_tests;
#[path = "../comune/lfo_ask.rs"]
mod lfo_ask;
#[path = "l6max/src/lfo/view.rs"]
mod lfo_view;
#[path = "host-tests-lfo.rs"]
mod lfo_view_tests;
use engine::*;
use grana::Values;
use math::exp2;
/// Le frequenze di campionamento del mixer.
const RATES: [f32; 2] = [48000.0, 44100.0];
fn p() -> Parameters {
    Parameters { rate: 48000.0, note: [38.0, 45.1, 50.0, 57.2], level: [0.7; 4], modulation: [0.3, 0.3], source: 0, shape: 0.3, cutoff: 7.0, resonance: 0.3, sweep: 1.0, lfo_hz: 0.4, drive: 0.25, delay_s: 0.45, delay: 0.45, attack_s: 0.35, release_s: 1.0, drift: 0.05, width: 0.6, glide_s: 0.0 }
}
fn zeroed<T>() -> Box<T> { unsafe { Box::from_raw(std::alloc::alloc_zeroed(std::alloc::Layout::new::<T>()) as *mut T) } }
fn run(e: &mut Engine, d: Option<&mut [i16; 2 * LINE]>, p: &Parameters, blocks: usize) -> (f32, f32, Vec<f32>) {
    let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
    let (mut sq, mut peak, mut all) = (0.0f64, 0.0f32, vec![]);
    let mut d = d;
    for _ in 0..blocks {
        e.render(p, d.as_deref_mut(), &mut l, &mut r);
        for x in l.iter().chain(&r) { assert!(x.is_finite()); sq += (*x as f64).powi(2); peak = peak.max(x.abs()); }
        all.extend_from_slice(&l);
    }
    ((sq / (blocks * 128) as f64).sqrt() as f32, peak, all)
}
#[test] fn exp2_right() { for i in -100..100 { let x = i as f32 * 0.137; assert!((exp2(x) / x.exp2() - 1.0).abs() < 1e-4, "{x}"); } }
#[test] fn in_tune() {
    for rate in RATES {
        let mut e = zeroed::<Engine>(); let mut q = p(); q.rate = rate;
        q.level = [0.7, 0.0, 0.0, 0.0]; q.note[0] = 69.0; q.modulation = [0.0; 2]; q.delay = 0.0; q.drive = 0.0; q.drift = 0.0; q.sweep = 0.0;
        run(&mut e, None, &q, 750); let a = run(&mut e, None, &q, 7500).2;
        let f = a.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 * rate / a.len() as f32;
        println!("a {rate}: la {f}"); assert!((f - 440.0).abs() < 1.0);
    }
}
#[test] fn stays_bounded_and_never_stops() {
    let mut s = 7u32; let mut rnd = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s as f32 / 4294967296.0 };
    let mut quiet = 1.0f32;
    for _ in 0..200 {
        let mut e = zeroed::<Engine>(); let mut d = zeroed::<[i16; 2 * LINE]>();
        let mut q = p();
        for n in 0..4 { q.note[n] = 24.0 + 72.0 * rnd(); }
        q.modulation = [rnd(), rnd()]; q.source = (rnd() * 3.0) as u32; q.cutoff = 4.0 + 5.2 * rnd(); q.resonance = rnd(); q.sweep = 3.0 * rnd(); q.drift = rnd(); q.width = rnd(); q.glide_s = rnd(); q.attack_s = rnd(); q.shape = rnd(); q.lfo_hz = 10.0 * rnd(); q.delay_s = 0.02 + rnd() * 1.3; q.delay = rnd(); q.drive = rnd();
        run(&mut e, Some(&mut d), &q, 1500);
        let (rms, peak, _) = run(&mut e, Some(&mut d), &q, 1500);
        quiet = quiet.min(rms); assert!(peak <= CEILING * 1.001, "{peak}"); assert!(rms > 0.002, "{rms}");
    }
    println!("rms minimo {quiet}");
}
#[test] fn ends_in_silence() {
    let mut e = zeroed::<Engine>(); let mut d = zeroed::<[i16; 2 * LINE]>(); let mut q = p();
    run(&mut e, Some(&mut d), &q, 3000); q.level = [0.0; 4];
    run(&mut e, Some(&mut d), &q, 30000); assert!(e.silent());
}
/// Un blocco: carico, parte dello strumento, effetto acceso, in pausa.
fn blocco(g: &mut guard::Guard, load: u32, own: u32, effect: bool, paused: bool) -> guard::Effect {
    g.step(guard::Block { load, own, effect: effect && !paused, paused, changed: false })
}
#[test] fn guard_steps() {
    use guard::{Effect::*, Guard};
    let nuovo = zeroed::<Guard>;
    // Senza effetti nostri: lo strumento cala di un gradino e poi torna intero.
    let mut g = nuovo();
    for _ in 0..5000 { blocco(&mut g, 600, 90, false, false); assert_eq!(g.level, 0); }
    for _ in 0..90 { blocco(&mut g, 880, 90, false, false); } assert_eq!(g.level, 1);
    for _ in 0..2400 { blocco(&mut g, 600, 90, false, false); } assert_eq!(g.level, 0);
    // Blocchi troppo lunghi: prima il minimo che suona, poi fuori; torna quando c'e' posto.
    for _ in 0..3 { blocco(&mut g, 990, 90, false, false); } assert_eq!(g.level, 2);
    for _ in 0..3 { blocco(&mut g, 990, 60, false, false); } assert_eq!(g.level, 3);
    for _ in 0..100_000 { blocco(&mut g, 780, 0, false, false); } assert_eq!(g.level, 3);
    for _ in 0..1700 { blocco(&mut g, 600, 0, false, false); } assert_eq!(g.level, 2);
    for _ in 0..4700 { blocco(&mut g, 650, 90, false, false); } assert_eq!(g.level, 0);
    // Uno o due blocchi lunghi (Play, USB) non contano, neanche se capitano ogni tanto.
    let mut g = nuovo();
    for n in 0..20_000 { let l = if n % 50 < 2 { 1300 } else { 690 }; assert_eq!(blocco(&mut g, l, 90, true, false), AsItIs); assert_eq!(g.level, 0); }
    // Uno si' e uno no, a lungo, sono troppi.
    let fermo = (0..20).any(|n| blocco(&mut g, if n % 2 == 0 { 1300 } else { 650 }, 90, true, false) == Stop); assert!(fermo && g.level == 0);
    // Appena cambiato effetto la memoria si pulisce: serve di piu'.
    let mut g = nuovo(); for _ in 0..100 { blocco(&mut g, 600, 90, true, false); }
    g.step(guard::Block { load: 1200, own: 90, effect: true, paused: false, changed: true });
    for _ in 0..6 { assert_eq!(blocco(&mut g, 1200, 90, true, false), AsItIs); } for _ in 0..500 { assert_eq!(blocco(&mut g, 640, 90, true, false), AsItIs); }
    // Il mixer: di base `base`, l'effetto 60, lo strumento 90. Con la base alta si
    // ferma l'effetto; torna da solo quando la base scende, non prima.
    let mut g = nuovo(); let mut paused = false; let mut news = vec![];
    let mut giro = |g: &mut Guard, base: u32, blocks: usize, news: &mut Vec<(usize, guard::Effect)>| for n in 0..blocks {
        match blocco(g, base + 90 + if paused { 0 } else { 60 }, 90, true, paused) { AsItIs => {} x => { paused = x == Stop; news.push((n, x)); } }
        assert_eq!(g.level, 0);
    };
    giro(&mut g, 560, 3000, &mut news); assert!(news.is_empty());
    giro(&mut g, 720, 100_000, &mut news); assert!(news.len() == 1 && news[0].1 == Stop && news[0].0 < 120, "{news:?}"); news.clear();
    giro(&mut g, 560, 3000, &mut news); assert!(news.len() == 1 && news[0].1 == Return && news[0].0 < 1700, "{news:?}"); news.clear();
    // Se il carico va e viene, aspetta sempre di piu' invece di accendersi e spegnersi.
    for _ in 0..40 { giro(&mut g, 720, 750, &mut news); giro(&mut g, 560, 2250, &mut news); }
    println!("va e viene per 160 s: {} cambi", news.len()); assert!(news.len() < 24, "{news:?}");
    // Strumento spento: l'effetto non lo tocca nessuno.
    let mut g = nuovo(); for _ in 0..200 { assert_eq!(blocco(&mut g, 950, 0, true, false), AsItIs); }
}
#[test] fn glides_and_filters() {
    let mut e = zeroed::<Engine>(); let mut q = p(); q.delay = 0.0; q.drive = 0.0; q.sweep = 0.0; q.modulation = [0.0; 2]; q.shape = 1.0; q.resonance = 0.0;
    q.cutoff = 9.2; run(&mut e, None, &q, 3000); let open = run(&mut e, None, &q, 1500).2;
    q.cutoff = 2.5; run(&mut e, None, &q, 3000); let dark = run(&mut e, None, &q, 1500).2;
    let hf = |a: &[f32]| { let d: f32 = a.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum(); let t: f32 = a.iter().map(|x| x * x).sum(); d / t };
    println!("acuti: aperto {} chiuso {}", hf(&open), hf(&dark)); assert!(hf(&dark) < hf(&open) * 0.5);
}
#[test] fn cost() {
    for (name, v, dl) in [("4 voci + delay", 4, true), ("4 voci", 4, false), ("2 voci", 2, false)] {
        let mut best = f64::MAX;
        for _ in 0..4 {
            let mut e = zeroed::<Engine>(); let mut d = zeroed::<[i16; 2 * LINE]>(); let mut q = p(); for n in v..4 { q.level[n] = 0.0; }
            let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
            let t = std::time::Instant::now();
            for _ in 0..7500 { e.render(&q, if dl { Some(&mut d) } else { None }, &mut l, &mut r); std::hint::black_box(&l); }
            best = best.min(t.elapsed().as_nanos() as f64 / 480000.0);
        }
        println!("{name}: {best:.1} ns a campione");
    }
}
type Suono = (String, [u8; 20], [u16; 4]);
/// Un preset, con le stesse formule di octo/mod.rs.
fn preset(v: &[u8; 20], note: [f32; 4], level: [f32; 4], rate: f32) -> Parameters {
    let x = |i: usize| v[i] as f32 * 0.01; let cube = |i: usize, t: f32| x(i).powi(3) * t;
    Parameters { rate, note, level, modulation: [x(4), x(5)], source: v[16] as u32, shape: x(6), cutoff: 1.0 + 8.2 * x(7), resonance: x(14), sweep: 4.0 * x(15), lfo_hz: 0.02 + 8.0 * x(8) * x(8), drive: x(9), delay_s: 0.02 + 1.2 * x(10) * x(10), delay: x(11), attack_s: 0.003 + cube(12, 6.0), release_s: 0.02 + cube(13, 8.0), drift: x(17) * x(17), width: x(18), glide_s: cube(19, 2.0) }
}
/// I preset di fabbrica, poi quelli dei banchi pronti (`banchi/`), letti come li legge il mixer.
fn suoni() -> Vec<Suono> {
    let mut all: Vec<Suono> = factory::FACTORY.iter().map(|(n, v, t)| (String::from_utf8_lossy(n).trim().into(), *v, *t)).collect();
    for words in banco("OCTO02.BIN", b"OCTO", 10) {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let note = |n: usize| u16::from_le_bytes([bytes[28 + 2 * n], bytes[29 + 2 * n]]);
        all.push((String::from_utf8_lossy(&bytes[..8]).trim().into(), bytes[8..28].try_into().unwrap(), [note(0), note(1), note(2), note(3)]));
    }
    all
}
/// I posti occupati di un banco: magico, versione, somma e misura come in presets.rs.
fn banco(file: &str, magic: &[u8; 4], size: usize) -> Vec<Vec<u32>> {
    let path = format!("{}/../../banchi/{file}", std::path::Path::new(file!()).parent().unwrap().display());
    let words: Vec<u32> = std::fs::read(&path).unwrap_or_else(|_| panic!("{path}")).chunks_exact(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect();
    let sum = words[3..].iter().fold(0x811c_9dc5u32, |s, w| (s ^ w).wrapping_mul(0x0100_0193).rotate_left(5));
    assert!(words.len() == 8 + 32 * size && words[0] == u32::from_le_bytes(*magic) && words[1] == 1 && words[2] == sum, "{file}");
    words[8..].chunks(size).filter(|w| w[size - 1] == 1).map(|w| w.to_vec()).collect()
}
/// Livello e picco di ogni preset.
#[test] fn factory_levels() {
    for (name, v, notes) in suoni() {
        let level = [0, 1, 2, 3].map(|i| v[i] as f32 * 0.01); let note = notes.map(|n| n as f32 * 0.1);
        assert!(v.iter().enumerate().all(|(i, &x)| x <= if i == 16 { 2 } else { 100 }) && notes.iter().all(|n| (240..=960).contains(n)), "{name}");
        let mut both = [0.0; 2];
        for (rate, both) in RATES.into_iter().zip(&mut both) {
            let q = preset(&v, note, level, rate);
            let mut e = zeroed::<Engine>(); let mut d = zeroed::<[i16; 2 * LINE]>();
            run(&mut e, Some(&mut d), &q, 6000); let (rms, peak, _) = run(&mut e, Some(&mut d), &q, 12000);
            println!("{name:8} a {rate}: rms {:.1} dB picco {:.2}", 20.0 * rms.log10(), peak);
            assert!(rms > 0.05, "{name}"); *both = 20.0 * rms.log10();
        }
        assert!((both[0] - both[1]).abs() < 1.5, "{name}: a 44,1 kHz un altro livello");
    }
}

/// Ogni preset per trenta secondi con HOLD, poi le stesse voci suonate da una tastiera: file grezzi in OCTO_DUMP.
#[test] fn octo_dump() {
    let Ok(dir) = std::env::var("OCTO_DUMP") else { return };
    for (name, v, notes) in suoni() {
        for keys in [false, true] {
            let mut e = zeroed::<Engine>(); let mut d = zeroed::<[i16; 2 * LINE]>(); let mut all = Vec::new();
            for b in 0..22500 {
                let t = b as f32 * 64.0 / 48000.0;
                let mut note = notes.map(|n| n as f32 * 0.1); let mut level = [0, 1, 2, 3].map(|i| v[i] as f32 * 0.01);
                if keys {
                    // Un accordo di 2 s ogni 4, poi note singole di 0,3 s.
                    let on = if t < 16.0 { t % 4.0 < 2.0 } else { t % 0.6 < 0.3 };
                    let bar = (t / 4.0) as usize % 4; let chord = [[48.0, 55.0, 60.0, 64.0], [45.0, 52.0, 60.0, 64.0], [41.0, 53.0, 57.0, 60.0], [43.0, 50.0, 59.0, 62.0]][bar];
                    note = chord; let one = (t / 0.6) as usize % 4;
                    for n in 0..4 { if !on || (t >= 16.0 && n != one) { level[n] = 0.0; } else { level[n] *= 0.85; } }
                }
                let (mut l, mut r) = ([0.0; FRAMES], [0.0; FRAMES]);
                e.render(&preset(&v, note, level, 48000.0), Some(&mut d), &mut l, &mut r);
                for i in 0..FRAMES { all.extend(l[i].to_le_bytes()); all.extend(r[i].to_le_bytes()); }
            }
            std::fs::write(format!("{dir}/{name}{}.f32", if keys { "_tasti" } else { "" }), all).unwrap();
        }
    }
}
#[test] fn editor_messages_come_back_whole() {
    let mut s = 9u32; let mut rnd = || { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s };
    for len in 0..190usize {
        let bytes: Vec<u8> = (0..len).map(|_| rnd() as u8).collect();
        let mut out = wire::Out::new(9).plain(2).wide(300).packed(bytes.iter().copied());
        let m = out.end().to_vec();
        assert!(m.starts_with(&[0xf0, 0x52, 0, 0, wire::OURS, 9, 2, 44, 2]) && m.ends_with(&[0xf7]) && m.len() <= wire::LONGEST);
        assert!(m[1..m.len() - 1].iter().all(|b| *b < 0x80));
        assert_eq!(wire::unpacked(&m[9..m.len() - 1]).collect::<Vec<_>>(), bytes, "{len}");
    }
    // Troppo lungo: tagliato, ma sempre con la sua fine.
    let mut out = wire::Out::new(9).packed([0xffu8; 400].into_iter());
    let m = out.end(); assert!(m.len() == wire::LONGEST && m.ends_with(&[0xf7]) && m[1..m.len() - 1].iter().all(|b| *b < 0x80));
}
#[test] fn editor_queue_keeps_order_and_refuses_when_full() {
    static QUEUE: wire::Queue = wire::Queue::NEW;
    let mut buffer = [0; 256];
    assert!(QUEUE.pop(&mut buffer).is_none() && !QUEUE.push(&[1; 256]));
    let message = |n: u32| -> Vec<u8> { (0..1 + n % 130).map(|i| (n * 7 + i) as u8 & 0x7f).collect() };
    let (mut pushed, mut popped) = (0, 0);
    while popped < 5000 {
        while pushed - popped < 9 && QUEUE.push(&message(pushed)) { pushed += 1; }
        assert!(pushed > popped);
        for _ in 0..1 + pushed % 4 {
            if let Some(got) = QUEUE.pop(&mut buffer) { assert_eq!(got, message(popped)); popped += 1; }
        }
    }
    while QUEUE.pop(&mut buffer).is_some() {}
    let n = (0..100).take_while(|_| QUEUE.push(&[5; 99])).count(); assert_eq!(n, 10);
    // Da un altro filo, come sul mixer.
    while QUEUE.pop(&mut buffer).is_some() {}
    std::thread::scope(|s| {
        s.spawn(|| for n in 0..20000u32 { while !QUEUE.push(&message(n)) { std::hint::spin_loop(); } });
        for n in 0..20000u32 { loop { if let Some(got) = QUEUE.pop(&mut buffer) { assert_eq!(got, message(n)); break; } } }
    });
}
