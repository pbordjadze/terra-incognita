//! The screen's scene, laid piece by piece as a troupe lays its figures against the gauze: the far bank held
//! back (its hills furthest, so softest and largest), the temple and willows, the crowd along both banks,
//! the two lanes' water strips, and the boats with their crews, each paddler's parts set by his stroke.

use crate::figures::{self, bench_x, Cuts, CROWD_TILE, HULL, NECK, PADDLE, SHOULDER};
use crate::hide::{Cut, Look, Table};
use crate::marks::Flags;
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
    /// how high above its waterline a lane's figures and flags may stand (m), so that nothing of one boat's
    /// crosses into the other's lane or the far bank: each lane is its own strip of the screen
    pub room: f32,
    /// the course's strip along the foot (`course::strip`), and upright alone, the drum to tap
    pub strip_y: f32,
    pub drum: [f32; 3],
}

impl View {
    pub fn new(w: f32, h: f32, cam: f32) -> View {
        let portrait = h > w;
        // upright, a whole boat across the glass from its steerer's oar to its dragon's jaw (about 15 m),
        // and the drum below them
        // upright (alone on a phone) the view follows the reader's boat, so it can be cut larger
        let s = if portrait {
            w / 16.6
        } else {
            (w / 21.0).min(h / 10.0)
        };
        let gap = 3.1;
        let far = if portrait { h * 0.27 } else { h * 0.49 };
        let near = far + gap * s;
        let strip_y = if portrait {
            near + 2.0 * s
        } else {
            (near + 1.75 * s).min(h - 0.3 * s)
        };
        let r = w * 0.36;
        View {
            w,
            h,
            s,
            cam,
            lanes: [far, near],
            room: gap - 0.7,
            strip_y,
            drum: [w * 0.5, (strip_y + 0.8 * s + r * 1.3).min(h - r * 1.15), r],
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
    /// the room's paddler: a hollow face, a headscarf and a back flag of the phone's dye and sign
    pub mark: Option<u8>,
    /// whether he wears the back flag (the phone shows it apart, large)
    pub flag: bool,
    /// the back flag's size, a unit of the figure's (kept low enough to stay in the lane)
    pub flag_k: f32,
}

pub fn dress(boat: usize, mark: Option<u8>, back: f32) -> Dress {
    let human = mark.is_some();
    let tunic = if let Some(m) = mark {
        // the room's own paddlers: coats of their phone's dye, cut through, so a player finds their own
        Look::new(crate::marks::dye(m))
            .cut(Cut::Cloth, 0.07)
            .rim(0.025)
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
        mark,
        flag: true,
        flag_k: 1.5,
    }
}

/// Lays one paddler: his hip at `hip` (px), `s` px a metre, in `pose`.
#[allow(clippy::too_many_arguments)] // (a figure and where its flag's cut is)
pub fn paddler(t: &mut Table, c: &Cuts, f: &Flags, hip: [f32; 2], s: f32, p: Pose, d: &Dress) {
    let lean = -p.lean;
    let rot = |v: [f32; 2], a: f32| {
        [
            v[0] * a.cos() - v[1] * a.sin(),
            v[0] * a.sin() + v[1] * a.cos(),
        ]
    };
    let at = |m: [f32; 2]| [hip[0] + m[0] * s, hip[1] - m[1] * s];
    let back = d.face.back;
    if let Some(m) = d.mark.filter(|_| d.flag) {
        // the back flag, its staff in the coat behind the shoulders, held a little upright of the lean
        let dye = crate::marks::dye(m);
        let flag = Look::new(dye).rim(0.022).back(back);
        t.lay(
            f.of(m),
            at(rot([-0.1, 0.3], lean)),
            lean * 0.55,
            s * d.flag_k,
            &flag,
        );
    }
    t.lay(c.torso, hip, lean, s, &d.tunic);
    let neck = rot(NECK, lean);
    let ink = Look::new(BLACK).rim(0.012).back(back);
    if let Some(m) = d.mark {
        // a hero's hollow face: lines of hide, and the light straight through
        let scarf = Look::new(crate::marks::dye(m))
            .cut(Cut::Dots, 0.045)
            .rim(0.016)
            .back(back);
        t.lay(c.scarf, at(neck), lean * 0.6, s, &scarf);
        t.lay(c.hollow, at(neck), lean * 0.6, s, &ink.rim(0.011));
    } else {
        t.lay(c.face, at(neck), lean * 0.6, s, &d.face);
        t.lay(c.painted, at(neck), lean * 0.6, s, &ink.rim(0.009));
    }
    let sh = rot(SHOULDER, lean);
    // the paddle hangs from the lower hand at the gunwale, its tip where the stroke has it; held well out
    // ahead of the chest, so that as it comes up through the recovery its shaft passes before the face, not
    // across it (a figure's maker keeps the face clear of the rods and props in front of it)
    let up = [-p.swing.sin(), p.swing.cos()];
    let low_x = 0.48 + 0.3 * p.swing.sin();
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

/// What a boat is drawn with: the pieces, the room's marks (seat, mark), the moment and the stroke's timing.
pub struct Crew<'a> {
    pub c: &'a Cuts,
    pub f: &'a Flags,
    pub marks: &'a [(u8, u8)],
    pub now: f64,
    pub period: f64,
    pub drive: f64,
    /// the finish's standard (`course::More`), for a drummer who has pulled it down
    pub standard: crate::hide::Shape,
    /// a disc, for the sun of dye behind a room paddler's head
    pub halo: crate::hide::Shape,
}

impl Crew<'_> {
    /// The mark of the room's paddler on a bench, if one of the room paddles it.
    pub fn mark(&self, b: &Bench) -> Option<u8> {
        let seat = b.human?;
        self.marks.iter().find(|m| m.0 == seat).map(|m| m.1)
    }
}

/// One boat in its lane: the hull, the dragon, the crew, the drummer and the steerer.
pub fn boat(t: &mut Table, k: &Crew, v: &View, b: &Boat, i: usize, back: f32, rear: f32) {
    let (c, now, period, drive) = (k.c, k.now, k.period, k.drive);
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
    for (n, bench) in b.benches.iter().enumerate() {
        let p = pose(bench, now, period, drive);
        let mark = k.mark(bench);
        // the village's paddlers held a hair back from the gauze; the room's pressed flat to it, sharpest
        let mut d = dress(i, mark, if mark.is_some() { back } else { back + 0.15 });
        // the flag's top no higher than the lane allows: hip 0.3 m up, the staff from 0.3 of the figure's
        // unit above it, 1.3 units tall
        d.flag_k = ((v.room - 0.3) / FIGURE - 0.3) / 1.3;
        let hip = at([bench_x(n), 0.3]);
        if let Some(m) = mark {
            // a sun of the phone's dye behind the room paddler's head, flaring as each of its strokes
            // catches, so a player finds their own from across the room
            let flare = (1.0 - (now - bench.caught) as f32 / 0.35).clamp(0.0, 1.0);
            let (sn, cs) = (-p.lean).sin_cos();
            let nk = [NECK[0] * cs - NECK[1] * sn, NECK[0] * sn + NECK[1] * cs];
            let head = [
                hip[0] + nk[0] * s * FIGURE,
                hip[1] - (nk[1] + 0.12) * s * FIGURE,
            ];
            let sun = Look::new(crate::marks::dye(m)).rim(0.03).back(back);
            t.lay(k.halo, head, 0.0, s * (0.34 + 0.12 * flare), &sun);
        }
        paddler(t, c, k.f, hip, s * FIGURE, p, &d);
    }
    drummer(t, k, b, i, at, back, v.room);
    // the steerer at the stern with the long sweep oar, a flag behind him
    let sx = -HULL / 2.0 + 0.9;
    let coat = Look::new([0.2, 0.16, 0.14])
        .cut(Cut::Cloth, 0.08)
        .rim(0.02)
        .back(back);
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

/// The drummer in the bow facing his crew, the drum between them; at the finish, the standard in his hand.
fn drummer(
    t: &mut Table,
    k: &Crew,
    b: &Boat,
    i: usize,
    at: impl Fn([f32; 2]) -> [f32; 2],
    back: f32,
    room: f32,
) {
    let (c, now) = (k.c, k.now);
    let s = (at([1.0, 0.0])[0] - at([0.0, 0.0])[0]).abs();
    let dx = bench_x(0) + 1.2;
    let drum = Look::new(RED).cut(Cut::Coins, 0.18).rim(0.03).back(back);
    t.lay(c.drum, at([dx - 0.45, 0.32]), 0.0, s, &drum);
    let coat = Look::new([0.2, 0.16, 0.14])
        .cut(Cut::Cloth, 0.08)
        .rim(0.02)
        .back(back);
    t.lay(c.drummer, at([dx, 0.32]), 0.12, s, &coat);
    let head = at([dx - 0.06, 0.32 + NECK[1]]);
    t.lay(
        c.drummer_face,
        head,
        0.1,
        s,
        &Look::new(PALE).rim(0.02).back(back),
    );
    t.lay(
        c.drummer_painted,
        head,
        0.1,
        s,
        &Look::new(BLACK).rim(0.009).back(back),
    );
    if let Some(at_) = b.flag {
        // the finish's standard pulled down: he holds it up and waves it
        let age = (now - at_) as f32;
        let wave = 0.35 * (age * 7.0).sin() * (-age * 0.3).exp();
        // held up as high as his lane allows, its staff's top at the lane's height
        let up = (age / 0.3).min(1.0);
        let lift = room - 0.32 - 0.95;
        let hand = at([dx - 0.1, 0.9 + (lift - 0.9) * up]);
        t.lay(
            c.pole,
            hand,
            PI / 2.0 + wave * 0.3,
            s * 0.43,
            &Look::new(BLACK).back(back),
        );
        let look = Look::new(hull_dye(i))
            .cut(Cut::Coins, 0.2)
            .rim(0.03)
            .back(back);
        let top = [hand[0] - wave * 0.4 * s, hand[1] - 0.9 * s];
        t.lay(k.standard, top, wave, s * 1.1, &look);
    } else {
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
    }
}

/// The splashes the blades throw up as they catch, in front of the water: a crew in time throws one line
/// of spray, a ragged one a scatter; a check slaps flat and dark. The room's paddlers throw theirs in their
/// own dye.
pub fn splashes(t: &mut Table, k: &Crew, spray: crate::hide::Shape, v: &View, b: &Boat, i: usize) {
    let s = v.s;
    let y = v.lanes[i] + 0.12 * s;
    let mid = v.x(b.x as f32 - HULL / 2.0, 1.0);
    for (n, bench) in b.benches.iter().enumerate() {
        let age = (k.now - bench.caught) as f32;
        if !(0.0..0.4).contains(&age) {
            continue;
        }
        let u = age / 0.4;
        let x = mid + bench_x(n) * s + 0.85 * FIGURE * s;
        let (dye, size) = if bench.quality < 0.0 {
            ([0.3, 0.36, 0.34], 0.35)
        } else {
            let d = match k.mark(bench) {
                Some(m) => crate::marks::dye(m),
                None => [0.86, 0.95, 0.92],
            };
            (d, 0.45 + 0.75 * bench.quality * bench.len.clamp(0.3, 1.0))
        };
        let grow = (u * 4.0).min(1.0) * (1.0 - u * u);
        let look = Look::new(dye).rim(0.035);
        t.lay(spray, [x, y], 0.0, s * size * grow, &look);
    }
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

pub fn hash(x: i64) -> f32 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    (h % 10_000) as f32 / 10_000.0
}

/// The far bank: hills held well back, the temple on its hill, willows, the crowd; the near bank's crowd
/// below; the course's poles and the finish.
pub fn banks(t: &mut Table, c: &Cuts, v: &View, now: f64, cheer: f32, clear: f32) {
    let s = v.s;
    let bank = v.lanes[0] - (v.room + 0.1) * s;
    // clouds, furthest of all, drifting on their own
    let cloud = Look::new([0.62, 0.74, 0.84])
        .cut(Cut::Coins, 0.22)
        .rim(0.03)
        .back(1.2)
        .inlay();
    // clouds, the backcloth's own (laid first, so a hill stands before a cloud), drifting on their own, and
    // lifted away when the winners' banner comes down (`clear` 0 to 1)
    let span = v.w / s + 8.0;
    for n in 0..4 {
        let x = (n as f32 * span / 4.0 + now as f32 * 0.12 - v.cam * 0.05).rem_euclid(span) - 4.0;
        let y = v.h * 0.06 + (0.3 + 0.8 * hash(n * 5 + 2)) * s - clear * clear * v.h * 0.4;
        t.lay(
            c.cloud,
            [x * s, y],
            0.0,
            s * (0.7 + 0.35 * hash(n + 9)),
            &cloud,
        );
    }
    // The far bank is one set piece, as a troupe's scenery is a piece of its own apart from the figures: one
    // long hide of hills, the temple, willows and the crowd, each part dyed and carved in its own place, so
    // a willow lies over its hill and the crowd over the willows' feet, never one seen through another
    // (`Look::inlay`). Hills far back: soft, and they move slowly, their strata carved through.
    let hill = Look::new(HILL)
        .cut(Cut::Cloth, 0.32)
        .rim(0.03)
        .back(0.6)
        .inlay();
    let k = 0.25;
    let step = 9.0;
    let left = (v.cam * k - v.w / s) / step;
    for n in (left.floor() as i64 - 1)..(left.floor() as i64 + (2.4 * v.w / s / step) as i64 + 3) {
        let x = n as f32 * step + 3.0 * hash(n);
        let sc = s * (0.65 + 0.4 * hash(n + 77));
        t.lay(c.hill, [v.x(x, k), bank + 0.1 * s], 0.0, sc, &hill);
    }
    // the temple, and willows along the bank
    let k = 0.6;
    let temple = Look::new(RED)
        .cut(Cut::Lattice, 0.16)
        .rim(0.04)
        .back(1.2)
        .inlay();
    for n in [3i64, 11, 19] {
        let x = n as f32 * 10.0;
        t.lay(c.temple, [v.x(x, k), bank], 0.0, s * 0.95, &temple);
    }
    willows(t, c, v, k, bank, now);
    // the crowd on the far bank, and on the near bank across the foot of the screen
    // the crowds are dyed hide too, their clothes cut through, the far bank's paler and softer
    let far = Look::new([0.42, 0.45, 0.66])
        .cut(Cut::Cloth, 0.07)
        .rim(0.03)
        .back(0.5)
        .inlay();
    let bob = |n: i64| {
        ((0.01 + 0.16 * cheer * cheer) * ((now as f32 * 9.0 + n as f32 * 1.7).sin()).max(0.0)) * s
    };
    parasols(t, c, v, 0.85, bank + 0.3 * s, s * 0.9, 0.6, &bob);
    tiles(t, c.crowd, v, 0.85, bank + 0.08 * s, s * 0.95, &far, &bob);
    t.lay(
        c.far_slab,
        [v.w * 0.5, bank + 0.08 * s],
        0.0,
        s * 0.95,
        &far,
    );
    // the near bank: its own set piece along the foot, a low line of heads and parasols, the riverbank
    let near = Look::new([0.66, 0.44, 0.32])
        .cut(Cut::Cloth, 0.08)
        .rim(0.03)
        .inlay();
    let ny = v.lanes[1] + 1.2 * s;
    parasols(t, c, v, 1.15, ny - 0.25 * s, s * 0.85, 0.0, &bob);
    tiles(t, c.near_crowd, v, 1.15, ny, s * 0.7, &near, &bob);
    t.lay(c.near_slab, [v.w * 0.5, ny], 0.0, s * 0.7, &near);
    // the course: a pole every 25 m (the finish is `course::finish`)
    let pole = Look::new(BLACK).rim(0.0);
    for m in (0..RACE_M as i64).step_by(25) {
        let x = v.x(m as f32, 1.0);
        t.lay(c.pole, [x, v.lanes[0] + 0.2 * s], PI / 2.0, s * 0.7, &pole);
        t.lay(c.pole, [x, v.lanes[1] + 0.2 * s], PI / 2.0, s * 0.7, &pole);
    }
}

/// The willows along the far bank, their strands swaying: parts of its set piece.
fn willows(t: &mut Table, c: &Cuts, v: &View, k: f32, bank: f32, now: f64) {
    let s = v.s;
    let willow = Look::new([0.3, 0.22, 0.14]).rim(0.03).back(1.0).inlay();
    let leaves = Look::new(GREEN)
        .cut(Cut::Comb, 0.035)
        .rim(0.012)
        .back(1.0)
        .inlay();
    let crown = Look::new([0.55, 0.68, 0.4])
        .cut(Cut::Dots, 0.12)
        .rim(0.02)
        .back(1.0)
        .inlay();
    let left = (v.cam * k - v.w / s) / 4.0;
    for n in (left.floor() as i64 - 1)..(left.floor() as i64 + (1.6 * v.w / s / 4.0) as i64 + 3) {
        if hash(n * 3 + 1) < 0.45 {
            continue;
        }
        let x = n as f32 * 4.0 + 2.0 * hash(n);
        let sc = s * (0.65 + 0.25 * hash(n + 5));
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
            let look = Look::new(dye)
                .cut(Cut::Lattice, 0.09)
                .rim(0.03)
                .back(back)
                .inlay();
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
