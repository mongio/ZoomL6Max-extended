//! Il filtro da DJ provato sul computer.
use super::filter::{cutoff as cutoff_of, *};
fn cutoff(knob: f32) -> (f32, bool) { cutoff_of(knob, Travel::Even) }
use super::RATES;

const FULL: f32 = 4_294_967_296.0;
struct Knob { on: bool, at: f32, ring: f32 }
/// Fa passare `x`; `knob` dice com'è il filtro a ogni blocco.
fn through(rate: f32, x: &[f32], mut knob: impl FnMut(usize) -> Knob) -> Vec<f32> {
    let mut channel = Channel::NEW;
    let mut out = vec![];
    for (n, block) in x.chunks_exact(FRAMES).enumerate() {
        let k = knob(n);
        let mut a: [f32; FRAMES] = std::array::from_fn(|i| block[i] * FULL);
        let mut b = a;
        channel.run(k.on, k.at, k.ring, Travel::Even, rate, &mut [&mut a, &mut b]);
        assert_eq!(a, b, "i due lati sono uguali");
        out.extend(a.map(|y| y / FULL));
    }
    assert!(out.iter().all(|y| y.is_finite()));
    out
}
fn tone(rate: f32, hz: f32, level: f32, long: usize) -> Vec<f32> {
    (0..long).map(|i| level * (std::f64::consts::TAU * hz as f64 * i as f64 / rate as f64).sin() as f32).collect()
}
fn db(x: &[f32]) -> f32 { 10.0 * (x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len() as f64 * 2.0).max(1e-30).log10() as f32 }
/// Guadagno a regime su una nota piano, dB.
fn gain(rate: f32, at: f32, ring: f32, hz: f32, level: f32) -> f32 {
    let x = tone(rate, hz, level, 48000);
    let y = through(rate, &x, |_| Knob { on: true, at, ring });
    db(&y[24000..]) - db(&x[24000..])
}

#[test] fn off_and_middle_touch_nothing() {
    let mut seed = 1u32;
    let x: Vec<f32> = (0..64 * 50).map(|_| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed as f32 / FULL - 0.5 }).collect();
    for (on, at) in [(false, 10.0), (false, 120.0), (true, 64.0)] {
        let y = through(48000.0, &x, |_| Knob { on, at, ring: RINGS[2] });
        for (n, block) in x.chunks_exact(64).enumerate() { for i in 0..64 { assert_eq!(block[i] * FULL / FULL, y[n * 64 + i]); } }
    }
}
#[test] fn shapes() {
    for rate in RATES {
        for at in [20.0, 40.0, 90.0, 110.0] {
            let (hz, above) = cutoff(at);
            let oct = |n: f32| if above { hz * 0.5f32.powf(n) } else { hz * 2.0f32.powf(n) };
            for (k, ring) in RINGS.into_iter().enumerate() {
                let g: Vec<f32> = [-2.0, 0.0, 1.0, 2.0].map(|n| gain(rate, at, ring, oct(n).min(19000.0).max(20.0), 0.02)).to_vec();
                println!("{rate} {at} {hz:.0} Hz ring {k}: passa {:.1}, al taglio {:.1}, 1 ottava {:.1}, 2 ottave {:.1}", g[0], g[1], g[2], g[3]);
                assert!(g[0].abs() < 1.5);
                if oct(2.0) < 15000.0 && oct(2.0) > 30.0 { assert!(g[3] < -38.0); }
            }
        }
    }
}
#[test] fn shut_is_silence() {
    for hz in [30.0, 60.0, 200.0, 2000.0] {
        for ring in RINGS {
            assert!(gain(48000.0, 0.0, ring, hz, 0.7) < -250.0);
            let steps: Vec<String> = (0..12).map(|n| format!("{:.0}", gain(48000.0, n as f32, ring, hz, 0.3))).collect();
            println!("{hz} Hz ring {ring}: {}", steps.join(" "));
        }
    }
}
#[test] fn never_louder_without_end() {
    for ring in RINGS { for hz in [50.0f32, 300.0, 3000.0] { for level in [0.05, 0.3, 1.0] {
        let at = (0..64).map(|n| n as f32).min_by_key(|n| ((cutoff(*n).0 / hz).log2().abs() * 1e4) as i32).unwrap();
        let x = tone(48000.0, hz, level, 48000);
        let y = through(48000.0, &x, |_| Knob { on: true, at, ring });
        let peak = y[24000..].iter().fold(0.0f32, |a, y| a.max(y.abs()));
        println!("ring {ring} {hz} Hz livello {level}: picco {peak:.2} ({:+.1} dB)", 20.0 * (peak / level).log10());
        assert!(peak < 1.7);
    } } }
}
/// Il salto più grande fra campioni vicini della derivata seconda, contro la nota ferma.
fn roughness(y: &[f32]) -> f32 { y.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0, f32::max) }
#[test] fn no_clicks() {
    let x = tone(48000.0, 110.0, 0.5, 48000 * 2);
    let still = roughness(&x);
    // Acceso e spento, a passi di encoder, dal passa-basso al passa-alto, con un LFO veloce.
    let tests: [(&str, Box<dyn Fn(usize) -> Knob>); 4] = [
        ("acceso e spento", Box::new(|n| Knob { on: n / 100 % 2 == 1, at: 40.0, ring: 3.5 })),
        ("encoder", Box::new(|n| Knob { on: true, at: 64.0 - (n / 12 % 64) as f32, ring: 3.5 })),
        ("da un lato all'altro", Box::new(|n| Knob { on: true, at: if n / 60 % 2 == 0 { 30.0 } else { 90.0 }, ring: 3.5 })),
        ("LFO 8 Hz", Box::new(|n| Knob { on: true, at: 64.0 + 60.0 * ((n / 12) as f32 * 0.016 * 8.0 * 6.28).sin(), ring: 8.0 })),
    ];
    for (name, knob) in tests {
        let y = through(48000.0, &x, knob);
        println!("{name}: {:.5} contro {still:.5}", roughness(&y[4800..]));
        assert!(roughness(&y[4800..]) < 0.02, "{name}");
    }
}
#[test] fn cost() {
    let mut channel = Channel::NEW;
    let mut a = [0.1 * FULL; FRAMES]; let mut b = a;
    let t = std::time::Instant::now();
    for _ in 0..75000 { a = [0.1 * FULL; FRAMES]; b = a; channel.run(true, 40.0, 3.5, Travel::Even, 48000.0, &mut [&mut a, &mut b]); }
    println!("100 s di un canale stereo in {:?} {}", t.elapsed(), a[3] + b[3]);
}
/// FILTRO=cartella: una passata su un file f32 mono, da ascoltare o disegnare.
#[test] fn curves() {
    for ring in RINGS { for at in [16.0, 32.0, 48.0, 80.0, 96.0, 112.0] {
        let g: Vec<String> = (0..10).map(|n| format!("{:6.1}", gain(48000.0, at, ring, 31.25 * 2.0f32.powi(n), 0.02))).collect();
        println!("ring {ring} manopola {at} ({:5.0} Hz): {}", cutoff(at).0, g.join(" "));
    } }
}
#[test] fn travels() {
    for t in [Travel::Even, Travel::Quick, Travel::Snappy] {
        // Gli estremi sono gli stessi, e in mezzo non torna mai indietro.
        for end in [0.0, 127.0] { assert!((cutoff_of(end, t).0 / cutoff(end).0 - 1.0).abs() < 1e-3); }
        for n in 0..127 { let (a, b) = (cutoff_of(n as f32, t), cutoff_of(n as f32 + 1.0, t)); assert!(a.1 != b.1 || b.0 > a.0); }
        println!("{:?}", [63.0, 60.0, 56.0, 48.0, 32.0, 16.0, 65.0, 68.0, 72.0, 80.0, 96.0, 112.0].map(|k| cutoff_of(k, t).0.round()));
    }
}
