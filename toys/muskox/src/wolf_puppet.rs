//! The wolf puppets: pale grey felt sewn over a long form, the seam stitched along the flank, a darker
//! saddle, a ruff of fur fabric at the neck, a narrow felt head with pointed ears, amber bead eyes and a
//! black bead nose, a brush of a tail on a wire. The legs are two stiff wires each, pinned at the hip and
//! the knee so they swing and step; the hand above makes the body bob at every footfall. Balked, a wolf
//! flinches back, head turned away, its tail tucked under.

use crate::felt::{FELT, FUR, SMOOTH};
use crate::puppet::{hand, rgba, Frame, Hang, Maker};

const PELT: [f32; 3] = [0.72, 0.69, 0.64];
const BACK: [f32; 3] = [0.44, 0.41, 0.38];
const RUFF: [f32; 3] = [0.82, 0.79, 0.72];
const AMBER: [f32; 3] = [0.85, 0.56, 0.12];
const NOSE: [f32; 3] = [0.03, 0.03, 0.03];
const BRASS: [f32; 3] = [0.7, 0.55, 0.28];

/// How one wolf looks this frame.
#[derive(Clone, Copy, Debug)]
pub struct WolfPose {
    pub at: [f64; 2],
    pub head: f64,
    pub speed: f64,
    pub gait: f64,
    /// Head low and still (staring, running in).
    pub stalk: f64,
    pub tumble: f64,
    /// Balked at the horns: how far through its start back (0 .. 1, 0 when not flinching), and the tail
    /// tucked under (0 .. 1).
    pub flinch: f64,
    pub tuck: f64,
    pub seed: f32,
    pub t: f64,
}

pub fn wolf(m: &mut Maker, p: &WolfPose) {
    let tum = (p.tumble * std::f64::consts::PI).sin();
    let stride = if p.speed > 0.15 {
        crate::wolves::stride(p.speed)
    } else {
        0.0
    };
    let h = hand(p.t, p.seed as f64, p.gait, stride * 2.0);
    let pi = std::f64::consts::PI;
    // the hand jerks the strings up and back: the wolf leaps off its feet, rearing, then lands crouched,
    // head turned from the horns, ears flat, and stays low a moment before it turns away
    let f = p.flinch.clamp(0.0, 1.0);
    let leap = if f > 0.0 { (f / 0.32).min(1.0) } else { 0.0 };
    let air = (leap * pi).sin() * (f < 0.32) as i32 as f64;
    let rear = (leap * pi).sin() * (1.0 - f).powi(2);
    let fl = if f > 0.0 { (1.0 - f).sqrt() } else { 0.0 };
    let (c, s) = (p.head.cos(), p.head.sin());
    let back = h.fwd * 0.5 - 0.25 * fl;
    let at = [
        p.at[0] + c * back - s * h.side,
        p.at[1] + s * back + c * h.side,
    ];
    // the bob: up at each footfall, as the hand lifts it
    let bob = 0.05 * stride * (std::f64::consts::TAU * p.gait * 2.0).cos().abs();
    let fr = Frame::stand(
        at,
        tum * 0.25 + h.lift * 0.6 + bob + 0.55 * air - 0.12 * fl * (1.0 - air),
        p.head,
        -0.05 * p.stalk - 0.55 * rear - 0.15 * fl * (1.0 - rear) + 0.5 * h.pitch,
        tum * 1.7 + h.roll * 0.7,
    );
    let sd = p.seed;
    m.shadow(p.at, p.head, 0.7, 0.3, 0.8, 0.55);
    legs(m, &fr, p, stride);
    m.blob_p(
        &fr,
        [0.0, 0.0, 0.63],
        [0.52, 0.2, 0.19],
        FELT,
        rgba(PELT, 1.0, 1.0),
        [0.0, sd, 1.0, 0.0],
        0.0,
    );
    m.blob(
        &fr,
        [-0.06, 0.0, 0.77],
        [0.44, 0.13, 0.07],
        FELT,
        rgba(BACK, 1.0, 1.0),
        0.0,
        sd + 0.1,
        -0.005,
    );
    m.blob(
        &fr,
        [0.38, 0.0, 0.62],
        [0.22, 0.2, 0.25],
        FUR,
        rgba(RUFF, 1.0, 1.0),
        0.3,
        sd + 0.2,
        -0.01,
    );
    tail(m, &fr, p);
    head(m, &fr, p, fl);
    // the jerk shows in the strings: their tops snatched back over the wolf as it leaps
    let over = [h.over[0] - 2.5 * air * c, h.over[1] - 2.5 * air * s];
    m.strings(
        &fr,
        &[[0.5, 0.0, 0.85], [0.1, 0.0, 0.82], [-0.35, 0.0, 0.8]],
        &Hang::HERD,
        over,
    );
}

fn tail(m: &mut Maker, fr: &Frame, p: &WolfPose) {
    let up = 0.6 - 0.35 * p.stalk + 0.15 * (p.speed / 7.0).min(1.0);
    let t = p.tuck.clamp(0.0, 1.0);
    let lift = 1.0 - up;
    let pts = [
        [-0.48, 0.0, 0.66],
        [-0.72 + 0.2 * t, 0.0, 0.62 - 0.25 * lift - 0.22 * t],
        [-0.9 + 0.5 * t, 0.0, 0.55 - 0.4 * lift - 0.3 * t],
    ];
    for i in 0..2 {
        let (ra, rb) = [(0.065, 0.085), (0.085, 0.045)][i];
        m.rod(
            fr.at(pts[i]),
            fr.at(pts[i + 1]),
            ra,
            rb,
            rgba(PELT, 0.95, 1.0),
            [0.6, p.seed, 0.0, 0.0],
            if t > 0.5 { 0.1 } else { 0.0 },
        );
    }
}

fn head(m: &mut Maker, fr: &Frame, p: &WolfPose, fl: f64) {
    let s = p.seed;
    let away = if s as i32 % 2 == 0 { 1.1 } else { -1.1 };
    let h = fr.head([0.62, 0.0, 0.8], away * fl, 0.5 * p.stalk - 0.5 * fl);
    let felt = |m: &mut Maker, c, ax, col: [f32; 3], k: f32| {
        m.blob(&h, c, ax, FELT, rgba(col, k, 1.0), 0.0, s + 0.4, -0.01)
    };
    felt(m, [0.1, 0.0, 0.0], [0.15, 0.11, 0.12], PELT, 1.02);
    felt(m, [0.3, 0.0, -0.05], [0.17, 0.055, 0.055], PELT, 0.95);
    m.blob(
        &h,
        [0.47, 0.0, -0.04],
        [0.03, 0.035, 0.028],
        SMOOTH,
        rgba(NOSE, 1.0, 1.0),
        0.0,
        s,
        -0.02,
    );
    // ears flat back when it flinches
    let back = fl;
    for side in [-1.0, 1.0] {
        felt(
            m,
            [0.02 - 0.06 * back, 0.075 * side, 0.15 - 0.06 * back],
            [0.03, 0.03, 0.09 - 0.03 * back],
            BACK,
            1.0,
        );
        m.bead(&h, [0.17, 0.068 * side, 0.03], 0.024, AMBER);
    }
}

fn legs(m: &mut Maker, fr: &Frame, p: &WolfPose, stride: f64) {
    let lift = (0.05 + p.speed * 0.02).min(0.17) * (stride > 0.0) as i32 as f64;
    let legs = [
        (0.32, 0.1, 0.0),
        (0.32, -0.1, 0.5),
        (-0.32, 0.1, 0.5),
        (-0.32, -0.1, 0.0),
    ];
    for (f, sd, ph) in legs {
        let a = std::f64::consts::TAU * (p.gait + ph);
        let sw = a.sin() * stride;
        let up = a.cos().max(0.0) * lift;
        let hip = fr.at([f, sd, 0.52]);
        // the knee bends forward on the forelegs, back on the hind, more as the foot lifts
        let bend = if f > 0.0 {
            0.03 + up * 0.8
        } else {
            -0.06 - up * 0.8
        };
        let knee = fr.at([f + sw * 0.5 + bend, sd, 0.27 + up * 0.6]);
        // in the leap the legs hang off their pins, the forelegs braced out ahead
        let fl = if p.flinch > 0.0 {
            (1.0 - p.flinch.min(1.0)).sqrt()
        } else {
            0.0
        };
        let fling = 0.2 * fl * f.signum();
        let foot = fr.at([f + sw + fling, sd, up]);
        let foot = [foot[0], foot[1].max(0.0), foot[2]];
        let col = rgba(PELT, 0.9, 1.0);
        m.rod(hip, knee, 0.055, 0.042, col, [0.5, p.seed, 0.0, 0.0], 0.2);
        m.rod(knee, foot, 0.04, 0.032, col, [0.5, p.seed, 0.0, 0.0], 0.2);
        // the pins at the joints
        for (j, at) in [hip, knee].iter().enumerate() {
            let pin = Frame::stand([at[0], at[2]], at[1], p.head, 0.0, 0.0);
            m.blob(
                &pin,
                [0.0, 0.0, 0.0],
                [0.022, 0.03, 0.022],
                SMOOTH,
                rgba(BRASS, 1.0, 1.0),
                0.0,
                p.seed,
                0.18 - 0.01 * j as f64,
            );
        }
    }
}
