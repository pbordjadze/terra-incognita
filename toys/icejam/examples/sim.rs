//! The spring run headless, to tune the ice and the water: each second the phase, the water's level, how
//! held the jam is, the floes afloat and the most loaded floe's load. `player` taps the most loaded floe
//! once the jam has held for `wait` seconds (a reader who reads the force chain), `wrong` a pan
//! aground on the shallows, `none` never.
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
    // TAPS="1.5:wrong,5:player" taps at those seconds of the run, as a plan does
    let taps: Vec<(f32, String)> = std::env::var("TAPS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|t| t.split_once(':'))
        .filter_map(|(a, b)| a.parse().ok().map(|a| (a, b.to_string())))
        .collect();
    for k in 0..steps {
        let now = k as f32 * dt;
        for (at, who) in &taps {
            if (now - at).abs() < dt * 0.5 {
                play(&mut go, who);
            }
        }
        go.step(dt);
        let held = go.ice.held(&go.river);
        if held > 0.5 && matches!(go.phase, Phase::Drift) {
            wait += dt;
        } else {
            wait = 0.0;
        }
        if wait > 5.0 && who != "none" && taps.is_empty() && go.charges > 0 && go.throws.is_empty()
        {
            play(&mut go, &who);
            wait = 0.0;
        }
        for e in go.events.drain(..) {
            println!("  {:.1}s {:?}", go.t, e);
        }
        snaps(&go, k as f32 * dt, dt);
        if k % 60 == 0 {
            let most = go.ice.floes.iter().map(|f| f.load).fold(0.0, f32::max);
            println!("{:5.0} {:?} level {:.2} held {:.2} afloat {} to come {} most {:.1} saved {} flooded {}",
                k as f32 * dt, go.phase, go.level, held, go.ice.afloat(), go.ice.more_to_come(), most, go.saved, go.flooded);
        }
    }
}

/// The river and the ice from above, as a picture (banks grey, islands brown, floes white to red by load).
/// Taps as a player would ("player": the floe the lines meet in, as the "key" anchor finds it) or a wrong
/// one ("wrong": a pan aground on the shallows).
fn play(go: &mut Go, who: &str) {
    let pick = if who == "player" {
        go.keystone().map(|i| &go.ice.floes[i])
    } else {
        go.ice.floes.iter().find(|f| f.grounded)
    };
    if let Some(f) = pick.copied() {
        println!(
            "  {:.1}s tap floe at {:.2},{:.2} r {:.3} load {:.1}",
            go.t, f.p[0], f.p[1], f.r, f.load
        );
        go.tap(f.p);
    }
}

/// Writes the pictures SNAP asks for at time `now`.
fn snaps(go: &Go, now: f32, dt: f32) {
    let Ok(at) = std::env::var("SNAP") else {
        return;
    };
    for (n, t) in at.split(',').enumerate() {
        if t.parse::<f32>().is_ok_and(|t| (now - t).abs() < dt * 0.5) {
            snap(go, &format!("/tmp/icejam-snap-{n}.ppm"));
        }
    }
}

fn snap(go: &Go, path: &str) {
    let (w, h) = (300usize, 651usize);
    let k = w as f32 / go.river.size[0];
    let mut px = vec![[40u8, 40, 40]; w * h];
    land(go, k, w, &mut px);
    for f in &go.ice.floes {
        disc(
            &mut px,
            w,
            h,
            [f.p[0] * k, f.p[1] * k],
            f.r * k,
            [255, 255, 255],
        );
    }
    for c in go.ice.contacts.iter().filter(|c| c.force >= 3.0) {
        let a = go.ice.floes[c.a].p;
        let b = c.b.map_or(c.at, |b| go.ice.floes[b].p);
        let wdt = (c.force / 15.0).clamp(0.5, 3.0);
        for s in 0..=40 {
            let t = s as f32 / 40.0;
            let at = [
                (a[0] + (b[0] - a[0]) * t) * k,
                (a[1] + (b[1] - a[1]) * t) * k,
            ];
            disc(&mut px, w, h, at, wdt, [220, 0, 0]);
        }
    }
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    for p in px {
        out.extend_from_slice(&p);
    }
    std::fs::write(path, out).ok();
}

/// The channel blue, the bank grey, the terrace brown.
fn land(go: &Go, k: f32, w: usize, px: &mut [[u8; 3]]) {
    for (i, c) in px.iter_mut().enumerate() {
        let p = [(i % w) as f32 / k, (i / w) as f32 / k];
        *c = if go.river.in_channel(p) {
            [40, 60, 110]
        } else if p[0] < go.river.left_at(p[1]) && p[0] > go.river.crest_at(p[1]) {
            [90, 90, 80]
        } else {
            [120, 110, 80]
        };
    }
}

/// A filled disc of colour `c`, clipped to the picture.
fn disc(px: &mut [[u8; 3]], w: usize, h: usize, at: [f32; 2], r: f32, c: [u8; 3]) {
    let r = r.max(0.5);
    for y in (at[1] - r) as i32..=(at[1] + r) as i32 {
        for x in (at[0] - r) as i32..=(at[0] + r) as i32 {
            let inside = (x as f32 - at[0]).powi(2) + (y as f32 - at[1]).powi(2) <= r * r;
            if inside && x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                px[y as usize * w + x as usize] = c;
            }
        }
    }
}
