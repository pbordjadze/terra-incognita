//! One weaver ant as a jointed cut-out: head and jaws, the long narrow thorax, the waist, the gaster, six
//! long legs in two pieces each and elbowed antennae, every piece its own bit of card hinged to the next,
//! moved a little for each exposure (Julius's cut-outs were jointed figures). The colourist brushes one
//! wash of orange over the body, never the fine legs.

use crate::dye::{Dye, ANT, LEGS};
use crate::stand::{bar, ellipse, Kind, Stand};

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
}

fn at(c: [f32; 2], d: [f32; 2], s: f32, side: f32) -> [f32; 2] {
    // a point `s` along the body (front +) and `side` across, from the middle `c`
    [c[0] + d[0] * s - d[1] * side, c[1] + d[1] * s + d[0] * side]
}

fn rot(d: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

/// Lays one ant: its middle at `c`, its head toward the unit `dir`, `len` px long.
pub fn ant(st: &mut Stand, dye: &mut Dye, c: [f32; 2], dir: [f32; 2], len: f32, p: Pose) {
    let l = len * p.scale.max(0.3);
    let seed = (p.seed % 9973) as f32;
    let f = Fig {
        c,
        d: rot(dir, p.limp * 0.5 * (1.0 + 0.2 * wob(p.t, seed, 0.0, 0.3))),
        l,
        stretch: 1.0 + 0.07 * p.pull,
        seed,
        p,
    };
    legs(st, dye, &f);
    let head = body(st, &f);
    feelers(st, dye, &f, head);
    dabs(dye, &f, head);
}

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

/// The gaster, the waist, the thorax (pronotum and the long narrow rest) and the head; gives the head's middle.
fn body(st: &mut Stand, f: &Fig) -> [f32; 2] {
    let (l, s) = (f.l, f.stretch);
    let turn = f.d[1].atan2(f.d[0]);
    let parts = [
        (-0.25 * (1.0 + 0.06 * f.p.pull), [0.17, 0.105], turn, 14),
        (-0.03 / s, [0.035, 0.03], 0.0, 8),
        (0.13, [0.13, 0.038], turn, 12),
        (0.26, [0.05, 0.05], 0.0, 10),
        (0.39, [0.085, 0.075], turn, 12),
    ];
    let mut head = f.c;
    for (k, (along, r, a, n)) in parts.iter().enumerate() {
        let along = if k == 0 { *along * l } else { *along * l * s };
        let m = f.at(along, 0.0);
        st.piece(
            &ellipse(m, [r[0] * l, r[1] * l], *a, *n),
            m,
            0.0,
            f.look(20.0 + k as f32),
        );
        head = m;
    }
    head
}

/// The jaws (two long blades, closed hard when it pulls) and the elbowed antennae, always feeling.
fn feelers(st: &mut Stand, dye: &mut Dye, f: &Fig, head: [f32; 2]) {
    let (p, l, d) = (f.p, f.l, f.d);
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

/// The colourist's orange, a dab on each of the body's three parts.
fn dabs(dye: &mut Dye, f: &Fig, head: [f32; 2]) {
    let l = f.l;
    let turn = f.d[1].atan2(f.d[0]);
    let gaster = f.at(-0.25 * l * (1.0 + 0.06 * f.p.pull), 0.0);
    let thorax = f.at(0.19 * l * f.stretch, 0.0);
    dye.wash(
        &ellipse(gaster, [0.2 * l, 0.13 * l], turn, 14),
        ANT,
        0.9,
        0.025 * l,
        f.seed,
    );
    dye.wash(
        &ellipse(thorax, [0.15 * l, 0.06 * l], turn, 12),
        ANT,
        0.85,
        0.02 * l,
        f.seed + 1.0,
    );
    dye.wash(
        &ellipse(head, [0.1 * l, 0.09 * l], turn, 12),
        ANT,
        0.9,
        0.02 * l,
        f.seed + 2.0,
    );
}

/// A larva held in a carrier's jaws: a white grub of card, undyed.
pub fn larva(st: &mut Stand, c: [f32; 2], dir: [f32; 2], len: f32, seed: f32) {
    let o = ellipse(c, [0.2 * len, 0.1 * len], dir[1].atan2(dir[0]) + 1.4, 12);
    st.piece(&o, c, 0.0, [0.97, Kind::Paper as u32 as f32, 0.0, seed]);
}
