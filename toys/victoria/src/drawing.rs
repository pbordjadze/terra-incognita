//! One drawing: the animators' positions of the flowers and beetles at this instant, inked and painted onto
//! three cels and laid in order (cel.rs). The lowest cel holds the water's effects (the flowers' reflections,
//! painted without ink as the effects department did, and the rings on the water); the middle one the
//! flowers; the top one the beetles and the scent. Each cel is a little grey, so what lies under two of them
//! is painted a step lighter to come out the same (the paint lab made each colour in shades for its level);
//! here the lower cels' paints are darkened by the cels over them instead.

use crate::cel::Sheet;
use crate::flower::{self, Petal};
use crate::life::{Beetle, Coat, Doing, Flower, Life, Stage, RINGS};
use crate::scene::{mix, paints, Cam, Paint, SLOTS};

/// What a cel's grey takes from what lies under it.
const CEL: f32 = 0.978;

/// A ring spreading on the water: where, and how old (seconds).
#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    pub x: f32,
    pub z: f32,
    pub age: f32,
    pub size: f32,
    /// how heavy its line is (1 for the lily's own rings; a finger's drop is drawn bolder)
    pub ink: f32,
}

/// A gold sparkle at the edge of a fill: where (pixels), how old (seconds), how big.
#[derive(Clone, Copy, Debug)]
pub struct Sparkle {
    pub at: [f32; 2],
    pub age: f32,
    pub size: f32,
}

pub const SPARKLE_S: f32 = 0.6;
pub const RIPPLE_S: f32 = 2.4;

/// What the drawing needs besides the lilies.
pub struct Scene<'a> {
    pub cam: Cam,
    pub life: &'a Life,
    /// The dissolve's weights for dusk, night and dawn.
    pub light: [f32; 3],
    /// Which drawing this is (twelve a second).
    pub n: i64,
    pub ppp: f32,
    pub ripples: &'a [Ripple],
    pub sparkles: &'a [Sparkle],
    /// The pads, so a ring on the water stops at a pad's rim.
    pub pads: &'a [crate::scene::Pad],
}

impl Scene<'_> {
    fn paint(&self, p: &Paint, level: u32) -> [f32; 3] {
        let [a, b, c] = self.light;
        let mut col = [0.0; 3];
        for k in 0..3 {
            col[k] = p.dusk[k] * a + p.night[k] * b + p.dawn[k] * c;
        }
        let shade = CEL.powi(2 - level as i32);
        [col[0] * shade, col[1] * shade, col[2] * shade]
    }

    /// The ink's half-width, pixels, for a line of `len_px` (the inkers' pen, finer on small drawings).
    fn pen(&self, len_px: f32) -> f32 {
        (0.45 + len_px * 0.0085).clamp(0.45, 1.35) * self.ppp / 3.0 * 1.6
    }

    pub fn draw(&self, sheet: &mut Sheet) {
        sheet.clear();
        let life = self.life;
        // far to near
        let mut order: Vec<usize> = (0..life.flowers.len())
            .filter(|&i| life.flowers[i].shown())
            .collect();
        order.sort_by(|&a, &b| {
            SLOTS[life.flowers[b].slot]
                .z
                .total_cmp(&SLOTS[life.flowers[a].slot].z)
        });
        let built: Vec<(usize, Vec<Petal>)> = order
            .iter()
            .map(|&i| {
                let f = &life.flowers[i];
                let c = life.centre(i);
                let detail = (0.16 * self.cam.scale(c[2]) / 10.0).clamp(3.0, 9.0) as usize;
                (i, flower::petals(f, c, detail))
            })
            .collect();
        // the lowest cel: reflections and rings
        for (i, petals) in &built {
            let c = life.centre(*i);
            self.collar(sheet, &life.flowers[*i], c, petals);
            self.reflection(sheet, &life.flowers[*i], c, petals);
        }
        for r in self.ripples {
            self.ripple(sheet, r);
        }
        // the middle cel: the flowers
        for (i, petals) in &built {
            self.flower(sheet, &life.flowers[*i], life.centre(*i), petals);
        }
        // the top cel: scent and beetles
        for &i in &order {
            self.scent(sheet, i);
        }
        let mut bugs: Vec<&Beetle> = life
            .beetles
            .iter()
            .filter(|b| !matches!(b.doing, Doing::Inside(_)))
            .collect();
        bugs.sort_by(|a, b| b.pos[2].total_cmp(&a.pos[2]));
        for (k, b) in bugs.iter().enumerate() {
            self.beetle(sheet, b, k);
        }
        for s in self.sparkles {
            self.sparkle(sheet, s);
        }
    }

    fn coat_colour(&self, p: &Petal, coat: Coat, outward: bool, level: u32) -> Option<[f32; 3]> {
        if p.ring == 0 {
            return Some(self.paint(
                if outward {
                    &paints::SEPAL
                } else {
                    &paints::SEPAL_IN
                },
                level,
            ));
        }
        match coat {
            Coat::Bare => Some(self.paint(&paints::BARE, level)),
            Coat::White => Some(self.paint(
                if outward {
                    &paints::WHITE_SHADE
                } else {
                    &paints::WHITE
                },
                level,
            )),
            Coat::Pink => {
                let base = match p.ring {
                    1 => self.paint(&paints::BLUSH, level),
                    2 => self.paint(&paints::ROSE, level),
                    3 => mix(
                        self.paint(&paints::ROSE, level),
                        self.paint(&paints::NIGHTSHADE, level),
                        0.4,
                    ),
                    _ => self.paint(&paints::NIGHTSHADE, level),
                };
                Some(if outward {
                    mix(base, self.paint(&paints::NIGHTSHADE, level), 0.3)
                } else {
                    base
                })
            }
        }
    }

    fn outward(p: &Petal) -> bool {
        let m = [
            0.5 * (p.base[0] + p.tip[0]),
            0.5 * (p.base[1] + p.tip[1]),
            0.5 * (p.base[2] + p.tip[2]),
        ];
        let v = [-m[0], crate::scene::EYE - m[1], -m[2]];
        p.normal[0] * v[0] + p.normal[1] * v[1] + p.normal[2] * v[2] > 0.0
    }

    fn project_all(&self, pts: &[[f32; 3]]) -> Vec<[f32; 2]> {
        pts.iter().filter_map(|&p| self.cam.project(p)).collect()
    }

    fn flower(&self, sheet: &mut Sheet, f: &Flower, centre: [f32; 3], petals: &[Petal]) {
        let ink = self.paint(&paints::INK, 1);
        let pose = flower::pose(f);
        let heart_depth = dist_eye(centre);
        let mut heart_done = false;
        for p in petals {
            let mid = [
                0.5 * (p.base[0] + p.tip[0]),
                0.5 * (p.base[1] + p.tip[1]),
                0.5 * (p.base[2] + p.tip[2]),
            ];
            if !heart_done && dist_eye(mid) < heart_depth {
                self.heart(sheet, f, centre, pose.lean[4], pose.size);
                heart_done = true;
            }
            let clipped = above_water(&p.outline);
            if clipped.len() < 3 {
                continue;
            }
            let pts = self.project_all(&clipped);
            if pts.len() < 3 {
                continue;
            }
            let out = Self::outward(p);
            let w = f.petals[p.k];
            let base = self.cam.project(p.base).unwrap_or(pts[0]);
            let reach = pts
                .iter()
                .map(|q| (q[0] - base[0]).hypot(q[1] - base[1]))
                .fold(0.0, f32::max)
                + 3.0;
            if w.flood >= 1.0 {
                if let Some(c) = self.coat_colour(p, w.over, out, 1) {
                    sheet.fill(&pts, c, None);
                }
            } else {
                if let Some(c) = self.coat_colour(p, w.under, out, 1) {
                    sheet.fill(&pts, c, None);
                }
                if let Some(c) = self.coat_colour(p, w.over, out, 1) {
                    sheet.fill(&pts, c, Some((base, w.flood.max(0.0) * reach)));
                }
            }
            let len_px = reach;
            // a petal still waiting for its paint wears the template's pale outline, thinner
            let bare =
                p.ring > 0 && (w.over == Coat::Bare || (w.under == Coat::Bare && w.flood < 0.4));
            let ink = if bare {
                self.paint(&paints::OUTLINE, 1)
            } else {
                ink
            };
            let hw = self.pen(len_px) * if bare { 0.6 } else { 1.0 };
            let n = pts.len();
            let seed = p.k as f32 * 1.3 + f.seed * 20.0;
            sheet.ink(&pts, true, ink, &|i| {
                // the pen swells on the long sides and thins toward the petal's point
                let u = i as f32 / n as f32;
                let tip = 1.0 - 0.45 * (-((u - 0.5) * 7.0).powi(2)).exp();
                hw * tip * (0.85 + 0.25 * (i as f32 * 0.9 + seed).sin())
            });
            if p.ring == 0 && out {
                self.prickles(sheet, &pts, hw, ink);
            }
        }
        if !heart_done {
            self.heart(sheet, f, centre, pose.lean[4], pose.size);
        }
    }

    /// The sepals' outsides are armed with prickles: short ink ticks off the outline.
    fn prickles(&self, sheet: &mut Sheet, pts: &[[f32; 2]], hw: f32, ink: [f32; 3]) {
        let n = pts.len();
        let mut m = [0.0, 0.0];
        for p in pts {
            m[0] += p[0] / n as f32;
            m[1] += p[1] / n as f32;
        }
        for i in (1..n).step_by(2) {
            let p = pts[i];
            let d = [p[0] - m[0], p[1] - m[1]];
            let l = d[0].hypot(d[1]).max(1e-3);
            let t = [p[0] + d[0] / l * hw * 3.2, p[1] + d[1] / l * hw * 3.2];
            sheet.ink(&[p, t], false, ink, &|k| {
                if k == 0 {
                    hw * 0.8
                } else {
                    hw * 0.25
                }
            });
        }
    }

    /// The flower's heart: the ring of stamens, cream, and on the second night the plum staminodes round it.
    fn heart(&self, sheet: &mut Sheet, f: &Flower, c: [f32; 3], inner_lean: f32, size: f32) {
        if inner_lean < 0.26 || c[1] < -0.01 {
            return;
        }
        let r = 0.048 * size * (inner_lean / 0.4).min(1.0);
        let ring: Vec<[f32; 3]> = (0..14)
            .map(|i| {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                [c[0] + r * a.cos(), c[1] + 0.035, c[2] + r * a.sin()]
            })
            .collect();
        let pts = self.project_all(&ring);
        if pts.len() < 3 {
            return;
        }
        let pink = matches!(f.stage, Stage::Opening2 | Stage::Pink | Stage::Sinking)
            && f.petals[RINGS[0] + 1].over == Coat::Pink;
        let col = if pink {
            self.paint(&paints::NIGHTSHADE, 1)
        } else {
            self.paint(&paints::STAMEN, 1)
        };
        sheet.fill(&pts, col, None);
        let hw = self.pen(r * self.cam.scale(c[2]) * 2.0) * 0.8;
        sheet.ink(&pts, true, self.paint(&paints::INK, 1), &|_| hw);
        // the chamber's mouth, a dark ink spot where the beetles go in
        let mouth: Vec<[f32; 3]> = (0..8)
            .map(|i| {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                [
                    c[0] + 0.3 * r * a.cos(),
                    c[1] + 0.036,
                    c[2] + 0.3 * r * a.sin(),
                ]
            })
            .collect();
        let m = self.project_all(&mouth);
        sheet.fill(&m, self.paint(&paints::INK, 1), None);
    }

    /// The flower's reflection, painted by the effects department on the lowest cel without ink: the
    /// flower's mirrored shape cut into a few wavering bands of a darker paint, wider near the flower and
    /// broken further down, stopping where a pad lies on the water.
    /// The flower's paint, averaged over its painted petals: the colour its reflection takes.
    fn tint(&self, f: &Flower, petals: &[Petal]) -> Option<[f32; 3]> {
        let mut tint = [0.0f32; 3];
        let mut count = 0.0;
        for p in petals {
            let w = f.petals[p.k];
            let coat = if w.flood > 0.5 { w.over } else { w.under };
            if coat == Coat::Bare && p.ring > 0 {
                continue;
            }
            if let Some(c) = self.coat_colour(p, coat, Self::outward(p), 0) {
                for k in 0..3 {
                    tint[k] += c[k];
                }
                count += 1.0;
            }
        }
        (count > 0.0).then(|| [tint[0] / count, tint[1] / count, tint[2] / count])
    }

    fn reflection(&self, sheet: &mut Sheet, f: &Flower, c: [f32; 3], petals: &[Petal]) {
        let Some(tint) = self.tint(f, petals) else {
            return;
        };
        // the flower's own colour, dimmed by the water, sinking into the night water as it goes down
        let dark = [tint[0] * 0.9, tint[1] * 0.88, tint[2] * 0.9];
        let deep = [0.035, 0.025, 0.06];
        // the flower's own height and width on screen, upright: the reflection hangs from the collar's
        // front edge, as long as the flower is tall, narrowing and breaking as it goes down
        let (mut lo, mut hi, mut left, mut right) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for p in petals {
            for q in self.project_all(&above_water(&p.outline)) {
                lo = lo.min(q[1]);
                hi = hi.max(q[1]);
                left = left.min(q[0]);
                right = right.max(q[0]);
            }
        }
        if hi <= lo || right <= left {
            return;
        }
        let rad = reach(c, petals) * 1.08;
        let Some(front) = self.cam.project([c[0], 0.0, c[2] - rad]) else {
            return;
        };
        let Some(mid_w) = self.cam.project([c[0], 0.0, c[2]]) else {
            return;
        };
        let top = front[1] - (front[1] - mid_w[1]) * 0.35;
        let cx = 0.5 * (left + right);
        let width = right - left;
        let height = (hi - lo).max(0.4 * width) * 0.85;
        let base = (height / 11.0).max(3.0 * self.ppp / 1.5);
        let phase = self.n as f32 * 0.5 + f.seed * 10.0;
        // the water moves: the strokes are redrawn a little differently every third drawing
        let tick = (self.n / 3) as f32;
        let mut y = top;
        let mut k = 0;
        while y < top + height && k < 48 {
            let r = hash(k as f32 * 1.7 + f.seed * 50.0 + tick * 0.37);
            let band = base * (0.45 + 0.9 * r);
            let depth = (y - top) / height;
            if k < 2 || r > depth * 0.6 {
                let mid = y + band * 0.5;
                let sway =
                    (mid * 0.05 / self.ppp + phase + k as f32).sin() * base * (0.3 + 1.4 * depth);
                let col = mix(dark, deep, 0.1 + 0.7 * depth.min(1.0));
                let half = 0.5 * width * (0.95 - 0.6 * depth);
                // loose strokes of uneven length laid along the line, the water showing between
                let mut x = cx - half * (0.8 + 0.4 * hash(k as f32 + tick)) + sway;
                let end = cx + half * (0.8 + 0.4 * hash(k as f32 * 2.3 + tick)) + sway;
                let mut j = 0;
                while x < end && j < 5 {
                    let g = hash(k as f32 * 3.1 + j as f32 * 1.9 + f.seed * 7.0 + tick);
                    let len = (end - x).min(half * (0.35 + 1.2 * g));
                    if g > 0.18 || k < 2 {
                        let lift = (g - 0.5) * band * 0.5;
                        self.band(
                            sheet,
                            [x, x + len],
                            mid + lift,
                            band * (0.12 + 0.14 * g),
                            col,
                        );
                    }
                    x += len + half * 0.08 * (0.3 + depth) * (1.0 + g);
                    j += 1;
                }
            }
            y += band;
            k += 1;
        }
    }

    /// Where the flower meets the water: a dark wet collar round its base, and a ring of light on it.
    fn collar(&self, sheet: &mut Sheet, f: &Flower, c: [f32; 3], petals: &[Petal]) {
        if !f.shown() || c[1] < -0.02 {
            return;
        }
        let rad = reach(c, petals) * 1.08;
        if rad <= 0.0 {
            return;
        }
        // barely darker than the water round it: wet shade, not a dish
        let shadow = [0.028, 0.02, 0.048];
        let ring: Vec<[f32; 2]> = (0..32)
            .filter_map(|i| {
                let a = i as f32 / 32.0 * std::f32::consts::TAU;
                self.cam
                    .project([c[0] + rad * a.cos(), 0.0, c[2] + rad * a.sin()])
            })
            .collect();
        if ring.len() > 8 {
            sheet.fill(&ring, shadow, None);
        }
        self.ring(sheet, [c[0], c[2]], rad * 1.12, 0.45, f.seed, 1.0);
    }

    /// One band of paint on the water from x0 to x1 at y, broken where a pad lies.
    fn band(&self, sheet: &mut Sheet, x: [f32; 2], y: f32, hw: f32, col: [f32; 3]) {
        let steps = (((x[1] - x[0]) / (6.0 * self.ppp)).ceil() as usize).clamp(1, 64);
        let on_pad = |q: [f32; 2]| {
            self.cam.water(q).is_some_and(|w| {
                self.pads
                    .iter()
                    .any(|p| (w[0] - p.x).hypot(w[1] - p.z) < p.r + 0.02)
            })
        };
        let mut start: Option<f32> = None;
        for i in 0..=steps {
            let xi = x[0] + (x[1] - x[0]) * i as f32 / steps as f32;
            let free = i < steps && !on_pad([xi, y]);
            match (start, free) {
                (None, true) => start = Some(xi),
                (Some(s), false) => {
                    if xi - s > hw * 2.0 {
                        sheet.fill(&lens(s, xi, y, hw), col, None);
                    }
                    start = None;
                }
                _ => {}
            }
        }
    }

    fn ripple(&self, sheet: &mut Sheet, r: &Ripple) {
        let u = r.age / RIPPLE_S;
        if u >= 1.0 {
            return;
        }
        let rad = r.size * (0.15 + 1.1 * u.sqrt());
        self.ring(sheet, [r.x, r.z], rad, u, r.x * 7.0, r.ink);
    }

    /// A ring on the water, lying flat: an effects line, painted, not inked, fuller on its far side where
    /// it catches the sky, thinner and more broken as `u` (its age, 0..1) grows.
    fn ring(&self, sheet: &mut Sheet, at: [f32; 2], rad: f32, u: f32, seed: f32, ink: f32) {
        let Some(c) = self.cam.project([at[0], 0.0, at[1]]) else {
            return;
        };
        // drawn foreshortened as a painter would, flatter than the camera's steep look straight down
        let rx = rad * self.cam.scale(at[1]);
        let ry = rx * 0.3;
        let n = 40;
        let col = self.paint(&paints::RIPPLE, 0);
        let hw = (1.0 - u) * 1.3 * self.ppp / 3.0 * (self.cam.scale(at[1]) / 400.0).clamp(0.4, 2.0)
            + 0.3;
        // (a finger's bold rings break up less: a solid line of ink, not dashes)
        let gaps = (0.1 + u * 0.7) * if ink > 1.5 { 0.15 } else { 1.0 };
        for i in 0..n {
            let h = ((i as f32 * 12.9898 + seed * 78.233).sin() * 43758.547)
                .fract()
                .abs();
            if h < gaps {
                continue;
            }
            let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
            // screen y grows downward: the far side is the top, sin < 0
            let far = 0.5 - 0.25 * (a0.sin() + a1.sin());
            let w = ink * hw * (0.25 + 1.5 * far * far);
            let p = |a: f32| [c[0] + rx * a.cos(), c[1] + ry * a.sin()];
            sheet.ink(&[p(a0), p(a1)], false, col, &|_| w);
        }
    }

    fn scent(&self, sheet: &mut Sheet, i: usize) {
        let f = &self.life.flowers[i];
        if f.scent < 0.05 {
            return;
        }
        let c = self.life.centre(i);
        let col = self.paint(&paints::SCENT, 2);
        let phase = self.n as f32 * 0.21 + f.seed * 9.0;
        let wisps = 3;
        for j in 0..wisps {
            let jf = j as f32;
            let tall = (0.2 + 0.07 * jf) * f.scent;
            let pts: Vec<[f32; 2]> = (0..32)
                .filter_map(|k| {
                    let s = k as f32 / 31.0;
                    let sway = (s * 5.5 - phase + jf * 2.1).sin() * 0.04 * (0.4 + s);
                    self.cam.project([
                        c[0] + sway + (jf - 1.0) * 0.03,
                        c[1] + 0.08 + tall * s,
                        c[2] + 0.04 * (s * 5.0 + phase + jf).cos(),
                    ])
                })
                .collect();
            let hw = self.pen(0.2 * self.cam.scale(c[2])) * 1.7;
            let n = pts.len().max(1) as f32;
            sheet.ink(&pts, false, col, &|k| {
                let s = k as f32 / n;
                hw * (1.0 - s).max(0.15) * (s * 6.0).min(1.0)
            });
        }
    }

    fn beetle(&self, sheet: &mut Sheet, b: &Beetle, k: usize) {
        let Some(at) = self.cam.project(b.pos) else {
            return;
        };
        let ahead = [
            b.pos[0] + b.vel[0] * 0.2,
            b.pos[1] + b.vel[1] * 0.2,
            b.pos[2] + b.vel[2] * 0.2,
        ];
        let to = self.cam.project(ahead).unwrap_or([at[0], at[1] - 1.0]);
        let mut dir = [to[0] - at[0], to[1] - at[1]];
        let l = dir[0].hypot(dir[1]);
        dir = if l > 0.5 {
            [dir[0] / l, dir[1] / l]
        } else {
            [0.0, -1.0]
        };
        // drawn larger than life (a beetle is 2 cm): the cartoon's licence, so it reads on a phone
        let mut len = (0.085 * self.cam.scale(b.pos[2])).max(7.0 * self.ppp / 3.0);
        if let Doing::Diving(_, u) = b.doing {
            len *= 1.0 - 0.6 * u;
        }
        let side = [-dir[1], dir[0]];
        let ink = self.paint(&paints::INK, 2);
        let hw = self.pen(len * 2.0) * 0.8;
        let flying = matches!(b.doing, Doing::Flying(_) | Doing::Diving(..));
        let oval = |c: [f32; 2], a: f32, bw: f32, ang: f32| -> Vec<[f32; 2]> {
            let (s, co) = ang.sin_cos();
            let d = [dir[0] * co - dir[1] * s, dir[0] * s + dir[1] * co];
            let sd = [-d[1], d[0]];
            (0..12)
                .map(|i| {
                    let t = i as f32 / 12.0 * std::f32::consts::TAU;
                    [
                        c[0] + d[0] * a * t.cos() + sd[0] * bw * t.sin(),
                        c[1] + d[1] * a * t.cos() + sd[1] * bw * t.sin(),
                    ]
                })
                .collect()
        };
        if flying {
            // the wings, in the two drawings a buzz alternates between: up, then down
            let up = (self.n + k as i64) % 2 == 0;
            let spread = if up { 1.15 } else { 0.55 };
            for s in [-1.0f32, 1.0] {
                let c = [
                    at[0] + side[0] * s * len * 0.55 - dir[0] * len * 0.15,
                    at[1] + side[1] * s * len * 0.55 - dir[1] * len * 0.15,
                ];
                let w = oval(c, len * 0.62, len * 0.24, s * spread);
                sheet.fill(&w, self.paint(&paints::WING, 2), None);
                sheet.ink(&w, true, ink, &|_| hw * 0.7);
            }
        }
        // the shell: two wing-cases, parted in flight
        let part = if flying { 0.28 } else { 0.0 };
        for s in [-1.0f32, 1.0] {
            let c = [
                at[0] + side[0] * s * len * (0.17 + part * 0.4) - dir[0] * len * 0.05,
                at[1] + side[1] * s * len * (0.17 + part * 0.4) - dir[1] * len * 0.05,
            ];
            let e = oval(c, len * 0.42, len * 0.19, s * part);
            sheet.fill(&e, self.paint(&paints::SHELL, 2), None);
            // the shell's shine, a lighter paint
            let hi = oval(
                [
                    c[0] - side[0] * s * len * 0.04,
                    c[1] - side[1] * s * len * 0.04,
                ],
                len * 0.2,
                len * 0.06,
                s * part,
            );
            sheet.fill(&hi, self.paint(&paints::SHELL_HI, 2), None);
            sheet.ink(&e, true, ink, &|_| hw);
            if b.pollen {
                for q in 0..3 {
                    let qf = q as f32;
                    let p = [
                        c[0] + dir[0] * len * (0.2 - 0.17 * qf) + side[0] * s * len * 0.05 * qf,
                        c[1] + dir[1] * len * (0.2 - 0.17 * qf) + side[1] * s * len * 0.05 * qf,
                    ];
                    let d = oval(p, len * 0.06, len * 0.06, 0.0);
                    sheet.fill(&d, self.paint(&paints::POLLEN, 2), None);
                }
            }
        }
        // the head and its little horns of a pronotum
        let hc = [at[0] + dir[0] * len * 0.48, at[1] + dir[1] * len * 0.48];
        let head = oval(hc, len * 0.17, len * 0.2, 0.0);
        sheet.fill(&head, self.paint(&paints::SHELL, 2), None);
        sheet.ink(&head, true, ink, &|_| hw);
        if !flying {
            let wig = if (self.n + k as i64) % 2 == 0 {
                0.25
            } else {
                -0.25
            };
            legs(sheet, at, dir, len, wig, ink, hw);
        }
    }

    fn sparkle(&self, sheet: &mut Sheet, s: &Sparkle) {
        let u = s.age / SPARKLE_S;
        if u >= 1.0 {
            return;
        }
        // it pops, then shrinks away
        let r = s.size * (u * 5.0).min(1.0) * (1.0 - u * u);
        let rot = u * 0.6;
        let pts: Vec<[f32; 2]> = (0..8)
            .map(|i| {
                let a = i as f32 / 8.0 * std::f32::consts::TAU + rot;
                let rr = if i % 2 == 0 { r } else { r * 0.26 };
                [s.at[0] + rr * a.cos(), s.at[1] + rr * a.sin()]
            })
            .collect();
        sheet.fill(&pts, crate::scene::pot::GOLD, None);
    }
}

fn dist_eye(p: [f32; 3]) -> f32 {
    (p[0] * p[0] + (p[1] - crate::scene::EYE).powi(2) + p[2] * p[2]).sqrt()
}

/// The part of a petal's outline above the water (Sutherland-Hodgman against the water's plane).
pub fn above_water(pts: &[[f32; 3]]) -> Vec<[f32; 3]> {
    const Y: f32 = 0.002;
    let n = pts.len();
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let ia = a[1] >= Y;
        let ib = b[1] >= Y;
        if ia {
            out.push(a);
        }
        if ia != ib {
            let t = (Y - a[1]) / (b[1] - a[1]);
            out.push([a[0] + (b[0] - a[0]) * t, Y, a[2] + (b[2] - a[2]) * t]);
        }
    }
    out
}

/// A crawling beetle's legs, three a side, scrabbling (they change with each drawing: `wig`).
fn legs(
    sheet: &mut Sheet,
    at: [f32; 2],
    dir: [f32; 2],
    len: f32,
    wig: f32,
    ink: [f32; 3],
    hw: f32,
) {
    let side = [-dir[1], dir[0]];
    for s in [-1.0f32, 1.0] {
        for j in 0..3 {
            let jf = j as f32 - 1.0;
            let a = [
                at[0] + dir[0] * len * 0.15 * jf,
                at[1] + dir[1] * len * 0.15 * jf,
            ];
            let reach = len * 0.42;
            let ang = jf * 0.6 + wig * s;
            let e = [
                a[0] + (side[0] * s + dir[0] * ang) * reach,
                a[1] + (side[1] * s + dir[1] * ang) * reach,
            ];
            sheet.ink(&[a, e], false, ink, &|_| hw * 0.6);
        }
    }
}

fn hash(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43758.547).fract().abs()
}

/// A long thin lens of paint from x0 to x1 at y, `hw` its half-height: a brush's stroke across the water,
/// tapering at both ends.
/// How far the flower's sepals reach from its centre, across the water.
fn reach(c: [f32; 3], petals: &[Petal]) -> f32 {
    petals
        .iter()
        .filter(|p| p.ring == 0)
        .map(|p| (p.tip[0] - c[0]).hypot(p.tip[2] - c[2]))
        .fold(0.0, f32::max)
}

fn lens(x0: f32, x1: f32, y: f32, hw: f32) -> Vec<[f32; 2]> {
    let n = 10;
    let mut out = Vec::with_capacity(2 * n + 2);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let h = hw * (std::f32::consts::PI * t).sin().max(0.0).powf(1.2);
        out.push([x0 + (x1 - x0) * t, y - h]);
    }
    for i in (0..=n).rev() {
        let t = i as f32 / n as f32;
        let h = hw * (std::f32::consts::PI * t).sin().max(0.0).powf(1.2) * 0.8;
        out.push([x0 + (x1 - x0) * t, y + h]);
    }
    out
}
