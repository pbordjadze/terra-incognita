//! The dam's face from downstream, as real twigs and clay laid on the paper: bare sticks let the light
//! through between them, mud stops it, and an open gap is a hole the lamp shines through. In front of it
//! the water that gets out: a jet from a gap, threads from bare sticks, a sheet over a low crest, all of it
//! falling to the stream; a gap under the stream below only boils its surface, without a sound.

use crate::go::Go;
use crate::rng::Rng;
use crate::sim::{Cell, COL_W, ROWS, ROW_H};
use crate::table::{twig, Table};

/// The face: earth where the valley's sides are, sticks, mud, and the crest's sticks poking up.
pub fn face(t: &mut Table, go: &Go) {
    let s = &go.stream;
    let m = t.v.m(0.0) as f32;
    for c in 0..s.cols {
        let x0 = s.x0 + c as f64 * COL_W;
        let crest = s.crest_row(c);
        for r in 0..ROWS {
            let y0 = r as f64 * ROW_H;
            let a = t.at(x0, y0, 0.0);
            let b = t.at(x0 + COL_W, y0 + ROW_H, 0.0);
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let (w, h) = (b[0] - a[0], a[1] - b[1]);
            let seed = go.seed ^ ((c as u64) << 8 | r as u64);
            match s.cells[c][r] {
                // the bank's earth is laid as one piece (`earth`)
                Cell::Bank => {}
                Cell::Sticks => sticks(t, mid, w, h, m, seed, 3),
                Cell::Mud => {
                    mud(t, mid, w, h, seed);
                    sticks(t, mid, w, h, m, seed, 2);
                }
                Cell::Open if r < crest => {
                    // a gap inside the stack: only the ends of the sticks round it reach in
                    let mut g = Rng::new(seed);
                    for k in 0..2 {
                        let side = if k == 0 { -1.0 } else { 1.0 };
                        let p = [
                            mid[0] + side * w * 0.42,
                            mid[1] + (g.signed() as f32) * h * 0.3,
                        ];
                        let q = [p[0] - side * w * 0.22, p[1] + (g.signed() as f32) * h * 0.2];
                        twig(t, p, q, m * 0.02, 0.5, seed + k);
                    }
                }
                Cell::Open => {}
            }
        }
        // the crest's sticks, poking up out of the top
        if crest > 0 && crest <= ROWS && s.cells[c][crest - 1] != Cell::Bank {
            let mut g = Rng::new(go.seed ^ 0xC2E5 ^ c as u64);
            let top = t.at(x0 + COL_W * 0.5, crest as f64 * ROW_H, 0.0);
            for k in 0..2 {
                let foot = [top[0] + (g.signed() as f32) * m * 0.15, top[1] + m * 0.03];
                let tip = [
                    foot[0] + (g.signed() as f32) * m * 0.2,
                    foot[1] - m * (0.12 + 0.12 * g.unit() as f32),
                ];
                twig(
                    t,
                    foot,
                    tip,
                    m * 0.018,
                    0.6,
                    go.seed + 1000 + c as u64 * 3 + k,
                );
            }
            // the crest's top, a little from above: a stick laid along it, each at its own slant
            let y = crest as f64 * ROW_H;
            let l = t.at(
                x0 - 0.12 * g.unit(),
                y + 0.04 * g.signed(),
                0.06 + 0.1 * g.unit(),
            );
            let r = t.at(
                x0 + COL_W + 0.12 * g.unit(),
                y + 0.04 * g.signed(),
                0.06 + 0.1 * g.unit(),
            );
            twig(t, l, r, m * 0.02, 0.6, go.seed + 2000 + c as u64);
        }
    }
}

/// The valley's earth under the dam's ends: a smooth cross-section of the bed, laid in dark tissue.
pub fn earth(t: &mut Table, go: &Go) {
    let s = &go.stream;
    let half = s.cols as f64 * COL_W * 0.5 + 0.2;
    let n = 120;
    let step = 2.0 * half / n as f64;
    for i in 0..n {
        let x = -half + (i as f64 + 0.5) * step;
        let bed = s.bed_at(x);
        if bed < 0.02 {
            continue;
        }
        let a = t.at(x, bed, 0.0);
        let b = t.at(x, 0.0, 0.0);
        let w = (t.v.m(0.0) * step) as f32;
        // beyond the dam's ends the earth thins into the banks' tissue
        let fade = (1.0 - (x.abs() - half + 0.4) / 0.4).clamp(0.0, 1.0) as f32;
        t.fill(a, b, w, 1.8, 0.72 * fade);
    }
}

/// Bare sticks across a cell, `n` of them, criss-cross, each reaching a little past the cell.
fn sticks(t: &mut Table, mid: [f32; 2], w: f32, h: f32, m: f32, seed: u64, n: u64) {
    let mut g = Rng::new(seed);
    for k in 0..n {
        let ang = (g.signed() * 0.45) as f32 + if k % 2 == 0 { 0.0 } else { 0.15 };
        let len = w * (0.7 + 0.4 * g.unit() as f32);
        let c = [
            mid[0] + (g.signed() as f32) * w * 0.15,
            mid[1] + ((k as f32 + 0.5) / n as f32 - 0.5) * h * 0.9,
        ];
        let d = [ang.cos() * len, ang.sin() * len];
        let nd = t.nudge(0.25);
        twig(
            t,
            [c[0] - d[0] + nd[0], c[1] - d[1] + nd[1]],
            [c[0] + d[0] + nd[0], c[1] + d[1] + nd[1]],
            m * (0.012 + 0.008 * g.unit() as f32),
            0.5,
            seed.wrapping_mul(7) + k,
        );
    }
}

/// Mud packed between the sticks: clay pressed on with the fingers, thick in the middle, thin at its
/// edges so some light comes through there.
fn mud(t: &mut Table, mid: [f32; 2], w: f32, h: f32, seed: u64) {
    let mut g = Rng::new(seed ^ 0x3D);
    // clay pressed on by the handful: lumps reaching into the next cells, so packed cells run together
    // into one mass, ragged only where it meets bare sticks or a gap
    for _ in 0..4 {
        let c = [
            mid[0] + (g.signed() as f32) * w * 0.3,
            mid[1] + (g.signed() as f32) * h * 0.25,
        ];
        let r = w * (0.3 + 0.08 * g.unit() as f32);
        t.shade(
            [c[0] - w * 0.12, c[1]],
            [c[0] + w * 0.12, c[1]],
            r.min(h * 0.62),
            0.6,
            0.82,
        );
    }
}

/// The water getting out, each leak by its kind and how much it takes, and where it lands.
pub fn leaks(t: &mut Table, go: &Go, clock: f64) {
    let s = &go.stream;
    let m = t.v.m(0.0) as f32;
    for c in 0..s.cols {
        let crest = s.crest_row(c);
        for r in 0..ROWS {
            let leak = s.leaks[c][r];
            if leak.q < 2e-5 {
                continue;
            }
            let x = s.x_mid(c);
            let y0 = r as f64 * ROW_H;
            let wet = 0.5 * (y0 + ((r + 1) as f64 * ROW_H).min(s.level));
            let seed = (c * ROWS + r) as f64;
            match s.cells[c][r] {
                Cell::Open if r >= crest => sheet(t, go, x, y0, leak.q, clock, seed),
                Cell::Open if leak.fall < 0.03 => boil(t, x, s.tail, leak.q, clock, seed),
                Cell::Open => jet(t, go, x, wet, leak.q, clock, seed, m),
                _ => threads(t, go, x, y0, leak.q, clock, seed),
            }
        }
    }
}

/// A jet from a gap: thrown out and falling to the stream, a rod of water bending the light into its core.
#[allow(clippy::too_many_arguments)] // the leak's place, its flow and the clock: each is needed and they're plain numbers
fn jet(t: &mut Table, go: &Go, x: f64, y: f64, q: f64, clock: f64, seed: f64, m: f32) {
    let tail = go.stream.tail;
    let head = (go.stream.level - y).max(0.01);
    let v = (2.0 * 9.81 * head).sqrt() * 0.32;
    let r = m * (0.01 + 0.28 * q.sqrt() as f32);
    let fall_t = ((2.0 * (y - tail).max(0.0)) / 9.81).sqrt().max(0.05);
    let at = |u: f64| {
        let tt = fall_t * u;
        [x, y - 0.5 * 9.81 * tt * tt, -v * tt]
    };
    let segs = 6;
    let mut prev = at(0.0);
    for k in 1..=segs {
        let p = at(k as f64 / segs as f64);
        let a = t.at(prev[0], prev[1], prev[2]);
        let b = t.at(p[0], p[1], p[2]);
        t.shade(a, b, r * 1.25, 0.8, 0.32);
        t.glow(a, b, r * 0.5, 0.8, 0.85);
        prev = p;
    }
    // drops running down it
    for k in 0..3 {
        let u = (clock * 2.2 + seed * 0.37 + k as f64 / 3.0).fract();
        let p = at(u);
        let a = t.at(p[0], p[1], p[2]);
        t.glow(a, a, r * 0.9, 0.8, 0.6);
    }
    splash(t, at(1.0), q, clock, seed);
}

/// Threads of water from bare sticks, down the face.
fn threads(t: &mut Table, go: &Go, x: f64, y0: f64, q: f64, clock: f64, seed: f64) {
    let tail = go.stream.tail;
    let k = (q * 900.0).clamp(0.15, 0.8) as f32;
    for i in 0..2 {
        let dx = (i as f64 - 0.5) * 0.12 + 0.04 * (seed * 1.3).sin();
        let a = t.at(x + dx, y0 + 0.02, -0.02);
        let b = t.at(x + dx * 1.2, tail, -0.06);
        t.glow(a, b, 0.7 * t.ppp, 0.6, k);
        let u = (clock * 1.6 + seed * 0.21 + i as f64 * 0.5).fract() as f32;
        let d = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        t.glow(d, d, 1.4 * t.ppp, 0.6, k);
    }
}

/// A sheet over the crest: the column's whole width of water falling to the stream.
fn sheet(t: &mut Table, go: &Go, x: f64, y0: f64, q: f64, clock: f64, seed: f64) {
    let tail = go.stream.tail;
    let strands = 5;
    let k = (0.35 + q * 30.0).min(1.0) as f32;
    let throw = (q * 8.0).min(0.35);
    for i in 0..strands {
        let dx = ((i as f64 + 0.5) / strands as f64 - 0.5) * COL_W * 0.9;
        let a = t.at(x + dx, y0 + 0.02, 0.05);
        let mid = t.at(x + dx, (y0 + tail) * 0.5, -throw * 0.8);
        let b = t.at(x + dx * 1.1, tail, -throw);
        let r = (1.0 + 2.5 * k) * t.ppp;
        t.shade(a, mid, r * 1.4, 0.8, 0.25);
        t.glow(a, mid, r * 0.6, 0.8, 0.7 * k);
        t.glow(mid, b, r * 0.6, 0.8, 0.7 * k);
        let u = (clock * 2.5 + seed + i as f64 * 0.31).fract() as f32;
        let d = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
        t.glow(d, d, r, 0.8, 0.8 * k);
    }
    splash(t, [x, tail, -throw], q * 2.0, clock, seed);
}

/// A gap under the stream below: its water comes up as a boil, rings on the surface, and no sound.
fn boil(t: &mut Table, x: f64, tail: f64, q: f64, clock: f64, seed: f64) {
    let k = (q * 120.0).clamp(0.25, 1.0);
    for i in 0..3 {
        let u = (clock * 0.7 + seed * 0.13 + i as f64 / 3.0).fract();
        crate::water::ring(t, x, tail, -0.32, 0.05 + 0.3 * u, k * (1.0 - u));
    }
    let c = t.at(x, tail, -0.32);
    t.glow(c, c, 4.0 * t.ppp, 1.0, 0.25 * k as f32);
}

/// White water where a fall lands: drops thrown up, new each drawing.
fn splash(t: &mut Table, at: [f64; 3], q: f64, clock: f64, seed: f64) {
    let mut g = Rng::new((clock * 12.0) as u64 ^ (seed as u64).wrapping_mul(131));
    let n = (3.0 + q * 500.0).min(9.0) as usize;
    let c = t.at(at[0], at[1], at[2]);
    let m = t.v.m(at[2]) as f32;
    for _ in 0..n {
        let d = [
            c[0] + (g.signed() as f32) * m * 0.12,
            c[1] - (g.unit() as f32) * m * 0.1,
        ];
        t.glow(d, d, (0.8 + g.unit() as f32) * t.ppp, 0.8, 0.7);
    }
    t.glow(c, c, m * 0.06, 1.0, 0.25);
}
