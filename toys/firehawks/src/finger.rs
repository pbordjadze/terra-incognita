//! The fingertip's stroke, as Petrov laid oil on glass with his fingers: a drag along a path that leaves
//! the paint in ridges (a fingertip's print is a few streaks side by side, not one flat band), thins as the
//! paint runs out, and breaks where the finger lifts a little. `Brush::dab` is one press; this is a drag.

use crate::scene::Brush;

impl Brush<'_> {
    /// A drag along `path` (glass px), `w0` wide at its start narrowing to `w1`, its colour going from `c0`
    /// to `c1`. Broken here and there, its streaks a little apart.
    pub fn finger(
        &mut self,
        path: &[[f64; 2]],
        w0: f64,
        w1: f64,
        c0: [f32; 3],
        c1: [f32; 3],
        alpha: f32,
    ) {
        let mut len = 0.0;
        for p in path.windows(2) {
            len += (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        }
        if len <= 0.0 || path.len() < 2 {
            return;
        }
        // one press of the finger every half its width, at most 6 along a stroke (more cost and no more seen)
        let steps = ((len / (w0.max(w1) * 0.5).max(0.8)).ceil() as usize).clamp(2, 6);
        let at = |d: f64| -> [f64; 2] {
            let mut left = d;
            for p in path.windows(2) {
                let l = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
                if left <= l && l > 0.0 {
                    let u = left / l;
                    return [
                        p[0][0] + (p[1][0] - p[0][0]) * u,
                        p[0][1] + (p[1][1] - p[0][1]) * u,
                    ];
                }
                left -= l;
            }
            path[path.len() - 1]
        };
        let mut last = at(0.0);
        for i in 1..=steps {
            let u = i as f64 / steps as f64;
            let p = at(len * u);
            // where the finger lifts: a gap in the drag
            if self.rng.unit() < 0.12 && i > 1 && i < steps {
                last = p;
                continue;
            }
            let w = (w0 + (w1 - w0) * u) * (0.8 + 0.4 * self.rng.unit());
            let c = mix(c0, c1, u as f32);
            let a = alpha * (1.0 - 0.45 * u as f32);
            // the print's streaks: across the drag, side by side, the middle one fullest
            let (dx, dy) = (p[0] - last[0], p[1] - last[1]);
            let l = dx.hypot(dy).max(1e-6);
            let n = [-dy / l, dx / l];
            // a narrow drag shows one streak; only a broad one shows the print's three
            let streaks: &[f64] = if w < 4.0 { &[0.0] } else { &[-1.0, 0.0, 1.0] };
            for &k in streaks {
                let off = k * w * 0.32 + self.rng.signed() * w * 0.06;
                let sw = if streaks.len() == 1 {
                    w * 0.5
                } else if k == 0.0 {
                    w * 0.42
                } else {
                    w * 0.26
                };
                let ka = if k == 0.0 { a } else { a * 0.7 };
                self.dab(
                    [last[0] + n[0] * off, last[1] + n[1] * off],
                    [p[0] + n[0] * off, p[1] + n[1] * off],
                    sw,
                    c,
                    ka,
                );
            }
            last = p;
        }
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
