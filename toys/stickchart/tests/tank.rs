//! The tank's physics, headless: `cargo test --release -p stickchart`.
use stickchart::tank::{ray, Tank, LAMBDA};

#[test]
fn rays_bend_round_an_island_and_cross_behind() {
    let mut t = Tank::new(160, 300, std::f32::consts::FRAC_PI_2);
    t.set_down([80.0, 100.0], LAMBDA * 0.5, 0.0, 0.0);
    let reach = t.shells[0].reach();
    let mut a = Vec::new();
    let mut b = Vec::new();
    let bounds = [0.0, 0.0, 160.0, 300.0];
    ray(
        &t,
        [80.0 - reach * 0.7, 10.0],
        std::f32::consts::FRAC_PI_2,
        bounds,
        2.0,
        &mut a,
    );
    ray(
        &t,
        [80.0 + reach * 0.7, 10.0],
        std::f32::consts::FRAC_PI_2,
        bounds,
        2.0,
        &mut b,
    );
    // both go on past the island, and the left one ends right of where the right one ends (they crossed)
    let (ea, eb) = (a.last().unwrap(), b.last().unwrap());
    assert!(
        ea[1] > 100.0 + reach && eb[1] > 100.0 + reach,
        "{ea:?} {eb:?}"
    );
    assert!(ea[0] > eb[0], "{ea:?} {eb:?}");
}

/// The water's largest height and its cell-to-cell roughness (the grid's own wiggle, which a sound
/// simulation never has).
fn rough(t: &Tank) -> (f32, f32) {
    let mut big = 0.0f32;
    let mut wig = 0.0f32;
    for y in 30..t.ny - 30 {
        for x in 30..t.nx - 30 {
            let i = y * t.nx + x;
            big = big.max(t.h[i].abs());
            let lap = t.h[i - 1] + t.h[i + 1] - 2.0 * t.h[i];
            wig = wig.max(lap.abs());
        }
    }
    (big, wig)
}

#[test]
fn a_shell_lifted_leaves_calm_water() {
    let mut t = Tank::new(180, 300, std::f32::consts::FRAC_PI_2);
    t.set_down([90.0, 100.0], LAMBDA * 0.5, 0.3, 0.0);
    t.run(20.0, 1200);
    println!("before {:?}", rough(&t));
    t.lift(0);
    for k in 0..12 {
        t.run(1.0, 60);
        println!("{k} {:?}", rough(&t));
    }
    let (big, wig) = rough(&t);
    assert!(big < 4.0 && wig < 0.5, "{big} {wig}");
}

/// The swell's envelope (its height's amplitude, from two steps) over bands of rows: a clean train of
/// crests is the same everywhere, a crossed sea varies. `cargo test --release -p stickchart envelope -- --ignored --nocapture`
fn envelope(t: &mut Tank, label: &str) {
    let h0 = t.h.clone();
    t.run(stickchart::tank::DT, 1);
    let w = std::f32::consts::TAU / stickchart::tank::PERIOD * stickchart::tank::DT;
    let m = stickchart::tank::MARGIN;
    let mut line = format!("{label:>10}:");
    // the open sea: upstream of every shell's shoal (or beside it), off every shoal
    let (sn, cs) = t.angle.sin_cos();
    let mut open = Vec::new();
    let mut lee = Vec::new();
    for y in m..t.ny - m {
        for x in m..t.nx - m {
            let p = [x as f32 + 0.5, y as f32 + 0.5];
            let mut upstream = true;
            let mut off = true;
            for s in &t.shells {
                let d = [p[0] - s.at[0], p[1] - s.at[1]];
                let along = d[0] * cs + d[1] * sn;
                let across = (-d[0] * sn + d[1] * cs).abs();
                if d[0].hypot(d[1]) < s.reach() * 1.1 {
                    off = false;
                }
                if along > -s.reach() && across < s.reach() * 1.2 + along.max(0.0) * 0.8 {
                    upstream = false;
                }
            }
            let i = y * t.nx + x;
            let v = (t.h[i] - h0[i]) / w;
            let a = (t.h[i] * t.h[i] + v * v).sqrt();
            if off && upstream {
                open.push(a);
            } else if off {
                lee.push(a);
            }
        }
    }
    for (name, s) in [("open", &open), ("lee", &lee)] {
        let mean = s.iter().sum::<f32>() / s.len().max(1) as f32;
        let sd = (s.iter().map(|a| (a - mean).powi(2)).sum::<f32>() / s.len().max(1) as f32).sqrt();
        line += &format!("  {name} {mean:.2}±{sd:.2} ({} cells)", s.len());
    }
    println!("{line}");
}

#[test]
#[ignore]
fn envelope_report() {
    let a = std::f32::consts::FRAC_PI_2 + 0.2;
    let mut t = Tank::new(201, 385, a);
    for k in 0..2 {
        t.run(20.0, 1200);
        envelope(&mut t, &format!("bare {}s", (k + 1) * 20));
    }
    let mut t = Tank::new(201, 385, a);
    let m = stickchart::tank::MARGIN as f32;
    t.set_down(
        [m + 0.64 * 157.0, m + 0.25 * 341.0],
        LAMBDA * 0.72,
        0.5,
        0.0,
    );
    t.set_down(
        [m + 0.34 * 157.0, m + 0.66 * 341.0],
        LAMBDA * 0.56,
        2.2,
        0.0,
    );
    let mut u = Tank::new(201, 385, a);
    u.shells = t.shells.clone();
    u.on[1] = false;
    u.settle();
    for k in 0..2 {
        t.run(20.0, 1200);
        envelope(&mut t, &format!("shells {}s", (k + 1) * 20));
        u.run(20.0, 1200);
        envelope(&mut u, &format!("swallow {}s", (k + 1) * 20));
    }
}

/// How much of a ring of waves started in the middle of a bare tank is still there after the edges have had
/// time to take it in (the relaxation zone's absorption). `-- --ignored --nocapture`
#[test]
#[ignore]
fn edges_take_a_ring_in() {
    let a = std::f32::consts::FRAC_PI_2 + 0.2;
    let mut bare = Tank::new(201, 385, a);
    let mut t = Tank::new(201, 385, a);
    let m = [100.5f32, 192.5];
    for y in 0..t.ny {
        for x in 0..t.nx {
            let d = ((x as f32 + 0.5 - m[0]).powi(2) + (y as f32 + 0.5 - m[1]).powi(2)) / 16.0;
            t.h[y * t.nx + x] += 2.0 * (-d).exp();
            t.hp[y * t.nx + x] += 2.0 * (-d).exp();
        }
    }
    for k in 0..12 {
        let step = if k < 6 { 0.25 } else { 5.0 };
        t.run(step, 300);
        bare.run(step, 300);
        let mut s = 0.0f64;
        let mut big = 0.0f32;
        for y in 22..t.ny - 22 {
            for x in 22..t.nx - 22 {
                let i = y * t.nx + x;
                let d = t.h[i] - bare.h[i];
                s += (d * d) as f64;
                big = big.max(d.abs());
            }
        }
        println!(
            "{:>3}s rms {:.4} max {:.3}",
            (k + 1) * 5,
            (s / 53537.0).sqrt(),
            big
        );
    }
}

/// What one shell scatters, against a bare tank: the rms of the difference upstream of its shoal, beside it
/// and in its lee, with each rule on and off. `-- --ignored --nocapture`
#[test]
#[ignore]
fn what_a_shell_scatters() {
    let a = std::f32::consts::FRAC_PI_2 + 0.2;
    let at = [100.5f32, 150.0];
    for (name, on) in [
        ("both", [true, true]),
        ("no shoal", [false, true]),
        ("swallow", [true, false]),
    ] {
        let mut bare = Tank::new(201, 385, a);
        let mut t = Tank::new(201, 385, a);
        t.set_down(at, LAMBDA * 0.65, 0.5, 0.0);
        t.on = on;
        t.settle();
        t.run(25.0, 1500);
        bare.run(25.0, 1500);
        let (sn, cs) = a.sin_cos();
        let reach = t.shells[0].reach();
        let mut acc = [(0.0f64, 0u32); 3];
        for y in 22..t.ny - 22 {
            for x in 22..t.nx - 22 {
                let d = [x as f32 + 0.5 - at[0], y as f32 + 0.5 - at[1]];
                if d[0].hypot(d[1]) < reach * 1.05 {
                    continue;
                }
                let along = d[0] * cs + d[1] * sn;
                let across = (-d[0] * sn + d[1] * cs).abs();
                let k = if along < -reach * 0.5 {
                    0
                } else if across > reach + along * 0.6 {
                    1
                } else {
                    2
                };
                let i = y * t.nx + x;
                let e = t.h[i] - bare.h[i];
                acc[k].0 += (e * e) as f64;
                acc[k].1 += 1;
            }
        }
        let r: Vec<String> = ["upstream", "beside", "lee"]
            .iter()
            .zip(acc)
            .map(|(n, (s, c))| format!("{n} {:.3}", (s / c.max(1) as f64).sqrt()))
            .collect();
        println!("{name:>9}: {}", r.join("  "));
    }
}

/// How long the tank takes to make its depth, walls and calm again with six shells in it, and a step.
/// `-- --ignored --nocapture`
#[test]
#[ignore]
fn rebuild_cost() {
    let mut t = Tank::new(201, 385, std::f32::consts::FRAC_PI_2 + 0.2);
    for k in 0..6 {
        t.set_down(
            [40.0 + 25.0 * k as f32, 60.0 + 50.0 * k as f32],
            LAMBDA * 0.7,
            0.4,
            0.0,
        );
    }
    let n = 50;
    let a = std::time::Instant::now();
    for _ in 0..n {
        t.rebuild();
    }
    let b = std::time::Instant::now();
    t.run(n as f32 * stickchart::tank::DT, n);
    let c = std::time::Instant::now();
    println!(
        "rebuild {:.3} ms, step {:.3} ms",
        (b - a).as_secs_f64() * 1e3 / n as f64,
        (c - b).as_secs_f64() * 1e3 / n as f64
    );
}

/// What a turn or a resize costs on the frame it starts: a fresh tank made and filled with swell.
///     cargo test --release -p stickchart --test tank -- --ignored new_tank_cost --nocapture
#[test]
#[ignore]
fn new_tank_cost() {
    let a = std::f32::consts::FRAC_PI_2 + 0.2;
    let n = 20;
    let t0 = std::time::Instant::now();
    for _ in 0..n {
        let mut t = Tank::new(201, 385, a);
        t.set_down([90.0, 120.0], LAMBDA * 0.7, 0.4, 0.0);
        t.settle();
        std::hint::black_box(&t);
    }
    let t1 = std::time::Instant::now();
    let mut t = Tank::new(201, 385, a);
    t.set_down([90.0, 120.0], LAMBDA * 0.7, 0.4, 0.0);
    let t2 = std::time::Instant::now();
    for _ in 0..n {
        t.settle();
    }
    let t3 = std::time::Instant::now();
    for _ in 0..n {
        t.rebuild();
    }
    let t4 = std::time::Instant::now();
    for _ in 0..n {
        std::hint::black_box(t.turned(a + 0.5));
    }
    let t5 = std::time::Instant::now();
    let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3 / n as f64;
    println!(
        "new and settle {:.3} ms, settle {:.3} ms, rebuild {:.3} ms, turned {:.3} ms",
        ms(t1 - t0),
        ms(t3 - t2),
        ms(t4 - t3),
        ms(t5 - t4)
    );
}
