//! The men of the circle, as one picture of the disc shows each: seated cross-legged facing the lamp,
//! seen from behind (from outside the circle, where you sit), bare backs dark against the firelight, a
//! black-and-white checked cloth round the waist. On their part's count the arms go up toward the fire,
//! fingers spread and shaking; between counts they sway together; at the end of a passage the whole
//! circle's arms go up, and after the cut-off they lie back.

use crate::hand::{Figure, Hand, CARMINE, GAMBOGE, INK, SEPIA, SIENNA, UMBER, VERMILION, WHITE};

/// A man's pose in this picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// arms raised (0 on the knees .. 1 flung up to the fire)
    pub lift: f64,
    /// leaning across (−1..1), the circle's sway
    pub lean: f64,
    /// lying back (0 seated .. 1 flat)
    pub back: f64,
    /// how much the fingers shake (0..1)
    pub shake: f64,
    /// the firelight on him (0..1)
    pub light: f64,
    /// how true his part is kept (0..1): a kept part's men are painted brighter
    pub kept: f64,
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn mixc(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A man's body in this picture: where his shoulders, head, elbows and hands are (his own frame).
struct Body {
    lift: f64,
    back: f64,
    build: f64,
    shoulder: [f64; 2],
    head: [f64; 2],
}

impl Body {
    fn new(p: &Pose, who: u64) -> Body {
        let back = p.back.clamp(0.0, 1.0);
        let lift = p.lift.clamp(0.0, 1.0) * (1.0 - back);
        let lean = p.lean * (1.0 - back);
        let build = 1.0 + 0.08 * (((who * 2654435761) % 97) as f64 / 97.0 - 0.5);
        // lying back, the body swings out toward you: v runs down past the hips
        let up = 1.0 - 2.0 * back;
        // reaching for the fire, the whole body leans in
        let reach = 0.07 * lift;
        Body {
            lift,
            back,
            build,
            shoulder: [lean * 0.22, (0.47 + reach) * up],
            head: [lean * 0.3, (0.66 + reach * 1.3) * up],
        }
    }

    fn sh(&self, side: f64) -> [f64; 2] {
        [
            self.shoulder[0] + side * 0.17 * self.build,
            self.shoulder[1],
        ]
    }

    /// The elbow and hand: on the knees, or up toward the fire; lying back, out along the ground.
    fn arm(&self, side: f64) -> ([f64; 2], [f64; 2]) {
        let s0 = self.sh(side);
        if self.back > 0.5 {
            return (
                [s0[0] + side * 0.2, s0[1] + 0.05],
                [s0[0] + side * 0.42, s0[1] + 0.12],
            );
        }
        let l = self.lift;
        let rest_e = [side * 0.25, 0.28];
        let rest_h = [side * 0.21, 0.1];
        let up_e = [s0[0] + side * 0.13, s0[1] + 0.27];
        let up_h = [s0[0] + side * 0.2, s0[1] + 0.58];
        (
            [mix(rest_e[0], up_e[0], l), mix(rest_e[1], up_e[1], l)],
            [mix(rest_h[0], up_h[0], l), mix(rest_h[1], up_h[1], l)],
        )
    }
}

/// The lap's ends: the cloth wrapped round the hips and crossed knees.
const LAP: [[f64; 2]; 2] = [[-0.27, 0.04], [0.27, 0.04]];

/// The colours of one man in this picture.
#[derive(Clone, Copy)]
struct Tint {
    skin: [f32; 3],
    rim: [f32; 3],
    lit: f32,
}

/// The line first: the whole figure inked as a silhouette a hair larger than its colour.
fn line(h: &mut Hand, f: Figure, b: &Body, w: &dyn Fn(f64) -> f32) {
    let ink = 0.85;
    let o = 0.022;
    let lap = (h.at(f, LAP[0][0], LAP[0][1]), h.at(f, LAP[1][0], LAP[1][1]));
    h.ink(lap.0, lap.1, w(0.075 + o), ink);
    let (s, l, r) = (b.shoulder, b.sh(-1.0), b.sh(1.0));
    h.ink(
        h.at(f, 0.0, 0.1),
        h.at(f, s[0], s[1]),
        w(0.14 * b.build + o),
        ink,
    );
    h.ink(h.at(f, l[0], l[1]), h.at(f, r[0], r[1]), w(0.07 + o), ink);
    for side in [-1.0, 1.0] {
        let (e, hd) = b.arm(side);
        let s0 = b.sh(side);
        h.ink(
            h.at(f, s0[0], s0[1]),
            h.at(f, e[0], e[1]),
            w(0.052 + o),
            ink,
        );
        h.ink(
            h.at(f, e[0], e[1]),
            h.at(f, hd[0], hd[1]),
            w(0.046 + o),
            ink,
        );
    }
    let hp = h.at(f, b.head[0], b.head[1]);
    h.ink(hp, hp, w(0.088 + o), ink);
}

/// The colour, laid by hand a little off the line: the back in shadow (the fire is in front of him),
/// the firelight catching his edges, his hair and the flower some wear behind the ear. Arms at rest hang
/// behind his back as you see him, so they are coloured first and the back over them.
fn colour(h: &mut Hand, f: Figure, b: &Body, w: &dyn Fn(f64) -> f32, tint: Tint, who: u64) {
    h.misregister(1.4);
    let behind = b.lift < 0.45 && b.back < 0.5;
    let arms = |h: &mut Hand| {
        for side in [-1.0, 1.0] {
            let (e, hd) = b.arm(side);
            let s0 = b.sh(side);
            let (p0, p1, p2) = (
                h.at(f, s0[0], s0[1]),
                h.at(f, e[0], e[1]),
                h.at(f, hd[0], hd[1]),
            );
            h.wash(p0, p1, w(0.052), tint.skin, 0.92);
            h.wash(p1, p2, w(0.046), tint.skin, 0.92);
        }
    };
    let (s, l, r) = (b.shoulder, b.sh(-1.0), b.sh(1.0));
    if behind {
        arms(h);
    }
    let (hip, top) = (h.at(f, 0.0, 0.1), h.at(f, s[0], s[1]));
    h.wash(hip, top, w(0.14 * b.build), tint.skin, 0.92);
    let (pl, pr) = (h.at(f, l[0], l[1]), h.at(f, r[0], r[1]));
    h.wash(pl, pr, w(0.07), tint.skin, 0.92);
    if !behind {
        arms(h);
    }
    h.misregister(1.0);
    for side in [-1.0, 1.0] {
        // the light only at the very edge of his back, toward the top
        let a = h.at(f, side * 0.135 * b.build + s[0] * 0.4, 0.26);
        let c = h.at(f, side * 0.15 * b.build + s[0], s[1] - 0.01);
        h.wash(a, c, w(0.012), tint.rim, 0.6 * tint.lit);
        if behind {
            continue;
        }
        let (e, hd) = b.arm(side);
        let s0 = b.sh(side);
        let inner = [e[0] - side * 0.025, e[1]];
        let (p0, p1, p2) = (
            h.at(f, s0[0], s0[1] + 0.02),
            h.at(f, inner[0], inner[1]),
            h.at(f, hd[0], hd[1]),
        );
        h.wash(p0, p1, w(0.014), tint.rim, 0.6 * tint.lit);
        h.wash(p1, p2, w(0.014), tint.rim, 0.7 * tint.lit);
    }
    let (l2, r2) = (
        h.at(f, l[0] * 0.8, l[1] + 0.03),
        h.at(f, r[0] * 0.8, r[1] + 0.03),
    );
    h.wash(l2, r2, w(0.03), tint.rim, 0.28 * tint.lit);
    // the head: the fire's light round its far side, the hair over it
    h.misregister(1.0);
    let toward = if b.back > 0.5 { -1.0 } else { 1.0 };
    let glow = h.at(f, b.head[0], b.head[1] + 0.014 * toward);
    h.blot(glow, w(0.09), tint.rim, 0.55 * tint.lit);
    let hp = h.at(f, b.head[0], b.head[1] - 0.008 * toward);
    h.blot(hp, w(0.084), INK, 0.95);
    if who.is_multiple_of(3) {
        let side = if who.is_multiple_of(2) { 1.0 } else { -1.0 };
        let fl = h.at(f, b.head[0] + side * 0.1, b.head[1] - 0.03);
        h.blot(fl, w(0.026), CARMINE, 0.8);
    }
}

/// The hands: spread, the fingers shaking when they're up.
fn hands(h: &mut Hand, f: Figure, b: &Body, w: &dyn Fn(f64) -> f32, tint: Tint, shake: f64) {
    for side in [-1.0, 1.0] {
        let (e, hd) = b.arm(side);
        let c = h.at(f, hd[0], hd[1]);
        h.blot(c, w(0.034), tint.skin, 0.95);
        if b.lift <= 0.35 && b.back <= 0.5 {
            continue;
        }
        let dir = [hd[0] - e[0], hd[1] - e[1]];
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-6);
        let d = [dir[0] / len, dir[1] / len];
        for k in 0..5 {
            let fan = (k as f64 - 2.0) * 0.32 + side * 0.1;
            let jit = h.rng.signed() * 0.18 * shake;
            let (ca, sa) = ((fan + jit).cos(), (fan + jit).sin());
            let fd = [d[0] * ca - d[1] * sa, d[0] * sa + d[1] * ca];
            let tip = [hd[0] + fd[0] * 0.09, hd[1] + fd[1] * 0.09];
            let a = h.at(f, hd[0], hd[1]);
            let t = h.at(f, tip[0], tip[1]);
            h.ink(a, t, w(0.012), 0.9);
            h.wash(a, t, w(0.008), tint.rim, 0.5 * tint.lit);
        }
    }
}

/// The cloth: white with black checks, the poleng, wrapped round the hips and knees.
fn cloth(h: &mut Hand, f: Figure, w: &dyn Fn(f64) -> f32) {
    h.misregister(1.2);
    let lap = (h.at(f, LAP[0][0], LAP[0][1]), h.at(f, LAP[1][0], LAP[1][1]));
    h.wash(lap.0, lap.1, w(0.075), WHITE, 0.9);
    for (j, v) in [0.0, 0.055].into_iter().enumerate() {
        for k in 0..6 {
            if (k + j) % 2 == 1 {
                continue;
            }
            let u = -0.25 + k as f64 * 0.1;
            let c = h.at(f, u, v + 0.012);
            let d = h.at(f, u + 0.04, v + 0.012);
            h.ink(c, d, w(0.02), 0.8);
        }
    }
    // a band of sepia shadow where the cloth meets the back
    h.wash(
        h.at(f, -0.12, 0.12),
        h.at(f, 0.12, 0.12),
        w(0.022),
        SEPIA,
        0.5,
    );
}

/// One man, `who` choosing his small differences (a flower behind the ear, his build).
pub fn man(h: &mut Hand, f: Figure, p: Pose, who: u64) {
    let b = Body::new(&p, who);
    let tint = Tint {
        skin: mixc(UMBER, SIENNA, (0.35 + 0.4 * p.light) as f32),
        rim: mixc(VERMILION, GAMBOGE, 0.35 + 0.5 * p.light as f32),
        lit: (0.25 + 0.75 * p.light) as f32 * (0.6 + 0.4 * p.kept as f32),
    };
    let unit = (f.s * h.radius) as f32;
    let w = move |l: f64| l as f32 * unit;
    line(h, f, &b, &w);
    colour(h, f, &b, &w, tint, who);
    hands(h, f, &b, &w, tint, p.shake);
    cloth(h, f, &w);
}
