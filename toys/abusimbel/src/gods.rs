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
use crate::ink::{self, INK};
use crate::sun::GODS;
use crate::view::{View, SY};

/// The gods' front (m along the axis), a little in front of the back wall.
pub const Z: f64 = 59.25;

const STONE: f32 = 0.56;
const SHADE: f32 = 0.38;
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

/// Paints the thrones onto the background: one stone bench the four sit on, its seat's lip catching the
/// light, and a back to each throne behind each god.
pub fn thrones(b: &mut Brush, v: &View) {
    let g = G { v, x: 0.0 };
    let (x0, x1) = (GODS[0] - 0.5, GODS[3] + 0.5);
    for x in GODS {
        let t = G { v, x };
        let back = t.rect(-0.45, 0.45, 1.0, 1.86);
        ink::shape(b, &back, 0.5, 0.08, 2.2);
        // the cavetto's band along its top
        let band = t.rect(-0.45, 0.45, 1.78, 1.86);
        b.fill(&band, 0.58, 0.54, 1.5);
    }
    // the bench's front, in shade, and its seat's lip
    let front = g.rect(x0, x1, 0.46, 0.98);
    ink::shape(b, &front, SHADE + 0.02, 0.06, 2.6);
    let lip = g.rect(x0 - 0.03, x1 + 0.03, 0.96, 1.04);
    ink::shape(b, &lip, STONE + 0.06, 0.04, 2.2);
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

/// A god sitting on his throne, rubber hose: knees under a kilt over his lap, black hose shins bowing
/// down to big black shoes, a black body with a pale belly, black hose arms in white gloves.
fn seated(b: &mut Brush, g: &G, pose: Pose, sq: f64, sway: f64, ph: f64) {
    let k = g.k();
    let a = pose.awake as f64;
    lap(b, g, a, ph);
    // the body: a black pear squashing and stretching on the beat, a pale belly on it
    let (rx, ry) = (0.31 * (1.0 + 0.08 * sq), 0.34 * (1.0 - 0.08 * sq));
    let (cx, cy) = (sway * 0.5, 1.15 + ry);
    let body: Vec<[f64; 2]> = (0..24)
        .map(|j| {
            let t = j as f64 / 24.0 * std::f64::consts::TAU;
            let w = rx * (1.0 - 0.2 * t.sin().max(0.0));
            [cx + w * t.cos(), cy + ry * t.sin()]
        })
        .collect();
    ink::solid(b, &g.poly(&body));
    let belly = ink::oval(
        g.p(cx, cy - ry * 0.38),
        rx as f32 * 0.5 * k,
        ry as f32 * 0.46 * k * SY as f32,
        0.0,
        20,
    );
    ink::shape(b, &belly, STONE + 0.12, 0.08, 1.4);
    b.dot(g.p(cx, cy - ry * 0.45), 0.014 * k, INK);
    // the arms: asleep, hands on the knees; awake, they wave on the beat; tapped, both up high
    let shoulder_y = cy + ry * 0.72;
    for s in [-1.0, 1.0] {
        let sh = [cx + s * rx * 0.82, shoulder_y];
        let rest = [s * 0.2, 1.12];
        let swing = (ph + if s > 0.0 { 0.0 } else { std::f64::consts::PI }).sin();
        let dance = [s * (0.55 + 0.07 * swing), shoulder_y + 0.1 + 0.16 * swing];
        let high = [s * (0.4 + 0.05 * swing), HEAD_Y + 0.42];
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
        // the elbow bends out well past the line, as a hose does: the arm has no bones
        let el = [
            (sh[0] + hand[0]) * 0.5 + s * (0.3 - 0.12 * up),
            (sh[1] + hand[1]) * 0.5 - 0.12 + 0.1 * up,
        ];
        let pts = ink::curve(
            g.p(sh[0], sh[1]),
            g.p(el[0], el[1]),
            g.p(hand[0], hand[1]),
            10,
        );
        ink::taper(b, &pts, 0.05 * k, 0.03 * k, 0.008 * k, INK);
        let n = pts.len();
        let d = [pts[n - 1][0] - pts[n - 3][0], pts[n - 1][1] - pts[n - 3][1]];
        let l = d[0].hypot(d[1]).max(1e-3);
        glove(b, pts[n - 1], [d[0] / l, d[1] / l], 0.075 * k);
    }
}

/// His legs and lap: black hose shins bowing out to big black shoes that tap on the beat (`ph`) once
/// he is awake (`a`), and the pleated kilt over his thighs with his knees round under it.
fn lap(b: &mut Brush, g: &G, a: f64, ph: f64) {
    let k = g.k();
    for s in [-1.0, 1.0] {
        // the shins, bowed out like a hose, and the feet tapping on the beat
        let lift = a * 0.05 * (ph + s * 1.6).sin().max(0.0);
        let shin = ink::curve(
            g.p(s * 0.17, 1.0),
            g.p(s * 0.29, 0.8 + lift * 0.5),
            g.p(s * 0.22, 0.6 + lift),
            8,
        );
        ink::taper(b, &shin, 0.062 * k, 0.045 * k, 0.01 * k, INK);
        // the shoe: a big black oval pointing out, a shine on its toe
        let toe = g.p(s * 0.29, 0.56 + lift);
        let shoe = ink::oval(toe, 0.15 * k, 0.07 * k * SY as f32, s as f32 * -0.12, 18);
        ink::solid(b, &shoe);
        b.dot(
            [toe[0] + s as f32 * 0.06 * k, toe[1] - 0.05 * k],
            0.022 * k,
            0.82,
        );
    }
    // the lap: the kilt over his thighs, coming toward us, its hem dipping between the knees
    let kilt = g.poly(&[
        [-0.28, 1.22],
        [0.28, 1.22],
        [0.37, 1.04],
        [0.34, 0.96],
        [0.2, 0.93],
        [0.05, 0.97],
        [0.0, 1.0],
        [-0.05, 0.97],
        [-0.2, 0.93],
        [-0.34, 0.96],
        [-0.37, 1.04],
    ]);
    ink::shape(b, &kilt, STONE + 0.14, 0.08, 2.6);
    for x in [-0.2, -0.1, 0.1, 0.2] {
        ink::taper(
            b,
            &[g.p(x * 0.8, 1.2), g.p(x * 1.25, 1.0)],
            0.006 * k,
            0.002 * k,
            0.0,
            INK,
        );
    }
    // the knees, round under the cloth
    for s in [-1.0f32, 1.0] {
        let kn = g.p(s as f64 * 0.2, 1.0);
        ink::taper(
            b,
            &ink::curve(
                [kn[0] - 0.11 * k, kn[1] - 0.015 * k],
                [kn[0], kn[1] - 0.1 * k],
                [kn[0] + 0.11 * k, kn[1] - 0.015 * k],
                6,
            ),
            0.002 * k,
            0.002 * k,
            0.006 * k,
            INK,
        );
    }
}

/// A white glove at the end of a hose arm going `dir` (unit, px): a flared cuff, a round palm, three
/// fat fingers and a thumb, inked round as one shape, the fingers' lines drawn in.
fn glove(b: &mut Brush, c: [f32; 2], dir: [f32; 2], r: f32) {
    let rot = |a: f32, l: f32| {
        let (s, k) = a.sin_cos();
        [
            c[0] + l * (dir[0] * k - dir[1] * s),
            c[1] + l * (dir[0] * s + dir[1] * k),
        ]
    };
    let perp = [-dir[1], dir[0]];
    let wrist = [c[0] - dir[0] * r * 0.75, c[1] - dir[1] * r * 0.75];
    let cuff = [
        [wrist[0] - perp[0] * r * 0.62, wrist[1] - perp[1] * r * 0.62],
        [wrist[0] + perp[0] * r * 0.62, wrist[1] + perp[1] * r * 0.62],
    ];
    let lobes = [
        (rot(-0.55, r * 0.62), r * 0.34),
        (rot(0.0, r * 0.72), r * 0.36),
        (rot(0.55, r * 0.62), r * 0.34),
        (rot(1.5, r * 0.66), r * 0.26),
        (c, r * 0.72),
    ];
    let edge = 1.6 * b.ppp;
    b.p.line(cuff[0], cuff[1], r * 0.26 + edge, 0.8, [INK, 0.0, 0.0, 1.0]);
    for (q, rr) in lobes {
        b.dot(q, rr + edge, INK);
    }
    b.p.line(
        cuff[0],
        cuff[1],
        r * 0.26,
        0.8,
        [GLOVE - 0.06, 0.0, 0.0, 1.0],
    );
    for (q, rr) in lobes {
        b.dot(q, rr, GLOVE);
    }
    for a in [-0.28f32, 0.28] {
        b.line(rot(a, r * 0.35), rot(a, r * 0.85), 1.0, INK);
    }
}

/// Ptah: wrapped close like a mummy, his knees up under the shroud, his fists together on his staff,
/// asleep.
fn ptah(b: &mut Brush, g: &G) {
    let k = g.k();
    let mut body: Vec<[f64; 2]> = (0..=12)
        .map(|j| {
            let t = j as f64 / 12.0 * std::f64::consts::PI;
            [0.3 * t.cos(), 1.6 + 0.16 * t.sin()]
        })
        .collect();
    body.extend([
        [-0.28, 1.2],
        [-0.36, 1.02],
        [-0.3, 0.9],
        [-0.25, 0.55],
        [-0.31, 0.47],
        [0.31, 0.47],
        [0.25, 0.55],
        [0.3, 0.9],
        [0.36, 1.02],
        [0.28, 1.2],
    ]);
    ink::shape(b, &g.poly(&body), STONE, 0.14, 3.0);
    let mut y = 0.62;
    while y < 1.55 {
        ink::taper(
            b,
            &[g.p(-0.24, y), g.p(0.0, y + 0.03), g.p(0.24, y + 0.01)],
            0.002 * k,
            0.004 * k,
            0.003 * k,
            INK,
        );
        y += 0.13;
    }
    // the staff, black, held upright in both fists
    ink::taper(
        b,
        &[g.p(0.0, 0.5), g.p(0.0, 2.3)],
        0.03 * k,
        0.026 * k,
        0.0,
        INK,
    );
    ink::taper(
        b,
        &[g.p(-0.09, 2.3), g.p(0.09, 2.3)],
        0.03 * k,
        0.03 * k,
        0.0,
        INK,
    );
    for y in [1.38, 1.22] {
        b.dot(g.p(0.0, y), 0.085 * k + 1.6 * b.ppp, INK);
        b.dot(g.p(0.0, y), 0.085 * k, GLOVE - 0.1);
        b.line(g.p(-0.05, y), g.p(0.05, y), 1.0, INK);
    }
}

/// A block of stone in his frame's metres: filled, inked round.
fn slab(b: &mut Brush, g: &G, pts: &[[f64; 2]], top: f32, bottom: f32) {
    ink::shape(b, &g.poly(pts), top, top - bottom, 2.2);
}

/// The head at `hc` (m in his frame), its face, and the crown each god wears; the eyes as `pose` has them.
fn head(b: &mut Brush, g: &G, i: usize, hc: [f64; 2], pose: Pose) {
    let k = g.k();
    let r = (HEAD_R * k as f64) as f32;
    // the head's top, in his frame's metres (the lens draws a metre up SY times a metre across)
    let top = hc[1] + HEAD_R / SY;
    match i {
        2 => {
            // the nemes: a black cloth falling behind the head to the shoulders, striped pale
            let n = g.poly(&[
                [hc[0] - 0.24, top - 0.02],
                [hc[0] + 0.24, top - 0.02],
                [hc[0] + 0.36, hc[1] - 0.22],
                [hc[0] - 0.36, hc[1] - 0.22],
            ]);
            ink::solid(b, &n);
            let mut y = hc[1] - 0.18;
            while y < top - 0.04 {
                for s in [-1.0, 1.0] {
                    b.line(
                        g.p(hc[0] + s * 0.33, y),
                        g.p(hc[0] + s * 0.21, y),
                        2.2,
                        STONE + 0.1,
                    );
                }
                y += 0.07;
            }
        }
        3 => {
            // the falcon's black hood of feathers
            let n = g.poly(&[
                [hc[0] - 0.22, top - 0.02],
                [hc[0] + 0.22, top - 0.02],
                [hc[0] + 0.3, hc[1] - 0.2],
                [hc[0] - 0.3, hc[1] - 0.2],
            ]);
            ink::solid(b, &n);
        }
        _ => {}
    }
    let c = g.p(hc[0], hc[1]);
    // a black head and a pale face on it, as Mish-Mish's was: the face's mask rounder below the eyes
    b.dot(c, r + 1.6 * b.ppp, INK);
    let mask = [c[0], c[1] + r * 0.14];
    for (q, rr) in [
        (mask, r * 0.84),
        ([c[0] - r * 0.33, c[1] - r * 0.18], r * 0.5),
        ([c[0] + r * 0.33, c[1] - r * 0.18], r * 0.5),
    ] {
        b.dot(q, rr, STONE + 0.12);
    }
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
            ink::solid(b, &cap);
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
            b.dot(d, 0.21 * k + 2.2 * b.ppp, INK);
            b.dot(d, 0.21 * k, STONE + 0.14);
            ink::taper(
                b,
                &[g.p(x, top), g.p(x, top + 0.07)],
                0.025 * k,
                0.015 * k,
                0.0,
                INK,
            );
        }
    }
}

/// The face: eyes shut in the dark, popping open round and pie-cut in the light; a beak for the falcon, a
/// nose and a mouth for the rest, smiling when awake; a beard for the gods who wear one.
fn face(b: &mut Brush, i: usize, c: [f32; 2], r: f32, pose: Pose) {
    let o = pose.awake.clamp(0.0, 1.0);
    let pen = |b: &mut Brush, pts: &[[f32; 2]]| b.polyline(pts, 1.8, INK);
    // the beard (not the falcon's), black, hanging from the chin
    if i < 3 {
        let w = r * 0.16;
        let pts = [[c[0], c[1] + r * 0.85], [c[0], c[1] + r * 1.6]];
        ink::taper(b, &pts, w, w * 1.25, 0.0, INK);
    }
    for s in [-1.0f32, 1.0] {
        let e = [c[0] + s * r * 0.38, c[1] - r * 0.12];
        if o < 0.3 {
            let w = r * 0.2;
            pen(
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
                [STONE + 0.12, 0.0, 0.0, 1.0],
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
        pen(b, &ring);
        return;
    }
    // the nose, and a mouth that turns up as he wakes
    b.dot([c[0], c[1] + r * 0.2], r * 0.1, STONE - 0.08);
    let w = r * (0.3 + 0.12 * o);
    let lift = r * 0.18 * o;
    pen(
        b,
        &[
            [c[0] - w, c[1] + r * 0.5 - lift * 0.4],
            [c[0], c[1] + r * 0.55 + lift],
            [c[0] + w, c[1] + r * 0.5 - lift * 0.4],
        ],
    );
}
