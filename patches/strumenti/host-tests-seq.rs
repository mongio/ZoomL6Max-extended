//! Prove sul computer del sequencer: accordi, rivolti, passi, tempo.
#[path = "l6max/src/seq/chords.rs"]
mod chords;
#[path = "l6max/src/seq/player.rs"]
mod player;
#[path = "l6max/src/paper.rs"]
mod paper;
#[path = "l6max/src/seq/view.rs"]
mod view;
use chords::*;
use player::*;

const C: Key = Key { scale: 0, tonic: 0 };
fn common() -> Common {
    Common { length: 4, division: 24, key: C, near: false, gate: 50, transpose: 0, velocity: 100, swing: 50, arpeggio: CHORD, rate: 0, smooth: false }
}
fn line(step: Step) -> Line { Line { step, extra: Extra::NONE, controls: [0; 4] } }
fn all(p: &mut Player, c: &Common, l: &[Line], ticks: u32) -> Vec<(u32, Event)> {
    let mut out = vec![];
    for t in 0..ticks { p.tick(c, |n| l[n as usize], |e| out.push((t, e))); }
    out
}
fn step(note: u32, chord: &str, state: u32) -> Step {
    Step { note, chord: CHORDS.iter().position(|c| c.name == chord.as_bytes()).unwrap() as u32, state }
}
fn run(p: &mut Player, c: &Common, s: &[Step], ticks: u32) -> Vec<(u32, Event)> {
    let mut out = vec![];
    for t in 0..ticks { p.tick(c, |n| line(s[n as usize]), |e| out.push((t, e))); }
    out
}
#[test] fn chords_are_sound() {
    assert_eq!(CHORDS.len(), 43); assert_eq!(IN_SCALE, 40); assert_eq!(CHORDS[IN_SCALE].name, b"TRIADE");
    for (n, c) in CHORDS.iter().enumerate() {
        assert!(c.notes.len() <= 4 && c.whole.len() <= NOTES && (c.whole.is_empty() || c.whole.len() > 4 && c.whole[0] == 0 && c.whole.windows(2).all(|w| w[0] < w[1])) && c.notes[0] == 0, "{n}"); assert!(c.notes.windows(2).all(|w| w[0] < w[1]));
        assert!(CHORDS.iter().skip(n + 1).all(|d| d.name != c.name && (n >= IN_SCALE || d.notes != c.notes || std::ptr::eq(d, c) || d.name.starts_with(b"T") || d.name == b"SETTIMA" || d.name == b"NONA")), "{n}");
    }
}
#[test] fn scales() {
    let a = Key { scale: 2, tonic: 9 }; // LA minore
    assert_eq!(Voicing::of(40, 57, a, false).get(), [57, 60, 64]); assert_eq!(Voicing::of(41, 55, a, false).get(), [55, 59, 62, 65]);
    assert_eq!(Voicing::of(42, 57, a, false).get(), [57, 60, 67, 71]);
    assert_eq!(Voicing::of(40, 62, C, false).get(), [62, 65, 69]); // cromatica: come DO maggiore
    assert_eq!(a.nearest(61), 60); assert_eq!(a.next(60, true), 62); assert_eq!(a.next(60, false), 59);
    for s in 0..SCALES.len() as u32 { for t in 0..12 { let k = Key { scale: s, tonic: t }; assert!(SCALES[s as usize].steps & 1 == 1);
        for n in 0..128 { let x = k.nearest(n); assert!((x - n).abs() <= 3); assert_eq!(k.nearest(x), x); assert!(k.next(x, true) > x); assert!(k.next(x, false) < x); } } }
}
#[test] fn voices_move_little() {
    let v = |r, c: &str| Voicing::of(step(0, c, 0).chord as usize, r, C, false);
    let c = v(60, "MAGGIORE"); let f = v(65, "MAGGIORE").near(&c); assert_eq!(f.get(), [60, 65, 69]);
    let g = v(67, "7").near(&f); println!("{:?} {:?} {:?}", c, f, g); assert!(g.get().iter().all(|n| (55..72).contains(n)));
    // Tante sequenze a caso: le stesse note (senza l'ottava), mai doppie, mai lontane.
    let mut s = 9u32; let mut rnd = |n: u32| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s % n };
    let (mut last, mut moved, mut stock) = (Voicing::NONE, 0, 0);
    for round in 0..20000 { if round & 1 == 1 && round < 10000 { continue; }
        let (r, ch) = (48 + rnd(24) as i32, 3 + rnd(40) as usize); let w = Voicing::of(ch, r, Key { scale: 1, tonic: 2 }, round & 1 == 1); let n = w.near(&last);
        let pc = |v: &Voicing| { let mut p: Vec<i32> = v.get().iter().map(|x| x.rem_euclid(12)).collect(); p.sort(); p };
        assert_eq!(pc(&w), pc(&n)); assert!(n.get().windows(2).all(|p| p[0] < p[1]), "{n:?}");
        let mid = |v: &Voicing| v.get().iter().sum::<i32>() as f32 / v.len as f32; assert!((mid(&w) - mid(&n)).abs() <= 8.0);
        if last.len == n.len { let d = |a: &Voicing| a.get().iter().zip(last.get()).map(|(a, b)| (a - b).abs()).sum::<i32>(); moved += d(&n); stock += d(&w); }
        last = n;
    }
    println!("semitoni mossi: {moved} contro {stock}"); assert!(moved * 2 < stock);
}
#[test] fn steps_in_time() {
    let s = [step(60, "NOTA", PLAYS), step(62, "NOTA", MUTED), step(64, "NOTA", SKIPPED), step(65, "MAGGIORE", PLAYS)];
    let got = run(&mut Player::NEW, &common(), &s, 73);
    use Event::*;
    assert_eq!(got, [(0, On(60, 100)), (12, Off(60)), (48, On(65, 100)), (48, On(69, 100)), (48, On(72, 100)), (60, Off(65)), (60, Off(69)), (60, Off(72)), (72, On(60, 100))]);
    // Legato: la nota nuova prima, poi si spegne la vecchia; la stessa si ribatte.
    let mut c = common(); c.gate = 100; c.length = 2;
    assert_eq!(run(&mut Player::NEW, &c, &[step(60, "NOTA", 0), step(62, "NOTA", 0)], 49), [(0, On(60, 100)), (24, On(62, 100)), (24, Off(60)), (48, On(60, 100)), (48, Off(62))]);
    c.length = 1; assert_eq!(run(&mut Player::NEW, &c, &s, 25), [(0, On(60, 100)), (24, Off(60)), (24, On(60, 100))]);
    // Legato su un passo muto: silenzio.
    c.length = 2; assert_eq!(run(&mut Player::NEW, &c, &s, 25), [(0, On(60, 100)), (24, Off(60))]);
    // Tutti saltati: niente, senza bloccarsi.
    assert!(run(&mut Player::NEW, &common(), &[step(60, "NOTA", SKIPPED); 4], 500).is_empty());
}
#[test] fn every_note_goes_off() {
    let mut s = 5u32; let mut rnd = |n: u32| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s % n };
    for _ in 0..600 {
        let mut p = Player::NEW; p.whole = rnd(2) == 0; p.rewind(rnd(9999)); let mut on = std::collections::HashSet::new();
        let mut lines: Vec<Line> = (0..64).map(|_| Line { step: Step { note: rnd(128), chord: rnd(64), state: rnd(3) }, extra: Extra::unpack(if rnd(2) == 0 { 0 } else { rnd(0xffff_ffff) }), controls: [0; 4].map(|_: u8| rnd(129) as u8) }).collect();
        let mut c = common(); let mut last = [999u32; 4];
        for _ in 0..2000 {
            if rnd(40) == 0 { c = Common { length: rnd(66), division: DIVISIONS[rnd(9) as usize].1, key: Key { scale: rnd(18), tonic: rnd(12) }, near: rnd(2) == 0, gate: rnd(101), transpose: rnd(49) as i32 - 24, velocity: 1 + rnd(127), swing: 45 + rnd(40), arpeggio: rnd(6), rate: RATES[rnd(8) as usize].1, smooth: rnd(2) == 0 }; }
            if rnd(20) == 0 { let n = rnd(64) as usize; lines[n].step.state = rnd(3); }
            p.tick(&c, |n| lines[n as usize], |e| match e { Event::On(n, v) => { assert!(on.insert(n), "due volte {n}"); assert!(n < 128 && v > 0 && v < 128) } Event::Off(n) => assert!(on.remove(&n), "mai accesa {n}"), Event::Control(n, v) => { assert!(v < 128 && last[n as usize] != v); last[n as usize] = v; } });
            assert!(on.len() <= 12);
        }
        p.silence(|e| if let Event::Off(n) = e { assert!(on.remove(&n)); }); assert!(on.is_empty() && !p.sounds());
    }
}
fn ons(v: &[(u32, Event)]) -> Vec<(u32, u32)> { v.iter().filter_map(|&(t, e)| if let Event::On(n, _) = e { Some((t, n)) } else { None }).collect() }
fn steps(v: &[(u32, Event)]) -> Vec<u32> { ons(v).iter().map(|x| x.0).collect() }
#[test] fn swing_and_repeats() {
    let mut c = common(); c.length = 1; let one = [step(60, "NOTA", 0)];
    c.swing = 66; assert_eq!(steps(&run(&mut Player::NEW, &c, &one, 100)), [0, 31, 48, 79, 96]);
    c.swing = 75; assert_eq!(steps(&run(&mut Player::NEW, &c, &one, 90)), [0, 36, 48, 84]);
    c.swing = 50; let mut l = [line(one[0])]; l[0].extra.repeats = 3;
    let got = all(&mut Player::NEW, &c, &l, 25); assert_eq!(steps(&got), [0, 8, 16, 24]); assert_eq!(got[1], (4, Event::Off(60)));
    l[0].extra = Extra { gate: 100, velocity: 33, chance: 0, repeats: 0 };
    let got = all(&mut Player::NEW, &c, &l, 25); assert_eq!(got, [(0, Event::On(60, 33)), (24, Event::Off(60)), (24, Event::On(60, 33))]);
    // Un passo legato verso uno staccato: la vecchia si spegne dopo la nuova.
    c.length = 2; let mut l = [line(step(60, "NOTA", 0)), line(step(62, "NOTA", 0))]; l[0].extra.gate = 100;
    assert_eq!(all(&mut Player::NEW, &c, &l, 37), [(0, Event::On(60, 100)), (24, Event::On(62, 100)), (24, Event::Off(60)), (36, Event::Off(62))]);
}
#[test] fn arpeggios() {
    let mut c = common(); c.length = 1; let m = [step(60, "MAJ7", 0)];
    let go = |c: &Common, n| ons(&run(&mut Player::NEW, c, &m, n));
    c.arpeggio = UP; assert_eq!(go(&c, 24), [(0, 60), (6, 64), (12, 67), (18, 71)]);
    c.arpeggio = DOWN; assert_eq!(go(&c, 24), [(0, 71), (6, 67), (12, 64), (18, 60)]);
    c.arpeggio = UP_DOWN; c.division = 96; c.rate = 12; assert_eq!(go(&c, 96).iter().map(|x| x.1).collect::<Vec<_>>(), [60, 64, 67, 71, 67, 64, 60, 64]);
    c.arpeggio = RANDOM; let got = go(&c, 960); assert_eq!(got.len(), 80); for n in [60, 64, 67, 71] { assert!(got.iter().filter(|x| x.1 == n).count() > 8); }
    // Una nota sola resta una nota sola.
    assert_eq!(ons(&run(&mut Player::NEW, &c, &[step(60, "NOTA", 0)], 96)), [(0, 60)]);
    // Dentro e fuori insieme, anche se fuori le note sono di più.
    c.arpeggio = UP; c.rate = 24; let s = [step(60, "13", 0)]; let mut out = Player::NEW; out.whole = true;
    assert_eq!(steps(&run(&mut Player::NEW, &c, &s, 200)), steps(&run(&mut out, &c, &s, 200)));
}
#[test] fn chance() {
    let mut c = common(); c.length = 1; let mut l = [line(step(60, "NOTA", 0))];
    for (stored, percent) in [(0, 100), (1, 0), (26, 25), (51, 50), (101, 100)] {
        l[0].extra.chance = stored; let (mut a, mut b) = (Player::NEW, Player::NEW); a.rewind(77); b.rewind(77); b.whole = true;
        let (x, y) = (all(&mut a, &c, &l, 24 * 4000), all(&mut b, &c, &l, 24 * 4000)); assert_eq!(x, y);
        let n = ons(&x).len() as i32 / 40; assert!((n - percent).abs() <= 2, "{percent}: {n}");
    }
}
#[test] fn controls() {
    let mut c = common(); c.length = 2; let mut l = [line(step(60, "NOTA", 0)), line(step(60, "NOTA", MUTED))]; l[0].controls = [1, 0, 65, 0]; l[1].controls = [128, 0, 65, 0];
    let only = |v: Vec<(u32, Event)>| v.into_iter().filter(|x| matches!(x.1, Event::Control(..))).collect::<Vec<_>>();
    use Event::Control as K;
    assert_eq!(only(all(&mut Player::NEW, &c, &l, 49)), [(0, K(0, 0)), (0, K(2, 64)), (24, K(0, 127)), (48, K(0, 0))]);
    c.smooth = true; let got = only(all(&mut Player::NEW, &c, &l, 48)); let first: Vec<u32> = got.iter().filter_map(|x| if let K(0, v) = x.1 { Some(v) } else { None }).collect();
    assert_eq!(first, [0, 21, 42, 63, 84, 105, 127, 106, 85, 64, 43, 22]); assert_eq!(got.iter().filter(|x| matches!(x.1, K(2, _))).count(), 1);
}
#[test] fn extra_words() { for w in [0u32, 0x01020304, 0x08657f64] { assert_eq!(Extra::unpack(w).pack(), w); } }
#[test] fn step_words() { for bits in 0..0x6000 { let s = Step::unpack(bits); assert_eq!(s.pack(), bits); } }
#[test] fn tempo() {
    for bpm in [30, 97, 120, 300] { let mut m = Metronome::NEW; m.rewind(); let n: u32 = (0..60_000).map(|_| m.ticks(1, bpm)).sum(); assert_eq!(n, bpm * 96 + 1); }
    // Clock esterno con qualche ms di incertezza: mai un tick perso o in più.
    let mut f = Follower::NEW; f.rewind(10); assert_eq!(f.ticks(10, 5, 20.8), 0); assert_eq!(f.ticks(11, 0, 20.8), 1);
    let mut total = 1; for clock in 11..500u32 { for ms in 0..21 { total += f.ticks(clock, ms, 20.8); } assert_eq!(total, (clock - 11) * 4 + 4); }
    assert_eq!(f.ticks(499, 400, 20.8), 0); assert_eq!(f.ticks(500, 0, 20.8), 1);
}

#[test] fn seq_view() {
    use view::*;
    let s = [(57, 22, 0), (53, 21, 1), (48, 18, 0), (55, 27, 0), (57, 22, 0), (50, 13, 2), (52, 31, 0), (60, 0, 0)];
    let c = Common { length: 16, near: true, ..common() }; let mut last = Voicing::NONE;
    let looks: [Look; 8] = std::array::from_fn(|n| { let (note, chord, state) = s[n]; last = written(Step { note, chord, state }, &c, false).near(&last); let mut a = [0u8; 4]; for (t, f) in a.iter_mut().zip(last.get()) { *t = *f as u8; } Look::Notes(a, last.len) });
    let bars: [Look; 8] = std::array::from_fn(|n| if n == 3 { Look::Nothing } else { Look::Bar { value: [50, 80, 20, 0, 100, 5, 63, 50][n], own: n % 3 != 0 } });
    let states: [u8; 64] = std::array::from_fn(|n| s.get(n).map_or(0, |s| s.2 as u8));
    let mut dots = [0u8; 1024];
    let mut go = |name: &str, top, looks, place, first| { draw(&mut dots, &Picture { top, states, length: if first > 8 { 64 } else { 16 }, place, first, looks, range: [45, 76] }); assert!(dots.iter().map(|b| b.count_ones()).sum::<u32>() > 200);
        if let Ok(dir) = std::env::var("VISTA") { let mut out = "P1\n128 64\n".to_string(); for y in 0..64 { for x in 0..128 { out += if dots[y / 8 * 128 + x] >> (y % 8) & 1 != 0 { "0 " } else { "1 " }; } out += "\n"; } std::fs::write(format!("{dir}/{name}.pbm"), out).unwrap(); } };
    go("seq1", Top::State(true, b"5/16 120", b"LA m9"), looks, Some(4), 0);
    go("seq2", Top::Said(b"PASSO 7", b"MI 7 #9"), looks, Some(4), 0);
    go("seq3", Top::State(false, b"16 120", b""), looks, None, 0);
    go("seq4", Top::State(true, b"12/16 EXT", b"SOL# MAJ7 #11"), bars, Some(4), 0);
    go("seq5", Top::State(true, b"12/64 120", b"SOL# TONI INTERI"), bars, Some(11), 8);
    go("seq6", Top::Said(b"PASSO 3 VELOCITY", b"104"), bars, Some(4), 0);
    go("seq7", Top::Said(b"NOTE", b"PASSI 57-64"), looks, Some(4), 56);
    go("seq8", Top::State(true, b"20/64 120", b"RE m11"), looks, Some(19), 16);
}
