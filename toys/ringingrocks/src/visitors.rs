//! Other visitors up the field, small in the distance: a man, a woman in a white shirtwaist and a long
//! dark skirt, a boy in a cap, each on a boulder beside a ringer of their own, trying it now and then. Their
//! strikes are the far hammers you hear.

use crate::field::{Field, Rng};
use crate::overlay::View;
use toy_kit::paint::Painter;

#[derive(Clone, Copy, Debug)]
pub struct Visitor {
    /// the boulder they stand on, the ringer they strike
    pub rock: usize,
    pub target: usize,
    /// 0 a man, 1 a woman, 2 a boy
    pub kind: u8,
    /// when their hammer last came down (s)
    pub struck: f64,
}

pub struct Visitors {
    pub v: Vec<Visitor>,
}

impl Visitors {
    pub fn new(field: &Field) -> Visitors {
        let mut v: Vec<Visitor> = Vec::new();
        let mut rng = Rng(0x00F1_E1D5);
        for (i, r) in field.rocks.iter().enumerate() {
            // (left of the middle: the horn stands in the top right)
            if v.len() >= 3
                || !(15.0..28.0).contains(&r.c[2])
                || !(-0.24..-0.03).contains(&(r.c[0] / r.c[2]))
            {
                continue;
            }
            if rng.f() > 0.08 {
                continue;
            }
            // apart from the others
            if v.iter().any(|o| {
                let d = field.rocks[o.rock].c;
                (r.c[0] - d[0]).hypot(r.c[2] - d[2]) < 5.0
            }) {
                continue;
            }
            let target = field.rocks.iter().enumerate().find(|&(j, q)| {
                j != i && q.ringer && (q.c[0] - r.c[0]).hypot(q.c[2] - r.c[2]) < 2.0
            });
            if let Some((j, _)) = target {
                v.push(Visitor {
                    rock: i,
                    target: j,
                    kind: v.len() as u8,
                    struck: -10.0,
                });
            }
        }
        Visitors { v }
    }
}

fn grey(v: f32) -> [f32; 4] {
    [v, v, v, 1.0]
}

/// Draws them, far off, each with their hammer up or just come down.
pub fn draw(p: &mut Painter, view: &View, field: &Field, vs: &Visitors, t: f64) {
    for v in &vs.v {
        let r = &field.rocks[v.rock];
        let Some((b, s)) = view.at([r.c[0], r.c[1] + r.r[1] * 0.92, r.c[2]]) else {
            continue;
        };
        let k = if v.kind == 2 { 0.7 } else { 1.0 };
        let up = |m: f32, x: f32| [b[0] + x * s, b[1] - m * s * k];
        let dark = grey(0.06);
        match v.kind {
            1 => {
                // the skirt to the ground, the white shirtwaist, a boater
                for x in [-0.18_f32, -0.06, 0.06, 0.18] {
                    p.line(up(0.0, x), up(0.85, x * 0.4), 0.06 * s, 0.6, dark);
                }
                p.line(up(0.9, 0.0), up(1.35, 0.0), 0.12 * s, 0.6, grey(0.86));
                p.disc(up(1.5, 0.0), 0.09 * s, 0.6, grey(0.38));
                p.line(up(1.6, -0.15), up(1.6, 0.15), 0.025 * s, 0.6, grey(0.7));
            }
            _ => {
                p.line(up(0.0, -0.1), up(0.85, 0.0), 0.06 * s, 0.6, dark);
                p.line(up(0.0, 0.1), up(0.85, 0.0), 0.06 * s, 0.6, dark);
                p.line(up(0.85, 0.0), up(1.4, 0.0), 0.13 * s, 0.6, dark);
                p.disc(up(1.55, 0.0), 0.09 * s, 0.6, grey(0.38));
                p.disc(up(1.63, 0.0), 0.08 * s, 0.6, dark);
            }
        }
        // the hammer: down on the stone just after a strike, else raised for the next
        let age = (t - v.struck) as f32;
        let shoulder = up(1.35, 0.12);
        let hand = if (0.0..0.35).contains(&age) {
            let q = field.rocks[v.target].c;
            let tq = view
                .at([q[0], q[1] + field.rocks[v.target].r[1] * 0.7, q[2]])
                .map(|x| x.0)
                .unwrap_or(up(0.4, 0.6));
            [
                shoulder[0] + (tq[0] - shoulder[0]) * 0.6,
                shoulder[1] + (tq[1] - shoulder[1]) * 0.6,
            ]
        } else {
            up(1.9, 0.3)
        };
        p.line(
            shoulder,
            hand,
            0.04 * s,
            0.6,
            if v.kind == 1 { grey(0.86) } else { dark },
        );
        p.line(
            [hand[0] - 0.07 * s, hand[1]],
            [hand[0] + 0.07 * s, hand[1]],
            0.03 * s,
            0.6,
            grey(0.6),
        );
    }
}
