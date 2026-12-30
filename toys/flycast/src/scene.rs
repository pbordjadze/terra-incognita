//! What is painted over the stream each frame: the trout under the water and their shadows on the gravel,
//! the duns riding down, the rises' rings, the angler, the rod and the line with its shadow, the fly and
//! the wake it drags. All in the glass's own pixels (`Pen`), in colours as the oils give them.

use crate::cast::{self, N};
use crate::river::{View, ANGLER, HAND};
use crate::round::{Game, Phase, NET};
use crate::trout::{Fish, REFUSE_UP, RINGS};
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
    /// The light on the river (1 the evening's, lower at dusk).
    pub dim: f32,
}

impl Pen {
    /// `oil`, in the river's light now.
    pub fn oil(&self, c: [f32; 3], a: f32) -> [f32; 4] {
        let d = self.dim;
        oil([c[0] * d, c[1] * d, c[2] * (0.15 + 0.85 * d)], a)
    }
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
            Fish::Caught { .. } => continue,
            Fish::Spooked { .. } => (0.28, 0.0),
            Fish::Hooked => (0.9, 0.6),
            Fish::Refused { .. } => (0.86, 0.55 * f.state.refusal(g.t).map_or(0.0, |r| r.0)),
            _ => (0.82, g.risen(i)),
        };
        let turn = f.state.refusal(g.t).map_or(0.0, |r| r.1);
        if matches!(g.phase, Phase::Landing { fish, .. } if fish == i) {
            continue;
        }
        let len = f.size * FISH_SCALE;
        // a refusal's turn: the body bent hard aside as it rolls away from the fly
        let sway = f.sway.sin() * 0.06 * len + turn * 0.42 * len;
        // its shadow on the gravel, cast down the stream by the low sun upstream
        let sh = [0.12, -0.35 * (1.0 - 0.5 * lift)];
        body(
            p,
            pen,
            f.pos,
            len,
            sway,
            sh,
            pen.oil([0.16, 0.17, 0.10], 0.30 * alpha),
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
            pen.oil(tone, alpha),
            1.0,
        );
        if let Fish::Refused { at, to } = f.state {
            // the bulge it leaves turning under the fly: a slow swirl that never breaks the surface
            let k = g.t - at - REFUSE_UP * 0.6;
            if k > 0.0 && k < 1.8 {
                let fade = (1.0 - k / 1.8) as f32;
                let c = pen.at([to[0] - 0.1, to[1] - 0.1, 0.0]);
                for (j, r) in [0.12, 0.22].iter().enumerate() {
                    p.ring(
                        c,
                        pen.m_at(r + k * 0.35, to[1]),
                        pen.pt(2.2 - j as f64 * 0.8),
                        pen.pt(2.5),
                        pen.oil([0.80, 0.84, 0.82], 0.45 * fade),
                    );
                }
            }
        }
        if lift > 0.6 {
            // the head and shoulders through the surface as it sips
            let nose = pen.at([f.pos[0], f.pos[1] + len * 0.42, 0.0]);
            p.disc(
                nose,
                pen.m(0.07 * len / 0.5),
                pen.pt(1.2),
                pen.oil([0.85, 0.82, 0.70], ((lift - 0.6) * 2.0) as f32),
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
                pen.oil([0.95, 0.93, 0.85], 0.8 * fade * (1.0 - 0.25 * k as f32)),
            );
        }
        if age < 0.4 {
            // the splash of the sip
            p.disc(
                c,
                pen.m(0.06 + 0.2 * r.size),
                pen.pt(1.5),
                pen.oil([0.98, 0.96, 0.9], (0.8 * (1.0 - age / 0.4)) as f32),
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
                pen.oil([0.1, 0.12, 0.08], 0.25),
            );
        }
        // the dun's upright wings, dusky yellow, and its body on the film
        let up = [base[0], base[1] - pen.pt(3.2 * s)];
        p.line(
            base,
            up,
            pen.pt(1.1 * s),
            pen.pt(0.6),
            pen.oil([0.80, 0.78, 0.55], 0.95),
        );
        p.disc(
            base,
            pen.pt(1.0 * s),
            pen.pt(0.5),
            pen.oil([0.55, 0.48, 0.25], 0.9),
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
            pen.oil([0.12, 0.14, 0.10], 0.22),
        );
    }
    // the silk line, ivory, edged dark so it reads on the bright water and on the dark alike
    for pass in 0..2 {
        let mut from = tip;
        for (i, b) in c.beads.iter().enumerate().skip(1) {
            let gut = i + leader >= N;
            let (w, col) = match (pass, gut) {
                (0, false) => (1.7, pen.oil([0.14, 0.12, 0.07], 0.45)),
                (0, true) => (1.0, pen.oil([0.14, 0.12, 0.07], 0.25)),
                (_, false) => (1.05, pen.oil([0.96, 0.88, 0.62], 1.0)),
                (_, true) => (0.6, pen.oil([0.90, 0.90, 0.84], 0.85)),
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
            p.line(
                at,
                end,
                pen.pt(0.8),
                pen.pt(0.8),
                pen.oil([0.96, 0.95, 0.9], a),
            );
        }
    }
    p.disc(at, pen.pt(2.6), pen.pt(0.8), pen.oil(hackle, 0.95));
    let up = [at[0], at[1] - pen.pt(5.0)];
    p.line(
        at,
        up,
        pen.pt(1.5),
        pen.pt(0.6),
        pen.oil([0.82, 0.80, 0.62], 1.0),
    );
}

/// The angler from behind and above, facing up the stream: waders, a tweed coat, the creel on its strap,
/// the rod arm out to the butt and the other hand at the line, and the hat in its angler's colour (the
/// same hat lies by each angler's row of trout on the bank). The landing net lies by them, goes into the
/// water as a played trout comes in, and comes up with it.
fn angler(p: &mut Painter, pen: &Pen, g: &Game) {
    let f = |x: f64, y: f64, z: f64| pen.at([ANGLER[0] + x * FIGURE, ANGLER[1] + y, z]);
    let colour = g.player.map(|i| COLOURS[i % 4]).unwrap_or(NOBODY);
    let tweed = [0.46, 0.41, 0.28];
    let w = |m: f64| pen.m(m * FIGURE);
    net(p, pen, g);
    // the shadow, down the bank toward us from the sun low upstream
    p.disc(
        f(0.15, -0.9, 0.0),
        w(0.34),
        pen.pt(5.0),
        pen.oil([0.10, 0.14, 0.06], 0.4),
    );
    p.line(
        f(0.0, -0.1, 0.0),
        f(0.1, -1.4, 0.0),
        w(0.2),
        pen.pt(4.0),
        pen.oil([0.10, 0.14, 0.06], 0.3),
    );
    // waders, the two legs apart on the grass
    for side in [-1.0, 1.0] {
        p.line(
            f(side * 0.1, 0.0, 0.0),
            f(side * 0.08, 0.0, 0.85),
            w(0.1),
            pen.pt(0.8),
            pen.oil([0.20, 0.22, 0.14], 1.0),
        );
    }
    // the coat, the creel at the hip and its strap across the back
    p.line(
        f(0.0, 0.0, 0.8),
        f(0.0, 0.0, 1.38),
        w(0.36),
        pen.pt(1.0),
        pen.oil(tweed, 1.0),
    );
    p.line(
        f(-0.15, 0.0, 1.36),
        f(0.15, 0.0, 1.36),
        w(0.15),
        pen.pt(1.0),
        pen.oil(tweed, 1.0),
    );
    p.line(
        f(-0.24, 0.0, 0.92),
        f(-0.12, 0.0, 0.92),
        w(0.12),
        pen.pt(1.0),
        pen.oil([0.66, 0.54, 0.32], 1.0),
    );
    p.line(
        f(-0.18, 0.0, 0.98),
        f(0.12, 0.0, 1.38),
        w(0.025),
        pen.pt(0.5),
        pen.oil([0.28, 0.18, 0.10], 1.0),
    );
    shoulders(p, pen, tweed);
    // the head, and the hat: its brim, its crown, a darker band
    p.disc(
        f(0.0, 0.02, 1.58),
        w(0.1),
        pen.pt(0.8),
        pen.oil([0.62, 0.48, 0.36], 1.0),
    );
    p.disc(
        f(0.0, 0.04, 1.7),
        w(0.19),
        pen.pt(0.8),
        pen.oil(darker(colour, 0.8), 1.0),
    );
    p.disc(
        f(0.0, 0.04, 1.78),
        w(0.11),
        pen.pt(0.8),
        pen.oil(colour, 1.0),
    );
    p.ring(
        f(0.0, 0.04, 1.74),
        w(0.11),
        w(0.02),
        pen.pt(0.5),
        pen.oil(darker(colour, 0.55), 1.0),
    );
    forearms(p, pen, g);
}

/// The sleeves a shade lighter than the coat, so the arms read against it from above.
const SLEEVE: [f32; 3] = [0.62, 0.55, 0.38];
/// The arms' dark edge against the coat and the grass.
const CREASE: [f32; 3] = [0.16, 0.13, 0.08];

/// The shoulders, broad under the hat, and the upper arms out to the elbows.
fn shoulders(p: &mut Painter, pen: &Pen, tweed: [f32; 3]) {
    let f = |x: f64, y: f64, z: f64| pen.at([ANGLER[0] + x * FIGURE, ANGLER[1] + y, z]);
    let w = |m: f64| pen.m(m * FIGURE);
    p.line(
        f(-0.22, 0.0, 1.4),
        f(0.22, 0.0, 1.4),
        w(0.13),
        pen.pt(1.0),
        pen.oil(darker(tweed, 0.92), 1.0),
    );
    // the low sun upstream catches the tops of the shoulders
    p.line(
        f(-0.2, 0.04, 1.46),
        f(0.2, 0.04, 1.46),
        w(0.05),
        pen.pt(0.8),
        pen.oil([0.74, 0.60, 0.38], 0.8),
    );
    let (elbow, l_elbow) = elbows(pen);
    for (from, to) in [(f(0.2, 0.0, 1.38), elbow), (f(-0.2, 0.0, 1.36), l_elbow)] {
        p.line(from, to, w(0.11), pen.pt(1.0), pen.oil(CREASE, 0.5));
    }
    p.line(
        f(0.2, 0.0, 1.38),
        elbow,
        w(0.09),
        pen.pt(1.0),
        pen.oil(SLEEVE, 1.0),
    );
    p.line(
        f(-0.2, 0.0, 1.36),
        l_elbow,
        w(0.085),
        pen.pt(1.0),
        pen.oil(SLEEVE, 1.0),
    );
}

/// Where the angler's elbows are on the glass: out past the hat's brim, the rod arm's and the other.
fn elbows(pen: &Pen) -> ([f32; 2], [f32; 2]) {
    let f = |x: f64, y: f64, z: f64| pen.at([ANGLER[0] + x * FIGURE, ANGLER[1] + y, z]);
    (f(0.42, -0.14, 1.12), f(-0.38, -0.06, 1.1))
}

/// The forearms over the brim: the rod hand at the butt, the other at the line or the net; then the rod.
fn forearms(p: &mut Painter, pen: &Pen, g: &Game) {
    let w = |m: f64| pen.m(m * FIGURE);
    let (elbow, l_elbow) = elbows(pen);
    let left = left_hand(g);
    for (from, to) in [(elbow, pen.at(HAND)), (l_elbow, pen.at(left))] {
        p.line(from, to, w(0.095), pen.pt(1.0), pen.oil(CREASE, 0.5));
    }
    p.line(
        elbow,
        pen.at(HAND),
        w(0.075),
        pen.pt(1.0),
        pen.oil(SLEEVE, 1.0),
    );
    p.line(
        l_elbow,
        pen.at(left),
        w(0.07),
        pen.pt(1.0),
        pen.oil(SLEEVE, 1.0),
    );
    rod(p, pen, g);
    for hand in [pen.at(HAND), pen.at(left)] {
        p.disc(hand, w(0.05), pen.pt(0.8), pen.oil([0.70, 0.54, 0.40], 1.0));
    }
}

/// The rod, bent toward the line's pull.
fn rod(p: &mut Painter, pen: &Pen, g: &Game) {
    let c = &g.cast;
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
            pen.oil([0.62, 0.45, 0.22], 1.0),
        );
        prev = q;
    }
}

fn darker(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// Where the angler's other hand is: at the line by the reel, or out holding the net's handle.
fn left_hand(g: &Game) -> [f64; 3] {
    match net_at(g) {
        Some((_, handle)) => handle,
        None => [ANGLER[0] - 0.42, ANGLER[1] + 0.1, 1.05],
    }
}

/// The net's hoop and the end of its handle in the angler's hand (m, with heights), when it is out of
/// the grass: in the water under a trout being drawn in, or up with one in it.
pub fn net_at(g: &Game) -> Option<([f64; 3], [f64; 3])> {
    let hoop = match g.phase {
        Phase::Playing { fish, at } => {
            let k = (g.t - at) / Game::fight(g.fish[fish].size);
            if k < 0.6 {
                return None;
            }
            let u = ((k - 0.6) / 0.25).min(1.0);
            [NET[0] - 0.4 * (1.0 - u), NET[1] - 0.25, -0.05 * u]
        }
        Phase::Landing { fish, at } => {
            let j = g.in_net(fish, g.t - at);
            [j[0], j[1] - 0.15, j[2] - 0.2]
        }
        _ => return None,
    };
    let handle = [ANGLER[0] + 0.1, ANGLER[1] + 0.35, 1.0];
    Some((hoop, handle))
}

/// The landing net: laid on the grass, or out in the angler's hand.
fn net(p: &mut Painter, pen: &Pen, g: &Game) {
    let wood = pen.oil([0.40, 0.30, 0.16], 0.95);
    let (hoop, handle) = net_at(g).unwrap_or(([-1.6, -0.5, 0.0], [-1.9, -1.6, 0.0]));
    let q = pen.at(hoop);
    p.line(q, pen.at(handle), pen.pt(1.2), pen.pt(0.5), wood);
    p.disc(
        q,
        pen.m(0.22 * FIGURE),
        pen.pt(1.0),
        pen.oil([0.55, 0.55, 0.45], 0.35),
    );
    p.ring(q, pen.m(0.25 * FIGURE), pen.pt(1.1), pen.pt(0.6), wood);
}
