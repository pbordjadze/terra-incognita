//! The sheep in a pen: shut in, each mills about inside the hurdles, keeping clear of them as drawn.

use super::{add, len, mul, sub, unit, Flock};

/// A penned sheep's reach as drawn (`scene::sheep`, its figure 1.2 times life) and a gap to the hurdles (m):
/// from its middle to its nose, and to its flank.
const PENNED_NOSE: f64 = 1.25;
const PENNED_FLANK: f64 = 0.7;

impl Flock {
    /// A sheep shut in a pen mills about in it.
    pub(super) fn mill(&mut self, i: usize, k: usize, dt: f64) {
        let ([x0, y0, x1, y1], _) = self.field.pen(k);
        let mut room = [0.0, 0.0];
        let p = self.sheep[i].p;
        for (j, o) in self.sheep.iter().enumerate() {
            if j != i && o.penned == Some(k) {
                let off = sub(p, o.p);
                let l = len(off);
                if l < 0.9 {
                    room = add(room, unit(off));
                }
            }
        }
        let turn = self.rng.signed() * 2.0 * dt;
        let s = &mut self.sheep[i];
        let (c, sn) = (turn.cos(), turn.sin());
        s.dir = unit(add(
            [s.dir[0] * c - s.dir[1] * sn, s.dir[0] * sn + s.dir[1] * c],
            mul(room, 0.3),
        ));
        if s.dir == [0.0, 0.0] {
            s.dir = [1.0, 0.0];
        }
        s.speed += (0.25 + len(room) * 0.5 - s.speed) * (dt / 0.4).min(1.0);
        s.p = add(s.p, mul(s.dir, s.speed * dt));
        s.fright *= (-dt / 0.5).exp();
        // the room a sheep as drawn takes, nose to tail and flank to flank, with a gap at the hurdles: so a
        // penned sheep is seen inside its pen's lines, never drawn over them
        let (nose, flank) = (PENNED_NOSE, PENNED_FLANK);
        let m = [
            s.dir[0].abs() * nose + s.dir[1].abs() * flank,
            s.dir[1].abs() * nose + s.dir[0].abs() * flank,
        ]
        .map(|v| v.max(flank));
        let (mx, my) = (
            m[0].min((x1 - x0) * 0.5 - 0.05),
            m[1].min((y1 - y0) * 0.5 - 0.05),
        );
        if s.p[0] < x0 + mx || s.p[0] > x1 - mx || s.p[1] < y0 + my || s.p[1] > y1 - my {
            // turned back by the hurdles
            s.dir = unit(sub([(x0 + x1) * 0.5, (y0 + y1) * 0.5], s.p));
        }
        // a sheep just in walks on in to its room (no jump), and stays there
        let room = [
            s.p[0].clamp(x0 + mx, x1 - mx),
            s.p[1].clamp(y0 + my, y1 - my),
        ];
        let step = (2.5 * dt).min(len(sub(room, s.p)));
        s.p = add(s.p, mul(unit(sub(room, s.p)), step));
        s.stride += s.speed * dt;
    }
}
