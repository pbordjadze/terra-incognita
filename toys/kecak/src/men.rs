//! The men of the circle, as one drawing shows each: seated cross-legged facing the lamp, seen from
//! behind and above (from outside the circle, where you sit), drawn in pen with a tone brushed in, the
//! hair solid ink, a black-and-white checked cloth round the waist. On their part's count a man's arms
//! go up toward the fire, fingers spread, with the strokes a cartoonist draws round a shout; between
//! counts they sway together; at the end of a passage the whole circle's arms go up, and after the
//! cut-off they lie back. A man of a part nobody chants is left in pencil, not inked: a gap in the ring.

use crate::hand::{Figure, Hand};

/// A man's pose in this drawing.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// arms raised (0 on the knees .. 1 flung up to the fire)
    pub lift: f64,
    /// leaning across (−1..1), the circle's sway
    pub lean: f64,
    /// lying back (0 seated .. 1 flat)
    pub back: f64,
    /// a call just made: the strokes round his hands (0..1)
    pub call: f64,
    /// what the light comes through his body and his cloth as (the tone, and the plastic he is on)
    pub skin: [f32; 3],
    pub cloth: [f32; 3],
    /// left in pencil: his part has gone quiet
    pub sketch: bool,
}

/// What shapes his body: arms, sway, lying back.
struct BodyPose {
    lift: f64,
    lean: f64,
    back: f64,
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A man's body in this picture: where his shoulders, head, elbows and hands are (his own frame).
struct Body {
    lift: f64,
    back: f64,
    build: f64,
    shoulder: [f64; 2],
    head: [f64; 2],
}

impl Body {
    fn new(p: &BodyPose, who: u64) -> Body {
        let back = p.back.clamp(0.0, 1.0);
        let lift = p.lift.clamp(0.0, 1.0) * (1.0 - back);
        let lean = p.lean * (1.0 - back);
        let build = 1.0 + 0.08 * (((who * 2654435761) % 97) as f64 / 97.0 - 0.5);
        // lying back, the body swings out toward you: v runs down past the hips
        let up = 1.0 - 2.0 * back;
        // reaching for the fire, the whole body leans in
        let reach = 0.07 * lift;
        Body {
            lift,
            back,
            build,
            shoulder: [lean * 0.22, (0.47 + reach) * up],
            head: [lean * 0.3, (0.66 + reach * 1.3) * up],
        }
    }

    fn sh(&self, side: f64) -> [f64; 2] {
        [
            self.shoulder[0] + side * 0.17 * self.build,
            self.shoulder[1],
        ]
    }

    /// The elbow and hand: on the knees, or up toward the fire; lying back, out along the ground.
    fn arm(&self, side: f64) -> ([f64; 2], [f64; 2]) {
        let s0 = self.sh(side);
        if self.back > 0.5 {
            return (
                [s0[0] + side * 0.2, s0[1] + 0.05],
                [s0[0] + side * 0.42, s0[1] + 0.12],
            );
        }
        let l = self.lift;
        let rest_e = [side * 0.25, 0.28];
        let rest_h = [side * 0.21, 0.1];
        let up_e = [s0[0] + side * 0.13, s0[1] + 0.27];
        let up_h = [s0[0] + side * 0.2, s0[1] + 0.58];
        (
            [mix(rest_e[0], up_e[0], l), mix(rest_e[1], up_e[1], l)],
            [mix(rest_h[0], up_h[0], l), mix(rest_h[1], up_h[1], l)],
        )
    }
}

/// The lap's ends: the cloth wrapped round the hips and crossed knees.
const LAP: [[f64; 2]; 2] = [[-0.27, 0.04], [0.27, 0.04]];

/// The parts of a man as strokes in his own frame: (from, to, half-width), the back first.
fn strokes(b: &Body) -> [([f64; 2], [f64; 2], f64); 7] {
    let (l, r) = (b.sh(-1.0), b.sh(1.0));
    let (el, hl) = b.arm(-1.0);
    let (er, hr) = b.arm(1.0);
    [
        (LAP[0], LAP[1], 0.075),
        ([0.0, 0.1], b.shoulder, 0.14 * b.build),
        (l, r, 0.07),
        (l, el, 0.05),
        (el, hl, 0.045),
        (r, er, 0.05),
        (er, hr, 0.045),
    ]
}

/// One man. The pen goes round him first (each stroke drawn a little wider in ink), then the inside is
/// filled with his tone, so his own lines inside are covered and only his outline is left; the hair and
/// the cloth's checks last.
pub fn man(h: &mut Hand, f: Figure, p: Pose, who: u64) {
    let pose_body = Body::new(
        &BodyPose {
            lift: p.lift,
            lean: p.lean,
            back: p.back,
        },
        who,
    );
    let b = &pose_body;
    let parts = strokes(b);
    let line = f.l(0.026).max(0.55);
    let hp = f.p(b.head[0], b.head[1]);
    let head = f.l(0.085);
    if p.sketch {
        for (a, z, _) in parts {
            let (pa, pz) = (f.p(a[0], a[1]), f.p(z[0], z[1]));
            h.pencil(pa, pz, line * 0.5);
        }
        h.pencil(hp, hp, head * 0.5);
        return;
    }
    // the outline
    for (a, z, w) in parts {
        h.ink(f.p(a[0], a[1]), f.p(z[0], z[1]), f.l(w) + line, 0.95);
    }
    h.dot(hp, head + line, 0.95);
    // the inside, in his tone (arms at rest hang in front of him, behind his back as you see him)
    let behind = b.lift < 0.45 && b.back < 0.5;
    let order: [usize; 7] = if behind {
        [3, 4, 5, 6, 0, 1, 2]
    } else {
        [0, 1, 2, 3, 4, 5, 6]
    };
    for i in order {
        let (a, z, w) = parts[i];
        let colour = if i == 0 { p.cloth } else { p.skin };
        h.paper(f.p(a[0], a[1]), f.p(z[0], z[1]), f.l(w), colour, 1.0);
    }
    // the hair, solid ink
    h.dot(hp, head * 0.92, 0.97);
    // the cloth's checks
    for (j, v) in [0.0, 0.055].into_iter().enumerate() {
        for k in 0..6 {
            if (k + j) % 2 == 1 {
                continue;
            }
            let u = -0.25 + k as f64 * 0.1;
            h.ink(f.p(u, v + 0.012), f.p(u + 0.04, v + 0.012), f.l(0.02), 0.85);
        }
    }
    hands(h, f, b, p.call);
}

/// The hands up: fingers spread, and round them the strokes of a shout.
fn hands(h: &mut Hand, f: Figure, b: &Body, call: f64) {
    if b.lift <= 0.35 || b.back > 0.5 {
        return;
    }
    for side in [-1.0, 1.0] {
        let (e, hd) = b.arm(side);
        let dir = [hd[0] - e[0], hd[1] - e[1]];
        let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-6);
        let d = [dir[0] / len, dir[1] / len];
        for k in 0..5 {
            let fan = (k as f64 - 2.0) * 0.32 + side * 0.1 + 0.1 * h.rng.signed();
            let (ca, sa) = (fan.cos(), fan.sin());
            let fd = [d[0] * ca - d[1] * sa, d[0] * sa + d[1] * ca];
            let tip = [hd[0] + fd[0] * 0.1, hd[1] + fd[1] * 0.1];
            h.ink(f.p(hd[0], hd[1]), f.p(tip[0], tip[1]), f.l(0.014), 0.9);
        }
        if call < 0.15 {
            continue;
        }
        // the shout: three short strokes fanned out past the fingers
        for k in 0..3 {
            let fan = (k as f64 - 1.0) * 0.45 + side * 0.25;
            let (ca, sa) = (fan.cos(), fan.sin());
            let fd = [d[0] * ca - d[1] * sa, d[0] * sa + d[1] * ca];
            let r0 = 0.17;
            let r1 = r0 + 0.12 * call;
            let a = f.p(hd[0] + fd[0] * r0, hd[1] + fd[1] * r0);
            let z = f.p(hd[0] + fd[0] * r1, hd[1] + fd[1] * r1);
            h.ink(a, z, f.l(0.016), 0.9);
        }
    }
}
