//! The birds on cels over the drawing, as the studio's colourists did them: an ink line on the cel's face,
//! flat paint behind it, a new cel for every drawing, twelve drawings a second. A sociable weaver is a
//! small bird with a grey-brown cap, a black chin, a pale bill and a buff body with dark scalloping on its
//! back and black bars on its flanks; the pygmy falcon that lodges with them is grey above and white below.
//!
//! Drawn a little larger than life (a weaver is 14 cm; here about 22), so a finger can follow one.

use crate::birds::{Bird, Falcon, Feel, Who};
use crate::ink::Sheet;
use toy_kit::paint::Painter;

const INK: [f32; 4] = [0.04, 0.035, 0.035, 1.0];
const BUFF: [f32; 4] = [0.86, 0.79, 0.64, 1.0];
const CAP: [f32; 4] = [0.55, 0.46, 0.36, 1.0];
const BACK: [f32; 4] = [0.6, 0.52, 0.42, 1.0];
const BILL: [f32; 4] = [0.74, 0.78, 0.8, 1.0];
const STRAW: [f32; 4] = [0.86, 0.76, 0.48, 1.0];
const GOLD: [f32; 4] = [0.8, 0.56, 0.14, 1.0];
// a person's bird: the colourist's gold over its back and cap, so no colony bird is taken for one
const GILT_BACK: [f32; 4] = [0.78, 0.55, 0.2, 1.0];
const GILT_CAP: [f32; 4] = [0.7, 0.5, 0.24, 1.0];

/// A cel: the painter and the sheet's placing, and the drawing's number (for the shiver and the flap).
pub struct Cel<'a> {
    pub p: &'a mut Painter,
    pub sheet: Sheet,
    pub drawing: i64,
}

impl Cel<'_> {
    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        let q = self.sheet.px(p);
        [q[0] as f32, q[1] as f32]
    }
    fn m(&self, m: f64) -> f32 {
        (m * self.sheet.s) as f32
    }
    /// A part's ink: its outline, `line` points beyond its paint.
    fn part(&mut self, a: [f64; 2], b: [f64; 2], r: f64, line: f64) {
        let (pa, pb) = (self.px(a), self.px(b));
        let soft = (0.5 * self.sheet.ppp.sqrt()) as f32;
        self.p.line(
            pa,
            pb,
            self.m(r) + (line * self.sheet.ppp) as f32,
            soft,
            INK,
        );
    }
    fn fill(&mut self, a: [f64; 2], b: [f64; 2], r: f64, paint: [f32; 4]) {
        let (pa, pb) = (self.px(a), self.px(b));
        let soft = (0.5 * self.sheet.ppp.sqrt()) as f32;
        self.p.line(pa, pb, self.m(r), soft, paint);
    }

    /// One weaver: a plump little finch, its head up, a stout pale bill, its tail cocked down.
    pub fn weaver(&mut self, b: &Bird) {
        if b.gone {
            return;
        }
        let w = Pose::of(b, self.drawing);
        if b.who == Who::Me {
            // the animator's pencilled ring round the one to follow, as on a key drawing
            let c = if b.inside { b.home } else { w.at(0.0, 0.025) };
            self.ring(c, 0.13 * w.k / 2.4 + 0.08);
            if b.heard > 0.0 {
                self.heard(c, b.heard);
            }
        }
        if b.inside {
            self.at_the_door(b, &w);
            return;
        }
        self.ink_bird(b, &w);
        self.paint_bird(b, &w);
    }

    /// Inside: only its head at the chamber's mouth, puffed or panting.
    fn at_the_door(&mut self, b: &Bird, w: &Pose) {
        let (f, k) = (w.f, w.k);
        let h = [b.home[0], b.home[1] + 0.05];
        let at = |x: f64, y: f64| [h[0] + f * x * k, h[1] + y * k];
        self.part(at(0.0, 0.0), at(0.0, 0.0), 0.03 * k, 0.8);
        self.part(at(0.022, -0.004), at(0.042, -0.008), 0.011 * k, 0.8);
        self.fill(at(0.0, 0.0), at(0.0, 0.0), 0.03 * k, w.cap);
        self.fill(at(0.01, -0.017), at(0.014, -0.014), 0.016 * k, INK);
        self.fill(at(0.022, -0.004), at(0.042, -0.008), 0.011 * k, BILL);
        self.eye(at(0.008, 0.008), w.puffed);
    }

    /// Ink first, every part's outline; a wing in flight is its spread of flight feathers.
    fn ink_bird(&mut self, b: &Bird, w: &Pose) {
        let k = w.k;
        self.part(w.tail.0, w.tail.1, 0.012 * k, 0.8);
        self.part(w.body.0, w.body.1, w.br, 0.8);
        self.part(w.head, w.head, 0.029 * k * w.swell.sqrt(), 0.8);
        self.part(w.bill.0, w.bill.1, 0.011 * k, 0.8);
        if b.flying {
            for (a, z) in w.feathers() {
                self.part(a, z, 0.013 * k, 0.8);
            }
        } else {
            self.part(w.wing.0, w.wing.1, 0.021 * k, 0.8);
            for x in [-0.008, 0.01] {
                self.part(w.at(x, -0.025), w.at(x + 0.004, -0.06), 0.0035 * k, 0.4);
            }
        }
        for i in 0..b.straws.min(3) {
            self.straw_line(w.bill.1, w.f, b.who, true, i);
        }
    }

    /// Then the paint behind the ink.
    fn paint_bird(&mut self, b: &Bird, w: &Pose) {
        let (f, k) = (w.f, w.k);
        self.fill(w.tail.0, w.tail.1, 0.012 * k, w.back);
        self.fill(w.body.0, w.body.1, w.br, BUFF);
        // the flanks' black bars
        for x in [-0.018, 0.0] {
            let y = if b.flying { -0.012 } else { 0.0 };
            self.fill(w.at(x, y), w.at(x + 0.01, y - 0.014), 0.0035 * k, INK);
        }
        // the wing: in flight its feathers spread, folded its dark scallops
        if b.flying {
            for (a, z) in w.feathers() {
                self.fill(a, z, 0.013 * k, w.back);
            }
        } else {
            self.fill(w.wing.0, w.wing.1, 0.021 * k, w.back);
        }
        let wing = w.wing;
        for u in [0.25, 0.55, 0.85] {
            let p = [
                wing.0[0] + (wing.1[0] - wing.0[0]) * u,
                wing.0[1] + (wing.1[1] - wing.0[1]) * u,
            ];
            self.fill(p, [p[0] - f * 0.008 * k, p[1] - 0.008 * k], 0.004 * k, INK);
        }
        let head = w.head;
        self.fill(head, head, 0.029 * k * w.swell.sqrt(), w.cap);
        // the black chin and face
        let chin = [head[0] + f * 0.014 * k, head[1] - 0.014 * k];
        self.fill(
            chin,
            [chin[0] + f * 0.006 * k, chin[1] - 0.006 * k],
            0.014 * k,
            INK,
        );
        self.fill(w.bill.0, w.bill.1, 0.011 * k, BILL);
        if w.hot {
            // panting: the bill held open
            self.fill(
                w.bill.0,
                [w.bill.1[0], w.bill.1[1] - 0.016 * k],
                0.005 * k,
                BILL,
            );
        }
        self.eye([head[0] + f * 0.01 * k, head[1] + 0.006 * k], w.puffed);
        for i in 0..b.straws.min(3) {
            self.straw_line(w.bill.1, f, b.who, false, i);
        }
    }

    fn straw_line(&mut self, tip: [f64; 2], f: f64, who: Who, ink: bool, i: u8) {
        // held near one end, the rest trailing back and down, a bunch fanned a little
        let fan = f64::from(i) * 0.035;
        let a = [tip[0] + f * (0.02 + fan * 0.5), tip[1] + 0.01];
        let b = [tip[0] - f * (0.1 - fan), tip[1] - 0.16 + fan * 0.3];
        if ink {
            self.part(a, b, 0.004, 0.45);
        } else {
            self.fill(a, b, 0.004, if who == Who::Colony { STRAW } else { GOLD });
        }
    }

    /// It heard you: a burst of short lines round it, as a cartoon's start of surprise.
    fn heard(&mut self, c: [f64; 2], left: f64) {
        let grow = 1.0 - left / 0.6;
        let soft = (0.5 * self.sheet.ppp.sqrt()) as f32;
        let w = (1.1 * self.sheet.ppp) as f32;
        for i in 0..8 {
            let a = 0.4 + i as f64 * std::f64::consts::TAU / 8.0;
            let (r0, r1) = (0.2 + 0.08 * grow, 0.27 + 0.1 * grow);
            let (sa, ca) = a.sin_cos();
            let pa = self.px([c[0] + ca * r0, c[1] + sa * r0 * 0.9]);
            let pb = self.px([c[0] + ca * r1, c[1] + sa * r1 * 0.9]);
            self.p.line(pa, pb, w, soft, INK);
        }
    }

    fn ring(&mut self, c: [f64; 2], r: f64) {
        let soft = (0.6 * self.sheet.ppp.sqrt()) as f32;
        let w = (0.55 * self.sheet.ppp) as f32;
        let wob = ((self.drawing * 31) % 7) as f64 * 0.01;
        let n = 22;
        for i in 0..n {
            // a hand's circle: not quite closed, a little off round
            let a0 = wob + i as f64 / n as f64 * 6.0;
            let a1 = wob + (i + 1) as f64 / n as f64 * 6.0;
            let p = |a: f64| {
                let rr = r * (1.0 + 0.06 * (a * 2.0).sin());
                self.px([c[0] + rr * a.cos(), c[1] + rr * 0.9 * a.sin()])
            };
            let (pa, pb) = (p(a0), p(a1));
            self.p.line(pa, pb, w, soft, [0.42, 0.42, 0.46, 0.55]);
        }
    }

    fn eye(&mut self, at: [f64; 2], shut: bool) {
        let pe = self.px(at);
        let s = self.sheet.ppp as f32;
        if shut {
            let a = self.px([at[0] - 0.008, at[1]]);
            let b = self.px([at[0] + 0.008, at[1]]);
            self.p.line(a, b, 0.6 * s, 0.4, INK);
        } else {
            self.p.disc(pe, 1.5 * s, 0.4, INK);
            self.p.disc(
                [pe[0] + 0.4 * s, pe[1] - 0.4 * s],
                0.5 * s,
                0.3,
                [1.0, 1.0, 1.0, 0.9],
            );
        }
    }

    /// The pygmy falcon: a tiny falcon, grey back and wings, white face and front, sitting up on its perch.
    pub fn falcon(&mut self, fl: &Falcon) {
        let f = fl.face;
        let o = fl.pos;
        let k = 1.9;
        let at = |x: f64, y: f64| [o[0] + f * x * k, o[1] + y * k];
        let grey = [0.52, 0.54, 0.58, 1.0];
        let white = [0.96, 0.95, 0.91, 1.0];
        let orange = [0.88, 0.5, 0.18, 1.0];
        let flap = fl.flying && self.drawing % 2 == 0;
        let (body, head, tail, wing) = if fl.flying {
            (
                (at(-0.05, 0.03), at(0.04, 0.035)),
                at(0.075, 0.045),
                (at(-0.06, 0.03), at(-0.13, 0.03)),
                if flap {
                    (at(0.0, 0.04), at(-0.04, 0.15))
                } else {
                    (at(0.0, 0.03), at(-0.03, -0.09))
                },
            )
        } else {
            (
                (at(0.0, 0.035), at(0.006, 0.105)),
                at(0.012, 0.16),
                (at(-0.008, 0.04), at(-0.028, -0.075)),
                (at(-0.006, 0.125), at(-0.02, 0.02)),
            )
        };
        let parts = [
            (tail, 0.016),
            (body, 0.045),
            ((head, head), 0.036),
            (wing, 0.028),
        ];
        for ((a, b), r) in parts {
            self.part(a, b, r * k, 0.8);
        }
        self.fill(tail.0, tail.1, 0.016 * k, grey);
        for u in [0.4, 0.7, 0.95] {
            let p = [
                tail.0[0] + (tail.1[0] - tail.0[0]) * u,
                tail.0[1] + (tail.1[1] - tail.0[1]) * u,
            ];
            self.fill(p, p, 0.009 * k, white);
        }
        self.fill(body.0, body.1, 0.045 * k, white);
        self.fill(wing.0, wing.1, 0.028 * k, grey);
        self.fill(head, head, 0.036 * k, white);
        // the grey crown and nape
        let crown = [head[0] - f * 0.012 * k, head[1] + 0.016 * k];
        self.fill(
            crown,
            [crown[0] - f * 0.012 * k, crown[1] - 0.012 * k],
            0.022 * k,
            grey,
        );
        // the hooked bill
        let bill = [head[0] + f * 0.033 * k, head[1] - 0.004 * k];
        self.part(
            bill,
            [bill[0] + f * 0.01 * k, bill[1] - 0.01 * k],
            0.008 * k,
            0.6,
        );
        self.fill(
            bill,
            [bill[0] + f * 0.01 * k, bill[1] - 0.01 * k],
            0.008 * k,
            [0.3, 0.3, 0.32, 1.0],
        );
        let eye = self.px([head[0] + f * 0.012 * k, head[1] + 0.002 * k]);
        let s = self.sheet.ppp as f32;
        self.p.ring(eye, 2.4 * s, 1.0 * s, 0.4, orange);
        self.p.disc(eye, 1.9 * s, 0.4, INK);
        self.p.disc(
            [eye[0] + 0.5 * s, eye[1] - 0.5 * s],
            0.6 * s,
            0.3,
            [1.0, 1.0, 1.0, 0.9],
        );
        if !fl.flying {
            for x in [-0.004, 0.014] {
                self.part(at(x, 0.0), at(x, -0.035), 0.004 * k, 0.4);
                self.fill(at(x, 0.0), at(x, -0.035), 0.004 * k, orange);
            }
        }
    }

    /// The sun or the moon, painted on a cel under the drawing: it shows between the drawing's lines.
    pub fn sky_disc(&mut self, at: [f64; 2], r: f64, paint: [f32; 4]) {
        let c = self.px(at);
        let soft = (1.2 * self.sheet.ppp) as f32;
        self.p.disc(c, self.m(r), soft, paint);
    }
}

type Seg = ([f64; 2], [f64; 2]);

/// Where a weaver's parts are this drawing: upright when perched, level in flight.
struct Pose {
    o: [f64; 2],
    f: f64,
    k: f64,
    back: [f32; 4],
    cap: [f32; 4],
    puffed: bool,
    hot: bool,
    swell: f64,
    br: f64,
    tail: Seg,
    body: Seg,
    head: [f64; 2],
    bill: Seg,
    wing: Seg,
}

impl Pose {
    fn at(&self, x: f64, y: f64) -> [f64; 2] {
        [self.o[0] + self.f * x * self.k, self.o[1] + y * self.k]
    }

    fn of(b: &Bird, drawing: i64) -> Pose {
        let k = match b.who {
            Who::Me => 2.4,
            Who::Seat(_) => 2.1,
            Who::Colony => 1.9,
        };
        let (back, cap) = if b.who == Who::Colony {
            (BACK, CAP)
        } else {
            (GILT_BACK, GILT_CAP)
        };
        let puffed = b.feel == Feel::Cold;
        let hot = b.feel == Feel::Hot;
        let mut o = b.pos;
        if puffed {
            // a shiver: each drawing a little off the last
            let j = ((drawing * 7919) % 5) as f64 - 2.0;
            o[0] += j * 0.005;
        }
        let swell = if puffed { 1.3 } else { 1.0 };
        let mut p = Pose {
            o,
            f: b.face,
            k,
            back,
            cap,
            puffed,
            hot,
            swell,
            br: 0.036 * swell * k,
            tail: ([0.0; 2], [0.0; 2]),
            body: ([0.0; 2], [0.0; 2]),
            head: [0.0; 2],
            bill: ([0.0; 2], [0.0; 2]),
            wing: ([0.0; 2], [0.0; 2]),
        };
        let at = |x: f64, y: f64| p.at(x, y);
        let (tail, body, head, bill) = if b.flying {
            (
                (at(-0.05, 0.0), at(-0.1, -0.01)),
                (at(-0.035, 0.0), at(0.03, 0.008)),
                at(0.058, 0.024),
                (at(0.078, 0.022), at(0.1, 0.016)),
            )
        } else {
            (
                (at(-0.035, -0.005), at(-0.075, -0.05)),
                (at(-0.022, 0.0), at(0.012, 0.03)),
                at(0.03, 0.063),
                (at(0.052, 0.062), at(0.074, 0.056)),
            )
        };
        let flap = b.flying && (drawing + b.seed as i64) % 2 == 0;
        let wing = match (b.flying, flap, hot) {
            (true, true, _) => (at(0.0, 0.015), at(-0.035, 0.11)),
            (true, false, _) => (at(0.0, 0.01), at(-0.02, -0.08)),
            // held out from the body to lose heat
            (false, _, true) => (at(-0.005, 0.03), at(-0.055, -0.01)),
            (false, _, false) => (at(0.005, 0.035), at(-0.045, 0.0)),
        };
        (p.tail, p.body, p.head, p.bill, p.wing) = (tail, body, head, bill, wing);
        p
    }

    /// A wing in flight: its flight feathers fanned.
    fn feathers(&self) -> [Seg; 3] {
        let w = self.wing;
        let f = self.f;
        let d = [w.1[0] - w.0[0], w.1[1] - w.0[1]];
        [-0.35f64, 0.0, 0.35].map(|a| {
            let (s, c) = a.sin_cos();
            (
                w.0,
                [
                    w.0[0] + d[0] * c - d[1] * s * f,
                    w.0[1] + d[1] * c + d[0] * s * f,
                ],
            )
        })
    }
}
