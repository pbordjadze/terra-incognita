//! The spring run headless, to tune the ice and the water: each second the phase, the water's level, how
//! held the jam is, the floes afloat and the most loaded floe's load. `player` taps the most loaded floe
//! once the jam has held for `wait` seconds (a reader who reads the force chain), `wrong` the least
//! loaded still floe behind it, `none` never.
//!
//!     cd toys && cargo run --release -p icejam --example sim -- [seconds] [player|wrong|none] [go] [seed]
use icejam::go::{Go, Phase};

fn bench(go: &mut Go) {
    use std::time::Instant;
    let t0 = Instant::now();
    for _ in 0..120 {
        go.step(1.0 / 60.0);
    }
    let step = t0.elapsed().as_secs_f64() * 1000.0 / 120.0;
    let mut stand = icejam::stand::Stand::new(3.0);
    let mut scratch = icejam::scene::Scratch::default();
    let v = icejam::scene::View {
        u: 1179.0,
        ppp: 3.0,
    };
    let t1 = Instant::now();
    for k in 0..20 {
        icejam::scene::lay(&mut stand, go, v, k as f32 * 0.1, &mut scratch);
    }
    let lay = t1.elapsed().as_secs_f64() * 1000.0 / 20.0;
    println!(
        "bench: {} floes, {} contacts: step {step:.2} ms, lay {lay:.2} ms ({} verts)",
        go.ice.floes.len(),
        go.ice.contacts.len(),
        stand.verts.len()
    );
}

fn main() {
    if std::env::var("BENCH").is_ok() {
        let mut go = Go::new([1.0, 2.17], 1);
        for _ in 0..(60 * 40) {
            go.step(1.0 / 60.0);
        }
        bench(&mut go);
        return;
    }
    let a: Vec<String> = std::env::args().collect();
    let secs: f32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(120.0);
    let who = a.get(2).cloned().unwrap_or_else(|| "none".into());
    let number: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let seed: u32 = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut go = Go::new([1.0, 2.17], seed);
    if number > 0 {
        go.saved = number;
        go.next_spring();
    }
    for y in [0.0f32, 0.3, 0.6, 0.9, 1.1, 1.3, 1.5, 1.8, 2.1] {
        println!(
            "row {y:.1}: {:.3} .. {:.3}",
            go.river.left_at(y),
            go.river.right_at(y)
        );
    }
    let dt = 1.0 / 60.0;
    let mut wait = 0.0;
    let steps = (secs / dt) as usize;
    for k in 0..steps {
        go.step(dt);
        let held = go.ice.held(&go.river);
        if held > 0.5 && matches!(go.phase, Phase::Drift) {
            wait += dt;
        } else {
            wait = 0.0;
        }
        if wait > 6.0 && who != "none" && go.charges > 0 && go.throws.is_empty() {
            let pick = if who == "player" {
                let (n, xi) = (go.river.narrows, go.river.islands[0].c[0]);
                go.ice
                    .floes
                    .iter()
                    .filter(|f| !f.stranded && (f.p[1] - n).abs() < 0.1 && f.p[0] < xi)
                    .max_by(|a, b| a.load.total_cmp(&b.load))
            } else {
                go.ice
                    .floes
                    .iter()
                    .filter(|f| !f.stranded && f.still > 1.0 && f.p[1] < go.river.narrows - 0.25)
                    .min_by(|a, b| a.load.total_cmp(&b.load))
            };
            if let Some(f) = pick.copied() {
                println!(
                    "  {:.1}s tap floe at {:.2},{:.2} r {:.3} load {:.1}",
                    go.t, f.p[0], f.p[1], f.r, f.load
                );
                go.tap(f.p);
            }
            wait = 0.0;
        }
        for e in go.events.drain(..) {
            println!("  {:.1}s {:?}", go.t, e);
        }
        if let Ok(at) = std::env::var("SNAP") {
            for (n, t) in at.split(',').enumerate() {
                if let Ok(t) = t.parse::<f32>() {
                    if ((k as f32) * dt - t).abs() < dt * 0.5 {
                        snap(&go, &format!("/tmp/icejam-snap-{n}.ppm"));
                    }
                }
            }
        }
        if k % 60 == 0 {
            let most = go.ice.floes.iter().map(|f| f.load).fold(0.0, f32::max);
            println!("{:5.0} {:?} level {:.2} held {:.2} afloat {} to come {} most {:.1} saved {} flooded {}",
                k as f32 * dt, go.phase, go.level, held, go.ice.afloat(), go.ice.to_come, most, go.saved, go.flooded);
        }
    }
}

/// The river and the ice from above, as a picture (banks grey, islands brown, floes white to red by load).
fn snap(go: &Go, path: &str) {
    let (w, h) = (300usize, 651usize);
    let k = w as f32 / go.river.size[0];
    let mut px = vec![[40u8, 40, 40]; w * h];
    for y in 0..h {
        for x in 0..w {
            let p = [x as f32 / k, y as f32 / k];
            if go.river.in_channel(p) {
                px[y * w + x] = [40, 60, 110];
            } else if p[0] < go.river.left_at(p[1]) && p[0] > go.river.crest_at(p[1]) {
                px[y * w + x] = [90, 90, 80];
            } else {
                px[y * w + x] = [120, 110, 80];
            }
        }
    }
    for f in &go.ice.floes {
        let l = 0.0f32 * f.load;
        let c = [255, (255.0 * (1.0 - l)) as u8, (255.0 * (1.0 - l)) as u8];
        let (cx, cy, r) = (f.p[0] * k, f.p[1] * k, f.r * k);
        for y in (cy - r) as i32..=(cy + r) as i32 {
            for x in (cx - r) as i32..=(cx + r) as i32 {
                if x >= 0
                    && y >= 0
                    && (x as usize) < w
                    && (y as usize) < h
                    && ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)) < r * r
                {
                    px[y as usize * w + x as usize] = c;
                }
            }
        }
    }
    for c in &go.ice.contacts {
        if c.force < 3.0 {
            continue;
        }
        let a = go.ice.floes[c.a].p;
        let b = match c.b {
            Some(b) => go.ice.floes[b].p,
            None => c.at,
        };
        let n = 40;
        let wdt = (c.force / 15.0).clamp(0.5, 3.0);
        for s in 0..=n {
            let t = s as f32 / n as f32;
            let (x, y) = (
                (a[0] + (b[0] - a[0]) * t) * k,
                (a[1] + (b[1] - a[1]) * t) * k,
            );
            for dy in -(wdt as i32)..=(wdt as i32) {
                for dx in -(wdt as i32)..=(wdt as i32) {
                    let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                    if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h {
                        px[yy as usize * w + xx as usize] = [220, 0, 0];
                    }
                }
            }
        }
    }
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    for p in px {
        out.extend_from_slice(&p);
    }
    std::fs::write(path, out).ok();
}
