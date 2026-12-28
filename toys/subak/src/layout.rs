//! Where the leaves lie on the screen: a lontar book opened out down the table, a leaf for the mountain and
//! its rains at the top, a leaf for each subak down the canal (upstream first, as the terraces step down
//! the hill), and the year's calendar at the foot.

use crate::knife::P;

/// One leaf: its middle line's ends (px) and its height.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub a: P,
    pub b: P,
    pub h: f64,
}

impl Leaf {
    /// The point `u` along (0 the left end) and `v` across (0 the top edge, 1 the bottom).
    pub fn at(&self, u: f64, v: f64) -> P {
        let d = [self.b[0] - self.a[0], self.b[1] - self.a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
        let n = [-d[1] / len, d[0] / len];
        [
            self.a[0] + d[0] * u + n[0] * (v - 0.5) * self.h,
            self.a[1] + d[1] * u + n[1] * (v - 0.5) * self.h,
        ]
    }
    pub fn len(&self) -> f64 {
        let d = [self.b[0] - self.a[0], self.b[1] - self.a[1]];
        (d[0] * d[0] + d[1] * d[1]).sqrt()
    }
    /// Where a point lies on the leaf (u along, v across), roughly (the leaves turn by a degree at most).
    pub fn local(&self, p: P) -> (f64, f64) {
        let d = [self.b[0] - self.a[0], self.b[1] - self.a[1]];
        let len2 = (d[0] * d[0] + d[1] * d[1]).max(1.0);
        let len = len2.sqrt();
        let q = [p[0] - self.a[0], p[1] - self.a[1]];
        let u = (q[0] * d[0] + q[1] * d[1]) / len2;
        let v = (q[0] * -d[1] + q[1] * d[0]) / len / self.h.max(1.0) + 0.5;
        (u, v)
    }
}

/// The cord holes along every leaf (the middle one off centre, as on a real lontar).
pub const HOLES: [f64; 3] = [0.12, 0.54, 0.88];

#[derive(Clone, Debug)]
pub struct Layout {
    pub size: [f64; 2],
    pub ppp: f64,
    pub mountain: Leaf,
    pub subaks: Vec<Leaf>,
    pub calendar: Leaf,
}

impl Layout {
    pub fn new(size: [f64; 2], ppp: f64, n: usize) -> Layout {
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        // on a wide screen the book keeps a leaf's shape and sits in the middle
        let lw = w.min(h * 0.62) * 0.93;
        let x0 = (w - lw) * 0.5;
        let top = h * 0.085;
        let foot = h * 0.955;
        let gap = |lh: f64| lh * 0.16;
        let mh = (h * 0.13).min(lw * 0.3);
        let ch = (h * 0.062).min(lw * 0.14);
        let mountain = Leaf {
            a: [x0, top + mh * 0.5],
            b: [x0 + lw, top + mh * 0.5 - lw * 0.004],
            h: mh,
        };
        let calendar = Leaf {
            a: [x0, foot - ch * 0.5],
            b: [x0 + lw, foot - ch * 0.5 + lw * 0.003],
            h: ch,
        };
        let band0 = top + mh + gap(mh);
        let band1 = foot - ch - gap(ch);
        let n = n.max(1);
        let pitch = (band1 - band0) / n as f64;
        let lh = (pitch * 0.86).min(lw * 0.3);
        let subaks = (0..n)
            .map(|i| {
                let cy = band0 + pitch * (i as f64 + 0.5);
                // the leaves lie as a hand laid them: a touch askew, each its own way
                let tilt = [0.004, -0.003, 0.002, -0.004, 0.003][i % 5] * lw;
                let dx = [0.0, 0.006, -0.004, 0.003, -0.006][i % 5] * lw;
                Leaf {
                    a: [x0 + dx, cy + tilt * 0.5],
                    b: [x0 + lw + dx, cy - tilt * 0.5],
                    h: lh,
                }
            })
            .collect();
        Layout {
            size,
            ppp,
            mountain,
            subaks,
            calendar,
        }
    }

    /// The subak leaf under a point, if any (generous: half the gap above and below counts).
    pub fn subak_at(&self, p: P) -> Option<usize> {
        self.subaks.iter().position(|l| {
            let (u, v) = l.local(p);
            (-0.02..=1.02).contains(&u) && (-0.12..=1.12).contains(&v)
        })
    }
}
