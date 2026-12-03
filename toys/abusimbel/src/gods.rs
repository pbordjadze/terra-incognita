//! The four gods on their bench in the sanctuary, left to right as you look in: Ptah (skullcap, straight
//! beard, wrapped like a mummy, holding his staff), Amun-Re (two tall plumes), Ramesses deified (the nemes
//! and the double crown) and Re-Horakhty (falcon-headed, the sun's disc on his head). The statues are
//! weathered now and sit still; here they are drawn as a 1930s Cairo cartoon would draw them, rubber hose:
//! round bodies, round heads, white gloves on hose arms. Their thrones are painted on the background
//! (`thrones`); the gods themselves are cels, drawn again each drawing (`paint`). Asleep in the dark, a god
//! sits as the statue does, hands on his knees. When the sun reaches his face his eyes pop open and he comes
//! alive: his body squashes and stretches on the darbuka's beat outside, his head bobs, his arms wave. Ptah
//! sleeps on.

use crate::brush::Brush;
use crate::sun::GODS;
use crate::view::{View, SY};

/// The gods' front (m along the axis), a little in front of the back wall.
pub const Z: f64 = 59.25;

const STONE: f32 = 0.56;
const SHADE: f32 = 0.38;
const INK: f32 = 0.08;
const GLOVE: f32 = 0.9;

/// The head: its centre's height (m) and radius (m across; drawn round on the screen).
const HEAD_Y: f64 = 1.95;
const HEAD_R: f64 = 0.2;

/// A god's own frame: metres across from his centre and up from the floor, to the screen.
struct G<'a> {
    v: &'a View,
    x: f64,
}

impl G<'_> {
    fn p(&self, x: f64, y: f64) -> [f32; 2] {
        self.v.at([self.x + x, y, Z])
    }
    /// pixels a metre across
    fn k(&self) -> f32 {
        self.v.scale(Z) as f32
    }
    fn poly(&self, pts: &[[f64; 2]]) -> Vec<[f32; 2]> {
        pts.iter().map(|q| self.p(q[0], q[1])).collect()
    }
    fn rect(&self, x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<[f32; 2]> {
        self.poly(&[[x0, y1], [x1, y1], [x1, y0], [x0, y0]])
    }
}

/// How a god moves this drawing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// awake, 0..1 (his eyes' opening)
    pub awake: f32,
    /// waving both arms high (a tap on him), 0..1
    pub wave: f32,
    /// the darbuka's beat, in beats
    pub beat: f64,
    /// where the light is, -1..1, for his eyes to look at
    pub look: f32,
}

/// Paints the thrones onto the background: each a back and two side blocks, in shade.
pub fn thrones(b: &mut Brush, v: &View) {
    for x in GODS {
        let g = G { v, x };
        b.fill(&g.rect(-0.47, 0.47, 0.46, 1.78), 0.4, 0.34, 2.0);
        for s in [-1.0, 1.0] {
            slab(
                b,
                &g,
                &[
                    [s * 0.34, 0.47],
                    [s * 0.47, 0.47],
                    [s * 0.47, 1.14],
                    [s * 0.34, 1.14],
                ],
                SHADE + 0.03,
                SHADE - 0.05,
            );
        }
    }
}

/// Draws the four gods' cels for this drawing.
pub fn paint(b: &mut Brush, v: &View, poses: [Pose; 4]) {
    for (i, x) in GODS.iter().enumerate() {
        let g = G { v, x: *x };
        let pose = poses[i];
        let a = pose.awake.clamp(0.0, 1.0) as f64;
        let ph = std::f64::consts::TAU * (pose.beat + i as f64 * 0.25);
        // squash on the beat, stretch off it; a little sway side to side
        let sq = a * ph.cos();
        let sway = a * 0.04 * (ph * 0.5).sin();
        if i == 0 {
            ptah(b, &g);
        } else {
            seated(b, &g, pose, sq, sway, ph);
        }
        let hc = [sway, HEAD_Y + 0.05 * sq.max(0.0) * a];
        head(b, &g, i, hc, pose);
    }
}

/// A god sitting on his throne, rubber hose: hose legs to big feet, a kilt over his lap, a round body, hose
/// arms in white gloves.
fn seated(b: &mut Brush, g: &G, pose: Pose, sq: f64, sway: f64, ph: f64) {
    let k = g.k();
    let a = pose.awake as f64;
    // the legs, and the feet tapping on the beat
    for s in [-1.0, 1.0] {
        let lift = a * 0.05 * (ph + s * 1.6).sin().max(0.0);
        let knee = [s * 0.2, 1.02];
        let foot = [s * 0.21, 0.58 + lift];
        hose(
            b,
            &[g.p(knee[0], knee[1]), g.p(foot[0], foot[1])],
            0.13 * k,
            STONE,
        );
        let f0 = g.p(s * 0.12, foot[1] - 0.06);
        let f1 = g.p(s * 0.31, foot[1] - 0.06);
        b.p.line(f0, f1, 0.08 * k + 1.4 * b.ppp, 0.8, [INK, 0.0, 0.0, 1.0]);
        b.p.line(f0, f1, 0.08 * k, 0.8, [STONE - 0.08, 0.0, 0.0, 1.0]);
    }
    // the kilt over the lap
    slab(
        b,
        g,
        &[[-0.33, 0.96], [0.33, 0.96], [0.29, 1.18], [-0.29, 1.18]],
        STONE + 0.1,
        STONE + 0.02,
    );
    // the body: a round belly squashing and stretching, sitting on the kilt
    let (rx, ry) = (0.31 * (1.0 + 0.08 * sq), 0.34 * (1.0 - 0.08 * sq));
    let (cx, cy) = (sway * 0.5, 1.15 + ry);
    let body: Vec<[f64; 2]> = (0..20)
        .map(|j| {
            let t = j as f64 / 20.0 * std::f64::consts::TAU;
            // a little narrower at the top: a pear
            let w = rx * (1.0 - 0.18 * t.sin().max(0.0));
            [cx + w * t.cos(), cy + ry * t.sin()]
        })
        .collect();
    slab(b, g, &body, STONE + 0.02, STONE - 0.06);
    // a fold of shade down his right side, and the navel
    b.line(
        g.p(cx + rx * 0.55, cy + ry * 0.5),
        g.p(cx + rx * 0.7, cy - ry * 0.4),
        1.3,
        SHADE,
    );
    b.dot(g.p(cx, cy - ry * 0.35), 0.012 * k, SHADE - 0.1);
    // the arms: asleep, hands on the knees; awake, they wave on the beat; tapped, both up high
    let shoulder_y = cy + ry * 0.75;
    for s in [-1.0, 1.0] {
        let sh = [cx + s * rx * 0.85, shoulder_y];
        let rest = [s * 0.19, 1.1];
        let swing = (ph + if s > 0.0 { 0.0 } else { std::f64::consts::PI }).sin();
        let dance = [s * (0.52 + 0.06 * swing), shoulder_y + 0.12 + 0.14 * swing];
        let high = [s * (0.38 + 0.05 * swing), HEAD_Y + 0.45];
        let up = (a * 0.85).max(pose.wave as f64);
        let target = if pose.wave as f64 > a * 0.85 {
            high
        } else {
            dance
        };
        let hand = [
            rest[0] + (target[0] - rest[0]) * up,
            rest[1] + (target[1] - rest[1]) * up,
        ];
        // the elbow bows out, as a hose bends
        let el = [
            (sh[0] + hand[0]) * 0.5 + s * (0.14 - 0.06 * up),
            (sh[1] + hand[1]) * 0.5 - 0.05,
        ];
        let pts: Vec<[f32; 2]> = (0..=8)
            .map(|j| {
                let t = j as f64 / 8.0;
                let u = 1.0 - t;
                g.p(
                    u * u * sh[0] + 2.0 * u * t * el[0] + t * t * hand[0],
                    u * u * sh[1] + 2.0 * u * t * el[1] + t * t * hand[1],
                )
            })
            .collect();
        hose(b, &pts, 0.1 * k, STONE - 0.02);
        glove(b, g.p(hand[0], hand[1]), 0.075 * k);
    }
}

/// A hose: an inked tube `w` px wide through the points.
fn hose(b: &mut Brush, pts: &[[f32; 2]], w: f32, tone: f32) {
    let r = w * 0.5;
    for s in pts.windows(2) {
        b.p.line(s[0], s[1], r + 1.3 * b.ppp, 0.8, [INK, 0.0, 0.0, 1.0]);
    }
    for s in pts.windows(2) {
        b.p.line(s[0], s[1], r, 0.8, [tone, 0.0, 0.0, 1.0]);
    }
}

/// A white glove, inked round, its cuff.
fn glove(b: &mut Brush, c: [f32; 2], r: f32) {
    b.dot(c, r + 1.3 * b.ppp, INK);
    b.dot(c, r, GLOVE);
    b.p.ring(c, r * 0.55, 1.0 * b.ppp, 0.7, [GLOVE - 0.25, 0.0, 0.0, 1.0]);
}

/// A block of stone: filled, inked round.
fn slab(b: &mut Brush, g: &G, pts: &[[f64; 2]], top: f32, bottom: f32) {
    let p = g.poly(pts);
    b.fill(&p, top, bottom, 2.0);
    let mut ring = p.clone();
    ring.push(p[0]);
    b.polyline(&ring, 1.3, INK);
}

/// Ptah: wrapped close like a mummy, his hands together at his chest on his staff, asleep.
fn ptah(b: &mut Brush, g: &G) {
    let k = g.k();
    let body: Vec<[f64; 2]> = (0..=12)
        .map(|j| {
            let t = j as f64 / 12.0 * std::f64::consts::PI;
            [0.3 * t.cos(), 1.6 + 0.16 * t.sin()]
        })
        .chain([[-0.27, 0.5], [0.27, 0.5]])
        .collect();
    slab(b, g, &body, STONE - 0.02, SHADE);
    let mut y = 0.64;
    while y < 1.55 {
        b.line(g.p(-0.26, y), g.p(0.26, y + 0.03), 0.9, SHADE - 0.06);
        y += 0.13;
    }
    // the staff, held upright in both fists
    hose(b, &[g.p(0.0, 0.52), g.p(0.0, 2.3)], 0.05 * k, STONE + 0.06);
    hose(
        b,
        &[g.p(-0.08, 2.3), g.p(0.08, 2.3)],
        0.05 * k,
        STONE + 0.06,
    );
    for y in [1.38, 1.22] {
        b.dot(g.p(0.0, y), 0.08 * k + 1.3 * b.ppp, INK);
        b.dot(g.p(0.0, y), 0.08 * k, STONE + 0.02);
    }
}

/// The head at `hc` (m in his frame), its face, and the crown each god wears; the eyes as `pose` has them.
fn head(b: &mut Brush, g: &G, i: usize, hc: [f64; 2], pose: Pose) {
    let k = g.k();
    let r = (HEAD_R * k as f64) as f32;
    // the head's top, in his frame's metres (the lens draws a metre up SY times a metre across)
    let top = hc[1] + HEAD_R / SY;
    match i {
        2 => {
            // the nemes: a striped cloth falling behind the head to the shoulders
            let n = g.poly(&[
                [hc[0] - 0.24, top - 0.02],
                [hc[0] + 0.24, top - 0.02],
                [hc[0] + 0.34, hc[1] - 0.2],
                [hc[0] - 0.34, hc[1] - 0.2],
            ]);
            b.fill(&n, STONE - 0.04, SHADE, 1.5);
            let mut y = hc[1] - 0.17;
            while y < top - 0.04 {
                for s in [-1.0, 1.0] {
                    b.line(
                        g.p(hc[0] + s * 0.31, y),
                        g.p(hc[0] + s * 0.21, y),
                        1.0,
                        SHADE - 0.08,
                    );
                }
                y += 0.06;
            }
        }
        3 => {
            let n = g.poly(&[
                [hc[0] - 0.22, top - 0.02],
                [hc[0] + 0.22, top - 0.02],
                [hc[0] + 0.28, hc[1] - 0.18],
                [hc[0] - 0.28, hc[1] - 0.18],
            ]);
            b.fill(&n, SHADE + 0.04, SHADE - 0.04, 1.5);
        }
        _ => {}
    }
    let c = g.p(hc[0], hc[1]);
    b.dot(c, r + 1.4 * b.ppp, INK);
    b.dot(c, r, STONE + 0.06);
    crown(b, g, i, hc, top);
    face(b, i, c, r, pose);
}

/// What each wears on his head.
fn crown(b: &mut Brush, g: &G, i: usize, hc: [f64; 2], top: f64) {
    let k = g.k();
    let x = hc[0];
    match i {
        0 => {
            // the skullcap
            let cap = g.poly(&[
                [x - 0.2, top - 0.1],
                [x - 0.14, top],
                [x + 0.14, top],
                [x + 0.2, top - 0.1],
            ]);
            b.fill(&cap, 0.3, 0.26, 1.0);
        }
        1 => {
            // the twin plumes on a low cap
            slab(
                b,
                g,
                &[
                    [x - 0.13, top - 0.02],
                    [x + 0.13, top - 0.02],
                    [x + 0.12, top + 0.06],
                    [x - 0.12, top + 0.06],
                ],
                SHADE,
                SHADE,
            );
            for s in [-1.0, 1.0] {
                let pl = [
                    [x + s * 0.01, top + 0.05],
                    [x + s * 0.11, top + 0.05],
                    [x + s * 0.09, top + 0.78],
                    [x + s * 0.02, top + 0.81],
                ];
                slab(b, g, &pl, STONE + 0.06, STONE - 0.06);
                let mut y = top + 0.15;
                while y < top + 0.75 {
                    b.line(
                        g.p(x + s * 0.02, y),
                        g.p(x + s * 0.095, y - 0.03),
                        0.8,
                        SHADE,
                    );
                    y += 0.09;
                }
            }
        }
        2 => {
            // the double crown: the red crown's rim, the white crown's tall bulb
            let c = [
                [x - 0.18, top - 0.03],
                [x + 0.18, top - 0.03],
                [x + 0.16, top + 0.17],
                [x + 0.08, top + 0.19],
                [x + 0.07, top + 0.5],
                [x - 0.07, top + 0.5],
                [x - 0.09, top + 0.19],
                [x - 0.16, top + 0.17],
            ];
            slab(b, g, &c, STONE + 0.08, STONE - 0.04);
            b.dot(g.p(x, top + 0.51), 0.07 * k, STONE + 0.08);
        }
        _ => {
            // the sun's disc, with its cobra
            let d = g.p(x, top + 0.17);
            b.dot(d, 0.21 * k + 1.4 * b.ppp, INK);
            b.dot(d, 0.21 * k, STONE + 0.14);
            hose(b, &[g.p(x, top), g.p(x, top + 0.06)], 0.04 * k, SHADE);
        }
    }
}

/// The face: eyes shut in the dark, popping open round and pie-cut in the light; a beak for the falcon, a
/// nose and a mouth for the rest, smiling when awake; a beard for the gods who wear one.
fn face(b: &mut Brush, i: usize, c: [f32; 2], r: f32, pose: Pose) {
    let o = pose.awake.clamp(0.0, 1.0);
    let ink = |b: &mut Brush, pts: &[[f32; 2]]| b.polyline(pts, 1.4, INK);
    // the beard (not the falcon's), hanging from the chin
    if i < 3 {
        let w = r * 0.16;
        let bt = [c[0], c[1] + r * 1.55];
        b.p.line(
            [c[0], c[1] + r * 0.9],
            bt,
            w + 1.3 * b.ppp,
            0.8,
            [INK, 0.0, 0.0, 1.0],
        );
        b.p.line([c[0], c[1] + r * 0.9], bt, w, 0.8, [SHADE, 0.0, 0.0, 1.0]);
    }
    for s in [-1.0f32, 1.0] {
        let e = [c[0] + s * r * 0.38, c[1] - r * 0.12];
        if o < 0.3 {
            let w = r * 0.2;
            ink(
                b,
                &[
                    [e[0] - w, e[1] - w * 0.15],
                    [e[0], e[1] + w * 0.35],
                    [e[0] + w, e[1] - w * 0.15],
                ],
            );
            continue;
        }
        let er = r * (0.2 + 0.1 * o);
        b.dot(e, er + 1.2 * b.ppp, INK);
        b.dot(e, er, 0.96);
        // the pupil, black with a wedge cut out of it: the pie-cut eye
        let pc = [e[0] + pose.look * er * 0.3, e[1] + er * 0.12];
        b.dot(pc, er * 0.6, 0.02);
        b.p.line(
            [pc[0] + er * 0.08, pc[1] - er * 0.12],
            [pc[0] + er * 0.3, pc[1] - er * 0.42],
            er * 0.12,
            0.6,
            [0.96, 0.0, 0.0, 1.0],
        );
        if o < 0.8 {
            b.p.line(
                [e[0] - er, e[1] - er * 0.4],
                [e[0] + er, e[1] - er * 0.4],
                er * 0.55,
                0.6,
                [STONE + 0.06, 0.0, 0.0, 1.0],
            );
        }
    }
    if i == 3 {
        // the falcon's hooked beak
        let bk = [
            [c[0] - r * 0.22, c[1] + r * 0.05],
            [c[0] + r * 0.22, c[1] + r * 0.05],
            [c[0] + r * 0.05, c[1] + r * 0.7],
            [c[0] - r * 0.08, c[1] + r * 0.45],
        ];
        b.fill(&bk, SHADE - 0.1, SHADE - 0.14, 1.0);
        let mut ring = bk.to_vec();
        ring.push(bk[0]);
        ink(b, &ring);
        return;
    }
    // the nose, and a mouth that turns up as he wakes
    b.dot([c[0], c[1] + r * 0.2], r * 0.1, STONE - 0.08);
    let w = r * (0.3 + 0.12 * o);
    let lift = r * 0.18 * o;
    ink(
        b,
        &[
            [c[0] - w, c[1] + r * 0.5 - lift * 0.4],
            [c[0], c[1] + r * 0.55 + lift],
            [c[0] + w, c[1] + r * 0.5 - lift * 0.4],
        ],
    );
}
