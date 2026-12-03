//! The puppets: the male, the females and the leaves, each modelled anew in clay for every exposure from
//! its pose (`male`, `female`, `leaf`). A bird's frame: its feet at `pos`, `fwd` the way it faces, `up`,
//! and `side` across. Sizes after the Australian Museum's measures (male 27 cm, female 25 cm, tail
//! included); the proportions and the puppet's simplifications are ours.

use crate::court::{Female, Fly, Leaf, LeafState, MalePose};
use crate::stage::{Hands, Make};
use std::f32::consts::{PI, TAU};

/// Clays (`light.wgsl`'s palette).
pub const VELVET: f32 = 1.0;
pub const SHIELD: f32 = 2.0;
pub const BROWN: f32 = 3.0;
pub const BARRED: f32 = 4.0;
pub const WHITE: f32 = 5.0;
pub const BLUE_EYE: f32 = 6.0;
pub const HORN: f32 = 7.0;
pub const YELLOW_EYE: f32 = 9.0;

/// A bird's frame in the world.
#[derive(Clone, Copy)]
pub struct Frame {
    pub pos: [f32; 3],
    pub fwd: [f32; 3],
    pub side: [f32; 3],
}

impl Frame {
    pub fn new(pos: [f32; 3], yaw: f32) -> Frame {
        let (s, c) = yaw.sin_cos();
        Frame {
            pos,
            fwd: [s, 0.0, c],
            side: [c, 0.0, -s],
        }
    }
    /// A point `f` forward, `u` up and `s` across (m).
    pub fn at(&self, f: f32, u: f32, s: f32) -> [f32; 3] {
        [
            self.pos[0] + self.fwd[0] * f + self.side[0] * s,
            self.pos[1] + u,
            self.pos[2] + self.fwd[2] * f + self.side[2] * s,
        ]
    }
    /// A point from a local one (f, u, s).
    pub fn p(&self, l: [f32; 3]) -> [f32; 3] {
        self.at(l[0], l[1], l[2])
    }
}

fn add(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

/// The male: velvet black, the shield on his breast, six wires from his head, the skirt of flank plumes.
pub fn male(h: &mut Hands, p: &MalePose, seed: f32) {
    let fr = Frame::new(p.pos, p.yaw);
    let black = Make::clay(VELVET, seed);
    let hh = 0.085 - 0.035 * p.crouch;
    let a = 1.05 - p.lean;
    let (ca, sa) = (a.cos(), a.sin());
    let hip = [0.0, hh, 0.0];
    let chest = [0.05 * ca, hh + 0.05 * sa, 0.0];
    let tail = [-0.05 * ca, hh - 0.05 * sa, 0.0];
    // legs and feet
    for s in [-1.0f32, 1.0] {
        let foot = fr.at(0.012, 0.0, s * 0.016);
        h.roll(
            fr.at(0.0, hh - 0.01, s * 0.013),
            foot,
            0.006,
            0.005,
            Make::clay(HORN, seed + 1.0),
        );
        h.roll(
            foot,
            fr.at(0.034, 0.002, s * 0.02),
            0.004,
            0.003,
            Make::clay(HORN, seed + 2.0),
        );
    }
    // the body and the short tail
    h.roll(fr.p(tail), fr.p(chest), 0.036, 0.04, black.scored());
    h.roll(
        fr.p(tail),
        fr.p([tail[0] - 0.05 * ca, tail[1] - 0.04, 0.0]),
        0.017,
        0.01,
        black.scored().seed(seed + 3.0),
    );
    skirt(h, &fr, p, hip, seed);
    // the wings, folded under the skirt, flicked out
    for s in [-1.0f32, 1.0] {
        let sh = [chest[0] - 0.01, chest[1] - 0.005, s * 0.03];
        let out = 0.02 + 0.09 * p.flick;
        h.roll(
            fr.p(sh),
            fr.p([
                sh[0] - 0.07 + 0.03 * p.flick,
                sh[1] + 0.02 * p.flick,
                s * out,
            ]),
            0.02,
            0.012,
            black.scored().flat(0.3, 0.45).seed(seed + 4.0 + s),
        );
    }
    // the head on its neck: down for a peck or a bow
    let ha = a + 0.35 - 1.3 * p.peck - 0.55 * p.crest;
    let head = [
        chest[0] + 0.058 * ha.cos(),
        chest[1] + 0.058 * ha.sin(),
        0.0,
    ];
    h.roll(fr.p(chest), fr.p(head), 0.03, 0.024, black.seed(seed + 6.0));
    let wag = p.waggle;
    // the head turns with the waggle: its own little frame
    let hf = Frame::new(fr.p(head), p.yaw + wag);
    h.ball(hf.at(0.0, 0.0, 0.0), 0.026, black.seed(seed + 7.0));
    // the bill, the white stripe over its base, the nasal tuft and the eyes
    let down = 0.2 + 0.9 * p.peck + 0.5 * p.crest + 0.4 * p.lean.max(0.0);
    let (cd, sd) = (down.cos(), down.sin());
    let b0 = hf.at(0.02 * cd, -0.02 * sd + 0.002, 0.0);
    let b1 = hf.at(0.052 * cd, -0.052 * sd, 0.0);
    h.roll(b0, b1, 0.008, 0.0025, Make::clay(HORN, seed + 8.0));
    h.roll(
        hf.at(0.019 * cd, 0.011 - 0.019 * sd, -0.01),
        hf.at(0.019 * cd, 0.011 - 0.019 * sd, 0.01),
        0.0035,
        0.0035,
        Make::clay(WHITE, seed + 9.0),
    );
    let tuft = 0.012 + 0.022 * p.crest;
    h.roll(
        hf.at(0.012, 0.016, 0.0),
        hf.at(0.014 + tuft, 0.02 - 0.01 * p.crest, 0.0),
        0.007,
        0.004,
        black.scored().seed(seed + 10.0),
    );
    for s in [-1.0f32, 1.0] {
        h.ball(
            hf.at(0.011, 0.006, s * 0.019),
            0.0058,
            Make::clay(BLUE_EYE, seed + 11.0),
        );
    }
    wires(h, &hf, p, seed);
    shield(h, &fr, p, chest, seed);
    if p.carry {
        h.roll(
            b1,
            add(b1, fr.side, 0.05),
            0.012,
            0.006,
            Make::clay(22.0, seed + 30.0).flat(0.2, 0.3),
        );
    }
}

/// The skirt: the flank plumes, folded along his sides, raised into a ring all round him in display.
fn skirt(h: &mut Hands, fr: &Frame, p: &MalePose, hip: [f32; 3], seed: f32) {
    let n = 22;
    let k = p.skirt;
    let base_u = hip[1] + 0.004;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        // folded: all behind him along the flanks; raised: all round
        let around = PI + (u - 0.5) * (1.2 + (TAU - 1.2) * k);
        let (s, c) = around.sin_cos();
        let reach = 0.035 + 0.115 * k;
        let lift = -0.015 + 0.03 * k + 0.012 * (u * 9.0).sin() * k;
        let tip = fr.at(c * reach, base_u + lift, s * reach * (0.55 + 0.45 * k));
        let root = fr.at(c * 0.02, base_u + 0.012, s * 0.02);
        h.roll(
            root,
            tip,
            0.022,
            0.02 + 0.01 * k,
            Make::clay(VELVET, seed + 40.0 + i as f32)
                .flat(0.28, 0.45)
                .scored(),
        );
    }
}

/// The six wires, three behind each eye, each tipped with a spatule.
fn wires(h: &mut Hands, hf: &Frame, p: &MalePose, seed: f32) {
    let up_tilt = -0.7 + 1.25 * p.wires;
    for s in [-1.0f32, 1.0] {
        for k in 0..3 {
            let spread = s * (0.25 + 0.3 * k as f32) * (0.4 + 0.6 * p.wires);
            let (se, ce) = up_tilt.sin_cos();
            let (ss, cs) = spread.sin_cos();
            let len = 0.11 - 0.008 * k as f32;
            let base = hf.at(-0.006, 0.016, s * 0.014);
            let dir = [se * cs * len, ce * len, ss * len];
            let tip = hf.at(-0.006 + dir[0], 0.016 + dir[1], s * 0.014 + dir[2]);
            h.roll(base, tip, 0.0013, 0.0011, Make::clay(HORN, seed + 50.0));
            h.ball(
                tip,
                0.0075,
                Make::clay(VELVET, seed + 51.0 + k as f32).flat(0.25, 0.4),
            );
        }
    }
}

/// The breast shield: a pressed piece of foil on the clay, facing where he faces (`light.wgsl` gives it
/// the three mirrors of its barbules).
fn shield(h: &mut Hands, fr: &Frame, p: &MalePose, chest: [f32; 3], seed: f32) {
    let c = fr.p([chest[0] + 0.032, chest[1] - 0.004 - 0.01 * p.lean, 0.0]);
    // which way it faces, off the lens: turned with him, tipped with his lean
    let toward = fr.fwd[2].max(0.2);
    let bias = [fr.fwd[0] / toward * 0.7, 0.35 * p.lean];
    // a broad band across the breast, under the throat
    h.roll(
        add(c, fr.side, -0.022),
        add(c, fr.side, 0.022),
        0.024,
        0.024,
        Make::clay(SHIELD, seed + 60.0).flat(0.22, 0.35).bias(bias),
    );
}

/// A female: brown above, barred below, a dark head, perched or flying.
pub fn female(h: &mut Hands, f: &Female, now: f32) {
    let at = f.at();
    let flying = f.fly != Fly::Sit;
    let yaw = if flying {
        let dir = f.far[0] - at[0];
        dir.signum() * 1.2 * if f.fly == Fly::In { -1.0 } else { 1.0 }
    } else {
        0.35 * f.look
    };
    let fr = Frame::new(at, yaw);
    let seed = 3000.0 + (f.seed % 97) as f32 * 31.0 + (f.touch % 997) as f32;
    let brown = Make::clay(BROWN, seed);
    let hip = [0.0, 0.028, 0.0];
    let a: f32 = if flying { 0.3 } else { 1.2 };
    let (ca, sa) = (a.cos(), a.sin());
    let chest = [hip[0] + 0.045 * ca, hip[1] + 0.045 * sa, 0.0];
    let tail = [hip[0] - 0.035 * ca, hip[1] - 0.035 * sa, 0.0];
    if !flying {
        for s in [-1.0f32, 1.0] {
            h.roll(
                fr.at(0.0, hip[1], s * 0.01),
                fr.at(0.008, 0.0, s * 0.012),
                0.005,
                0.004,
                Make::clay(HORN, seed + 1.0),
            );
        }
    }
    // the long brown tail hanging below the perch
    h.roll(
        fr.p(tail),
        fr.p([tail[0] - 0.08 * ca, tail[1] - 0.08 * sa, 0.0]),
        0.014,
        0.01,
        brown.scored().seed(seed + 2.0),
    );
    h.roll(fr.p(tail), fr.p(chest), 0.03, 0.033, brown.scored());
    // the barred breast and belly, toward us
    h.roll(
        fr.p([tail[0] + 0.022, tail[1] + 0.012, 0.0]),
        fr.p([chest[0] + 0.02, chest[1] - 0.006, 0.0]),
        0.024,
        0.026,
        Make::clay(BARRED, seed + 3.0).flat(0.45, 0.9),
    );
    // wings: folded on her back, beating in flight
    for s in [-1.0f32, 1.0] {
        let beat = if flying {
            (now * TAU * 7.0 + f.seed as f32).sin()
        } else {
            -1.0
        };
        let spread = f.wings.max(0.0) * (0.5 + 0.5 * beat);
        let sh = [chest[0] - 0.012, chest[1] + 0.004, s * 0.022];
        let tip = [
            sh[0] - 0.07 * (1.0 - spread) - 0.01,
            sh[1] + 0.05 * spread - 0.02 * (1.0 - spread),
            s * (0.018 + 0.11 * spread),
        ];
        h.roll(
            fr.p(sh),
            fr.p(tip),
            0.02,
            0.011,
            brown.scored().flat(0.3, 0.45).seed(seed + 4.0 + s),
        );
    }
    let look = if flying { 0.0 } else { f.look * 0.9 };
    let head = [chest[0] + 0.012, chest[1] + 0.03, 0.0];
    let hf = Frame::new(fr.p(head), yaw + look);
    h.ball(hf.at(0.0, 0.0, 0.0), 0.025, Make::clay(VELVET, seed + 5.0));
    // she looks down at the court
    let down: f32 = if flying { 0.1 } else { 0.55 };
    let (cd, sd) = (down.cos(), down.sin());
    h.roll(
        hf.at(0.016 * cd, -0.016 * sd, 0.0),
        hf.at(0.045 * cd, -0.045 * sd, 0.0),
        0.0065,
        0.002,
        Make::clay(HORN, seed + 6.0),
    );
    for s in [-1.0f32, 1.0] {
        h.ball(
            hf.at(0.009, 0.004, s * 0.016),
            0.005,
            Make::clay(YELLOW_EYE, seed + 7.0),
        );
    }
}

/// A leaf: lying flat, falling and turning, or in his bill.
pub fn leaf(h: &mut Hands, l: &Leaf) {
    let m = Make::clay(
        l.mat,
        5000.0 + (l.seed % 211) as f32 * 7.0 + (l.touch % 997) as f32,
    )
    .flat(0.2, 0.3)
    .scored();
    match l.state {
        LeafState::Lying => h.lying(l.p, 0.075, 0.022, l.turn, m),
        LeafState::Carried => {}
        LeafState::Falling | LeafState::Thrown => {
            let (s, c) = l.turn.sin_cos();
            let tilt = (l.turn * 1.7).sin() * 0.03;
            let a = [l.p[0] - c * 0.035, l.p[1] - tilt, l.p[2] - s * 0.02];
            let b = [l.p[0] + c * 0.035, l.p[1] + tilt, l.p[2] + s * 0.02];
            h.roll(
                a,
                b,
                0.018 * (0.35 + 0.65 * s.abs()),
                0.01,
                m.flat(0.15, 0.15),
            );
        }
    }
}
