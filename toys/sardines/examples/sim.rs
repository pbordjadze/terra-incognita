//! The shoal and its hunters without the table: prints, each second, where the ball is, how big, how many
//! fish are in it, how aligned they are (polarization) and how much they mill (angular momentum about the
//! ball's centre, Couzin et al. 2002's two measures) and the share of strays (fish outside the dolphins' ring),
//! and writes a scatter of the fish (PGM) at the end. SARD_N sets how many fish (the toy's by default);
//! SARD_QUIET ends the run as the toy's run-ahead ends, its last 8 s quiet (to choose the toy's seed).
//!
//!     cd toys && cargo run --release -p sardines --example sim -- [seconds] [keep|loose] [together|alone|none] [out.pgm]

use sardines::hunters::{Hunters, BALL_R};
use sardines::shoal::Shoal;

fn env(k: &str) -> Option<f32> {
    std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok())
}

/// The shoal and the hunters as the arguments and the environment set them.
fn setup(a: &[String]) -> (Shoal, Hunters) {
    let seed = std::env::var("SARD_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(sardines::SEED);
    let n = std::env::var("SARD_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(sardines::FISH);
    let at = [0.0, sardines::shoal::HELD];
    let mut shoal = Shoal::new(n, at, seed);
    let mut h = Hunters::new(at, 0xD01F_1105);
    shoal.keep_close = a.get(2).is_none_or(|s| s != "loose");
    // SARD_RR, SARD_RO, SARD_RA (in body lengths), SARD_TURN (rad/s), SARD_ERR (rad a step) try other zones
    let z = &mut shoal.zones;
    z.rr = env("SARD_RR").map_or(z.rr, |v| v * sardines::shoal::BL);
    z.ro = env("SARD_RO").map_or(z.ro, |v| v * sardines::shoal::BL);
    z.ra = env("SARD_RA").map_or(z.ra, |v| v * sardines::shoal::BL);
    z.turn = env("SARD_TURN").unwrap_or(z.turn);
    z.err = env("SARD_ERR").unwrap_or(z.err);
    h.together = a.get(3).is_none_or(|s| s != "alone");
    shoal.held_up = h.together;
    h.charges = std::env::var("SARD_CHARGE").map_or(true, |v| v != "0");
    h.diving = std::env::var("SARD_DIVE").map_or(true, |v| v != "0");
    (shoal, h)
}

/// This moment's measures: fish in the ball, polarization, milling, and the share of strays.
fn measure(shoal: &Shoal, h: &Hunters, (c, r): ([f32; 2], f32)) -> (f32, f32, f32, f32) {
    let (mut n, mut pol, mut mom) = (0.0f32, [0.0f32; 2], 0.0f32);
    for f in shoal.fish.iter().filter(|f| f.alive) {
        let q = [f.p[0] - c[0], f.p[1] - c[1]];
        let d = (q[0] * q[0] + q[1] * q[1]).sqrt();
        if d < r * 1.5 {
            n += 1.0;
            pol[0] += f.d[0];
            pol[1] += f.d[1];
            mom += (q[0] * f.d[1] - q[1] * f.d[0]) / d.max(0.01);
        }
    }
    let alive = shoal.fish.iter().filter(|f| f.alive);
    let out = alive
        .clone()
        .filter(|f| (f.p[0] - h.hold[0]).hypot(f.p[1] - h.hold[1]) > 1.2 * BALL_R)
        .count() as f32
        / alive.count().max(1) as f32;
    (n, pol[0].hypot(pol[1]) / n.max(1.0), mom / n.max(1.0), out)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: f32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(40.0);
    let (mut shoal, mut h) = setup(&a);
    let none = a.get(3).is_some_and(|s| s == "none");
    let quiet = std::env::var("SARD_QUIET").is_ok();
    let calm = env("SARD_CALM").unwrap_or(0.0);
    // the second half's summed |milling|, its count, its summed strays, and the last milling
    let mut late = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut threats = Vec::new();
    let dt = 1.0 / 24.0;
    let mut ball = shoal.ball(None);
    for i in 0..(secs / dt) as usize {
        let t = i as f32 * dt;
        if none || t < calm {
            threats.clear();
        } else {
            h.threats(&mut threats, ball.0);
        }
        // SARD_QUIET: the toy's run-ahead, its last 8 s without a dive or a charge (lib.rs, warm)
        if quiet && t > secs - 8.0 {
            h.next_dive = h.next_dive.max(2.5);
            h.next_charge = h.next_charge.max(8.0);
        }
        shoal.pen = h.pen().filter(|_| shoal.keep_close);
        shoal.step(dt, &threats, ball.0);
        if i % 3 == 0 {
            ball = shoal.ball(Some(ball.0));
        }
        if !none {
            h.step(dt, &mut shoal, ball);
        }
        if i % 24 == 0 {
            let (n, p, m, out) = measure(&shoal, &h, ball);
            late.3 = m;
            if t > secs * 0.5 {
                late.0 += m.abs();
                late.1 += 1.0;
                late.2 += out;
            }
            let (c, r) = ball;
            println!(
                "t {t:5.1}  ball ({:6.2}, {:6.2}) r {r:5.2}  in it {n:5}  polarization {p:.2}  milling {m:+.2}  strays {out:.2}  alive {}",
                c[0],
                c[1],
                shoal.fish.iter().filter(|f| f.alive).count()
            );
        }
    }
    println!("at the end: milling {:+.2}", late.3);
    println!(
        "second half: mean |milling| {:.2}, strays {:.2}",
        late.0 / late.1.max(1.0),
        late.2 / late.1.max(1.0)
    );
    if let Some(out) = a.get(4) {
        scatter(&shoal, &h, out);
    }
}

/// The fish (black) and the dolphins (grey dashes), 20 px a metre, as a PGM.
fn scatter(shoal: &Shoal, h: &Hunters, out: &str) {
    let (w, hh) = (480usize, 680usize);
    let mut img = vec![255u8; w * hh];
    let mut dot = |x: isize, y: isize, v: u8| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < hh {
            img[y as usize * w + x as usize] = v;
        }
    };
    let s = 20.0;
    for f in shoal.fish.iter().filter(|f| f.alive) {
        dot(
            (w as f32 / 2.0 + f.p[0] * s) as isize,
            (-f.p[1] * s) as isize,
            0,
        );
    }
    for d in &h.dolphins {
        for k in -3..=3isize {
            dot(
                (w as f32 / 2.0 + d.p[0] * s) as isize + k,
                (-d.p[1] * s) as isize,
                120,
            );
        }
    }
    let mut bytes = format!("P5 {w} {hh} 255\n").into_bytes();
    bytes.extend(img);
    std::fs::write(out, bytes).expect("write");
}
