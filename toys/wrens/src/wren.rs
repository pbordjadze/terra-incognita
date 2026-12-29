//! A plain-tailed wren cut from the paper in the song's own forms, as Eggeling built every figure of the
//! film from a few: the body a lens of two true arcs, the head a circle, the beak two blades, the cocked
//! tail a wedge that fans into a comb as it sings, one wedge down to the perch. Laid in one flat colour
//! they read as a single cut-out with no seam.
//!
//! Each part is cut as its phrases are: hers solid, as her sails are; his striped, black slits across the
//! lens like the strings of his harps, so a wren and the shapes it sings are plainly one. A wren a person
//! sings (yours or a friend's) is cut clean through, white; a wild wren is under tissue, under half the
//! light, brightening as it sings. Singing, it rises on its foot, throws its head back, opens its beak, the
//! breast swells and the tail fans, and arcs of light go out from the beak toward the song. A person laid
//! in flares once as they come.

use crate::cut::Pieces;
use crate::sheet::Perch;

/// How a wren is posed now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// 0 quiet .. 1 singing (beak open, head up, tail fanned)
    pub sing: f64,
    /// seconds since its part's last phrase began (for the arcs from its beak), and that phrase's length
    pub since: f64,
    pub dur: f64,
    /// which part: 0 hers (solid), 1 his (striped)
    pub part: usize,
    /// cut clean through (a person's) rather than under tissue (a wild bird's)
    pub person: bool,
    /// how far in from off the sheet it has come (0 off .. 1 on its perch)
    pub here: f64,
}

const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The body's lens: its two tips (back, breast) and how far each arc bulges (belly, back).
const BACK: [f64; 2] = [-0.5, -0.5];
const BREAST: [f64; 2] = [0.42, -0.88];

/// How the pose moves the wren's frame: risen on its foot, the head turned back about the neck.
struct Frame {
    lift: f64,
    tilt: f64,
    neck: [f64; 2],
}

impl Frame {
    fn of(pose: &Pose) -> Frame {
        let s = pose.sing;
        let lift = 0.2 * s;
        Frame {
            lift,
            tilt: -0.5 * s,
            neck: [0.34, -0.9 - lift],
        }
    }
    fn up(&self, p: [f64; 2]) -> [f64; 2] {
        [p[0], p[1] - self.lift]
    }
    fn head(&self, p: [f64; 2]) -> [f64; 2] {
        let (c, sn) = (self.tilt.cos(), self.tilt.sin());
        let d = [p[0] - self.neck[0], p[1] - self.lift - self.neck[1]];
        [
            self.neck[0] + d[0] * c - d[1] * sn,
            self.neck[1] + d[0] * sn + d[1] * c,
        ]
    }
}

/// A lens between `a` and `b`: two circular arcs, bulging `h1` to the chord's left (y down: below a chord
/// that rises to the right) and `h2` to its right. Convex, in order round it.
fn lens(a: [f64; 2], b: [f64; 2], h1: f64, h2: f64, n: usize) -> Vec<[f64; 2]> {
    let v = [b[0] - a[0], b[1] - a[1]];
    let c = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
    let d = [v[0] / c, v[1] / c];
    let nl = [-d[1], d[0]];
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let mut out = Vec::with_capacity(2 * n);
    for (h, side, from, to) in [(h1, 1.0, 0usize, n), (h2, -1.0, 0, n)] {
        let h = h.clamp(1e-3, c * 0.5);
        let r = (c * c * 0.25 + h * h) / (2.0 * h);
        let th = (c * 0.5 / r).clamp(-1.0, 1.0).asin();
        let nn = [nl[0] * side, nl[1] * side];
        let o = [mid[0] - nn[0] * (r - h), mid[1] - nn[1] * (r - h)];
        for i in from..to {
            // the first arc a to b, the second b back to a
            let f = i as f64 / n as f64;
            let phi = if side > 0.0 {
                -th + 2.0 * th * f
            } else {
                th - 2.0 * th * f
            };
            out.push([
                o[0] + r * (phi.sin() * d[0] + phi.cos() * nn[0]),
                o[1] + r * (phi.sin() * d[1] + phi.cos() * nn[1]),
            ]);
        }
    }
    out
}

/// The body's lens as posed: the breast swelling as it sings.
fn body(f: &Frame, s: f64) -> Vec<[f64; 2]> {
    lens(
        f.up(BACK),
        f.up(BREAST),
        0.33 + 0.05 * s,
        0.17 + 0.05 * s,
        12,
    )
}

/// The wren's convex pieces in its own frame (x toward its face, y down, foot at 0, size 1).
fn pieces(pose: &Pose, out: &mut Vec<Vec<[f64; 2]>>) {
    let s = pose.sing;
    let f = Frame::of(pose);
    out.push(body(&f, s));
    // the head, a circle, the neck's wedge filling between it and the breast
    out.push(
        [[0.16, -0.92], [0.36, -1.14], [0.62, -0.88], [0.4, -0.72]]
            .iter()
            .map(|p| f.head(*p))
            .collect(),
    );
    out.push(circle(f.head([0.48, -1.0]), 0.21, 16));
    // the beak's two blades, parting as it sings
    let gape = 0.03 + 0.24 * s;
    for blade in [
        [[0.62, -1.08], [1.14, -1.05 - gape], [0.66, -0.98]],
        [[0.66, -0.98], [1.08, -0.95 + gape], [0.62, -0.92]],
    ] {
        out.push(blade.iter().map(|p| f.head(*p)).collect());
    }
    // the tail: a wedge cocked up and back, fanning into a comb of three as it sings
    let root = f.up([-0.4, -0.6]);
    let ang = -2.02 - 0.18 * s;
    let len = 0.66 + 0.08 * s;
    for k in [-1.0, 0.0, 1.0] {
        let a: f64 = ang + k * 0.3 * s;
        let tip = [root[0] + a.cos() * len, root[1] + a.sin() * len];
        let side = [-a.sin() * 0.075, a.cos() * 0.075];
        let at = [root[0] + side[0] * 0.4, root[1] + side[1] * 0.4];
        let bt = [root[0] - side[0] * 0.4, root[1] - side[1] * 0.4];
        out.push(vec![
            at,
            [tip[0] + side[0], tip[1] + side[1]],
            [tip[0] - side[0], tip[1] - side[1]],
            bt,
        ]);
    }
    // one wedge down to the perch, standing as it rises
    out.push(vec![f.up([-0.14, -0.42]), f.up([0.16, -0.44]), [0.02, 0.0]]);
}

/// The slits left in black: the eye; hers a wing's thin lens; his the comb across his body.
fn marks(pose: &Pose, out: &mut Vec<Vec<[f64; 2]>>) {
    let s = pose.sing;
    let f = Frame::of(pose);
    out.push(circle(f.head([0.55, -1.05]), 0.048, 10));
    if pose.part == 0 {
        out.push(lens(
            f.up([0.22, -0.82]),
            f.up([-0.4, -0.6]),
            0.035,
            0.035,
            6,
        ));
        return;
    }
    // strings across the lens, as his harps' strings stand on the diagonal
    let (a, b) = (f.up(BACK), f.up(BREAST));
    let v = [b[0] - a[0], b[1] - a[1]];
    let c = (v[0] * v[0] + v[1] * v[1]).sqrt();
    let n = [-v[1] / c, v[0] / c];
    let (h1, h2) = (0.33 + 0.05 * s, 0.17 + 0.05 * s);
    for t in [0.24, 0.38, 0.52, 0.66, 0.8] {
        let bow = 1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0);
        let p = [a[0] + v[0] * t, a[1] + v[1] * t];
        let lo = [p[0] + n[0] * h1 * bow * 0.86, p[1] + n[1] * h1 * bow * 0.86];
        let hi = [p[0] - n[0] * h2 * bow * 0.86, p[1] - n[1] * h2 * bow * 0.86];
        out.push(strip(lo, hi, 0.034));
    }
}

fn circle(c: [f64; 2], r: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            [c[0] + a.cos() * r, c[1] + a.sin() * r]
        })
        .collect()
}

fn strip(a: [f64; 2], b: [f64; 2], w: f64) -> Vec<[f64; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let n = [-d[1] / l * w * 0.5, d[0] / l * w * 0.5];
    vec![
        [a[0] + n[0], a[1] + n[1]],
        [b[0] + n[0], b[1] + n[1]],
        [b[0] - n[0], b[1] - n[1]],
        [a[0] - n[0], a[1] - n[1]],
    ]
}

/// A convex piece grown outward by `d` (its own units), from its centre.
fn grown(rim: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = rim.len().max(1) as f64;
    let c = rim
        .iter()
        .fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
    rim.iter()
        .map(|p| {
            let v = [p[0] - c[0], p[1] - c[1]];
            let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
            [p[0] + v[0] / l * d, p[1] + v[1] / l * d]
        })
        .collect()
}

/// Where the wren's beak is on the sheet (px), for the song's arcs.
pub fn beak(q: &Perch, pose: &Pose) -> [f64; 2] {
    let (o, f, s) = place(q, pose);
    let t = Frame::of(pose).head([1.1, -1.0]);
    [o[0] + f * t[0] * s, o[1] + t[1] * s]
}

fn place(q: &Perch, pose: &Pose) -> ([f64; 2], f64, f64) {
    let s = q.s;
    let f = q.face;
    // laid in from the sheet's edge it faces away from
    let off = -(1.0 - pose.here).powi(2) * 0.6 * f * s * 12.0;
    ([q.at[0] + off, q.at[1] - (1.0 - pose.here) * s * 2.0], f, s)
}

/// Lays the wren on the sheet. `work` is the caller's room for its pieces, reused each frame.
pub fn wren(out: &mut Pieces, work: &mut Vec<Vec<[f64; 2]>>, q: &Perch, pose: &Pose) {
    if pose.here <= 0.0 {
        return;
    }
    let (o, f, s) = place(q, pose);
    let to = |p: &[f64; 2]| [o[0] + f * p[0] * s, o[1] + p[1] * s];
    work.clear();
    pieces(pose, work);
    let body = work.len();
    marks(pose, work);
    let px = |v: &Vec<[f64; 2]>| v.iter().map(to).collect::<Vec<_>>();
    let lum = if pose.person {
        1.0
    } else {
        0.4 + 0.32 * pose.sing
    } as f32;
    for piece in &work[..body] {
        out.over(&px(piece), [lum, 0.0, 0.0, 1.0]);
    }
    for piece in &work[body..] {
        out.over(&px(piece), BLACK);
    }
    // a person laid in flares once, halfway in: light through the cut, spilling past its edge
    let flare = if pose.person {
        (4.0 * pose.here * (1.0 - pose.here)).powi(2)
    } else {
        0.0
    };
    if flare > 0.02 {
        for piece in &work[..body] {
            out.light(&px(&grown(piece, 0.07)), 0.5 * flare);
        }
    }
    rings(out, q, pose);
}

/// Rings of light from the beak while it sings, opening toward the diagonal and fading.
fn rings(out: &mut Pieces, q: &Perch, pose: &Pose) {
    if !(0.0..0.7).contains(&pose.since) || pose.here < 0.9 {
        return;
    }
    let b = beak(q, pose);
    let f = q.face;
    // toward the diagonal: down and forward for hers (on its high side), up and forward for his
    let aim: f64 = if f > 0.0 {
        0.55
    } else {
        std::f64::consts::PI + 0.55
    };
    for k in 0..3 {
        let t = pose.since - k as f64 * 0.07;
        if !(0.0..0.55).contains(&t) || t > pose.dur + 0.4 {
            continue;
        }
        let r = q.s * (0.25 + 1.6 * t);
        let w = q.s * 0.035;
        let fade = (1.0 - t / 0.55).powi(2);
        let n = 9;
        let inner: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = aim - 0.55 + 1.1 * i as f64 / (n - 1) as f64;
                [b[0] + a.cos() * r, b[1] + a.sin() * r]
            })
            .collect();
        let outer: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = aim - 0.55 + 1.1 * i as f64 / (n - 1) as f64;
                [b[0] + a.cos() * (r + w), b[1] + a.sin() * (r + w)]
            })
            .collect();
        out.light_band(&inner, &outer, 0.85 * fade);
    }
}
