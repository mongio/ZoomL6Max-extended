//! Il display degli LFO disegnato sul computer (VISTA = la cartella dove scriverlo).
use super::lfo_ask::{Sight, words};
use super::lfo_view::*;
use super::paper::*;

fn sight(lfo: u32, shape: u32, depth: u32, phase: f32, wave: f32, target: &str, rate: &str, missing: &str) -> Sight {
    Sight { lfo, shape, depth, cycles: 1, phase, wave, target: words(target.as_bytes()), rate: words(rate.as_bytes()), missing: words(missing.as_bytes()) }
}
#[test] fn pictures() {
    let still = sight(1, 0, 0, 0.0, 0.0, "", "", "");
    let past = [0.3, -0.8, 0.9, 0.1, -0.4, 0.6, -1.0, 0.5];
    let all: [(&str, Top, Sight, Sight); 8] = [
        ("1", Top::State, sight(0, 0, 60, 0.3, 0.95, "FILTRO 3", "1/8 TERZ.", ""), still),
        ("2", Top::State, sight(0, 0, 100, 0.3, 0.95, "QUAD AUX 11/12", "1/16 TERZ.", ""), sight(1, 4, 100, 0.2, 1.0, "", "", "")),
        ("3", Top::State, sight(1, 1, 80, 0.6, -0.4, "PAN 5/6", "0.51 HZ", ""), sight(0, 0, 60, 0.2, -1.0, "", "", "")),
        ("4", Top::Said(b"L1 PROFONDITA", b"60 %"), sight(0, 4, 60, 0.7, -1.0, "LIVELLO MASTER", "1 BATT.", ""), still),
        ("5", Top::State, sight(0, 5, 100, 0.5, 0.5, "FILTRO 11/12", "1/4 PUNT.", ""), sight(1, 0, 100, 0.0, -1.0, "", "", "")),
        ("6", Top::State, sight(0, 2, 90, 0.5, 0.0, "FILTRO 1", "1/8", "FILTRO SPENTO"), still),
        ("7", Top::State, sight(1, 3, 0, 0.5, 0.0, "PAN 1", "2.40 HZ", ""), still),
        ("8", Top::State, sight(1, 0, 5, 0.5, 0.0, "DECADIMENTO", "2.40 HZ", "SOLO EFFETTI NUOVI"), still),
    ];
    for (name, top, own, other) in &all {
        let mut dots: Dots = [0; WIDTH * HEIGHT / 8];
        draw(&mut dots, top, own, other, &past);
        let Ok(dir) = std::env::var("VISTA") else { continue };
        let mut out = format!("P1\n{WIDTH} {HEIGHT}\n");
        for y in 0..HEIGHT { for x in 0..WIDTH { out += if dots[y / 8 * WIDTH + x] >> (y % 8) & 1 != 0 { "0 " } else { "1 " }; } out += "\n"; }
        std::fs::write(format!("{dir}/lfo{name}.pbm"), out).unwrap();
    }
}
