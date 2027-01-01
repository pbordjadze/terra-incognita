//! A pencil, and the two kinds of sheet it draws on, as Francesco and Fernando Cerchio made *Notturno n. 2*
//! (Turin, 1935): one drawing of the setting on paper for the whole scene (`Sheet::Ground`), and the moving
//! things drawn again for every picture in pencil on a sheet of tracing paper laid over it
//! (`Sheet::Tracing`). The kit's painter lays the strokes into one texture: the ground's graphite in its
//! red channel, the tracing sheet's in its green (painted over the ground, so a mark on the tracing paper
//! hides what is under it); the camera's shader (`camera.wgsl`) puts the paper's tooth and the tracing
//! paper's frosting back under them.
//!
//! Everything is in pixels. A line wanders a little off true, presses unevenly, runs past its ends as a
//! hand's does, and is drawn a little differently on each new sheet (the drawing "boils"); the setting,
//! drawn once, never boils.

use toy_kit::paint::Painter;

/// Which sheet a stroke goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Ground,
    Tracing,
}

/// A small, fast, seeded random source (so a sheet is the same drawing however often it's drawn).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// The hand that draws one sheet.
pub struct Pencil<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub sheet: Sheet,
    /// pixels a point
    pub ppp: f64,
    /// how unsteady the hand is (points of wander)
    pub wobble: f64,
    /// how hard it presses (1 full)
    pub touch: f64,
    /// where the sheet lies on the background this picture (the tracing paper's registration), pixels
    pub shift: [f64; 2],
    /// 0 a draughtsman's even line; 1 a child's pencil pressed hard: the line swelling where it presses,
    /// thinning where it lifts, trembling, now and then skipping on the paper's tooth (`scrawl`)
    pub hand: f64,
}

impl<'a> Pencil<'a> {
    pub fn new(painter: &'a mut Painter, sheet: Sheet, ppp: f64, seed: u64) -> Pencil<'a> {
        Pencil {
            painter,
            rng: Rng::new(seed),
            sheet,
            ppp,
            wobble: 0.5,
            touch: 1.0,
            shift: [0.0; 2],
            hand: 0.0,
        }
    }

    fn ink(&self, a: f64) -> [f32; 4] {
        let a = a.clamp(0.0, 1.0) as f32;
        // (premultiplied: the darkness in its own channel and in alpha)
        match self.sheet {
            Sheet::Ground => [a, 0.0, 0.0, a],
            Sheet::Tracing => [0.0, a, 0.0, a],
        }
    }

    /// A round dab of graphite (a dot, a smudge), radius in points.
    pub fn dab(&mut self, c: [f64; 2], r: f64, dark: f64) {
        let soft = (0.6 * self.ppp.sqrt()) as f32;
        let col = self.ink(dark * self.touch);
        self.painter.shapes_over.push(toy_kit::paint::Shape {
            a: [(c[0] + self.shift[0]) as f32, (c[1] + self.shift[1]) as f32],
            b: [(c[0] + self.shift[0]) as f32, (c[1] + self.shift[1]) as f32],
            r: (r * self.ppp) as f32,
            ring: 0.0,
            soft,
            _pad: 0.0,
            color: col,
        });
    }

    /// One stroke from `a` to `b` (pixels), `weight` points wide (about), darkness `dark`: broken into
    /// short pieces that drift off the true line and press unevenly.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        if self.hand > 0.0 {
            self.path(&[a, b], weight, dark);
            return;
        }
        let dark = dark * self.touch;
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]);
        if !(0.3..1e5).contains(&len) || dark < 0.004 {
            return;
        }
        let n = [-d[1] / len, d[0] / len];
        let w = self.wobble * self.ppp * 0.6;
        let pieces = (len / (55.0 * self.ppp)).ceil().clamp(1.0, 24.0) as usize;
        let bow = self.rng.signed() * w * (len / (60.0 * self.ppp)).min(2.5);
        let r = (0.5 * self.ppp * weight).max(0.55) as f32;
        let soft = (0.55 * self.ppp.sqrt()) as f32;
        let mut last = a;
        let mut press = 0.75 + 0.25 * self.rng.unit();
        for k in 1..=pieces {
            let u = k as f64 / pieces as f64;
            let off = if k == pieces {
                0.0
            } else {
                bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.35
            };
            let p = [a[0] + d[0] * u + n[0] * off, a[1] + d[1] * u + n[1] * off];
            press = (press + self.rng.signed() * 0.12).clamp(0.55, 1.0);
            let col = self.ink(dark * press);
            self.painter.shapes_over.push(toy_kit::paint::Shape {
                a: [
                    (last[0] + self.shift[0]) as f32,
                    (last[1] + self.shift[1]) as f32,
                ],
                b: [(p[0] + self.shift[0]) as f32, (p[1] + self.shift[1]) as f32],
                r,
                ring: 0.0,
                soft,
                _pad: 0.0,
                color: col,
            });
            last = p;
        }
    }

    /// A line with a draughtsman's slight run past each end.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let over = self.ppp * (0.5 + 1.5 * self.rng.unit()) * weight.min(1.2);
        let e = [d[0] / len * over, d[1] / len * over];
        let a2 = [a[0] - e[0] * self.rng.unit(), a[1] - e[1] * self.rng.unit()];
        let b2 = [b[0] + e[0], b[1] + e[1]];
        self.stroke(a2, b2, weight, dark);
    }

    /// A polyline (with a child's hand, one stroke of the pencil from end to end).
    pub fn path(&mut self, pts: &[[f64; 2]], weight: f64, dark: f64) {
        if self.hand > 0.0 {
            self.scrawl(pts, weight, dark);
            return;
        }
        for w in pts.windows(2) {
            self.stroke(w[0], w[1], weight, dark);
        }
    }

    /// One stroke of a pencil pressed by a hand along `pts`: cut into short pieces that tremble off the
    /// path, its width and darkness following the pressure (hardest a little after it starts, lifting to a
    /// point at the end), the point skipping on the paper now and then.
    fn scrawl(&mut self, pts: &[[f64; 2]], weight: f64, dark: f64) {
        let dark = dark * self.touch;
        let total: f64 = pts
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
            .sum();
        if !(0.3..1e5).contains(&total) || dark < 0.004 {
            return;
        }
        let hand = self.hand.clamp(0.0, 1.0);
        let step = 4.5 * self.ppp;
        let tremble = self.wobble * self.ppp * 0.6 * (0.35 + 0.5 * hand);
        let r0 = (0.5 * self.ppp * weight).max(0.55);
        let soft = (0.55 * self.ppp.sqrt()) as f32;
        let peak = 0.15 + 0.3 * self.rng.unit();
        // the pressure wanders slowly along the stroke, as a hand's does: two slow waves of their own
        // phase and pace, so one stretch bites deep and dark and the next barely grazes the paper
        let (f1, f2) = (2.0 + 3.0 * self.rng.unit(), 5.0 + 6.0 * self.rng.unit());
        let (ph1, ph2) = (self.rng.unit() * 6.3, self.rng.unit() * 6.3);
        let mut press;
        let mut off = 0.0;
        let mut gone = 0.0;
        let mut last = pts[0];
        for w in pts.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let len = d[0].hypot(d[1]);
            if len < 1e-6 {
                continue;
            }
            let nrm = [-d[1] / len, d[0] / len];
            let pieces = (len / step).ceil().clamp(1.0, 40.0) as usize;
            for k in 1..=pieces {
                let u = k as f64 / pieces as f64;
                off = off * 0.75 + self.rng.signed() * tremble * 0.6;
                let p = [
                    w[0][0] + d[0] * u + nrm[0] * off,
                    w[0][1] + d[1] * u + nrm[1] * off,
                ];
                let um = (gone + len * (k as f64 - 0.5) / pieces as f64) / total;
                let wave = 0.5 * (um * f1 + ph1).sin() + 0.3 * (um * f2 + ph2).sin();
                press = (0.7 + 0.42 * wave * hand + self.rng.signed() * 0.02).clamp(0.3, 1.0);
                let env = if um < peak {
                    0.4 + 0.6 * (um / peak).sqrt()
                } else {
                    1.0 - 0.65 * ((um - peak) / (1.0 - peak)).powi(2)
                };
                let swell = 1.0 + hand * (press * env * 1.35 - 0.9);
                let skip = if self.rng.unit() < 0.012 * hand {
                    0.45
                } else {
                    1.0
                };
                let col = self.ink(dark * press * (1.0 - hand * 0.4 * (1.0 - env)) * skip);
                self.painter.shapes_over.push(toy_kit::paint::Shape {
                    a: [
                        (last[0] + self.shift[0]) as f32,
                        (last[1] + self.shift[1]) as f32,
                    ],
                    b: [(p[0] + self.shift[0]) as f32, (p[1] + self.shift[1]) as f32],
                    r: (r0 * swell).max(0.5) as f32,
                    ring: 0.0,
                    soft,
                    _pad: 0.0,
                    color: col,
                });
                last = p;
            }
            gone += len;
        }
    }

    /// A groove cut in the stone, drawn as a draughtsman draws one: its floor rubbed grey, its shadowed
    /// wall a firm dark line with the shadow spilling into the cut, its lit wall a fainter one, the lip on
    /// the lit side lifted back out with the eraser where the light catches it, and a little crumbling.
    pub fn groove(&mut self, a: [f64; 2], b: [f64; 2], width: f64, dark: f64) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        // the light comes from the top left: the wall facing away from it is in shadow
        let n = [-d[1] / len, d[0] / len];
        let lit = if n[0] + n[1] > 0.0 { 1.0 } else { -1.0 };
        let off = width * self.ppp * 0.5;
        let sh = [n[0] * off * lit, n[1] * off * lit];
        let along = |u: [f64; 2], k: f64| [u[0] + sh[0] * k, u[1] + sh[1] * k];
        // the floor of the cut, grey with the dirt of centuries
        self.rub_line(a, b, width * 0.95, dark * 0.42);
        self.rub_line(along(a, 0.35), along(b, 0.35), width * 0.5, dark * 0.5);
        self.line(along(a, 0.75), along(b, 0.75), 1.5, dark);
        self.line(along(a, -0.7), along(b, -0.7), 0.6, dark * 0.35);
        if self.sheet == Sheet::Ground {
            // the lit lip: the eraser drawn along it
            self.lift(along(a, -1.3), along(b, -1.3), width * 0.35, 0.85 * dark);
            self.lift(along(a, 1.5), along(b, 1.5), 0.6, 0.35 * dark);
        }
        // nicks along the lip
        let nicks = (len / (30.0 * self.ppp)) as usize;
        for _ in 0..nicks {
            let u = self.rng.unit();
            let p = [a[0] + d[0] * u + sh[0] * 1.6, a[1] + d[1] * u + sh[1] * 1.6];
            let q = [
                p[0] + d[0] / len * self.ppp * 2.5 + sh[0] * 0.5,
                p[1] + d[1] / len * self.ppp * 2.5 + sh[1] * 0.5,
            ];
            self.stroke(p, q, 0.6, dark * 0.5);
        }
    }

    /// A mark drawn as a hand draws one it cares about: a light first go a hair off the line, then the
    /// line itself pressed hard over it, and the graphite smeared a little where the side of the hand
    /// dragged across it (down and to the right).
    pub fn layered(&mut self, pts: &[[f64; 2]], weight: f64, dark: f64) {
        if pts.len() < 2 {
            return;
        }
        let smear = [1.8 * self.ppp, 2.6 * self.ppp];
        for w in pts.windows(2).step_by(2) {
            self.rub_line(
                [w[0][0] + smear[0], w[0][1] + smear[1]],
                [w[1][0] + smear[0], w[1][1] + smear[1]],
                weight * 2.6,
                dark * 0.11,
            );
        }
        let o = [
            self.rng.signed() * 1.6 * self.ppp,
            self.rng.signed() * 1.6 * self.ppp,
        ];
        let first: Vec<[f64; 2]> = pts.iter().map(|q| [q[0] + o[0], q[1] + o[1]]).collect();
        self.path(&first, weight * 0.45, dark * 0.5);
        self.path(pts, weight, dark);
    }

    /// Graphite rubbed in with a stump or a fingertip along `a`..`b`: a soft broad smear with no line in
    /// it, `r` points across.
    pub fn rub_line(&mut self, a: [f64; 2], b: [f64; 2], r: f64, dark: f64) {
        let col = self.ink(dark * self.touch);
        let r = r * self.ppp;
        self.painter.shapes_over.push(toy_kit::paint::Shape {
            a: [(a[0] + self.shift[0]) as f32, (a[1] + self.shift[1]) as f32],
            b: [(b[0] + self.shift[0]) as f32, (b[1] + self.shift[1]) as f32],
            r: (r * 0.5) as f32,
            ring: 0.0,
            soft: (r * 0.45).max(1.0) as f32,
            _pad: 0.0,
            color: col,
        });
    }

    /// A smudge of rubbed graphite, `r` points round.
    pub fn rub(&mut self, c: [f64; 2], r: f64, dark: f64) {
        self.rub_line(c, c, r, dark);
    }

    /// The eraser drawn along `a`..`b`, `r` points wide: lifts `amount` of the graphite back off the
    /// paper (a highlight, a polished place).
    pub fn lift(&mut self, a: [f64; 2], b: [f64; 2], r: f64, amount: f64) {
        let r = r * self.ppp;
        self.painter.shapes_over.push(toy_kit::paint::Shape {
            a: [(a[0] + self.shift[0]) as f32, (a[1] + self.shift[1]) as f32],
            b: [(b[0] + self.shift[0]) as f32, (b[1] + self.shift[1]) as f32],
            r: (r * 0.5) as f32,
            ring: 0.0,
            soft: (r * 0.4).max(0.8) as f32,
            _pad: 0.0,
            color: [0.0, 0.0, 0.0, amount.clamp(0.0, 1.0) as f32],
        });
    }

    /// Where the tracing sheet lies close over a moving part: its frosted face shows there as a milky
    /// patch with an edge (`camera.wgsl` reads it from the blue channel). A rough patch along `a`..`b`,
    /// `r` pixels round, its outline nicked as a hand tears or trims paper (`seed` keeps its shape).
    pub fn frost(&mut self, a: [f64; 2], b: [f64; 2], r: f64, seed: u64) {
        if self.sheet != Sheet::Tracing {
            return;
        }
        let mut q = Rng::new(seed ^ 0xF205);
        let soft = (1.6 * self.ppp) as f32;
        let put = |c0: [f64; 2], c1: [f64; 2], rr: f64, painter: &mut Painter| {
            painter.shapes_add.push(toy_kit::paint::Shape {
                a: [
                    (c0[0] + self.shift[0]) as f32,
                    (c0[1] + self.shift[1]) as f32,
                ],
                b: [
                    (c1[0] + self.shift[0]) as f32,
                    (c1[1] + self.shift[1]) as f32,
                ],
                r: rr as f32,
                ring: 0.0,
                soft,
                _pad: 0.0,
                color: [0.0, 0.0, 1.0, 0.0],
            });
        };
        put(a, b, r * 0.92, &mut *self.painter);
        let d = [b[0] - a[0], b[1] - a[1]];
        for k in 0..5 {
            let u = k as f64 / 4.0;
            let ang = q.unit() * std::f64::consts::TAU;
            let o = r * (0.3 + 0.2 * q.unit());
            let c = [
                a[0] + d[0] * u + o * ang.cos(),
                a[1] + d[1] * u + o * ang.sin(),
            ];
            let rr = r * (0.62 + 0.14 * q.unit());
            put(c, c, rr, &mut *self.painter);
        }
    }

    /// Points round a freehand ellipse (pixels), starting somewhere and overrunning a little.
    pub fn ring_pts(&mut self, c: [f64; 2], r: [f64; 2], over: f64) -> Vec<[f64; 2]> {
        let n = ((r[0].max(r[1])) / (1.1 * self.ppp)).clamp(24.0, 96.0) as usize;
        let start = self.rng.unit() * std::f64::consts::TAU;
        let wob = self.rng.signed() * 0.05;
        (0..=n)
            .map(|k| {
                let a = start + k as f64 / n as f64 * std::f64::consts::TAU * (1.0 + over);
                let s = 1.0 + wob * (2.0 * a).sin();
                [c[0] + r[0] * s * a.cos(), c[1] + r[1] * s * a.sin()]
            })
            .collect()
    }

    /// A circle drawn freehand: a ring of graphite, gone round twice a hair apart, and the short overrun
    /// where the hand closed it.
    pub fn circle(&mut self, c: [f64; 2], r: f64, weight: f64, dark: f64) {
        if self.hand > 0.0 {
            // a child's ring: one loop, a little lopsided, closing past where it began
            let pts = self.ring_pts(c, [r * 1.05, r * 0.95], 0.12);
            self.scrawl(&pts, weight, dark);
            return;
        }
        let soft = (0.55 * self.ppp.sqrt()) as f32;
        let w = (0.5 * self.ppp * weight).max(0.55);
        for k in 0..2 {
            let j = [
                self.rng.signed() * 0.6 * self.ppp,
                self.rng.signed() * 0.6 * self.ppp,
            ];
            let rr = r * (1.0 + 0.025 * self.rng.signed());
            let col = self.ink(dark * self.touch * if k == 0 { 0.85 } else { 0.45 });
            let at = [
                (c[0] + j[0] + self.shift[0]) as f32,
                (c[1] + j[1] + self.shift[1]) as f32,
            ];
            self.painter.shapes_over.push(toy_kit::paint::Shape {
                a: at,
                b: at,
                r: rr as f32,
                ring: w as f32,
                soft,
                _pad: 0.0,
                color: col,
            });
        }
        let a = self.rng.unit() * std::f64::consts::TAU;
        let p0 = [c[0] + r * a.cos(), c[1] + r * a.sin()];
        let p1 = [
            c[0] + r * 1.06 * (a + 0.35).cos(),
            c[1] + r * 1.06 * (a + 0.35).sin(),
        ];
        self.stroke(p0, p1, weight * 0.8, dark * 0.5);
    }

    /// A groove cut round in a circle, as the straight ones are, a short cut at a time.
    pub fn groove_circle(&mut self, c: [f64; 2], r: f64, width: f64, dark: f64) {
        let n = 40;
        let at = |k: usize| {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        };
        for k in 0..n {
            self.groove(at(k), at(k + 1), width, dark);
        }
    }

    /// Hatching across a region: parallel strokes at `angle`, `gap` points apart, inside the box `lo..hi`
    /// (pixels) where `inside` holds; darkness from `dark` at each stroke's middle.
    #[allow(clippy::too_many_arguments)] // a hatch is all of these at once, as a draughtsman sets them
    pub fn hatch(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        angle: f64,
        gap: f64,
        weight: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
        dark: &dyn Fn([f64; 2]) -> f64,
    ) {
        let keep_hand = self.hand;
        self.hand = 0.0;
        let gap = (gap * self.ppp).max(1.5);
        let dir = [angle.cos(), angle.sin()];
        let nrm = [-dir[1], dir[0]];
        let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
        let half = (hi[0] - lo[0]).hypot(hi[1] - lo[1]) * 0.5;
        let step = (2.5 * self.ppp).max(2.0);
        let lines = ((2.0 * half) / gap).ceil().min(600.0) as i64;
        let start = self.rng.unit() * gap;
        for i in 0..lines {
            let o = -half + start + i as f64 * gap + self.rng.signed() * gap * 0.12;
            let base = [c[0] + nrm[0] * o, c[1] + nrm[1] * o];
            let mut run: Option<[f64; 2]> = None;
            let mut t = -half;
            while t <= half + step {
                let p = [base[0] + dir[0] * t, base[1] + dir[1] * t];
                let inb = p[0] >= lo[0] && p[0] <= hi[0] && p[1] >= lo[1] && p[1] <= hi[1];
                let isin = inb && t <= half && inside(p);
                match (run, isin) {
                    (None, true) => run = Some(p),
                    (Some(s), false) => {
                        let dk = dark([(s[0] + p[0]) * 0.5, (s[1] + p[1]) * 0.5]);
                        if dk > 0.01 {
                            self.stroke(s, p, weight, dk);
                        }
                        run = None;
                    }
                    _ => {}
                }
                t += step;
            }
        }
        self.hand = keep_hand;
    }
}
