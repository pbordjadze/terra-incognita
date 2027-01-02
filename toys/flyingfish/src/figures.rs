//! The three animals as a designer of 1960 would cut them down: flat shapes of gouache, the colour laid a
//! little off the ink (a printed poster's register, which the cartoons of that school copied on purpose),
//! and only a few ink lines, where they say something (a fin's rays, an eye, a mouth). Each is drawn in its
//! own frame: metres along its body (u forward, v up), turned by its pitch, at its place in pixels.

use crate::cel::Sheet;
use crate::palette::*;

/// Where a figure stands on the sheet: its middle in pixels, pixels a metre, its pitch (radians, up
/// positive) and the colour's offset from the ink, pixels.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub at: [f32; 2],
    pub k: f32,
    pub pitch: f32,
    pub off: [f32; 2],
    pub ppp: f32,
    /// squashed flat (positive: longer and lower) or stretched (negative), as a cartoon takes a blow
    pub squash: f32,
}

impl Frame {
    pub fn p(&self, u: f32, v: f32) -> [f32; 2] {
        let (u, v) = (u * (1.0 + self.squash), v * (1.0 - self.squash));
        let (s, c) = self.pitch.sin_cos();
        let x = u * c - v * s;
        let y = u * s + v * c;
        [self.at[0] + x * self.k, self.at[1] - y * self.k]
    }
    /// The same point for the paint, off the ink.
    pub fn q(&self, u: f32, v: f32) -> [f32; 2] {
        let p = self.p(u, v);
        [p[0] + self.off[0], p[1] + self.off[1]]
    }
    fn pts(&self, uv: &[[f32; 2]], paint: bool, out: &mut Vec<[f32; 2]>) {
        out.clear();
        for &[u, v] in uv {
            out.push(if paint { self.q(u, v) } else { self.p(u, v) });
        }
    }
    fn line_w(&self) -> f32 {
        (self.k * 0.012).clamp(0.6 * self.ppp, 2.4 * self.ppp)
    }
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The fish as it is drawn: spread is how far its fins are open (0 folded, 1 a glider), beat its tail's
/// swing (-1..1), tip how far the fins are tipped down.
#[derive(Clone, Copy, Debug, Default)]
pub struct FishPose {
    pub spread: f32,
    pub beat: f32,
    pub tip: f32,
}

const FISH_TOP: [[f32; 2]; 7] = [
    [0.55, 0.0],
    [0.5, 0.06],
    [0.32, 0.105],
    [0.05, 0.11],
    [-0.2, 0.08],
    [-0.36, 0.045],
    [-0.42, 0.03],
];
const FISH_BOTTOM: [[f32; 2]; 6] = [
    [-0.42, -0.03],
    [-0.36, -0.045],
    [-0.2, -0.075],
    [0.05, -0.1],
    [0.32, -0.085],
    [0.5, -0.045],
];

/// Hirundichthys affinis, the fourwing flying fish of Barbados: a blue back, a silver belly, the long
/// pectoral fins and the pelvic pair behind them, the tail's lower lobe longer than the upper.
pub fn fish(s: &mut Sheet, f: Frame, pose: FishPose, buf: &mut Vec<[f32; 2]>) {
    let wl = f.line_w();
    let sw = pose.beat * 0.22;
    // the tail: two lobes, the lower longer (it is the one that sculls)
    let up = [[-0.4, 0.02], [-0.64, 0.17 + sw * 0.4], [-0.57, 0.01]];
    let low = [[-0.4, -0.02], [-0.76, -0.22 + sw], [-0.6, -0.01]];
    for lobe in [up, low] {
        f.pts(&lobe, true, buf);
        s.fill(buf, FISH_FIN_DARK, 1.0);
        f.pts(&lobe, false, buf);
        s.ink(buf, true, INK, &|_| wl * 0.7);
    }
    // the far fins, behind the body
    wing(s, f, pose, -0.06, 0.72, buf);
    // the body: silver, then the blue back over it
    let mut body: Vec<[f32; 2]> = FISH_TOP.iter().chain(FISH_BOTTOM.iter()).copied().collect();
    f.pts(&body, true, buf);
    s.fill(buf, FISH_BELLY, 1.0);
    body.clear();
    body.extend_from_slice(&FISH_TOP);
    body.extend_from_slice(&[[-0.3, 0.0], [0.0, 0.01], [0.3, 0.0], [0.52, -0.005]]);
    f.pts(&body, true, buf);
    s.fill(buf, FISH_BACK, 1.0);
    // the ink: the back's line and the belly's, not closed (the poster's economy)
    f.pts(&FISH_TOP, false, buf);
    s.ink(buf, false, INK, &|i| wl * (1.2 - 0.12 * i as f32));
    f.pts(&FISH_BOTTOM[1..], false, buf);
    s.ink(buf, false, INK, &|_| wl * 0.6);
    // the gill's curve and the eye, large, as these films drew eyes
    let gill = [[0.36, 0.07], [0.33, 0.0], [0.36, -0.06]];
    f.pts(&gill, false, buf);
    s.ink(buf, false, INK, &|_| wl * 0.6);
    let e = f.p(0.43, 0.02);
    s.disc(e, 0.05 * f.k, EYE_WHITE, 1.0);
    s.disc([e[0] + 0.012 * f.k, e[1]], 0.026 * f.k, INK, 1.0);
    // the near fins over the body
    wing(s, f, pose, 0.0, 1.0, buf);
}

/// One side's pectoral and pelvic fins: `lift` raises the far pair a little, `shade` darkens it.
fn wing(s: &mut Sheet, f: Frame, pose: FishPose, lift: f32, shade: f32, buf: &mut Vec<[f32; 2]>) {
    let wl = f.line_w() * 0.55;
    let sp = pose.spread;
    let dn = pose.tip * 0.18;
    // pectoral: from behind the head, folded along the body or spread long and wide
    let root = [0.27, 0.04 + lift];
    let tip = lerp([-0.12, 0.07], [-0.3, 0.46 - dn + lift], sp);
    let lead = lerp([0.12, 0.09], [0.05, 0.4 - dn + lift], sp);
    let trail = lerp([-0.05, 0.03], [-0.36, 0.22 - dn * 0.5 + lift], sp);
    let back = lerp([0.15, 0.02], [0.02, 0.05 + lift], sp);
    let pect = [root, lead, tip, trail, back];
    // pelvic: smaller, under the back half
    let proot = [-0.14, -0.05];
    let ptip = lerp([-0.3, -0.06], [-0.46, -0.27 - dn], sp);
    let plead = lerp([-0.2, -0.07], [-0.26, -0.24 - dn], sp);
    let ptrail = lerp([-0.3, -0.04], [-0.48, -0.12], sp);
    let pelv = [proot, plead, ptip, ptrail];
    let col = [
        FISH_FIN[0] * shade,
        FISH_FIN[1] * shade,
        FISH_FIN[2] * shade,
    ];
    for fin in [&pect[..], &pelv[..]] {
        f.pts(fin, true, buf);
        s.fill(buf, col, 0.88);
    }
    if shade < 1.0 {
        return;
    }
    // the rays, fanned from the root to the fin's edge: the fin's one drawn detail
    let edge = [lead, tip, trail];
    let mut ray = [[0.0f32; 2]; 2];
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let e = if t < 0.5 {
            lerp(edge[0], edge[1], t * 2.0)
        } else {
            lerp(edge[1], edge[2], t * 2.0 - 1.0)
        };
        ray[0] = f.p(root[0], root[1]);
        ray[1] = f.p(e[0], e[1]);
        s.ink(&ray, false, INK, &|i| {
            if i == 0 {
                wl * 1.2
            } else {
                wl * 0.5
            }
        });
    }
    f.pts(&pect[1..4], false, buf);
    s.ink(buf, false, INK, &|_| wl * 0.8);
}

const MAHI_TOP: [[f32; 2]; 7] = [
    [1.1, 0.02],
    [1.07, 0.2],
    [0.88, 0.34],
    [0.5, 0.33],
    [0.0, 0.25],
    [-0.6, 0.12],
    [-0.86, 0.05],
];
const MAHI_BOTTOM: [[f32; 2]; 6] = [
    [-0.86, -0.05],
    [-0.6, -0.1],
    [0.0, -0.21],
    [0.6, -0.25],
    [0.95, -0.16],
    [1.09, -0.06],
];

/// The dolphinfish (mahi-mahi, Coryphaena hippurus): a bull's square forehead, a dorsal fin from head to
/// tail, gold below and green-blue above. `open` is its mouth (0..1), `beat` its tail's swing.
pub fn mahi(s: &mut Sheet, f: Frame, open: f32, beat: f32, murk: f32, buf: &mut Vec<[f32; 2]>) {
    // deep down its paint is dulled to the water's (a second, darker set of its colours)
    let m = 0.62 * murk.clamp(0.0, 1.0);
    let dull = |c: [f32; 3]| {
        [
            c[0] + (SEA_DEEP[0] - c[0]) * m,
            c[1] + (SEA_DEEP[1] - c[1]) * m,
            c[2] + (SEA_DEEP[2] - c[2]) * m,
        ]
    };
    let wl = f.line_w() * 1.1;
    let sw = beat * 0.25;
    let tail = [
        [-0.82, 0.0],
        [-1.25, 0.42 + sw],
        [-1.05, 0.0 + sw * 0.5],
        [-1.25, -0.42 + sw],
    ];
    f.pts(&tail, true, buf);
    s.fill(buf, dull(MAHI_BACK), 1.0);
    f.pts(&tail, false, buf);
    s.ink(buf, true, INK, &|_| wl * 0.6);
    // the dorsal fin, all along the back
    let fin = [
        [0.9, 0.33],
        [0.7, 0.52],
        [0.2, 0.47],
        [-0.4, 0.3],
        [-0.7, 0.16],
        [-0.6, 0.12],
        [0.0, 0.25],
        [0.5, 0.33],
    ];
    f.pts(&fin, true, buf);
    s.fill(buf, dull(MAHI_FIN), 1.0);
    f.pts(&fin[..5], false, buf);
    s.ink(buf, false, INK, &|_| wl * 0.6);
    let mut body: Vec<[f32; 2]> = MAHI_TOP.iter().chain(MAHI_BOTTOM.iter()).copied().collect();
    f.pts(&body, true, buf);
    s.fill(buf, dull(MAHI_GOLD), 1.0);
    body.clear();
    body.extend_from_slice(&MAHI_TOP);
    body.extend_from_slice(&[[-0.6, 0.02], [0.0, 0.03], [0.6, 0.06], [1.0, 0.08]]);
    f.pts(&body, true, buf);
    s.fill(buf, dull(MAHI_BACK), 1.0);
    // its blue spots, in a loose row
    for (u, v) in [
        (0.5, -0.05),
        (0.2, -0.03),
        (-0.1, 0.0),
        (-0.35, -0.02),
        (0.05, -0.12),
    ] {
        s.disc(f.q(u, v), 0.035 * f.k, dull(MAHI_SPOT), 1.0);
    }
    f.pts(&MAHI_TOP, false, buf);
    s.ink(buf, false, INK, &|_| wl);
    f.pts(&MAHI_BOTTOM[1..], false, buf);
    s.ink(buf, false, INK, &|_| wl * 0.7);
    // the mouth: a line, or open for the take
    let o = open.clamp(0.0, 1.0) * 0.22;
    let mouth = [[1.1, 0.0 + o * 0.5], [0.86, -0.04], [1.08, -0.08 - o]];
    if o > 0.01 {
        f.pts(&mouth, false, buf);
        s.fill(buf, dull(MAHI_MOUTH), 1.0);
    }
    f.pts(&mouth, false, buf);
    s.ink(buf, false, INK, &|_| wl * 0.7);
    let e = f.p(0.86, 0.12);
    s.disc(e, 0.06 * f.k, dull(EYE_WHITE), 1.0);
    s.disc([e[0] + 0.015 * f.k, e[1]], 0.032 * f.k, INK, 1.0);
}

/// How the frigatebird holds its wings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    /// spread in the long crooked M, riding the wind; `flex` a slow flex of it
    Spread(f32),
    /// folding (0..1)
    Folding(f32),
    /// swept back for the stoop
    Swept,
}

/// The magnificent frigatebird: black, long crooked wings, a deep fork in its tail, a hooked bill and the
/// male's red throat. Drawn as its silhouette is known from below.
pub fn bird(s: &mut Sheet, f: Frame, hold: Hold, buf: &mut Vec<[f32; 2]>) {
    let wl = f.line_w();
    let wings: [[[f32; 2]; 5]; 2] = match hold {
        Hold::Swept => [
            // folded back for the stoop: two long blades tucked along the body, crooked at the wrist
            [
                [0.2, 0.06],
                [0.05, 0.32],
                [-0.95, 0.42],
                [-0.45, 0.16],
                [-0.1, 0.04],
            ],
            [
                [0.2, -0.02],
                [0.0, -0.16],
                [-0.85, -0.2],
                [-0.4, -0.08],
                [-0.1, -0.03],
            ],
        ],
        _ => {
            let (wrist, tip, trail) = match hold {
                Hold::Spread(flex) => (
                    [0.55, 0.55 + flex * 0.1],
                    [1.75, 0.15 - flex * 0.1],
                    [0.8, 0.3],
                ),
                Hold::Folding(u) => (
                    lerp([0.55, 0.55], [0.35, 0.75], u),
                    lerp([1.75, 0.15], [0.95, 0.35], u),
                    lerp([0.8, 0.3], [0.5, 0.42], u),
                ),
                Hold::Swept => ([0.55, 0.55], [1.75, 0.15], [0.8, 0.3]),
            };
            [-1.0f32, 1.0].map(|side| {
                [
                    [0.12 * side, 0.06],
                    [wrist[0] * side, wrist[1]],
                    [tip[0] * side, tip[1]],
                    [trail[0] * side, trail[1]],
                    [0.18 * side, -0.04],
                ]
            })
        }
    };
    for w in &wings {
        f.pts(w, true, buf);
        s.fill(buf, BIRD_BLACK, 1.0);
        f.pts(&w[..4], false, buf);
        s.ink(buf, false, INK, &|_| wl * 0.8);
    }
    // the body, the head and its hooked bill
    let body = [
        [0.45, 0.06],
        [0.3, 0.12],
        [-0.25, 0.08],
        [-0.45, 0.0],
        [-0.25, -0.08],
        [0.3, -0.1],
    ];
    f.pts(&body, true, buf);
    s.fill(buf, BIRD_BLACK, 1.0);
    let bill = [
        [0.45, 0.05],
        [0.85, 0.02],
        [0.88, -0.04],
        [0.82, -0.02],
        [0.45, -0.02],
    ];
    f.pts(&bill, true, buf);
    s.fill(buf, BIRD_BILL, 1.0);
    f.pts(&bill, false, buf);
    s.ink(buf, true, INK, &|_| wl * 0.5);
    s.disc(f.q(0.32, -0.08), 0.07 * f.k, BIRD_POUCH, 1.0);
    // the tail's long fork
    let fork = [
        [-0.42, 0.02],
        [-1.15, 0.14],
        [-0.7, 0.0],
        [-1.15, -0.14],
        [-0.42, -0.02],
    ];
    f.pts(&fork, true, buf);
    s.fill(buf, BIRD_BLACK, 1.0);
    let e = f.p(0.38, 0.04);
    s.disc(e, 0.03 * f.k, EYE_WHITE, 1.0);
}
