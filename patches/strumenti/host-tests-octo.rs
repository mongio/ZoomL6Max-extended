//! Il display di OCTO disegnato sul computer (VISTA = la cartella dove scriverlo).
use super::*;
use crate::paper::*;
use crate::view::*;

fn scrivi(name: &str, dots: &Dots) {
    let Ok(dir) = std::env::var("VISTA") else { return };
    let mut out = format!("P1\n{WIDTH} {HEIGHT}\n");
    for y in 0..HEIGHT { for x in 0..WIDTH { out += if dots[y / 8 * WIDTH + x] >> (y % 8) & 1 != 0 { "0 " } else { "1 " }; } out += "\n"; }
    std::fs::write(format!("{dir}/{name}.pbm"), out).unwrap();
}
fn sound(n: usize) -> Parameters {
    let (_, s, notes) = factory::FACTORY[n];
    let c = |i: usize| s[i] as f32 * 0.01;
    Parameters {
        note: notes.map(|n| n as f32 * 0.1), level: [c(0), c(1), c(2), c(3)], modulation: [c(4), c(5)], source: s[16] as u32, shape: c(6),
        attack_s: 0.05, drift: c(17) * c(17), glide_s: 0.0, delay: 0.0, ..p()
    }
}
fn name(note: f32) -> String {
    let n = note.round() as i32;
    format!("{}{}", ["DO", "DO#", "RE", "RE#", "MI", "FA", "FA#", "SOL", "SOL#", "LA", "LA#", "SI"][(n % 12) as usize], n / 12 - 1)
}
/// Un suono come lo vede il display, `every` immagini una scritta.
fn film(title: &str, q: &Parameters, preset: &str, said: Option<(&str, &str)>, every: usize) -> Vec<Dots> {
    let mut e = zeroed::<Engine>();
    run(&mut e, None, q, 3000);
    let names: Vec<String> = q.note.iter().zip(&q.level).map(|(&n, &l)| if l == 0.0 { String::new() } else { name(n) }).collect();
    let names: [&[u8]; 4] = std::array::from_fn(|n| names[n].as_bytes());
    let mut figures = [Figure::NEW; 2];
    let mut out = vec![];
    for n in 0..5 * every {
        run(&mut e, None, q, 45);
        let mut dots: Dots = [0; WIDTH * HEIGHT / 8];
        let seen = unsafe { Sight(&*e).seen() };
        let top = match said { Some((a, b)) => Top::Said(a.as_bytes(), b.as_bytes()), None => Top::State(preset.as_bytes()) };
        draw(&mut dots, &top, &mut figures, &seen, q, &names, 0.06);
        if n % every == 0 { scrivi(&format!("{title}_{}", n / every), &dots); }
        out.push(dots);
    }
    out
}
fn changed(a: &Dots, b: &Dots) -> u32 { a.iter().zip(b).map(|(a, b)| (a ^ b).count_ones()).sum() }

#[test] fn octo_view() {
    for (n, (title, ..)) in factory::FACTORY.iter().enumerate() {
        let title = std::str::from_utf8(title).unwrap().trim();
        film(&format!("{n}{title}"), &sound(n), title, None, 4);
    }
    let q = Parameters { note: [36.0, 43.02, 48.0, 48.0], modulation: [0.0; 2], shape: 0.0, drift: 0.0, sweep: 0.0, lfo_hz: 0.0, level: [0.8, 0.8, 0.8, 0.4], ..p() };
    film("8QUINTA", &q, "PROVA", None, 4);
    film("9SOLA", &Parameters { level: [0.8, 0.0, 0.0, 0.0], ..q }, "PROVA", Some(("INTONA 1", "SOL#2 +10")), 4);
    film("10LONTANE", &Parameters { note: [30.0, 66.0, 70.0, 45.5], ..q }, "PROVA", None, 4);
}
/// Ferma se intonata, gira se batte, si annoda con MOD.
#[test] fn octo_view_beats() {
    let q = Parameters { note: [36.0, 36.0, 48.0, 48.0], modulation: [0.0; 2], shape: 0.2, drift: 0.0, sweep: 0.0, lfo_hz: 0.0, level: [0.8; 4], ..p() };
    let most = |q: &Parameters| film("prova", q, "PROVA", None, 6).windows(2).skip(3).map(|w| changed(&w[0], &w[1])).max().unwrap();
    let (still, beats) = (most(&q), most(&Parameters { note: [36.0, 36.05, 48.0, 48.0], ..q }));
    println!("punti cambiati: intonate {still}, in battimento {beats}");
    assert!(still <= 6 && beats > 6);
}
/// Ogni valore possibile: niente esce dalla carta, niente si ferma.
#[test] fn octo_view_anything() {
    let mut s = 7u32; let mut rnd = |n: u32| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s % n };
    let mut figures = [Figure::NEW; 2];
    for _ in 0..20_000 {
        let mut one = |top: f32| rnd(1001) as f32 * 0.001 * top;
        let q = Parameters { modulation: [one(1.0), one(1.0)], shape: one(1.0), source: (one(2.99)) as u32, ..p() };
        let seen = Seen { phase: std::array::from_fn(|_| one(1.0)), env: std::array::from_fn(|_| (one(1.4) - 0.4).max(0.0)), dc: std::array::from_fn(|_| one(1.0) - 0.5), note: std::array::from_fn(|_| if one(1.0) < 0.05 { 0.0 } else { 22.0 + one(77.0) }) };
        let mut dots: Dots = [0; WIDTH * HEIGHT / 8];
        draw(&mut dots, &Top::State(b"PROVA"), &mut figures, &seen, &q, &[b"SOL#2"; 4], 0.2);
    }
}
