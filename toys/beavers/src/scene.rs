//! The still things on the table: the alders across the pond with their leaves (real leaves laid on the
//! paper, as a photogram is made), the valley's banks in torn tissue, the sedge in the foreground, the
//! lodge in the pond and the winters' stumps on the near banks.

use crate::beaver::LODGE_Z;
use crate::go::{End, Go, POND_BED};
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
        let mut edge = [[0.0f32; 2]; 40];
        // from the far bank to below the dam: the pond's edge, the dam's end, then the stream's bank
        for (k, e) in edge.iter_mut().enumerate() {
            let u = k as f64 / 39.0;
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
                let i = i as f32;
                let tear = ((i * 0.7 + layer as f32 * 3.1).sin() * 0.35
                    + (i * 2.3 + layer as f32 * 1.3).sin() * 0.15
                    + 0.5)
                    * 0.022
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

/// Fills from a run of edge points (top to bottom) out to the screen's side, as horizontal strokes: thin
/// rows, each as dark as its share of a 6-point row, so a slanting edge shows no steps.
fn hfill(t: &mut Table, edge: &[[f32; 2]], side: f32, lift: f32, dark: f32) {
    let out = if side < 0.0 { -0.05 } else { 1.05 } * t.v.w as f32;
    let step = 1.5 * t.ppp;
    for i in 0..edge.len().saturating_sub(1) {
        let (a, b) = (edge[i], edge[i + 1]);
        let tall = (b[1] - a[1]).abs();
        let rows = (tall / step).ceil().max(1.0) as usize;
        let row = tall / rows as f32;
        let k = 1.0 - (1.0 - dark).powf(row / (6.0 * t.ppp));
        for j in 0..rows {
            let u = (j as f32 + 0.5) / rows as f32;
            let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
            t.fill(p, [out, p[1]], row, lift, k);
        }
    }
}

/// The lodge: a dome of sticks and mud standing in the pond, its door a hole through the mud on the dam's
/// side (so the lamp shines through it while it is dry), a stick over it. The pond's surface crosses it
/// as a bright line, and under that line the dome is seen through the water, grey: the line climbing the
/// door is the go.
/// The lodge's dome as drawn: its depth, the pond's floor, its top and its half width at the foot (m).
struct Dome {
    z: f64,
    bed: f64,
    top: f64,
    wide: f64,
}

impl Dome {
    fn at(&self, t: &Table, x: f64, y: f64) -> [f32; 2] {
        t.at(x, Go::lifted(y, self.z), self.z)
    }
    /// Its half width at height `y`.
    fn half(&self, y: f64) -> f64 {
        let u = ((y - self.bed) / (self.top - self.bed)).clamp(0.0, 1.0);
        self.wide * (1.0 - u * u).sqrt()
    }
}

pub fn lodge(t: &mut Table, go: &Go, frost: f32) {
    let d = Dome {
        z: LODGE_Z,
        bed: POND_BED,
        // (they build it up as the pond rises: it always stands out of the water)
        top: 1.15f64.max(go.stream.level + 0.3),
        wide: 1.9,
    };
    let m = t.v.m(d.z) as f32;
    dome(t, go, &d, m);
    door(t, go, &d, m);
    waterline(t, go, &d);
    ending(t, go, &d, frost);
}

/// The mud body and its sticks.
fn dome(t: &mut Table, go: &Go, d: &Dome, m: f32) {
    let (bed, top) = (d.bed, d.top);
    // the mud body: horizontal strokes narrowing to the top; what is under the water is seen paler
    // through it, paler the deeper it lies
    let level = go.stream.level;
    let rows = 18;
    let span = d.at(t, 0.0, bed)[1] - d.at(t, 0.0, top)[1];
    for k in 0..rows {
        let y = bed + (d.top - bed) * (k as f64 + 0.5) / rows as f64;
        let h = d.half(y);
        let nd = t.nudge(0.3);
        let (l, r) = (d.at(t, -h, y), d.at(t, h, y));
        // (fainter the deeper it is: more water between it and the glass)
        let dark = if y < level {
            0.32 * ((y - bed) / (level - bed)).clamp(0.15, 1.0) as f32
        } else {
            0.93
        };
        t.shade(
            [l[0] + nd[0], l[1]],
            [r[0] + nd[0], r[1]],
            span / rows as f32 * 0.7,
            5.0,
            dark,
        );
    }
    // its sticks, poking out every way
    let mut g = Rng::new(go.seed ^ 0x10D6E);
    for k in 0..40 {
        let y = bed + (d.top - bed) * (0.05 + 0.95 * g.unit());
        let x = d.half(y) * (0.6 + 0.45 * g.unit()) * g.signed().signum();
        let (len_u, ang_u) = (g.unit() as f32, g.signed() as f32);
        // under the water they are part of the pale dome
        if y < level {
            continue;
        }
        let c = d.at(t, x, y);
        let len = m * (0.5 + 0.6 * len_u);
        let ang = ang_u * 1.2 + if x < 0.0 { 0.3 } else { -0.3 };
        let d = [ang.cos() * len * 0.5, -ang.sin() * len * 0.5];
        twig(
            t,
            [c[0] - d[0], c[1] - d[1]],
            [c[0] + d[0], c[1] + d[1]],
            m * 0.03,
            5.0,
            go.seed + k,
        );
    }
}

/// The door: a hole through the mud, rounded at its top, and the stick laid over it.
fn door(t: &mut Table, go: &Go, d: &Dome, m: f32) {
    let (bed, level) = (d.bed, go.stream.level);
    let low = bed + 0.06;
    let door = go.door;
    let dw = (d.at(t, 0.3, low)[0] - d.at(t, 0.0, low)[0]).abs();
    let x = d.at(t, 0.0, low)[0];
    let foot = d.at(t, 0.0, low)[1] - dw;
    let crown = d.at(t, 0.0, door)[1] + dw;
    let wet = d.at(t, 0.0, level.clamp(low, door))[1].clamp(crown, foot);
    // above the water the door shines; under it only a little light gets down to it
    if wet > crown {
        t.glow([x, wet], [x, crown], dw, 2.0, 1.1);
    }
    t.glow([x, foot], [x, wet], dw, 2.0, 0.14);
    let lintel = d.at(t, 0.0, door + 0.05)[1];
    twig(
        t,
        [x - dw * 2.0, lintel + dw * 0.2],
        [x + dw * 2.1, lintel - dw * 0.1],
        m * 0.045,
        2.0,
        go.seed ^ 0xD00,
    );
}

fn waterline(t: &mut Table, go: &Go, d: &Dome) {
    let (bed, top, level) = (d.bed, d.top, go.stream.level);
    let closed = ((go.ice - 0.9) / 0.1).clamp(0.0, 1.0) as f32;
    // the pond's surface across the dome: under it the dome is seen through the water, grey, and the
    // line itself catches the lamp
    if level > bed && closed < 1.0 {
        let wl = level.min(top);
        let n = 8;
        let row = (d.at(t, 0.0, bed)[1] - d.at(t, 0.0, wl)[1]) / n as f32;
        for k in 0..n {
            let y = bed + (wl - bed) * (k as f64 + 0.5) / n as f64;
            let h = d.half(y) + 0.05;
            t.glow(
                d.at(t, -h, y),
                d.at(t, h, y),
                row * 0.75,
                1.0,
                0.2 * (1.0 - closed),
            );
        }
        let h = d.half(wl) + 0.3;
        let (l, r) = (d.at(t, -h, level), d.at(t, h, level));
        t.glow(l, r, 1.4 * t.ppp, 0.8, 1.1);
        t.shade(
            [l[0], l[1] + 2.5 * t.ppp],
            [r[0], r[1] + 2.5 * t.ppp],
            0.8 * t.ppp,
            0.6,
            0.4,
        );
    }
}

/// The ending's marks on the lodge.
fn ending(t: &mut Table, go: &Go, d: &Dome, frost: f32) {
    let (bed, z, level) = (d.bed, d.z, go.stream.level);
    let mut g = Rng::new(go.seed ^ 0xF205);
    // won: the beavers going in at the door under the water, ring after ring spreading from it
    if let Some((End::Won, at_t)) = go.end {
        let since = (go.t - at_t) as f32;
        for k in 0..4 {
            let age = since - 0.45 * k as f32;
            if (0.0..2.2).contains(&age) {
                let r = 0.2 + 0.8 * age as f64;
                let y = go.surf(z - 0.3);
                crate::water::ring(t, 0.0, y, z - 0.3, r, 1.6 * (1.0 - age as f64 / 2.2));
            }
        }
    }
    // frost: salt crystals sprinkled on the dome when the ice has closed over a dry door
    if frost > 0.0 {
        for _ in 0..(120.0 * frost) as usize {
            let y = level.max(bed) + (d.top - level.max(bed)) * g.unit();
            let c = d.at(t, d.half(y) * g.signed(), y);
            t.glow(c, c, (0.6 + g.unit() as f32) * t.ppp, 0.5, 0.7 * frost);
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
