//! What is on the cels each drawing: the swell coming in from far out and the rocks and water of the
//! gulch (`cove.rs`), the diver in his pose, the splash, and the flags and the crowd (`marks.rs`). Two
//! levels, as a cartoon's camera stand held them: the sea's cels under the cliff's overlay (`back`), and
//! the diver, spray, flags and crowd over it (`front`).

use crate::cel::{self, Ink, Pose, Rgb, FIG, WHITE};
use crate::cove;
use crate::marks;
use crate::sea::{self, Rng, Sea};
use crate::show::{self, Grade, Phase, Show, DIVES, EDGE, LAND};
use std::f64::consts::PI;

pub const WATER: Rgb = [0.10, 0.34, 0.44];
const WATER_TOP: Rgb = [0.30, 0.62, 0.66];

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
    /// how long the entry's first drawing is held (s)
    pub hold: f64,
    /// the crowd's excitement (0..1)
    pub cheer: f64,
    /// the fisherman's boat: how far out (m), and whether he is rowing to a new mooring
    pub boat: f64,
    pub rowing: f64,
}

/// The water's surface over the gulch at `x` (m).
pub fn surface(m: &Moment, x: f64) -> f64 {
    let t = m.t;
    let level = m.sea.level(t);
    let churn = m.sea.churn(t);
    let mut y = level + churn * 0.9 * (-(x.max(0.0)) / 5.0).exp();
    y += 0.08 * (1.3 * x - 2.0 * t).sin() + 0.05 * (2.9 * x + 3.1 * t).sin();
    // a surge's front rolling in from the mouth stands up as it comes
    if m.sea.on[sea::FILLS] {
        for w in &m.sea.waves {
            let u = t - w.at;
            if (-1.2..0.15).contains(&u) && w.lift >= 1.0 {
                let front = cove::SURGE_FROM * (-u / 1.2).max(0.0);
                let k = (x - front - 0.8) / 1.4;
                y += 0.45 * (w.lift / 3.6) * (-k * k).exp();
            }
        }
    }
    let a = t - m.entered;
    if (0.0..3.0).contains(&a) {
        let r = (x - LAND).abs();
        y += 0.3 * (-a * 1.4).exp() * (6.0 * r - 9.0 * a).cos() * (-(r - 2.5 * a).powi(2)).exp();
    }
    y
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
        Phase::Under { since, grade } => Some(under(t - since, m.sea.level(since), grade, p)),
        Phase::Up {
            since,
            grade: Grade::Shallow,
        } => Some((dazed(t - since, m), 0.0, false)),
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

/// Under the water: head first into the sand for the shallows, legs up and kicking; else down into the
/// deep and turning to come up.
fn under(a: f64, level: f64, grade: Grade, mut p: Pose) -> (Pose, f32, bool) {
    p.torches = false;
    if grade == Grade::Shallow {
        p.turn = PI;
        p.at = [LAND, bed(LAND) + 1.0 * FIG];
        p.step = (a * 14.0).sin() * 0.5;
        p.arms = PI * 0.95;
        (p, 0.0, true)
    } else {
        let deep = (level + sea::FLOOR - 0.6).max(1.0);
        let k = smooth(0.0, 0.7, a);
        p.turn = PI * (1.0 - 0.9 * smooth(0.5, 1.3, a));
        p.arms = PI * 0.95;
        p.at = [LAND + 0.6 * a, level - deep * k + 0.6 * FIG * (1.0 - k)];
        (p, 0.55 + 0.25 * k as f32, true)
    }
}

/// After the shallows: he pulls his head out of the sand, hauls himself onto the rock beside the
/// landing (never through it) and sits there dazed, arms hanging, stars round his head, then slides off.
fn dazed(a: f64, m: &Moment) -> Pose {
    let (rx, rtop) = cove::SEAT;
    let k = smooth(0.0, 0.35, a);
    let off = smooth(show::UP - 0.25, show::UP, a);
    let from = [LAND + 0.4, m.sea.level(m.t) + 0.3 * FIG];
    let seat = [rx, rtop + 0.18 * FIG];
    Pose {
        at: [
            from[0] + (seat[0] - from[0]) * k + 1.5 * off,
            from[1] + (seat[1] - from[1]) * k + 0.6 * (PI * k).sin() - 1.2 * off,
        ],
        // slumped forward, knees up, arms hanging between them
        turn: 0.28 - 0.25 * (1.0 - k),
        arms: 0.22 + 0.5 * (1.0 - k),
        bend: 1.1 * k,
        step: 0.0,
        flail: 0.0,
        phase: 0.0,
        torches: false,
        arch: 0.0,
    }
}

pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The splash: a column of white water for a dive into the surge, a crown for a clean one, a little
/// slap and a puff of sand for the shallows.
fn splash(ink: &mut Ink, m: &Moment) {
    // it rises after the held beat
    let a = m.t - m.entered - m.hold;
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

/// The cels under the cliff's overlay: the sea, and the diver when he is in it.
pub fn back(ink: &mut Ink, m: &Moment) {
    cove::swell(ink, m);
    cove::rocks(ink);
    gulch(ink, m);
    cove::bores(ink, m);
    bubbles(ink, m);
    if let Some((p, tint, true)) = pose(m) {
        cel::diver(ink, &p, tint);
        match m.show.phase {
            Phase::Under {
                grade: Grade::Shallow,
                ..
            } => cel::stars(ink, [LAND, surface(m, LAND) + 0.2], m.t),
            _ => {}
        }
    }
}

/// The cels over it: the diver on the ledge or in the air, the splash, the flags, the crowd.
pub fn front(ink: &mut Ink, m: &Moment) {
    marks::string(ink, m, true);
    marks::string(ink, m, false);
    marks::blown(ink, m);
    if let Some((p, tint, false)) = pose(m) {
        cel::diver(ink, &p, tint);
        if let Phase::Up {
            grade: Grade::Shallow,
            ..
        } = m.show.phase
        {
            let head = [p.at[0] + 0.7 * FIG * p.turn.sin(), p.at[1] + 0.75 * FIG];
            cel::stars(ink, head, m.t);
        }
    }
    splash(ink, m);
    cove::impact(ink, m);
    marks::crowd(ink, m);
}
