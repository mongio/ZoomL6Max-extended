//! Il display di GRANA disegnato sul computer (VISTA = la cartella dove scriverlo).
pub mod engine { pub use crate::grana::*; }
#[path = "l6max/src/paper.rs"]
mod paper;
#[path = "l6max/src/grana/view.rs"]
mod view;
use crate::grana::*;
use crate::grana_tests::*;
use paper::*;
use view::*;

fn scrivi(name: &str, dots: &Dots) {
    let Ok(dir) = std::env::var("VISTA") else { return };
    let mut out = format!("P1\n{WIDTH} {HEIGHT}\n");
    for y in 0..HEIGHT { for x in 0..WIDTH { out += if dots[y / 8 * WIDTH + x] >> (y % 8) & 1 != 0 { "0 " } else { "1 " }; } out += "\n"; }
    std::fs::write(format!("{dir}/{name}.pbm"), out).unwrap();
}

#[test] fn grana_view() {
    let Ok(dir) = std::env::var("GRANA_WAV") else { return };
    let wav = |name: &str| -> Vec<i16> { let b = std::fs::read(format!("{dir}/GRANA {name}.WAV")).unwrap(); let mut d: Vec<i16> = b[44..].chunks(2).map(|x| i16::from_le_bytes([x[0], x[1]])).collect(); d.push(d[0]); d };
    let all = suoni();
    let files: Vec<(u32, Vec<i16>)> = ["VOCI", "CAMPANA", "ARPA", "PIOGGIA", "ORGANO", "RITMO", "VETRO", "MOTORE"].iter().map(|n| (numero(format!("GRANA {n}.WAV").as_bytes()), wav(n))).collect();
    let live: Vec<i16> = { let a = wav("RITMO"); (0..481_281).map(|i| (a[i % (a.len() - 1)] as f32 * (0.3 + 0.7 * ((i as f32) * 0.00002).sin().abs())) as i16).collect() };
    let mut dots: Dots = [0; WIDTH * HEIGHT / 8];
    for (name, page, keys, band) in [
        ("VOCI", "GRANI 1/2", 1, Band::Said(b"POSIZIONE", b"20 %")), ("NUBE", "GRANI 1/2", 3, Band::Said(b"DIMENSIONE", b"974 MS")), ("GIOSTRA", "STRATI 1/3", 4, Band::Said(b"STRATO 4", b"GRANA CAMPANA")),
        ("ARPA", "FORMA 1/2", 1, Band::Said(b"LFO 1 VELOCITA'", b"0.35 HZ")), ("ECO DI GRANI", "GRANI 1/2", 1, Band::Said(b"AREA", b"0.6 %")), ("QUARTETTO", "PRESET", 2, Band::Said(b"PRESET 16", b"QUARTETTO")),
        ("CATTEDRALE", "MOTORE 2/2", 1, Band::Said(b"MOTORE", b"STIRAMENTO")), ("OTTAVE", "GRANI 1/2", 2, Band::Said(b"DENSITA'", b"244/SEC")), ("SUSSURRO", "USCITE, CPU", 1, Band::Said(b"GRANA 23%", b"71% MAX 84%")),
    ] {
        let (_, v, from) = all.iter().find(|s| s.0 == name).unwrap();
        let sounds: [Sound; 4] = std::array::from_fn(|n| match from[n] { Da::Niente => NO, Da::Vivo => Sound { live: true, ..sound(&live) }, Da::File(h) => sound(&files.iter().find(|f| f.0 == h).unwrap().1) });
        let mut sounds = sounds;
        let mut r = Run::new();
        for n in 0..keys { r.now.keys[n] = Key { gate: true, count: 1, note: [0.0, 4.0, 7.0, 12.0][n], velocity: 0.9 }; }
        for block in 0..2600u32 { for s in sounds.iter_mut().filter(|s| s.live) { s.write = (300_000 + block * 64) % s.frames; } r.block(v, &sounds); }
        let shapes: [Shape; 4] = std::array::from_fn(|n| std::array::from_fn(|c| if sounds[n].frames == 0 { [0, 0] } else { column(c, sounds[n].frames as usize, |i| sounds[n].data[i]) }));
        let slots: [Slot; 4] = std::array::from_fn(|n| Slot { state: if sounds[n].frames == 0 { State::Empty } else if sounds[n].live { State::Live } else { State::Sample }, muted: name == "GIOSTRA" && n == 1, frames: sounds[n].frames, write: sounds[n].write });
        let picture = unsafe { Picture::of(Sight(&*r.e), &slots, true) };
        draw(&mut dots, &picture, &shapes, &band, b""); scrivi(&format!("{name}_valore"), &dots);
        draw(&mut dots, &picture, &shapes, &Band::Still([[page.as_bytes(), ["CLASSICO", "STIRAMENTO", "FORMANTI", "RISONATORE"][v[ENGINE] as usize].as_bytes()], [name.as_bytes(), b"CPU 71%"]]), b""); scrivi(&format!("{name}_fermo"), &dots);
        let lit: u32 = dots[2 * WIDTH..].iter().map(|b| b.count_ones()).sum(); assert!(lit > 150, "{name} {lit}");
    }
    let empty = [Slot { state: State::Empty, muted: false, frames: 0, write: 0 }; 4];
    let r = Run::new(); let picture = unsafe { Picture::of(Sight(&*r.e), &empty, false) };
    draw(&mut dots, &picture, &[[[0, 0]; COLUMNS]; 4], &Band::Still([[b"STRATI 1/3", b"CLASSICO"], [b"", b"CPU 40%"]]), b"CARICO 2: 45%"); scrivi("vuoto", &dots);
}
