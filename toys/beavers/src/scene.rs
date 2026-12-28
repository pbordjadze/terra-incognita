//! The still things on the table: the alders across the pond with their leaves (real leaves laid on the
//! paper, as a photogram is made), the valley's banks in torn tissue, the sedge in the foreground, the
//! lodge in the pond and the winters' stumps on the near banks.

use crate::beaver::LODGE_Z;
use crate::go::Go;
use crate::rng::Rng;
use crate::table::{blade, stump, twig, Table};

/// The far woods: black alders of the Biebrza's carr, real twigs and leaves laid high over the paper, so
/// their shadows are soft; the nearer trunks darker than the far ones behind.
pub fn woods(t: &mut Table, far: f64, clock: f64, season: f64) {
    let ground = t.at(0.0, 0.0, far + 0.8)[1];
    let w = t.v.w as f32;
    let m = (ground / 5.0).max(1.0);
    let mut g = Rng::new(41);
    for (row, (trees, lift, dark)) in [(8, 14.0f32, 0.2f32), (5, 8.0, 0.5)]
        .into_iter()
        .enumerate()
    {
        for k in 0..trees {
            let x = w * ((k as f32 + 0.3 + 0.4 * g.unit() as f32) / trees as f32);
            let foot = [x, ground + m * (0.05 + 0.08 * row as f32)];
            let tall = foot[1] * (0.7 + 0.4 * g.unit() as f32);
            alder(t, foot, tall, lift, dark, season, &mut g);
        }
    }
    // leaves falling now, more as the autumn goes on: each drifts down on its own path and starts again
    for k in 0..(2.0 + 7.0 * season.sin().abs().min(1.0)) as usize {
        let period = 9.0 + 2.0 * k as f64;
        let u = ((clock / period) + k as f64 * 0.37).fract();
        let x = w * (0.1 + 0.37 * k as f32).fract() + (u * 9.0 + k as f64).sin() as f32 * m * 0.6;
        let y = ground * 1.15 * u as f32;
        leaf(t, [x, y], m * 0.05, (u * 6.0) as f32, 6.0, 0.75);
    }
}

/// One alder: a trunk forking into limbs, twigs off them, round leaves along the twigs.
fn alder(t: &mut Table, foot: [f32; 2], tall: f32, lift: f32, dark: f32, season: f64, g: &mut Rng) {
    let lean = (g.signed() as f32) * 0.08;
    let top = [foot[0] + lean * tall, foot[1] - tall];
    let nd = t.nudge(0.5);
    let girth = tall * 0.022;
    t.shade(
        [foot[0] + nd[0], foot[1]],
        [top[0] + nd[0], top[1] + tall * 0.25],
        girth,
        lift,
        dark,
    );
    for b in 0..7 {
        let u = 0.3 + 0.1 * b as f32;
        let at = [
            foot[0] + (top[0] - foot[0]) * u,
            foot[1] + (top[1] - foot[1]) * u,
        ];
        let s = if b % 2 == 0 { 1.0 } else { -1.0 };
        let reach = tall * (0.18 + 0.12 * g.unit() as f32) * (1.25 - u);
        let tip = [
            at[0] + s * reach,
            at[1] - reach * (0.5 + 0.4 * g.unit() as f32),
        ];
        t.shade(at, tip, girth * 0.35, lift, dark);
        for l in 0..9 {
            let v = 0.3 + 0.7 * (l as f32 + 0.5) / 9.0;
            let c = [
                at[0] + (tip[0] - at[0]) * v + (g.signed() as f32) * reach * 0.18,
                at[1] + (tip[1] - at[1]) * v + (g.signed() as f32) * reach * 0.18,
            ];
            let turn = g.unit() as f32 * 6.0;
            // the leaves come down as the autumn goes on: each its own day to fall
            if g.unit() > season * 0.92 {
                leaf(t, c, tall * 0.011, turn, lift * 0.6, dark * 0.8);
            }
        }
    }
}

/// An alder leaf: round, a notch at the tip, a stalk.
pub fn leaf(t: &mut Table, c: [f32; 2], r: f32, turn: f32, lift: f32, dark: f32) {
    let d = [turn.cos() * r, turn.sin() * r];
    t.shade(
        [c[0] - d[0] * 0.3, c[1] - d[1] * 0.3],
        [c[0] + d[0] * 0.3, c[1] + d[1] * 0.3],
        r * 0.75,
        lift,
        dark,
    );
    t.shade(
        [c[0] - d[0], c[1] - d[1]],
        [c[0] - d[0] * 1.6, c[1] - d[1] * 1.6],
        r * 0.08,
        lift,
        dark,
    );
}

/// The valley's sides: torn tissue paper, layered thicker toward the outside, from the far bank down to
/// the foreground, leaving the pond, the dam's span and the stream between.
pub fn banks(t: &mut Table, go: &Go) {
    let dam = go.stream.cols as f64 * crate::sim::COL_W * 0.5;
    let far = go.far();
    for side in [-1.0f32, 1.0] {
        let mut edge = [[0.0f32; 2]; 16];
        // from the far bank to below the dam: the pond's edge, the dam's end, then the stream's bank
        for (k, e) in edge.iter_mut().enumerate() {
            let u = k as f64 / 15.0;
            let z = far + 0.6 - (far + 3.2) * u;
            let x = if z > 0.05 {
                go.half_at(z.min(far)) * 0.97 + (z - far).max(0.0) * 2.0
            } else if z > -0.3 {
                dam
            } else {
                0.9 + 0.3 * (-z)
            };
            *e = t.at(side as f64 * x, 0.0, z);
        }
        // three tissues, each torn a little short of the last
        for layer in 0..3 {
            let inset = layer as f32 * 0.07 * t.v.w as f32;
            let mut torn = edge;
            for (i, p) in torn.iter_mut().enumerate() {
                let tear = ((i as f32 * 1.7 + layer as f32 * 3.1).sin() * 0.5 + 0.5)
                    * 0.018
                    * t.v.w as f32;
                p[0] += side * (inset + tear);
            }
            hfill(
                t,
                &torn,
                side,
                2.0 + layer as f32,
                0.16 + 0.05 * layer as f32,
            );
        }
    }
}

/// Fills from a run of edge points (top to bottom) out to the screen's side, as horizontal strokes.
fn hfill(t: &mut Table, edge: &[[f32; 2]], side: f32, lift: f32, dark: f32) {
    let out = if side < 0.0 { -0.05 } else { 1.05 } * t.v.w as f32;
    let step = 6.0 * t.ppp;
    for i in 0..edge.len().saturating_sub(1) {
        let (a, b) = (edge[i], edge[i + 1]);
        let tall = (b[1] - a[1]).abs();
        let rows = (tall / step).ceil().max(1.0) as usize;
        for j in 0..rows {
            let u = (j as f32 + 0.5) / rows as f32;
            let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
            let row = tall / rows as f32;
            t.fill(p, [out, p[1]], row, lift, dark);
        }
    }
}

/// The lodge: a dome of sticks and mud standing in the pond, its door at the foot on the dam's side.
pub fn lodge(t: &mut Table, go: &Go, frost: f32) {
    let z = LODGE_Z;
    let bed = 0.3;
    let wide = 1.5;
    let tall = 1.65;
    let m = t.v.m(z) as f32;
    let foot = t.at(0.0, bed, z);
    // the mud body: horizontal strokes narrowing to the top
    let rows = 14;
    for k in 0..rows {
        let u = (k as f32 + 0.5) / rows as f32;
        let half = wide as f32 * m * (1.0 - u * u).sqrt();
        let y = foot[1] - u * tall as f32 * m * 0.96;
        let nd = t.nudge(0.3);
        t.shade(
            [foot[0] - half + nd[0], y],
            [foot[0] + half + nd[0], y],
            tall as f32 * m / rows as f32 * 0.75,
            5.0,
            0.93,
        );
    }
    // its sticks, poking out every way
    let mut g = Rng::new(go.seed ^ 0x10D6E);
    for k in 0..34 {
        let a = std::f32::consts::PI * (0.05 + 0.9 * g.unit() as f32);
        let rr = 0.75 + 0.35 * g.unit() as f32;
        let c = [
            foot[0] + a.cos() * wide as f32 * m * rr,
            foot[1] - a.sin() * tall as f32 * m * 0.96 * rr,
        ];
        let len = m * (0.5 + 0.5 * g.unit() as f32);
        let ang = a + (g.signed() as f32) * 0.9;
        let d = [ang.cos() * len * 0.5, -ang.sin() * len * 0.5];
        twig(
            t,
            [c[0] - d[0], c[1] - d[1]],
            [c[0] + d[0], c[1] + d[1]],
            m * 0.022,
            5.0,
            go.seed + k,
        );
    }
    // the door: a hole through the mud, so the lamp's light comes through it
    let top = go.door;
    let low = bed + 0.08;
    let level = go.stream.level;
    let dw = 0.2 * m;
    let a = t.at(0.0, low + 0.1, z - 1.0);
    let b = t.at(0.0, top - 0.1, z - 1.0);
    let wet = t.at(0.0, level.clamp(low + 0.1, top - 0.1), z - 1.0);
    let x = foot[0];
    // above the water the door shines; under it, only a little light gets down to it
    t.glow([x, wet[1]], [x, b[1]], dw, 5.0, 0.95);
    t.glow([x, a[1]], [x, wet[1]], dw, 5.0, 0.16);
    // frost: salt crystals sprinkled on the dome when the ice has closed over a dry door
    if frost > 0.0 {
        for _ in 0..(90.0 * frost) as usize {
            let a = std::f32::consts::PI * g.unit() as f32;
            let rr = g.unit().sqrt() as f32;
            let c = [
                foot[0] + a.cos() * wide as f32 * m * rr,
                foot[1] - a.sin() * tall as f32 * m * 0.96 * rr,
            ];
            t.glow(c, c, (0.6 + g.unit() as f32) * t.ppp, 0.5, 0.6 * frost);
        }
    }
}

/// The foreground: sedge on both near banks, the stones of the stream, and a stump for every winter won.
pub fn foreground(t: &mut Table, go: &Go) {
    let w = t.v.w as f32;
    let h = t.v.h as f32;
    let m = t.v.m(-1.0) as f32;
    let mut g = Rng::new(7);
    for k in 0..22 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let x = if side < 0.0 { 0.0 } else { w } + side * -(g.unit() as f32) * w * 0.24;
        let foot = [x, h * (1.0 + 0.02 * g.unit() as f32)];
        let len = h * (0.13 + 0.12 * g.unit() as f32);
        let lean = -side * (0.15 + 0.35 * g.unit() as f32);
        blade(t, foot, len, lean, m * 0.022, 0.3);
    }
    // stones in the stream, worn round
    for _ in 0..7 {
        let z = -0.4 - 0.9 * g.unit();
        let x = 0.9 * g.signed();
        let c = t.at(x, go.stream.tail - 0.02, z);
        let r = t.v.m(z) as f32 * (0.05 + 0.06 * g.unit() as f32);
        t.shade(
            [c[0] - r * 0.4, c[1]],
            [c[0] + r * 0.4, c[1]],
            r * 0.6,
            1.0,
            0.9,
        );
    }
    // a stump on the near banks for each winter the pond kept the door under
    for k in 0..go.wins.min(14) as usize {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let row = k / 2;
        let x = if side < 0.0 { w * 0.06 } else { w * 0.94 } + side * -(row as f32) * w * 0.052;
        let y = h * (0.9 - 0.012 * row as f32);
        stump(t, [x, y], m * 0.6, 900 + k as u64);
    }
}
