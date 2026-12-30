//! The puppet: a young common basilisk, built as Laverde built his: a figure of his own design and
//! making, its parts joined so the animator can move each between exposures (body, head, the long tail in
//! segments, two hind legs of thigh, shin and the long fringed foot, the small fore legs held up), dressed
//! in card colours. It is posed anew for each exposure from where the run is (`Pose`), and the hand that
//! moves it leaves each part a hair off where it was meant to be.
//!
//! What is the animal's: it runs on its hind legs, body raised, tail out behind as a counterweight, fore
//! legs held up; the fringes of scales on the toes of its hind feet spread on the water; a grown male has
//! the tall crests of head, back and tail. The proportions are ours.

use crate::run::{closes, Foot, Run, Stage};
use crate::set::{card, shade, Hand};
use std::f64::consts::PI;

const SKIN: [f32; 3] = [0.5, 0.42, 0.17];
const BELLY: [f32; 3] = [0.78, 0.72, 0.42];
const STRIPE: [f32; 3] = [0.95, 0.88, 0.6];
const BAND: [f32; 3] = [0.32, 0.26, 0.1];
const EYE: [f32; 3] = [0.98, 0.86, 0.3];
const DARK: [f32; 3] = [0.06, 0.05, 0.04];
/// The feet painted apart, so the left tap and the right are seen: the left (the far leg) orange, the
/// right lime. A puppet's feet painted by its maker; the real fringes are pale.
pub const FEET: [[f32; 3]; 2] = [[0.97, 0.52, 0.16], [0.68, 0.86, 0.22]];
/// A comic strip's drops of sweat, thrown off the head when a step goes wrong.
const SWEAT: [f32; 3] = [0.55, 0.78, 0.96];

/// Where the puppet is posed for one exposure.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub x: f64,
    /// support 0..1
    pub h: f64,
    pub feet: [Foot; 2],
    pub last: usize,
    pub t: f64,
    pub lurch: f64,
    pub adult: bool,
    /// 0 on the near bank, 1 running, 2 under, 3 across
    pub stage: u8,
    /// seconds since the stage began (under and across)
    pub since: f64,
    pub close: f64,
    /// seconds since it left the bank
    pub off: f64,
    /// sweet steps in a row
    pub streak: u32,
    /// when each foot was last caught (screen s)
    pub caught: [f64; 2],
}

impl Pose {
    pub fn of(r: &Run) -> Pose {
        let (stage, since) = match r.stage {
            Stage::Bank => (0, 0.0),
            Stage::Run => (1, 0.0),
            Stage::Under { at, .. } => (2, r.t - at),
            Stage::Across { at } => (3, r.t - at),
        };
        Pose {
            x: r.x,
            h: r.h.clamp(0.0, 1.0),
            feet: r.feet,
            last: r.last,
            t: r.t,
            lurch: r.lurch,
            adult: r.adult(),
            stage,
            since,
            close: closes(r.x),
            off: r.t - r.started,
            streak: r.streak,
            caught: r.caught,
        }
    }
    /// How big the puppet is against the creek.
    pub fn k(&self) -> f64 {
        if self.adult {
            2.1
        } else {
            1.0
        }
    }
}

fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn at(a: [f64; 2], ang: f64, len: f64) -> [f64; 2] {
    [a[0] + ang.cos() * len, a[1] + ang.sin() * len]
}

/// Two-bone reach from `hip` to `goal`: the knee, bent forward.
fn knee(hip: [f64; 2], goal: [f64; 2], l1: f64, l2: f64) -> ([f64; 2], [f64; 2]) {
    let d = [goal[0] - hip[0], goal[1] - hip[1]];
    let len = (d[0] * d[0] + d[1] * d[1])
        .sqrt()
        .clamp(1e-5, (l1 + l2) * 0.999);
    let base = d[1].atan2(d[0]);
    let c = ((l1 * l1 + len * len - l2 * l2) / (2.0 * l1 * len)).clamp(-1.0, 1.0);
    let a = base + c.acos();
    let k = at(hip, a, l1);
    let g = at(hip, base, len);
    (k, g)
}

/// Where a foot's ankle is meant to be, relative to the hip's x and the water, and whether its toes are
/// spread flat (in the water) or curled (coming forward).
fn foot_goal(p: &Pose, f: usize, k: f64) -> ([f64; 2], bool) {
    let foot = p.feet[f];
    if p.stage != 1 {
        let side = if f == 0 { 0.012 } else { -0.008 };
        let (x, y) = match p.stage {
            0 => (p.x - 0.12, 0.03),
            3 => (p.x + 0.1 * (p.since / 1.0).min(1.0), 0.03),
            _ => (p.x, 0.004 * k),
        };
        return ([x + side * k, y], true);
    }
    let drag = p.t - p.caught[f];
    if (0.0..0.35).contains(&drag) {
        // caught: the pocket closed on it and the water holds the foot down and behind
        let a = drag / 0.35;
        return (
            [p.x - (0.02 + 0.05 * a) * k, -0.05 * k * (1.0 - 0.5 * a)],
            true,
        );
    }
    if foot.down {
        // slap at the surface ahead, then the stroke down and back through the water
        let s = foot.stroke;
        ([p.x + (0.022 - 0.05 * s) * k, -0.034 * s * k], true)
    } else {
        // the recovery: up out of the water and forward, toes curled, ready for the next slap
        let other = p.feet[1 - f];
        let r = ((p.t - other.slap) / (0.5 * p.close)).clamp(0.0, 1.0);
        let r = if other.down { r } else { 1.0 };
        let x = p.x + (-0.03 + 0.055 * r) * k;
        let y = (-0.02 + 0.045 * (PI * r * 0.9).sin() + 0.02 * r) * k;
        ([x, y], false)
    }
}

/// One hind leg: thigh, shin and foot; the far one darker.
fn leg(h: &mut Hand, p: &Pose, hip: [f64; 2], f: usize, k: f64, far: bool) {
    let (goal, flat) = foot_goal(p, f, k);
    let (kn, ankle) = knee(hip, goal, 0.034 * k, 0.036 * k);
    let col = if far { shade(SKIN, 0.72) } else { SKIN };
    let paint = shade(FEET[f], if far { 0.86 } else { 1.0 });
    h.piece(hip, kn, 0.0068 * k, col);
    h.piece(kn, ankle, 0.0045 * k, col);
    if flat {
        // the long toes spread, and the fringe of scales along them, in the foot's paint
        let toe = add(ankle, [0.036 * k, -0.002 * k]);
        h.piece(ankle, toe, 0.0042 * k, shade(paint, 0.8));
        h.piece(
            add(ankle, [0.004 * k, -0.0035 * k]),
            add(toe, [0.0, -0.0035 * k]),
            0.0032 * k,
            paint,
        );
    } else {
        let toe = add(ankle, [0.013 * k, -0.015 * k]);
        h.piece(ankle, toe, 0.0042 * k, paint);
    }
}

/// The air the stroke opened behind a foot in the water: a pocket from the surface down to the foot,
/// pinching shut as it closes.
pub fn pockets(h: &mut Hand, p: &Pose) {
    if p.stage != 1 {
        return;
    }
    let k = p.k();
    for f in 0..2 {
        let foot = p.feet[f];
        if foot.pocket <= 0.01 {
            continue;
        }
        let (goal, _) = foot_goal(p, f, k);
        let top = [goal[0] + 0.012 * k, -0.001];
        let low = [goal[0] + 0.014 * k, goal[1] - 0.004 * k];
        let r = 0.013 * k * foot.pocket;
        // in the middle of its window, the pocket at its widest: its rim catches the lamp, gold, and
        // that is when the next foot should come
        let age = p.t - foot.slap;
        let gold = foot.down && f == p.last && age >= 0.5 * p.close && age <= 0.82 * p.close;
        // a curved cavity, not a capsule: a narrow neck at the surface where the foot went in, swelling
        // down and back behind the stroke to its widest at the bottom, and closing from the neck
        let n = 9;
        let closing = foot.pocket < 0.5 && foot.stroke >= 1.0;
        for pass in 0..2 {
            if pass == 0 && !gold {
                continue;
            }
            for i in 0..n {
                let u = i as f64 / (n - 1) as f64;
                let bow = -0.012 * k * (u * std::f64::consts::PI).sin() * foot.pocket;
                let c = [
                    top[0] + (low[0] - top[0]) * u + bow,
                    top[1] + (low[1] - top[1]) * u,
                ];
                let mut w = r * (0.35 + 0.85 * u.powf(0.7)) * (1.0 - 0.25 * u * u);
                if closing && u < 0.5 {
                    // the water meets at the neck first
                    w *= (2.0 * foot.pocket).max(0.0) * (0.4 + 1.2 * u);
                }
                if pass == 0 {
                    h.disc(c, w + 0.0035 * k, card::SUN);
                } else {
                    h.disc(c, w, card::AIR);
                }
            }
        }
    }
}

/// The body's hip, its lean (rad) and how the tail goes, for the stage it's in.
fn stance(p: &Pose, k: f64) -> ([f64; 2], f64, f64) {
    match p.stage {
        0 => ([p.x - 0.12, 0.03 + 0.03 * k], 0.25, 0.0),
        2 => {
            let sink = (p.since / 0.5).min(1.0);
            let y = 0.03 * k * (1.0 - sink) - 0.07 * k * sink;
            ([p.x, y], 0.5 * (1.0 - sink), 1.0)
        }
        3 => {
            let up = (p.since / 1.0).min(1.0);
            let x = p.x + 0.1 * up;
            ([x, 0.03 + 0.035 * k], 0.45, 0.0)
        }
        _ => {
            let bob = (p.t * 18.0).sin() * 0.003;
            let y = (0.032 + 0.034 * p.h + bob - 0.022 * p.lurch) * k;
            ([p.x, y], 0.72 - 0.5 * p.lurch, 0.0)
        }
    }
}

/// The puppet, posed.
pub fn lizard(h: &mut Hand, p: &Pose) {
    let k = p.k();
    let (hip, lean, swim) = stance(p, k);
    let shoulder = at(hip, lean, 0.062 * k);
    // the tail, out behind and a little up, in segments that each lag the last
    let mut q = hip;
    let mut ang = PI - 0.18 * (1.0 - swim) + 0.1;
    let n = 13;
    let wave = if swim > 0.0 { 0.18 } else { 0.05 };
    for i in 0..n {
        let f = i as f64 / n as f64;
        ang += (p.t * 9.0 - i as f64 * 0.7).sin() * wave * f - 0.03 * (1.0 - swim);
        let next = at(q, ang, 0.016 * k);
        let r = (0.0085 * (1.0 - f) + 0.0012) * k;
        let col = if i % 3 == 2 { BAND } else { SKIN };
        h.piece(q, next, r, col);
        if p.adult && i < 5 {
            // the grown male's tail crest
            let up = at(q, ang - PI / 2.0, -0.016 * k * (1.0 - f * 1.5));
            h.piece(q, up, 0.0015 * k, shade(SKIN, 0.85));
        }
        q = next;
    }
    // the far leg behind the body
    if p.stage != 2 {
        leg(h, p, hip, 0, k, true);
    }
    // the body: a hip, a chest, the belly and the pale stripe along the side
    h.piece(hip, shoulder, 0.0165 * k, SKIN);
    // the lamp's light on the puppet's back, up and to the left
    h.piece(
        at(hip, lean + 1.3, 0.007 * k),
        at(shoulder, lean + 1.6, 0.007 * k),
        0.0075 * k,
        shade(SKIN, 1.22),
    );
    h.piece(
        at(hip, lean - 0.4, 0.008 * k),
        at(shoulder, lean - 1.3, 0.006 * k),
        0.0075 * k,
        BELLY,
    );
    h.piece(
        at(hip, lean + 0.3, 0.004 * k),
        at(shoulder, lean + 0.2, 0.002 * k),
        0.0022 * k,
        STRIPE,
    );
    if p.adult {
        // the sail along the back
        for j in 0..7 {
            let f = j as f64 / 6.0;
            let b = at(hip, lean, 0.062 * k * f);
            let tall = 0.022 * k * (1.0 - (2.0 * f - 0.9).powi(2)).max(0.2);
            h.piece(b, at(b, lean + PI / 2.0, tall), 0.002 * k, shade(SKIN, 0.9));
        }
    }
    // the small fore legs, held up and in
    let fore = at(shoulder, lean - 1.9, 0.016 * k);
    h.piece(
        at(shoulder, lean - 1.2, 0.006 * k),
        fore,
        0.0028 * k,
        shade(SKIN, 0.9),
    );
    h.piece(
        fore,
        add(fore, [0.008 * k, 0.004 * k]),
        0.0022 * k,
        shade(SKIN, 0.9),
    );
    head(h, p, shoulder, lean, k);
    if p.stage != 2 {
        leg(h, p, hip, 1, k, false);
    } else {
        // swimming: the hind legs trail
        let back = at(hip, PI + 0.3, 0.05 * k);
        h.piece(hip, back, 0.005 * k, SKIN);
    }
}

fn head(h: &mut Hand, p: &Pose, shoulder: [f64; 2], lean: f64, k: f64) {
    let neck = at(shoulder, lean * 0.5, 0.014 * k);
    let tilt = if p.stage == 1 {
        -0.1 + 0.04 * (p.t * 18.0).cos()
    } else if p.stage == 3 {
        0.25
    } else {
        0.0
    };
    let snout = at(neck, tilt - 0.15, 0.03 * k);
    h.piece(shoulder, neck, 0.0125 * k, SKIN);
    h.piece(neck, snout, 0.0088 * k, SKIN);
    h.piece(
        at(neck, tilt + 1.4, 0.004 * k),
        at(snout, tilt + 1.9, 0.003 * k),
        0.004 * k,
        shade(SKIN, 1.22),
    );
    // the jaw's pale line, the eye with its gold ring, the head's lobe behind
    h.piece(
        at(neck, tilt - 0.9, 0.006 * k),
        at(snout, tilt - 1.4, 0.003 * k),
        0.0022 * k,
        STRIPE,
    );
    let eye = at(neck, tilt + 0.55, 0.008 * k);
    // a step gone wrong: the eye goes wide and the drops of sweat fly, as a comic strip has them
    let fright = p.lurch.clamp(0.0, 1.0);
    h.disc(eye, 0.0042 * k * (1.0 + 0.9 * fright), EYE);
    h.disc(add(eye, [0.0008 * k, 0.0]), 0.0022 * k, DARK);
    if fright > 0.12 {
        let fly = 1.0 - fright;
        for (i, a) in [0.9, 1.5, 2.1].iter().enumerate() {
            let from = at(eye, *a, (0.012 + 0.03 * fly) * k);
            let tail = at(from, *a + PI, 0.006 * k);
            let r = (0.0032 - 0.0004 * i as f64) * k;
            h.piece(tail, from, r * 0.45, SWEAT);
            h.disc(from, r, SWEAT);
        }
    }
    let lobe = if p.adult { 0.034 } else { 0.012 };
    let base = at(neck, tilt + PI * 0.75, 0.006 * k);
    h.piece(
        base,
        at(base, tilt + PI * 0.62, lobe * k),
        0.0035 * k,
        shade(SKIN, 0.92),
    );
}

/// Bubbles from the lizard under the water.
pub fn bubbles(h: &mut Hand, p: &Pose) {
    if p.stage != 2 {
        return;
    }
    let k = p.k();
    for i in 0..6 {
        let ph = (p.since * 0.9 + i as f64 * 0.37).fract();
        let x = p.x + 0.04 * k + 0.01 * (i as f64 * 2.1).sin() - 0.04 * ph;
        let y = -0.07 * k + ph * 0.07 * k;
        if y < -0.005 {
            h.disc([x, y], (0.002 + 0.0015 * (i % 3) as f64) * k, card::AIR);
        }
    }
}

/// Where the camera looks and how close: on the lizard while it runs, a little behind its middle so the
/// whole puppet is in the frame; when a go ends it eases back (as Laverde's crane did) over the place it
/// went under or came out, the trail behind it. The whole crossing is on the strip above (`strip.rs`).
pub fn camera(p: &Pose, size: [f64; 2]) -> (f64, [f64; 2]) {
    let close_w = 0.36 * p.k().sqrt();
    let s_close = size[0] / close_w;
    let s_back = size[0] / (close_w * 1.7);
    let e = match p.stage {
        2 | 3 => smooth(((p.since - 0.5) / 2.2).clamp(0.0, 1.0)),
        _ => 0.0,
    };
    let s = (s_close.ln() * (1.0 - e) + s_back.ln() * e).exp();
    // on the bank the egret is in the picture; the camera catches up with the lizard as it runs off
    let off = smooth((p.off / 0.5).clamp(0.0, 1.0));
    let ahead = 0.04 * p.k().sqrt();
    let follow = match p.stage {
        0 => -0.07,
        1 => -0.07 * (1.0 - off) + (p.x + ahead) * off,
        _ => p.x + ahead,
    };
    let cx = follow - 0.12 * e;
    // the surface sits a little below the middle
    let cy = 0.13 * size[1] / s;
    (s, [cx, cy])
}

fn smooth(x: f64) -> f64 {
    x * x * (3.0 - 2.0 * x)
}

/// The egret on the near bank it is running from: a white card bird on stilt legs. When the lizard leaves
/// the bank its neck shoots out at where it was, and misses.
pub fn egret(h: &mut Hand, p: &Pose) {
    let white = [0.96, 0.96, 0.93];
    let leg = [0.2, 0.18, 0.12];
    let g = 0.62;
    let foot = [-0.25, 0.03];
    let body = [-0.26, 0.03 + 0.3 * g];
    for dx in [-0.015, 0.02] {
        h.piece(
            [foot[0] + dx * g, foot[1]],
            [body[0] + dx * 0.5 * g, body[1] - 0.04 * g],
            0.003 * g,
            leg,
        );
    }
    // the body, a tilted teardrop of card, and the wing's edge
    h.piece(
        [body[0] - 0.07 * g, body[1] + 0.02 * g],
        [body[0] + 0.03 * g, body[1] - 0.01 * g],
        0.045 * g,
        white,
    );
    h.piece(
        [body[0] - 0.09 * g, body[1] + 0.035 * g],
        [body[0], body[1] + 0.02 * g],
        0.02 * g,
        shade(white, 0.9),
    );
    // the neck: folded while it waits, shot out at the lizard's old place when it runs
    let strike = if p.stage == 0 {
        0.0
    } else {
        let a = (p.off / 0.18).clamp(0.0, 1.0);
        let back = ((p.off - 0.5) / 0.6).clamp(0.0, 1.0);
        (a * (1.0 - back)).max(0.0)
    };
    let base = [body[0] + 0.03 * g, body[1] + 0.02 * g];
    let kink = [
        base[0] + (0.03 + 0.1 * strike) * g,
        base[1] + (0.09 - 0.12 * strike) * g,
    ];
    let head = [
        kink[0] + (-0.03 + 0.12 * strike) * g,
        kink[1] + (0.05 - 0.2 * strike) * g,
    ];
    h.piece(base, kink, 0.011 * g, white);
    h.piece(kink, head, 0.009 * g, white);
    h.disc(head, 0.016 * g, white);
    let dir = if strike > 0.5 { -0.9 } else { 0.0 };
    let bill = [
        head[0] + 0.07 * g * f64::cos(dir),
        head[1] + 0.07 * g * f64::sin(dir),
    ];
    h.piece(head, bill, 0.004 * g, [0.93, 0.75, 0.2]);
    h.disc([head[0] + 0.005 * g, head[1] + 0.004 * g], 0.003 * g, DARK);
}
