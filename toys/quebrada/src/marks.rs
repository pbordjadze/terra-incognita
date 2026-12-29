//! The score, in the world: the paper flags on the string over the cove (a big cut banner for a dive into
//! white water, a small plain sheet for clean water, the diver's own sandal for the shallows), the best
//! show's paler string above, the gust that clears them, and the crowd on the rocks in front, who throw
//! their hats for white water and slump, hands on their heads, for the shallows.

use crate::cel::{self, Ink, Rgb, INK};
use crate::scene::{smooth, Moment};
use crate::sea::Rng;
use crate::show::{Grade, DIVES};

/// Where the flag strings hang from (the cliff's top and a pole at the right) and how much higher the
/// best show's is.
const STRING_L: [f64; 2] = [-2.6, 37.4];
pub const BEST_UP: f64 = 3.4;
/// The crowd's heads (m).
const CROWD: f64 = -4.1;
/// The flags' paper, one colour a place on the string.
const PAPER: [Rgb; DIVES] = [
    [0.95, 0.55, 0.20],
    [0.90, 0.30, 0.45],
    [0.30, 0.62, 0.70],
    [0.97, 0.88, 0.55],
    [0.85, 0.25, 0.20],
];
const SKY: Rgb = [0.99, 0.84, 0.55];
const LEATHER: Rgb = [0.55, 0.32, 0.17];

/// One string (the show's, or the best show's above it): from the cliff's top to the pole at the right,
/// sagging, a flag at each place; the flag just hung drops onto it.
pub fn string(ink: &mut Ink, m: &Moment, best: bool) {
    let (flags, up) = if best {
        (&m.show.best, BEST_UP)
    } else {
        (&m.show.flags, 0.0)
    };
    let a = [STRING_L[0], STRING_L[1] + up];
    let b = [ink.l.right() - 0.8, STRING_L[1] + up - 1.0];
    // the gust that clears the flags swings the string up and back, dying away
    let g = m.t - m.show.gust;
    let swing = if (0.0..2.5).contains(&g) {
        1.6 * (g * 7.0).sin() * (-g * 1.6).exp()
    } else {
        0.0
    };
    let sag = if best { 1.4 } else { 2.2 };
    let at = |u: f64| -> [f64; 2] {
        [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u - (sag + swing) * 4.0 * u * (1.0 - u),
        ]
    };
    let w = if best { 0.6 } else { 0.9 };
    for i in 0..16 {
        let (u0, u1) = (i as f64 / 16.0, (i + 1) as f64 / 16.0);
        ink.stroke(at(u0), at(u1), ink.line * w);
    }
    // the flag just hung drops onto the string after the held beat, with a bounce
    let since = m.t - m.entered - m.hold;
    for (i, f) in flags.iter().enumerate() {
        let u = (i as f64 + 1.0) / (DIVES as f64 + 1.0);
        let mut top = at(u);
        let fresh = !best && i == m.show.diver && f.is_some() && since < 0.6;
        if fresh {
            if since < 0.0 {
                continue;
            }
            let k = smooth(0.0, 0.25, since);
            top[1] += 3.0 * (1.0 - k) - 0.5 * (since * 18.0).sin() * (-since * 5.0).exp() * k;
        }
        let sway = 0.08 * (m.t * 2.0 + i as f64).sin();
        let mut c = PAPER[i];
        if best {
            for v in &mut c {
                *v = *v * 0.4 + 0.55;
            }
        }
        let small = if best { 0.6 } else { 1.0 };
        match f {
            Some(Grade::White) => banner(ink, top, 2.3 * small, sway, c, !best),
            Some(Grade::Clean) => {
                sheet(ink, top, 0.75 * small, sway, c);
            }
            Some(Grade::Shallow) => sandal(ink, top, 1.5 * small, m.t + i as f64),
            None => ink.blob([top[0], top[1] - 0.1], 0.08, INK),
        }
    }
}

/// A plain square of paper, inked round and painted in narrow strips so its corners stay square.
fn sheet(ink: &mut Ink, top: [f64; 2], size: f64, sway: f64, c: Rgb) -> (f64, f64) {
    let w = 1.1 * size;
    let h = 1.4 * size;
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
    (w, h)
}

/// The big flag for white water: papel picado, a long sheet with a scalloped foot and one big sun cut
/// out of it, the sky showing through.
fn banner(ink: &mut Ink, top: [f64; 2], size: f64, sway: f64, c: Rgb, cut: bool) {
    let (w, h) = sheet(ink, top, size, sway, c);
    let strips = 5;
    let r = w / (2.0 * strips as f64);
    for i in 0..strips {
        let x = top[0] - w * 0.5 + r * (2 * i + 1) as f64 + sway;
        ink.limb([x, top[1] - h], [x, top[1] - h], r, c);
        ink.paint([x, top[1] - h + r], [x, top[1] - h + r], r * 1.05, c);
    }
    if cut {
        // a sun: a round hole and its rays, cut with a chisel through the stack of paper
        let o = [top[0] + sway * 0.5, top[1] - h * 0.5];
        ink.blob(o, 0.2 * size, SKY);
        for k in 0..8 {
            let a = k as f64 * std::f64::consts::FRAC_PI_4;
            let (s, co) = a.sin_cos();
            let p = [o[0] + co * 0.33 * size, o[1] + s * 0.33 * size];
            ink.paint(p, p, 0.05 * size, SKY);
        }
    }
}

/// The diver's sandal, knocked off on the rocks and hung on the string for the shallows.
fn sandal(ink: &mut Ink, top: [f64; 2], size: f64, t: f64) {
    let sw = 0.25 * (t * 1.7).sin();
    let a = [top[0], top[1] - 0.15];
    let b = [top[0] + sw, top[1] - 1.1 * size];
    ink.stroke(a, [b[0], b[1] + 0.25 * size], ink.line * 0.7);
    ink.limb(
        [b[0] - 0.05, b[1] + 0.1],
        [b[0] + sw * 0.3, b[1] - 0.55 * size],
        0.17 * size,
        LEATHER,
    );
    ink.paint(
        [b[0], b[1] - 0.05],
        [b[0] + 0.12, b[1] - 0.2 * size],
        0.06 * size,
        [0.30, 0.17, 0.09],
    );
}

/// The flags of the last show, carried off by the gust that clears the string.
pub fn blown(ink: &mut Ink, m: &Moment) {
    let a = m.t - m.show.gust;
    if !(0.0..2.0).contains(&a) {
        return;
    }
    for (i, f) in m.show.blown.iter().enumerate() {
        let Some(g) = f else { continue };
        let u = (i as f64 + 1.0) / (DIVES as f64 + 1.0);
        let x0 = STRING_L[0] + (ink.l.right() - STRING_L[0]) * u;
        let p = [
            x0 + 9.0 * a * a + 3.0 * a,
            36.0 - 2.0 * a + 1.5 * (a * 6.0 + i as f64).sin(),
        ];
        let tilt = 0.8 * (a * 5.0 + i as f64).sin();
        let r = match g {
            Grade::White => 0.7,
            Grade::Clean => 0.35,
            Grade::Shallow => 0.18,
        };
        let c = if *g == Grade::Shallow {
            LEATHER
        } else {
            PAPER[i]
        };
        ink.limb(p, [p[0] + tilt, p[1] - 2.2 * r], r, c);
    }
}

/// How the crowd feels about the last entry, and how much is left of it (0..1).
fn mood(m: &Moment) -> (f64, f64) {
    let a = m.t - m.entered;
    if !(0.0..3.0).contains(&a) {
        return (0.0, 0.0);
    }
    let left = 1.0 - a / 3.0;
    match m.entry {
        Grade::White => (left, 0.0),
        Grade::Clean => (0.35 * left, 0.0),
        Grade::Shallow => (0.0, smooth(0.0, 0.25, a) * smooth(3.0, 2.2, a)),
    }
}

/// The crowd in front, on the rocks across the cove: heads in sombreros, dark against the water; arms
/// and hats up for white water, a few arms for clean, heads down and hands on them for the shallows.
pub fn crowd(ink: &mut Ink, m: &Moment) {
    let (l, r) = (ink.l.left(), ink.l.right());
    let n = ((r - l) / 3.4) as usize + 1;
    let (roar, slump) = mood(m);
    let mut rr = Rng::new(5);
    for i in 0..n {
        let x = l + 1.0 + (r - l - 1.0) * i as f64 / n as f64 + rr.range(-0.4, 0.4);
        let near = rr.unit();
        let bounce = (roar * (m.t * 9.0 + i as f64).sin().abs() * 0.4)
            + m.cheer * 0.05 * (m.t * 3.0 + i as f64).sin()
            - slump * (0.3 + 0.08 * (m.t * 3.0 + i as f64).sin());
        let y = CROWD - 0.6 * near + bounce;
        let s = 2.3 + 0.6 * near;
        let light = rr.unit() > 0.4;
        let arms = if slump > 0.1 {
            Arms::OnHead
        } else if roar > 0.05 && (roar > 0.5 || i.is_multiple_of(3)) && i.is_multiple_of(2) {
            Arms::Up
        } else {
            Arms::Down
        };
        let thrown = roar > 0.5 && i % 3 == 1;
        person(ink, [x, y], s, i, arms, !thrown, light);
    }
    // the hats thrown: up and back down
    if roar > 0.5 {
        let a = m.t - m.entered;
        let k = (m.show.streak as usize).min(4);
        for i in (1..n).step_by(3).take(2 + k) {
            let x = l + 1.0 + (r - l - 1.0) * i as f64 / n as f64;
            let v = 10.0 + 1.5 * (i % 4) as f64;
            let y = CROWD + v * a - 4.9 * a * a + 0.3;
            if y > CROWD {
                ink.rigid = Some([x + 0.6 * a, y]);
                sombrero(ink, [x + 0.6 * a, y], 1.6, i.is_multiple_of(2));
                ink.rigid = None;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Arms {
    Down,
    Up,
    OnHead,
}

/// One of the crowd, from behind: a shirt to the bottom of the picture, the head, the hat.
fn person(ink: &mut Ink, at: [f64; 2], s: f64, i: usize, arms: Arms, hat: bool, light: bool) {
    let [x, y] = at;
    let dark: Rgb = [0.28, 0.16, 0.10];
    ink.rigid = Some(at);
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
    let side = if i.is_multiple_of(4) { 1.0 } else { -1.0 };
    if arms == Arms::Up {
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
    if hat {
        sombrero(ink, [x, y + 0.18 * s], s, light);
    }
    if arms == Arms::OnHead {
        // both hands to the face: the crowd's oof
        for k in [-1.0, 1.0] {
            let hand = [x + 0.4 * k * s, y - 0.15 * s];
            ink.limb([x + 0.5 * k * s, y - 0.95 * s], hand, 0.12 * s, shirt);
            ink.blob(hand, 0.12 * s, cel::SKIN);
        }
    }
    ink.rigid = None;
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
    for k in [-1.0, 1.0] {
        ink.limb(
            [x + 0.75 * k * s, y + 0.12 * s],
            [x + 0.85 * k * s, y + 0.26 * s],
            0.06 * s,
            col,
        );
    }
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
