//! The two painted players on the floor, as the duck box's painter showed bells being played: a figure in
//! a long robe holding a long pole, its tip struck against the bell. The one on the left takes the bells on
//! the left half of the rack, the one on the right the rest. Each sees its next strike coming (the round
//! sends them ahead) and draws the pole back and swings it in to land on the beat, then lifts it home.

use crate::bells::Rack;
use crate::picture::{brush, px, tint, BLACK, RED, YELLOW};
use toy_kit::paint::Painter;

/// How long before its strike a player begins the swing, and how long the pole takes to come home after.
const WIND: f64 = 0.32;
const HOME: f64 = 0.5;

/// A player's stance: where its feet are, how tall it stands, which way it faces (1 right, −1 left).
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    pub feet: [f64; 2],
    pub tall: f64,
    pub face: f64,
}

pub fn stances(rack: &Rack) -> [Stance; 2] {
    let [w, h] = rack.size;
    let floor = rack.floor();
    let feet_y = h - (h * 0.03).clamp(4.0, 30.0);
    let tall = ((feet_y - floor) * 0.92).min(w * 0.42).max(10.0);
    [
        Stance {
            feet: [w * 0.15, feet_y],
            tall,
            face: 1.0,
        },
        Stance {
            feet: [w * 0.85, feet_y],
            tall,
            face: -1.0,
        },
    ]
}

/// Where a player's hands hold the pole, and where its tip rests when not striking.
fn hands(s: &Stance, lean: f64) -> [f64; 2] {
    [
        s.feet[0] + s.face * s.tall * (0.13 + lean * 0.06),
        s.feet[1] - s.tall * 0.62,
    ]
}
fn rest_tip(s: &Stance, t: f64) -> [f64; 2] {
    let sway = (t * 0.9 + s.face).sin() * 0.04;
    let h = hands(s, 0.0);
    [
        h[0] + s.face * s.tall * (0.30 + sway),
        h[1] - s.tall * (1.05 - sway),
    ]
}

fn mix(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}
fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The pole's tip and the body's lean (0..1) at `t`, given the player's next strike (time, point) and its
/// last.
pub fn pose(
    s: &Stance,
    t: f64,
    next: Option<(f64, [f64; 2])>,
    last: Option<(f64, [f64; 2])>,
) -> ([f64; 2], f64) {
    let rest = rest_tip(s, t);
    if let Some((at, p)) = next {
        let u = 1.0 - (at - t) / WIND;
        if (0.0..=1.0).contains(&u) {
            // drawn back a little first, then in to the bell, on the beat
            let back = mix(
                rest,
                [rest[0] - s.face * s.tall * 0.2, rest[1] + s.tall * 0.2],
                1.0,
            );
            let tip = if u < 0.35 {
                mix(rest, back, ease(u / 0.35))
            } else {
                mix(back, p, ease((u - 0.35) / 0.65).powf(1.6))
            };
            return (tip, ease(u));
        }
    }
    if let Some((at, p)) = last {
        let u = (t - at) / HOME;
        if (0.0..1.0).contains(&u) {
            // a moment on the bell, then home
            let v = ease((u - 0.12) / 0.88);
            return (mix(p, rest, v), 1.0 - v);
        }
    }
    (rest, 0.0)
}

/// A player standing aside for a person's answer: the pole lowered, its tip on the floor in front, the
/// body upright. After a strike the pole comes down from the bell first.
pub fn lowered(s: &Stance, t: f64, last: Option<(f64, [f64; 2])>) -> ([f64; 2], f64) {
    let down = [
        s.feet[0] + s.face * s.tall * 0.62,
        s.feet[1] - s.tall * 0.04,
    ];
    if let Some((at, p)) = last {
        let u = (t - at) / (HOME * 1.4);
        if (0.0..1.0).contains(&u) {
            let v = ease((u - 0.1) / 0.9);
            return (mix(p, down, v), 1.0 - v);
        }
    }
    (down, 0.0)
}

/// A player, painted: robe laid in strokes, belt and hem in yellow, the head with its cap, the arms to
/// the pole, and the pole to its tip.
pub fn paint(pa: &mut Painter, s: &Stance, tip: [f64; 2], lean: f64, nod: f64, ppp: f64, k: u32) {
    let [fx, fy] = s.feet;
    let t = s.tall;
    let lean_x = s.face * lean * t * 0.05;
    let shoulder = [fx + lean_x, fy - t * 0.74];
    // the robe: from the shoulders, widening to the hem, laid across in strokes
    let rows = 14;
    for r in 0..rows {
        let v = r as f64 / (rows - 1) as f64;
        let y = shoulder[1] + (fy - shoulder[1]) * v;
        let cx = shoulder[0] + (fx - shoulder[0]) * v - s.face * t * 0.03 * v;
        let half = t * (0.08 + 0.12 * v.powf(1.3));
        pa.line(
            px([cx - half, y], ppp),
            px([cx + half, y], ppp),
            ((fy - shoulder[1]) / rows as f64 * 0.8 * ppp) as f32,
            (0.8 * ppp) as f32,
            tint(RED, k * 41 + r, 0.2, 1.0),
        );
    }
    // the sleeves' and robe's yellow: the belt, the hem, the collar
    let belt_y = shoulder[1] + (fy - shoulder[1]) * 0.32;
    let bx = shoulder[0] + (fx - shoulder[0]) * 0.32;
    let bw = t * (0.08 + 0.12 * 0.32f64.powf(1.3));
    brush(
        pa,
        &[[bx - bw, belt_y], [bx + bw, belt_y]],
        0.6,
        1.2,
        ppp,
        YELLOW,
    );
    let hw = t * 0.20;
    let hx = fx - s.face * t * 0.03;
    brush(
        pa,
        &[[hx - hw, fy - 1.0], [hx, fy + 0.5], [hx + hw, fy - 1.0]],
        0.7,
        1.3,
        ppp,
        YELLOW,
    );
    // the head and its cap, turned to the bells
    let head = [
        shoulder[0] + s.face * t * (0.02 + 0.025 * nod),
        shoulder[1] - t * (0.11 - 0.03 * nod),
    ];
    let hr = t * 0.065;
    pa.disc(px(head, ppp), (hr * ppp) as f32, (0.8 * ppp) as f32, RED);
    pa.disc(
        px([head[0] + s.face * hr * 0.45, head[1] - hr * 0.1], ppp),
        (hr * 0.18 * ppp) as f32,
        (0.5 * ppp) as f32,
        BLACK,
    );
    brush(
        pa,
        &[
            [head[0] - s.face * hr * 0.9, head[1] - hr * 0.6],
            [head[0], head[1] - hr * 1.25],
            [head[0] - s.face * hr * 1.6, head[1] - hr * 1.7],
        ],
        0.5,
        1.0,
        ppp,
        YELLOW,
    );
    // the arms to the hands, and the pole through them to its tip
    let hand = hands(s, lean);
    let d = [tip[0] - hand[0], tip[1] - hand[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let butt = [hand[0] - d[0] / l * t * 0.25, hand[1] - d[1] / l * t * 0.25];
    // the arms: from the shoulder down and forward to each hand on the pole, bent at the elbow
    let reach = [hand[0] + d[0] / l * t * 0.12, hand[1] + d[1] / l * t * 0.12];
    for (j, grip) in [hand, reach].into_iter().enumerate() {
        let elbow = [
            (shoulder[0] + grip[0]) * 0.5 - s.face * t * 0.02,
            (shoulder[1] + grip[1]) * 0.5 + t * (0.07 + 0.02 * j as f64),
        ];
        brush(
            pa,
            &[shoulder, elbow, grip],
            0.9,
            1.5,
            ppp,
            tint(RED, k * 7 + j as u32, 0.25, 1.0),
        );
        pa.disc(
            px(grip, ppp),
            (t * 0.025 * ppp) as f32,
            (0.6 * ppp) as f32,
            RED,
        );
    }
    brush(pa, &[butt, tip], 0.8, 1.3, ppp, YELLOW);
}
