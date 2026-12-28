//! What is on the sheet: the plaza at Palo seen from high over the crowd, as a cartoonist draws a fiesta.
//! The ground is a plane (x across, z away from us, metres), heights y up; `v` puts a point of it on the
//! sheet, looking down at it a little from above, so the far side is higher on the page and smaller.
//! Everything is drawn here in pencil strokes (`pencil.rs`), a new drawing every frame.

use crate::dance::Side;
use crate::figure::{self, Hair};
use crate::pencil::Pencil;
use std::f64::consts::{PI, TAU};

/// How much the ground foreshortens seen from above (1 straight down, 0 edge on).
pub const K: f64 = 0.85;
/// The poles' half-length (m), how far apart they lie open (m, centre to centre).
pub const POLE: f64 = 1.85;
pub const GAP: f64 = 0.66;
/// Where the dancer stands out beside the poles (m from between them).
pub const OUT: f64 = 0.88;

/// The point (x, y, z) of the plaza on the sheet (sheet metres, y up).
pub fn v(x: f64, y: f64, z: f64) -> [f64; 2] {
    let p = depth(z);
    [x * p, (z * K + y) * p]
}

/// How much nearer things are drawn larger.
pub fn depth(z: f64) -> f64 {
    1.0 / (1.0 + 0.075 * z)
}

/// What moves, as this drawing shows it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// the poles: how open (1 apart) and how high (0..1)
    pub open: f64,
    pub lift: f64,
    /// the dancer: across (−1..1), how high in her hop (0..1), the foot she's on (true: left)
    pub x: f64,
    pub up: f64,
    pub left_foot: bool,
    /// caught: how long since (s), or negative
    pub caught: f64,
    /// the crowd's cheer (0..1) and the beat's pulse (0..1, 1 on a strike)
    pub cheer: f64,
    pub pulse: f64,
    /// the one hidden in the crowd waves (0..1)
    pub wave: f64,
    /// the poles at rest on the ground
    pub resting: bool,
    /// a perfect step's landing marks (1 just landed, fading to 0)
    pub spark: f64,
    /// which way she's hopping, as much as she is (−1 left .. 1 right)
    pub travel: f64,
    /// any step's dust (1 just landed, fading to 0)
    pub dust: f64,
}

/// The two bamboo poles and their blocks.
pub fn poles(p: &mut Pencil, pose: &Pose) {
    let half = GAP * 0.5 * pose.open.clamp(0.0, 1.0) + 0.06;
    let lift = pose.lift * 0.09;
    // the blocks of wood they're struck on, under each end
    for z in [-POLE + 0.12, POLE - 0.12] {
        let (a, b) = (v(-0.62, 0.0, z - 0.09), v(0.62, 0.0, z + 0.09));
        p.line([a[0], a[1]], [b[0], a[1]], 1.0, 0.8);
        p.line([a[0], b[1]], [b[0], b[1]], 1.0, 0.8);
        p.line([a[0], a[1]], [a[0], b[1] + 0.04], 1.0, 0.8);
        p.line([b[0], a[1]], [b[0], b[1] + 0.04], 1.0, 0.8);
        p.hatch(
            [a[0], a[1]],
            [b[0], b[1]],
            0.9,
            5.0,
            0.6,
            &|_| true,
            &|_| 0.45,
        );
    }
    for s in [-1.0, 1.0] {
        let x = s * half;
        let r = 0.06;
        // the pole: a tube, its two edges, its nodes a hand's span apart, its shade underneath
        let (a0, a1) = (v(x - r, lift + 0.07, -POLE), v(x - r, lift + 0.07, POLE));
        let (b0, b1) = (v(x + r, lift + 0.02, -POLE), v(x + r, lift + 0.02, POLE));
        p.line(a0, a1, 1.5, 1.0);
        p.line(b0, b1, 1.5, 1.0);
        let mut z = -POLE + 0.16;
        while z < POLE {
            // a node: the culm's ring, a short double tick across it
            for dz in [0.0, 0.035] {
                p.line(
                    v(x - r * 0.9, lift + 0.07, z + dz),
                    v(x + r * 0.9, lift + 0.02, z + dz),
                    0.8,
                    0.8,
                );
            }
            z += 0.55;
        }
        let lo = v(x + r, lift + 0.02, -POLE);
        let hi = v(x + r * 0.2, lift + 0.07, POLE);
        p.hatch(
            [lo[0].min(hi[0]), lo[1]],
            [lo[0].max(hi[0]) + 0.01, hi[1]],
            -1.2,
            3.5,
            0.6,
            &|_| true,
            &|_| 0.5,
        );
        // its shadow on the ground when it's lifted
        if lift > 0.01 {
            p.line(v(x + 0.06, 0.0, -POLE), v(x + 0.06, 0.0, POLE), 0.8, 0.25);
        }
    }
    // on the clap: the strike's lines, as a cartoonist marks one
    if pose.pulse > 0.3 && pose.open < 0.2 {
        for k in 0..4 {
            let a = 0.5 + k as f64 * 0.7;
            let c = v(0.0, 0.1, POLE - 0.25 - k as f64 * 0.9);
            let r0 = 0.12;
            let r1 = 0.12 + 0.14 * pose.pulse;
            p.line(
                [c[0] + r0 * a.cos(), c[1] + r0 * a.sin()],
                [c[0] + r1 * a.cos(), c[1] + r1 * a.sin()],
                1.0,
                0.8,
            );
        }
    }
}

/// A clapper kneeling at one end of the poles (`far`: the end away from us, facing us), a hand on each.
pub fn clapper(p: &mut Pencil, pose: &Pose, far: bool, seed: u64) {
    let z = if far { POLE + 0.16 } else { -POLE - 0.3 };
    let end = if far { POLE - 0.08 } else { -POLE + 0.08 };
    let half = GAP * 0.5 * pose.open.clamp(0.0, 1.0) + 0.06;
    let lift = pose.lift * 0.09;
    let base = v(0.0, 0.0, z);
    let s = depth(z);
    let laugh = if pose.caught >= 0.0 { 1.0 } else { 0.0 };
    // kneeling, sitting back on his heels, bent forward a little with each lift
    let hip = [base[0], base[1] + 0.36 * s];
    let sh = [
        base[0],
        base[1] + (if far { 0.62 } else { 0.8 } - 0.05 * pose.lift) * s,
    ];
    let head_c = [sh[0], sh[1] + 0.25 * s + 0.03 * laugh * s];
    let w = 0.22 * s;
    // his knees, spread on the ground toward the poles
    let toward = if far { -1.0 } else { 1.0 };
    // (the far one's knees are hidden behind the poles' ends and his own body)
    for side in [-1.0, 1.0].into_iter().filter(|_| !far) {
        let knee = [
            base[0] + side * 0.3 * s,
            base[1] + toward * 0.12 * s + 0.05 * s,
        ];
        figure::leg(
            p,
            [hip[0] + side * 0.1 * s, hip[1]],
            [knee[0], knee[1] + 0.12 * s],
            knee,
            side,
            0.05 * s,
        );
    }
    figure::torso(p, sh, hip, w, if far { 1 } else { 2 }, seed, far);
    for side in [-1.0, 1.0] {
        let hand = v(side * half, lift + 0.08, end);
        let a = [sh[0] + side * w * 0.9, sh[1] - 0.05 * s];
        let e = [
            (a[0] + hand[0]) * 0.5 + side * 0.1 * s,
            (a[1] + hand[1]) * 0.5 + 0.04 * s,
        ];
        figure::arm(p, a, e, hand, 0.045 * s);
    }
    figure::head(
        p,
        head_c,
        0.15 * s,
        figure::Head {
            hair: Hair::Hat,
            front: far,
            laugh,
            glasses: false,
            look: 0.0,
        },
    );
}

/// The dancer: a girl in a patadyong and a kerchief, barefoot, holding her skirt out; caught, she hops
/// on one foot and holds the other.
pub fn dancer(p: &mut Pencil, pose: &Pose) {
    let x = pose.x * OUT;
    let caught = pose.caught >= 0.0;
    let bounce = if caught {
        (pose.caught * TAU * 2.4).sin().abs() * 0.1
    } else {
        pose.up * (0.22 + 0.12 * pose.travel.abs().min(1.0) / pose.up.max(0.05))
    };
    let base = v(x, bounce, 0.0);
    let ground = v(x, 0.0, 0.0);
    // her shadow on the ground, smaller the higher she is
    let sh_r = 0.26 * (1.0 - 0.35 * pose.up);
    p.hatch(
        [ground[0] - sh_r, ground[1] - 0.06],
        [ground[0] + sh_r, ground[1] + 0.06],
        0.2,
        3.0,
        0.7,
        &|q| ((q[0] - ground[0]) / sh_r).powi(2) + ((q[1] - ground[1]) / 0.06).powi(2) < 1.0,
        &|_| 0.4,
    );
    // she leans into the way she's hopping, and her skirt swings behind
    let lean = 0.11 * pose.travel;
    let waist = [base[0] + lean * 0.4, base[1] + 0.9];
    let sh = [base[0] + lean, base[1] + 1.2];
    let head_c = [base[0] + lean * 1.25, base[1] + 1.43];
    let hem = base[1] + 0.4 + 0.04 * pose.up;
    let down = if pose.left_foot { -1.0 } else { 1.0 };
    let lift = 0.12 + 0.22 * pose.up + if caught { 0.3 } else { 0.0 };
    let b = Body {
        base,
        waist,
        sh,
        hem,
        down,
        lift,
        hw: 0.27 + 0.05 + 0.14 * pose.up,
        swing: -0.08 * pose.travel,
        up: pose.up,
    };
    legs(p, &b);
    skirt(p, &b, pose);
    top(p, &b, pose);
    face_and_marks(p, &b, pose, head_c, x);
}

/// Where the dancer's body is in this drawing.
struct Body {
    base: [f64; 2],
    waist: [f64; 2],
    sh: [f64; 2],
    hem: f64,
    /// the foot she's on (−1 left, 1 right), how high the other is lifted
    down: f64,
    lift: f64,
    /// the skirt's half-width at the hem, and how far its hem swings across
    hw: f64,
    swing: f64,
    /// how high in her hop (0..1): both knees tuck at the top
    up: f64,
}

fn legs(p: &mut Pencil, b: &Body) {
    let (base, hem, down, lift) = (b.base, b.base[1] + 0.44, b.down, b.lift);
    let _ = b.hem;
    let tuck = 0.13 * b.up;
    let hx = base[0] + b.swing * 0.5;
    // the legs: the foot she's on straight down (tucked up a little at the top of a hop), the other
    // bent up behind
    figure::leg(
        p,
        [hx + down * 0.07, hem + 0.05],
        [base[0] + down * 0.12 - b.swing, base[1] + 0.2 + tuck],
        [base[0] + down * 0.08, base[1] + 0.02 + tuck],
        down,
        0.05,
    );
    figure::leg(
        p,
        [hx - down * 0.07, hem + 0.05],
        [base[0] - down * 0.2, base[1] + 0.12 + lift * 0.6],
        [base[0] - down * 0.12, base[1] + lift],
        -down,
        0.05,
    );
}

fn skirt(p: &mut Pencil, b: &Body, pose: &Pose) {
    let (waist, hem, hw) = (b.waist, b.hem, b.hw);
    // the patadyong: a wrapped skirt to below the knee, flaring as she hops and swinging behind her,
    // its plaid hatched both ways
    let hc = b.base[0] + b.swing;
    let mid = move |u: f64| hc + (waist[0] - hc) * u;
    let inside = move |q: [f64; 2]| {
        let u = (q[1] - hem) / (waist[1] - hem);
        let half = hw + (0.16 - hw) * u;
        (0.0..=1.0).contains(&u) && (q[0] - mid(u)).abs() < half
    };
    for k in 0..4 {
        let u = k as f64 / 3.0;
        let y = hem + (waist[1] - hem) * u;
        let half = hw + (0.16 - hw) * u;
        p.paper_band([mid(u) - half * 0.8, y], [mid(u) + half * 0.8, y], 0.12);
    }
    let base = [hc, b.base[1]];
    p.curve(
        [base[0] - hw, hem],
        [base[0], hem - 0.05 - 0.04 * pose.up],
        [base[0] + hw, hem],
        1.5,
        1.0,
    );
    p.line([waist[0] - 0.16, waist[1]], [base[0] - hw, hem], 1.5, 1.0);
    p.line([waist[0] + 0.16, waist[1]], [base[0] + hw, hem], 1.5, 1.0);
    let lo = [base[0] - 0.5, hem - 0.1];
    let hi = [base[0] + 0.5, waist[1]];
    p.hatch(lo, hi, 0.0, 9.0, 1.1, &inside, &|_| 0.75);
    p.hatch(lo, hi, PI * 0.5, 9.0, 1.1, &inside, &|_| 0.75);
    p.hatch(lo, hi, PI * 0.25, 4.0, 0.6, &inside, &|_| 0.25);
}

fn top(p: &mut Pencil, b: &Body, pose: &Pose) {
    let (base, waist, sh, hem, down, lift, hw) =
        (b.base, b.waist, b.sh, b.hem, b.down, b.lift, b.hw);
    let caught = pose.caught >= 0.0;
    // the blouse, and the kerchief over her shoulders, its point down her front
    figure::torso(p, sh, waist, 0.17, 0, 5, true);
    p.path(
        &[
            [sh[0] - 0.19, sh[1] - 0.02],
            [sh[0], sh[1] - 0.2],
            [sh[0] + 0.19, sh[1] - 0.02],
        ],
        1.3,
        1.0,
    );
    // the arms: out holding the skirt's edge, or, caught, one down to the ankle and one flapping
    for side in [-1.0, 1.0] {
        let a = [sh[0] + side * 0.17, sh[1] - 0.04];
        let (e, h) = if caught && side == -down {
            (
                [a[0] + side * 0.12, a[1] - 0.25],
                [base[0] - down * 0.14, base[1] + lift + 0.08],
            )
        } else if caught {
            let w = (pose.caught * TAU * 3.0).sin() * 0.1;
            (
                [a[0] + side * 0.22, a[1] + 0.08],
                [a[0] + side * 0.3 + w, a[1] + 0.36],
            )
        } else {
            (
                [a[0] + side * 0.2, a[1] - 0.16],
                [
                    base[0] + b.swing + side * (hw + 0.02),
                    hem + 0.15 + 0.12 * b.up,
                ],
            )
        };
        figure::arm(p, a, e, h, 0.04);
    }
}

fn face_and_marks(p: &mut Pencil, b: &Body, pose: &Pose, head_c: [f64; 2], x: f64) {
    let caught = pose.caught >= 0.0;
    let down = b.down;
    figure::head(
        p,
        head_c,
        0.19,
        figure::Head {
            hair: Hair::Bun,
            front: true,
            laugh: 0.0,
            glasses: false,
            look: 0.0,
        },
    );
    if caught {
        // her yelp: three little strokes over her head
        for k in 0..3 {
            let a = PI * 0.5 + (k as f64 - 1.0) * 0.5;
            let c = [head_c[0], head_c[1] + 0.2];
            p.line(
                [c[0] + 0.14 * a.cos(), c[1] + 0.14 * a.sin()],
                [c[0] + 0.3 * a.cos(), c[1] + 0.3 * a.sin()],
                1.4,
                1.0,
            );
        }
        if pose.caught < 0.6 {
            // where the poles met her ankle: the cartoonist's star of a knock
            star(
                p,
                v(0.0, 0.08, -0.15),
                0.12 + 0.1 * (1.0 - pose.caught / 0.6),
            );
        }
    }
    if pose.dust > 0.0 {
        // the plaza's dust puffing up round the foot that landed: more on a perfect step
        let f = v(x + down * 0.1 * OUT, 0.0, 0.0);
        let k = pose.dust;
        let n = if pose.spark > 0.0 { 5 } else { 3 };
        for i in 0..n {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let u = (i / 2) as f64;
            let c = [
                f[0] + side * (0.12 + 0.1 * u) * (1.4 - 0.4 * k),
                f[1] + 0.04 + 0.05 * u + 0.08 * (1.0 - k),
            ];
            p.circle(c, 0.035 + 0.02 * u + 0.03 * (1.0 - k), 1.0, k);
        }
        if pose.spark > 0.0 {
            for i in 0..5 {
                let a = PI * (0.1 + 0.2 * i as f64);
                let (r0, r1) = (0.2, 0.2 + 0.18 * pose.spark);
                p.line(
                    [f[0] + r0 * a.cos(), f[1] + r0 * a.sin() * 0.7],
                    [f[0] + r1 * a.cos(), f[1] + r1 * a.sin() * 0.7],
                    1.3,
                    1.0,
                );
            }
        }
    }
}

/// A star of a knock: points out from `c`, `r` across.
fn star(p: &mut Pencil, c: [f64; 2], r: f64) {
    let pts: Vec<[f64; 2]> = (0..=14)
        .map(|k| {
            let a = k as f64 / 14.0 * TAU + 0.2;
            let rr = if k % 2 == 0 { r } else { r * 0.45 };
            [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
        })
        .collect();
    for q in &pts {
        p.paper(*q, r * 0.2);
    }
    p.paper(c, r * 0.6);
    p.path(&pts, 1.5, 1.0);
}

/// Which way a foot is: the dancer's `Side` as the pose's flag.
pub fn left(s: Side) -> bool {
    s == Side::Left
}
