//! The four gods on their bench in the sanctuary, left to right as you look in: Ptah (skullcap, straight
//! beard, wrapped like a mummy, holding his staff), Amun-Re (two tall plumes), Ramesses deified (the nemes
//! and the double crown) and Re-Horakhty (falcon-headed, the sun's disc on his head). The statues are
//! weathered now; here they are whole, painted on the background as a 1930s cartoon would paint them, and
//! drawn round and soft in the Fleischer manner. Their eyes are cels (`eyes`): shut in the dark, they open
//! when the sun reaches their faces. Ptah's stay shut.

use crate::brush::Brush;
use crate::sun::GODS;
use crate::view::View;

/// The gods' front (m along the axis), a little in front of the back wall.
pub const Z: f64 = 59.25;

const STONE: f32 = 0.56;
const SHADE: f32 = 0.38;
const INK: f32 = 0.08;

/// A god's own frame: metres across from his centre and up from the floor, to the screen.
struct G<'a> {
    v: &'a View,
    x: f64,
}

impl G<'_> {
    fn p(&self, x: f64, y: f64) -> [f32; 2] {
        self.v.at([self.x + x, y, Z])
    }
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

/// Paints the four gods onto the background.
pub fn paint(b: &mut Brush, v: &View) {
    for (i, x) in GODS.iter().enumerate() {
        let g = G { v, x: *x };
        // the throne behind each: its back, and its sides either side of him, blocks in shade
        b.fill(&g.rect(-0.47, 0.47, 0.46, 1.78), 0.4, 0.34, 2.0);
        for s in [-1.0, 1.0] {
            slab(
                b,
                &g,
                &[
                    [s * 0.32, 0.47],
                    [s * 0.47, 0.47],
                    [s * 0.47, 1.14],
                    [s * 0.32, 1.14],
                ],
                SHADE + 0.03,
                SHADE - 0.05,
            );
        }
        match i {
            0 => ptah(b, &g),
            _ => seated(b, &g),
        }
        head(b, &g, i);
    }
}

/// A god sitting upright on his block throne, hands flat on his knees: a colossus, all slabs of stone.
fn seated(b: &mut Brush, g: &G) {
    let k = g.k();
    // the feet on the footstool, and the shins together as one block with a groove between
    slab(
        b,
        g,
        &[[-0.3, 0.47], [0.3, 0.47], [0.3, 0.57], [-0.3, 0.57]],
        STONE - 0.02,
        SHADE,
    );
    slab(
        b,
        g,
        &[[-0.26, 0.57], [0.26, 0.57], [0.28, 1.0], [-0.28, 1.0]],
        STONE,
        SHADE + 0.06,
    );
    b.line(g.p(0.0, 0.6), g.p(0.0, 0.98), 1.3, INK);
    // the lap: the thighs' top, catching the light, and the kilt's edge
    slab(
        b,
        g,
        &[[-0.32, 0.98], [0.32, 0.98], [0.3, 1.15], [-0.3, 1.15]],
        STONE + 0.08,
        STONE + 0.02,
    );
    // the torso widening to the shoulders, shaded on the right
    let torso = [[-0.2, 1.13], [0.2, 1.13], [0.36, 1.7], [-0.36, 1.7]];
    b.fill(&g.poly(&torso), STONE, STONE - 0.06, 2.0);
    b.fill(
        &g.poly(&[[0.1, 1.13], [0.2, 1.13], [0.36, 1.7], [0.18, 1.7]]),
        SHADE + 0.04,
        SHADE,
        2.0,
    );
    // the arms, solid: the upper arm close down his side, the forearm lying forward along the thigh to the
    // hand flat on the knee
    for s in [-1.0, 1.0] {
        slab(
            b,
            g,
            &[
                [s * 0.3, 1.7],
                [s * 0.44, 1.64],
                [s * 0.45, 1.22],
                [s * 0.31, 1.2],
            ],
            STONE - 0.02,
            SHADE + 0.05,
        );
        slab(
            b,
            g,
            &[
                [s * 0.31, 1.3],
                [s * 0.45, 1.25],
                [s * 0.36, 1.04],
                [s * 0.1, 1.03],
                [s * 0.1, 1.15],
            ],
            STONE + 0.04,
            STONE - 0.03,
        );
        b.dot(g.p(s * 0.37, 1.66), 0.08 * k, STONE + 0.02);
        // the fingers
        for f in 0..3 {
            let x = s * (0.13 + 0.04 * f as f64);
            b.line(g.p(x, 1.1), g.p(x, 1.04), 1.0, SHADE - 0.05);
        }
    }
    outline(b, g, &[[-0.36, 1.7], [-0.2, 1.13]]);
    outline(b, g, &[[0.36, 1.7], [0.2, 1.13]]);
}

/// A block of stone: filled, inked round.
fn slab(b: &mut Brush, g: &G, pts: &[[f64; 2]], top: f32, bottom: f32) {
    let p = g.poly(pts);
    b.fill(&p, top, bottom, 2.0);
    let mut ring = p.clone();
    ring.push(p[0]);
    b.polyline(&ring, 1.3, INK);
}

/// Ptah: wrapped close like a mummy, his hands together at his chest on his staff.
fn ptah(b: &mut Brush, g: &G) {
    let k = g.k();
    let body = g.poly(&[[-0.27, 0.47], [0.27, 0.47], [0.31, 1.72], [-0.31, 1.72]]);
    b.fill(&body, STONE - 0.02, SHADE, 2.0);
    b.polyline(&body, 1.3, INK);
    // the wrappings
    let mut y = 0.62;
    while y < 1.6 {
        b.line(g.p(-0.26, y), g.p(0.26, y + 0.03), 0.9, SHADE - 0.06);
        y += 0.14;
    }
    // the staff, held upright in both fists
    b.line(
        g.p(0.0, 0.5),
        g.p(0.0, 1.85),
        0.06 * k / b.ppp,
        STONE + 0.08,
    );
    b.line(
        g.p(-0.08, 1.85),
        g.p(0.08, 1.85),
        0.06 * k / b.ppp,
        STONE + 0.08,
    );
    b.dot(g.p(0.0, 1.42), 0.09 * k, STONE + 0.02);
    b.dot(g.p(0.0, 1.26), 0.09 * k, STONE + 0.02);
}

/// The head, the face (no eyes: they are cels) and the crown each god wears.
fn head(b: &mut Brush, g: &G, i: usize) {
    let k = g.k();
    let r = 0.17 * k;
    // the neck
    b.fill(&g.rect(-0.09, 0.09, 1.68, 1.84), STONE, SHADE, 1.5);
    match i {
        2 => {
            // the nemes: a striped cloth falling to the shoulders
            let n = g.poly(&[[-0.22, 2.1], [0.22, 2.1], [0.32, 1.68], [-0.32, 1.68]]);
            b.fill(&n, STONE - 0.04, SHADE, 1.5);
            let mut y = 1.72;
            while y < 2.06 {
                b.line(g.p(-0.29, y), g.p(-0.17, y), 1.0, SHADE - 0.08);
                b.line(g.p(0.17, y), g.p(0.29, y), 1.0, SHADE - 0.08);
                y += 0.07;
            }
        }
        3 => {
            // the falcon's wig
            let n = g.poly(&[[-0.2, 2.1], [0.2, 2.1], [0.27, 1.72], [-0.27, 1.72]]);
            b.fill(&n, SHADE + 0.04, SHADE - 0.04, 1.5);
        }
        _ => {}
    }
    b.dot(g.p(0.0, 1.95), r, STONE + 0.04);
    b.p.ring(g.p(0.0, 1.95), r, 1.2 * b.ppp, 0.8, [INK, 0.0, 0.0, 1.0]);
    match i {
        0 => {
            // the skullcap and the straight beard
            b.dot(g.p(0.0, 2.01), r * 0.98, 0.3);
            b.fill(&g.rect(-0.18, 0.18, 1.99, 2.05), STONE + 0.04, STONE, 1.0);
            b.fill(
                &g.rect(-0.04, 0.04, 1.66, 1.8),
                SHADE - 0.05,
                SHADE - 0.05,
                1.0,
            );
        }
        1 => {
            // the twin plumes on a low cap
            b.fill(&g.rect(-0.12, 0.12, 2.1, 2.18), SHADE, SHADE, 1.0);
            for s in [-1.0, 1.0] {
                let pl = g.poly(&[
                    [s * 0.01, 2.17],
                    [s * 0.1, 2.17],
                    [s * 0.08, 3.0],
                    [s * 0.02, 3.03],
                ]);
                b.fill(&pl, STONE + 0.04, STONE - 0.06, 1.2);
                b.polyline(&pl, 1.1, INK);
                let mut y = 2.28;
                while y < 2.98 {
                    b.line(g.p(s * 0.02, y), g.p(s * 0.085, y - 0.03), 0.8, SHADE);
                    y += 0.1;
                }
            }
            beard(b, g, true);
        }
        2 => {
            // the double crown: the red crown's rim, the white crown's tall bulb
            let c = g.poly(&[
                [-0.17, 2.08],
                [0.17, 2.08],
                [0.15, 2.28],
                [0.08, 2.3],
                [0.07, 2.66],
                [-0.07, 2.66],
                [-0.09, 2.3],
                [-0.15, 2.28],
            ]);
            b.fill(&c, STONE + 0.06, STONE - 0.04, 1.2);
            b.polyline(&c, 1.1, INK);
            b.dot(g.p(0.0, 2.67), 0.07 * k, STONE + 0.06);
            beard(b, g, false);
        }
        _ => {
            // the falcon's hooked beak, and the sun's disc with its cobra
            b.fill(
                &g.poly(&[[-0.06, 1.96], [0.07, 1.96], [0.02, 1.8], [-0.01, 1.83]]),
                SHADE - 0.08,
                SHADE - 0.12,
                1.0,
            );
            let d = g.p(0.0, 2.38);
            b.dot(d, 0.2 * k, STONE + 0.12);
            b.p.ring(d, 0.2 * k, 1.4 * b.ppp, 0.8, [INK, 0.0, 0.0, 1.0]);
            b.line(g.p(0.0, 2.15), g.p(0.0, 2.26), 0.04 * k / b.ppp, SHADE);
            b.dot(g.p(0.0, 2.27), 0.035 * k, SHADE);
        }
    }
    if i != 3 {
        // the nose and the mouth, in two strokes
        b.line(g.p(0.0, 1.95), g.p(0.012, 1.85), 1.2, SHADE - 0.1);
        b.line(g.p(-0.05, 1.85), g.p(0.05, 1.85), 1.2, SHADE - 0.15);
    }
}

/// A god's false beard: Amun's curls at its tip, the king's is straight.
fn beard(b: &mut Brush, g: &G, curl: bool) {
    b.fill(&g.rect(-0.035, 0.035, 1.64, 1.8), SHADE, SHADE, 1.0);
    if curl {
        b.dot(g.p(0.0, 1.64), 0.04 * g.k(), SHADE);
    }
}

fn outline(b: &mut Brush, g: &G, pts: &[[f64; 2]]) {
    let p = g.poly(pts);
    b.polyline(&p, 1.3, INK);
}

/// The eyes, on a cel over the painting: shut lids in the dark, round pie-cut eyes opening as the light
/// reaches each face (`open`, 0..1 a god), looking toward the light (`look`, -1..1).
pub fn eyes(b: &mut Brush, v: &View, open: [f32; 4], look: f32) {
    for (i, x) in GODS.iter().enumerate() {
        let g = G { v, x: *x };
        let k = g.k();
        let o = open[i].clamp(0.0, 1.0);
        let (dx, y) = if i == 3 { (0.075, 2.0) } else { (0.065, 1.98) };
        for s in [-1.0, 1.0] {
            let c = g.p(s * dx, y);
            if o < 0.3 {
                // the lid, a soft downward curve
                let w = 0.035 * k;
                b.polyline(
                    &[
                        [c[0] - w, c[1] - w * 0.2],
                        [c[0], c[1] + w * 0.25],
                        [c[0] + w, c[1] - w * 0.2],
                    ],
                    1.3,
                    INK,
                );
                continue;
            }
            let r = (0.03 + 0.014 * o) * k;
            b.dot(c, r, 0.96);
            b.p.ring(c, r, 1.1 * b.ppp, 0.7, [INK, 0.0, 0.0, 1.0]);
            // the pupil, black with a wedge cut out of it: the Fleischer and Van Beuren pie-cut eye
            let pc = [c[0] + look * r * 0.3, c[1] + r * 0.12];
            b.dot(pc, r * 0.62 * o.min(1.0), 0.02);
            b.p.line(
                [pc[0] + r * 0.08, pc[1] - r * 0.12],
                [pc[0] + r * 0.32, pc[1] - r * 0.42],
                r * 0.12,
                0.6,
                [0.96, 0.0, 0.0, 1.0],
            );
            if o < 0.8 {
                // the lid still half down
                b.p.line(
                    [c[0] - r, c[1] - r * 0.35],
                    [c[0] + r, c[1] - r * 0.35],
                    r * 0.6,
                    0.6,
                    [STONE, 0.0, 0.0, 1.0],
                );
                b.line(
                    [c[0] - r, c[1] + r * 0.2],
                    [c[0] + r, c[1] + r * 0.2],
                    1.2,
                    INK,
                );
            }
        }
        if o > 0.8 && i != 3 {
            // a small pleased mouth, drawn over the stone one
            let m = g.p(0.0, 1.85);
            let w = 0.045 * k;
            b.polyline(
                &[
                    [m[0] - w, m[1] - w * 0.2],
                    [m[0], m[1] + w * 0.3],
                    [m[0] + w, m[1] - w * 0.2],
                ],
                1.3,
                INK,
            );
        }
    }
}
