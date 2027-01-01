//! The barn's frame in the world: the deck on its stone walls, the bents (where each stands, how a rising one
//! twists between its two sides' angles), their pegs, the girts and plates that tie them, the rafters.
//! Metres; the deck's floor is y = 0, the barn runs along z away from the camera, its first bent the
//! farthest.

use crate::game::{BENTS, PEGS};
use crate::sheet::{lerp3, Ink, Sheet, V3};

/// Where each bent stands (z), the first raised the farthest.
pub fn bent_z(k: usize) -> f32 {
    30.0 - 4.0 * k as f32
}
/// The deck's near edge and far edge, its half width; the yard's level.
pub const DECK_NEAR: f32 = 4.2;
pub const DECK_FAR: f32 = 32.5;
pub const DECK_HALF: f32 = 6.2;
pub const YARD: f32 = -1.9;
/// The tie beam's and the top beam's heights on the bent, the outer and inner posts' places across.
pub const TIE: f32 = 4.0;
pub const TOP: f32 = 7.3;
pub const OUTER: f32 = 4.7;
pub const INNER: f32 = 1.8;
pub const PLATE: f32 = 6.0;
/// Timber thickness (ten inches).
const W: f32 = 0.26;

/// Each peg's place on the bent (across, up): where the tie beam meets the outer and inner posts, and the
/// top beam the inner posts.
pub const PEG_AT: [[f32; 2]; PEGS] = [
    [-OUTER, TIE],
    [-INNER, TIE],
    [-INNER, TOP],
    [INNER, TOP],
    [INNER, TIE],
    [OUTER, TIE],
];

/// How a bent lies or stands: its place, each side's angle (degrees from the floor), how far its posts shear
/// across (braces off), and how open its joints are (pegs off).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub z: f32,
    pub th: [f32; 2],
    pub shear: f32,
    pub gape: f32,
}

impl Pose {
    pub fn standing(k: usize) -> Pose {
        Pose {
            z: bent_z(k),
            th: [90.0; 2],
            shear: 0.0,
            gape: 0.0,
        }
    }

    /// A point on the bent (across `u`, up the posts `r`) in the world.
    pub fn at(&self, u: f32, r: f32) -> V3 {
        let k = ((u + OUTER) / (2.0 * OUTER)).clamp(0.0, 1.0);
        let th = (self.th[0] + (self.th[1] - self.th[0]) * k).to_radians();
        let lie = 0.14 * (1.0 - th.sin()).max(0.0);
        [
            u + self.shear * r * th.sin(),
            r * th.sin() + lie,
            self.z - r * th.cos(),
        ]
    }

    /// The bent's middle depth, for sorting it among the people.
    pub fn depth(&self) -> f32 {
        let a = self.at(0.0, TOP * 0.5);
        a[2]
    }
}

/// Its timbers, (across, up) to (across, up), and whether each is a brace.
const TIMBERS: [([f32; 2], [f32; 2], bool); 14] = [
    ([-OUTER, 0.0], [-OUTER, PLATE], false),
    ([OUTER, 0.0], [OUTER, PLATE], false),
    ([-INNER, 0.0], [-INNER, TOP + 0.3], false),
    ([INNER, 0.0], [INNER, TOP + 0.3], false),
    ([-OUTER - 0.15, TIE], [OUTER + 0.15, TIE], false),
    ([-INNER - 0.15, TOP], [INNER + 0.15, TOP], false),
    ([-OUTER, TIE - 1.5], [-OUTER + 1.5, TIE], true),
    ([OUTER, TIE - 1.5], [OUTER - 1.5, TIE], true),
    ([-INNER, TIE - 1.4], [-INNER - 1.4, TIE], true),
    ([INNER, TIE - 1.4], [INNER + 1.4, TIE], true),
    ([-INNER, TOP - 1.2], [-INNER + 1.2, TOP], true),
    ([INNER, TOP - 1.2], [INNER - 1.2, TOP], true),
    ([-INNER, TIE - 1.4], [-INNER + 1.4, TIE], true),
    ([INNER, TIE - 1.4], [INNER - 1.4, TIE], true),
];
/// How many timbers a bent has.
pub const TIMBER_COUNT: usize = TIMBERS.len();

/// New-hewn oak, as the plate takes it (brown is dark on collodion).
pub fn oak() -> Ink {
    Ink::tone(0.42)
}

/// Draws a bent (`laid`: how many of its timbers are carried out yet, all of them = `TIMBER_COUNT`; braces left out
/// with `braces` off). `pegs`: each peg's ink, or None where it isn't driven (a stub stands out).
pub fn bent(
    sh: &mut Sheet,
    p: &Pose,
    laid: usize,
    braces: bool,
    pegs: Option<&[Option<Ink>; PEGS]>,
    ghost: f32,
) {
    let ink = oak().ghost(ghost);
    for (a, b, brace) in TIMBERS.iter().take(laid) {
        if *brace && !braces {
            continue;
        }
        // an open joint: the beam stands off its posts
        let lift = if !brace && (a[1] - b[1]).abs() < 0.01 {
            p.gape
        } else {
            0.0
        };
        let a3 = p.at(a[0], a[1] - lift);
        let b3 = p.at(b[0], b[1] - lift);
        let w = if *brace { W * 0.7 } else { W };
        sh.timber(a3, b3, w, if *brace { ink.shade(0.9) } else { ink }, -1.0);
    }
    if let Some(pegs) = pegs {
        for (i, at) in PEG_AT.iter().enumerate() {
            let c = p.at(at[0], at[1]);
            let Some(pc) = sh.cam.project(c) else {
                continue;
            };
            let s = sh.cam.scale(pc[2]);
            match pegs[i] {
                Some(ink) => sh.oval(
                    [pc[0], pc[1] - 0.04 * s],
                    0.11 * s,
                    0.08 * s,
                    ink.ghost(ghost),
                ),
                None => {
                    // not driven: the pin stands proud of the timber
                    let up = sh.cam.project([c[0], c[1] + 0.55, c[2]]);
                    if let Some(up) = up {
                        sh.seg(
                            [pc[0], pc[1]],
                            [up[0], up[1]],
                            0.11 * s,
                            0.1 * s,
                            Ink::tone(0.86).ghost(ghost),
                        );
                        sh.oval(
                            [up[0], up[1]],
                            0.07 * s,
                            0.045 * s,
                            Ink::tone(0.97).ghost(ghost),
                        );
                    }
                }
            }
        }
    }
}

/// A peg's place in the world on a bent posed so.
pub fn peg_world(p: &Pose, i: usize) -> V3 {
    let a = PEG_AT[i.min(PEGS - 1)];
    p.at(a[0], a[1])
}

/// The deck, its boards, the stone walls under its near end and its left side, and the ramp up its right.
pub fn deck(sh: &mut Sheet) {
    let (n, f, hw) = (DECK_NEAR, DECK_FAR, DECK_HALF);
    sh.plane(
        [[-hw, 0.0, n], [hw, 0.0, n], [hw, 0.0, f], [-hw, 0.0, f]],
        Ink::tone(0.34),
    );
    // the boards, along the barn: each a plank of its own tone, butted end to end, the seams dark
    let h = crate::game::hash;
    let bw = 0.3;
    let mut x = -hw;
    let mut k = 0u64;
    while x < hw - 0.01 {
        let x1 = (x + bw).min(hw);
        let mut z = n - 3.0 * h(k, 11) as f32;
        let mut j = 0u64;
        while z < f {
            let len = 3.0 + 2.5 * h(k, j + 40) as f32;
            let (z0, z1) = (z.max(n), (z + len).min(f));
            let tone = 0.5 + 0.17 * h(k * 13 + j, 21) as f32;
            sh.plane(
                [
                    [x + 0.015, 0.001, z0],
                    [x1 - 0.015, 0.001, z0],
                    [x1 - 0.015, 0.001, z1 - 0.02],
                    [x + 0.015, 0.001, z1 - 0.02],
                ],
                Ink::tone(tone),
            );
            // the grain's long streaks
            let gx = x + bw * (0.25 + 0.5 * h(k, j + 77) as f32);
            sh.plane(
                [
                    [gx - 0.01, 0.002, z0 + 0.2],
                    [gx + 0.01, 0.002, z0 + 0.2],
                    [gx + 0.01, 0.002, z1 - 0.3],
                    [gx - 0.01, 0.002, z1 - 0.3],
                ],
                Ink::tone(tone * 0.86),
            );
            z += len;
            j += 1;
        }
        x = x1;
        k += 1;
    }
    stones(sh, [-hw, YARD, n], [hw, YARD, n], 0x51);
    stones(sh, [-hw, YARD, n], [-hw, YARD, f], 0x73);
    // the bank: the earth ramp up to the floor at the right
    sh.plane(
        [
            [hw, YARD, n - 5.0],
            [hw + 3.4, YARD, n - 5.0],
            [hw + 3.4, 0.0, n + 3.0],
            [hw, 0.0, n + 3.0],
        ],
        Ink::tone(0.5),
    );
}

/// A wall of field stone laid in rough courses, from `a` to `b` along the yard, up to the floor: lime
/// mortar (white on the plate) between grey stones of every size.
fn stones(sh: &mut Sheet, a: V3, b: V3, seed: u64) {
    let len = ((b[0] - a[0]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
    sh.plane(
        [a, b, [b[0], 0.0, b[2]], [a[0], 0.0, a[2]]],
        Ink::tone(0.62),
    );
    let h = crate::game::hash;
    let mut y0 = YARD;
    let mut row = 0u64;
    while y0 < -0.05 {
        let rh = 0.22 + 0.2 * h(seed + row, 3) as f32;
        let y1 = (y0 + rh).min(0.0);
        let mut s = -0.3 * h(seed, row) as f32;
        let mut k = 0u64;
        while s < len {
            let r = h(seed + row * 101, k) as f32;
            let wdt = 0.3 + 0.75 * r;
            let e = (s + wdt).min(len);
            let t0 = (s.max(0.0) + 0.03) / len;
            let t1 = (e - 0.03) / len;
            let tone = 0.26 + 0.26 * h(seed ^ 0x99, k * 7 + row) as f32;
            let lo = y0 + 0.03 + 0.04 * h(k, row + 5) as f32;
            let hi = y1 - 0.03 - 0.05 * h(k + 9, row) as f32;
            let p = |t: f32, y: f32| {
                let q = lerp3(a, b, t.clamp(0.0, 1.0));
                [q[0], y, q[2]]
            };
            let tm = (t0 + t1) * 0.5;
            sh.plane(
                [p(t0, lo + 0.03), p(tm, lo), p(t1, lo + 0.04), p(t1, hi)],
                Ink::tone(tone),
            );
            sh.plane(
                [
                    p(t0, lo + 0.03),
                    p(t1, hi),
                    p(tm, hi + 0.02),
                    p(t0, hi - 0.03),
                ],
                Ink::tone(tone * 0.92),
            );
            s = e;
            k += 1;
        }
        y0 = y1;
        row += 1;
    }
}

/// The girts tying each standing bent to the one before it, at the tie beam's height on the outer posts.
pub fn girts(sh: &mut Sheet, standing: usize) {
    for k in 1..standing.min(BENTS) {
        for u in [-OUTER, OUTER] {
            sh.timber(
                [u, TIE, bent_z(k - 1)],
                [u, TIE, bent_z(k)],
                W * 0.9,
                oak(),
                -1.0,
            );
        }
    }
}

/// The plates along the posts' tops, `up` of the way up (0..1), and `rafters` pairs of rafters on them.
pub fn roof(sh: &mut Sheet, up: f32, rafters: usize) {
    let (far, near) = (bent_z(0) + 0.3, bent_z(BENTS - 1) - 0.3);
    let y = 1.0 + (PLATE - 1.0) * up.clamp(0.0, 1.0);
    for u in [-OUTER, OUTER] {
        sh.timber([u, y, far], [u, y, near], W, oak(), -1.0);
    }
    let n = 2 * (BENTS - 1) + 1;
    for i in 0..rafters.min(n) {
        let z = far - (far - near) * i as f32 / (n - 1) as f32;
        let ridge = [0.0, PLATE + 3.9, z];
        sh.timber([-OUTER - 0.4, PLATE, z], ridge, W * 0.6, oak(), -1.0);
        sh.timber([OUTER + 0.4, PLATE, z], ridge, W * 0.6, oak(), -1.0);
    }
}
