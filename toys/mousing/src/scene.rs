//! What is laid on the glass: the meadow (its drifts, dry grass through the snow, two bare oaks on the
//! line the fox leaps best along, the holes old dives left) on one sheet that is laid again only when
//! something on it changes, and the moving pieces (the fox, the vole's trembling, the snow thrown up, the
//! yarn with a knot for each vole) laid anew every frame. The meadow is seen from above, north up, as the
//! camera looks down on the glass; the winter sun is low in the south, so every shadow lies to the north.

use crate::hunt::{self, ahead, Hunt, Pose};
use crate::marks::{self, SHADE};
use crate::wool::{Rng, View, Wool, Yarn};

pub const FOX: Yarn = Yarn::new([0.86, 0.38, 0.11]).fuzz(0.8);
const FOX_DEEP: Yarn = Yarn::new([0.62, 0.22, 0.07]).fuzz(0.5);
pub const WHITE: Yarn = Yarn::new([0.98, 0.97, 0.93]).fuzz(0.9);
pub const BLACK: Yarn = Yarn::new([0.13, 0.1, 0.1]).fuzz(0.3);
pub const VOLE: Yarn = Yarn::new([0.4, 0.29, 0.21]).fuzz(0.7);
pub const SNOW: Yarn = Yarn::new([1.0, 1.0, 1.0]).fuzz(1.0).alpha(0.8);
pub const DRIFT: Yarn = Yarn::new([0.66, 0.74, 0.88]).fuzz(0.6).alpha(0.75);
/// The lee and the shadows, washed on the card under the glass.
const LEE: [f32; 3] = [0.4, 0.5, 0.82];
const EARTH: [f32; 3] = [0.16, 0.12, 0.08];
const GRASS: Yarn = Yarn::new([0.7, 0.58, 0.34]).fuzz(0.2);
const BARK: Yarn = Yarn::new([0.28, 0.2, 0.16]).fuzz(0.3);
pub const RED: Yarn = Yarn::new([0.74, 0.1, 0.1]).fuzz(0.4);
/// The catch's ring of thrown yarn: the lamp's warm straw gold.
const GOLD: Yarn = Yarn::new([0.97, 0.74, 0.24]).fuzz(0.5);
pub const BUTTON: Yarn = Yarn::new([0.2, 0.34, 0.72]).fuzz(0.1);

/// How much bigger than life the fox is laid, so it reads at a phone's size (the hunt keeps life size).
const FOX_K: f64 = 1.35;

/// The fox's frame: where it stands, the way it faces, how big it looks (nearer the camera in a leap).
#[derive(Clone, Copy)]
struct Body {
    p: [f64; 2],
    f: [f64; 2],
    r: [f64; 2],
    k: f64,
}

impl Body {
    fn new(p: [f64; 2], heading: f64, k: f64) -> Body {
        let f = ahead(heading);
        Body {
            p,
            f,
            r: [f[1], -f[0]],
            k,
        }
    }
    /// A point `a` metres ahead and `b` to the right, in the meadow.
    fn at(&self, a: f64, b: f64) -> [f64; 2] {
        [
            self.p[0] + (self.f[0] * a + self.r[0] * b) * self.k,
            self.p[1] + (self.f[1] * a + self.r[1] * b) * self.k,
        ]
    }
}

/// The meadow's sheet: laid again only when the snow or the holes change.
pub fn ground(w: &mut Wool, h: &Hunt, snow: bool) {
    let half = w.view.half();
    let mut rng = Rng::new(0x0005_1E0A);
    if snow {
        // the drifts' crests, wind-laid from the west: a lee washed blue on the card to the north of each,
        // and the crest itself in teased white wool
        let mut y = -half[1] - 0.2;
        let mut i = 0u64;
        while y < half[1] {
            let mut pts = [[0.0; 2]; 16];
            let ph = rng.unit() * 6.0;
            let amp = 0.1 + 0.16 * rng.unit();
            let x0 = -half[0] - 0.4 + rng.unit() * 1.2;
            let len = 1.6 + rng.unit() * 2.6;
            for (k, p) in pts.iter_mut().enumerate() {
                let u = k as f64 / 15.0;
                let x = x0 + len * u;
                // a crescent: the ends bend back downwind
                *p = [
                    x,
                    y + amp * (x * 1.6 + ph).sin() - 0.25 * (2.0 * u - 1.0).powi(2),
                ];
            }
            for k in (0..15).step_by(3) {
                let (a, b) = (pts[k], pts[k + 3]);
                w.wash([a[0], a[1] + 0.16], [b[0], b[1] + 0.16], 0.34, LEE, 0.09);
            }
            w.strand(&pts, 0.025, DRIFT, 100 + i);
            for (k, p) in pts.iter().enumerate().skip(1).step_by(2).take(7) {
                w.tuft([p[0], p[1] - 0.03], 0.06, SNOW, 9, 300 + i * 20 + k as u64);
            }
            y += 0.9 + rng.unit() * 0.6;
            i += 1;
        }
        // loose snow teased into tufts
        for k in 0..18 {
            let c = [rng.signed() * half[0], rng.signed() * half[1]];
            w.tuft(c, 0.05 + 0.05 * rng.unit(), SNOW, 12, 500 + k);
        }
    }
    // dry grass through the snow, in clumps (thicker where there is no snow)
    let clumps = if snow { 20 } else { 60 };
    for k in 0..clumps {
        let c = [rng.signed() * half[0], rng.signed() * half[1]];
        let n = 3 + (rng.unit() * 4.0) as usize;
        for j in 0..n {
            let a = rng.unit() * std::f64::consts::TAU;
            let l = 0.08 + 0.14 * rng.unit();
            let tip = [c[0] + a.sin() * l, c[1] + a.cos() * l];
            w.strand(&[c, tip], 0.012, GRASS, 700 + k * 10 + j as u64);
        }
        if snow {
            // its shadow, to the north, washed on the card
            w.wash(c, [c[0] + 0.02, c[1] + 0.3], 0.05, LEE, 0.12);
        }
    }
    // two bare oaks at the meadow's edge
    let oaks = [
        [-half[0] + 0.15, -half[1] + 0.5],
        [half[0] - 0.1, half[1] - 1.8],
    ];
    for (n, c) in oaks.iter().enumerate() {
        oak(w, *c, 3000 + n as u64 * 50);
    }
    marks::compass(w, compass_at(half));
    for hole in &h.holes {
        lay_hole(w, hole, snow);
    }
}

/// A dive's hole: fresh, an empty hollow, deep blue inside with the snow thrown up round its rim; then the
/// snow sifts back in (the rim's tufts slide inward, the blue pales) until only a dent is left, and it goes.
fn lay_hole(w: &mut Wool, hole: &hunt::Hole, snow: bool) {
    let b = Body::new(hole.p, hole.turn, 1.0);
    let c = b.at(0.2, 0.0);
    let stage = hole.stage();
    if !snow {
        if stage < 2 {
            let k = if stage == 0 { 1.0 } else { 0.7 };
            w.ring(
                c,
                [0.1 * k, 0.08 * k],
                -hole.turn,
                0.03 * k,
                VOLE,
                hole.seed,
            );
        }
        return;
    }
    let (open, blue, rim) = match stage {
        0 => (1.0, 0.55, 0.17),
        1 => (0.7, 0.26, 0.1),
        _ => (0.0, 0.1, 0.05),
    };
    if open > 0.0 {
        w.ring(
            c,
            [0.12 * open, 0.09 * open],
            -hole.turn + std::f64::consts::FRAC_PI_2,
            0.04 * open,
            DRIFT,
            hole.seed,
        );
    }
    w.wash(c, [c[0], c[1] + 0.03], 0.22 * open.max(0.5), LEE, blue);
    let mut r = Rng::new(hole.seed + 1);
    for k in 0..6 {
        let a = k as f64 / 6.0 * std::f64::consts::TAU + 0.4 * r.signed();
        let p = [c[0] + a.sin() * rim, c[1] + a.cos() * rim * 0.82];
        w.tuft(p, 0.05, SNOW, 6, hole.seed + 2 + k);
    }
}

/// Where the compass rose is stitched: low on the glass, toward the east, clear of the corner's mark.
pub fn compass_at(half: [f64; 2]) -> [f64; 2] {
    [half[0] - 0.6, -half[1] + 0.95]
}

/// A bare oak from above: its limbs spreading from the trunk in brown wool, and its long shadow north.
fn oak(w: &mut Wool, c: [f64; 2], seed: u64) {
    let mut rng = Rng::new(seed);
    w.wash(c, [c[0] + 0.1, c[1] + 2.0], 0.14, LEE, 0.14);
    for k in 0..5 {
        let a = (k as f64 - 2.0) * 0.35;
        w.wash(
            [c[0] + 0.1, c[1] + 2.0],
            [c[0] + 0.1 + a.sin() * 0.8, c[1] + 2.0 + a.cos() * 0.8],
            0.05,
            LEE,
            0.1,
        );
    }
    for k in 0..9 {
        let a = k as f64 / 9.0 * std::f64::consts::TAU + rng.signed() * 0.3;
        let l = 0.6 + 0.5 * rng.unit();
        let mid = [c[0] + a.sin() * l * 0.5, c[1] + a.cos() * l * 0.5];
        let tip = [
            c[0] + (a + 0.3 * rng.signed()).sin() * l,
            c[1] + (a + 0.3 * rng.signed()).cos() * l,
        ];
        w.strand(&[c, mid, tip], 0.035, BARK, seed + k);
        for j in 0..2 {
            let b = a + if j == 0 { 0.6 } else { -0.6 };
            let twig = [mid[0] + b.sin() * 0.28, mid[1] + b.cos() * 0.28];
            w.strand(&[mid, twig], 0.014, BARK, seed + 20 + k * 2 + j);
        }
    }
    w.tuft(c, 0.08, BARK, 16, seed + 45);
}

/// The moving pieces, laid anew this frame.
pub fn live(w: &mut Wool, h: &Hunt, t: f64, snow: bool) {
    vole(w, h, t, snow);
    fox(w, h, t, snow);
    marks::yarn(w, h, t);
}

fn vole(w: &mut Wool, h: &Hunt, t: f64, snow: bool) {
    let v = &h.vole;
    if v.taken {
        return;
    }
    if snow {
        // under the snow: only the snow over it trembles while it moves
        // the run it has made just under the surface, the newest marks the most heaved
        for (k, p) in v.trail[..v.trail_n].iter().enumerate() {
            let age = (v.trail_n - k) as f64 / hunt::TRAIL as f64;
            let n = (10.0 * (1.0 - age)) as usize + 2;
            w.tuft(*p, 0.05 + 0.04 * (1.0 - age), SNOW, n, 200 + k as u64);
        }
        if v.twitch > 0.02 {
            // the snow over it stirs: a hump heaved up and shivering, its shadow to the north, crumbs
            // jumping off its sides
            w.wash(
                v.p,
                [v.p[0] + 0.02, v.p[1] + 0.2],
                0.34,
                LEE,
                0.4 * v.twitch as f32,
            );
            w.boil = 2.5 * v.twitch;
            let n = (36.0 * v.twitch) as usize + 2;
            w.ring(
                v.p,
                [0.15 * v.twitch, 0.12 * v.twitch],
                0.0,
                0.03,
                DRIFT,
                79,
            );
            w.tuft(v.p, 0.13 + 0.05 * v.twitch, WHITE, n, 77);
            let mut jig = Rng::new(0x5717 ^ (t * 24.0) as u64);
            for k in 0..4 {
                let a = jig.unit() * std::f64::consts::TAU;
                let r = 0.2 + 0.08 * jig.unit();
                let c = [v.p[0] + a.sin() * r, v.p[1] + a.cos() * r];
                w.tuft(c, 0.035 * v.twitch, WHITE, 6, 260 + k);
            }
            w.boil = 0.0;
        }
    } else {
        let b = Body::new(v.p, v.dir, 1.0);
        w.boil = if v.twitch > 0.1 { 0.6 } else { 0.0 };
        w.strand(&[b.at(-0.08, 0.0), b.at(0.09, 0.0)], 0.09, VOLE, 80);
        w.strand(
            &[b.at(-0.06, 0.0), b.at(-0.11, 0.02 * (t * 9.0).sin())],
            0.012,
            VOLE,
            81,
        );
        w.tuft(b.at(0.075, 0.0), 0.012, BLACK, 4, 82);
        w.boil = 0.0;
    }
}

/// The fox's body in rows of wool. `front` cuts it off ahead of that line (in the snow), `crouch` 0..1.
#[allow(clippy::too_many_arguments)] // the fox's pose has this many parts; a struct for one call says no more
fn lay_fox(
    w: &mut Wool,
    b: Body,
    crouch: f64,
    ears: f64,
    tail: f64,
    front: f64,
    paws: f64,
    t: f64,
) {
    let long = 1.0 - 0.12 * crouch;
    // the tail behind: long and bushy, its white tip
    let sway = tail;
    let tail_pts = [
        b.at(-0.28 * long, 0.0),
        b.at(-0.55, 0.06 * sway),
        b.at(-0.82, 0.16 * sway),
    ];
    w.strand(&tail_pts, 0.24, FOX, 40);
    w.strand(&tail_pts[1..], 0.13, FOX_DEEP, 41);
    w.tuft(b.at(-0.88, 0.17 * sway), 0.11, WHITE, 34, 42);
    // the paws, dark, at the corners of the body (tucked in a leap)
    if paws > 0.0 && front > 0.25 {
        let step = (t * 9.0).sin() * 0.03 * paws.min(1.0);
        for (k, &(a, s)) in [(0.2, -1.0), (0.2, 1.0), (-0.22, -1.0), (-0.22, 1.0)]
            .iter()
            .enumerate()
        {
            let da = if k % 3 == 0 { step } else { -step };
            // the legs splay out from under the body as it crouches
            let at = b.at(a * long + da, s * (0.12 + 0.06 * crouch));
            w.strand(&[b.at(a * long, s * 0.05), at], 0.035, BLACK, 60 + k as u64);
        }
    }
    // the body: rows laid nose to tail, the haunches a little wider than the shoulders
    for (i, &(off, len)) in [
        (-0.13, 0.2),
        (-0.065, 0.28),
        (0.0, 0.31),
        (0.065, 0.28),
        (0.13, 0.2),
    ]
    .iter()
    .enumerate()
    {
        let a1 = (len * long).min(front);
        let a0 = -len * long;
        if a1 > a0 {
            let y = if i == 2 { FOX_DEEP } else { FOX };
            let mid = b.at((a0 + a1) * 0.4, off * 1.15);
            w.strand(
                &[
                    b.at(a0, off * (1.0 - 0.15 * crouch)),
                    mid,
                    b.at(a1, off * 0.8),
                ],
                0.08,
                y,
                50 + i as u64,
            );
        }
    }
    if front < 0.25 {
        return;
    }
    lay_head(w, b, long, crouch, ears);
}

/// The head on its neck: rows narrowing to the snout, white cheeks, black nose, ears turned to the sound.
fn lay_head(w: &mut Wool, b: Body, long: f64, crouch: f64, ears: f64) {
    let neck = 0.27 * long;
    let snout = 0.56 * long;
    for (i, &off) in [-0.095, -0.032, 0.032, 0.095].iter().enumerate() {
        w.strand(
            &[
                b.at(neck, off * 0.7),
                b.at(neck + 0.1, off * 1.1),
                b.at(snout, off * 0.15),
            ],
            0.05,
            FOX,
            70 + i as u64,
        );
    }
    w.strand(
        &[b.at(neck + 0.12, -0.05), b.at(snout - 0.03, -0.015)],
        0.025,
        WHITE,
        74,
    );
    w.strand(
        &[b.at(neck + 0.12, 0.05), b.at(snout - 0.03, 0.015)],
        0.025,
        WHITE,
        75,
    );
    w.tuft(b.at(snout + 0.01, 0.0), 0.018, BLACK, 8, 76);
    for (k, s) in [-1.0f64, 1.0].iter().enumerate() {
        // pricked forward and out, turned toward the rustle; laid back flat in a crouch
        let base = b.at(neck + 0.07, s * 0.08);
        let lean = (ears * s).clamp(-0.6, 0.6);
        let ang = 0.9 - 0.35 * lean + 0.5 * crouch;
        let tip = b.at(
            neck + 0.05 - 0.15 * ang.sin() + 0.05,
            s * (0.07 + 0.15 * ang.cos()),
        );
        let fore = b.at(neck + 0.1, s * 0.07);
        let back = b.at(neck + 0.02, s * 0.07);
        w.strand(&[fore, tip, back], 0.04, BLACK, 78 + k as u64);
        w.strand(&[base, tip], 0.06, FOX_DEEP, 82 + k as u64);
        w.tuft(base, 0.025, WHITE, 6, 84 + k as u64);
    }
}

/// The fox's shadow on the snow, washed on the card: thrown north by the low sun, long and soft, further
/// off and fainter the higher the fox is above the snow (`lift`, metres); `k` its length.
fn shadow(w: &mut Wool, p: [f64; 2], heading: f64, lift: f64, k: f64, snow: bool) {
    let tint = if snow { LEE } else { EARTH };
    let off = [p[0] + 0.05, p[1] + 0.3 + 1.3 * lift];
    let sharp = 1.0 / (1.0 + 1.2 * lift);
    let along = ahead(heading);
    let z = FOX_K;
    // the body's shadow stretched north, and the tail's
    let a = [
        off[0] - along[0] * 0.3 * z,
        off[1] - along[1] * 0.3 * z - 0.1,
    ];
    let b = [
        off[0] + along[0] * 0.3 * z,
        off[1] + along[1] * 0.3 * z + 0.35 * k,
    ];
    // standing, the piece lies on the glass and its shadow is cut close; in a leap it lifts off and blurs
    let soft = 0.14 + 0.5 * (1.0 - sharp);
    w.cast(a, b, 0.3 * z, tint, (0.42 * sharp) as f32, soft);
    let t = [a[0] - along[0] * 0.45 * z, a[1] - along[1] * 0.45 * z];
    w.cast(a, t, 0.17 * z, tint, (0.3 * sharp) as f32, soft);
}

/// The shade ahead of a crouch along the line: an arc where the leap will come down. Where it lies over
/// the vole's rustle (the sound and the shade meet) the snow over the vole darkens and the arc thickens.
fn shade(w: &mut Wool, h: &Hunt, len: f64) {
    let f = &h.fox;
    let mut pts = [[0.0; 2]; 9];
    for (k, p) in pts.iter_mut().enumerate() {
        let a = f.heading + (k as f64 / 8.0 - 0.5) * 0.36;
        *p = hunt::add(f.p, hunt::scale(ahead(a), len + 0.2));
    }
    let nose = hunt::add(f.p, hunt::scale(ahead(f.heading), len + 0.2));
    let on = !h.vole.taken && hunt::dist(nose, h.vole.p) < hunt::R_SHADE;
    if on {
        let v = h.vole.p;
        w.wash(v, [v[0], v[1] + 0.02], 0.5, [0.3, 0.22, 0.55], 0.4);
    }
    w.strand(&pts, if on { 0.1 } else { 0.06 }, SHADE, 95);
}

fn fox(w: &mut Wool, h: &Hunt, t: f64, snow: bool) {
    let f = &h.fox;
    let wag = (t * 2.3).sin() * 0.5;
    let stand = Body::new(f.p, f.heading, FOX_K);
    match f.pose {
        Pose::Idle => {
            shadow(w, f.p, f.heading, 0.0, 1.0, snow);
            lay_fox(w, stand, 0.0, f.ears, wag, 1.0, 1.0, 0.0);
        }
        Pose::Step { t: s, .. } => {
            w.boil = 0.5;
            shadow(w, f.p, f.heading, 0.0, 1.0, snow);
            lay_fox(w, stand, 0.0, f.ears, wag, 1.0, 1.0, s);
            w.boil = 0.0;
        }
        Pose::Crouch { held } => {
            let c = (held / 0.35).min(1.0);
            shadow(w, f.p, f.heading, 0.0, 0.85, snow);
            if let Some(len) = h.crouch_len() {
                if h.shade(f.heading) {
                    shade(w, h, len);
                }
            }
            // the tail lies flat and still, the hindquarters quiver
            w.boil = 0.35 * c;
            lay_fox(w, stand, c, f.ears * 0.3, 0.0, 1.0, 1.0, 0.0);
            w.boil = 0.0;
        }
        Pose::Air { from, to, u, .. } => {
            let len = hunt::dist(from, to);
            let lift = 4.0 * u * (1.0 - u) * (0.3 + 0.22 * len);
            shadow(w, f.p, f.heading, lift, 1.0, snow);
            // nearer the camera at the top of the arc; nose up rising, nose down coming in
            let k = FOX_K * (1.0 + 0.8 * lift);
            let pitch = -0.4 + 1.9 * u;
            let front = 0.5 * pitch.cos().max(0.15);
            let b = Body::new(f.p, f.heading, k);
            lay_fox(w, b, 0.0, 0.0, 0.0, front.max(0.3), 0.0, 0.0);
        }
        Pose::Dive { t: d, caught } => {
            // nose deep in: only the hindquarters and the tail stand out of the snow, kicking
            w.boil = 1.0;
            lay_fox(w, stand, 0.0, 0.0, (d * 30.0).sin() * 0.6, -0.02, 0.0, 0.0);
            w.boil = 0.0;
            let at = stand.at(0.15, 0.0);
            if caught {
                strike(w, at, d, h.beat > 0.0, snow);
            } else {
                spray(w, at, d, snow, false);
            }
        }
        Pose::Up { t: u, caught } => {
            // a miss shakes the snow off its face; a catch lifts its head with the vole
            let shake = if caught {
                0.0
            } else {
                (u * 26.0).sin() * 0.5 * (1.0 - u).max(0.0)
            };
            let b = Body::new(f.p, f.heading + shake, FOX_K);
            shadow(w, f.p, f.heading, 0.0, 1.0, snow);
            lay_fox(w, b, 0.0, 0.0, wag, 1.0, 1.0, 0.0);
            if caught {
                in_jaws(w, b, (u * 9.0).sin() * 0.4 * (1.0 - u));
            } else if u < 0.8 {
                // a beard of snow on its face, flung off both ways as it shakes
                let y = if snow { WHITE } else { GRASS };
                w.tuft(b.at(0.5, 0.0), 0.11 * (1.0 - u), y, 26, 87);
                let fly = 0.15 + 0.9 * u;
                for (k, s) in [-1.0f64, 1.0].iter().enumerate() {
                    for j in 0..3 {
                        let a = 0.42 + 0.06 * j as f64;
                        let side = s * (fly + 0.1 * j as f64);
                        w.tuft(b.at(a, side), 0.05, y, 8, 140 + k as u64 * 3 + j);
                    }
                }
            }
            if u < 0.35 {
                spray(w, b.at(0.15, 0.0), 0.55 + u, snow, caught);
            }
        }
    }
}

/// The catch, at the fox: snow flung out in a star and a loop of the score's red yarn thrown round it;
/// `held` is the beat the meadow stands still for, with the vole's back jerked up out of the snow.
fn strike(w: &mut Wool, c: [f64; 2], d: f64, held: bool, snow: bool) {
    let y = if snow { SNOW } else { GRASS };
    let mut rng = Rng::new(0x57_41);
    let open = if held { 1.0 } else { 1.0 - 0.4 * (d / 0.55) };
    for k in 0..14 {
        let a = k as f64 / 14.0 * std::f64::consts::TAU + rng.signed() * 0.15;
        let r = (0.28 + 0.32 * rng.unit()) * open;
        let p = [c[0] + a.sin() * r, c[1] + a.cos() * r];
        let q = [c[0] + a.sin() * r * 0.45, c[1] + a.cos() * r * 0.45];
        w.wash(q, p, 0.08, LEE, 0.35);
        w.strand(&[q, p], 0.03, DRIFT, 130 + k);
        w.tuft(p, 0.08, y, 14, 150 + k);
    }
    w.boil = if held { 0.0 } else { 0.8 };
    yarn_loop(w, c, 0.44 * open, 0.06, 170);
    yarn_loop(w, c, 0.52 * open, 0.028, 172);
    w.boil = 0.0;
    if held {
        // the vole jerked up out of the snow in the fox's jaws: its back, its head and ears, its tail
        w.strand(
            &[
                [c[0] - 0.13, c[1] - 0.01],
                [c[0], c[1] + 0.03],
                [c[0] + 0.12, c[1]],
            ],
            0.15,
            VOLE,
            171,
        );
        w.tuft([c[0] + 0.16, c[1] + 0.01], 0.06, VOLE, 16, 173);
        for s in [-1.0, 1.0] {
            w.tuft([c[0] + 0.15, c[1] + 0.01 + 0.06 * s], 0.025, VOLE, 8, 174);
        }
        w.tuft([c[0] + 0.19, c[1] + 0.03], 0.014, BLACK, 5, 175);
        w.strand(
            &[[c[0] - 0.13, c[1]], [c[0] - 0.24, c[1] - 0.05]],
            0.02,
            VOLE,
            176,
        );
    }
}

/// A loop of the gold yarn thrown down round the strike by hand: not a circle but a strand laid round
/// once and a little more, bulging and pinched where it fell, its loose end crossing its start.
fn yarn_loop(w: &mut Wool, c: [f64; 2], r: f64, width: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let (ph, lobe) = (rng.unit() * 6.0, 0.1 + 0.06 * rng.unit());
    let mut pts = [[0.0; 2]; 31];
    for (i, p) in pts.iter_mut().enumerate() {
        let u = i as f64 / 30.0;
        let a = 0.3 + u * 1.15 * std::f64::consts::TAU;
        let k = 1.0 + lobe * (3.0 * a + ph).sin() + 0.05 * (7.0 * a).sin() - 0.08 * u;
        *p = [c[0] + a.sin() * r * k, c[1] + a.cos() * r * k * 0.92];
    }
    w.strand(&pts, width, GOLD, seed + 1);
    // the loose end, a tail of yarn left lying off the loop
    let e = pts[30];
    let tail = [e[0] + 0.12 * r, e[1] - 0.3 * r];
    w.strand(&[pts[28], e, tail], width * 0.9, GOLD, seed + 2);
}

/// The vole held up in the fox's jaws, swinging by `swing` (radians), its tail hanging.
fn in_jaws(w: &mut Wool, b: Body, swing: f64) {
    let m = b.at(0.56, 0.0);
    let d = ahead(swing + (b.f[0]).atan2(b.f[1]) + std::f64::consts::FRAC_PI_2);
    let at = |k: f64| [m[0] + d[0] * k, m[1] + d[1] * k];
    let back = [m[0] - d[0] * 0.2, m[1] - d[1] * 0.2];
    w.boil = 0.4;
    w.strand(&[back, m, at(0.2)], 0.17, VOLE, 85);
    w.tuft(at(0.25), 0.055, VOLE, 14, 86);
    w.tuft(at(0.29), 0.018, BLACK, 5, 87);
    w.strand(
        &[back, [back[0] - d[0] * 0.18, back[1] - d[1] * 0.18 - 0.06]],
        0.02,
        VOLE,
        88,
    );
    w.boil = 0.0;
}

/// Snow thrown up round the dive: tufts flung out and settling.
fn spray(w: &mut Wool, c: [f64; 2], d: f64, snow: bool, caught: bool) {
    let y = if snow { SNOW } else { GRASS };
    let n = if caught { 10 } else { 7 };
    let mut rng = Rng::new(0x5_9A);
    for k in 0..n {
        let a = k as f64 / n as f64 * std::f64::consts::TAU + rng.signed() * 0.3;
        let r = 0.12 + (0.5 + 0.3 * rng.unit()) * (1.0 - (-d * 5.0).exp());
        let p = [c[0] + a.sin() * r, c[1] + a.cos() * r];
        let size = 0.05 * (1.0 - d / 1.0).max(0.2);
        w.tuft(p, size, y, 9, 120 + k);
    }
}

/// Where a point of the meadow is on the screen, in points (for the demo and the plans).
pub fn point(view: &View, p: [f64; 2]) -> [f64; 2] {
    let q = view.px(p);
    [q[0] / view.ppp, q[1] / view.ppp]
}
