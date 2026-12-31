//! The runner: a chasqui as Guaman Poma drew one (Nueva corónica, drawing 138, p. 352): a tall feather on
//! his head, so the next runner could see him from far off, a knee-length tunic belted at the waist, a
//! bundle tied on his back, sandals, and the conch (pututu) he blew to call ahead. Here he is a cut-out:
//! each limb its own piece of the drawing, outlined in pen, pinned at its joint and moved a little between
//! frames, as the pieces of a drawing are moved for stop motion. His pose is chosen from eight a stride.
//!
//! A runner's tunic says whose he is, on every phone the same (`pattern`): checks, black with a white yoke,
//! a band of squares, stripes; the road's own runners wear plain cloth.

use crate::ink::{At, Cut, Ink, Pen, INK, PAPER};
use crate::relay::{CORDS, SPRINT};
use std::f32::consts::TAU;

/// What a runner is doing, as drawn.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// Where his feet are (page pixels) and pixels a unit (his height).
    pub feet: [f32; 2],
    pub s: f32,
    /// Facing left (looking back down the road).
    pub left: bool,
    /// The running cycle's phase, and speed (figure heights a second).
    pub stride: f32,
    pub v: f32,
    pub breath: f32,
    /// Out of breath: bent over, walking, until it comes back.
    pub spent: bool,
    /// 0..1 through blowing the conch (0: not blowing).
    pub blow: f32,
    /// Holding the rope after a stumble.
    pub stumble: bool,
    /// Ready: called, an arm up to say so.
    pub ready: bool,
    /// Whose (`None`: the road's own).
    pub seat: Option<u8>,
    /// Its own seed (how its pen went).
    pub seed: f32,
    /// The time (for breath).
    pub t: f32,
    pub alpha: f32,
}

/// Where his hands and mouth are on the page, after drawing (for the quipu, the conch's call).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub front: [f32; 2],
    pub back: [f32; 2],
    pub mouth: [f32; 2],
}

const THIGH: f32 = 0.25;
const SHIN: f32 = 0.25;
const UPPER: f32 = 0.19;
const FORE: f32 = 0.18;
const HIP: f32 = 0.47;
const LIMB: f32 = 0.07;

/// One limb: two pieces, outlined in pen and pinned (thigh and shin, or upper arm and forearm), ending in
/// a foot or a hand. Returns the end's place on the page.
fn limb(
    ink: &mut Ink,
    at: &At,
    [a, b]: [f32; 2],
    [l0, l1]: [f32; 2],
    foot: bool,
    pen: Pen,
) -> [f32; 2] {
    let j0 = at.child([0.0, 0.0], a);
    let p0 = j0.p([0.0, 0.0]);
    let p1 = j0.p([0.0, -l0]);
    let j1 = j0.child([0.0, -l0], b);
    let p2 = j1.p([0.0, -l1]);
    let w = LIMB * at.s;
    let line = 2.0_f32.max(at.s * 0.013);
    for (q0, q1, ww) in [(p0, p1, w * 1.08), (p1, p2, w * 0.9)] {
        ink.line(&[q0, q1], ww + line * 2.0, INK, pen);
        ink.line(&[q0, q1], ww, PAPER, Pen::steady());
    }
    if foot {
        // a sandal: a flat sole and its ties
        let toe = j1.child([0.0, -l1], -a - b);
        let sole = [toe.p([-0.03, -0.01]), toe.p([0.09, -0.01])];
        ink.line(&sole, line * 2.2, INK, pen);
        ink.line(&[toe.p([0.0, 0.02]), toe.p([0.06, -0.005])], line, INK, pen);
    } else {
        ink.dot(p2, w * 0.55 + line, INK);
        ink.dot(p2, w * 0.55, PAPER);
    }
    p2
}

/// The legs' and arms' angles for a phase of the stride at a speed (0..1 of a sprint).
fn gait(phase: f32, run: f32) -> ([f32; 2], [f32; 2], [f32; 2], [f32; 2]) {
    let swing = 0.18 + 0.5 * run;
    let leg = |p: f32| {
        let s = (p * TAU).sin();
        let thigh = swing * s;
        // the knee folds as the leg comes through
        let knee = -(0.25 + 1.3 * run) * ((p * TAU + 1.4).sin().max(0.0));
        (thigh, knee)
    };
    let (ft, fk) = leg(phase);
    let (bt, bk) = leg(phase + 0.5);
    let arm = |p: f32| {
        let s = (p * TAU).sin();
        (-(0.15 + 0.6 * run) * s, 0.9 + 0.6 * run)
    };
    let (fa, ff) = arm(phase + 0.5);
    let (ba, bf) = arm(phase);
    ([ft, fk], [bt, bk], [fa, ff], [ba, bf])
}

/// A hash of a drawing and a piece, -1..1: how far a hand set the piece off from where it was meant.
pub fn nudge(drawing: f32, seed: f32) -> f32 {
    let x = (drawing * 12.9898 + seed * 78.233).sin() * 43_758.547;
    x.fract() * 2.0 - 1.0
}

/// Draws the runner as a cutting laid on the plate (its shadow, its paper edge, then the drawing), set
/// down by hand a little off each drawing; his breath after, on the acetate over him. Returns his hands.
pub fn runner(ink: &mut Ink, p: &Pose) -> Hands {
    let d = (p.t * 24.0).floor();
    let mut q = *p;
    q.feet[0] += nudge(d, p.seed) * p.s * 0.006;
    q.feet[1] += nudge(d, p.seed + 1.0) * p.s * 0.004;
    let alpha = p.alpha.clamp(0.0, 1.0);
    ink.alpha = alpha;
    let s = p.s;
    ink.keep_clear([
        q.feet[0] - s * 0.4,
        q.feet[1] - s * 1.15,
        q.feet[0] + s * 0.45,
        q.feet[1],
    ]);
    let (hands, head) = ink.cut(Cut::figure(p.s, p.seed), |ink| {
        ink.alpha = alpha;
        pieces(ink, &q, d)
    });
    let tired = (1.0 - p.breath).clamp(0.0, 1.0);
    let moving = p.v > 0.15;
    ink.alpha = alpha;
    if p.breath < 0.55 && moving || p.breath < 0.3 || p.spent {
        puffs(ink, &head, p.t, tired, Pen::hand(p.seed));
    }
    ink.alpha = 1.0;
    hands
}

/// How his chest heaves (-1..1, scaled by how tired he is): faster and deeper as the breath goes.
fn heave(p: &Pose) -> f32 {
    let tired = (1.0 - p.breath).clamp(0.0, 1.0);
    let rate = 1.2 + 2.6 * tired;
    (p.t * TAU * rate).sin() * tired.powf(1.3)
}

/// The runner's pieces, each pinned at its joint; returns his hands and his head's place.
fn pieces(ink: &mut Ink, p: &Pose, d: f32) -> (Hands, At) {
    let run = (p.v / SPRINT).clamp(0.0, 1.0);
    let moving = p.v > 0.15;
    // eight poses a stride, as a drawing is moved piece by piece between frames
    let phase = if moving {
        (p.stride * 8.0).floor() / 8.0
    } else {
        0.0
    };
    let tired = (1.0 - p.breath).clamp(0.0, 1.0);
    let heave = heave(p);
    let lean = if p.stumble {
        0.55
    } else if p.spent {
        0.5 + 0.04 * heave
    } else {
        0.06 + 0.2 * run + 0.3 * tired * tired
    };
    let bounce = if moving {
        0.025 * run * (phase * TAU * 2.0).cos().abs()
    } else {
        0.0
    };
    let crouch = if p.stumble { 0.1 } else { 0.0 };
    let base = At {
        o: p.feet,
        turn: nudge(d, p.seed + 2.0) * 0.01,
        s: p.s,
        flip: p.left,
    };
    let hip = base.child([0.0, HIP + bounce - crouch], -lean);
    let pen = Pen::hand(p.seed);
    let (mut fl, mut bl, mut fa, mut ba) = if moving {
        gait(phase, run)
    } else {
        ([0.06, -0.04], [-0.08, -0.02], [0.12, 0.35], [-0.1, 0.3])
    };
    // each limb set down by hand, a little off its drawing
    for (i, a) in [&mut fl, &mut bl, &mut fa, &mut ba].into_iter().enumerate() {
        a[0] += nudge(d, p.seed + 3.0 + i as f32) * 0.035;
    }
    if p.spent && !p.stumble {
        // bent over, a hand on his knee
        fa = [0.35 + 0.05 * heave, 0.25];
    }
    if p.stumble {
        fl = [0.9, -1.6];
        bl = [-0.3, -0.9];
        fa = [1.6, 0.4];
    }
    if p.ready {
        fa = [2.6, 0.6];
    }
    let blowing = p.blow > 0.0 && p.blow < 1.0;
    if blowing {
        // the back arm brings the conch up to his mouth
        ba = [2.25, 1.5];
    }
    // the legs come out from under the tunic: drawn first, the far one first
    // the shoulders rise and fall as he heaves for breath
    let shoulder = [0.0, 0.33 + 0.035 * heave];
    let back = limb(
        ink,
        &hip.child(shoulder, 0.0),
        [ba[0] + lean, ba[1]],
        [UPPER, FORE],
        false,
        pen,
    );
    // (legs counter the lean, so the feet stay under him)
    limb(ink, &hip, [bl[0] + lean, bl[1]], [THIGH, SHIN], true, pen);
    limb(ink, &hip, [fl[0] + lean, fl[1]], [THIGH, SHIN], true, pen);
    tunic(ink, &hip, p.seat, heave, pen);
    let droop = if p.spent {
        1.0
    } else {
        (tired - 0.3).max(0.0) / 0.7
    };
    let head = hip.child([0.02, 0.42 + 0.04 * heave], lean * 0.4 + 0.2 * droop);
    let mouth = face(ink, &head, droop, pen);
    bundle(ink, &hip, pen);
    if blowing {
        conch(ink, &head.child([0.11, -0.01], -0.2), p.s, pen);
    }
    let front = limb(
        ink,
        &hip.child(shoulder, 0.0),
        [fa[0] + lean, fa[1]],
        [UPPER, FORE],
        false,
        pen,
    );
    if !blowing {
        // the conch hangs from his back hand
        conch(ink, &At::new(back, p.s), p.s * 0.8, pen);
    }
    (Hands { front, back, mouth }, head)
}

/// The tunic (unku), knee-length and belted, in its wearer's pattern.
fn tunic(ink: &mut Ink, hip: &At, seat: Option<u8>, heave: f32, pen: Pen) {
    // corners: shoulders and hem, in the hip's frame (y up); the chest swells as he breathes
    let tl = [-0.1 - 0.02 * heave, 0.35 + 0.035 * heave];
    let tr = [0.09 + 0.05 * heave, 0.35 + 0.035 * heave];
    let br = [0.16, -0.17];
    let bl = [-0.17, -0.17];
    let line = 2.0_f32.max(hip.s * 0.012);
    let at = |u: f32, v: f32| {
        // bilinear over the tunic: u across (0 back, 1 front), v down (0 shoulders, 1 hem)
        let top = [tl[0] + (tr[0] - tl[0]) * u, tl[1] + (tr[1] - tl[1]) * u];
        let bot = [bl[0] + (br[0] - bl[0]) * u, bl[1] + (br[1] - bl[1]) * u];
        hip.p([
            top[0] + (bot[0] - top[0]) * v,
            top[1] + (bot[1] - top[1]) * v,
        ])
    };
    let quad = |ink: &mut Ink, u0: f32, v0: f32, u1: f32, v1: f32| {
        ink.fill(&[at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)], INK);
    };
    let pattern = seat.map(|s| s % 4);
    let ground = if pattern == Some(1) { INK } else { PAPER };
    ink.fill(
        &[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)],
        ground,
    );
    match pattern {
        Some(0) => {
            // checks, as the Inca's black-and-white checked tunics
            for row in 0..5 {
                for col in 0..4 {
                    if (row + col) % 2 == 0 {
                        let (u0, v0) = (col as f32 / 4.0, 0.3 + row as f32 * 0.14);
                        quad(ink, u0, v0, u0 + 0.25, v0 + 0.14);
                    }
                }
            }
        }
        Some(1) => {
            // black, with a white yoke at the neck
            ink.fill(&[at(0.2, 0.0), at(0.8, 0.0), at(0.5, 0.3)], PAPER);
            ink.line(
                &[at(0.0, 0.93), at(1.0, 0.93)],
                line * 1.4,
                PAPER,
                Pen::steady(),
            );
        }
        Some(2) => {
            // a band of squares (tocapu) at the waist, each with its sign
            for col in 0..4 {
                let u0 = col as f32 / 4.0 + 0.02;
                let (v0, v1) = (0.42, 0.62);
                quad(ink, u0, v0, u0 + 0.21, v1);
                let c = at(u0 + 0.105, 0.52);
                let d = hip.s * 0.018;
                ink.fill(
                    &[
                        [c[0], c[1] - d],
                        [c[0] + d, c[1]],
                        [c[0], c[1] + d],
                        [c[0] - d, c[1]],
                    ],
                    PAPER,
                );
            }
            ink.line(&[at(0.0, 0.88), at(1.0, 0.88)], line * 1.6, INK, pen);
        }
        Some(_) => {
            for col in 0..5 {
                if col % 2 == 0 {
                    let u0 = col as f32 / 5.0;
                    quad(ink, u0, 0.25, u0 + 0.2, 1.0);
                }
            }
        }
        None => {
            // plain cloth: its folds
            for u in [0.3, 0.55, 0.78] {
                ink.line(&[at(u, 0.45), at(u + 0.04, 0.95)], line * 0.8, INK, pen);
            }
        }
    }
    let rim = [
        at(0.0, 0.0),
        at(1.0, 0.0),
        at(1.0, 1.0),
        at(0.0, 1.0),
        at(0.0, 0.0),
    ];
    ink.line(&rim, line * 1.2, INK, pen);
    // the belt
    let belt_ink = if pattern == Some(1) { PAPER } else { INK };
    ink.line(&[at(0.0, 0.3), at(1.0, 0.3)], line * 1.5, belt_ink, pen);
}

/// The head in profile: brow, nose, chin, an eye, the headband and the tall feathers, which droop as his
/// breath goes (`droop` 0..1), and his mouth open for air. Returns the mouth.
fn face(ink: &mut Ink, head: &At, droop: f32, pen: Pen) -> [f32; 2] {
    let line = 2.0_f32.max(head.s * 0.012);
    let k = 1.3;
    let q = |x: f32, y: f32| head.p([x * k, y * k]);
    let skull: Vec<[f32; 2]> = (0..=14)
        .map(|i| {
            let a = 0.9 + i as f32 / 14.0 * 4.6;
            q(0.06 * a.cos() - 0.005, 0.07 * a.sin() + 0.07)
        })
        .collect();
    let profile = [
        q(0.052, 0.12),
        q(0.062, 0.085),
        q(0.085, 0.068),
        q(0.063, 0.058),
        q(0.067, 0.042),
        q(0.058, 0.025),
        q(0.045, 0.0),
        q(0.0, -0.01),
    ];
    let mut outline = skull;
    outline.extend(profile);
    ink.fill(&outline, PAPER);
    ink.line(&outline, line * 1.1, INK, pen);
    ink.dot(q(0.036, 0.085), line * 1.2, INK);
    ink.line(&[q(0.022, 0.1), q(0.05, 0.103)], line * 0.8, INK, pen);
    if droop > 0.3 {
        // his mouth open, gasping
        let c = q(0.05, 0.03);
        ink.dot(c, head.s * 0.012 * (0.6 + droop), INK);
    } else {
        ink.line(&[q(0.04, 0.032), q(0.058, 0.034)], line * 0.8, INK, pen);
    }
    // long hair down the back of the head
    ink.line(
        &[q(-0.05, 0.12), q(-0.08, 0.05), q(-0.075, -0.03)],
        line * 1.3,
        INK,
        pen,
    );
    // the headband, and its feathers standing up (pluma, quitasol de blanco)
    ink.line(&[q(-0.068, 0.118), q(0.056, 0.124)], line * 2.6, INK, pen);
    for i in 0..3 {
        let a = -0.75 + i as f32 * 0.28 - droop * (1.3 + 0.2 * i as f32);
        let root = q(-0.03 + i as f32 * 0.015, 0.13);
        let len = 0.17 - 0.02 * i as f32;
        let tip = head.p([(-0.03 + a.sin() * len) * k, (0.13 + a.cos() * len) * k]);
        let mid = [(root[0] + tip[0]) * 0.5, (root[1] + tip[1]) * 0.5];
        let n = [-(tip[1] - root[1]) * 0.13, (tip[0] - root[0]) * 0.13];
        let vane = [
            root,
            [mid[0] + n[0], mid[1] + n[1]],
            tip,
            [mid[0] - n[0], mid[1] - n[1]],
        ];
        ink.fill(&vane, PAPER);
        let mut rim = vane.to_vec();
        rim.push(root);
        ink.line(&rim, line * 0.8, INK, pen);
        ink.line(&[root, tip], line * 0.6, INK, pen);
    }
    q(0.066, 0.034)
}

/// The bundle tied on his back (his mantle), with its knot across the chest.
fn bundle(ink: &mut Ink, hip: &At, pen: Pen) {
    let line = 2.0_f32.max(hip.s * 0.012);
    let pts: Vec<[f32; 2]> = [
        [-0.13, 0.34],
        [-0.2, 0.3],
        [-0.23, 0.16],
        [-0.2, 0.06],
        [-0.13, 0.05],
    ]
    .iter()
    .map(|q| hip.p(*q))
    .collect();
    ink.fill(&pts, PAPER);
    ink.line(&pts, line * 1.1, INK, pen);
    ink.line(
        &[hip.p([-0.19, 0.24]), hip.p([-0.15, 0.14])],
        line * 0.7,
        INK,
        pen,
    );
    ink.line(
        &[hip.p([-0.13, 0.33]), hip.p([0.1, 0.26])],
        line * 1.3,
        INK,
        pen,
    );
}

/// The conch (pututu): a spiral shell, its mouth toward the front.
fn conch(ink: &mut Ink, at: &At, s: f32, pen: Pen) {
    let k = s / at.s.max(1.0);
    let q = |x: f32, y: f32| at.p([x * k, y * k]);
    let shell = [
        q(0.0, 0.0),
        q(0.05, 0.03),
        q(0.13, 0.035),
        q(0.17, 0.0),
        q(0.12, -0.035),
        q(0.04, -0.03),
    ];
    ink.fill(&shell, PAPER);
    let mut rim = shell.to_vec();
    rim.push(shell[0]);
    let line = 2.0_f32.max(s * 0.011);
    ink.line(&rim, line, INK, pen);
    ink.line(&[q(0.06, 0.03), q(0.08, -0.03)], line * 0.8, INK, pen);
    ink.line(&[q(0.1, 0.034), q(0.12, -0.034)], line * 0.8, INK, pen);
}

/// Breath in the cold air of the passes: little curls before his mouth, more as he tires.
fn puffs(ink: &mut Ink, head: &At, t: f32, tired: f32, pen: Pen) {
    let line = 2.0_f32.max(head.s * 0.011);
    let n = 1 + (tired * 4.0) as usize;
    let beat = 1.2 + tired * 2.6;
    for i in 0..n {
        let age = (t * beat + i as f32 / n as f32).fract();
        let c = [0.11 + 0.2 * age, 0.04 + 0.05 * age];
        let r = 0.015 + 0.035 * age * (0.5 + tired);
        let pts: Vec<[f32; 2]> = (0..9)
            .map(|k| {
                let a = k as f32 / 8.0 * 4.5;
                let rr = r * (1.0 - k as f32 / 12.0);
                head.p([c[0] + rr * a.cos(), c[1] + rr * a.sin()])
            })
            .collect();
        ink.alpha *= 1.0 - age * 0.5;
        ink.line(&pts, line, INK, pen);
        ink.alpha /= 1.0 - age * 0.5;
    }
}

/// The call: lines spreading from the conch's mouth (or a shout's), `age` 0..1.
pub fn call(ink: &mut Ink, mouth: [f32; 2], left: bool, s: f32, age: f32, seed: f32) {
    let line = 2.0_f32.max(s * 0.01);
    let dir = if left { -1.0 } else { 1.0 };
    for k in 0..3 {
        let r = s * (0.08 + 0.09 * k as f32 + 0.12 * age);
        let pts: Vec<[f32; 2]> = (0..9)
            .map(|i| {
                let a = -0.6 + i as f32 / 8.0 * 1.2;
                [mouth[0] + dir * r * a.cos(), mouth[1] - r * a.sin()]
            })
            .collect();
        ink.alpha = (1.0 - age).clamp(0.0, 1.0);
        ink.line(
            &pts,
            line * (1.3 - 0.3 * k as f32),
            INK,
            Pen::hand(seed + k as f32),
        );
    }
    ink.alpha = 1.0;
}

/// The quipu: its main cord held at `hand`, the pendant cords hanging, each with its knots; a changed word
/// a tangled cord. `swing` sways it with the stride. A cutting of its own, its shadow under it.
pub fn quipu(
    ink: &mut Ink,
    hand: [f32; 2],
    s: f32,
    knots: &[u8; CORDS],
    changed: &[bool; CORDS],
    swing: f32,
    seed: f32,
) {
    let tangle = changed.map(|c| if c { 1.0 } else { 0.0 });
    quipu_tangling(ink, hand, s, knots, &tangle, swing, seed);
}

/// The box a quipu of size `s` held at `hand` can cover, straight or tangled, with its cut's shadow
/// (left, top, right, bottom).
pub fn quipu_reach(hand: [f32; 2], s: f32) -> [f32; 4] {
    let shadow = (s * 0.012).max(2.0);
    [
        hand[0] - 0.06 * s,
        hand[1] - 0.02 * s,
        hand[0] + 0.2 * s + shadow,
        hand[1] + 0.29 * s + shadow,
    ]
}

/// The quipu with each cord `tangle` (0 straight, 1 tangled) of the way into a tangle.
pub fn quipu_tangling(
    ink: &mut Ink,
    hand: [f32; 2],
    s: f32,
    knots: &[u8; CORDS],
    tangle: &[f32; CORDS],
    swing: f32,
    seed: f32,
) {
    let cut = Cut {
        margin: (s * 0.004).max(1.0),
        shadow: [(s * 0.012).max(2.0), (s * 0.01).max(1.5)],
        seed,
    };
    let alpha = ink.alpha;
    ink.cut(cut, |ink| {
        ink.alpha = alpha;
        cords(ink, hand, s, knots, tangle, swing, seed)
    });
}

fn cords(
    ink: &mut Ink,
    hand: [f32; 2],
    s: f32,
    knots: &[u8; CORDS],
    tangle: &[f32; CORDS],
    swing: f32,
    seed: f32,
) {
    let line = 1.8_f32.max(s * 0.008);
    let pen = Pen::hand(seed);
    let main = [
        [hand[0] - 0.02 * s, hand[1]],
        [hand[0] + 0.07 * s, hand[1] + 0.012 * s],
        [hand[0] + 0.16 * s, hand[1] + 0.03 * s],
    ];
    ink.line(&main, line * 1.6, INK, pen);
    let len = 0.24 * s;
    for c in 0..CORDS {
        let f = c as f32 / (CORDS - 1) as f32;
        let top = [
            main[0][0] + (main[2][0] - main[0][0]) * f,
            main[0][1] + (main[2][1] - main[0][1]) * f,
        ];
        let sw = swing * (0.6 + 0.4 * f);
        let a = tangle[c].clamp(0.0, 1.0);
        let a = a * a * (3.0 - 2.0 * a);
        // straight, its knots in a row; tangled, it loops on itself, drawn up short, its knots anywhere
        let at = |d: f32| {
            let straight = [top[0] + sw * d * 0.05 * s, top[1] + d * len];
            // tangled: the cord hangs a little way, then winds round itself in loops, drawn up short
            let u = ((d - 0.25) / 0.75).max(0.0);
            let turn = u * std::f32::consts::TAU * 2.3 + c as f32 * 0.9;
            let ring = 0.03 * s * (0.5 + 0.5 * u.min(0.4) / 0.4);
            let loose = [
                top[0] + sw * d * 0.05 * s + turn.sin() * ring,
                top[1] + d.min(0.25) * len + u * 0.32 * len + (1.0 - turn.cos()) * ring * 0.8,
            ];
            [
                straight[0] + (loose[0] - straight[0]) * a,
                straight[1] + (loose[1] - straight[1]) * a,
            ]
        };
        let pts: Vec<[f32; 2]> = (0..32).map(|i| at(i as f32 / 31.0)).collect();
        ink.line(&pts, line, INK, pen);
        let n = knots[c].clamp(1, 9);
        for k in 0..n {
            let row = 0.3 + 0.6 * k as f32 / 9.0;
            let anywhere = ((k as f32 * 2.7 + c as f32 * 1.3).sin() * 0.5 + 0.5) * 0.95;
            ink.dot(at(row + (anywhere - row) * a), line * (1.9 - 0.7 * a), INK);
        }
    }
}
