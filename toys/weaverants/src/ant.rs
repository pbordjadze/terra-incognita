//! One weaver ant as Julius's figures were made: a white cut-out, its body one piece of card cut freehand
//! with scissors (head, the long thorax, the waist and the gaster in one outline, uneven, nicked, no two
//! ants cut alike), its six legs, jaws and elbowed antennae cut as strips pinned on so they alone move;
//! then the artist's pen draws the details in on the white card (its outline traced inside the cut edge,
//! the gaster's bands, the eye), stroke by stroke as a newcomer arrives; and every exposure it is laid back
//! on the board by hand, never quite where it was. The colourist brushes orange over the body (a player's
//! ant gets its player's own colour on its gaster and head), never the fine legs.

use crate::dye::{Dye, ANT, LEGS};
use crate::stand::{bar, ellipse, hash, Kind, Stand};

/// How an ant stands this exposure.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// How hard it pulls (0..1): legs braced, body stretched.
    pub pull: f32,
    /// Hanging in the gap: its legs free, not on a leaf.
    pub hang: f32,
    /// Let go: drooping off the line.
    pub limp: f32,
    /// Walking (a larva-carrier along the seam): its gait's phase, cycles.
    pub walk: f32,
    /// Seconds, for the small movements.
    pub t: f32,
    /// Its size against a worker's (minor workers are smaller).
    pub scale: f32,
    /// Bright card (a player's ant) or a little greyer (the colony's).
    pub tone: f32,
    pub seed: u32,
    /// The exposure (each one the figure is set down again by hand).
    pub frame: f32,
    /// How much of its pen work is drawn in, 0 a blank cut-out .. 1 done.
    pub ink: f32,
    /// A player's own colour, brushed over its gaster and head.
    pub mark: Option<[f32; 3]>,
}

impl Pose {
    /// A colony worker, fully drawn.
    pub fn worker(seed: u32, t: f32, frame: f32) -> Pose {
        Pose {
            t,
            scale: 1.0,
            tone: 0.9,
            seed,
            frame,
            ink: 1.0,
            ..Pose::default()
        }
    }
}

fn at(c: [f32; 2], d: [f32; 2], s: f32, side: f32) -> [f32; 2] {
    // a point `s` along the body (front +) and `side` across, from the middle `c`
    [c[0] + d[0] * s - d[1] * side, c[1] + d[1] * s + d[0] * side]
}

fn rot(d: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

/// Lays one ant: its middle at `c`, its head toward the unit `dir`, `len` px long. Gives where the pen is
/// while its details are still being drawn in.
pub fn ant(
    st: &mut Stand,
    dye: &mut Dye,
    c: [f32; 2],
    dir: [f32; 2],
    len: f32,
    p: Pose,
) -> Option<[f32; 2]> {
    let l = len * p.scale.max(0.3);
    let seed = (p.seed % 9973) as f32;
    // set down by hand for this exposure: a hair off, a hair turned
    let fr = p.frame;
    let nudge = [
        (hash(fr, seed) - 0.5) * 0.9 * st.ppp,
        (hash(seed, fr + 0.3) - 0.5) * 0.9 * st.ppp,
    ];
    let twist = (hash(fr + 0.7, seed) - 0.5) * 0.02;
    let f = Fig {
        c: [c[0] + nudge[0], c[1] + nudge[1]],
        d: rot(
            dir,
            twist + p.limp * 0.5 * (1.0 + 0.2 * wob(p.t, seed, 0.0, 0.3)),
        ),
        l,
        stretch: 1.0 + 0.16 * p.pull,
        seed,
        p,
    };
    let rough = st.rough;
    // the strips are cut with care, the body freehand
    st.rough = 0.5 * st.ppp + 0.002 * l;
    legs(st, dye, &f);
    feelers(st, dye, &f);
    st.rough = 0.9 * st.ppp + 0.008 * l;
    let outline = body(st, &f);
    st.rough = rough;
    let pen = pen(st, &f, &outline);
    dabs(dye, &f);
    pen
}

/// The ant's body as one cut: half its width at each place along it, from the gaster's tip to the jaws.
/// Each ant's proportions are its own (the scissors followed a sketch, not a pattern).
fn profile(seed: f32, side: f32, u: f32) -> f32 {
    let v = |k: f32, amt: f32| 1.0 + amt * (hash(seed, k + side * 0.5) - 0.5) * 2.0;
    let bump = |c: f32, rx: f32, ry: f32| {
        let x = (u - c) / rx;
        if x.abs() < 1.0 {
            ry * (1.0 - x * x).sqrt()
        } else {
            0.0
        }
    };
    let gaster = bump(-0.25, 0.17 * v(1.0, 0.08), 0.105 * v(2.0, 0.12));
    let waist = bump(-0.03, 0.035, 0.028);
    let thorax = bump(0.13, 0.13 * v(3.0, 0.06), 0.036 * v(4.0, 0.15));
    let neck = bump(0.26, 0.05, 0.048 * v(5.0, 0.12));
    let head = bump(0.39 * v(6.0, 0.03), 0.085, 0.075 * v(7.0, 0.1));
    gaster.max(waist).max(thorax).max(neck).max(head).max(0.014)
}

/// Where along the body each cut corner sits, tip to jaws.
const BODY: [f32; 26] = [
    -0.42, -0.4, -0.36, -0.31, -0.25, -0.19, -0.13, -0.09, -0.06, -0.03, 0.0, 0.03, 0.06, 0.1,
    0.15, 0.2, 0.23, 0.26, 0.29, 0.32, 0.35, 0.39, 0.43, 0.46, 0.48, 0.49,
];

/// One ant's frame for this exposure: where it is, which way it faces, how long, how stretched.
struct Fig {
    c: [f32; 2],
    d: [f32; 2],
    l: f32,
    stretch: f32,
    seed: f32,
    p: Pose,
}

impl Fig {
    fn look(&self, k: f32) -> [f32; 4] {
        [self.p.tone, Kind::Paper as u32 as f32, 0.0, self.seed + k]
    }
    fn wob(&self, k: f32, hz: f32) -> f32 {
        wob(self.p.t, self.seed, k, hz)
    }
    fn at(&self, s: f32, side: f32) -> [f32; 2] {
        at(self.c, self.d, s, side)
    }
}

fn wob(t: f32, seed: f32, k: f32, hz: f32) -> f32 {
    ((t * hz + seed * 0.37 + k) * std::f32::consts::TAU).sin()
}

/// The six legs, under the body: braced back when pulling, swinging when hanging or walking.
fn legs(st: &mut Stand, dye: &mut Dye, f: &Fig) {
    let (p, l) = (f.p, f.l);
    for (k, (base, ang)) in [(0.25, 0.65), (0.15, 1.6), (0.06, 2.45)].iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let kf = k as f32 + if side > 0.0 { 3.0 } else { 0.0 };
            let half = if (k % 2 == 0) == (side > 0.0) {
                0.0
            } else {
                0.5
            };
            let walk = if p.walk > 0.0 {
                0.35 * ((p.walk + half) * std::f32::consts::TAU).sin()
            } else {
                0.0
            };
            let swing = p.hang * 0.25 * f.wob(kf, 0.9) + walk;
            let brace = p.pull * (0.25 * (k as f32 - 0.5));
            let a = side * (*ang + brace + swing - 0.35 * p.limp);
            let hip = f.at(*base * l * f.stretch, side * 0.03 * l);
            let thigh = rot(f.d, a);
            let knee = [hip[0] + thigh[0] * 0.27 * l, hip[1] + thigh[1] * 0.27 * l];
            let bend = side * (0.55 - 0.3 * p.hang + 0.2 * (k as f32 - 1.0));
            let shin = rot(thigh, if k == 0 { -bend } else { bend } * 0.8);
            let foot = [knee[0] + shin[0] * 0.33 * l, knee[1] + shin[1] * 0.33 * l];
            let thigh_o = bar(hip, knee, 0.034 * l, 0.027 * l);
            let shin_o = bar(knee, foot, 0.025 * l, 0.016 * l);
            st.piece(&thigh_o, hip, 0.0, f.look(kf));
            st.piece(&shin_o, knee, 0.0, f.look(kf + 10.0));
            // a leg is thinner than the brush: the colourist's stroke runs a little over its edges
            let brush = |a: [f32; 2], b: [f32; 2], w0: f32, w1: f32| {
                bar(a, b, w0.max(0.05 * l), w1.max(0.04 * l))
            };
            dye.wash(
                &brush(hip, knee, 0.034 * l, 0.027 * l),
                LEGS,
                0.8,
                0.003 * l,
                f.seed + kf,
            );
            dye.wash(
                &brush(knee, foot, 0.025 * l, 0.016 * l),
                LEGS,
                0.8,
                0.003 * l,
                f.seed + kf + 10.0,
            );
        }
    }
}

/// The body's one piece; gives its outline (as laid) for the pen to trace.
fn body(st: &mut Stand, f: &Fig) -> Vec<[f32; 2]> {
    let (l, s) = (f.l, f.stretch);
    let along = |u: f32| {
        if u < -0.05 {
            u * l * (1.0 + 0.1 * f.p.pull)
        } else {
            u * l * s
        }
    };
    let mut o = Vec::with_capacity(2 * BODY.len());
    for &u in &BODY {
        o.push(f.at(along(u), profile(f.seed, 1.0, u) * l));
    }
    for &u in BODY.iter().rev() {
        o.push(f.at(along(u), -profile(f.seed, -1.0, u) * l));
    }
    st.piece(&o, f.c, 0.0, f.look(20.0));
    o
}

/// The pen's work on the white card, drawn in up to `ink`: the outline traced a little inside the cut,
/// the waist, the gaster's three bands, the eyes. Gives the pen's place while it draws.
fn pen(st: &mut Stand, f: &Fig, outline: &[[f32; 2]]) -> Option<[f32; 2]> {
    let ink = f.p.ink.clamp(0.0, 1.0);
    if ink <= 0.0 {
        return None;
    }
    let (l, c) = (f.l, f.c);
    let w = (0.016 * l).max(1.1 * st.ppp);
    // the traced line: pulled in toward the body's axis, not quite following the cut
    let mut trace: Vec<[f32; 2]> = outline
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
            let s = f.d[0] * dx + f.d[1] * dy;
            let ax = [c[0] + f.d[0] * s, c[1] + f.d[1] * s];
            let k_in = 0.8 + 0.08 * hash(f.seed + k as f32, 31.0);
            [ax[0] + (p[0] - ax[0]) * k_in, ax[1] + (p[1] - ax[1]) * k_in]
        })
        .collect();
    if let Some(&p0) = trace.first() {
        trace.push(p0);
    }
    let trace_upto = (ink / 0.6).min(1.0);
    st.chalk(&trace, w, 0.9, f.seed + 40.0, Kind::Ink, trace_upto);
    let mut at = None;
    if trace_upto < 1.0 {
        let k = ((trace.len() - 1) as f32 * trace_upto) as usize;
        at = trace.get(k).copied();
    }
    let g = -0.25 * l * (1.0 + 0.1 * f.p.pull);
    let gw = |u: f32| profile(f.seed, 1.0, u) * l * 0.75;
    let marks: [([f32; 2], [f32; 2], [f32; 2]); 5] = [
        (
            f.at(g + 0.07 * l, gw(-0.18)),
            f.at(g + 0.085 * l, 0.0),
            f.at(g + 0.07 * l, -gw(-0.18)),
        ),
        (
            f.at(g, gw(-0.25)),
            f.at(g + 0.02 * l, 0.0),
            f.at(g, -gw(-0.25)),
        ),
        (
            f.at(g - 0.07 * l, gw(-0.32)),
            f.at(g - 0.05 * l, 0.0),
            f.at(g - 0.07 * l, -gw(-0.32)),
        ),
        (
            f.at(0.4 * l * f.stretch, 0.045 * l),
            f.at(0.42 * l * f.stretch, 0.045 * l),
            f.at(0.43 * l * f.stretch, 0.04 * l),
        ),
        (
            f.at(0.4 * l * f.stretch, -0.045 * l),
            f.at(0.42 * l * f.stretch, -0.045 * l),
            f.at(0.43 * l * f.stretch, -0.04 * l),
        ),
    ];
    for (k, (a, b, cc)) in marks.iter().enumerate() {
        let start = 0.6 + 0.08 * k as f32;
        let u = ((ink - start) / 0.08).clamp(0.0, 1.0);
        if u <= 0.0 {
            break;
        }
        let ww = if k >= 3 { 2.2 * w } else { w };
        st.chalk(
            &[*a, *b, *cc],
            ww,
            0.9,
            f.seed + 50.0 + k as f32,
            Kind::Ink,
            u,
        );
        if u < 1.0 {
            at = Some(*b);
        }
    }
    if ink >= 1.0 {
        None
    } else {
        at
    }
}

/// The jaws (two long blades, closed hard when it pulls) and the elbowed antennae, always feeling.
fn feelers(st: &mut Stand, dye: &mut Dye, f: &Fig) {
    let (p, l, d) = (f.p, f.l, f.d);
    let head = f.at(0.39 * l * f.stretch, 0.0);
    let open = 0.45 - 0.35 * p.pull + 0.25 * p.limp;
    for side in [-1.0f32, 1.0] {
        let root = at(head, d, 0.06 * l, side * 0.04 * l);
        let tip_d = rot(d, -side * open);
        let tip = [root[0] + tip_d[0] * 0.1 * l, root[1] + tip_d[1] * 0.1 * l];
        st.piece(
            &bar(root, tip, 0.028 * l, 0.006 * l),
            root,
            0.0,
            f.look(25.0 + side),
        );
        let s = f.seed + 25.0 + side;
        dye.wash(&bar(root, tip, 0.05 * l, 0.03 * l), LEGS, 0.8, 0.003 * l, s);
        let root = at(head, d, 0.05 * l, side * 0.035 * l);
        let sd = rot(d, side * (0.7 + 0.15 * f.wob(side * 2.0, 0.6)));
        let elbow = [root[0] + sd[0] * 0.2 * l, root[1] + sd[1] * 0.2 * l];
        let fd = rot(d, -side * (0.25 + 0.2 * f.wob(side * 5.0, 0.8)));
        let tip = [elbow[0] + fd[0] * 0.24 * l, elbow[1] + fd[1] * 0.24 * l];
        st.piece(
            &bar(root, elbow, 0.016 * l, 0.014 * l),
            root,
            0.0,
            f.look(27.0 + side),
        );
        st.piece(
            &bar(elbow, tip, 0.014 * l, 0.02 * l),
            elbow,
            0.0,
            f.look(29.0 + side),
        );
        let s = f.seed + 27.0 + side;
        dye.wash(
            &bar(root, elbow, 0.04 * l, 0.04 * l),
            LEGS,
            0.7,
            0.003 * l,
            s,
        );
        dye.wash(
            &bar(elbow, tip, 0.04 * l, 0.045 * l),
            LEGS,
            0.7,
            0.003 * l,
            s + 2.0,
        );
    }
}

/// The colourist's orange (or the player's colour), a dab on each of the body's three parts.
fn dabs(dye: &mut Dye, f: &Fig) {
    let l = f.l;
    let head = f.at(0.39 * l * f.stretch, 0.0);
    let own = f.p.mark.unwrap_or(ANT);
    let turn = f.d[1].atan2(f.d[0]);
    let gaster = f.at(-0.25 * l * (1.0 + 0.1 * f.p.pull), 0.0);
    let thorax = f.at(0.19 * l * f.stretch, 0.0);
    dye.wash(
        &ellipse(gaster, [0.2 * l, 0.13 * l], turn, 14),
        own,
        0.9,
        0.025 * l,
        f.seed,
    );
    dye.wash(
        &ellipse(thorax, [0.15 * l, 0.06 * l], turn, 12),
        own,
        0.85,
        0.02 * l,
        f.seed + 1.0,
    );
    dye.wash(
        &ellipse(head, [0.1 * l, 0.09 * l], turn, 12),
        own,
        0.9,
        0.02 * l,
        f.seed + 2.0,
    );
}

/// A larva held in a carrier's jaws: a white grub of card, undyed.
pub fn larva(st: &mut Stand, dye: &mut Dye, c: [f32; 2], dir: [f32; 2], len: f32, seed: f32) {
    let o = ellipse(c, [0.2 * len, 0.1 * len], dir[1].atan2(dir[0]) + 1.4, 12);
    st.piece(&o, c, 0.0, [0.97, Kind::Paper as u32 as f32, 0.0, seed]);
    dye.wash(&o, [1.0, 1.0, 1.0], 1.0, 0.01 * len, seed);
}
