//! What is on the cels each drawing: the swell coming in from far out, the water in the gulch, the diver
//! in his pose, the splash, the paper flags over the cove and the crowd's heads in front. Two levels, as a
//! cartoon's camera stand held them: the sea's cels under the cliff's overlay (`back`), and the diver,
//! spray, flags and crowd over it (`front`).

use crate::cel::{self, Ink, Pose, Rgb, FIG, INK, WHITE};
use crate::sea::{self, Rng, Sea};
use crate::show::{self, Grade, Phase, Show, DIVES, EDGE, LAND};
use std::f64::consts::PI;

/// The horizon and the mouth of the gulch, as the far sea is drawn (m up the picture), and the
/// perspective's distance (m).
pub const HORIZON: f64 = 23.0;
const MOUTH: f64 = 0.6;
const PERSPECTIVE: f64 = 40.0;
/// Where the flag strings hang from (the cliff's top and a pole at the right) and how much higher the
/// best show's is.
const STRING_L: [f64; 2] = [-2.6, 37.4];
const BEST_UP: f64 = 2.8;
/// The crowd's heads (m).
const CROWD: f64 = -4.1;

pub const WATER: Rgb = [0.10, 0.34, 0.44];
const WATER_TOP: Rgb = [0.30, 0.62, 0.66];
const SEA_DARK: Rgb = [0.07, 0.26, 0.36];
const SEA_LIGHT: Rgb = [0.55, 0.78, 0.76];

/// The gulch's floor (m) at `x`: deepest where the divers land, rocks rising to the cliff's foot.
/// (bg.wgsl paints the same.)
pub fn bed(x: f64) -> f64 {
    -sea::FLOOR
        + 1.5 * ((3.0 - x) / 3.0).clamp(0.0, 1.0)
        + 0.25 * (1.7 * x).sin() * ((x - 3.0) / 4.0).clamp(0.0, 1.0)
        + 0.15 * (3.1 * x + 1.0).sin()
}

/// Everything the drawing needs to know, gathered at the drawing's moment.
pub struct Moment<'a> {
    pub t: f64,
    pub sea: &'a Sea,
    pub show: &'a Show,
    /// the last entry (s) and how it went
    pub entered: f64,
    pub entry: Grade,
    /// the crowd's excitement (0..1)
    pub cheer: f64,
}

/// The water's surface over the gulch at `x` (m).
pub fn surface(m: &Moment, x: f64) -> f64 {
    let t = m.t;
    let level = m.sea.level(t);
    let churn = m.sea.churn(t);
    let mut y = level + churn * 0.9 * (-(x.max(0.0)) / 5.0).exp();
    y += 0.08 * (1.3 * x - 2.0 * t).sin() + 0.05 * (2.9 * x + 3.1 * t).sin();
    let a = t - m.entered;
    if (0.0..3.0).contains(&a) {
        let r = (x - LAND).abs();
        y += 0.3 * (-a * 1.4).exp() * (6.0 * r - 9.0 * a).cos() * (-(r - 2.5 * a).powi(2)).exp();
    }
    y
}

/// The far swell: each crest a hump of darker water with its lit face and an inked top, nearer ones lower,
/// taller and further apart; the big ones breaking white as they near the mouth.
fn crests(ink: &mut Ink, m: &Moment) {
    let (l, r) = (ink.l.left() - 1.0, ink.l.right() + 1.0);
    for (d, lift) in m.sea.crests(m.t) {
        if d > 600.0 {
            continue;
        }
        let s = PERSPECTIVE / (PERSPECTIVE + d.max(0.0));
        let y = HORIZON - (HORIZON - MOUTH) * s;
        let tall = (0.35 + 0.55 * lift) * s;
        let bow = |x: f64| 0.3 * s * (x * 0.25 + d * 0.04).sin();
        let rad = tall * 0.7;
        let white = if lift > 2.4 {
            ((90.0 - d) / 90.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if rad * ink.l.k > 2.5 {
            // the swell's top as the cartoons drew water: a row of inked scallops, light on the lit side
            let step = rad * 1.5;
            let mut x = l;
            let mut rr = Rng::new((lift * 1e4) as u64 ^ 0xA5);
            while x < r {
                let c = if rr.unit() < white * 0.8 {
                    WHITE
                } else {
                    SEA_LIGHT
                };
                ink.blob([x, y + bow(x) + tall * 0.1], rad, c);
                x += step * rr.range(0.8, 1.2);
            }
        }
        let n = 10;
        for i in 0..n {
            let x0 = l + (r - l) * i as f64 / n as f64;
            let x1 = l + (r - l) * (i + 1) as f64 / n as f64;
            let (a, b) = ([x0, y + bow(x0)], [x1, y + bow(x1)]);
            // the back of the swell in shadow, under the scallops' feet
            ink.wash(
                [a[0], a[1] - tall * 0.35],
                [b[0], b[1] - tall * 0.35],
                tall * 0.55,
                SEA_DARK,
                1.0,
            );
            if rad * ink.l.k <= 2.5 {
                ink.stroke(
                    [a[0], a[1] + tall * 0.4],
                    [b[0], b[1] + tall * 0.4],
                    ink.line * (0.4 + s as f32),
                );
            }
        }
    }
}

/// The gulch: the water's body painted down to the floor (a cutaway, so you see how deep it is), its
/// surface inked, foam where a surge pours in.
fn gulch(ink: &mut Ink, m: &Moment) {
    let step = 3.0 * ink.l.ppp / ink.l.k;
    let (l, r) = (-1.2, ink.l.right() + 0.5);
    let mut x = l;
    let mut last: Option<[f64; 2]> = None;
    while x < r {
        let top = surface(m, x);
        let floor = bed(x).min(top);
        ink.wash([x, floor], [x, top - 0.3], step * 0.75, WATER, 1.0);
        ink.wash(
            [x, (top - 0.55).max(floor)],
            [x, top - 0.12],
            step * 0.75,
            WATER_TOP,
            1.0,
        );
        let here = [x, top];
        if let Some(p) = last {
            ink.stroke(p, here, ink.line * 1.1);
        }
        last = Some(here);
        x += step;
    }
    // foam where the surge pours against the cliff's foot, and the spray thrown up it
    let churn = m.sea.churn(m.t);
    if churn > 0.08 {
        let mut rr = Rng::new((m.t * 12.0) as u64);
        for _ in 0..(40.0 * churn) as usize {
            let x = rr.unit().powi(2) * 9.0 - 0.5;
            let y = surface(m, x) + rr.range(-0.2, 0.25);
            ink.blob([x, y], rr.range(0.15, 0.45) * churn, WHITE);
        }
        for _ in 0..(26.0 * churn) as usize {
            let up = rr.unit() * 6.0 * churn;
            ink.wash(
                [1.4 + rr.range(-0.6, 1.4), m.sea.level(m.t) + up],
                [1.4 + rr.range(-0.6, 1.4), m.sea.level(m.t) + up],
                rr.range(0.1, 0.3),
                WHITE,
                0.75,
            );
        }
    }
}

/// The diver's pose now, and whether he is under the water (drawn with the sea's cels then).
fn pose(m: &Moment) -> Option<(Pose, f32, bool)> {
    let s = m.show;
    let t = m.t;
    let h = s.ledge();
    let torches = s.diver == DIVES - 1;
    let stand = h + 0.54 * FIG;
    let mut p = Pose {
        torches,
        ..Pose::default()
    };
    match s.phase {
        Phase::Walk { since } => {
            let u = ((t - since) / show::WALK).clamp(0.0, 1.0);
            p.at = [EDGE - 3.0 + 2.7 * u, stand];
            p.step = (u * PI * 5.0).sin() * 0.6 * (1.0 - u);
            p.arms = 0.15;
            Some((p, 0.0, false))
        }
        Phase::Ready { since } => {
            let u = ((t - since) / 0.5).clamp(0.0, 1.0);
            let bob = 0.5 + 0.5 * (t * 2.2).sin();
            // he reads the swell as the divers do: as the moment comes when going now would meet a
            // surge in, he coils, knees bent and arms up, and straightens as it passes
            let coil = smooth(4.3, 5.3, m.sea.depth(t + s.fall(m.sea)));
            p.at = [EDGE - 0.3, stand - 0.03 * bob - 0.07 * FIG * coil];
            p.arms = 0.15 + (PI * (0.82 + 0.14 * coil) - 0.15) * u;
            p.bend = 0.12 * bob + 0.7 * coil;
            Some((p, 0.0, false))
        }
        Phase::Air { from, until, grade } => {
            let fall = until - from;
            let u = ((t - from) / fall).clamp(0.0, 1.0);
            let e = smooth(0.0, 0.6, u);
            let shallow = grade == Grade::Shallow;
            p.turn = PI * smooth(0.04, 0.8, u) * if shallow { 0.8 } else { 1.0 };
            p.arms = match grade {
                Grade::White => {
                    let spread = PI * 0.5;
                    if u < 0.12 {
                        PI * 0.9 + (spread - PI * 0.9) * u / 0.12
                    } else {
                        spread + (PI - spread) * smooth(0.72, 0.93, u)
                    }
                }
                Grade::Clean => PI * 0.92,
                Grade::Shallow => PI * 0.6,
            };
            p.arch = if grade == Grade::White {
                smooth(0.1, 0.3, u) * (1.0 - smooth(0.75, 0.95, u))
            } else {
                0.0
            };
            if shallow {
                p.flail = smooth(0.35, 0.5, u);
                p.phase = t;
                p.bend = 0.6 * p.flail;
            }
            let hand = show::arc(h, fall, t - from);
            let up = [p.turn.sin(), p.turn.cos()];
            p.at = [
                hand[0] - up[0] * 1.0 * FIG * e,
                hand[1] - up[1] * 1.0 * FIG * e + 0.54 * FIG * (1.0 - e),
            ];
            Some((p, 0.0, false))
        }
        Phase::Under { since, grade } => {
            let a = t - since;
            let level = m.sea.level(since);
            p.torches = false;
            if grade == Grade::Shallow {
                // head first into the sand, legs up out of the water, kicking
                p.turn = PI;
                p.at = [LAND, bed(LAND) + 1.0 * FIG];
                p.step = (a * 14.0).sin() * 0.5;
                p.arms = PI * 0.95;
                Some((p, 0.0, true))
            } else {
                let deep = (level + sea::FLOOR - 0.6).max(1.0);
                let k = smooth(0.0, 0.7, a);
                p.turn = PI * (1.0 - 0.9 * smooth(0.5, 1.3, a));
                p.arms = PI * 0.95;
                p.at = [LAND + 0.6 * a, level - deep * k + 0.6 * FIG * (1.0 - k)];
                Some((p, 0.55 + 0.25 * k as f32, true))
            }
        }
        Phase::Up { since, grade } => {
            let a = t - since;
            let x = LAND + 0.5 + 1.3 * a;
            p.at = [x, surface(m, x) - 0.35 * FIG];
            p.arms = match grade {
                Grade::White => PI * 0.85 + 0.2 * (a * 9.0).sin(),
                Grade::Clean => PI * 0.55,
                Grade::Shallow => PI * 0.8,
            };
            p.torches = false;
            Some((p, 0.2, true))
        }
        Phase::Rest { .. } => None,
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The splash: a column of white water for a dive into the surge, a crown for a clean one, a little
/// slap and a puff of sand for the shallows.
fn splash(ink: &mut Ink, m: &Moment) {
    let a = m.t - m.entered;
    if !(0.0..2.4).contains(&a) {
        return;
    }
    let (n, v, spread, big) = match m.entry {
        Grade::White => (90, 15.0, 2.2, 1.0),
        Grade::Clean => (36, 8.0, 1.6, 0.6),
        Grade::Shallow => (12, 3.5, 1.0, 0.3),
    };
    let mut rr = Rng::new((m.entered * 1000.0) as u64);
    let base = m.sea.level(m.entered);
    // the column thrown up where he went in: a sheet of white first, then its drops coming down
    if a < 0.5 {
        let k = a / 0.5;
        let top = base + v * 0.5 * (1.0 - (1.0 - k) * (1.0 - k)) * 0.9;
        let w = 0.5 + 1.2 * big * k;
        ink.limb([LAND - w * 0.3, base], [LAND, top], w * 0.5, WHITE);
        ink.limb(
            [LAND + w * 0.3, base],
            [LAND + 0.2, top * 0.8 + base * 0.2],
            w * 0.4,
            WHITE,
        );
    }
    for _ in 0..n {
        let vy = v * rr.range(0.35, 1.0);
        let vx = rr.range(-spread, spread);
        let late = rr.range(0.0, 0.25);
        let u = a - late;
        if u < 0.0 {
            continue;
        }
        let y = base + vy * u - 0.5 * 9.81 * u * u;
        let x = LAND + vx * u * 1.4;
        if y > base - 0.2 {
            let r = rr.range(0.14, 0.4) * big.max(0.5) * (1.0 - a / 2.4);
            ink.blob([x, y], r, WHITE);
        }
    }
    // the crown of foam that spreads where he went in
    let rad = 0.6 + (2.0 + 2.0 * big) * a.sqrt();
    let fade = (1.0 - a / 2.4) as f32;
    for i in 0..16 {
        let x = LAND - rad + 2.0 * rad * i as f64 / 15.0;
        let hump = 0.35 * big * (1.0 - ((x - LAND) / rad).powi(2)).max(0.0);
        ink.wash(
            [x, surface(m, x)],
            [x, surface(m, x) + hump],
            0.3 + 0.15 * big,
            WHITE,
            0.95 * fade,
        );
    }
}

/// Bubbles rising from the diver under the water; the sand he raised in the shallows.
fn bubbles(ink: &mut Ink, m: &Moment) {
    let a = m.t - m.entered;
    if !(0.0..2.5).contains(&a) {
        return;
    }
    let mut rr = Rng::new((m.entered * 777.0) as u64);
    if m.entry == Grade::Shallow {
        for _ in 0..14 {
            let x = LAND + rr.range(-1.5, 1.5) * (0.3 + a);
            let y = bed(LAND) + rr.range(0.0, 0.8) * a.min(1.0);
            ink.wash([x, y], [x, y], 0.3 + 0.2 * a, [0.62, 0.46, 0.28], 0.6);
        }
        return;
    }
    for _ in 0..18 {
        let born = rr.range(0.0, 1.2);
        let age = a - born;
        if age < 0.0 {
            continue;
        }
        let x = LAND + 0.6 * born + rr.range(-0.4, 0.4) + 0.1 * (age * 8.0).sin();
        let y = m.sea.level(m.entered) - 2.6 * smooth(0.0, 0.7, born) + 1.6 * age;
        if y < surface(m, x) - 0.1 {
            ink.limb([x, y], [x, y], 0.06 + 0.04 * rr.unit(), WHITE);
        }
    }
}

/// One string of flags: from the cliff's top to the pole at the right, sagging, a flag at each place.
fn string(ink: &mut Ink, flags: &[Option<Grade>; DIVES], up: f64, faded: bool, t: f64, gust: f64) {
    let a = [STRING_L[0], STRING_L[1] + up];
    let b = [ink.l.right() - 0.8, STRING_L[1] + up - 1.0];
    // the gust that clears the flags swings the string up and back, dying away
    let g = t - gust;
    let swing = if (0.0..2.5).contains(&g) {
        1.6 * (g * 7.0).sin() * (-g * 1.6).exp()
    } else {
        0.0
    };
    let at = |u: f64| -> [f64; 2] {
        [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u - (2.2 + swing) * 4.0 * u * (1.0 - u),
        ]
    };
    for i in 0..16 {
        let (u0, u1) = (i as f64 / 16.0, (i + 1) as f64 / 16.0);
        ink.stroke(at(u0), at(u1), ink.line * 0.9);
    }
    let colors: [Rgb; DIVES] = [
        [0.95, 0.55, 0.20],
        [0.90, 0.30, 0.45],
        [0.30, 0.62, 0.70],
        [0.97, 0.88, 0.55],
        [0.85, 0.25, 0.20],
    ];
    for (i, f) in flags.iter().enumerate() {
        let u = (i as f64 + 1.0) / (DIVES as f64 + 1.0);
        let top = at(u);
        let sway = 0.08 * (t * 2.0 + i as f64).sin();
        let mut c = colors[i];
        if faded {
            for v in &mut c {
                *v = *v * 0.45 + 0.5;
            }
        }
        match f {
            Some(Grade::White) => flag(ink, top, 1.5, sway, c, !faded),
            Some(Grade::Clean) => flag(ink, top, 0.85, sway, c, false),
            _ => ink.blob([top[0], top[1] - 0.1], 0.08, INK),
        }
    }
}

/// A paper flag (papel picado): a sheet hung from the string, cut with holes.
fn flag(ink: &mut Ink, top: [f64; 2], size: f64, sway: f64, c: Rgb, cut: bool) {
    let w = 1.1 * size;
    let h = 1.5 * size;
    // a square sheet: inked round, then painted in narrow strips so its corners stay square
    let strips = 5;
    let r = w / (2.0 * strips as f64);
    for pass in 0..2 {
        for i in 0..strips {
            let x = top[0] - w * 0.5 + r * (2 * i + 1) as f64;
            let a = [x, top[1] - r];
            let b = [x + sway, top[1] - h + r];
            if pass == 0 {
                ink.limb(a, b, r, c);
            } else {
                ink.paint(a, b, r * 1.05, c);
            }
        }
    }
    // the scalloped foot of the cut paper
    for i in 0..strips {
        let x = top[0] - w * 0.5 + r * (2 * i + 1) as f64 + sway;
        ink.paint([x, top[1] - h], [x, top[1] - h], r, c);
    }
    if cut {
        let sky = [0.99, 0.84, 0.55];
        for (dx, dy) in [
            (-0.15, 0.3),
            (0.15, 0.3),
            (0.0, 0.62),
            (-0.15, 0.95),
            (0.15, 0.95),
        ] {
            ink.blob(
                [top[0] + dx * size + sway * dy, top[1] - dy * size - 0.1],
                0.07 * size,
                sky,
            );
        }
    }
}

/// The flags of the last show, carried off by the gust that clears the string.
fn blown(ink: &mut Ink, m: &Moment) {
    let a = m.t - m.show.gust;
    if !(0.0..2.0).contains(&a) {
        return;
    }
    for (i, f) in m.show.blown.iter().enumerate() {
        if f.is_none() || *f == Some(Grade::Shallow) {
            continue;
        }
        let u = (i as f64 + 1.0) / (DIVES as f64 + 1.0);
        let x0 = STRING_L[0] + (ink.l.right() - STRING_L[0]) * u;
        let p = [
            x0 + 9.0 * a * a + 3.0 * a,
            36.0 - 2.0 * a + 1.5 * (a * 6.0 + i as f64).sin(),
        ];
        let tilt = 0.8 * (a * 5.0 + i as f64).sin();
        ink.limb(p, [p[0] + tilt, p[1] - 0.8], 0.35, [0.92, 0.6, 0.35]);
    }
}

/// The crowd in front, on the rocks across the cove: heads in sombreros, dark against the water, lit at
/// the edge by the sun; their arms go up and their hats go up with a dive into white water.
fn crowd(ink: &mut Ink, m: &Moment) {
    let (l, r) = (ink.l.left(), ink.l.right());
    let n = ((r - l) / 3.4) as usize + 1;
    let a = m.t - m.entered;
    let roar = if (0.0..3.0).contains(&a) && m.entry == Grade::White {
        (1.0 - a / 3.0).max(0.0)
    } else {
        0.0
    };
    let dark: Rgb = [0.28, 0.16, 0.10];
    let mut rr = Rng::new(5);
    for i in 0..n {
        let x = l + 1.0 + (r - l - 1.0) * i as f64 / n as f64 + rr.range(-0.4, 0.4);
        let near = rr.unit();
        let bounce = (roar * (m.t * 9.0 + i as f64).sin().abs() * 0.4)
            + m.cheer * 0.05 * (m.t * 3.0 + i as f64).sin();
        let y = CROWD - 0.6 * near + bounce;
        let s = 2.3 + 0.6 * near;
        ink.rigid = Some([x, y]);
        // a shirt to the bottom of the picture, the neck, the head from behind (they face the cove)
        let shirt: Rgb = [
            [0.95, 0.92, 0.84],
            [0.85, 0.28, 0.20],
            [0.95, 0.92, 0.84],
            [0.45, 0.50, 0.70],
            [0.93, 0.70, 0.35],
        ][i % 5];
        ink.limb([x - 0.1 * s, y - 1.3 * s], [x, y - 5.0], 0.5 * s, shirt);
        ink.limb(
            [x - 0.42 * s, y - 0.95 * s],
            [x + 0.42 * s, y - 0.95 * s],
            0.3 * s,
            shirt,
        );
        ink.paint([x - 0.1 * s, y - 1.3 * s], [x, y - 5.0], 0.5 * s, shirt);
        if roar > 0.05 && i % 2 == 0 {
            let side = if i % 4 == 0 { 1.0 } else { -1.0 };
            ink.limb(
                [x + 0.5 * side * s, y - 1.0 * s],
                [x + 0.85 * side * s, y + 0.7 * s],
                0.13 * s,
                shirt,
            );
            ink.blob([x + 0.85 * side * s, y + 0.75 * s], 0.12 * s, cel::SKIN);
        }
        ink.blob([x, y], 0.4 * s, dark);
        ink.blob([x + 0.38 * s, y - 0.05 * s], 0.08 * s, cel::SKIN);
        let thrown = roar > 0.0 && i % 3 == 1;
        if !thrown {
            sombrero(ink, [x, y + 0.18 * s], s, rr.unit() > 0.4);
        }
        ink.rigid = None;
    }
    // the hats thrown: up and back down
    if roar > 0.0 {
        let k = (m.show.streak as usize).min(4);
        for i in (1..n).step_by(3).take(2 + k) {
            let x = l + 1.0 + (r - l - 1.0) * i as f64 / n as f64;
            let v = 10.0 + 1.5 * (i % 4) as f64;
            let y = CROWD + v * a - 4.9 * a * a + 0.3;
            if y > CROWD {
                ink.rigid = Some([x + 0.6 * a, y]);
                sombrero(ink, [x + 0.6 * a, y], 1.6, i % 2 == 0);
                ink.rigid = None;
            }
        }
    }
}

fn sombrero(ink: &mut Ink, c: [f64; 2], s: f64, light: bool) {
    let col: Rgb = if light {
        [0.97, 0.82, 0.50]
    } else {
        [0.62, 0.36, 0.20]
    };
    let (x, y) = (c[0], c[1]);
    // the crown, a rounded cone with its band, then the wide brim, its edges turned up
    ink.limb([x, y + 0.2 * s], [x, y + 0.48 * s], 0.15 * s, col);
    ink.limb(
        [x - 0.75 * s, y + 0.1 * s],
        [x + 0.75 * s, y + 0.1 * s],
        0.09 * s,
        col,
    );
    ink.limb(
        [x - 0.75 * s, y + 0.12 * s],
        [x - 0.85 * s, y + 0.26 * s],
        0.06 * s,
        col,
    );
    ink.limb(
        [x + 0.75 * s, y + 0.12 * s],
        [x + 0.85 * s, y + 0.26 * s],
        0.06 * s,
        col,
    );
    ink.paint(
        [x - 0.75 * s, y + 0.1 * s],
        [x + 0.75 * s, y + 0.1 * s],
        0.09 * s,
        col,
    );
    ink.paint([x, y + 0.2 * s], [x, y + 0.46 * s], 0.15 * s, col);
    ink.paint(
        [x, y + 0.22 * s],
        [x, y + 0.24 * s],
        0.15 * s,
        [0.80, 0.25, 0.18],
    );
}

/// The cels under the cliff's overlay: the sea, and the diver when he is in it.
pub fn back(ink: &mut Ink, m: &Moment) {
    crests(ink, m);
    gulch(ink, m);
    bubbles(ink, m);
    if let Some((p, tint, true)) = pose(m) {
        cel::diver(ink, &p, tint);
        match m.show.phase {
            Phase::Under {
                grade: Grade::Shallow,
                ..
            } => cel::stars(ink, [LAND, surface(m, LAND) + 0.2], m.t),
            Phase::Up {
                grade: Grade::Shallow,
                ..
            } => cel::stars(ink, [p.at[0], p.at[1] + 0.75 * FIG], m.t),
            _ => {}
        }
    }
}

/// The cels over it: the diver on the ledge or in the air, the splash, the flags, the crowd.
pub fn front(ink: &mut Ink, m: &Moment) {
    string(ink, &m.show.best, BEST_UP, true, m.t, m.show.gust);
    string(ink, &m.show.flags, 0.0, false, m.t, m.show.gust);
    blown(ink, m);
    if let Some((p, tint, false)) = pose(m) {
        cel::diver(ink, &p, tint);
    }
    splash(ink, m);
    crowd(ink, m);
}
