//! Prove sul computer del sequencer: accordi, rivolti, passi, tempo.
#[path = "l6max/src/seq/chords.rs"]
mod chords;
#[path = "l6max/src/seq/player.rs"]
mod player;
use chords::*;
use player::*;

const C: Key = Key { scale: 0, tonic: 0 };
fn common() -> Common {
    Common { length: 4, division: 24, key: C, near: false, gate: 50, transpose: 0, velocity: 100 }
}
fn step(note: u32, chord: &str, state: u32) -> Step {
    Step { note, chord: CHORDS.iter().position(|c| c.name == chord.as_bytes()).unwrap() as u32, state }
}
fn run(p: &mut Player, c: &Common, s: &[Step], ticks: u32) -> Vec<(u32, Event)> {
    let mut out = vec![];
    for t in 0..ticks { p.tick(c, |n| s[n as usize], |e| out.push((t, e))); }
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
    for _ in 0..300 {
        let mut p = Player::NEW; p.whole = rnd(2) == 0; let mut on = std::collections::HashSet::new();
        let mut steps: Vec<Step> = (0..64).map(|_| Step { note: rnd(128), chord: rnd(64), state: rnd(3) }).collect();
        let mut c = common();
        for _ in 0..2000 {
            if rnd(40) == 0 { c = Common { length: rnd(66), division: DIVISIONS[rnd(9) as usize].1, key: Key { scale: rnd(18), tonic: rnd(12) }, near: rnd(2) == 0, gate: rnd(101), transpose: rnd(49) as i32 - 24, velocity: 1 + rnd(127) }; }
            if rnd(20) == 0 { let n = rnd(64) as usize; steps[n].state = rnd(3); }
            p.tick(&c, |n| steps[n as usize], |e| match e { Event::On(n, _) => { assert!(on.insert(n), "due volte {n}"); assert!(n < 128) } Event::Off(n) => assert!(on.remove(&n), "mai accesa {n}") });
            assert!(on.len() <= 12);
        }
        p.silence(|e| if let Event::Off(n) = e { assert!(on.remove(&n)); }); assert!(on.is_empty() && !p.sounds());
    }
}
#[test] fn step_words() { for bits in 0..0x6000 { let s = Step::unpack(bits); assert_eq!(s.pack(), bits); } }
#[test] fn tempo() {
    for bpm in [30, 97, 120, 300] { let mut m = Metronome::NEW; m.rewind(); let n: u32 = (0..60_000).map(|_| m.ticks(1, bpm)).sum(); assert_eq!(n, bpm * 96 + 1); }
    // Clock esterno con qualche ms di incertezza: mai un tick perso o in più.
    let mut f = Follower::NEW; f.rewind(10); assert_eq!(f.ticks(10, 5, 20.8), 0); assert_eq!(f.ticks(11, 0, 20.8), 1);
    let mut total = 1; for clock in 11..500u32 { for ms in 0..21 { total += f.ticks(clock, ms, 20.8); } assert_eq!(total, (clock - 11) * 4 + 4); }
    assert_eq!(f.ticks(499, 400, 20.8), 0); assert_eq!(f.ticks(500, 0, 20.8), 1);
}
