//! The stage set for one exposure: where every doll stands, from the castell's state. The pinya is rings
//! of people round the baixos, leaning in with their hands on the backs in front and their heads down;
//! the folre and manilles stand on their shoulders; the tronc climbs level by level up the outside and
//! stands on the shoulders of the level below, arms on its neighbours' shoulders, swaying as one; the pom
//! de dalt are children in helmets. A finger brings a doll of its own to the pinya's edge at its side, in
//! ordinary clothes, as anyone may join.

use crate::dolls::{Doll, Pen, FOLRE_SHIRT, SHIRT, WHITE};
use crate::game::Rng;
use crate::tower::{Castell, Stage, FOLRE, LEVEL};
use toy_kit::paint::pm;

/// One of the colla's own in the pinya: where it stands round the tower, its build and its clothes.
#[derive(Clone, Copy, Debug)]
pub struct Member {
    pub x: f64,
    pub z: f64,
    pub size: f64,
    pub shirt: [f32; 3],
    pub seed: f64,
}

/// The pinya's rings (radius, m) and the room each person takes along one.
/// The pinya's rings (radius, m) and the room each person takes along one: packed near the tower, looser
/// further out where the crowd thins.
const RINGS: usize = 15;
fn ring(k: usize) -> (f64, f64) {
    (0.62 + 0.42 * k as f64, 0.6 + 0.025 * k as f64)
}
/// How far out the pinya goes (m).
pub const OUTER: f64 = 6.5;

/// Ordinary clothes, for those who joined in from the stands.
const CLOTHES: [[f32; 3]; 5] = [
    [0.36, 0.46, 0.78],
    [0.82, 0.8, 0.74],
    [0.45, 0.62, 0.86],
    [0.55, 0.5, 0.42],
    [0.3, 0.32, 0.35],
];

pub fn pinya(seed: u64) -> Vec<Member> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for k in 0..RINGS {
        let (r, room) = ring(k);
        let n = ((std::f64::consts::TAU * r) / room).round() as usize;
        let off = rng.unit();
        for i in 0..n {
            let a = std::f64::consts::TAU * (i as f64 + off + 0.15 * rng.signed()) / n as f64;
            let rr = r + 0.06 * rng.signed();
            let shirt = if rng.unit() < 0.72 || k < 2 {
                SHIRT
            } else {
                CLOTHES[(rng.unit() * CLOTHES.len() as f64) as usize % CLOTHES.len()]
            };
            out.push(Member {
                x: rr * a.cos(),
                z: rr * a.sin(),
                size: 0.94 + 0.12 * rng.unit(),
                shirt,
                seed: rng.unit(),
            });
        }
    }
    out.sort_by(|a, b| a.z.total_cmp(&b.z));
    out
}

/// Where level `l`'s feet stand (m), counting the children's smaller builds and the crouched aixecador.
pub fn feet(c: &Castell, l: u8) -> f64 {
    let mut y = 0.0;
    for k in 1..l {
        y += shoulder(c, k);
    }
    y
}

fn size(c: &Castell, l: u8) -> f64 {
    let top = c.plan.levels;
    if l == top {
        0.55
    } else if l + 1 == top {
        0.6
    } else if l + 2 == top {
        0.72
    } else {
        1.05 - 0.035 * (l as f64 - 1.0)
    }
}

fn shoulder(c: &Castell, l: u8) -> f64 {
    let s = size(c, l);
    if l + 1 == c.plan.levels {
        // the aixecador crouches on the dosos, the enxaneta climbs over
        0.62 * s
    } else {
        LEVEL * s
    }
}

/// How far the sway carries a point at height `y` across (m), and how much a doll there tilts.
fn bend(c: &Castell, y: f64) -> (f64, f64) {
    let h = feet(c, c.plan.levels).max(4.0);
    let u = (y / h).clamp(0.0, 1.3);
    // in danger it trembles as well, a new shiver each pose
    let shiver = if c.warn > 0.0 {
        0.012 * c.over_by() * ((c.t * 16.0).floor() * 2.39).sin()
    } else {
        0.0
    };
    let lean = c.shown_lean() + shiver;
    (lean * y * (0.7 + 0.3 * u), lean * (0.7 + 0.6 * u))
}

/// The people of level `l` in place, before any climbing: their hips (x, y) and size.
fn places(c: &Castell, l: u8) -> ([[f64; 2]; 3], usize, f64) {
    let n = c.plan.people(l);
    let s = size(c, l);
    let gap = if n == 3 { 0.44 } else { 0.3 } * s.max(0.8);
    let y0 = feet(c, l);
    let hip_up = if l + 1 == c.plan.levels {
        0.42 * s
    } else {
        0.86 * s
    };
    let mut out = [[0.0; 2]; 3];
    for (i, o) in out.iter_mut().enumerate().take(n) {
        let x = (i as f64 - (n as f64 - 1.0) * 0.5) * gap;
        *o = [x, y0 + hip_up];
    }
    (out, n, s)
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A climber's place on the way up level `l` (or down it): `g` 0 on the pinya's backs, 1 in place.
fn climbing(c: &Castell, l: u8, i: usize, g: f64, s: f64, at: [f64; 2]) -> Doll {
    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let start = [side * (0.7 + 0.12 * i as f64), 1.55];
    let u = ease(g);
    let out = (1.0 - u) * (1.0 - u);
    let hip = [
        at[0] + (start[0] - at[0]) * out + side * 0.25 * (std::f64::consts::PI * u).sin(),
        start[1] + (at[1] - start[1]) * u,
    ];
    let (dx, tilt) = bend(c, hip[1]);
    let hip = [hip[0] + dx, hip[1]];
    let mut d = Doll::standing(
        hip,
        0.35,
        s,
        if l + 2 >= c.plan.levels { WHITE } else { SHIRT },
    );
    d.helmet = l + 2 >= c.plan.levels;
    d.tilt = tilt - side * 0.25 * (1.0 - u);
    let reach = 0.55 * s;
    let step = (g * 9.0).sin();
    d.hands = [
        [hip[0] - 0.18 * s, hip[1] + reach + 0.12 * step * s],
        [hip[0] + 0.18 * s, hip[1] + reach - 0.12 * step * s],
    ];
    d.feet = [
        [hip[0] - 0.12 * s, hip[1] - (0.6 + 0.2 * step) * s],
        [hip[0] + 0.12 * s, hip[1] - (0.6 - 0.2 * step) * s],
    ];
    d.moved = 1.0;
    if l + 2 >= c.plan.levels {
        // the pom de dalt climbing in the colours of whoever holds the tower best
        d.dye = c.colours();
    }
    d
}

/// A climber on the way down level `l`, upright, one hand above holding on and stepping down the outside of
/// the level below: `g` 1 in place, 0 on the pinya's backs. In the crown's dye once the hand has been up.
fn climbing_down(c: &Castell, l: u8, i: usize, g: f64, s: f64, at: [f64; 2]) -> Doll {
    let side = if at[0] < -0.01 || (at[0].abs() <= 0.01 && i.is_multiple_of(2)) {
        -1.0
    } else {
        1.0
    };
    let u = ease(g);
    // first a little out from the level, then straight down its outside
    let out = (at[0].abs() + 0.32 * s) * side;
    let x = out + (at[0] - out) * ((u - 0.85) / 0.15).clamp(0.0, 1.0);
    let y = 1.55 + (at[1] - 1.55) * u;
    let (dx, tilt) = bend(c, y);
    let hip = [x + dx, y];
    let kid = l + 2 >= c.plan.levels;
    let mut d = Doll::standing(hip, 0.3, s, if kid { WHITE } else { SHIRT });
    d.helmet = kid;
    d.tilt = tilt;
    let step = if ((g * 7.0).round() as i64).rem_euclid(2) == 0 {
        1.0
    } else {
        -1.0
    };
    let sh = d.shoulders();
    // one hand up on the level it is leaving, the other at the shoulder of the one below
    d.hands = [
        [hip[0] - side * 0.16 * s, sh[1] + (0.42 + 0.1 * step) * s],
        [hip[0] - side * 0.2 * s, sh[1] - 0.05 * s],
    ];
    d.feet = [
        [hip[0] - 0.1 * s, hip[1] - (0.7 + 0.12 * step) * s],
        [hip[0] + 0.1 * s, hip[1] - (0.7 - 0.12 * step) * s],
    ];
    d.moved = 0.6;
    if c.carregat {
        d.dye = c.crown;
    } else if kid {
        d.dye = c.colours();
    }
    d
}

/// The tower's people now, back to front.
pub fn tower(c: &Castell, out: &mut Vec<Doll>) {
    if matches!(c.stage, Stage::Fallen) {
        // only the baixos are left standing in the pinya
        let (p, n, s) = places(c, 1);
        for hip in p.iter().take(n) {
            out.push(Doll::standing(*hip, 0.0, s, SHIRT));
        }
        return;
    }
    let top = c.plan.levels;
    let whole = c.built.floor() as u8;
    let part = c.built - whole as f64;
    let descending = c.stage == Stage::Descending;
    for l in 1..=top {
        let (p, n, s) = places(c, l);
        // how far this level is in place: 1 standing, 0 not up yet (or gone down)
        let here = if l <= whole {
            1.0
        } else if l == whole + 1 && part > 0.0 {
            part
        } else {
            0.0
        };
        if here <= 0.0 {
            continue;
        }
        for (i, at) in p.iter().enumerate().take(n) {
            // the people of a level go one after another
            let lag = 0.18 * i as f64;
            let g = if here >= 1.0 {
                1.0
            } else if descending {
                // one at a time: the outer ones first, then the middle
                let k = [0, 2, 1][i.min(2)].min(n - 1) as f64;
                (1.0 - ((1.0 - here) * n as f64 - k)).clamp(0.0, 1.0)
            } else {
                ((here - lag) / (1.0 - 0.36)).clamp(0.0, 1.0)
            };
            if g <= 0.0 {
                continue;
            }
            if g < 1.0 {
                // set by hand a few poses a climb, each held: a climber jumps from pose to pose
                let g = ((g * 7.0).floor() / 7.0).max(0.05);
                if descending {
                    out.push(climbing_down(c, l, i, g, s, *at));
                } else {
                    out.push(climbing(c, l, i, g, s, *at));
                }
                continue;
            }
            out.push(standing(c, l, i, n, s, *at));
        }
    }
}

fn standing(c: &Castell, l: u8, i: usize, n: usize, s: f64, at: [f64; 2]) -> Doll {
    let top = c.plan.levels;
    let (dx, tilt) = bend(c, at[1]);
    let hip = [at[0] + dx, at[1]];
    let kid = l + 2 >= top;
    // the middle one of three stands a little behind the others
    let z = if n == 3 && i == 1 { -0.12 } else { 0.0 };
    let mut d = Doll::standing(hip, z, s, if kid { WHITE } else { SHIRT });
    d.helmet = kid;
    d.tilt = tilt;
    if kid {
        // the pom de dalt in the colours of whoever holds the tower best: once the hand is up, whose it is
        d.dye = c.colours();
    }
    let sh = d.shoulders();
    let fy = feet(c, l);
    let (fdx, _) = bend(c, fy);
    d.feet = [[at[0] - 0.12 * s + fdx, fy], [at[0] + 0.12 * s + fdx, fy]];
    // arms out to the neighbours' shoulders; the ends of a level hold on round the next
    // gripping the neighbours: hands on their shoulders, elbows down
    let reach = 0.36 * s;
    d.hands = [[sh[0] - reach, sh[1] + 0.02], [sh[0] + reach, sh[1] + 0.02]];
    if l + 1 == top {
        // the aixecador, crouched on the dosos, hands on their heads
        d.tilt = tilt + 0.15;
        d.hands = [
            [hip[0] - 0.2 * s, hip[1] - 0.05],
            [hip[0] + 0.2 * s, hip[1] - 0.05],
        ];
        d.feet = [[hip[0] - 0.16 * s, fy], [hip[0] + 0.16 * s, fy]];
        d.bow = 0.6;
    }
    if l == top {
        // the enxaneta, astride the aixecador: in the aleta, one hand raised high
        let raised = c.stage == Stage::Aleta && c.age > 0.5 || c.carregat && l as f64 <= c.built;
        if raised {
            d.hands[1] = [hip[0] + 0.12 * s, hip[1] + 1.1 * s];
        }
        d.feet = [[hip[0] - 0.2 * s, fy], [hip[0] + 0.2 * s, fy]];
    }
    d.moved = 0.35 + (c.lean.abs() * 10.0).min(0.6);
    d
}

/// The folre and manilles, standing on the shoulders of the ring below, hands on the tronc's backs: the
/// back half of each ring (`front` false) behind the tronc, the front half before it, hiding its foot as a
/// real folre does.
pub fn rings(c: &Castell, out: &mut Vec<Doll>, front: bool) {
    if !c.on[FOLRE] || matches!(c.stage, Stage::Fallen) {
        return;
    }
    let up = match c.stage {
        Stage::Forming => ((c.age - 1.2) / 1.5).clamp(0.0, 1.0),
        _ => 1.0,
    };
    if up <= 0.0 {
        return;
    }
    let mut ring = |count: usize, r: f64, l: u8, turn: f64| {
        for i in 0..count {
            let a = std::f64::consts::TAU * (i as f64 + turn) / count as f64;
            let (x, z) = (r * a.cos(), r * a.sin());
            if (z >= 0.0) != front {
                continue;
            }
            let y = (l as f64 - 1.0) * 1.3 * up;
            let (dx, tilt) = bend(c, y + 0.8);
            let hip = [x + dx * 0.8, y + 0.84];
            // standing up in the studio's light above the pinya's shade: a full tone lighter
            let mut d = Doll::standing(hip, z, 1.0, FOLRE_SHIRT);
            let inward = -x.signum() * (x.abs() / r) * 0.35;
            d.tilt = tilt * 0.8 + inward;
            let sh = d.shoulders();
            d.hands = [
                [sh[0] - 0.12 - x.signum() * 0.2, sh[1] - 0.02],
                [sh[0] + 0.12 - x.signum() * 0.2, sh[1] - 0.02],
            ];
            d.feet = [[x - 0.12, y], [x + 0.12, y]];
            d.bow = 0.5;
            d.moved = 0.3;
            out.push(d);
        }
    };
    if c.plan.folre {
        ring(9, 0.72, 2, 0.1);
    }
    if c.plan.manilles {
        ring(6, 0.58, 3, 0.35);
    }
}

/// A member of the pinya in its pose: leaning in, hands on the back ahead, head down; on the side the
/// tower leans to, pushing harder, and heaving in and out together when it is in danger; arms up to catch
/// when it comes apart, and to cheer when it's down.
pub fn member(c: &Castell, m: &Member, t: f64) -> Doll {
    let r = (m.x * m.x + m.z * m.z).sqrt().max(0.3);
    let inx = -m.x / r;
    let lean_side = (m.x * c.lean).max(0.0) / r;
    let push = if c.on[crate::tower::PINYA] {
        lean_side * 4.0
    } else {
        0.0
    };
    // in danger, the side it leans to heaves: in, out, in, twice a second, all together
    let heave = if c.warn > 0.0 && m.x * c.lean > 0.0 && c.standing() {
        let beat = (c.t * 4.0).floor() as i64 % 2 == 0;
        (m.x.abs() / 3.0).min(1.0) * if beat { 1.0 } else { 0.2 }
    } else {
        0.0
    };
    // the pinya's packed shirts in each other's shade, a tone under the folre standing above them
    let shade = 0.8 - 0.1 * (r / OUTER).min(1.0) as f32;
    let shirt = [m.shirt[0] * shade, m.shirt[1] * shade, m.shirt[2] * shade];
    let mut d = Doll::standing([m.x, 0.84 * m.size + 0.08 * heave], m.z, m.size, shirt);
    d.tilt = inx * (0.32 + push.min(0.3) + 0.35 * heave);
    d.bow = 0.85;
    let sh = d.shoulders();
    d.hands = [
        [sh[0] + inx * 0.32 - 0.1, sh[1] - 0.06],
        [sh[0] + inx * 0.32 + 0.1, sh[1] - 0.06],
    ];
    if !c.on[crate::tower::PINYA] {
        // not bracing: they stand back, arms down
        d.tilt = inx * 0.08;
        d.bow = 0.2;
        let sh = d.shoulders();
        d.hands = [[sh[0] - 0.2, sh[1] - 0.55], [sh[0] + 0.2, sh[1] - 0.55]];
    }
    match c.stage {
        Stage::Fallen if c.age < 3.5 => {
            // catching: arms forward at the chest into the pile, heads down, not up in the air
            d.tilt = inx * 0.22;
            d.bow = 0.7;
            let sh = d.shoulders();
            d.hands = [
                [sh[0] + inx * 0.4 - 0.12, sh[1] - 0.12],
                [sh[0] + inx * 0.4 + 0.12, sh[1] - 0.1],
            ];
        }
        Stage::Aleta if c.carregat && m.seed < 0.25 && m.z < 0.0 => {
            // the hand is up: the far side of the plaza's people throw theirs up too
            d.tilt = 0.0;
            d.bow = 0.0;
            let sh = d.shoulders();
            d.hands = [[sh[0] - 0.2, sh[1] + 0.5], [sh[0] + 0.2, sh[1] + 0.52]];
        }
        _ if c.fete.is_some() && m.seed < 0.6
            || c.stage == Stage::Done && c.age < 3.0 && m.seed < 0.6 =>
        {
            // cheering: arms up, waving at their own pace
            let w = (t * (5.0 + 3.0 * m.seed) + m.seed * 9.0).sin() * 0.15;
            d.tilt = 0.0;
            d.bow = 0.0;
            let sh = d.shoulders();
            d.hands = [
                [sh[0] - 0.22 + w, sh[1] + 0.5],
                [sh[0] + 0.22 + w, sh[1] + 0.52],
            ];
        }
        _ => {}
    }
    d.far = ((-m.z - 1.0) / 6.0).clamp(0.0, 0.25) as f32;
    d.lite = m.z < -0.4;
    // packed in, their legs are in the crowd's shade; the outer ones least
    d.legs = (0.36 + 0.045 * (m.x * m.x + m.z * m.z).sqrt()).min(0.62) as f32;
    d.moved = 0.12 + push.min(0.5) + heave * 0.5;
    if heave > 0.5 {
        // arms up against the backs in front, shoving
        let sh = d.shoulders();
        d.hands = [
            [sh[0] + inx * 0.45 - 0.08, sh[1] + 0.1],
            [sh[0] + inx * 0.45 + 0.08, sh[1] + 0.14],
        ];
    }
    d
}

/// A finger's doll: in from the front at its side, then bracing with the rest.
pub fn joiner(c: &Castell, j: &crate::tower::Joiner) -> Doll {
    let x = j.x;
    let edge = (OUTER * OUTER - x * x).max(0.0).sqrt();
    let u = ease(j.in_);
    let z = edge + 0.35 + (1.0 - u) * 2.6;
    let k = (j.seed % 997) as f64 / 997.0;
    // the newcomers in white shirts, which the film shows brightest of all: your hands in the crowd
    let shirt = [0.96, 0.95, 0.98];
    let m = Member {
        x,
        z,
        size: 0.95 + 0.1 * k,
        shirt,
        seed: k,
    };
    let mut d = member(c, &m, c.t);
    if u < 1.0 {
        // walking in, upright
        d.tilt *= u;
        d.bow *= u;
        let sh = d.shoulders();
        let swing = (j.in_ * 14.0).sin() * 0.15;
        d.feet = [
            [d.hip[0] - 0.12 + swing, d.hip[1] - 0.84],
            [d.hip[0] + 0.12 - swing, d.hip[1] - 0.84],
        ];
        if u < 0.7 {
            d.hands = [[sh[0] - 0.2, sh[1] - 0.5], [sh[0] + 0.2, sh[1] - 0.5]];
        }
    }
    d.far = 0.0;
    d.moved = 1.0;
    d.dye = Some(j.seat);
    d.shirt = shirt;
    if let Some(w) = c.fete {
        let sh = d.shoulders();
        if w == j.seat {
            // the night's winners: upright, both arms up, bobbing
            let b = (c.t * 6.0 + k * 5.0).sin() * 0.08;
            d.tilt = 0.0;
            d.bow = 0.0;
            d.hip[1] += 0.1 + b;
            d.hands = [
                [sh[0] - 0.25, sh[1] + 0.6 + b],
                [sh[0] + 0.25, sh[1] + 0.62 + b],
            ];
        } else {
            // the rest stand back, arms down, and clap the winners
            d.tilt = 0.0;
            d.bow = 0.3;
            d.hands = [[sh[0] - 0.12, sh[1] - 0.3], [sh[0] + 0.12, sh[1] - 0.3]];
        }
    }
    d
}

/// The people thrown off, tumbling into the pinya's arms.
pub fn bodies(c: &Castell, out: &mut Vec<Doll>) {
    for b in &c.bodies {
        let s = if b.level + 2 >= c.plan.levels {
            0.6
        } else {
            1.0
        };
        let kid = b.level + 2 >= c.plan.levels;
        let mut d = Doll::standing(b.p, 0.6, s, if kid { WHITE } else { SHIRT });
        d.helmet = kid;
        d.turn = b.turn;
        let sh = d.shoulders();
        d.hands = [
            [sh[0] - 0.4 * s, sh[1] + 0.2],
            [sh[0] + 0.4 * s, sh[1] + 0.3],
        ];
        d.feet = [
            [b.p[0] - 0.25 * s, b.p[1] - 0.7 * s],
            [b.p[0] + 0.2 * s, b.p[1] - 0.75 * s],
        ];
        d.moved = 1.0;
        out.push(d);
    }
}

/// The dolls' shadows on the sand: the low sun from the left throws them to the right.
pub fn shadow(pen: &mut Pen, reach: f64) {
    let v = pen.v;
    let a = v.px([-reach * 0.85 + 0.5, 0.05], reach * 0.75);
    let b = v.px([reach * 0.85 + 0.7, 0.05], reach * 0.75);
    pen.p.line(
        [a[0] as f32, a[1] as f32],
        [b[0] as f32, b[1] as f32],
        (0.25 * v.s) as f32,
        (0.7 * v.s) as f32,
        pm([0.1, 0.08, 0.06, 0.4]),
    );
}
