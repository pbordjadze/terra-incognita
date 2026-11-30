//! The show's slides, painted the long way (`glass.rs`): for each of the five hand-held furo a slide of five
//! panes side by side, slid through the gate to change the picture (the youkiza and Willis accounts,
//! SOURCES.md):
//!
//! 0. the lantern in the hands, still slack, its flame just caught;
//! 1. the lantern in the hands, filled out and bright;
//! 2. the lantern pulling at the hands: lifted, the arms stretched up after it, the flame tall;
//! 3. the lantern let go, full and bright (guttering, it dims under the cloth);
//! 4. the crown on fire.
//!
//! And for the furo on stands: the valley at Shifen (the hills, the old street on the railway, the crowd) and
//! the full moon of the first lunar month.

use crate::glass::*;
use crate::rng::{fbm, Rng};

/// A pane's size on the slide (px).
pub const CELL: [usize; 2] = [256, 352];
/// Panes on a lantern slide, and slides: one for each hand-held furo, and the last for the lantern a finger
/// holds (its own paper and its own wish, so it is never mistaken for the crowd's).
pub const PANES: usize = 5;
pub const SLIDES: usize = 6;
/// The finger's slide.
pub const YOURS: usize = SLIDES - 1;
/// The valley's pane (px), and the moon's beside it on the same plate.
pub const VALLEY: [usize; 2] = [512, 1110];
pub const MOON_PX: usize = 256;
/// The far lanterns' long slide, pulled up through its gate (px), under the moon on the scenery plate.
pub const FAR: [usize; 2] = [256, 854];
/// The washi tile (px).
pub const WASHI: usize = 512;

/// Where the lantern's ring sits in its pane (0..1 down), so the troupe can hold it at the hands.
pub const RING_V: f32 = 0.80;
/// How far a pulling lantern rises in its pane against the hands, as a share of the pane's height.
pub const LIFT: f32 = 0.06;
/// The lantern's body from crown to ring, as a share of the pane's height.
pub const BODY_V: f32 = RING_V - 0.085;

/// The two faces' papers, one a slide (the near face left of the seam, the far right).
const PAPERS: [(Dye, Dye); SLIDES] = [
    (BENI, KIHADA),
    (TAIDAI, GOFUN),
    (KIHADA, BENI),
    (GOFUN, SHU),
    (SHU, KIHADA),
    (GOFUN, GOFUN),
];

/// Characters brushed on the faces, as strokes in a unit box (平安 大吉 太平 天 吉, and 福 for the finger's).
const PING: &[&[[f32; 2]]] = &[
    &[[0.15, 0.15], [0.85, 0.15]],
    &[[0.33, 0.27], [0.40, 0.42]],
    &[[0.67, 0.27], [0.60, 0.42]],
    &[[0.06, 0.53], [0.94, 0.53]],
    &[[0.5, 0.15], [0.5, 0.97]],
];
const AN: &[&[[f32; 2]]] = &[
    &[[0.49, 0.0], [0.53, 0.12]],
    &[[0.12, 0.18], [0.12, 0.32]],
    &[[0.12, 0.2], [0.88, 0.2], [0.84, 0.32]],
    &[[0.46, 0.34], [0.30, 0.66], [0.72, 0.97]],
    &[[0.66, 0.40], [0.47, 0.76], [0.18, 0.97]],
    &[[0.06, 0.62], [0.94, 0.62]],
];
const DA: &[&[[f32; 2]]] = &[
    &[[0.08, 0.36], [0.92, 0.36]],
    &[[0.5, 0.04], [0.48, 0.46], [0.12, 0.96]],
    &[[0.52, 0.44], [0.90, 0.96]],
];
/// 太: 大 with its dot.
const TAI: &[&[[f32; 2]]] = &[
    &[[0.08, 0.36], [0.92, 0.36]],
    &[[0.5, 0.04], [0.48, 0.46], [0.12, 0.96]],
    &[[0.52, 0.44], [0.90, 0.96]],
    &[[0.42, 0.70], [0.52, 0.84]],
];
/// 福, the finger's lantern's one wish, big.
const FU: &[&[[f32; 2]]] = &[
    &[[0.17, 0.02], [0.24, 0.12]],
    &[[0.04, 0.26], [0.32, 0.26], [0.08, 0.58]],
    &[[0.2, 0.42], [0.2, 0.98]],
    &[[0.24, 0.58], [0.34, 0.70]],
    &[[0.46, 0.06], [0.96, 0.06]],
    &[[0.53, 0.16], [0.53, 0.36]],
    &[[0.53, 0.16], [0.89, 0.16], [0.89, 0.36]],
    &[[0.53, 0.35], [0.89, 0.35]],
    &[[0.49, 0.46], [0.49, 0.98]],
    &[[0.49, 0.46], [0.94, 0.46], [0.94, 0.98]],
    &[[0.49, 0.97], [0.94, 0.97]],
    &[[0.715, 0.46], [0.715, 0.98]],
    &[[0.49, 0.72], [0.94, 0.72]],
];
const NONE: &[&[[f32; 2]]] = &[];
const JI: &[&[[f32; 2]]] = &[
    &[[0.15, 0.17], [0.85, 0.17]],
    &[[0.5, 0.02], [0.5, 0.44]],
    &[[0.25, 0.42], [0.75, 0.42]],
    &[[0.26, 0.58], [0.26, 0.96]],
    &[[0.26, 0.58], [0.74, 0.58], [0.74, 0.96]],
    &[[0.26, 0.93], [0.74, 0.93]],
];
const TIAN: &[&[[f32; 2]]] = &[
    &[[0.2, 0.18], [0.8, 0.18]],
    &[[0.06, 0.46], [0.94, 0.46]],
    &[[0.5, 0.18], [0.46, 0.56], [0.14, 0.96]],
    &[[0.52, 0.52], [0.9, 0.96]],
];

/// The lantern's shape this pane: how full (0 slack .. 1 taut).
struct Shape {
    cx: f32,
    top: f32,
    ring: f32,
    top_half: f32,
    ring_half: f32,
    sag: f32,
    seam: f32,
    lean: f32,
}

impl Shape {
    fn new(full: f32, seed: u32) -> Shape {
        let (w, h) = (CELL[0] as f32, CELL[1] as f32);
        let mut r = Rng::new(seed);
        Shape {
            cx: w * 0.5 + r.range(-3.0, 3.0),
            top: h * (0.085 + 0.12 * (1.0 - full)),
            ring: h * RING_V,
            top_half: w * (0.30 + 0.095 * full),
            ring_half: w * 0.27,
            sag: h * 0.06 * (1.0 - full),
            seam: w * 0.055,
            lean: r.range(-2.0, 2.0) * (1.0 - full),
        }
    }

    /// The body's outline (px), crown to ring, the bottom edge following the ring's near arc.
    fn outline(&self, seed: u32) -> Vec<[f32; 2]> {
        let mut pts = Vec::new();
        let n = 24;
        let wob = |v: f32, side: f32| (fbm(v * 6.0, side, seed, 2) - 0.5) * self.sag * 0.6;
        // left side, ring up to the crown's corner
        for i in 0..=n {
            let v = i as f32 / n as f32;
            let y = self.ring + (self.top + 18.0 - self.ring) * v;
            let half = self.ring_half + (self.top_half - self.ring_half) * v.powf(0.8);
            let bulge = 6.0 * (v * std::f32::consts::PI).sin() * (1.0 - self.sag / 30.0).max(0.2);
            pts.push([self.cx - half - bulge + wob(v, 1.0) + self.lean * v, y]);
        }
        // the crown: rounded corners, a slight dome when full, a dent when slack
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let x = self.cx + (u * 2.0 - 1.0) * (self.top_half - 4.0) + self.lean;
            let corner = 18.0 * (1.0 - (1.0 - (2.0 * u - 1.0).abs()).min(0.12) / 0.12);
            let dome = -6.0 * (u * std::f32::consts::PI).sin()
                + self.sag * (u * std::f32::consts::PI).sin();
            pts.push([x, self.top + corner + dome]);
        }
        for i in 0..=n {
            let v = 1.0 - i as f32 / n as f32;
            let y = self.ring + (self.top + 18.0 - self.ring) * v;
            let half = self.ring_half + (self.top_half - self.ring_half) * v.powf(0.8);
            let bulge = 6.0 * (v * std::f32::consts::PI).sin() * (1.0 - self.sag / 30.0).max(0.2);
            pts.push([self.cx + half + bulge + wob(v, 2.0) + self.lean * v, y]);
        }
        // the near arc of the ring
        for i in 1..n {
            let u = 1.0 - i as f32 / n as f32;
            let a = u * std::f32::consts::PI;
            pts.push([
                self.cx + a.cos() * self.ring_half,
                self.ring + a.sin() * 9.0,
            ]);
        }
        pts
    }
}

/// What one pane shows.
#[derive(Clone, Copy, PartialEq)]
enum Pane {
    HeldSlack,
    HeldFull,
    /// pulling at the hands: lifted in its pane, the arms stretched up after it
    Pulling,
    Full,
    Burning,
}

const ORDER: [Pane; PANES] = [
    Pane::HeldSlack,
    Pane::HeldFull,
    Pane::Pulling,
    Pane::Full,
    Pane::Burning,
];

/// Paints one pane of slide `s` into `g` at column `col` (its own pixels only).
fn lantern(g: &mut Glass, s: usize, col: usize, pane: Pane) {
    let seed = (s * 31 + col) as u32 * 7717 + 3;
    let full = if pane == Pane::HeldSlack { 0.0 } else { 1.0 };
    let mut shape = Shape::new(full, seed);
    if pane == Pane::Pulling {
        shape.top -= LIFT * CELL[1] as f32;
        shape.ring -= LIFT * CELL[1] as f32;
    }
    let ox = (col * CELL[0]) as f32;
    let outline: Vec<[f32; 2]> = shape
        .outline(seed)
        .iter()
        .map(|p| [p[0] + ox, p[1]])
        .collect();
    let cx = shape.cx + ox;
    let seam_x = cx + shape.seam;
    let (near, far) = PAPERS[s];
    let flame: f32 = match pane {
        Pane::HeldSlack => 0.45,
        Pane::Burning => 1.3,
        Pane::Pulling => 1.2,
        _ => 1.0,
    };
    let deep: f32 = match pane {
        Pane::HeldSlack => 1.25,
        Pane::Burning => 0.7,
        Pane::Pulling => 0.85,
        _ => 1.0,
    };
    let (top, ring) = (shape.top, shape.ring);
    let glow_y = ring - 40.0;
    let o2 = outline.clone();
    let body = move |p: [f32; 2]| poly_sdf(p, &o2);
    let shade = move |p: [f32; 2]| {
        let v = ((p[1] - top) / (ring - top)).clamp(0.0, 1.0);
        let gx = (p[0] - cx) / 62.0;
        let gy = (p[1] - glow_y) / 105.0;
        let glow = (-(gx * gx + gy * gy) * 0.5).exp() * flame.min(1.0);
        // the paper deep at the crown, lit through low down where the flame is
        deep * (0.38 + 1.55 * (1.0 - v).powf(1.3)) * (1.0 - 0.8 * glow)
    };
    // the two faces: the near one left of the seam, a little deeper where it turns away
    let b1 = body.clone();
    g.fill(
        &outline,
        &move |p| b1(p).max(p[0] - seam_x),
        near,
        Wash::new(0.75)
            .streak(0.3, std::f32::consts::FRAC_PI_2)
            .pool(0.9, 6.0),
        &shade,
    );
    let b2 = body.clone();
    g.fill(
        &outline,
        &move |p| b2(p).max(seam_x - p[0]),
        far,
        Wash::new(0.95)
            .streak(0.3, std::f32::consts::FRAC_PI_2)
            .pool(0.9, 6.0),
        &shade,
    );
    if pane == Pane::HeldSlack {
        creases(g, &outline, seed);
    }
    wishes(g, &shape, ox, s);
    // the frame's lines: outline and seam in sumi, thick and thin
    let mut closed = outline.clone();
    closed.push(outline[0]);
    g.stroke(
        &closed,
        &|u| 2.2 + 1.6 * (u * 37.0).sin().abs(),
        SUMI,
        1.6,
        0.0,
    );
    g.stroke(
        &[
            [seam_x, top + 6.0],
            [seam_x - 2.0 + shape.lean * 0.5, ring + 8.0],
        ],
        &|u| 1.6 + 1.0 * u,
        SUMI,
        1.2,
        0.5,
    );
    ring_and_flame(g, &shape, ox, pane, flame);
    if pane == Pane::Burning {
        crown_fire(g, &shape, ox, seed);
    }
    if matches!(pane, Pane::HeldSlack | Pane::HeldFull | Pane::Pulling) {
        hands(g, &shape, ox, seed);
    }
}

/// A slack lantern's creases: darker folds where the paper hangs.
fn creases(g: &mut Glass, outline: &[[f32; 2]], seed: u32) {
    let mut r = Rng::new(seed ^ 0xC4EA);
    let o = outline.to_vec();
    for _ in 0..7 {
        let i = r.u() as usize % o.len();
        let a = o[i];
        let c = o.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
        let c = [c[0] / o.len() as f32, c[1] / o.len() as f32];
        let k = r.range(0.25, 0.6);
        let b = [
            a[0] + (c[0] - a[0]) * k,
            a[1] + (c[1] - a[1]) * k + r.range(-10.0, 25.0),
        ];
        g.stroke(&[a, b], &|u| 5.0 * (1.0 - u) + 1.0, SUMI, 0.35, 0.6);
    }
}

/// The wishes brushed on the faces: two characters down each.
fn wishes(g: &mut Glass, shape: &Shape, ox: f32, s: usize) {
    if s == YOURS {
        // one big 福 across the near face
        let size = 74.0;
        let x0 = ox + shape.cx - shape.top_half * 0.62 + shape.lean * 0.3;
        let y = shape.top + (shape.ring - shape.top) * 0.24;
        for st in FU {
            let pts: Vec<[f32; 2]> = st
                .iter()
                .map(|p| [x0 + p[0] * size, y + p[1] * size * 1.1])
                .collect();
            g.stroke(&pts, &|u| 7.0 - 2.5 * u, SUMI, 2.2, 0.5);
        }
        return;
    }
    let sets: [[&[&[[f32; 2]]]; 4]; 5] = [
        [PING, AN, DA, JI],
        [TAI, PING, JI, NONE],
        [DA, JI, PING, AN],
        [TIAN, NONE, PING, AN],
        [JI, NONE, TAI, PING],
    ];
    let set = sets[s % 5];
    let size = 30.0;
    let y0 = shape.top + (shape.ring - shape.top) * 0.22;
    for (face, cx) in [
        (0, shape.cx - shape.top_half * 0.48),
        (1, shape.cx + shape.seam + shape.top_half * 0.42),
    ] {
        for k in 0..2 {
            let ch = set[face * 2 + k];
            let x0 = ox + cx - size * 0.5 + shape.lean * 0.3;
            let y = y0 + k as f32 * (size + 10.0);
            let squash = if face == 1 { 0.82 } else { 1.0 };
            for st in ch {
                let pts: Vec<[f32; 2]> = st
                    .iter()
                    .map(|p| [x0 + p[0] * size * squash, y + p[1] * size])
                    .collect();
                g.stroke(&pts, &|u| 3.6 - 1.6 * u, SUMI, 1.1, 0.7);
            }
        }
    }
}

/// The bamboo ring, the wires and the burning wad of joss paper at its middle.
fn ring_and_flame(g: &mut Glass, shape: &Shape, ox: f32, pane: Pane, flame: f32) {
    let cx = shape.cx + ox;
    let ring = shape.ring;
    let mut back = Vec::new();
    let mut front = Vec::new();
    for i in 0..=32 {
        let a = i as f32 / 32.0 * std::f32::consts::PI;
        back.push([cx + a.cos() * shape.ring_half, ring - a.sin() * 9.0]);
        front.push([cx + a.cos() * shape.ring_half, ring + a.sin() * 9.0]);
    }
    let wad = [cx, ring + 4.0];
    for side in [-1.0f32, 1.0] {
        g.stroke(
            &[[cx + side * shape.ring_half, ring], wad],
            &|_| 1.2,
            SUMI,
            0.9,
            0.0,
        );
    }
    if pane != Pane::Burning || flame > 0.0 {
        // the flame: clear glass with a breath of yellow, a tongue rising from the wad
        let hgt = 82.0 * flame.min(1.0);
        let wid = 17.0 * flame.clamp(0.5, 1.0);
        let tongue: Vec<[f32; 2]> = (0..=20)
            .map(|i| {
                let a = i as f32 / 20.0 * std::f32::consts::TAU;
                let y = -a.cos() * 0.5 + 0.5;
                let x = a.sin() * wid * (1.0 - y).powf(0.7) * (y * 3.0).min(1.0);
                [cx + x, wad[1] + 6.0 - y * hgt]
            })
            .collect();
        let t2 = tongue.clone();
        let dye = KIHADA;
        let dens = 0.22;
        g.fill(
            &tongue,
            &move |p| poly_sdf(p, &t2),
            dye,
            Wash::new(dens).pool(1.2, 3.0).blotch(0.1),
            &|_| 1.0,
        );
    }
    g.stroke(&back, &|_| 3.2, TAN, 1.0, 0.0);
    g.stroke(
        &front,
        &|u| 3.6 + 1.4 * (u * 9.0).sin().abs(),
        TAN,
        1.7,
        0.0,
    );
    g.stroke(&front, &|_| 1.2, SUMI, 0.8, 0.0);
}

/// The crown alight: the paper burnt black in ragged patches and flames standing off the top.
fn crown_fire(g: &mut Glass, shape: &Shape, ox: f32, seed: u32) {
    let cx = shape.cx + ox;
    let top = shape.top;
    let mut r = Rng::new(seed ^ 0xF1AE);
    // a hole burnt through the crown, blacked
    let hole: Vec<[f32; 2]> = (0..16)
        .map(|i| {
            let a = i as f32 / 16.0 * std::f32::consts::TAU;
            let rr = 34.0 + r.range(-10.0, 10.0);
            [
                cx + 10.0 + a.cos() * rr * 1.3,
                top + 40.0 + a.sin() * rr * 0.7,
            ]
        })
        .collect();
    let h2 = hole.clone();
    g.black(&hole, &move |p| poly_sdf(p, &h2));
    for k in 0..7 {
        let x = cx + (k as f32 - 3.0) * 26.0 + r.range(-8.0, 8.0);
        let hgt = r.range(40.0, 95.0);
        let base = top + 28.0 + r.range(-6.0, 10.0);
        let tongue: Vec<[f32; 2]> = (0..=16)
            .map(|i| {
                let a = i as f32 / 16.0 * std::f32::consts::TAU;
                let y = -a.cos() * 0.5 + 0.5;
                let bend = (y * 3.0).sin() * 9.0 * if k % 2 == 0 { 1.0 } else { -1.0 };
                [x + a.sin() * 15.0 * (1.0 - y) + bend * y, base - y * hgt]
            })
            .collect();
        let t2 = tongue.clone();
        let dye = if k % 3 == 0 { SHU } else { TAIDAI };
        g.fill(
            &tongue,
            &move |p| poly_sdf(p, &t2),
            dye,
            Wash::new(0.35).pool(1.5, 4.0),
            &|_| 1.0,
        );
    }
}

/// The hands holding the ring: two arms up from below, sleeves of indigo, hands warm in the lantern's light.
fn hands(g: &mut Glass, shape: &Shape, ox: f32, seed: u32) {
    let cx = shape.cx + ox;
    let ring = shape.ring;
    let h = CELL[1] as f32;
    let mut r = Rng::new(seed ^ 0x4A4D);
    let quad = |pts: Vec<[f32; 2]>| {
        let p2 = pts.clone();
        (pts, move |p: [f32; 2]| poly_sdf(p, &p2))
    };
    for side in [-1.0f32, 1.0] {
        let hx = cx + side * (shape.ring_half - 4.0);
        let grip = [hx, ring + 2.0];
        let elbow = [hx + side * r.range(16.0, 28.0), h + 6.0];
        // the forearm, bare and lamplit, from the sleeve's cuff to the wrist
        let cuff = [
            grip[0] + (elbow[0] - grip[0]) * 0.55,
            grip[1] + (elbow[1] - grip[1]) * 0.55,
        ];
        let (arm, arm_sdf) = quad(vec![
            [grip[0] - 7.0, grip[1] + 8.0],
            [grip[0] + 7.0, grip[1] + 8.0],
            [cuff[0] + 10.0, cuff[1]],
            [cuff[0] - 10.0, cuff[1]],
        ]);
        g.fill(
            &arm,
            &arm_sdf,
            HADA,
            Wash::new(0.9).pool(0.8, 3.0).streak(0.2, 1.2),
            &move |p| {
                // lit from the lantern above: paler toward the wrist
                0.7 + 0.9 * ((p[1] - grip[1]) / 50.0).clamp(0.0, 1.0)
            },
        );
        // the sleeve: wide, dark indigo, its top edge caught by the light
        let (sleeve, sleeve_sdf) = quad(vec![
            [cuff[0] - 15.0, cuff[1] - 2.0],
            [cuff[0] + 15.0, cuff[1] - 2.0],
            [elbow[0] + 24.0, h + 4.0],
            [elbow[0] - 24.0, h + 4.0],
        ]);
        g.fill(
            &sleeve,
            &sleeve_sdf,
            AI,
            Wash::new(2.4).streak(0.4, 1.3),
            &|_| 1.0,
        );
        g.scrape(
            &[[cuff[0] - 14.0, cuff[1]], [cuff[0] + 14.0, cuff[1]]],
            &|_| 2.4,
            AI,
            0.9,
        );
        // the hand closed round the bamboo: a fist, the fingers over the ring
        let (fist, fist_sdf) = quad(
            (0..16)
                .map(|i| {
                    let a = i as f32 / 16.0 * std::f32::consts::TAU;
                    [grip[0] + a.cos() * 11.0, grip[1] + 2.0 + a.sin() * 10.0]
                })
                .collect(),
        );
        g.fill(
            &fist,
            &fist_sdf,
            HADA,
            Wash::new(0.6).pool(0.9, 3.0),
            &|_| 1.0,
        );
        let mut edge = fist.clone();
        edge.push(fist[0]);
        g.stroke(
            &edge,
            &|u| 1.2 + 0.8 * (u * 6.0).sin().abs(),
            SUMI,
            1.3,
            0.0,
        );
        for k in 0..3 {
            let x = grip[0] - 6.0 + k as f32 * 6.0;
            g.stroke(
                &[[x, grip[1] - 6.0], [x + side * 1.0, grip[1] + 3.0]],
                &|_| 1.1,
                SUMI,
                0.9,
                0.3,
            );
        }
        let mut arm_edge = arm.clone();
        arm_edge.push(arm[0]);
        g.stroke(&arm_edge, &|_| 1.3, SUMI, 1.1, 0.0);
    }
}

/// The lantern plate: `SLIDES` rows of `PANES` panes. Painted a row at a time (`row`), for `warm`.
pub fn lantern_row(row: usize) -> Glass {
    let mut g = Glass::new(CELL[0] * PANES, CELL[1], 0x1A27 + row as u32 * 101);
    for (col, pane) in ORDER.iter().enumerate() {
        lantern(&mut g, row, col, *pane);
    }
    g.scratches(6);
    g
}

/// The moon of the Lantern Festival, the first full moon of the year, with its hare's shadow.
pub fn moon() -> Glass {
    let n = MOON_PX as f32;
    let mut g = Glass::new(MOON_PX, MOON_PX, 0x300A);
    let c = [n * 0.5, n * 0.5];
    let rad = n * 0.40;
    let disc: Vec<[f32; 2]> = (0..64)
        .map(|i| {
            let a = i as f32 / 64.0 * std::f32::consts::TAU;
            [c[0] + a.cos() * rad, c[1] + a.sin() * rad]
        })
        .collect();
    let sdf = move |p: [f32; 2]| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - rad;
    g.fill(
        &disc,
        &sdf,
        MOON,
        Wash::new(0.5).pool(0.5, 10.0).streak(0.15, 0.3),
        &|_| 1.0,
    );
    // the seas, laid in a thin grey-blue glaze
    g.glaze(
        &disc,
        &sdf,
        AI,
        Wash::new(0.32).blotch(0.0).streak(0.0, 0.0),
        &move |p| {
            let m = fbm(p[0] * 0.022, p[1] * 0.022, 0x5EA, 4);
            ((m - 0.52) * 4.0).clamp(0.0, 1.0)
        },
    );
    g
}

/// The washi screen's fibres: a tile of kozo paper's clouds and long fibres (R, 0..255; 128 is average).
pub fn washi(n: usize) -> Vec<u8> {
    let mut v = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            // tileable clouds: noise on a torus by summing shifted copies' blend
            let (u, w) = (x as f32 / n as f32, y as f32 / n as f32);
            let f = |a: f32, b: f32| fbm(a * 9.0, b * 9.0, 0xAA51, 4);
            let c = f(u, w) * (1.0 - u) * (1.0 - w)
                + f(u - 1.0, w) * u * (1.0 - w)
                + f(u, w - 1.0) * (1.0 - u) * w
                + f(u - 1.0, w - 1.0) * u * w;
            v[y * n + x] = (c - 0.5) * 0.9;
        }
    }
    let mut r = Rng::new(0xF1BE);
    for _ in 0..(n * n / 420) {
        let (mut x, mut y) = (r.f() * n as f32, r.f() * n as f32);
        let mut a = r.f() * std::f32::consts::TAU;
        let len = r.range(20.0, 90.0) as usize;
        let k = r.range(-0.35, 0.5);
        for _ in 0..len {
            let (ix, iy) = (
                (x as isize).rem_euclid(n as isize) as usize,
                (y as isize).rem_euclid(n as isize) as usize,
            );
            v[iy * n + ix] += k;
            a += r.gauss() * 0.08;
            x += a.cos();
            y += a.sin();
        }
    }
    v.iter()
        .map(|x| ((0.5 + x * 0.5).clamp(0.0, 1.0) * 255.0) as u8)
        .collect()
}

/// The long slide of far lanterns: the festival's hundreds, far off over the valley, tiny and many, painted on
/// a strip of glass that a projectionist pulls slowly up through a furo on its stand.
pub fn far() -> Glass {
    let (w, h) = (FAR[0] as f32, FAR[1] as f32);
    let mut g = Glass::new(FAR[0], FAR[1], 0xFA4);
    let mut r = Rng::new(0xFA45);
    let mut placed: Vec<[f32; 2]> = Vec::new();
    let mut tries = 0;
    while placed.len() < 44 && tries < 4000 {
        tries += 1;
        let p = [r.range(14.0, w - 14.0), r.range(12.0, h - 12.0)];
        if placed
            .iter()
            .any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 38.0)
        {
            continue;
        }
        placed.push(p);
        let size = r.range(4.5, 9.0);
        let (tw, bw) = (size * 0.42, size * 0.3);
        let body = vec![
            [p[0] - tw, p[1] - size * 0.5],
            [p[0] + tw, p[1] - size * 0.5],
            [p[0] + bw, p[1] + size * 0.5],
            [p[0] - bw, p[1] + size * 0.5],
        ];
        let b2 = body.clone();
        let dye = [KIHADA, TAIDAI, SHU, GOFUN][r.u() as usize % 4];
        let bottom = p[1] + size * 0.5;
        g.fill(
            &body,
            &move |q| poly_sdf(q, &b2),
            dye,
            Wash::new(0.8).pool(0.6, 1.5).streak(0.0, 0.0),
            &move |q| 0.5 + 0.9 * ((bottom - q[1]) / size).clamp(0.0, 1.0),
        );
    }
    g
}
