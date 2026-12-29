//! The four Friendly Floatees as particle systems whose generation shape is the toy's own side view, as Reeves
//! gave each system a shape to be born on (a sphere, a circle, a rectangle; Reeves 1983, section 2.2): a duck,
//! a turtle, a frog and a beaver, each a closed outline traced in light by particles running round it, with a
//! bright point for its eye. Drawn upright to the screen, rocking on its bob, a waterline under it.

use crate::look::{Part, View};

type Outline = &'static [[f32; 2]];

/// The duck, facing right, its waterline at 0: tail, back, head, bill, breast, belly.
const DUCK: Outline = &[
    [-1.0, 0.62],
    [-0.85, 0.45],
    [-0.55, 0.42],
    [-0.2, 0.45],
    [0.05, 0.6],
    [0.0, 0.85],
    [0.2, 1.05],
    [0.45, 1.05],
    [0.62, 0.9],
    [0.95, 0.78],
    [1.0, 0.7],
    [0.7, 0.65],
    [0.55, 0.55],
    [0.75, 0.35],
    [0.7, 0.1],
    [0.4, -0.05],
    [-0.3, -0.05],
    [-0.75, 0.1],
    [-0.95, 0.35],
];
/// The turtle: its domed shell, neck and head, a leg fore and aft.
const TURTLE: Outline = &[
    [-0.85, 0.1],
    [-0.7, 0.45],
    [-0.4, 0.68],
    [0.0, 0.75],
    [0.4, 0.66],
    [0.65, 0.4],
    [0.75, 0.18],
    [0.85, 0.32],
    [1.0, 0.4],
    [1.06, 0.26],
    [0.95, 0.12],
    [0.8, 0.05],
    [0.55, 0.0],
    [0.5, -0.15],
    [0.33, -0.15],
    [0.28, 0.0],
    [-0.3, 0.0],
    [-0.36, -0.15],
    [-0.56, -0.15],
    [-0.6, 0.0],
    [-0.95, 0.04],
];
/// The frog, sitting: haunch, back, the eye's bump, snout, a foreleg.
const FROG: Outline = &[
    [-0.9, 0.0],
    [-0.95, 0.3],
    [-0.7, 0.55],
    [-0.3, 0.6],
    [0.1, 0.72],
    [0.25, 0.95],
    [0.45, 0.95],
    [0.55, 0.8],
    [0.9, 0.62],
    [1.0, 0.48],
    [0.9, 0.38],
    [0.6, 0.32],
    [0.55, 0.1],
    [0.72, 0.0],
    [0.4, 0.0],
    [0.1, 0.05],
    [-0.2, 0.0],
];
/// The beaver: its flat tail, round back, ear, snout and teeth, a forepaw.
const BEAVER: Outline = &[
    [-1.05, 0.08],
    [-1.05, 0.24],
    [-0.7, 0.3],
    [-0.55, 0.45],
    [-0.25, 0.62],
    [0.15, 0.65],
    [0.4, 0.75],
    [0.45, 0.88],
    [0.56, 0.84],
    [0.75, 0.7],
    [0.95, 0.5],
    [1.0, 0.38],
    [0.9, 0.3],
    [0.88, 0.17],
    [0.8, 0.19],
    [0.75, 0.28],
    [0.55, 0.25],
    [0.45, 0.05],
    [0.35, 0.0],
    [-0.4, 0.0],
    [-0.6, 0.1],
];

const OUTLINES: [Outline; 4] = [DUCK, TURTLE, FROG, BEAVER];
const EYES: [[f32; 2]; 4] = [[0.38, 0.88], [0.97, 0.3], [0.38, 0.84], [0.66, 0.6]];

/// A point `u` (0..1) of the way round an outline, by length.
fn round(o: Outline, u: f32) -> [f32; 2] {
    let seg = |i: usize| (o[i], o[(i + 1) % o.len()]);
    let len = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    let total: f32 = (0..o.len()).map(|i| len(seg(i).0, seg(i).1)).sum();
    let mut at = u.rem_euclid(1.0) * total;
    for i in 0..o.len() {
        let (a, b) = seg(i);
        let l = len(a, b);
        if at <= l || i == o.len() - 1 {
            let f = (at / l.max(1e-6)).clamp(0.0, 1.0);
            return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
        }
        at -= l;
    }
    o[0]
}

/// How one toy is drawn: where on the globe (unit sphere), its kind, how big (points, half its width), how
/// brightly, its colour, the time (for the running light), and its bob (0..1, the swell).
pub struct Figure {
    pub at: [f32; 3],
    pub kind: usize,
    pub half: f32,
    pub light: f32,
    pub colour: [f32; 3],
    pub t: f32,
    pub bob: f32,
    /// the particles running round it (none: its outline only)
    pub runners: usize,
}

/// The toy's parts: its outline, the runners and their streaks, its eye, its waterline.
pub fn figure(out: &mut Vec<Part>, view: &View, f: &Figure) {
    let o = OUTLINES[f.kind % 4];
    // points to globe radii at the toy, near enough for something a few dozen points across
    let s = f.half / view.radius().max(1.0);
    let rock = 0.1 * (f.bob * std::f32::consts::TAU).sin();
    let lift = 0.08 * (f.bob * std::f32::consts::TAU).cos();
    let (cr, sr) = (rock.cos(), rock.sin());
    let place = |q: [f32; 2]| -> [f32; 3] {
        let (x, y) = (q[0] * cr - q[1] * sr, q[0] * sr + q[1] * cr + lift - 0.15);
        [0, 1, 2].map(|k| f.at[k] * 1.0004 + (view.right[k] * x + view.up[k] * y) * s)
    };
    let c = f.colour.map(|x| x * f.light);
    let line = (0.8 * f.half / 15.0).clamp(0.5, 1.1);
    for i in 0..o.len() {
        let (a, b) = (place(o[i]), place(o[(i + 1) % o.len()]));
        out.push(Part::new(a, b, line, c.map(|x| x * 0.55)));
    }
    for r in 0..f.runners {
        let u = r as f32 / f.runners as f32 + f.t * 0.09;
        let (a, b) = (place(round(o, u - 0.035)), place(round(o, u)));
        out.push(Part::new(a, b, line * 1.5, c.map(|x| x * 1.2)));
    }
    let eye = place(EYES[f.kind % 4]);
    out.push(Part::new(eye, eye, line * 1.8, c.map(|x| x * 1.2)));
    // the waterline it rides on, a little wider than the toy: two streaks brightest under it, dying outward
    let mid = place([0.0, -0.02]);
    for end in [-1.4, 1.4] {
        out.push(Part::new(
            place([end, -0.02]),
            mid,
            line * 0.8,
            c.map(|x| x * 0.25),
        ));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_goes_round() {
        for o in super::OUTLINES {
            let a = super::round(o, 0.0);
            let b = super::round(o, 1.0);
            assert!((a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4);
            let m = super::round(o, 0.5);
            assert!(m[0].abs() <= 1.1 && m[1].abs() <= 1.1);
        }
    }
}
