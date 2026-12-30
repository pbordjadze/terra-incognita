//! The muskox puppets. An adult: a form covered in brown fur fabric, a skirt of it hanging to the snow, a
//! paler saddle, a hump, a long head with a felt muzzle and glass-bead eyes, the horn boss across its brow
//! and the horns sweeping down and up to dark tips, pale felt stockings on wire legs with dark hooves. A
//! calf: tawny felt, big-headed and long-legged, with felt ears and bead eyes, no horns. Each hangs on its
//! strings (`puppet.rs`).

use crate::felt::{FELT, FUR, KNIT, SMOOTH};
use crate::puppet::{hand, rgba, Frame, Hang, Maker};

pub const COAT: [f32; 3] = [0.23, 0.155, 0.11];
const SADDLE: [f32; 3] = [0.4, 0.32, 0.25];
const STOCK: [f32; 3] = [0.82, 0.76, 0.64];
const BOSS: [f32; 3] = [0.84, 0.79, 0.7];
const MUZZLE: [f32; 3] = [0.4, 0.33, 0.27];
const DARK: [f32; 3] = [0.04, 0.035, 0.03];
const CALF: [f32; 3] = [0.6, 0.45, 0.3];
const CALF_DARK: [f32; 3] = [0.34, 0.24, 0.16];
const EYE: [f32; 3] = [0.06, 0.04, 0.03];

/// A player's collar: their wool, how much is knitted on (0 .. 1), and how far it has slipped off over the
/// ox's head to the snow when they went (0 .. 1).
#[derive(Clone, Copy, Debug)]
pub struct Collar {
    pub yarn: [f32; 3],
    pub knit: f32,
    pub off: f32,
}

/// How one adult ox looks this frame.
#[derive(Clone, Copy, Debug)]
pub struct OxPose {
    pub at: [f64; 2],
    pub body: f64,
    pub head: f64,
    pub graze: f64,
    pub hook: f64,
    /// Leaning into a charge, 0 .. 1.
    pub lean: f64,
    /// Its legs' cycle and how hard they move.
    pub gait: f64,
    pub stride: f64,
    pub collar: Option<Collar>,
    /// Its strings: the herd's linen, and a player's wool over them.
    pub hangs: [Option<Hang>; 2],
    pub seed: f32,
    /// The hand's clock (s).
    pub t: f64,
}

fn framed(
    at: [f64; 2],
    yaw: f64,
    pitch: f64,
    t: f64,
    seed: f64,
    gait: f64,
    stride: f64,
) -> (Frame, [f64; 2]) {
    let h = hand(t, seed, gait, stride);
    let (c, s) = (yaw.cos(), yaw.sin());
    let p = [
        at[0] + c * h.fwd - s * h.side,
        at[1] + s * h.fwd + c * h.side,
    ];
    (
        Frame::stand(p, h.lift, yaw, pitch + h.pitch, h.roll),
        h.over,
    )
}

pub fn ox(m: &mut Maker, p: &OxPose) {
    let (fr, over) = framed(
        p.at,
        p.body,
        0.12 * p.lean,
        p.t,
        p.seed as f64,
        p.gait,
        p.stride,
    );
    let s = p.seed;
    m.shadow(p.at, p.body, 1.15, 0.75, 1.3, 0.62);
    legs(m, &fr, p);
    let fur = |m: &mut Maker, c, ax, col: [f32; 3], k: f32, hair: f32, seed: f32| {
        m.blob(&fr, c, ax, FUR, rgba(col, k, 1.0), hair, seed, 0.0)
    };
    // the skirt, the barrel, the hump, the saddle, the neck
    fur(m, [-0.05, 0.0, 0.5], [1.0, 0.6, 0.44], COAT, 0.82, 0.34, s);
    fur(
        m,
        [-0.12, 0.0, 0.84],
        [0.95, 0.56, 0.4],
        COAT,
        1.0,
        0.26,
        s + 0.1,
    );
    fur(
        m,
        [0.45, 0.0, 1.0],
        [0.5, 0.5, 0.4],
        COAT,
        1.1,
        0.24,
        s + 0.2,
    );
    fur(
        m,
        [-0.3, 0.0, 1.13],
        [0.5, 0.36, 0.1],
        SADDLE,
        1.0,
        0.2,
        s + 0.3,
    );
    fur(
        m,
        [0.82, 0.0, 0.8],
        [0.32, 0.42, 0.36],
        COAT,
        0.95,
        0.24,
        s + 0.4,
    );
    if let Some(c) = p.collar {
        collar(m, &fr, &c, s);
    }
    head(m, &fr, p);
    let points = [[0.85, 0.0, 1.2], [0.15, 0.0, 1.42], [-0.65, 0.0, 1.22]];
    for h in p.hangs.iter().flatten() {
        m.strings(&fr, &points, h, over);
    }
}

/// The collar: a broad band of knitted wool round the neck, its two ends hanging; slipping off, it slides
/// down over the muzzle and lies on the snow.
fn collar(m: &mut Maker, fr: &Frame, c: &Collar, s: f32) {
    let w = 0.35 + 0.65 * c.knit.clamp(0.0, 1.0) as f64;
    let off = c.off.clamp(0.0, 1.0) as f64;
    let alpha = c.knit.clamp(0.0, 1.0) * (1.0 - ((off - 0.7) / 0.3).clamp(0.0, 1.0) as f32);
    let at = [0.8 + 0.9 * off, 0.0, 0.95 - 0.92 * off * off];
    let col = rgba(c.yarn, 1.0, alpha);
    m.blob_p(
        fr,
        at,
        [0.2 + 0.1 * off, 0.58 * w, 0.26 * w * (1.0 - 0.75 * off)],
        KNIT,
        col,
        [0.0, s, 0.0, 0.0],
        -0.03,
    );
    if off < 0.5 {
        // the ends, hanging at the chest
        for (i, side) in [-1.0, 1.0].iter().enumerate() {
            m.blob_p(
                fr,
                [1.0, 0.18 * side, 0.58 - 0.05 * i as f64],
                [0.07, 0.07, 0.2 * w],
                KNIT,
                col,
                [0.0, s + 1.0, 0.0, 0.0],
                -0.035,
            );
        }
    }
}

fn legs(m: &mut Maker, fr: &Frame, p: &OxPose) {
    for (i, (f, sd)) in [(0.55, 0.26), (0.55, -0.26), (-0.6, 0.27), (-0.6, -0.27)]
        .iter()
        .enumerate()
    {
        let ph = if i == 0 || i == 3 { 0.0 } else { 0.5 };
        let a = std::f64::consts::TAU * (p.gait + ph);
        let sw = a.sin() * p.stride;
        let up = a.cos().max(0.0) * p.stride * 0.07;
        let top = fr.at([*f, *sd, 0.36]);
        let foot = fr.at([f + sw * 0.25, *sd, up]);
        let foot = [foot[0], foot[1].max(0.0), foot[2]];
        m.rod(
            top,
            foot,
            0.078,
            0.068,
            rgba(STOCK, 1.0, 1.0),
            [0.3, p.seed, 0.0, 0.0],
            0.45,
        );
        let hoof = Frame::stand([foot[0], foot[2]], foot[1], p.body, 0.0, 0.0);
        m.blob(
            &hoof,
            [0.03, 0.0, 0.03],
            [0.09, 0.07, 0.045],
            SMOOTH,
            rgba(DARK, 1.6, 1.0),
            0.0,
            p.seed,
            0.43,
        );
    }
}

fn head(m: &mut Maker, fr: &Frame, p: &OxPose) {
    let yaw = crate::herd::turn(p.body, p.head).clamp(-0.9, 0.9);
    let nod = 0.95 * p.graze + 0.35 * p.lean - 0.45 * p.hook;
    let h = fr.head([0.86, 0.0, 0.88], yaw, nod);
    let s = p.seed;
    m.blob(
        &h,
        [0.33, 0.0, -0.12],
        [0.34, 0.21, 0.26],
        FUR,
        rgba(COAT, 0.95, 1.0),
        0.12,
        s + 0.5,
        0.0,
    );
    m.blob(
        &h,
        [0.6, 0.0, -0.24],
        [0.15, 0.14, 0.13],
        FELT,
        rgba(MUZZLE, 1.0, 1.0),
        0.0,
        s,
        0.0,
    );
    m.blob(
        &h,
        [0.72, 0.0, -0.26],
        [0.04, 0.09, 0.05],
        SMOOTH,
        rgba(DARK, 1.0, 1.0),
        0.0,
        s,
        -0.01,
    );
    for side in [-1.0, 1.0] {
        m.bead(&h, [0.42, 0.18 * side, -0.02], 0.038, EYE);
    }
    m.blob(
        &h,
        [0.3, 0.0, 0.16],
        [0.15, 0.27, 0.08],
        SMOOTH,
        rgba(BOSS, 1.0, 1.0),
        0.0,
        s,
        -0.01,
    );
    for side in [-1.0f64, 1.0] {
        let pts = [
            [0.3, 0.2, 0.15],
            [0.34, 0.33, 0.02],
            [0.4, 0.36, -0.15],
            [0.5, 0.38, -0.14],
            [0.58, 0.43, 0.02],
        ];
        let r = [0.085, 0.07, 0.055, 0.04, 0.02];
        for i in 0..4 {
            let a = h.at([pts[i][0], pts[i][1] * side, pts[i][2]]);
            let b = h.at([pts[i + 1][0], pts[i + 1][1] * side, pts[i + 1][2]]);
            let u = i as f32 / 4.0;
            m.rod(
                a,
                b,
                r[i],
                r[i + 1],
                rgba(BOSS, 1.0, 1.0),
                [0.0, s, 1.0, u * 0.6],
                -0.02,
            );
        }
    }
}

/// How one calf looks this frame.
#[derive(Clone, Copy, Debug)]
pub struct CalfPose {
    pub at: [f64; 2],
    pub body: f64,
    /// Where its head looks, and how far down it is (grazing, 0 .. 1).
    pub head: f64,
    pub graze: f64,
    pub gait: f64,
    pub stride: f64,
    /// A fright: a jump, head up, ears back (1 fading to 0).
    pub fright: f64,
    pub seed: f32,
    pub t: f64,
}

pub fn calf(m: &mut Maker, p: &CalfPose) {
    let jump = calf_jump(p.fright);
    let (fr, over) = framed(
        p.at,
        p.body,
        -0.25 * p.fright,
        p.t * 1.3,
        p.seed as f64,
        p.gait,
        p.stride,
    );
    let fr = Frame {
        o: [fr.o[0], fr.o[1] + jump, fr.o[2]],
        ..fr
    };
    let s = p.seed;
    m.shadow(p.at, p.body, 0.6, 0.35, 0.9, 0.55);
    for (i, (f, sd)) in [(0.3, 0.13), (0.3, -0.13), (-0.32, 0.13), (-0.32, -0.13)]
        .iter()
        .enumerate()
    {
        let ph = if i == 0 || i == 3 { 0.0 } else { 0.5 };
        let a = std::f64::consts::TAU * (p.gait + ph);
        let sw = a.sin() * p.stride;
        let up = a.cos().max(0.0) * p.stride * 0.08 + jump * 0.3;
        let top = fr.at([*f, *sd, 0.5]);
        let foot = fr.at([f + sw * 0.18, *sd, up - jump]);
        let foot = [foot[0], foot[1].max(0.0), foot[2]];
        m.rod(
            top,
            foot,
            0.05,
            0.04,
            rgba(CALF_DARK, 1.0, 1.0),
            [0.4, s, 0.0, 0.0],
            0.3,
        );
    }
    m.blob_p(
        &fr,
        [0.0, 0.0, 0.62],
        [0.5, 0.25, 0.24],
        FELT,
        rgba(CALF, 1.0, 1.0),
        [0.0, s, 0.0, 0.0],
        0.0,
    );
    m.blob(
        &fr,
        [0.05, 0.0, 0.8],
        [0.34, 0.17, 0.08],
        FUR,
        rgba(CALF_DARK, 1.2, 1.0),
        0.2,
        s + 0.3,
        -0.01,
    );
    calf_head(m, &fr, p);
    m.rod(
        fr.at([-0.48, 0.0, 0.7]),
        fr.at([-0.56, 0.0, 0.5]),
        0.03,
        0.02,
        rgba(CALF_DARK, 1.0, 1.0),
        [0.4, s, 0.0, 0.0],
        0.0,
    );
    m.strings(
        &fr,
        &[[0.45, 0.0, 0.95], [-0.25, 0.0, 0.88]],
        &Hang::HERD,
        over,
    );
}

/// A frightened calf's two jumps, as the hand above jerks it up twice (m above the snow): the fright runs
/// 1 down to 0 over 1.25 s, the jumps in its first 0.8 s, the first high enough to clear the herd's backs.
pub fn calf_jump(fright: f64) -> f64 {
    if fright <= 0.0 {
        return 0.0;
    }
    let e = (1.0 - fright.min(1.0)) / 0.8;
    let hop = |from: f64, len: f64, h: f64| {
        let u = (e - from) / len;
        if (0.0..1.0).contains(&u) {
            (u * std::f64::consts::PI).sin() * h
        } else {
            0.0
        }
    };
    hop(0.0, 0.4, 1.0) + hop(0.46, 0.32, 0.6)
}

/// A calf's head: felt, a darker muzzle, bead eyes, felt ears laid back when it is frightened.
fn calf_head(m: &mut Maker, fr: &Frame, p: &CalfPose) {
    let s = p.seed;
    let yaw = crate::herd::turn(p.body, p.head).clamp(-1.0, 1.0);
    let nod = 0.9 * p.graze - 0.5 * p.fright;
    let h = fr.head([0.42, 0.0, 0.78], yaw, nod);
    m.blob(
        &h,
        [0.16, 0.0, 0.0],
        [0.22, 0.15, 0.16],
        FELT,
        rgba(CALF, 1.05, 1.0),
        0.0,
        s + 0.5,
        -0.02,
    );
    m.blob(
        &h,
        [0.34, 0.0, -0.06],
        [0.09, 0.1, 0.09],
        FELT,
        rgba(CALF_DARK, 1.0, 1.0),
        0.0,
        s,
        -0.03,
    );
    let back = 0.6 * p.fright;
    for side in [-1.0, 1.0] {
        m.bead(&h, [0.2, 0.13 * side, 0.05], 0.03, EYE);
        // the ears: flat felt, out to the sides, laid back when it is frightened
        m.blob(
            &h,
            [0.04 - 0.05 * back, 0.2 * side, 0.08 + 0.04 * back],
            [0.08, 0.06, 0.025],
            FELT,
            rgba(CALF_DARK, 1.1, 1.0),
            0.0,
            s,
            -0.025,
        );
    }
}
