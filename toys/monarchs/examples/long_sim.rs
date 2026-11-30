//! A long run of the Monarchs' simulation on the CPU, no drawing: every minute it prints how many are in
//! each state and what has gone wrong (a monarch stuck climbing at a trunk's top, off the frame, not a
//! number, or a slot's bookkeeping that disagrees with the boughs').
//!
//! Run: `cargo run --release -p monarchs --example long_sim -- <seconds> [mode]`, from `toys/`.
//! Modes: none (all switches on); `c0`, `c1`, `c2` (that switch off from 60 s to 300 s); `g` (a shake
//! each minute); `t` (each switch off in turn for two minutes, a shake every 50 s).

use monarchs::grove::Grove;
use monarchs::sky::Sky;
use monarchs::swarm::{State, Swarm, World};
use std::collections::BTreeMap;

const N: usize = 10_000;

fn shake(s: &mut Swarm, g: &mut Grove, sky: &mut Sky) {
    sky.shake();
    let mut w = World {
        grove: g,
        sky,
        dt: 0.0,
    };
    s.gust(&mut w);
}

fn report(t: f64, s: &Swarm, g: &Grove, stuck_for: &[f32]) {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for m in &s.m {
        *by.entry(format!("{:?}", m.state)).or_default() += 1;
    }
    let nan =
        s.m.iter()
            .filter(|m| !m.p[0].is_finite() || !m.p[1].is_finite())
            .count();
    let bits: u32 = g
        .boughs
        .iter()
        .map(|b| b.taken.iter().map(|t| t.count_ones()).sum::<u32>())
        .sum();
    let slots = s.m.iter().filter(|m| m.slot.is_some()).count();
    let top =
        s.m.iter()
            .filter(|m| m.state == State::Climb && m.p[1] <= 4.01)
            .count();
    // climbing for over two minutes on end
    let long = stuck_for.iter().filter(|&&c| c > 120.0).count();
    let off =
        s.m.iter()
            .filter(|m| m.p[0] < -100.0 || m.p[0] > 490.0 || m.p[1] < -100.0 || m.p[1] > 950.0)
            .count();
    println!(
        "t={t:.0} {by:?} nan={nan} bits={bits} slots={slots} climb_at_top={top} climbing_2min={long} off={off}"
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(600.0);
    let mode = a.get(2).cloned().unwrap_or_default();
    let mut g = Grove::new(0x00A1_B1E5);
    let mut sky = Sky::new();
    let mut s = Swarm::new(&mut g, N, 0x5EED_0B5E);
    while s.m.len() < N {
        let n = 1500.min(N - s.m.len());
        s.seed(&mut g, &sky, n);
    }
    let dt = 1.0f32 / 60.0;
    let (mut t, mut k) = (0.0f64, 0u64);
    let mut climbing = vec![0.0f32; N];
    while t < secs {
        t += dt as f64;
        k += 1;
        sky.step(t, dt);
        if let Some(i) = mode.strip_prefix('c').and_then(|i| i.parse().ok()) {
            s.set(i, !(t > 60.0 && t < 300.0));
        }
        if mode == "g" && k % 3600 == 0 {
            shake(&mut s, &mut g, &mut sky);
        }
        if mode == "t" {
            let phase = (t / 120.0) as u64 % 4;
            s.set(1, phase != 1);
            s.set(0, phase != 2);
            s.set(2, phase != 3);
            if k % 3000 == 0 {
                shake(&mut s, &mut g, &mut sky);
            }
        }
        let mut w = World {
            grove: &mut g,
            sky: &sky,
            dt,
        };
        s.step(&mut w);
        g.settle_load(dt);
        for (c, m) in climbing.iter_mut().zip(&s.m) {
            *c = if m.state == State::Climb {
                *c + dt
            } else {
                0.0
            };
        }
        if k % 3600 == 0 {
            report(t, &s, &g, &climbing);
        }
    }
}
