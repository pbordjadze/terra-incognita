//! The drawing under everything, made once for a screen: the cartoonist's pencil guides (the whole nest's
//! outline and every chamber's door, drawn first and rubbed back to a faint line, as the drawtoonists
//! did, so the ink has somewhere to go), the camelthorn in ink with its bark and its feathery crown, the
//! red dunes of the Kgalagadi washed in behind the dry riverbed, and the tufts of grass the straw comes
//! from.

use crate::ink::{self, pen, wash, wash_line, View, BARK, INKS, LEAF, PENCIL, SAND, STRAW};
use crate::nest;
use toy_kit::paint::Painter;

/// A small seeded stream, so the drawing is the same every time.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed | 1)
    }
    pub fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f64 / u32::MAX as f64
    }
    pub fn pm(&mut self) -> f64 {
        self.f() * 2.0 - 1.0
    }
}

/// The tree's fork, where the trunk parts into its limbs.
pub const FORK: [f64; 2] = [0.03, 0.64];
const FOOT: [f64; 2] = [0.06, -0.03];
/// The limbs, out from the fork (through and over the nest).
pub const LIMBS: [[[f64; 2]; 3]; 5] = [
    [FORK, [-0.17, 0.9], [-0.5, 1.08]],
    [FORK, [-0.08, 0.98], [-0.24, 1.2]],
    [FORK, [0.05, 1.0], [0.07, 1.24]],
    [FORK, [0.15, 0.95], [0.31, 1.17]],
    [FORK, [0.22, 0.86], [0.52, 1.05]],
];

/// The far dunes' crest at `x`.
pub fn ridge(x: f64) -> f64 {
    0.11 + 0.03 * (x * 4.7 + 1.0).sin() + 0.018 * (x * 11.3 + 0.4).sin()
}

/// Everything under the nest and the birds, painted into the base layer.
pub fn draw(p: &mut Painter, v: &View) {
    let mut r = Rng::new(0x5EB0_A11E);
    guides(p, v, &mut r);
    ground(p, v, &mut r);
    tree(p, v, &mut r);
    grass(p, v, &mut r);
}

fn guides(p: &mut Painter, v: &View, r: &mut Rng) {
    // the nest's outline, sketched round twice and rubbed back
    for pass in 0..2 {
        let mut pts = Vec::with_capacity(8);
        let wob = 0.006 * (pass as f64 + 1.0);
        for i in 0..=96 {
            let th = i as f64 / 96.0 * std::f64::consts::TAU;
            let q = [
                nest::CENTRE[0] + (nest::RX + wob * r.pm()) * th.cos(),
                nest::CENTRE[1] + (nest::RY + wob * r.pm()) * th.sin() + 0.02 * th.sin().max(0.0),
            ];
            pts.push(q);
            // the eraser left it broken
            if pts.len() > 5 && r.f() < 0.25 {
                pen(p, v, &pts, 0.0022, PENCIL, 0.42, 1.0);
                pts.clear();
            }
        }
        pen(p, v, &pts, 0.0022, PENCIL, 0.42, 1.0);
    }
    // each chamber's door, and the tunnel up into it
    for k in 0..nest::CHAMBERS {
        let d = nest::door(k);
        let mut ring = [[0.0; 2]; 17];
        for (i, q) in ring.iter_mut().enumerate() {
            let th = i as f64 / 16.0 * std::f64::consts::TAU;
            *q = [
                d[0] + 0.016 * th.cos() + 0.001 * r.pm(),
                d[1] - 0.004 + 0.009 * th.sin(),
            ];
        }
        pen(p, v, &ring, 0.002, PENCIL, 0.45, 1.0);
        pen(
            p,
            v,
            &[[d[0] - 0.012, d[1]], [d[0] - 0.01, d[1] + 0.05]],
            0.0018,
            PENCIL,
            0.3,
            1.0,
        );
        pen(
            p,
            v,
            &[[d[0] + 0.012, d[1]], [d[0] + 0.01, d[1] + 0.05]],
            0.0018,
            PENCIL,
            0.3,
            1.0,
        );
    }
    // the tree's first lines, before the ink went over them
    pen(
        p,
        v,
        &[[FOOT[0] - 0.01, FOOT[1]], [FORK[0] - 0.012, FORK[1] + 0.01]],
        0.002,
        PENCIL,
        0.35,
        1.0,
    );
}

fn ground(p: &mut Painter, v: &View, r: &mut Rng) {
    let reach = v.reach() + 0.05;
    let bottom = v.bottom() - 0.05;
    // the riverbed: pale sand washed flat, the brush's strokes across
    for _ in 0..(260.0 * reach) as usize {
        let q = [r.pm() * reach, bottom * r.f()];
        wash(p, v, q, 0.035 + 0.03 * r.f(), [0.88, 0.74, 0.56], 0.09);
    }
    // the far dunes, red, washed in sections (the colourist's brush loaded and run out)
    let mut x = -reach;
    while x < reach {
        let top = ridge(x);
        let mut yy = top - 0.012;
        while yy > 0.0 {
            wash(p, v, [x + 0.01 * r.pm(), yy], 0.032, SAND, 0.3);
            yy -= 0.018;
        }
        x += 0.018;
    }
    // the crest in ink, and the dunes' far shoulders
    let mut crest = Vec::with_capacity(64);
    let mut x = -reach;
    while x <= reach {
        crest.push([x, ridge(x)]);
        x += 0.02;
    }
    pen(p, v, &crest, 0.0032, INKS[0], 0.85, 1.0);
    pen(
        p,
        v,
        &[[-reach, 0.0], [reach, 0.0]],
        0.002,
        INKS[0],
        0.6,
        1.0,
    );
    // a far camelthorn on the dune, small
    for &fx in &[-0.38, 0.41] {
        let base = [fx, ridge(fx) - 0.03];
        pen(
            p,
            v,
            &[base, [fx + 0.004, base[1] + 0.035]],
            0.003,
            INKS[0],
            0.8,
            1.0,
        );
        for k in 0..7 {
            let dx = (k as f64 - 3.0) * 0.009;
            pen(
                p,
                v,
                &[
                    [fx + dx, base[1] + 0.04 + 0.004 * r.pm()],
                    [fx + dx + 0.008, base[1] + 0.043],
                ],
                0.004,
                INKS[0],
                0.75,
                1.0,
            );
        }
    }
    // pebbles and grain in the bed: stipple
    for _ in 0..140 {
        let q = [r.pm() * reach, bottom + (0.0 - bottom) * r.f()];
        let s = 0.0015 + 0.002 * r.f();
        p.disc(
            v.px(q),
            (s * v.s) as f32,
            (0.5 * v.ppp) as f32,
            [INKS[0][0], INKS[0][1], INKS[0][2], 0.45],
        );
    }
}

fn tree(p: &mut Painter, v: &View, r: &mut Rng) {
    // the trunk: dark wash, two ink edges, the bark's fissures between
    let trunk = |f: f64, side: f64| -> [f64; 2] {
        let w = 0.032 - 0.012 * f;
        let x = FOOT[0] + (FORK[0] - FOOT[0]) * f + 0.012 * (f * 5.0).sin();
        [x + side * w, FOOT[1] + (FORK[1] - FOOT[1]) * f]
    };
    for i in 0..30 {
        let f = i as f64 / 30.0;
        wash_line(
            p,
            v,
            trunk(f, 0.0),
            trunk(f + 1.0 / 30.0, 0.0),
            0.03 - 0.01 * f,
            BARK,
            0.35,
        );
    }
    for side in [-1.0, 1.0] {
        let pts: Vec<[f64; 2]> = (0..=20).map(|i| trunk(i as f64 / 20.0, side)).collect();
        pen(p, v, &pts, 0.0045, INKS[0], 0.95, 1.0);
    }
    for _ in 0..34 {
        let f = r.f() * 0.95;
        let side = r.pm() * 0.8;
        let a = trunk(f, side);
        let b = trunk((f + 0.04 + 0.05 * r.f()).min(1.0), side + 0.15 * r.pm());
        pen(p, v, &[a, b], 0.0022, INKS[0], 0.8, 1.0);
    }
    // limbs: thick from the fork, thinner out; twigs off them
    for limb in &LIMBS {
        for k in 0..2 {
            let w = if k == 0 { 0.016 } else { 0.009 };
            wash_line(p, v, limb[k], limb[k + 1], w, BARK, 0.35);
            pen(p, v, &[limb[k], limb[k + 1]], w * 0.75, INKS[0], 0.95, 1.0);
        }
        for _ in 0..5 {
            let f = 0.3 + 0.7 * r.f();
            let a = [
                limb[1][0] + (limb[2][0] - limb[1][0]) * f,
                limb[1][1] + (limb[2][1] - limb[1][1]) * f,
            ];
            let b = [a[0] + 0.07 * r.pm(), a[1] + 0.03 + 0.05 * r.f()];
            pen(p, v, &[a, b], 0.003, INKS[0], 0.9, 1.0);
            leaves(p, v, b, r);
        }
        leaves(p, v, limb[2], r);
    }
    // the crown: a flat umbrella of leaf over the limbs' ends
    let mut x: f64 = -0.5;
    while x <= 0.52 {
        let y = 1.1 + 0.1 * (1.0 - (x / 0.52).powi(2)).max(0.0) + 0.015 * r.pm();
        leaves(p, v, [x, y], r);
        x += 0.07;
    }
}

/// A cluster of the camelthorn's fine leaves: a grey-green wash, scribbled over in short hooked strokes.
fn leaves(p: &mut Painter, v: &View, at: [f64; 2], r: &mut Rng) {
    // the crown is flat, an umbrella: washes laid long and level
    for _ in 0..3 {
        let a = [at[0] + 0.04 * r.pm(), at[1] + 0.012 * r.pm()];
        wash_line(
            p,
            v,
            [a[0] - 0.035, a[1]],
            [a[0] + 0.035, a[1] + 0.005 * r.pm()],
            0.022,
            LEAF,
            0.16,
        );
    }
    // the fine leaves: little feathered sprays, a midrib and its leaflets ticked either side
    for _ in 0..6 {
        let a = [at[0] + 0.055 * r.pm(), at[1] + 0.014 * r.pm()];
        let s = if r.f() < 0.5 { -1.0 } else { 1.0 };
        let len = 0.022 + 0.012 * r.f();
        let b = [a[0] + s * len, a[1] + 0.006 * r.pm()];
        pen(p, v, &[a, b], 0.0012, INKS[0], 0.75, 1.0);
        for k in 1..5 {
            let f = k as f64 / 5.0;
            let m = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            for up in [-1.0, 1.0] {
                pen(
                    p,
                    v,
                    &[m, [m[0] + s * 0.002, m[1] + up * 0.0045]],
                    0.001,
                    INKS[0],
                    0.65,
                    1.0,
                );
            }
        }
    }
    // a pod or two, the grey velvet "ears"
    if r.f() < 0.4 {
        let a = [at[0] + 0.03 * r.pm(), at[1] - 0.02];
        pen(
            p,
            v,
            &[a, [a[0] + 0.012, a[1] - 0.018], [a[0] + 0.004, a[1] - 0.03]],
            0.007,
            [0.55, 0.55, 0.5],
            0.8,
            1.0,
        );
    }
}

fn grass(p: &mut Painter, v: &View, r: &mut Rng) {
    let reach = v.reach();
    let bottom = v.bottom();
    let n = (40.0 * reach).round() as usize;
    for i in 0..n {
        let x = -reach + 2.0 * reach * (i as f64 + 0.5 * r.f()) / n as f64;
        if (x - FOOT[0]).abs() < 0.05 && r.f() < 0.6 {
            continue;
        }
        let depth = r.f().powf(1.5);
        let y = -0.01 - depth * (-bottom).min(0.45) * 0.85;
        tuft(p, v, [x, y], 0.06 + 0.07 * depth, r);
    }
}

/// A tuft of Bushman grass (Stipagrostis): a fan of pale stems, inked, the seed heads feathered.
fn tuft(p: &mut Painter, v: &View, at: [f64; 2], h: f64, r: &mut Rng) {
    wash(p, v, [at[0], at[1] + h * 0.35], h * 0.45, STRAW, 0.2);
    let stems = 6 + (r.f() * 5.0) as usize;
    for _ in 0..stems {
        let lean = r.pm() * 0.6;
        let tall = h * (0.6 + 0.4 * r.f());
        let tip = [at[0] + lean * tall * 0.7, at[1] + tall];
        let mid = [at[0] + lean * tall * 0.25, at[1] + tall * 0.55];
        pen(
            p,
            v,
            &[at, mid, tip],
            0.0018 + 0.001 * r.f(),
            INKS[0],
            0.85,
            1.0,
        );
        if r.f() < 0.5 {
            let s = [tip[0] + 0.012 * lean.signum(), tip[1] - 0.012];
            pen(
                p,
                v,
                &[tip, s],
                0.0012,
                ink::lerp3(INKS[0], STRAW, 0.5),
                0.8,
                1.0,
            );
        }
    }
}

/// The grass's foot under a point: where a weaver pulls a straw.
pub fn grass_at(x: f64) -> [f64; 2] {
    [x, 0.005]
}
