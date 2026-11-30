//! The shoal and its hunters without the table: prints, each second, where the ball is, how big, how many
//! fish are in it, how aligned they are (polarization) and how much they mill (angular momentum about the
//! ball's centre, Couzin et al. 2002's two measures), and writes a scatter of the fish (PGM) at the end.
//!
//!     cd toys && cargo run --release -p sardines --example sim -- [seconds] [keep|loose] [together|alone|none] [out.pgm]

use sardines::hunters::Hunters;
use sardines::shoal::Shoal;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: f32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(40.0);
    let seed = std::env::var("SARD_SEED")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0x05A4_D1E5);
    let mut shoal = Shoal::new(1200, [0.0, -6.0], seed);
    let mut h = Hunters::new([0.0, -6.0], 0xD01F_1105);
    shoal.keep_close = a.get(2).is_none_or(|s| s != "loose");
    // SARD_RO, SARD_RA (in body lengths), SARD_TURN (rad/s), SARD_ERR (rad a step) try other zones
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
    let z = &mut shoal.zones;
    z.rr = env("SARD_RR").map_or(z.rr, |v| v * sardines::shoal::BL);
    z.ro = env("SARD_RO").map_or(z.ro, |v| v * sardines::shoal::BL);
    z.ra = env("SARD_RA").map_or(z.ra, |v| v * sardines::shoal::BL);
    z.turn = env("SARD_TURN").unwrap_or(z.turn);
    z.err = env("SARD_ERR").unwrap_or(z.err);
    let mut late = (0.0f32, 0.0f32);
    h.together = a.get(3).is_none_or(|s| s != "alone");
    shoal.held_up = h.together;
    h.charges = std::env::var("SARD_CHARGE").map_or(true, |v| v != "0");
    h.diving = std::env::var("SARD_DIVE").map_or(true, |v| v != "0");
    let mut threats = Vec::new();
    let dt = 1.0 / 24.0;
    let mut ball = shoal.ball(None);
    let steps = (secs / dt) as usize;
    for i in 0..steps {
        let calm = std::env::var("SARD_CALM")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        if a.get(3).is_some_and(|s| s == "none") || (i as f32 * dt) < calm {
            threats.clear();
        } else {
            h.threats(&mut threats, ball.0);
        }
        shoal.step(dt, &threats, ball.0);
        if i % 3 == 0 {
            ball = shoal.ball(Some(ball.0));
        }
        if a.get(3).is_none_or(|s| s != "none") {
            h.step(dt, &mut shoal, ball);
        }
        if i % 24 == 0 {
            let (c, r) = ball;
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
            let p = (pol[0].hypot(pol[1])) / n.max(1.0);
            if i as f32 * dt > secs * 0.5 {
                late.0 += (mom / n.max(1.0)).abs();
                late.1 += 1.0;
            }
            println!(
                "t {:5.1}  ball ({:6.2}, {:6.2}) r {:5.2}  in it {:5}  polarization {:.2}  milling {:+.2}  alive {}",
                i as f32 * dt,
                c[0],
                c[1],
                r,
                n,
                p,
                mom / n.max(1.0),
                shoal.fish.iter().filter(|f| f.alive).count()
            );
        }
    }
    println!(
        "mean |milling| over the second half: {:.2}",
        late.0 / late.1.max(1.0)
    );
    if let Some(out) = a.get(4) {
        let (w, hh) = (480usize, 680usize);
        let mut img = vec![255u8; w * hh];
        let s = 20.0;
        for f in shoal.fish.iter().filter(|f| f.alive) {
            let x = (w as f32 / 2.0 + f.p[0] * s) as isize;
            let y = (-f.p[1] * s) as isize;
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < hh {
                img[y as usize * w + x as usize] = 0;
            }
        }
        for d in &h.dolphins {
            for k in -3..=3isize {
                let x = (w as f32 / 2.0 + d.p[0] * s) as isize + k;
                let y = (-d.p[1] * s) as isize;
                if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < hh {
                    img[y as usize * w + x as usize] = 120;
                }
            }
        }
        let mut bytes = format!("P5 {w} {hh} 255\n").into_bytes();
        bytes.extend(img);
        std::fs::write(out, bytes).expect("write");
    }
}
