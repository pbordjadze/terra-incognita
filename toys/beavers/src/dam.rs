//! The dam's face from downstream, as real twigs and clay laid on the paper: bare sticks let the light
//! through between them, mud stops it, and an open gap is a hole the lamp shines through. In front of it
//! the water that gets out: a jet from a gap, threads from bare sticks, a sheet over a low crest, all of it
//! falling to the stream; a gap under the stream below only boils its surface, without a sound.

use crate::go::Go;
use crate::rng::Rng;
use crate::sim::{Cell, COL_W, ROWS, ROW_H};

/// How much of the light the dam's sticks stop: less than the lodge's black dome, so the eye goes to the
/// door, and their tangle reads grey, a heap of wet sticks held a little over the paper.
const STICKS: f32 = 0.55;

/// How far below the dam (m) a gap under the stream boils up.
pub const BOIL_Z: f64 = -0.45;
use crate::table::{twig_k, Table};

/// The face: mud where it is packed, then the sticks laid along each course of the dam, long ones
/// reaching across several cells, as beavers lay them, and the crest's sticks poking up.
pub fn face(t: &mut Table, go: &Go) {
    let s = &go.stream;
    let m = t.v.m(0.0) as f32;
    let built = |c: usize, r: usize| matches!(s.cells[c][r], Cell::Sticks | Cell::Mud);
    // the clay first, a flat smear the course's height, so packed cells run together into one grey
    // course that the sticks lie on
    for c in 0..s.cols {
        for r in 0..ROWS {
            if s.cells[c][r] != Cell::Mud {
                continue;
            }
            let x0 = s.x0 + c as f64 * COL_W;
            let y = (r as f64 + 0.5) * ROW_H;
            let a = t.at(x0 - 0.04, y, 0.0);
            let b = t.at(x0 + COL_W + 0.04, y, 0.0);
            let h = (t.at(0.0, 0.0, 0.0)[1] - t.at(0.0, ROW_H, 0.0)[1]) * 0.5;
            let mut g = Rng::new(go.seed ^ ((c as u64) << 8 | r as u64) ^ 0x3D);
            let wob = (g.signed() as f32) * h * 0.12;
            t.shade(
                [a[0] + h * 0.4, a[1] + wob],
                [b[0] - h * 0.4, b[1] - wob],
                h * 0.8,
                0.6,
                0.3,
            );
        }
    }
    for r in 0..ROWS {
        let y = (r as f64 + 0.5) * ROW_H;
        let mut c = 0;
        while c < s.cols {
            if !built(c, r) {
                if s.cells[c][r] == Cell::Open && r < s.crest_row(c) {
                    gap_ends(t, go, c, r, m);
                }
                c += 1;
                continue;
            }
            let start = c;
            while c < s.cols && built(c, r) {
                c += 1;
            }
            course(t, go, (start, c), r, y, m);
        }
    }
    for c in 0..s.cols {
        let x0 = s.x0 + c as f64 * COL_W;
        let crest = s.crest_row(c);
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
                twig_k(
                    t,
                    foot,
                    tip,
                    m * 0.018,
                    1.1,
                    go.seed + 1000 + c as u64 * 3 + k,
                    STICKS,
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
            twig_k(t, l, r, m * 0.02, 1.1, go.seed + 2000 + c as u64, STICKS);
        }
    }
}

/// The valley's earth under the dam's ends: a smooth cross-section of the bed, laid in dark tissue.
pub fn earth(t: &mut Table, go: &Go) {
    let s = &go.stream;
    let half = s.cols as f64 * COL_W * 0.5 + 0.2;
    // thin columns, each as dark as its share of a wide one, so the bed's slope shows no steps
    let n = 480;
    let step = 2.0 * half / n as f64;
    let k = 1.0 - (1.0f32 - 0.72).powf(0.25);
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
        t.fill(a, b, w, 1.8, k * fade);
    }
}

/// The sticks of one course of the dam, over the built cells `cols.0..cols.1` of row `r`: long sticks laid
/// along it, each reaching across one to three cells at its own slant, overlapping, their ends a little
/// past the run's ends; a bare cell shows the light between them.
fn course(t: &mut Table, go: &Go, cols: (usize, usize), r: usize, y: f64, m: f32) {
    let s = &go.stream;
    let x0 = s.x0 + cols.0 as f64 * COL_W - 0.06;
    let x1 = s.x0 + cols.1 as f64 * COL_W + 0.06;
    let mut g = Rng::new(go.seed ^ 0x57C ^ ((r as u64) << 12 | cols.0 as u64));
    let n = ((x1 - x0) / COL_W * 1.25).ceil() as usize + 1;
    for k in 0..n {
        let len = COL_W * (1.1 + 1.6 * g.unit());
        let mid = x0 + (x1 - x0) * (k as f64 + 0.5) / n as f64 + COL_W * 0.3 * g.signed();
        let a = (mid - len * 0.5).max(x0);
        let b = (mid + len * 0.5).min(x1);
        if b - a < COL_W * 0.4 {
            continue;
        }
        let dy = ROW_H * 0.32 * ((k % 3) as f64 - 1.0) + ROW_H * 0.08 * g.signed();
        let slant = ROW_H * 0.35 * g.signed();
        let nd = t.nudge(0.25);
        let p = t.at(a, y + dy - slant * 0.5, -0.01);
        let q = t.at(b, y + dy + slant * 0.5, -0.01);
        twig_k(
            t,
            [p[0] + nd[0], p[1] + nd[1]],
            [q[0] + nd[0], q[1] + nd[1]],
            m * (0.02 + 0.014 * g.unit() as f32),
            1.1,
            go.seed.wrapping_mul(7) ^ ((r as u64) << 16 | (cols.0 * 31 + k) as u64),
            STICKS,
        );
    }
}

/// A gap inside the stack: only the ends of the sticks round it reach in.
fn gap_ends(t: &mut Table, go: &Go, c: usize, r: usize, m: f32) {
    let s = &go.stream;
    let seed = go.seed ^ ((c as u64) << 8 | r as u64);
    let mut g = Rng::new(seed);
    let x0 = s.x0 + c as f64 * COL_W;
    for k in 0..2 {
        let side = if k == 0 { 0.0 } else { 1.0 };
        let y = (r as f64 + 0.3 + 0.4 * g.unit()) * ROW_H;
        let p = t.at(x0 + side * COL_W, y, 0.0);
        let q = t.at(
            x0 + side * COL_W + (0.5 - side) * COL_W * 0.45,
            y + ROW_H * 0.3 * g.signed(),
            0.0,
        );
        twig_k(t, p, q, m * 0.022, 1.1, seed + k as u64, STICKS);
    }
}

/// The water getting out, each leak by its kind and how much it takes, and where it lands.
pub fn leaks(t: &mut Table, go: &Go, clock: f64) {
    let s = &go.stream;
    let m = t.v.m(0.0) as f32;
    for c in 0..s.cols {
        let crest = s.crest_row(c);
        // everything over the crest pours as one sheet from its lip
        let over: f64 = (crest..ROWS).map(|r| s.leaks[c][r].q).sum();
        if over >= 2e-5 && crest < ROWS {
            let seed = (c * ROWS + crest) as f64;
            sheet(t, go, s.x_mid(c), crest as f64 * ROW_H, over, clock, seed);
        }
        for r in 0..ROWS.min(crest) {
            let leak = s.leaks[c][r];
            if leak.q < 2e-5 {
                continue;
            }
            let x = s.x_mid(c);
            let y0 = r as f64 * ROW_H;
            let wet = 0.5 * (y0 + ((r + 1) as f64 * ROW_H).min(s.level));
            let seed = (c * ROWS + r) as f64;
            match s.cells[c][r] {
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
    // as thick as the water it takes: a big gap a rod of light, a small one a thread
    let r = m * (0.015 + 0.7 * q.sqrt() as f32);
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
        t.shade(a, b, r * 1.3, 0.8, 0.3);
        // its core whole near the mouth, thinning as it falls
        let u = k as f32 / segs as f32;
        t.glow(a, b, r * (0.6 - 0.3 * u), 0.8, 1.15 - 0.5 * u);
        prev = p;
    }
    // a big jet breaks up as it falls: gouts of water running down it, each a little off the line
    if r > 2.5 * t.ppp {
        let mut g = Rng::new((clock * 12.0) as u64 ^ (seed as u64).wrapping_mul(613));
        let n = 6;
        for k in 0..n {
            let u0 = (k as f64 + (clock * 2.0 + seed * 0.37).fract()) / n as f64;
            if !(0.2..1.0).contains(&u0) {
                continue;
            }
            let u1 = (u0 + 0.6 / n as f64).min(1.0);
            let (p, q) = (at(u0), at(u1));
            let off = (g.signed() as f32) * r * 0.5 * u0 as f32;
            let a = t.at(p[0], p[1], p[2]);
            let b = t.at(q[0], q[1], q[2]);
            t.glow(
                [a[0] + off, a[1]],
                [b[0] + off * 1.4, b[1]],
                r * 0.55,
                0.8,
                0.7,
            );
        }
    }
    // the mouth of the gap, where the lamp's light comes through with the water
    let mouth = t.at(x, y, 0.0);
    t.glow(mouth, mouth, r * 1.6, 0.8, 0.9);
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

/// A sheet over the crest: the column's width of water pouring over and falling to the stream, broken
/// as falling water is: strands of it that tear into gouts as they fall, each drawing a little
/// differently, a curl of light at the lip, dark between the strands, and white water thrown up below.
fn sheet(t: &mut Table, go: &Go, x: f64, y0: f64, q: f64, clock: f64, seed: f64) {
    let tail = go.stream.tail;
    let k = (0.35 + q * 30.0).min(1.0) as f32;
    let throw = (q * 8.0).min(0.35);
    let mut g = Rng::new((clock * 12.0) as u64 ^ (seed as u64).wrapping_mul(977));
    let strands = 4 + (k * 4.0) as usize;
    // the curl over the lip: the water bending the lamp's light into one bright edge, uneven
    let l0 = t.at(x - COL_W * 0.48, y0 + 0.03, 0.05);
    let l1 = t.at(x + COL_W * 0.48, y0 + 0.03, 0.05);
    let mut prev = l0;
    for s in 1..=6 {
        let u = s as f32 / 6.0;
        let p = [
            l0[0] + (l1[0] - l0[0]) * u,
            l0[1] + (l1[1] - l0[1]) * u + (g.signed() as f32) * 1.2 * t.ppp,
        ];
        t.glow(prev, p, (0.8 + 0.8 * k) * t.ppp, 0.8, 0.75 * k);
        prev = p;
    }
    for i in 0..strands {
        let dx =
            ((i as f64 + 0.5) / strands as f64 - 0.5) * COL_W * 0.9 + COL_W * 0.05 * g.signed();
        let fat = (0.4 + 0.5 * g.unit() as f32) * (1.0 + 1.2 * k) * t.ppp;
        let spread = 1.1 + 0.3 * g.unit();
        let at = |t: &Table, u: f64| {
            // pouring off the lip, then falling, the strands spreading a little as they go
            t.at(
                x + dx * (1.0 + (spread - 1.0) * u),
                y0 + 0.02 - (y0 + 0.02 - tail) * u * u.sqrt(),
                -throw * u,
            )
        };
        // the sheet's body between its gouts: thin, stopping a little light
        let (top, foot) = (at(t, 0.0), at(t, 1.0));
        t.shade(top, foot, fat * 1.2, 0.8, 0.18);
        // its gouts: pieces of the strand torn apart, running down
        let speed = 1.6 + 0.6 * g.unit();
        let ph = g.unit();
        let n = 7;
        for s in 0..n {
            let u0 = (s as f64 + (clock * speed + ph).fract()) / n as f64;
            if u0 >= 1.0 {
                continue;
            }
            let len = (0.45 + 0.4 * g.unit()) / n as f64;
            let u1 = (u0 + len).min(1.0);
            // nearer the lip the strand is still whole; lower down it breaks up
            let whole = (1.0 - u0 * 1.4).max(0.0) as f32;
            let r = fat * (0.45 + 0.35 * whole) * (1.0 - 0.3 * u0 as f32);
            let a = at(t, u0);
            let b = at(t, u1);
            let wob = (g.signed() as f32) * fat * 0.6 * u0 as f32;
            t.glow(
                [a[0] + wob * 0.5, a[1]],
                [b[0] + wob, b[1]],
                r,
                0.8,
                (0.45 + 0.35 * whole) * k,
            );
        }
    }
    splash(t, [x, tail, -throw], q * 2.0, clock, seed);
    // more thrown up where a whole column comes down
    if k > 0.6 {
        splash(
            t,
            [x - COL_W * 0.3, tail, -throw],
            q,
            clock + 0.5,
            seed + 7.0,
        );
        splash(
            t,
            [x + COL_W * 0.3, tail, -throw],
            q,
            clock + 0.25,
            seed + 13.0,
        );
    }
}

/// A gap under the stream below: its water comes up as a boil, a smooth glassy dome in the stream's
/// rippled surface that gathers the lamp's light, a dark trough round it, slow rings going out from it,
/// and no sound. Drawn large, since it is the one leak that has to be found by eye.
fn boil(t: &mut Table, x: f64, tail: f64, q: f64, clock: f64, seed: f64) {
    let k = (q * 120.0).clamp(0.5, 1.0);
    let z = BOIL_Z;
    // its rings: wide across the stream, flat along it, so they stay below the dam
    for i in 0..4 {
        let u = (clock * 0.3 + seed * 0.13 + i as f64 / 4.0).fract();
        let (rx, rz) = (0.25 + 0.65 * u, 0.1 + 0.25 * u);
        let a = (1.5 * k * (1.0 - u) * 0.4) as f32;
        let mut prev = t.at(x + rx, tail, z);
        for s in 1..=16 {
            let th = s as f64 / 16.0 * std::f64::consts::TAU;
            let p = t.at(x + rx * th.cos(), tail, z + rz * th.sin());
            t.glow(prev, p, 0.9 * t.ppp, 1.0, a);
            prev = p;
        }
    }
    let m = t.v.m(z) as f32;
    let c = t.at(x, tail, z);
    let w = m * 0.26 * (0.7 + 0.3 * k as f32);
    // the trough round the dome, where the welling water bends the light away
    t.shade(
        [c[0] - w * 1.0, c[1]],
        [c[0] + w * 1.0, c[1]],
        w * 0.3,
        3.0,
        0.3,
    );
    // the dome: smooth, so it gathers the light into one soft bright patch, swelling and settling
    let swell = 1.0 + 0.12 * (clock * 1.7 + seed).sin() as f32;
    t.p.glow(
        [c[0] - w * 0.7 * swell, c[1]],
        [c[0] + w * 0.7 * swell, c[1]],
        w * 0.12 * swell,
        w * 0.3,
        [1.0, 1.0, 1.0, 0.55 * k as f32],
    );
    t.p.glow(c, c, w * 0.08, w * 0.15, [1.0, 1.0, 1.0, 0.45 * k as f32]);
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
