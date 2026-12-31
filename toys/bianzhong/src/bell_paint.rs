//! One bell, painted (picture.rs's manner): its shank and hook, its body laid in strokes from the shoulder
//! to the mouth, the bands and bosses (mei) of its upper part, the inscription's band, the striking face's
//! scroll and points, and the founders' filing at the mouth.

use crate::bells::{self, Place};
use crate::picture::{brush, load, px, tint, Frame, BLACK, DEEP, RED, YELLOW};

/// Bronze gone dull: a missed bell's red darkens toward this.
const DULL: [f32; 4] = [0.13, 0.06, 0.04, 1.0];
use toy_kit::paint::Painter;

/// A bell's body in its own measure: half its width at depth `v` (0 the shoulder, 1 the corners) and where
/// its mouth is across `u` (the arch rises between the corners: almond, or flat for a round bell).
fn half_width(v: f64, almond: bool) -> f64 {
    if almond {
        0.60 + 0.40 * v.powf(0.85)
    } else {
        0.80 + 0.20 * v
    }
}
fn mouth(u: f64, almond: bool) -> f64 {
    if almond {
        1.0 - 0.16 * (1.0 - u * u).max(0.0)
    } else {
        1.0 - 0.02 * (1.0 - u * u).max(0.0)
    }
}

/// A bell as it hangs and rings this frame.
struct Body {
    i: usize,
    pl: Place,
    w: f64,
    h: f64,
    almond: bool,
    ppp: f64,
    /// the ring seen: the lower body breathes as hard as the bell rings, the upper the other way for a side
    /// strike (its mode's two halves out of step)
    wob: f64,
    side_wob: f64,
    energy: f32,
    struck_x: f32,
    /// the round's call on it (glows gold), a miss on it (dull bronze), its shudder across
    want: f32,
    dull: f32,
    shake: f64,
}

impl Body {
    fn new(f: &Frame, i: usize) -> Body {
        let pl = f.rack.places[i];
        let ring = f.rings[i];
        let e = ring.energy.clamp(0.0, 1.0) as f64;
        let since = (f.t - ring.at).max(0.0);
        let hz = if i < 6 { 3.0 } else { 2.0 };
        let wob = 1.0 + 0.035 * e * (since * hz * std::f64::consts::TAU).sin();
        let side_wob = if bells::is_side(ring.x) {
            1.0 / wob
        } else {
            wob
        };
        Body {
            i,
            pl,
            w: pl.w * 0.5,
            h: pl.h,
            almond: f.cast.almond,
            ppp: f.ppp,
            wob,
            side_wob,
            energy: ring.energy,
            struck_x: ring.x,
            want: ring.want.clamp(0.0, 1.0),
            dull: ring.dull.clamp(0.0, 1.0),
            shake: if ring.shake.is_finite() {
                ring.shake
            } else {
                0.0
            },
        }
    }
    fn at(&self, u: f64, v: f64) -> [f64; 2] {
        let s = if v > 0.55 {
            self.wob
        } else {
            self.side_wob.sqrt()
        };
        [
            self.pl.cx + self.shake * v + u * self.w * half_width(v, self.almond) * s,
            self.pl.top + v * self.h,
        ]
    }
    fn line(&self, pa: &mut Painter, a: [f64; 2], b: [f64; 2], r: f64, c: [f32; 4]) {
        let k = self.ppp;
        pa.line(px(a, k), px(b, k), (r * k) as f32, (0.8 * k) as f32, c);
    }
    /// A brush stroke along the body from `u0` to `u1` across, at depth `v`.
    fn across(&self, pa: &mut Painter, v: f64, u0: f64, u1: f64, r: [f64; 2], c: [f32; 4]) {
        let mut pts = [[0.0; 2]; 9];
        for (k, p) in pts.iter_mut().enumerate() {
            *p = self.at(u0 + (u1 - u0) * k as f64 / 8.0, v);
        }
        brush(pa, &pts, r[0], r[1], self.ppp, c);
    }

    fn shank(&self, pa: &mut Painter) {
        let (cx, top, beam) = (self.pl.cx, self.pl.top, self.pl.beam);
        let shank_w = self.w * 0.20;
        let shank_top = beam + (top - beam) * 0.18;
        brush(
            pa,
            &[[cx, beam], [cx, shank_top]],
            0.8,
            1.2,
            self.ppp,
            YELLOW,
        );
        for k in 0..5 {
            let y0 = shank_top + (top - shank_top) * k as f64 / 5.0;
            let y1 = shank_top + (top - shank_top) * (k + 1) as f64 / 5.0;
            let ww = shank_w * (0.75 + 0.25 * (k as f64 / 4.0));
            self.line(
                pa,
                [cx, y0],
                [cx, y1],
                ww,
                tint(RED, (self.i * 31 + k) as u32, 0.18, 1.0),
            );
        }
        // the ring on the shank (gan) the hook holds
        let k = self.ppp;
        pa.ring(
            px([cx, shank_top + (top - shank_top) * 0.45], k),
            (shank_w * 0.9 * k) as f32,
            (1.4 * k) as f32,
            (0.6 * k) as f32,
            YELLOW,
        );
    }

    /// The body, laid in strokes across from the shoulder to the mouth: below the arch's middle each row
    /// runs only from a corner in to where the mouth is.
    fn body(&self, pa: &mut Painter) {
        let rows = 22;
        let mid = mouth(0.0, self.almond);
        for k in 0..rows {
            let v = (k as f64 + 0.5) / rows as f64;
            let r = self.h / rows as f64 * 0.78;
            // a ringing bell's red lightens toward the yellow as hard as it rings, and darkens back as it
            // dies; a bell the round calls for warms the same way as its beat comes; a missed one goes dull
            let e = (self.energy * 0.45).max(self.want * 0.5).min(0.5);
            let d = self.dull * 0.7;
            let warm = [
                (RED[0] + (YELLOW[0] - RED[0]) * e) * (1.0 - d) + DULL[0] * d,
                (RED[1] + (YELLOW[1] - RED[1]) * e) * (1.0 - d) + DULL[1] * d,
                (RED[2] + (YELLOW[2] - RED[2]) * e) * (1.0 - d) + DULL[2] * d,
                1.0,
            ];
            let c = tint(warm, (self.i * 97 + k) as u32, 0.22, 1.0);
            if v <= mid {
                self.line(pa, self.at(-0.98, v), self.at(0.98, v), r, c);
            } else {
                let span = (1.0 - (1.0 - v) / (1.0 - mid)).max(0.0).sqrt();
                for s in [-1.0, 1.0] {
                    self.line(
                        pa,
                        self.at(s * span.max(0.02) * 1.02, v),
                        self.at(s * 0.98, v),
                        r,
                        c,
                    );
                }
            }
        }
    }

    /// Its outline, the mouth's edge, and the band above the striking face.
    fn edges(&self, pa: &mut Painter) {
        // a bell called for is outlined in gold as its beat comes, the line swelling
        let g = self.want as f64;
        let gold = [1.0, 0.82, 0.36, 1.0];
        let line = [
            DEEP[0] + (gold[0] - DEEP[0]) * self.want,
            DEEP[1] + (gold[1] - DEEP[1]) * self.want,
            DEEP[2] + (gold[2] - DEEP[2]) * self.want,
            1.0,
        ];
        let mut edge = [[0.0; 2]; 9];
        for s in [-1.0, 1.0] {
            for (k, p) in edge.iter_mut().enumerate() {
                *p = self.at(s * (1.0 + 0.03 * g), k as f64 / 8.0);
            }
            brush(pa, &edge, 0.5 + 0.7 * g, 1.1 + 1.7 * g, self.ppp, line);
        }
        let mut lip = [[0.0; 2]; 13];
        for (k, p) in lip.iter_mut().enumerate() {
            let u = -1.0 + 2.0 * k as f64 / 12.0;
            *p = self.at(u, mouth(u, self.almond));
        }
        brush(pa, &lip, 0.9, 1.6, self.ppp, YELLOW);
        self.across(pa, 0.535, -0.96, 0.96, [0.5, 0.9], YELLOW);
    }

    /// The central band of the inscription (gold-inlaid characters; here yellow strokes), and the bands
    /// and bosses (mei) either side: three rows of three studs between four bands.
    fn upper(&self, pa: &mut Painter, bosses: bool) {
        for k in 0..7u32 {
            let v = 0.08 + 0.065 * k as f64;
            let lean = if load(k + self.i as u32 * 13) > 0.5 {
                1.0
            } else {
                -0.4
            };
            self.line(
                pa,
                self.at(-0.07, v),
                self.at(0.07, v + 0.03 * lean),
                0.45,
                tint(YELLOW, k + 3, 0.3, 0.85),
            );
        }
        for row in 0..4u32 {
            let v = 0.05 + 0.155 * row as f64;
            for s in [-1.0, 1.0] {
                self.across(
                    pa,
                    v,
                    s * 0.16,
                    s * 0.92,
                    [0.35, 0.6],
                    tint(YELLOW, 40 + row, 0.2, 0.8),
                );
            }
        }
        if !bosses {
            return;
        }
        let k = self.ppp;
        let r = self.w * 0.075;
        for s in [-1.0, 1.0] {
            for row in 0..3 {
                for col in 0..3 {
                    let p = self.at(
                        s * (0.30 + 0.24 * col as f64),
                        0.05 + 0.155 * (row as f64 + 0.5),
                    );
                    // a stud seen front on: its shadow below right, its round head, its darker crown
                    let shadow = [p[0] + r * 0.3, p[1] + r * 0.45];
                    pa.disc(
                        px(shadow, k),
                        (r * k) as f32,
                        k as f32,
                        [0.0, 0.0, 0.0, 0.55],
                    );
                    pa.disc(px(p, k), (r * k) as f32, (0.7 * k) as f32, YELLOW);
                    let crown = [p[0] + r * 0.2, p[1] + r * 0.2];
                    pa.disc(px(crown, k), (r * 0.55 * k) as f32, (0.6 * k) as f32, DEEP);
                }
            }
        }
    }

    /// The striking face: a scroll at the centre point, a ring at each side point (two tones only), and
    /// the founders' filing notched inside the mouth.
    fn face(&self, pa: &mut Painter, filed: bool) {
        let face = self.pl.spot(0.0);
        let s = self.w * 0.16;
        let mut sc = [[0.0; 2]; 10];
        for (k, p) in sc.iter_mut().enumerate() {
            let a = k as f64 * 0.7;
            let rr = s * (1.0 - k as f64 / 11.0);
            *p = [face[0] + rr * a.cos(), face[1] - rr * 0.6 * a.sin()];
        }
        brush(pa, &sc, 0.4, 0.9, self.ppp, YELLOW);
        let k = self.ppp;
        if self.almond {
            for x in [-bells::SIDE_AT, bells::SIDE_AT] {
                let p = self.pl.spot(x);
                let (r, wd) = ((self.w * 0.07 * k) as f32, (0.9 * k) as f32);
                pa.ring(px(p, k), r, wd, (0.5 * k) as f32, YELLOW);
            }
        }
        // where it was struck, while it rings: a ring of yellow widening as the sound dies
        if self.energy > 0.02 {
            let p = self.pl.spot(self.struck_x);
            let r = self.w * (0.10 + 0.22 * (1.0 - self.energy as f64));
            let c = [
                YELLOW[0],
                YELLOW[1],
                YELLOW[2],
                (self.energy * 0.9).min(1.0),
            ];
            pa.ring(
                px(p, k),
                (r * k) as f32,
                (1.3 * k) as f32,
                (0.6 * k) as f32,
                c,
            );
        }
        if filed {
            for n in 0..4 {
                let u = -0.7 + 1.4 * n as f64 / 3.0;
                let p = self.at(u, mouth(u, self.almond));
                let (a, b) = ([p[0], p[1] - self.h * 0.015], [p[0], p[1] - self.h * 0.05]);
                self.line(pa, a, b, 0.7, BLACK);
            }
        }
    }
}

/// Bell `i` as it hangs and rings.
pub fn bell(pa: &mut Painter, f: &Frame, i: usize) {
    let b = Body::new(f, i);
    b.shank(pa);
    b.body(pa);
    b.edges(pa);
    b.upper(pa, f.cast.bosses);
    b.face(pa, f.cast.filed);
}
