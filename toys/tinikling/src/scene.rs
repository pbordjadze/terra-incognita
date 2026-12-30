//! What is on the sheet: the plaza at Palo seen from high over the crowd, as a cartoonist draws a fiesta.
//! The ground is a plane (x across, z away from us, metres), heights y up; `v` puts a point of it on the
//! sheet, looking down at it a little from above, so the far side is higher on the page and smaller.
//! Everything is drawn here in pencil strokes (`pencil.rs`), a new drawing every frame.

use crate::dance::{Side, HOLD};
use crate::figure::{self, Hair};
use crate::pencil::Pencil;
use std::f64::consts::{PI, TAU};

/// How much the ground foreshortens seen from above (1 straight down, 0 edge on).
pub const K: f64 = 0.85;
/// How far the poles run toward us from where she dances, and away from us (m: 3.6 m of bamboo, as the
/// dance's poles are), and how far apart they lie open (m, centre to centre).
pub const NEAR: f64 = 1.7;
pub const FAR: f64 = 2.55;
pub const GAP: f64 = 0.86;
/// Where the dancer stands out beside the poles (m from between them).
pub const OUT: f64 = 1.08;

/// The point (x, y, z) of the plaza on the sheet (sheet metres, y up).
pub fn v(x: f64, y: f64, z: f64) -> [f64; 2] {
    let p = depth(z);
    [x * p, (z * K + y) * p]
}

/// The dance lies along the plaza, running away from us and a little to the right, so that she hops
/// across the poles left and right as the reader taps, and the far clapper kneels up the poles clear of
/// her (radians).
pub const YAW: f64 = 0.24;
/// and is seen lower than the plaza round it, its ground foreshortened more (a cartoonist's cheat: the
/// dance drawn from the eye of a child at the front, the crowd from over their heads)
pub const LOW: f64 = 0.42;
/// and drawn in a steeper perspective than the crowd, its lines running in toward a point high over
/// the plaza, so the poles read as lying on the ground and going away (sheet metres up; how steep)
pub const HORIZON: f64 = 3.4;
pub const STEEP: f64 = 0.34;

/// A point of the dance's own ground (`a` across the poles, `b` along them, y up) on the sheet.
pub fn g(a: f64, y: f64, b: f64) -> [f64; 2] {
    let (sn, cs) = YAW.sin_cos();
    let z = gz(a, b);
    let q = v(a * cs + b * sn, y, z);
    let f = steep(z);
    [q[0] * f, HORIZON + (q[1] - HORIZON) * f]
}

/// How much larger the dance's perspective draws a thing at world depth `z` than at the dancer's spot.
fn steep(z: f64) -> f64 {
    1.0 / (1.0 + STEEP * z).max(0.4)
}

/// How large a thing standing on the dance's ground at (`a`, `b`) is drawn.
pub fn gs(a: f64, b: f64) -> f64 {
    let z = gz(a, b);
    depth(z) * steep(z)
}

/// How far away (world z) a point of the dance's ground is.
pub fn gz(a: f64, b: f64) -> f64 {
    let (sn, cs) = YAW.sin_cos();
    (-a * sn + b * cs) * LOW
}

/// Whether `q` is inside the convex quad `c` (its corners in order round it).
fn in_quad(c: &[[f64; 2]; 4], q: [f64; 2]) -> bool {
    let mut sign = 0.0;
    for i in 0..4 {
        let (a, b) = (c[i], c[(i + 1) % 4]);
        let x = (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
        if x * sign < 0.0 {
            return false;
        }
        if x != 0.0 {
            sign = x;
        }
    }
    true
}

/// Hatches the convex quad `c`.
fn hatch_quad(p: &mut Pencil, c: [[f64; 2]; 4], angle: f64, gap: f64, dark: f64) {
    let lo = [
        c.iter().map(|q| q[0]).fold(f64::MAX, f64::min),
        c.iter().map(|q| q[1]).fold(f64::MAX, f64::min),
    ];
    let hi = [
        c.iter().map(|q| q[0]).fold(f64::MIN, f64::max),
        c.iter().map(|q| q[1]).fold(f64::MIN, f64::max),
    ];
    p.hatch(lo, hi, angle, gap, 0.6, &|q| in_quad(&c, q), &|_| dark);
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
    /// the last step's mark (1 just taken, fading to 0), where she pushed off (−1..1), on which foot
    /// (−1 left), and how well
    pub took: f64,
    pub took_a: f64,
    pub took_side: f64,
    pub took_q: crate::marks::Took,
    /// where the next step should land and how near its beat is
    pub next: Option<(f64, f64)>,
    /// the round's clean bars, the best's, and how fresh the newest is (1 → 0)
    pub tally: usize,
    pub best: usize,
    pub fresh: f64,
    /// how long the poles have rested (s), or negative: she beckons the next round in
    pub beckon: f64,
}

/// The two bamboo poles and their blocks, lying along the dance's ground at the dancer's ankles.
pub fn poles(p: &mut Pencil, pose: &Pose) {
    let half = GAP * 0.5 * pose.open.clamp(0.0, 1.0) + 0.06;
    let lift = pose.lift * 0.09;
    // the blocks of wood they're struck on, under each end
    for z in [-NEAR + 0.12, FAR - 0.12] {
        let c = [
            g(-0.62, 0.0, z - 0.09),
            g(0.62, 0.0, z - 0.09),
            g(0.62, 0.0, z + 0.09),
            g(-0.62, 0.0, z + 0.09),
        ];
        // the block's top and the face toward us
        let drop = 0.05 * gs(0.0, z);
        let f = [
            c[0],
            c[1],
            [c[1][0], c[1][1] - drop],
            [c[0][0], c[0][1] - drop],
        ];
        p.path(&[c[0], c[1], c[2], c[3], c[0]], 1.0, 0.8);
        p.path(&[f[1], f[2], f[3], f[0]], 1.0, 0.8);
        hatch_quad(p, c, -0.2, 4.0, 0.35);
        hatch_quad(p, f, 1.3, 2.5, 0.7);
    }
    // the ground between them scuffed by the dance: the gap she steps into, its own strip of the plaza
    if half > 0.16 {
        let w = half - 0.07;
        let c = [
            g(-w, 0.0, -NEAR),
            g(w, 0.0, -NEAR),
            g(w, 0.0, FAR),
            g(-w, 0.0, FAR),
        ];
        hatch_quad(p, c, 0.5, 5.0, 0.22);
    }
    // on the clap the bamboo bows a little where the poles meet, as a cartoonist squashes a blow
    let clap = if pose.open < 0.2 { pose.pulse } else { 0.0 };
    let mid = (FAR - NEAR) * 0.5;
    let bow = |b: f64| -0.05 * clap * (1.0 - ((b - mid) / (FAR - mid)).powi(2));
    for s in [-1.0, 1.0] {
        let x = s * half;
        let r = 0.06;
        // the pole: a tube, its two edges, its nodes a hand's span apart, its shade underneath
        let n = 8;
        let edge = |k: f64, y: f64| -> Vec<[f64; 2]> {
            (0..=n)
                .map(|i| {
                    let b = -NEAR + (NEAR + FAR) * i as f64 / n as f64;
                    g(x + k, lift + y + bow(b), b)
                })
                .collect()
        };
        let (top, bot) = (edge(-r, 0.07), edge(r, 0.02));
        p.path(&top, 1.6, 1.0);
        p.path(&bot, 1.6, 1.0);
        let mut z = -NEAR + 0.16;
        while z < FAR {
            // a node: the culm's ring, a short tick across it
            p.line(
                g(x - r * 0.9, lift + 0.07 + bow(z), z),
                g(x + r * 0.9, lift + 0.02 + bow(z), z),
                1.0,
                0.9,
            );
            z += 0.55;
        }
        let shade = [
            g(x, lift + 0.045, -NEAR),
            g(x, lift + 0.045, FAR),
            g(x + r, lift + 0.02, FAR),
            g(x + r, lift + 0.02, -NEAR),
        ];
        // shaded along its length, as a tube is, never across it (that reads as a ruler's ticks)
        let (e0, e1) = (g(0.0, 0.0, -1.0), g(0.0, 0.0, 1.0));
        let along = (e1[1] - e0[1]).atan2(e1[0] - e0[0]);
        hatch_quad(p, shade, along + 0.06, 1.8, 0.6);
        // its shadow on the ground, under it, further from it the higher it's lifted
        let off = 0.07 + lift * 0.6;
        p.line(g(x + off, 0.0, -NEAR), g(x + off, 0.0, FAR), 1.0, 0.3);
    }
    if clap > 0.0 {
        smack(p, clap);
    }
}

/// The clap: a big pencil smack where the poles meet (its lines thrown out each side, the dust jumping
/// off the plaza), and a crack at each end where they're held.
fn smack(p: &mut Pencil, k: f64) {
    let mid = (FAR - NEAR) * 0.5;
    for b in [mid - 1.1, 0.0, mid + 1.1] {
        let c = g(0.0, 0.05, b);
        let big = if b == 0.0 { 1.5 } else { 0.8 } * gs(0.0, b);
        for i in 0..9 {
            let a = PI * (0.04 + 0.115 * i as f64);
            let (r0, r1) = (0.14 * big, (0.18 + 0.42 * k) * big);
            p.line(
                [c[0] + r0 * a.cos(), c[1] + r0 * a.sin()],
                [c[0] + r1 * a.cos(), c[1] + r1 * a.sin()],
                2.0,
                1.0,
            );
        }
        // the plaza's dust jumping off the ground either side, and settling
        for side in [-1.0, 1.0] {
            for j in 0..3 {
                let u = j as f64;
                let q = [
                    c[0] + side * (0.22 + 0.13 * u + 0.18 * (1.0 - k)) * big,
                    c[1] + (0.02 + 0.07 * u * (1.0 - u * 0.3)) * big,
                ];
                p.circle(q, (0.035 + 0.02 * u + 0.05 * (1.0 - k)) * big, 1.1, k);
            }
        }
    }
}

/// A clapper kneeling at one end of the poles (`far`: the end away from us, facing us), a hand on each.
pub fn clapper(p: &mut Pencil, pose: &Pose, far: bool, seed: u64) {
    let z = if far { FAR + 0.16 } else { -NEAR - 0.35 };
    let end = if far { FAR - 0.08 } else { -NEAR + 0.08 };
    let half = GAP * 0.5 * pose.open.clamp(0.0, 1.0) + 0.06;
    let lift = pose.lift * 0.09;
    let base = g(0.0, 0.0, z);
    let s = gs(0.0, z);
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
        let hand = g(side * half, lift + 0.08, end);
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
            ouch: false,
        },
    );
}

/// The dancer: a girl in a patadyong and a kerchief, barefoot, holding her skirt out; caught, she hops
/// on one foot and holds the other.
pub fn dancer(p: &mut Pencil, pose: &Pose) {
    let caught = pose.caught >= 0.0;
    // the poles shut on her ankle: that foot pinned between them, she pitches over away from it
    let pinned = caught && pose.caught < HOLD;
    let down = if pose.left_foot { -1.0 } else { 1.0 };
    let pitch = if pinned {
        -down * (0.16 + 0.03 * (pose.caught * TAU * 3.0).sin())
    } else {
        0.0
    };
    let x = pose.x * OUT + pitch;
    let bounce = if pinned {
        0.0
    } else if caught {
        (pose.caught * TAU * 2.4).sin().abs() * 0.1
    } else {
        pose.up * (0.22 + 0.12 * pose.travel.abs().min(1.0) / pose.up.max(0.05))
    };
    let base = g(x, bounce, 0.0);
    let ground = g(x, 0.0, 0.0);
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
    let lean = 0.11 * pose.travel + pitch * 1.2;
    let waist = [base[0] + lean * 0.4, base[1] + 1.02];
    let sh = [base[0] + lean, base[1] + 1.3];
    let head_c = [base[0] + lean * 1.25, base[1] + 1.52];
    // (the skirt to the knee, so her legs show plainly against the gap)
    let hem = base[1] + 0.68 + 0.04 * pose.up;
    // landed, both feet are down on the plaza; in the air, the trailing one tucks up behind; pinned,
    // the free one kicks out
    let lift = 0.02
        + 0.3 * pose.up
        + if pinned {
            0.42
        } else if caught {
            0.3
        } else {
            0.0
        };
    let b = Body {
        base,
        waist,
        sh,
        hem,
        down,
        lift,
        hw: 0.25 + 0.12 * pose.up,
        swing: -0.08 * pose.travel + pitch * 0.4,
        up: pose.up,
        pin: pinned.then(|| g(pose.x * OUT, 0.02, 0.0)),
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
    /// the foot she's on, pinned here between the shut poles
    pin: Option<[f64; 2]>,
}

fn legs(p: &mut Pencil, b: &Body) {
    let (base, hem, down, lift) = (b.base, b.hem, b.down, b.lift);
    let tuck = 0.13 * b.up;
    let hx = base[0] + b.swing * 0.5;
    // the legs: the foot she's on straight down (tucked up a little at the top of a hop), the other
    // bent up behind
    let (knee, foot) = match b.pin {
        // stretched down to where the bamboo holds it
        Some(f) => ([(hx + down * 0.07 + f[0]) * 0.5, (hem + f[1]) * 0.5], f),
        None => (
            [base[0] + down * 0.13 - b.swing, base[1] + 0.3 + tuck],
            [base[0] + down * 0.1, base[1] + 0.02 + tuck],
        ),
    };
    figure::leg(p, [hx + down * 0.07, hem + 0.05], knee, foot, down, 0.065);
    figure::leg(
        p,
        [hx - down * 0.07, hem + 0.05],
        [base[0] - down * 0.16, base[1] + 0.3 + lift * 0.5],
        [base[0] - down * 0.1, base[1] + 0.02 + lift],
        -down,
        0.065,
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
        let pinned = caught && pose.caught < HOLD;
        let (e, h) = if pinned {
            // flung up, flailing for her balance
            let w = (pose.caught * TAU * 4.0 + side).sin() * 0.08;
            (
                [a[0] + side * 0.24, a[1] + 0.1],
                [a[0] + side * 0.42 + w, a[1] + 0.3 - w],
            )
        } else if caught && side == -down {
            (
                [a[0] + side * 0.12, a[1] - 0.25],
                [base[0] - down * 0.14, base[1] + lift + 0.08],
            )
        } else if caught || (pose.beckon >= 0.0 && side > 0.0) {
            let k = if caught { pose.caught } else { pose.beckon };
            let w = (k * TAU * if caught { 3.0 } else { 1.2 }).sin() * 0.1;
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
            ouch: caught && pose.caught < HOLD + 0.4,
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
        if pose.caught < HOLD + 0.5 {
            // where the poles shut on her ankle: the bamboo over it, and the cartoonist's star of a knock
            // and its lines, big at once and held while they hold her
            let f = g(pose.x * OUT, 0.06, 0.0);
            if pose.caught < HOLD {
                pinch(p, pose);
            }
            let k = ((pose.caught - HOLD) / 0.5).clamp(0.0, 1.0);
            let r = (0.36 - 0.06 * (pose.caught * 5.0).min(1.0)) * (1.0 - k);
            for i in 0..10 {
                let a = PI * (i as f64 / 10.0) * 2.0 + 0.15;
                p.line(
                    [f[0] + r * 1.15 * a.cos(), f[1] + r * 1.15 * a.sin() * 0.8],
                    [f[0] + r * 1.7 * a.cos(), f[1] + r * 1.7 * a.sin() * 0.8],
                    2.2,
                    1.0 - k,
                );
            }
            if r > 0.02 {
                star(p, [f[0] + 0.04, f[1] + 0.03], r);
            }
        }
    }
    if pose.dust > 0.0 {
        // the plaza's dust puffing up round the foot that landed: more on a perfect step
        let f = g(x + down * 0.1 * OUT, 0.0, 0.0);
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

/// The shut poles drawn again over her pinned foot: the bamboo has her ankle.
fn pinch(p: &mut Pencil, pose: &Pose) {
    let half = GAP * 0.5 * pose.open.clamp(0.0, 1.0) + 0.06;
    let r = 0.06;
    for s in [-1.0, 1.0] {
        let x = s * half;
        let (b0, b1) = (-0.28, 0.28);
        p.paper_band(g(x, 0.045, b0), g(x, 0.045, b1), 0.07);
        p.line(g(x - r, 0.07, b0), g(x - r, 0.07, b1), 1.8, 1.0);
        p.line(g(x + r, 0.02, b0), g(x + r, 0.02, b1), 1.8, 1.0);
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
