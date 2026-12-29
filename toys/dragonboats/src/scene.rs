//! The screen's scene, laid piece by piece as a troupe lays its figures against the gauze: the far bank held
//! back (its hills furthest, so softest and largest), the temple and willows, the crowd along both banks,
//! the two lanes' water strips, and the boats with their crews, each paddler's parts set by his stroke.

use crate::figures::{self, bench_x, Cuts, CROWD_TILE, HULL, NECK, PADDLE, SHOULDER};
use crate::hide::{Cut, Look, Table};
use crate::race::{Bench, Boat, RACE_M};
use std::f32::consts::PI;

/// The five colours the dyers used, as light through oiled hide.
pub const RED: [f32; 3] = [0.9, 0.2, 0.1];
pub const GREEN: [f32; 3] = [0.22, 0.6, 0.28];
pub const YELLOW: [f32; 3] = [0.98, 0.78, 0.28];
pub const PALE: [f32; 3] = [0.97, 0.88, 0.7];
pub const BLACK: [f32; 3] = [0.1, 0.08, 0.07];
pub const WATER: [f32; 3] = [0.5, 0.74, 0.62];
pub const HILL: [f32; 3] = [0.62, 0.72, 0.6];

/// A crew's colours: the hull's, the tunics', and the headscarves of the room's own paddlers.
pub fn hull_dye(i: usize) -> [f32; 3] {
    if i == 0 {
        RED
    } else {
        GREEN
    }
}

/// The crews are cut larger than the boat's own scale, as figures are against their scenery.
pub const FIGURE: f32 = 1.3;

/// Where the picture sits: pixels a metre, the river's metre at the screen's middle, the lanes' waterlines.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub s: f32,
    pub cam: f32,
    pub lanes: [f32; 2],
}

impl View {
    pub fn new(w: f32, h: f32, cam: f32) -> View {
        let portrait = h > w;
        // upright, the picture comes in close on the boats' bows, the drums and the dragons
        let s = if portrait {
            w / 7.5
        } else {
            (w / 21.0).min(h / 9.5)
        };
        let far = if portrait { h * 0.5 } else { h * 0.535 };
        View {
            w,
            h,
            s,
            cam,
            lanes: [far, far + 2.55 * s],
        }
    }
    /// The river's metre `x` (at depth `k`: 1 the lanes, less is further back) on the screen (px).
    pub fn x(&self, x: f32, k: f32) -> f32 {
        self.w * 0.5 + (x - self.cam * k) * self.s
    }
}

/// A stroke's pose: the torso's lean forward (radians), the paddle's swing (radians from upright, the blade
/// toward the bow), and the blade tip's height (m; below 0 in the water).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub lean: f32,
    pub swing: f32,
    pub tip: f32,
}

/// Where a bench's paddler is in his stroke at `t`, for strokes `period` apart (the trunk from about 41° at
/// the catch to 21° at the exit, Ho et al.; the paddle from about 40° ahead to 60° behind).
pub fn pose(b: &Bench, t: f64, period: f64, drive: f64) -> Pose {
    let s = t - b.caught;
    let len = b.len.clamp(0.3, 1.1);
    let rest = Pose {
        lean: 0.12,
        swing: 0.2,
        tip: 0.12,
    };
    if !(0.0..period.max(drive) * 1.7).contains(&s) {
        return rest;
    }
    let ahead = 0.7;
    let behind = -0.95 * len;
    if s < drive {
        let u = (s / drive) as f32;
        let e = u * u * (3.0 - 2.0 * u);
        Pose {
            lean: 0.72 - 0.36 * e,
            swing: ahead + (behind - ahead) * e,
            tip: -0.42 - 0.05 * (PI * u).sin(),
        }
    } else {
        let p = (period.max(drive + 0.1) - drive) as f32;
        let u = (((s - drive) as f32) / p).min(1.0);
        let e = u * u * (3.0 - 2.0 * u);
        if s > period * 1.2 {
            // no next stroke came: he sits up and holds the paddle out of the water
            let k = (((s - period * 1.2) / (period * 0.5)) as f32).min(1.0);
            return Pose {
                lean: 0.72 + (rest.lean - 0.72) * k,
                swing: ahead + (rest.swing - ahead) * k,
                tip: -0.3 + (rest.tip + 0.3) * k,
            };
        }
        Pose {
            lean: 0.36 + 0.36 * e,
            swing: behind + (ahead - behind) * e,
            tip: -0.42 + 0.52 * (PI * u).sin(),
        }
    }
}

/// How a paddler is dressed.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub tunic: Look,
    pub face: Look,
    pub arm: Look,
    pub paddle: Look,
}

pub fn dress(boat: usize, human: bool, back: f32) -> Dress {
    let tunic = if human {
        // the room's own paddlers: pale coats, cut through, so a player finds their own
        Look::new(PALE).cut(Cut::Cloth, 0.07).rim(0.025)
    } else {
        // blue coats cut through with cloth, a shade apart in each boat
        Look::new(if boat == 0 {
            [0.36, 0.44, 0.72]
        } else {
            [0.3, 0.5, 0.66]
        })
        .cut(Cut::Cloth, 0.06)
        .rim(0.02)
    };
    Dress {
        tunic: tunic.back(back),
        face: Look::new(PALE).rim(0.02).back(back),
        arm: Look::new(if human { PALE } else { [0.82, 0.6, 0.36] })
            .rim(0.012)
            .back(back),
        paddle: Look::new([0.55, 0.36, 0.2]).rim(0.015).back(back),
    }
}

/// Lays one paddler: his hip at `hip` (px), `s` px a metre, in `pose`.
pub fn paddler(t: &mut Table, c: &Cuts, hip: [f32; 2], s: f32, p: Pose, d: &Dress) {
    let lean = -p.lean;
    let rot = |v: [f32; 2], a: f32| {
        [
            v[0] * a.cos() - v[1] * a.sin(),
            v[0] * a.sin() + v[1] * a.cos(),
        ]
    };
    let at = |m: [f32; 2]| [hip[0] + m[0] * s, hip[1] - m[1] * s];
    t.lay(c.torso, hip, lean, s, &d.tunic);
    let neck = rot(NECK, lean);
    t.lay(c.face, at(neck), lean * 0.6, s, &d.face);
    let sh = rot(SHOULDER, lean);
    // the paddle hangs from the lower hand at the gunwale, its tip where the stroke has it
    let up = [-p.swing.sin(), p.swing.cos()];
    let low_x = 0.32 + 0.3 * p.swing.sin();
    let low = [low_x, p.tip + figures::GRIP_LOW * p.swing.cos()];
    let tip = [
        low[0] - up[0] * figures::GRIP_LOW,
        low[1] - up[1] * figures::GRIP_LOW,
    ];
    let top = [tip[0] + up[0] * PADDLE, tip[1] + up[1] * PADDLE];
    // the far arm to the grip, behind; the near arm to the shaft, in front
    for (hand, bend) in [(top, -1.0), (low, 1.0)] {
        let (a, f) = figures::reach(sh, hand, bend);
        t.lay(c.upper, at(sh), a, s, &d.arm);
        let el = [
            sh[0] + figures::UPPER * a.cos(),
            sh[1] + figures::UPPER * a.sin(),
        ];
        t.lay(c.fore, at(el), f, s, &d.arm);
    }
    t.lay(c.paddle, at(tip), p.swing, s, &d.paddle);
}

/// One boat in its lane: the hull, the dragon, the crew, the drummer and the steerer.
#[allow(clippy::too_many_arguments)] // (each is a different part of what the picture needs)
pub fn boat(
    t: &mut Table,
    c: &Cuts,
    v: &View,
    b: &Boat,
    i: usize,
    now: f64,
    period: f64,
    drive: f64,
    back: f32,
    rear: f32,
) {
    let s = v.s;
    let y = v.lanes[i];
    let mid = v.x(b.x as f32 - HULL / 2.0, 1.0);
    // the boat lifts a little as each stroke drives it
    let surge = (b.v as f32 * 0.012).min(0.06);
    let base = [mid, y - surge * s];
    let at = |m: [f32; 2]| [base[0] + m[0] * s, base[1] - m[1] * s];
    let hull = Look::new(hull_dye(i))
        .cut(Cut::Scales, 0.3)
        .rim(0.04)
        .back(back);
    t.lay(c.hull, base, 0.0, s, &hull);
    let gold = Look::new(YELLOW)
        .cut(Cut::Scales, 0.12)
        .rim(0.03)
        .back(back);
    let mane = Look::new(hull_dye(i))
        .cut(Cut::Comb, 0.06)
        .rim(0.025)
        .back(back);
    let neck = at([HULL / 2.0 - 0.25, 0.38]);
    t.lay(c.mane, neck, rear * 0.35, s * 1.45, &mane);
    t.lay(c.head, neck, rear * 0.35, s * 1.45, &gold);
    t.lay(c.tail, at([-HULL / 2.0 + 0.2, 0.42]), 0.0, s, &gold);
    for (k, bench) in b.benches.iter().enumerate() {
        let p = pose(bench, now, period, drive);
        let d = dress(i, bench.human.is_some(), back);
        paddler(t, c, at([bench_x(k), 0.3]), s * FIGURE, p, &d);
    }
    // the drummer in the bow facing his crew, the drum between them
    let dx = bench_x(0) + 0.95;
    let drum = Look::new(RED).cut(Cut::Coins, 0.18).rim(0.03).back(back);
    t.lay(c.drum, at([dx - 0.45, 0.32]), 0.0, s, &drum);
    let coat = Look::new([0.2, 0.16, 0.14])
        .cut(Cut::Cloth, 0.08)
        .rim(0.02)
        .back(back);
    t.lay(c.drummer, at([dx, 0.32]), 0.12, s, &coat);
    t.lay(
        c.drummer_face,
        at([dx - 0.06, 0.32 + NECK[1]]),
        0.1,
        s,
        &Look::new(PALE).rim(0.02).back(back),
    );
    let since = (now - b.struck) as f32;
    let lift = if since < 0.12 {
        0.2 + since * 3.0
    } else {
        (1.1 - (since - 0.12) * 2.0).clamp(0.2, 1.1)
    };
    t.lay(
        c.stick,
        at([dx - 0.1, 0.78]),
        PI - lift,
        s,
        &Look::new(BLACK).back(back),
    );
    // the steerer at the stern with the long sweep oar, a flag behind him
    let sx = -HULL / 2.0 + 0.9;
    t.lay(c.steerer, at([sx, 0.3]), 0.0, s, &coat);
    t.lay(
        c.face,
        at([sx + 0.05, 0.3 + 1.3]),
        0.0,
        s,
        &Look::new(PALE).rim(0.02).back(back),
    );
    t.lay(
        c.sweep,
        at([sx + 0.25, 1.2]),
        -2.6,
        s,
        &Look::new([0.55, 0.36, 0.2]).rim(0.012).back(back),
    );
    let wave = (now as f32 * 2.0 + i as f32).sin() * 0.05;
    t.lay(
        c.flag,
        at([-HULL / 2.0 + 0.1, 0.5]),
        wave,
        s,
        &Look::new(hull_dye(i))
            .cut(Cut::Comb, 0.06)
            .rim(0.02)
            .back(back),
    );
}

/// The water of lane `i`: one long strip of carved wave, moved by whole tiles as the view follows.
pub fn water(t: &mut Table, c: &Cuts, v: &View, i: usize, now: f64) {
    let s = v.s;
    let y = v.lanes[i] + 0.08 * s;
    // (the crests roll in the shader, by `now`)
    let _ = now;
    let look = Look::new(WATER).cut(Cut::Waves, 0.32).rim(0.03);
    t.lay(c.wave, [v.x(0.0, 1.0), y], 0.0, s, &look);
}

fn hash(x: i64) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    (h % 10_000) as f32 / 10_000.0
}

/// The far bank: hills held well back, the temple on its hill, willows, the crowd; the near bank's crowd
/// below; the course's poles and the finish.
pub fn banks(t: &mut Table, c: &Cuts, v: &View, now: f64, cheer: f32) {
    let s = v.s;
    let bank = v.lanes[0] - 1.65 * s;
    // clouds, furthest of all, drifting on their own
    let cloud = Look::new([0.62, 0.74, 0.84])
        .cut(Cut::Coins, 0.22)
        .rim(0.03)
        .back(1.2);
    let span = v.w / s + 8.0;
    for n in 0..4 {
        let x = (n as f32 * span / 4.0 + now as f32 * 0.12 - v.cam * 0.05).rem_euclid(span) - 4.0;
        let y = v.h * 0.1 + (0.35 + 0.9 * hash(n * 5 + 2)) * s;
        t.lay(
            c.cloud,
            [x * s, y],
            0.0,
            s * (0.7 + 0.35 * hash(n + 9)),
            &cloud,
        );
    }
    // hills, far back: soft, and they move slowly
    let hill = Look::new(HILL).rim(0.0).back(4.0);
    let k = 0.25;
    let step = 9.0;
    let left = (v.cam * k - v.w / s) / step;
    for n in (left.floor() as i64 - 1)..(left.floor() as i64 + (2.4 * v.w / s / step) as i64 + 3) {
        let x = n as f32 * step + 3.0 * hash(n);
        let sc = s * (0.8 + 0.5 * hash(n + 77));
        t.lay(c.hill, [v.x(x, k), bank + 0.5 * s], 0.0, sc, &hill);
    }
    // the temple, and willows along the bank
    let k = 0.6;
    let temple = Look::new(RED).cut(Cut::Lattice, 0.16).rim(0.04).back(1.2);
    let roof = Look::new(BLACK).rim(0.0).back(1.2);
    for n in [3i64, 11, 19] {
        let x = n as f32 * 10.0;
        t.lay(c.temple, [v.x(x, k), bank], 0.0, s * 0.95, &temple);
        let _ = &roof;
    }
    let willow = Look::new([0.3, 0.22, 0.14]).rim(0.03).back(1.0);
    let leaves = Look::new(GREEN).cut(Cut::Comb, 0.035).rim(0.012).back(1.0);
    let crown = Look::new([0.55, 0.68, 0.4])
        .cut(Cut::Dots, 0.12)
        .rim(0.02)
        .back(1.6);
    let left = (v.cam * k - v.w / s) / 4.0;
    for n in (left.floor() as i64 - 1)..(left.floor() as i64 + (1.6 * v.w / s / 4.0) as i64 + 3) {
        if hash(n * 3 + 1) < 0.45 {
            continue;
        }
        let x = n as f32 * 4.0 + 2.0 * hash(n);
        let sc = s * (0.75 + 0.3 * hash(n + 5));
        let foot = [v.x(x, k), bank + 0.05 * s];
        t.lay(c.willow, foot, 0.0, sc, &willow);
        t.lay(c.crown, foot, 0.0, sc, &crown);
        for (j, h) in figures::STRANDS.iter().enumerate() {
            let sway = 0.06 * (now as f32 * 0.9 + j as f32 * 0.7 + n as f32).sin()
                + 0.1 * (hash(n * 7 + j as i64) - 0.5);
            t.lay(
                c.strand,
                [foot[0] + h[0] * sc, foot[1] - h[1] * sc],
                sway,
                sc * (0.8 + 0.4 * hash(n + j as i64)),
                &leaves,
            );
        }
    }
    // the crowd on the far bank, and on the near bank across the foot of the screen
    let far = Look::new(BLACK).rim(0.0).back(0.6);
    let bob = |n: i64| (cheer * 0.06 * ((now as f32 * 9.0 + n as f32 * 1.7).sin()).max(0.0)) * s;
    parasols(t, c, v, 0.85, bank + 0.3 * s, s * 0.9, 0.6, &bob);
    tiles(t, c.crowd, v, 0.85, bank + 0.08 * s, s * 0.95, &far, &bob);
    let near = Look::new(BLACK).rim(0.0);
    let ny = v.lanes[1] + 1.75 * s;
    // the near bank's stone, carved through as the sets' balustrades are
    let stone = Look::new([0.5, 0.32, 0.2]).cut(Cut::Lattice, 0.3).rim(0.03);
    t.lay(c.ground, [v.x(0.0, 1.15), ny + 0.1 * s], 0.0, s, &stone);
    tiles(t, c.near_crowd, v, 1.15, ny, s * 0.9, &near, &bob);
    parasols(t, c, v, 1.15, ny - 0.3 * s, s * 1.2, 0.0, &bob);
    // the course: a pole every 50 m, the finish's two poles and banner
    let pole = Look::new(BLACK).rim(0.0);
    for m in (0..=RACE_M as i64).step_by(50) {
        let x = v.x(m as f32, 1.0);
        let tall = if m == RACE_M as i64 { 1.25 } else { 0.7 };
        t.lay(c.pole, [x, v.lanes[0] + 0.2 * s], PI / 2.0, s * tall, &pole);
        t.lay(c.pole, [x, v.lanes[1] + 0.2 * s], PI / 2.0, s * tall, &pole);
        if m == RACE_M as i64 {
            let ban = Look::new(RED).cut(Cut::Coins, 0.25).rim(0.04);
            t.lay(
                c.banner,
                [x - 0.05 * s, v.lanes[0] + 0.2 * s - 2.7 * s],
                0.0,
                s * 0.9,
                &ban,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)] // (each a different part of the panel's placing)
fn tiles(
    t: &mut Table,
    shape: crate::hide::Shape,
    v: &View,
    k: f32,
    y: f32,
    sc: f32,
    look: &Look,
    bob: &dyn Fn(i64) -> f32,
) {
    let tile = CROWD_TILE * sc / v.s;
    let left = v.cam * k - v.w / (2.0 * v.s);
    let mut n = (left / tile).floor() as i64 - 1;
    while v.x(n as f32 * tile, k) < v.w + tile * v.s {
        t.lay(shape, [v.x(n as f32 * tile, k), y - bob(n)], 0.0, sc, look);
        n += 1;
    }
}

/// Parasols held up here and there in a crowd, red and yellow, bobbing when the crowd cheers.
#[allow(clippy::too_many_arguments)] // (as `tiles`)
fn parasols(
    t: &mut Table,
    c: &Cuts,
    v: &View,
    k: f32,
    y: f32,
    sc: f32,
    back: f32,
    bob: &dyn Fn(i64) -> f32,
) {
    let step = 1.7;
    let left = v.cam * k - v.w / (2.0 * v.s);
    let mut n = (left / step).floor() as i64 - 1;
    while v.x(n as f32 * step, k) < v.w + v.s {
        let h = hash(n * 13 + 5);
        if h < 0.55 {
            let dye = if h < 0.3 { RED } else { YELLOW };
            let look = Look::new(dye).cut(Cut::Lattice, 0.09).rim(0.03).back(back);
            let x = n as f32 * step + hash(n) * 1.2;
            t.lay(
                c.parasol,
                [v.x(x, k), y - bob(n + 3) * 1.5],
                0.08 * (h - 0.3),
                sc,
                &look,
            );
        }
        n += 1;
    }
}
