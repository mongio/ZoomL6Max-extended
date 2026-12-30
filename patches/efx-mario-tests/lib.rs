#![allow(dead_code)]
#[path = "../efx-loader/l6max/src/math.rs"]
mod math;
#[path = "../efx-loader/l6max/src/controls.rs"]
mod controls;
#[path = "../efx-loader/l6max/src/kept.rs"]
mod kept;
/// The display, for `controls`.
mod knob_dialog {
    pub fn prepare_external_text() -> bool { false }
    pub fn show_external_text(_: &[u8], _: &[u8]) -> bool { false }
}
#[path = "../comune/linea.rs"]
pub mod linea;
#[path = "../comune/lastra.rs"]
pub mod lastra;
#[path = "../efx-timelag/l6max/src/timelag.rs"]
pub mod timelag;
#[path = "../efx-nebbia/l6max/src/nebbia.rs"]
pub mod nebbia;
#[path = "../efx-scia/l6max/src/scia.rs"]
pub mod scia;
#[path = "../efx-orbital/l6max/src/orbital.rs"]
pub mod orbital;
#[path = "../comune/coro.rs"]
pub mod coro;
#[path = "../efx-banco/l6max/src/corodelay.rs"]
pub mod corodelay;
#[path = "../efx-banco-room/l6max/src/corale.rs"]
pub mod corale;

/// Workspace available to an effect: 0xBB800 bytes minus the router's 0x100.
pub const WORKSPACE: usize = 0x000b_b800 - 0x100;

pub fn zeroed<T>() -> Box<T> {
    unsafe {
        let layout = std::alloc::Layout::new::<T>();
        Box::from_raw(std::alloc::alloc_zeroed(layout) as *mut T)
    }
}

/// An effect that works by chunks, fed a sample at a time: what comes out is
/// `linea::CHUNK` samples late.
pub struct Fed<T> {
    effect: Box<T>,
    left: linea::Chunk,
    right: linea::Chunk,
    at: usize,
}

pub fn fed<T>() -> Fed<T> {
    Fed { effect: zeroed(), left: [0.0; linea::CHUNK], right: [0.0; linea::CHUNK], at: 0 }
}

impl<T> std::ops::Deref for Fed<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.effect }
}
impl<T> std::ops::DerefMut for Fed<T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.effect }
}

macro_rules! fed_by_samples {
    ($($effect:ty),*) => { $(impl Fed<$effect> {
        pub fn process_sample(&mut self, left: f32, right: f32) -> (f32, f32) {
            let out = (self.left[self.at], self.right[self.at]);
            (self.left[self.at], self.right[self.at]) = (left, right);
            self.at += 1;
            if self.at == linea::CHUNK {
                self.at = 0;
                self.effect.process_block(&mut self.left, &mut self.right);
            }
            out
        }
    })* };
}
fed_by_samples!(timelag::TimeLag, scia::Scia, orbital::Orbital, corale::Corale, corodelay::CoroDelay);

pub fn noise(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13; *seed ^= *seed >> 17; *seed ^= *seed << 5;
    (*seed as f32 / 4294967296.0) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rms(v: &[(f32, f32)]) -> f32 {
        (v.iter().map(|(l, r)| l * l + r * r).sum::<f32>() / (2 * v.len()) as f32).sqrt()
    }
    fn finite(v: &[(f32, f32)]) -> bool { v.iter().all(|(l, r)| l.is_finite() && r.is_finite()) }

    #[test]
    fn sizes_fit_workspace() {
        let t = std::mem::size_of::<timelag::TimeLag>();
        let n = std::mem::size_of::<nebbia::Nebbia>();
        let sc = std::mem::size_of::<scia::Scia>();
        println!("timelag {t} bytes, nebbia {n} bytes, scia {sc} bytes, workspace {WORKSPACE}");
        assert!(t <= WORKSPACE && n <= WORKSPACE && sc <= WORKSPACE);
    }

    #[test]
    fn values_are_kept_as_written() {
        use controls::{Kind, Parameter};
        use kept::*;
        let ms = Parameter { title: b"T", kind: Kind::Number { step: 20.0, min: 20.0, max: 3400.0, scale: 1.0, unit: b"", ring_min: 20.0, ring_max: 3400.0 } };
        let share = Parameter { title: b"T", kind: Kind::Number { step: 0.01, min: 0.0, max: 1.0, scale: 100.0, unit: b"", ring_min: 0.0, ring_max: 100.0 } };
        let hertz = Parameter { title: b"T", kind: Kind::Number { step: 0.1, min: 0.1, max: 3.0, scale: 1.0, unit: b"", ring_min: 0.1, ring_max: 3.0 } };
        let names = Parameter { title: b"T", kind: Kind::Choice { names: &[b"A", b"B", b"C"] } };
        for (p, last) in [(&ms, 3400u16), (&share, 100), (&hertz, 30), (&names, 2)] {
            for n in 0..=last {
                let v = value_of(p, n);
                if let Kind::Number { min, .. } = p.kind { if whole(p, min) > n { continue; } }
                assert_eq!(whole(p, v), n);
            }
        }
        assert_eq!(value_of(&ms, 16_000), 3400.0);
        assert_eq!(value_of(&names, 9), 2.0);

        let mut rows = [EMPTY; ROWS];
        rows[0][2] = [375, 45, 60, 70, 35, 100, 40, 50];
        rows[4][4] = [50, 6, 3000, 0, 85, 20, 1, 0];
        rows[1][0] = [3400, 100, 60, 25, 30, 0, 0, NONE];
        let mut text = [0u8; FILE];
        let length = write(&rows, [15_999, 7], &mut text);
        println!("{}", std::str::from_utf8(&text[..length]).unwrap());
        let mut back = [EMPTY; ROWS];
        read(&text[..length], &mut back);
        assert_eq!(rows, back);
        // As long as it can be; broken lines; what a hand can write.
        let mut full = [[[9999u16; VALUES]; EFFECTS]; ROWS];
        full[2][1][3] = 16_000;
        let length = write(&full, [15_999, 15_999], &mut text);
        assert!(length < FILE);
        read(&text[..length], &mut back);
        assert_eq!(full, back);
        read(b"A SCIA=1 2\nB SCIA\nZ SCIA=1\nA NIENTE=3\nC TIMELAG=5 x 99999 7 7 7 7 7 7 7\r\nN SCIA= 4  5\t6", &mut back);
        assert_eq!(back[1][2], [1, 2, NONE, NONE, NONE, NONE, NONE, NONE]);
        assert_eq!(back[2], EMPTY[..]);
        assert_eq!(back[3][0], [5, NONE, NONE, 7, 7, 7, 7, 7]);
        assert_eq!(back[0][2][..3], [4, 5, 6]);

        assert_eq!(tag(&text[..length]), [15_999, 15_999]);
        assert_eq!(tag(b"N SCIA=4\r\n"), [NONE; 2]);

        // A take's file.
        let mut take = [0u8; TAKE];
        let length = write_take([NAMES[4], NAMES[4]], &full[2], &mut take);
        assert!(length <= TAKE);
        let mut one = EMPTY;
        read(&take[..length], std::slice::from_mut(&mut one));
        assert_eq!(one, full[2]);
        let length = write_take([STOCK, NAMES[2]], &rows[0], &mut take);
        println!("{}", std::str::from_utf8(&take[..length]).unwrap());
        assert_eq!(choices(&take[..length]), [Some(STOCK), Some(NAMES[2])]);
        assert_eq!(choices(b"ROOM=X\nN SCIA=1"), [Some(&b"X"[..]), None]);
        let folder = |name: &str| tag_of(&name.encode_utf16().collect::<Vec<_>>());
        assert_ne!(folder("A:\\RECORDER\\250101_000900"), folder("A:\\RECORDER\\250101_000901"));

        let shown = |ms: u16| tempo(ms).map(|(text, length)| String::from_utf8(text[..length].to_vec()).unwrap());
        assert_eq!(shown(500), ["TEMPO 500 MS", "120 BPM"]);
        assert_eq!(shown(480), ["TEMPO 480 MS", "125 BPM"]);
        assert_eq!(shown(470), ["TEMPO 470 MS", "127.7 BPM"]);
        assert_eq!(shown(3400), ["TEMPO 3400 MS", "17.6 BPM"]);
        assert_eq!(shown(16_000), ["TEMPO", "16000 MS"]);
        assert_eq!(shown(6000), ["TEMPO 6000 MS", "10 BPM"]);
        assert_eq!(shown(200), ["TEMPO 200 MS", "300 BPM"]);
        assert_eq!(shown(115), ["TEMPO", "115 MS"]);

        let mut taps = Taps::NEW;
        assert_eq!(taps.tap(1000), None);
        assert_eq!(taps.tap(1100), None);
        assert_eq!(taps.tap(1500), Some(500));
        assert_eq!(taps.tap(1560), None);
        assert_eq!(taps.tap(2010), Some(505));
        for n in 0..8 { taps.tap(2010 + 400 * (n + 1)); }
        assert_eq!(taps.tap(2010 + 3600), Some(400));
        assert_eq!(taps.tap(20_000), None);
        taps.forget();
        assert_eq!(taps.tap(20_300), None);
    }

    #[test]
    fn timelag_echo_at_time() {
        let mut t = fed::<timelag::TimeLag>();
        let mut p = timelag::Parameters::default();
        p.time_ms = 500.0; p.wear = 0.0; p.feedback = 0.5;
        t.init(p, 48000.0);
        let mut out = vec![];
        for i in 0..96000 { out.push(t.process_sample(if i == 0 { 0.8 } else { 0.0 }, 0.0)); }
        assert!(finite(&out));
        let peak = out.iter().enumerate().max_by(|a, b| a.1.0.abs().partial_cmp(&b.1.0.abs()).unwrap()).unwrap().0;
        println!("first echo peak at {peak} samples");
        assert!((peak as i32 - 24000).abs() < 30);
    }

    #[test]
    fn timelag_feedback_full_and_hold_stay_bounded() {
        let mut t = fed::<timelag::TimeLag>();
        let mut p = timelag::Parameters::default();
        p.time_ms = 800.0; p.feedback = 1.0; p.drive = 1.0; p.wear = 1.0;
        t.init(p, 48000.0);
        let mut s = 1u32;
        let mut out = vec![];
        for i in 0..48000 * 20 {
            let x = if i < 48000 * 5 { 0.5 * noise(&mut s) } else { 0.0 };
            out.push(t.process_sample(x, x));
        }
        assert!(finite(&out));
        let last = rms(&out[out.len() - 48000..]);
        println!("full feedback tail rms {last}");
        assert!(last < 1.0 && last > 0.01);
        // HOLD keeps the loop.
        p.hold = true; t.set_parameters(p);
        let mut held = vec![];
        for _ in 0..48000 * 10 { held.push(t.process_sample(0.5, 0.5)); }
        let a = rms(&held[48000..96000]); let b = rms(&held[held.len() - 48000..]);
        println!("hold rms {a} -> {b}");
        assert!(b > a * 0.7 && b < a * 1.3);
    }

    #[test]
    fn timelag_ping_pong_crosses() {
        let mut t = fed::<timelag::TimeLag>();
        let mut p = timelag::Parameters::default();
        p.time_ms = 250.0; p.wear = 0.0; p.ping_pong = true; p.feedback = 0.7;
        t.init(p, 48000.0);
        let mut out = vec![];
        for i in 0..48000 { out.push(t.process_sample(if i == 0 { 0.8 } else { 0.0 }, if i == 0 { 0.8 } else { 0.0 })); }
        let l1 = out[11990..12030].iter().map(|x| x.0.abs()).fold(0.0, f32::max);
        let r1 = out[11990..12030].iter().map(|x| x.1.abs()).fold(0.0, f32::max);
        let r2 = out[23990..24030].iter().map(|x| x.1.abs()).fold(0.0, f32::max);
        println!("pp l1 {l1} r1 {r1} r2 {r2}");
        assert!(l1 > 0.3 && r1 < 0.01 && r2 > 0.2);
    }

    #[test]
    fn nebbia_decays_and_freezes() {
        for shimmer in [0.0, 1.0] {
            let mut n = zeroed::<nebbia::Nebbia>();
            let mut p = nebbia::Parameters::default();
            p.decay_s = 3.0; p.shimmer = shimmer;
            n.init(p);
            let mut s = 7u32;
            let mut out = vec![];
            for i in 0..48000 * 12 {
                let x = if i < 4800 { 0.5 * noise(&mut s) } else { 0.0 };
                out.push(n.process_sample(x, -x * 0.5));
            }
            assert!(finite(&out));
            let early = rms(&out[4800..14400]);
            let at3 = rms(&out[4800 + 3 * 48000..4800 + 3 * 48000 + 9600]);
            let late = rms(&out[out.len() - 9600..]);
            let db = 20.0 * (at3 / early).log10();
            println!("shimmer {shimmer}: early {early} at3s {at3} ({db:.1} dB) late {late}");
            assert!(early > 0.02);
            assert!(late < early * 0.05);
            if shimmer == 0.0 { assert!(db < -40.0 && db > -80.0); }
        }
        // Freeze holds the tail.
        let mut n = zeroed::<nebbia::Nebbia>();
        let mut p = nebbia::Parameters::default();
        n.init(p);
        let mut s = 3u32;
        for _ in 0..24000 { let x = 0.3 * noise(&mut s); n.process_sample(x, x); }
        p.freeze = true; n.set_parameters(p);
        let mut held = vec![];
        for _ in 0..48000 * 20 { let x = 0.3 * noise(&mut s); held.push(n.process_sample(x, x)); }
        assert!(finite(&held));
        let a = rms(&held[48000..96000]); let b = rms(&held[held.len() - 48000..]);
        println!("freeze rms {a} -> {b}");
        assert!(b > a * 0.6 && b < a * 1.5);
    }

    #[test]
    fn nebbia_max_everything_bounded() {
        let mut n = zeroed::<nebbia::Nebbia>();
        let p = nebbia::Parameters { size: 1.0, decay_s: 20.0, damping: 0.0, predelay_ms: 250.0, modulation: 1.0, shimmer: 1.0, diffusion: 1.0, freeze: false };
        n.init(p);
        let mut s = 9u32;
        let mut out = vec![];
        for _ in 0..48000 * 20 { let x = 0.7 * noise(&mut s); out.push(n.process_sample(x, x)); }
        assert!(finite(&out));
        let peak = out.iter().map(|(l, r)| l.abs().max(r.abs())).fold(0.0, f32::max);
        println!("max-settings peak {peak} rms {}", rms(&out[out.len() - 48000..]));
        assert!(peak < 8.0);
    }

    #[test]
    fn cost_per_sample() {
        let mut t = fed::<timelag::TimeLag>();
        t.init(timelag::Parameters::default(), 48000.0);
        let mut n = zeroed::<nebbia::Nebbia>();
        n.init(nebbia::Parameters { shimmer: 0.5, ..Default::default() });
        let mut s = 5u32;
        let frames = 48000 * 10;
        let t0 = std::time::Instant::now();
        let mut acc = 0.0;
        for _ in 0..frames { let x = noise(&mut s) * 0.3; acc += t.process_sample(x, x).0; }
        let t1 = t0.elapsed();
        let t0 = std::time::Instant::now();
        for _ in 0..frames { let x = noise(&mut s) * 0.3; acc += n.process_sample(x, x).0; }
        let t2 = t0.elapsed();
        println!("host ns/frame: timelag {:.1}, nebbia {:.1} ({acc})", t1.as_nanos() as f64 / frames as f64, t2.as_nanos() as f64 / frames as f64);
    }
}

#[cfg(test)]
#[path = "../efx-plateau/l6max/src/plateau.rs"]
mod plateau;
#[cfg(test)]
mod cost_reference {
    use super::*;
    #[test]
    fn plateau_cost_reference() {
        let mut p = zeroed::<plateau::PlateauReverb>();
        p.init(plateau::PlateauParameters::default());
        let mut s = 5u32;
        let frames = 48000 * 10;
        let t0 = std::time::Instant::now();
        let mut acc = 0.0;
        for _ in 0..frames { let x = noise(&mut s) * 0.3; acc += p.process_sample(x, x).0; }
        println!("host ns/frame: plateau {:.1} ({acc})", t0.elapsed().as_nanos() as f64 / frames as f64);
    }
}

#[cfg(test)]
mod scia_tests {
    use super::*;
    fn rms(v: &[(f32, f32)]) -> f32 {
        (v.iter().map(|(l, r)| l * l + r * r).sum::<f32>() / (2 * v.len()).max(1) as f32).sqrt()
    }
    fn render(p: scia::Parameters, secs: f32, mut input: impl FnMut(usize) -> f32) -> Vec<(f32, f32)> {
        let mut s = fed::<scia::Scia>();
        s.init(p, 48000.0);
        (0..(48000.0 * secs) as usize).map(|i| { let x = input(i); s.process_sample(x, x) }).collect()
    }

    #[test]
    fn scia_mix_zero_is_pure_delay() {
        let p = scia::Parameters { mix: 0.0, time_ms: 500.0, feedback: 0.5, ..Default::default() };
        let out = render(p, 2.0, |i| if i == 0 { 0.8 } else { 0.0 });
        let peak = out.iter().enumerate().max_by(|a, b| a.1.0.abs().partial_cmp(&b.1.0.abs()).unwrap()).unwrap().0;
        // Between echoes there is silence: no reverb tail.
        let between = rms(&out[26000..46000]);
        println!("mix 0: first echo at {peak}, rms between echoes {between}");
        assert!((peak as i32 - 24000).abs() < 30);
        assert!(between < 1e-4);
    }

    #[test]
    fn scia_mix_one_is_pure_reverb() {
        let p = scia::Parameters { mix: 1.0, time_ms: 500.0, feedback: 0.5, ..Default::default() };
        let mut seed = 11u32;
        let burst: Vec<f32> = (0..4800).map(|_| 0.5 * noise(&mut seed)).collect();
        let out = render(p, 3.0, |i| if i < 4800 { burst[i] } else { 0.0 });
        assert!(out.iter().all(|(l, r)| l.is_finite() && r.is_finite()));
        // Reverb answers right away (no 500 ms gap), and keeps a dense tail.
        let early = rms(&out[2400..9600]);
        let around_echo = rms(&out[24000..28800]);
        let gap = rms(&out[12000..20000]);
        println!("mix 1: early {early} gap {gap} at-echo-time {around_echo}");
        assert!(early > 0.01);
        // Without echoes there is no jump at the echo time.
        assert!(around_echo < gap * 1.3);
    }

    #[test]
    fn scia_middle_echoes_feed_reverb_and_density() {
        let p = scia::Parameters { mix: 0.5, time_ms: 400.0, feedback: 0.3, ..Default::default() };
        let out = render(p, 3.0, |i| if i == 0 { 0.8 } else { 0.0 });
        // Before the first echo nothing comes out (the dry signal does not reach the reverb yet).
        let before = rms(&out[100..19000]);
        let after = rms(&out[19300..40000]);
        // Density: fraction of near-zero samples in the tail.
        let tail = &out[24000..72000];
        let quiet = tail.iter().filter(|(l, _)| l.abs() < 1e-5).count() as f32 / tail.len() as f32;
        println!("mix 0.5: before {before} after {after} quiet fraction {quiet}");
        assert!(before < 1e-4 && after > 0.002);
        assert!(quiet < 0.05);
    }

    #[test]
    fn scia_extremes_bounded() {
        let p = scia::Parameters { time_ms: 2000.0, feedback: 1.0, tone: 1.0, decay: 1.0, damping: 0.0, size: 1.5, modulation: 1.0, mix: 0.5 };
        let mut seed = 5u32;
        let out = render(p, 20.0, |_| 0.7 * noise(&mut seed));
        let peak = out.iter().map(|(l, r)| l.abs().max(r.abs())).fold(0.0, f32::max);
        assert!(out.iter().all(|(l, r)| l.is_finite() && r.is_finite()));
        println!("extremes peak {peak} rms {}", rms(&out[out.len() - 48000..]));
        assert!(peak < 8.0);
        // Decay at max still dies out once the input stops.
        let p = scia::Parameters { decay: 1.0, mix: 1.0, ..Default::default() };
        let mut seed = 6u32;
        let out = render(p, 40.0, |i| if i < 48000 { 0.5 * noise(&mut seed) } else { 0.0 });
        let a = rms(&out[48000..96000]);
        let b = rms(&out[out.len() - 48000..]);
        println!("decay max: {a} -> {b} after 38 s");
        assert!(b < a * 0.1);
    }

    #[test]
    fn scia_cost() {
        let mut s = fed::<scia::Scia>();
        s.init(scia::Parameters::default(), 48000.0);
        let mut seed = 5u32;
        let frames = 48000 * 10;
        let t0 = std::time::Instant::now();
        let mut acc = 0.0;
        for _ in 0..frames { let x = noise(&mut seed) * 0.3; acc += s.process_sample(x, x).0; }
        println!("host ns/frame: scia {:.1} ({acc})", t0.elapsed().as_nanos() as f64 / frames as f64);
    }

    #[test]
    fn orbital_fits_and_stays_bounded_in_every_mode() {
        let size = std::mem::size_of::<orbital::Orbital>();
        println!("orbital {size} bytes");
        assert!(size <= WORKSPACE);
        let mut seed = 7u32;
        for mode in 0..orbital::M_NUM {
            for extreme in [false, true] {
                let mut o = fed::<orbital::Orbital>();
                o.init(48000.0);
                o.set_mode(mode);
                if extreme {
                    for v in o.p.iter_mut() { *v = 1.0; }
                }
                let mut peak = 0.0f32;
                let mut energy = 0.0f32;
                for _ in 0..96000 {
                    let x = noise(&mut seed) * 0.5;
                    let (l, r) = o.process_sample(x, -x);
                    assert!(l.is_finite() && r.is_finite(), "mode {mode} not finite");
                    peak = peak.max(l.abs()).max(r.abs());
                    energy += l * l + r * r;
                }
                assert!(peak <= 1.0, "mode {mode} peak {peak}");
                assert!(energy > 1.0, "mode {mode} silent");
            }
        }
    }
}

#[cfg(test)]
mod corale_tests {
    use super::*;
    fn rms(v: &[(f32, f32)]) -> f32 {
        (v.iter().map(|(l, r)| l * l + r * r).sum::<f32>() / (2 * v.len()).max(1) as f32).sqrt()
    }
    fn render(p: corale::Parameters, secs: f32, mut input: impl FnMut(usize) -> f32) -> Vec<(f32, f32)> {
        let mut c = fed::<corale::Corale>();
        c.init(p, 48000.0);
        (0..(48000.0 * secs) as usize).map(|i| { let x = input(i); c.process_sample(x, x) }).collect()
    }
    /// Correlation of the two sides: 1 = mono.
    fn correlation(v: &[(f32, f32)]) -> f32 {
        let (mut a, mut b, mut c) = (0.0f64, 0.0f64, 0.0f64);
        for &(l, r) in v { a += (l * r) as f64; b += (l * l) as f64; c += (r * r) as f64; }
        (a / (b * c).sqrt()) as f32
    }

    #[test]
    fn corale_fits_level_and_decay() {
        let size = std::mem::size_of::<corale::Corale>();
        println!("corale {size} bytes (workspace {WORKSPACE})");
        assert!(size <= WORKSPACE);
        let burst = |seed: u32| { let mut s = seed; (0..48000).map(|_| 0.3 * noise(&mut s)).collect::<Vec<f32>>() };
        let b = burst(21);
        let out = render(corale::Parameters::default(), 8.0, |i| *b.get(i).unwrap_or(&0.0));
        let mut sc = fed::<scia::Scia>();
        sc.init(scia::Parameters { mix: 1.0, ..Default::default() }, 48000.0);
        let reference: Vec<_> = (0..48000 * 8).map(|i| { let x = *b.get(i).unwrap_or(&0.0); sc.process_sample(x, x) }).collect();
        let (level, other) = (rms(&out[24000..48000]), rms(&reference[24000..48000]));
        let late = rms(&out[48000 * 7..]);
        println!("corale level {level}, SCIA reverb {other}, after 6 s {late}, sides {}", correlation(&out[24000..48000]));
        assert!(level > other * 0.5 && level < other * 2.0);
        assert!(late < level * 0.01);
        assert!(correlation(&out[24000..48000]) < 0.6);
    }

    #[test]
    fn corale_chorus_moves_the_pitch() {
        // A steady tone: without the chorus the level of the tail input is
        // steady; the sweep makes it beat.
        let depth = |chorus: f32| {
            let p = corale::Parameters { chorus, rate_hz: 1.0, decay: 0.0, modulation: 0.0, ..Default::default() };
            let out = render(p, 5.0, |i| 0.3 * (i as f32 * 0.115).sin());
            let blocks: Vec<f32> = out[48000..].chunks(2400).map(rms).collect();
            let hi = blocks.iter().fold(0.0f32, |a, &b| a.max(b));
            let lo = blocks.iter().fold(9.0f32, |a, &b| a.min(b));
            hi / lo
        };
        let (off, on) = (depth(0.0), depth(1.0));
        println!("level swing: chorus off {off:.3}, on {on:.3}");
        assert!(off < 1.05 && on > 1.1);
    }

    #[test]
    fn corale_extremes_bounded_and_die_out() {
        let p = corale::Parameters { chorus: 1.0, rate_hz: 3.0, decay: 1.0, damping: 0.0, size: 1.5, predelay_ms: 250.0, low_cut: 0.0, modulation: 1.0 };
        let mut seed = 5u32;
        let out = render(p, 20.0, |_| 0.7 * noise(&mut seed));
        let peak = out.iter().map(|(l, r)| l.abs().max(r.abs())).fold(0.0, f32::max);
        println!("extremes peak {peak}");
        assert!(out.iter().all(|(l, r)| l.is_finite() && r.is_finite()) && peak < 8.0);
        let mut seed = 6u32;
        let out = render(p, 40.0, |i| if i < 48000 { 0.5 * noise(&mut seed) } else { 0.0 });
        let (a, b) = (rms(&out[48000..96000]), rms(&out[out.len() - 48000..]));
        println!("decay max: {a} -> {b} after 38 s");
        assert!(b < a * 0.1);
    }

    #[test]
    fn cost_against_scia() {
        let frames = 48000 * 5;
        let mut best = [f64::MAX; 4];
        let mut acc = 0.0;
        for _ in 0..3 {
            let mut seed = 9u32;
            let mut sc = fed::<scia::Scia>();
            sc.init(scia::Parameters::default(), 48000.0);
            let t0 = std::time::Instant::now();
            for _ in 0..frames { let x = noise(&mut seed) * 0.3; acc += sc.process_sample(x, x).0; }
            best[0] = best[0].min(t0.elapsed().as_nanos() as f64 / frames as f64);
            let mut or = fed::<orbital::Orbital>();
            or.init(48000.0);
            or.set_mode(orbital::M_XPHASER);
            let t0 = std::time::Instant::now();
            for _ in 0..frames { let x = noise(&mut seed) * 0.3; acc += or.process_sample(x, x).0; }
            best[1] = best[1].min(t0.elapsed().as_nanos() as f64 / frames as f64);
            let mut co = fed::<corale::Corale>();
            co.init(corale::Parameters::default(), 48000.0);
            let t0 = std::time::Instant::now();
            for _ in 0..frames { let x = noise(&mut seed) * 0.3; acc += co.process_sample(x, x).0; }
            best[2] = best[2].min(t0.elapsed().as_nanos() as f64 / frames as f64);
            let mut cd = fed::<corodelay::CoroDelay>();
            cd.init(corodelay::Parameters::default(), 48000.0);
            let t0 = std::time::Instant::now();
            for _ in 0..frames { let x = noise(&mut seed) * 0.3; acc += cd.process_sample(x, x).0; }
            best[3] = best[3].min(t0.elapsed().as_nanos() as f64 / frames as f64);
        }
        println!("host ns/frame: scia {:.1}, orbital {:.1}, corale {:.1}, coro delay {:.1} ({acc})", best[0], best[1], best[2], best[3]);
    }
}

#[cfg(test)]
mod corodelay_tests {
    use super::*;
    use corodelay::{CoroDelay, Parameters};

    fn click(p: Parameters, secs: f32) -> Vec<(f32, f32)> {
        let mut d = fed::<CoroDelay>();
        d.init(p, 48000.0);
        (0..(48000.0 * secs) as usize).map(|i| { let x = if i == 0 { 0.5 } else { 0.0 }; d.process_sample(x, x) }).collect()
    }
    fn peak(v: &[(f32, f32)], at: usize) -> (f32, f32) {
        v[at - 40..at + 40].iter().fold((0.0, 0.0), |a, x| (a.0.max(x.0.abs()), a.1.max(x.1.abs())))
    }
    fn clean() -> Parameters {
        Parameters { chorus: 0.0, time_ms: 250.0, feedback: 0.5, tone: 1.0, low_cut: 0.0, ..Default::default() }
    }

    #[test]
    fn echoes_on_time_and_clean() {
        println!("coro delay {} bytes (workspace {WORKSPACE})", std::mem::size_of::<CoroDelay>());
        assert!(std::mem::size_of::<CoroDelay>() <= WORKSPACE);
        let out = click(clean(), 2.0);
        let (a, b, c) = (peak(&out, 12000).0, peak(&out, 24000).0, peak(&out, 36000).0);
        println!("echoes {a:.3} {b:.3} {c:.3}");
        assert!((a - 0.5).abs() < 0.01 && (b / a - 0.49).abs() < 0.01 && (c / b - 0.49).abs() < 0.01);
        let between = out[12100..23900].iter().fold(0.0f32, |m, x| m.max(x.0.abs()));
        assert!(between < 0.01, "between {between}");
        // Wet only, unless DIRETTO is up.
        assert!(peak(&out, 40).0 < 1e-3);
        assert!((peak(&click(Parameters { direct: 1.0, ..clean() }, 1.0), 40).0 - 0.5).abs() < 0.01);
    }

    #[test]
    fn ping_pong_alternates() {
        let out = click(Parameters { ping_pong: true, ..clean() }, 2.0);
        let e: Vec<_> = (1..=4).map(|k| peak(&out, 12000 * k)).collect();
        println!("ping-pong {e:.3?}");
        assert!(e[0].0 > 0.45 && e[0].1 < 0.01 && e[1].1 > 0.45 && e[1].0 < 0.01);
        assert!(e[2].0 > 0.1 && e[2].1 < 0.01 && e[3].1 > 0.1);
    }

    #[test]
    fn new_time_does_not_bend_the_pitch() {
        // A steady 440 Hz through the change: every cycle keeps its length.
        let mut d = fed::<CoroDelay>();
        let mut p = Parameters { feedback: 0.0, ..clean() };
        d.init(p, 48000.0);
        let mut out = vec![];
        for i in 0..96000 {
            if i == 48000 { p.time_ms = 700.0; d.set_parameters(p); }
            let x = 0.4 * (std::f32::consts::TAU * 440.0 * i as f32 / 48000.0).sin();
            out.push(d.process_sample(x, x).0);
        }
        let after = &out[50200..80000];
        let ups = after.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32;
        let hz = ups * 48000.0 / after.len() as f32;
        let jump = out[47990..50200].windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        println!("after the change {hz:.1} Hz, largest step {jump:.3}");
        assert!((hz - 440.0).abs() < 2.0 && jump < 0.05);
    }

    #[test]
    fn extremes_stay_bounded() {
        for ping_pong in [false, true] {
            let mut d = fed::<CoroDelay>();
            d.init(Parameters { chorus: 1.0, rate_hz: 3.0, time_ms: 20.0, feedback: 1.0, tone: 1.0, low_cut: 0.0, ping_pong, direct: 1.0 }, 48000.0);
            let mut seed = 4u32;
            let mut top = 0.0f32;
            for i in 0..48000 * 20 {
                let x = if i < 48000 * 10 { noise(&mut seed) * 0.8 } else { 0.0 };
                let (l, r) = d.process_sample(x, -x);
                assert!(l.is_finite() && r.is_finite());
                top = top.max(l.abs()).max(r.abs());
            }
            println!("extremes peak {top}");
            assert!(top < 3.0);
        }
    }
}

/// The knobs turned at random, slow and fast, still and never still: the sound
/// stays within bounds, and every value reaches the place it was sent to.
#[cfg(test)]
mod knob_tests {
    use super::*;
    macro_rules! turned {
        ($effect:ty, $most:expr, $parameters:expr) => {
            for rate in [48_000.0, 44_100.0] {
                let mut seed = 0x9e37_79b9;
                let mut q = [0.5f32; 8];
                let mut a = zeroed::<$effect>();
                a.init($parameters(&q), rate);
                let mut top = 0.0f32;
                for block in 0..12_000 {
                    if block % 97 == 96 || (block / 1500) % 4 == 3 {
                        q[block % 8] = noise(&mut seed) * 0.5 + 0.5;
                        a.set_parameters($parameters(&q));
                    }
                    let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
                    if block % 1000 < 700 {
                        l.iter_mut().chain(&mut r).for_each(|x| *x = 0.6 * noise(&mut seed));
                    }
                    a.process_block(&mut l, &mut r);
                    for x in l.iter().chain(&r) {
                        assert!(x.is_finite());
                        top = top.max(x.abs());
                    }
                }
                println!("{} at {rate}: peak {top:.2}", stringify!($effect));
                assert!(top > 0.05 && top < $most);
            }
        };
    }

    #[test]
    fn scia() {
        turned!(scia::Scia, 6.0, |q: &[f32; 8]| scia::Parameters {
            time_ms: 20.0 + 1980.0 * q[0], feedback: q[1], tone: q[2], decay: q[3],
            damping: q[4], size: 0.5 + q[5], modulation: q[6], mix: q[7],
        });
    }

    #[test]
    fn corale() {
        turned!(corale::Corale, 6.0, |q: &[f32; 8]| corale::Parameters {
            chorus: q[0], rate_hz: 0.1 + 2.9 * q[1], decay: q[2], damping: q[3],
            size: 0.5 + q[4], predelay_ms: 250.0 * q[5], low_cut: q[6], modulation: q[7],
        });
    }

    #[test]
    fn timelag() {
        turned!(timelag::TimeLag, 2.0, |q: &[f32; 8]| timelag::Parameters {
            time_ms: 20.0 + 3380.0 * q[0], feedback: q[1], tone: q[2], wear: q[3],
            drive: q[4], ping_pong: q[5] > 0.6, spread: 0.5 * q[6], hold: q[7] > 0.8,
        });
    }

    #[test]
    fn corodelay() {
        turned!(corodelay::CoroDelay, 3.0, |q: &[f32; 8]| corodelay::Parameters {
            chorus: q[0], rate_hz: 0.1 + 2.9 * q[1], time_ms: 20.0 + 2980.0 * q[2], feedback: q[3],
            tone: q[4], low_cut: q[5], ping_pong: q[6] > 0.5, direct: q[7],
        });
    }

    /// Up to 1.32 a delay or a size stopped just short of its place, and the
    /// effect took its slowest way for ever after.
    #[test]
    fn values_arrive() {
        for k in [0.00014, 0.0002, 0.0003, 0.001] {
            for (mut now, to) in [(4800.0f32, 5760.0f32), (18_000.0, 95_999.5), (1.0, 1.3), (1.3, 0.7), (0.5, 0.0), (0.0, 1.0)] {
                let steps = (0..30_000).position(|_| { now = linea::glide(now, to, linea::over_chunk(k)); now == to });
                assert!(steps.is_some(), "{k} {to}: stands at {now}");
            }
        }
    }
}
