//! What is painted over the stream each frame: the trout under the water and their shadows on the gravel,
//! the duns riding down, the rises' rings, the angler, the rod and the line with its shadow, the fly and
//! the wake it drags. All in the glass's own pixels (`Pen`), in colours as the oils give them.

use crate::cast::{self, N};
use crate::river::{View, ANGLER, HAND};
use crate::round::{Game, Phase};
use crate::trout::{Fish, RINGS};
use toy_kit::paint::Painter;

/// The anglers' colours (a fly's hackle, a ribbon on the bank): madder, ochre, cobalt, viridian.
pub const COLOURS: [[f32; 3]; 4] = [
    [0.72, 0.20, 0.16],
    [0.86, 0.62, 0.16],
    [0.20, 0.36, 0.70],
    [0.20, 0.52, 0.38],
];
/// The angler's own (no one's): a grizzle hackle.
pub const NOBODY: [f32; 3] = [0.62, 0.60, 0.55];
/// The trout are drawn this much bigger than they are, to be seen from the bank.
pub const FISH_SCALE: f64 = 2.5;
/// The angler and the net are drawn this much bigger, to be found at once at the foot of the glass.
const FIGURE: f64 = 1.7;

/// The sRGB colour `c` (0..1) with alpha `a`, in the glass's light (a square, as the stream's shader).
pub fn oil(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0] * c[0], c[1] * c[1], c[2] * c[2], a.clamp(0.0, 1.0)]
}

/// Plan to glass: the view (points) and the glass's px a point.
#[derive(Clone, Copy)]
pub struct Pen {
    pub view: View,
    pub k: f64,
}

impl Pen {
    pub fn at(&self, p: [f64; 3]) -> [f32; 2] {
        let q = self.view.at(p);
        [(q[0] * self.k) as f32, (q[1] * self.k) as f32]
    }
    /// Glass px for `m` metres across at the angler.
    pub fn m(&self, m: f64) -> f32 {
        (m * self.view.s * self.k) as f32
    }
    /// Glass px for `m` metres across, `y` m upstream.
    pub fn m_at(&self, m: f64, y: f64) -> f32 {
        (m * self.view.s_at(y) * self.k) as f32
    }
    /// Glass px for `pt` points.
    pub fn pt(&self, pt: f64) -> f32 {
        (pt * self.k) as f32
    }
}

pub fn draw(p: &mut Painter, pen: &Pen, g: &Game) {
    trout(p, pen, g);
    rings(p, pen, g);
    duns(p, pen, g);
    line(p, pen, g);
    angler(p, pen, g);
}

fn trout(p: &mut Painter, pen: &Pen, g: &Game) {
    for (i, f) in g.fish.iter().enumerate() {
        let (alpha, lift) = match f.state {
            Fish::Caught => continue,
            Fish::Spooked { .. } => (0.28, 0.0),
            Fish::Hooked => (0.9, 0.6),
            _ => (0.82, g.risen(i)),
        };
        if matches!(g.phase, Phase::Ended { fish: Some(k), .. } if k == i) {
            continue;
        }
        let len = f.size * FISH_SCALE;
        let sway = f.sway.sin() * 0.06 * len;
        // its shadow on the gravel, cast down the stream by the low sun upstream
        let sh = [0.12, -0.35 * (1.0 - 0.5 * lift)];
        body(
            p,
            pen,
            f.pos,
            len,
            sway,
            sh,
            oil([0.16, 0.17, 0.10], 0.30 * alpha),
            1.25,
        );
        // a brown trout's olive-bronze back through the water, golder as it lifts to the surface
        let tone = [
            0.30 + 0.24 * lift as f32,
            0.29 + 0.16 * lift as f32,
            0.17 + 0.07 * lift as f32,
        ];
        body(
            p,
            pen,
            f.pos,
            len * (1.0 + 0.12 * lift),
            sway,
            [0.0, 0.0],
            oil(tone, alpha),
            1.0,
        );
        if lift > 0.6 {
            // the head and shoulders through the surface as it sips
            let nose = pen.at([f.pos[0], f.pos[1] + len * 0.42, 0.0]);
            p.disc(
                nose,
                pen.m(0.07 * len / 0.5),
                pen.pt(1.2),
                oil([0.85, 0.82, 0.70], ((lift - 0.6) * 2.0) as f32),
            );
        }
    }
}

/// A trout from above: a tapering run of discs from nose to tail, the tail swaying.
#[allow(clippy::too_many_arguments)] // a body's place, length, sway, offset, colour and girth, drawn together
fn body(
    p: &mut Painter,
    pen: &Pen,
    at: [f64; 2],
    len: f64,
    sway: f64,
    off: [f64; 2],
    c: [f32; 4],
    girth: f64,
) {
    let n = 12;
    let mut tail = at;
    for k in 0..n {
        let u = k as f64 / (n - 1) as f64;
        let y = at[1] + len * (0.45 - u * 0.85);
        let x = at[0] + sway * u * u + off[0];
        // a trout's taper: a blunt head, the girth a third back, a narrow wrist before the tail
        let w = len * 0.105 * girth * ((u * 3.2).min(1.0).sqrt() * (1.0 - 0.78 * u * u)).max(0.12);
        p.disc(pen.at([x, y + off[1], 0.0]), pen.m_at(w, y), pen.pt(1.2), c);
        tail = [x, y + off[1]];
    }
    // the tail fin, spread in a fan behind the wrist
    let back = len * 0.13;
    for side in [-1.0, 1.0] {
        let end = [tail[0] + sway * 0.6 + side * back * 0.55, tail[1] - back];
        p.line(
            pen.at([tail[0], tail[1], 0.0]),
            pen.at([end[0], end[1], 0.0]),
            pen.m_at(len * 0.03 * girth, tail[1]),
            pen.pt(1.0),
            c,
        );
    }
}

fn rings(p: &mut Painter, pen: &Pen, g: &Game) {
    for r in g.water.rings.iter().take(RINGS).filter(|r| r.live) {
        let age = g.t - r.born;
        if age < 0.0 {
            continue;
        }
        let fade = (1.0 - age / 3.5).max(0.0) as f32;
        let c = pen.at([r.pos[0], r.pos[1], 0.0]);
        for k in 0..3 {
            let a = age - k as f64 * 0.35;
            if a <= 0.0 {
                continue;
            }
            let rad = pen.m_at(0.08 + a * (0.25 + 0.4 * r.size), r.pos[1]);
            p.ring(
                c,
                rad,
                pen.pt(1.1),
                pen.pt(0.9),
                oil([0.95, 0.93, 0.85], 0.8 * fade * (1.0 - 0.25 * k as f32)),
            );
        }
        if age < 0.4 {
            // the splash of the sip
            p.disc(
                c,
                pen.m(0.06 + 0.2 * r.size),
                pen.pt(1.5),
                oil([0.98, 0.96, 0.9], (0.8 * (1.0 - age / 0.4)) as f32),
            );
        }
    }
}

fn duns(p: &mut Painter, pen: &Pen, g: &Game) {
    for d in g.water.duns.iter().filter(|d| d.alive) {
        let base = pen.at([d.pos[0], d.pos[1], d.z]);
        let s = if d.z > 0.0 { 0.75 } else { 1.0 };
        if d.z > 0.0 {
            p.disc(
                pen.at([d.pos[0], d.pos[1], 0.0]),
                pen.pt(1.0),
                pen.pt(1.0),
                oil([0.1, 0.12, 0.08], 0.25),
            );
        }
        // the dun's upright wings, dusky yellow, and its body on the film
        let up = [base[0], base[1] - pen.pt(3.2 * s)];
        p.line(
            base,
            up,
            pen.pt(1.1 * s),
            pen.pt(0.6),
            oil([0.80, 0.78, 0.55], 0.95),
        );
        p.disc(
            base,
            pen.pt(1.0 * s),
            pen.pt(0.5),
            oil([0.55, 0.48, 0.25], 0.9),
        );
    }
}

fn line(p: &mut Painter, pen: &Pen, g: &Game) {
    let c = &g.cast;
    let leader = (cast::LEADER / c.seg.max(1e-6)).ceil() as usize;
    let tip = c.tip();
    // the shadow on the water first, under every bead that is in the air
    for i in 0..N - 1 {
        let (a, b) = (c.beads[i], c.beads[i + 1]);
        if a[2] <= 0.01 && b[2] <= 0.01 {
            continue;
        }
        p.line(
            pen.at([a[0], a[1], 0.0]),
            pen.at([b[0], b[1], 0.0]),
            pen.pt(0.9),
            pen.pt(1.6),
            oil([0.12, 0.14, 0.10], 0.22),
        );
    }
    // the silk line, ivory, edged dark so it reads on the bright water and on the dark alike
    for pass in 0..2 {
        let mut from = tip;
        for (i, b) in c.beads.iter().enumerate().skip(1) {
            let gut = i + leader >= N;
            let (w, col) = match (pass, gut) {
                (0, false) => (1.7, oil([0.14, 0.12, 0.07], 0.45)),
                (0, true) => (1.0, oil([0.14, 0.12, 0.07], 0.25)),
                (_, false) => (1.05, oil([0.96, 0.88, 0.62], 1.0)),
                (_, true) => (0.6, oil([0.90, 0.90, 0.84], 0.85)),
            };
            p.line(pen.at(from), pen.at(*b), pen.pt(w), pen.pt(0.5), col);
            from = *b;
        }
    }
    if g.fly_shown() {
        fly(p, pen, g);
    }
}

fn fly(p: &mut Painter, pen: &Pen, g: &Game) {
    let c = &g.cast;
    let f = c.fly();
    let at = pen.at(f);
    let hackle = g.player.map(|i| COLOURS[i % 4]).unwrap_or(NOBODY);
    if c.fishing() && c.skate > 0.08 {
        // drag: the fly skates, and a wake opens behind it
        let a = ((c.skate - 0.08) * 4.0).clamp(0.0, 0.9) as f32;
        for side in [-1.0, 1.0] {
            let end = pen.at([f[0] + side * 0.28, f[1] + 0.6, 0.0]);
            p.line(at, end, pen.pt(0.8), pen.pt(0.8), oil([0.96, 0.95, 0.9], a));
        }
    }
    p.disc(at, pen.pt(2.6), pen.pt(0.8), oil(hackle, 0.95));
    let up = [at[0], at[1] - pen.pt(5.0)];
    p.line(
        at,
        up,
        pen.pt(1.5),
        pen.pt(0.6),
        oil([0.82, 0.80, 0.62], 1.0),
    );
}

fn angler(p: &mut Painter, pen: &Pen, g: &Game) {
    let c = &g.cast;
    let feet = [ANGLER[0], ANGLER[1], 0.0];
    let colour = g.player.map(|i| COLOURS[i % 4]).unwrap_or(NOBODY);
    // the landing net laid on the bank
    let net = pen.at([-1.6, -0.5, 0.0]);
    p.line(
        net,
        pen.at([-1.9, -1.6, 0.0]),
        pen.pt(0.9),
        pen.pt(0.5),
        oil([0.40, 0.30, 0.16], 0.9),
    );
    p.ring(
        net,
        pen.m(0.25 * FIGURE),
        pen.pt(1.0),
        pen.pt(0.6),
        oil([0.40, 0.30, 0.16], 0.9),
    );
    p.disc(
        net,
        pen.m(0.22 * FIGURE),
        pen.pt(1.0),
        oil([0.55, 0.55, 0.45], 0.35),
    );
    // the angler from behind and above: shadow, tweed shoulders, the arm to the rod's butt, the hat
    p.disc(
        pen.at([feet[0] + 0.25, feet[1] - 0.5, 0.0]),
        pen.m(0.42 * FIGURE),
        pen.pt(4.0),
        oil([0.10, 0.14, 0.06], 0.35),
    );
    let sh = pen.at([feet[0], feet[1], 1.35]);
    p.line(
        [sh[0] - pen.m(0.24 * FIGURE), sh[1]],
        [sh[0] + pen.m(0.24 * FIGURE), sh[1]],
        pen.m(0.16 * FIGURE),
        pen.pt(1.2),
        oil([0.38, 0.35, 0.24], 1.0),
    );
    let hand = pen.at(HAND);
    p.line(
        [sh[0] + pen.m(0.2 * FIGURE), sh[1]],
        hand,
        pen.m(0.06 * FIGURE),
        pen.pt(1.0),
        oil([0.36, 0.33, 0.22], 1.0),
    );
    let head = pen.at([feet[0], feet[1] + 0.05, 1.7]);
    p.disc(
        head,
        pen.m(0.2 * FIGURE),
        pen.pt(1.0),
        oil([0.45, 0.40, 0.26], 1.0),
    );
    p.ring(
        head,
        pen.m(0.14 * FIGURE),
        pen.m(0.035 * FIGURE),
        pen.pt(0.6),
        oil(colour, 0.95),
    );
    // the rod, bent toward the line's pull
    let tip = c.tip();
    let pull = if c.held.is_some() {
        0.55
    } else {
        0.12 * (c.speed / 20.0).min(1.0)
    };
    let toward = c.beads[2];
    let mut prev = HAND;
    for k in 1..=6 {
        let u = k as f64 / 6.0;
        let straight = [
            HAND[0] + (tip[0] - HAND[0]) * u,
            HAND[1] + (tip[1] - HAND[1]) * u,
            HAND[2] + (tip[2] - HAND[2]) * u,
        ];
        let bend = pull * u * u;
        let q = [
            straight[0] + (toward[0] - tip[0]) * bend * 0.15,
            straight[1] + (toward[1] - tip[1]) * bend * 0.15,
            straight[2] - bend * 0.6 * cast::ROD * 0.3,
        ];
        p.line(
            pen.at(prev),
            pen.at(q),
            pen.pt(2.0 - 1.2 * u),
            pen.pt(0.5),
            oil([0.62, 0.45, 0.22], 1.0),
        );
        prev = q;
    }
}
