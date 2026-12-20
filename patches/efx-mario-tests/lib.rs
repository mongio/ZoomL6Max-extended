#![allow(dead_code)]
#[path = "../efx-loader/l6max/src/math.rs"]
mod math;
#[path = "../efx-timelag/l6max/src/timelag.rs"]
pub mod timelag;
#[path = "../efx-nebbia/l6max/src/nebbia.rs"]
pub mod nebbia;

/// Workspace available to an effect: 0xBB800 bytes minus the router's 0x100.
pub const WORKSPACE: usize = 0x000b_b800 - 0x100;

pub fn zeroed<T>() -> Box<T> {
    unsafe {
        let layout = std::alloc::Layout::new::<T>();
        Box::from_raw(std::alloc::alloc_zeroed(layout) as *mut T)
    }
}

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
        println!("timelag {t} bytes, nebbia {n} bytes, workspace {WORKSPACE}");
        assert!(t <= WORKSPACE && n <= WORKSPACE);
    }

    #[test]
    fn timelag_echo_at_time() {
        let mut t = zeroed::<timelag::TimeLag>();
        let mut p = timelag::Parameters::default();
        p.time_ms = 500.0; p.wear = 0.0; p.feedback = 0.5;
        t.init(p);
        let mut out = vec![];
        for i in 0..96000 { out.push(t.process_sample(if i == 0 { 0.8 } else { 0.0 }, 0.0)); }
        assert!(finite(&out));
        let peak = out.iter().enumerate().max_by(|a, b| a.1.0.abs().partial_cmp(&b.1.0.abs()).unwrap()).unwrap().0;
        println!("first echo peak at {peak} samples");
        assert!((peak as i32 - 24000).abs() < 30);
    }

    #[test]
    fn timelag_feedback_full_and_hold_stay_bounded() {
        let mut t = zeroed::<timelag::TimeLag>();
        let mut p = timelag::Parameters::default();
        p.time_ms = 800.0; p.feedback = 1.0; p.drive = 1.0; p.wear = 1.0;
        t.init(p);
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
        let mut t = zeroed::<timelag::TimeLag>();
        let mut p = timelag::Parameters::default();
        p.time_ms = 250.0; p.wear = 0.0; p.ping_pong = true; p.feedback = 0.7;
        t.init(p);
        let mut out = vec![];
        for i in 0..48000 { out.push(t.process_sample(if i == 0 { 0.8 } else { 0.0 }, if i == 0 { 0.8 } else { 0.0 })); }
        let l1 = out[11990..12010].iter().map(|x| x.0.abs()).fold(0.0, f32::max);
        let r1 = out[11990..12010].iter().map(|x| x.1.abs()).fold(0.0, f32::max);
        let r2 = out[23990..24010].iter().map(|x| x.1.abs()).fold(0.0, f32::max);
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
        let mut t = zeroed::<timelag::TimeLag>();
        t.init(timelag::Parameters::default());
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
