#![allow(dead_code, unused_imports)]
//! Prove sul computer dei motori di OCTO e GRANA e della protezione (non entra
//! nel mixer).
#[path = "l6max/src/math.rs"]
mod math;
#[path = "l6max/src/octo/engine.rs"]
mod engine;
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
#[path = "host-tests-grana.rs"]
mod grana_tests;
use engine::*;
use grana::Values;
use math::exp2;
fn p() -> Parameters {
    Parameters { note: [38.0, 45.1, 50.0, 57.2], level: [0.7; 4], modulation: [0.3, 0.3], source: 0, shape: 0.3, cutoff: 7.0, resonance: 0.3, sweep: 1.0, lfo_hz: 0.4, drive: 0.25, delay_s: 0.45, delay: 0.45, attack_s: 0.35, release_s: 1.0, drift: 0.05, width: 0.6, glide_s: 0.0 }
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
    let mut e = zeroed::<Engine>(); let mut q = p();
    q.level = [0.7, 0.0, 0.0, 0.0]; q.note[0] = 69.0; q.modulation = [0.0; 2]; q.delay = 0.0; q.drive = 0.0; q.drift = 0.0; q.sweep = 0.0;
    run(&mut e, None, &q, 750); let a = run(&mut e, None, &q, 7500).2;
    let f = a.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / 10.0;
    println!("la {f}"); assert!((f - 440.0).abs() < 3.0);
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
#[test] fn guard_steps() {
    let mut g = zeroed::<guard::Guard>();
    for _ in 0..5000 { assert_eq!(g.step(600, 90), 0); }
    for _ in 0..60 { g.step(850, 90); } assert_eq!(g.level, 1);
    for _ in 0..4000 { g.step(500, 90); } assert_eq!(g.level, 0);
    // Un effetto pesante: fuori, e resta fuori finche' non c'e' posto.
    for _ in 0..3 { g.step(990, 90); } assert_eq!(g.level, 3);
    for _ in 0..200000 { g.step(700, 0); } assert_eq!(g.level, 3);
    for _ in 0..3000 { g.step(400, 0); } assert_eq!(g.level, 2);
    for _ in 0..8000 { g.step(490, 90); } assert_eq!(g.level, 0);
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
/// I preset di fabbrica, con le stesse formule di payload.rs: livello e picco.
#[test] fn factory_levels() {
    for (name, v, notes) in factory::FACTORY {
        let x = |i: usize| v[i] as f32 * 0.01; let cube = |i: usize, t: f32| x(i).powi(3) * t;
        let q = Parameters { note: notes.map(|n| n as f32 * 0.1), level: [x(0), x(1), x(2), x(3)], modulation: [x(4), x(5)], source: v[16] as u32, shape: x(6), cutoff: 1.0 + 8.2 * x(7), resonance: x(14), sweep: 4.0 * x(15), lfo_hz: 0.02 + 8.0 * x(8) * x(8), drive: x(9), delay_s: 0.02 + 1.2 * x(10) * x(10), delay: x(11), attack_s: 0.003 + cube(12, 6.0), release_s: 0.02 + cube(13, 8.0), drift: x(17) * x(17), width: x(18), glide_s: cube(19, 2.0) };
        let mut e = zeroed::<Engine>(); let mut d = zeroed::<[i16; 2 * LINE]>();
        run(&mut e, Some(&mut d), &q, 6000); let (rms, peak, _) = run(&mut e, Some(&mut d), &q, 6000);
        println!("{} rms {:.1} dB picco {:.2}", String::from_utf8_lossy(&name), 20.0 * rms.log10(), peak);
        assert!(v.iter().enumerate().all(|(i, &x)| x <= if i == 16 { 2 } else { 100 }) && rms > 0.05);
    }
}
