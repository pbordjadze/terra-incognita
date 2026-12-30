//! The race made plain to a room: the course along the foot of the screen (a carved strip of river from
//! the start's post to the finish's standard, each boat's dragon on it where the boat is, a wake of its dye
//! behind it: the longer wake is ahead), the finish on the river itself (a post over each lane with its
//! standard hanging for the drummer to pull down: the boat that grabs its flag first has won), the
//! winners' banner let down over the gauze with the flags of the room's winning paddlers hung from it, and
//! the firecrackers on the bank.

use crate::figures::{with_hole, Cuts};
use crate::hide::{Cut, Look, Shape, Shapes};
use crate::marks::{self, Flags};
use crate::race::{Phase, Race, RACE_M};
use crate::scene::{hull_dye, View, BLACK, RED, WATER, YELLOW};
use std::f32::consts::{PI, TAU};

/// The pieces the course and the phone's view are cut from (beyond the figures').
#[derive(Clone, Copy, Debug, Default)]
pub struct More {
    pub ribbon: Shape,
    pub dash: Shape,
    pub standard: Shape,
    pub spray: Shape,
    pub ring: Shape,
    pub arrow: Shape,
    pub crack: Shape,
    pub arm: Shape,
    pub shell: Shape,
    pub post: Shape,
    /// a circle of radius 1, smooth, and its edge as a cut line (a stroke: no keyhole to show)
    pub disc: Shape,
    pub circle: Shape,
}

fn disc(c: [f32; 2], r: f32, n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<[f32; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// The finish's standard, hanging from its top (0, 0): a square of cloth, a coin cut through, a fringe.
fn standard() -> Vec<[f32; 2]> {
    let mut p = vec![[-0.24, 0.0], [0.24, 0.0], [0.24, -0.5]];
    for k in 0..=6 {
        let x = 0.24 - 0.48 * k as f32 / 6.0;
        p.push([x, if k % 2 == 0 { -0.5 } else { -0.62 }]);
    }
    p.push([-0.24, -0.5]);
    with_hole(&p, &disc([0.0, -0.26], 0.1, 12))
}

/// The finish's post, from the water up 3.4 m, a pearl on its top, a lattice cut down its length.
fn post() -> Vec<[f32; 2]> {
    let mut p = vec![[-0.08, 0.0], [0.08, 0.0], [0.08, 3.3]];
    p.extend(
        disc([0.0, 3.42], 0.13, 14)
            .iter()
            .skip(11)
            .chain(disc([0.0, 3.42], 0.13, 14).iter().take(7)),
    );
    p.push([-0.08, 3.3]);
    p
}

/// A splash thrown up by a blade's catch: three tongues of water curling back, from its foot (0, 0).
fn spray() -> Vec<[f32; 2]> {
    let mut p = vec![[0.32, 0.0]];
    for (x, h) in [(0.22, 0.34), (0.0, 0.5), (-0.2, 0.3)] {
        p.push([x + 0.09, h * 0.35]);
        p.push([x + 0.04, h]);
        p.push([x - 0.06, h * 0.82]);
        p.push([x - 0.03, h * 0.3]);
    }
    p.push([-0.3, 0.0]);
    p
}

/// A down arrow, its point at (0, -1), for the phone's "pull down".
fn arrow() -> Vec<[f32; 2]> {
    vec![
        [-0.16, 0.0],
        [0.16, 0.0],
        [0.16, -0.55],
        [0.42, -0.55],
        [0.0, -1.0],
        [-0.42, -0.55],
        [-0.16, -0.55],
    ]
}

/// A crack across a drumhead (a check): a jagged split.
fn crack() -> Vec<[f32; 2]> {
    let pts = [
        [-1.0, 0.1],
        [-0.5, -0.12],
        [-0.1, 0.16],
        [0.35, -0.1],
        [1.0, 0.12],
    ];
    let mut a: Vec<[f32; 2]> = pts.iter().map(|p| [p[0], p[1] + 0.05]).collect();
    a.extend(pts.iter().rev().map(|p| [p[0], p[1] - 0.05]));
    a
}

impl More {
    pub fn cut(s: &mut Shapes) -> More {
        More {
            ribbon: s.add(&rect(0.0, -0.0035, 1.0, 0.0035)),
            dash: s.add(&rect(0.0, -0.12, 1.02, 0.12)),
            standard: s.add(&standard()),
            spray: s.add(&spray()),
            ring: s.add(&with_hole(
                &disc([0.0, 0.0], 1.0, 40),
                &disc([0.0, 0.0], 0.95, 40),
            )),
            shell: s.add(&with_hole(
                &disc([0.0, 0.0], 1.0, 40),
                &disc([0.0, 0.0], 0.8, 40),
            )),
            post: s.add(&post()),
            disc: s.add(&disc([0.0, 0.0], 1.0, 72)),
            circle: s.strokes(&disc([0.0, 0.0], 1.0, 72)),
            arrow: s.add(&arrow()),
            crack: s.add(&crack()),
            arm: s.add(&rect(-1.45, -0.05, 0.05, 0.05)),
        }
    }
}

/// The course along the foot of the picture: the river from start to finish, each boat's dragon where it is.
pub fn strip(t: &mut crate::hide::Table, c: &Cuts, m: &More, v: &View, race: &Race) {
    let (x0, len, y) = (v.w * 0.08, v.w * 0.84, v.strip_y);
    // a plain line of the water's dye (the carved crests are cut for metres, not this strip's units)
    let ribbon = Look::new(WATER).rim(0.0015);
    t.lay(m.ribbon, [x0, y], 0.0, len, &ribbon);
    let tall = len * 0.045;
    let pole = Look::new(BLACK).rim(0.0);
    for k in 0..=4 {
        let x = x0 + len * k as f32 / 4.0;
        let h = if k == 0 || k == 4 { tall } else { tall * 0.45 };
        t.lay(c.pole, [x, y + len * 0.012], PI / 2.0, h / 2.2, &pole);
    }
    let fin = Look::new(RED).cut(Cut::Coins, 0.2).rim(0.04);
    t.lay(
        m.standard,
        [x0 + len, y + len * 0.012 - tall],
        0.0,
        tall * 0.9,
        &fin,
    );
    let (lead, _) = race.lead();
    let racing = !matches!(race.phase, Phase::Line { .. });
    for (i, b) in race.boats.iter().enumerate() {
        let u = (b.x / RACE_M).clamp(0.0, 1.03) as f32;
        let dy = if i == 0 { -0.0055 } else { 0.0055 } * len;
        let dye = hull_dye(i);
        // the wake: dashes of the boat's dye from the start to the boat
        let wake = Look::new(dye).rim(0.0).back(0.0);
        let step = len / 40.0;
        let n = (u * len / step) as usize;
        for k in 0..n.min(42) {
            t.lay(m.dash, [x0 + k as f32 * step, y + dy], 0.0, step, &wake);
        }
        let ahead = racing && b.x >= lead - 0.01 && b.x > 1.0;
        let k = len * if ahead { 0.036 } else { 0.028 } / 1.76;
        let gold = Look::new(YELLOW).cut(Cut::Scales, 0.12).rim(0.04);
        t.lay(
            c.head,
            [x0 + u * len - 0.55 * k, y + dy + 0.3 * k],
            0.0,
            k,
            &gold,
        );
    }
}

/// The finish on the river: a post over each lane, its arm out toward the boats, the standard hanging; once
/// the lane's drummer has pulled the standard down, the post is let down into the water out of the boat's
/// way, as a troupe takes off a prop that has played its part.
pub fn finish(t: &mut crate::hide::Table, m: &More, v: &View, race: &Race, now: f64) {
    let s = v.s;
    let x = v.x(RACE_M as f32, 1.0);
    for i in 0..2 {
        // the post no taller than the lane (`View::room`), so that it stands in its own lane's strip of the
        // screen and never through the other boat
        let y = v.lanes[i] + 0.15 * s;
        let pk = (v.room + 0.15) / 3.55;
        let down = race.boats[i]
            .flag
            .map_or(0.0, |at| (((now - at) as f32 - 0.6) / 0.8).clamp(0.0, 1.0));
        if down >= 1.0 {
            continue;
        }
        let pk = pk * (1.0 - down * down);
        let pole = Look::new([0.8, 0.3, 0.16])
            .cut(Cut::Lattice, 0.09 / pk)
            .rim(0.025 / pk);
        t.lay(m.post, [x, y], 0.0, s * pk, &pole);
        let top = y - 3.1 * pk * s;
        t.lay(
            m.arm,
            [x, top],
            0.0,
            s,
            &Look::new([0.8, 0.3, 0.16]).rim(0.02),
        );
        if race.boats[i].flag.is_none() {
            let sway = 0.05 * (now as f32 * 1.7 + i as f32).sin();
            let look = Look::new(hull_dye(i)).cut(Cut::Coins, 0.2).rim(0.03);
            t.lay(
                m.standard,
                [x - 1.3 * s, top + 0.05 * s],
                sway,
                s * 1.1,
                &look,
            );
        }
    }
}

/// The winners' banner, let down from the top onto the far bank's set piece as a part of it (it lies over
/// the hills, not through them) and clear above the far boat's lane, nothing reaching down to the boats:
/// their dye, their dragon, and the flags of the room's paddlers who won it.
pub fn banner(
    t: &mut crate::hide::Table,
    c: &Cuts,
    f: &Flags,
    v: &View,
    race: &Race,
    won: &[u8],
    now: f64,
) {
    let Phase::Done { since, winner } = race.phase else {
        return;
    };
    let age = (now - since) as f32 - 0.5;
    if age <= 0.0 {
        return;
    }
    let u = (age / 0.9).min(1.0);
    let drop = 1.0 - (1.0 - u).powi(3);
    let wide = v.w * if v.h > v.w { 0.62 } else { 0.26 };
    let k = wide / 2.4;
    let x0 = v.w * 0.5 - wide * 0.5;
    // its lower edge comes down to just above the far boat's lane, the winners' flags standing along it
    let fk = (v.h * 0.075 / 1.3).min(wide / 6.0);
    let rest = v.lanes[0] - (v.room + 1.0) * v.s - 0.57 * k;
    let y = -0.7 * k - 1.3 * fk + drop * (rest + 0.7 * k + 1.3 * fk);
    let look = Look::new(hull_dye(winner))
        .cut(Cut::Coins, 0.16)
        .rim(0.03)
        .inlay();
    t.lay(c.banner, [x0, y], 0.0, k, &look);
    let gold = Look::new(YELLOW).cut(Cut::Scales, 0.1).rim(0.03).inlay();
    let hk = k * 0.32;
    t.lay(c.head, [x0 + 0.05 * k, y + 0.5 * k], 0.0, hk, &gold);
    t.lay(c.tail, [x0 + 2.25 * k, y + 0.5 * k], 0.0, hk * 0.9, &gold);
    let n = won.len().min(8);
    for (j, mark) in won.iter().take(n).enumerate() {
        let fx = x0 + 0.55 * k + (wide - 0.9 * k) * (j as f32 + 0.5) / n as f32;
        let swing = 0.05 * (now as f32 * 2.3 + j as f32).sin();
        let look = Look::new(marks::dye(*mark)).rim(0.03).inlay();
        t.lay(f.of(*mark), [fx + 0.3 * fk, y], swing, fk, &look);
    }
}

/// Firecrackers on the near bank at the finish: bursts of red and gold paper, a puff of smoke after each.
pub fn crackers(t: &mut crate::hide::Table, c: &Cuts, v: &View, race: &Race, now: f64) {
    let Phase::Done { since, .. } = race.phase else {
        return;
    };
    let s = v.s;
    let x = v.x(RACE_M as f32, 1.0);
    let y = v.lanes[1] + 1.35 * s;
    let span = (now - since) as f32;
    for k in 0..28 {
        let h = |j: u32| crate::scene::hash((k * 7 + j) as i64);
        let at = h(1) * 2.6;
        let age = span - at;
        if !(0.0..0.9).contains(&age) {
            continue;
        }
        let px = x + (h(2) - 0.6) * 5.0 * s;
        if age < 0.35 {
            for p in 0..5 {
                let a = p as f32 * 1.26 + h(3) * 6.0;
                let r = age * 2.6 * s;
                let dye = if p % 2 == 0 { RED } else { YELLOW };
                t.lay(
                    c.coin,
                    [px + r * a.cos(), y - 0.4 * s - r * a.sin().abs()],
                    a,
                    s * 0.16 * (1.0 - age / 0.35),
                    &Look::new(dye).rim(0.05),
                );
            }
        } else {
            let smoke = Look::new([0.7, 0.68, 0.66]).rim(0.0).back(1.5);
            t.lay(
                c.cloud,
                [px, y - (0.6 + age) * s],
                0.0,
                s * 0.3 * age,
                &smoke,
            );
        }
    }
}

/// A drum seen end on, `r` px across its rim: its shell of `dye`, coins cut round it, the pale head inside,
/// the cut edges as lines of hide.
pub fn drum_face(t: &mut crate::hide::Table, m: &More, at: [f32; 2], r: f32, dye: [f32; 3]) {
    drum_lit(t, m, at, r, dye, HEAD);
}

/// The drum's pale head, unlit.
pub const HEAD: [f32; 3] = [0.98, 0.9, 0.7];

/// The drum seen end on, its head of the colour `head` (a phone lights it with what a catch did).
pub fn drum_lit(
    t: &mut crate::hide::Table,
    m: &More,
    at: [f32; 2],
    r: f32,
    dye: [f32; 3],
    head: [f32; 3],
) {
    let shell = Look::new(dye).cut(Cut::Coins, 0.09).rim(0.0005);
    t.lay(m.shell, at, 0.0, r, &shell);
    let head = Look::new(head).rim(0.0);
    t.lay(m.disc, at, 0.0, r * 0.8, &head);
    let edge = Look::new(BLACK).rim(0.008);
    t.lay(m.circle, at, 0.0, r, &edge);
    t.lay(m.circle, at, 0.0, r * 0.8, &edge);
}
