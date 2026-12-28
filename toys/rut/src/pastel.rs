//! The drawing, in colour pastel on dark card, as McLaren drew *A Phantasy*: soft-edged chiaroscuro and
//! broken texture, which he found the chain of mixes suits best (*Norman McLaren on the creative
//! process*). Every mark is a pastel stroke: a stick dragged so it leaves a few rough, overlapping lines
//! (`Chalk::stroke`), never a hard edge.
//!
//! The glen floor is drawn once (`ground`) and kept; what moves is drawn again for every state of the
//! drawing (`stag`, `puff`, `hind`), as McLaren changed only the part of interest between two mixes.
//! The light is the October sun low over the glen, from across the line between the players (−v), so the
//! long shadows fall the same way for both and show the legs at work.

use crate::duel::{Puff, Rng, Stag};
use toy_kit::paint::{pm, Painter};
use toy_kit::seats::{Seat, Seats};

/// Where the glen floor (m) is on the screen.
#[derive(Clone, Copy, Debug)]
pub struct View {
    seat: Seat,
    /// points a metre, pixels a point
    pub s: f64,
    pub ppp: f64,
}

impl View {
    pub fn new(seats: &Seats, ppp: f64) -> View {
        let seat = *seats.seat(0);
        let [across, depth] = seat.size();
        let s = (across / 5.6).min(depth / 6.6).max(1.0);
        View {
            seat,
            s,
            ppp: if ppp.is_finite() { ppp.max(0.5) } else { 1.0 },
        }
    }

    /// A place on the floor (v, u) on the screen, points.
    pub fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let [across, depth] = self.seat.size();
        self.seat
            .to_screen([across * 0.5 + w[0] * self.s, depth + w[1] * self.s])
    }

    pub fn px(&self, w: [f64; 2]) -> [f32; 2] {
        let p = self.pt(w);
        [(p[0] * self.ppp) as f32, (p[1] * self.ppp) as f32]
    }

    /// A screen point (points) on the floor.
    pub fn world(&self, p: [f64; 2]) -> [f64; 2] {
        let [across, depth] = self.seat.size();
        let l = self.seat.to_local(p);
        [(l[0] - across * 0.5) / self.s, (l[1] - depth) / self.s]
    }

    /// How far the floor reaches each way from the middle (m), v and u.
    pub fn reach(&self) -> [f64; 2] {
        let [across, depth] = self.seat.size();
        [across * 0.5 / self.s, depth / self.s]
    }
}

pub type Rgb = [f32; 3];

pub const CARD: Rgb = [0.045, 0.04, 0.05];
const LAWN: Rgb = [0.46, 0.50, 0.22];
const LAWN_LIT: Rgb = [0.82, 0.74, 0.34];
const HEATHER: Rgb = [0.40, 0.22, 0.30];
const HEATHER_LIT: Rgb = [0.70, 0.42, 0.50];
const BRACKEN: Rgb = [0.55, 0.30, 0.14];
const PEAT: Rgb = [0.13, 0.085, 0.07];
const SKY_WATER: Rgb = [0.60, 0.64, 0.80];
const STONE: Rgb = [0.52, 0.50, 0.50];
const COAT: Rgb = [0.52, 0.25, 0.13];
const HEAD: Rgb = [0.52, 0.40, 0.30];
const COAT_LIT: Rgb = [0.92, 0.58, 0.32];
const MANE: Rgb = [0.20, 0.11, 0.08];
const RUMP: Rgb = [0.86, 0.74, 0.52];
const ANTLER: Rgb = [0.88, 0.82, 0.68];
const ANTLER_DARK: Rgb = [0.33, 0.24, 0.17];
const SHADOW: Rgb = [0.05, 0.045, 0.06];
const BREATH: Rgb = [0.93, 0.94, 0.98];
const HIND: Rgb = [0.72, 0.52, 0.36];

/// Which way the sun's shadows fall (v, u per metre of height): low in the west across the glen.
const SHADOW_DIR: [f64; 2] = [1.1, 0.2];

/// A frame on the floor: an origin and a heading, x to the right, y forward (m).
#[derive(Clone, Copy, Debug)]
pub struct Body {
    o: [f64; 2],
    f: [f64; 2],
    r: [f64; 2],
}

impl Body {
    pub fn new(o: [f64; 2], heading: f64) -> Body {
        let (s, c) = heading.sin_cos();
        Body {
            o,
            f: [s, c],
            r: [c, -s],
        }
    }
    pub fn at(&self, x: f64, y: f64) -> [f64; 2] {
        [
            self.o[0] + self.r[0] * x + self.f[0] * y,
            self.o[1] + self.r[1] * x + self.f[1] * y,
        ]
    }
}

/// A pastel stick on the card.
pub struct Chalk<'a> {
    pub p: &'a mut Painter,
    pub view: View,
    pub rng: Rng,
    /// a share of every mark's strength (a mix of the rubbed-out state under the new one)
    pub strength: f32,
    /// whether each mark takes the evening's light where it lies (the glen floor's do)
    pub lit: bool,
}

/// The low October sun raking across the glen from −v: warm gold on the sunward side, the far side cool
/// and blue in the dusk.
fn evening(c: Rgb, at: [f64; 2]) -> Rgb {
    let k = (((-at[0] + 4.5) / 9.0).clamp(0.0, 1.0)) as f32;
    let k = k * k * (3.0 - 2.0 * k);
    let warm = [1.3, 1.1, 0.8];
    let cool = [0.55, 0.62, 0.95];
    [
        c[0] * (cool[0] + (warm[0] - cool[0]) * k),
        c[1] * (cool[1] + (warm[1] - cool[1]) * k),
        c[2] * (cool[2] + (warm[2] - cool[2]) * k),
    ]
}

impl Chalk<'_> {
    fn px_m(&self) -> f32 {
        (self.view.s * self.view.ppp) as f32
    }

    /// A stroke from `a` to `b` (m), `w` wide (m): a few rough lines laid over each other.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: Rgb, alpha: f32) {
        let c = if self.lit { evening(c, a) } else { c };
        let (pa, pb) = (self.view.px(a), self.view.px(b));
        let wpx = (w as f32 * self.px_m()).max(0.8);
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let n = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let nrm = [-d[1] / n, d[0] / n];
        // a broad soft pass, then thinner, harder lines where the stick's edge bit
        let col = |a: f32| pm([c[0], c[1], c[2], (alpha * a * self.strength).min(1.0)]);
        self.p
            .line(pa, pb, wpx * 0.2, (wpx * 0.45).max(1.0), col(0.3));
        for _ in 0..3 {
            let j = self.rng.signed() as f32 * 0.3 * wpx;
            let k = self.rng.signed() as f32 * 0.15 * wpx;
            let off = [nrm[0] * j + d[0] / n * k, nrm[1] * j + d[1] / n * k];
            let thin = 0.12 + 0.12 * self.rng.unit() as f32;
            self.p.line(
                [pa[0] + off[0], pa[1] + off[1]],
                [pb[0] + off[0] * 0.6, pb[1] + off[1] * 0.6],
                wpx * thin,
                (wpx * 0.12).max(0.8),
                col(0.32),
            );
        }
    }

    /// A soft patch rubbed in with the side of the stick (m).
    pub fn rub(&mut self, at: [f64; 2], r: f64, c: Rgb, alpha: f32) {
        let c = if self.lit { evening(c, at) } else { c };
        let p = self.view.px(at);
        let rpx = (r as f32 * self.px_m()).max(0.8);
        let col = pm([c[0], c[1], c[2], (alpha * 0.5 * self.strength).min(1.0)]);
        for _ in 0..2 {
            let j = [
                self.rng.signed() as f32 * 0.25 * rpx,
                self.rng.signed() as f32 * 0.25 * rpx,
            ];
            self.p
                .disc([p[0] + j[0], p[1] + j[1]], rpx * 0.75, rpx * 0.4, col);
        }
    }
}

fn mixc(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A smooth value noise on the floor (for where the lawns and the heather lie).
fn vnoise(x: f64, y: f64) -> f64 {
    let h = |i: f64, j: f64| {
        let v = (i * 127.1 + j * 311.7).sin() * 43758.5453;
        v - v.floor()
    };
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let (wx, wy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = h(i, j) + (h(i + 1.0, j) - h(i, j)) * wx;
    let b = h(i, j + 1.0) + (h(i + 1.0, j + 1.0) - h(i, j + 1.0)) * wx;
    a + (b - a) * wy
}

/// How much of the floor at (v, u) is grazed lawn rather than heather, 0..1: the lawn runs down the
/// middle where the stags hold their stands; heather and bracken off to the sides.
fn lawn(v: f64, u: f64) -> f64 {
    let n = vnoise(v * 0.45 + 3.1, u * 0.45 + 1.7) * 0.6 + vnoise(v * 1.1, u * 1.1) * 0.4;
    let lane = (1.0 - (v.abs() / 3.4).powi(2)).max(0.0);
    (n * 0.8 + lane * 0.55 - 0.15).clamp(0.0, 1.0)
}

/// The glen floor, once: its lawns, heather, bracken, peat pools with the sky in them, a few stones,
/// all turned half round the middle onto itself so both players have the same ground.
pub fn ground(c: &mut Chalk) {
    let [rv, ru] = c.view.reach();
    let (rv, ru) = (rv + 0.8, ru + 0.8);
    // three layers of hatching, as a pastel is built up: a dark wash with the stick's side, the colour
    // over it, then the lights where the evening sun falls on the middle of the glen
    let layers: [(f64, f64, f64, f32, f32); 3] = [
        (0.55, 1.1, 0.5, 0.75, 1.0),
        (0.36, 0.6, 0.22, 1.12, 0.7),
        (0.3, 0.3, 0.09, 1.3, 0.3),
    ];
    for (n, &(step, len, w, tone, keep)) in layers.iter().enumerate() {
        let mut u = -ru;
        while u < step * 0.5 {
            let mut v = -rv;
            while v < rv {
                let jv = v + c.rng.signed() * step * 0.5;
                let ju = u + c.rng.signed() * step * 0.5;
                let sun = (-(ju * ju) / 30.0 - (jv * jv) / 26.0).exp() as f32;
                let skip = c.rng.unit() as f32;
                v += step;
                if skip > keep * if n == 2 { sun } else { 1.0 } {
                    continue;
                }
                let g = lawn(jv, ju) as f32;
                let base = mixc(HEATHER, LAWN, g);
                let lit = mixc(HEATHER_LIT, LAWN_LIT, g);
                let mut col = match n {
                    0 => mixc(PEAT, base, 0.6),
                    1 => mixc(base, lit, c.rng.unit() as f32 * 0.35 * sun),
                    _ => lit,
                };
                col = [
                    col[0] * tone.min(1.0),
                    col[1] * tone.min(1.0),
                    col[2] * tone.min(1.0),
                ];
                let a = 0.42 + c.rng.signed() * 0.55;
                let l = len * (0.7 + c.rng.unit() * 0.6) * 0.5;
                let d = [a.cos() * l, a.sin() * l];
                for m in [1.0, -1.0] {
                    if n == 0 {
                        c.rub([m * jv, m * ju], 0.5, col, 1.0);
                        continue;
                    }
                    c.stroke(
                        [m * (jv - d[0]), m * (ju - d[1])],
                        [m * (jv + d[0]), m * (ju + d[1])],
                        w,
                        col,
                        if n == 2 { 0.8 * (tone - 0.3) } else { 1.0 },
                    );
                }
            }
            u += step;
        }
    }
    tufts(c, rv, ru);
    pools(c);
}

/// Heather and bracken in tufts, each lit on its western side with its shadow to the east.
fn tufts(c: &mut Chalk, rv: f64, ru: f64) {
    for _ in 0..60 {
        let v = c.rng.signed() * rv;
        let u = -c.rng.unit() * ru;
        let g = lawn(v, u);
        if g > 0.7 && c.rng.unit() < 0.8 {
            continue;
        }
        let bracken = c.rng.unit() < 0.08;
        let (col, lit) = if bracken {
            (BRACKEN, COAT_LIT)
        } else {
            (HEATHER, HEATHER_LIT)
        };
        let r = 0.16 + c.rng.unit() * 0.22;
        for m in [1.0, -1.0] {
            let at = [m * v, m * u];
            c.rub(
                [at[0] + SHADOW_DIR[0] * r, at[1] + SHADOW_DIR[1] * r],
                r * 1.1,
                SHADOW,
                0.45,
            );
            for _ in 0..4 {
                let q = [
                    at[0] + c.rng.signed() * r * 0.6,
                    at[1] + c.rng.signed() * r * 0.4,
                ];
                c.rub(q, r * 0.55, col, 0.9);
            }
            c.stroke(
                [at[0] - r * 0.5, at[1] - r * 0.3],
                [at[0] - r * 0.7, at[1] + r * 0.3],
                r * 0.25,
                lit,
                0.7,
            );
        }
    }
}

/// Peat pools off to the sides, the pale evening sky in them, and stones.
fn pools(c: &mut Chalk) {
    let places = [
        ([-3.3, -2.4], 0.55),
        ([3.0, -5.8], 0.45),
        ([-2.9, -6.4], 0.3),
        ([3.6, -1.2], 0.3),
    ];
    for (at, r) in places {
        for m in [1.0, -1.0] {
            let p = [m * at[0], m * at[1]];
            for k in 0..7 {
                let a = k as f64 * 0.9;
                let q = [p[0] + a.cos() * r * 0.9, p[1] + a.sin() * r * 0.35];
                c.rub(q, r * (0.6 + 0.08 * k as f64), PEAT, 1.0);
            }
            c.stroke(
                [p[0] - r * 0.7, p[1] + 0.05],
                [p[0] + r * 0.5, p[1] - 0.05],
                r * 0.45,
                SKY_WATER,
                0.9,
            );
            c.stroke(
                [p[0] - r * 0.4, p[1] - r * 0.25],
                [p[0] + r * 0.3, p[1] - r * 0.3],
                r * 0.2,
                SKY_WATER,
                0.5,
            );
        }
    }
    for at in [[2.4, -3.5], [-3.7, -4.4], [1.0, -6.9]] {
        for m in [1.0, -1.0] {
            let p = [m * at[0], m * at[1]];
            c.rub([p[0] + 0.25, p[1] + 0.05], 0.22, SHADOW, 0.8);
            c.rub(p, 0.18, STONE, 1.0);
            c.rub([p[0] - 0.06, p[1]], 0.08, [0.8, 0.76, 0.7], 0.8);
        }
    }
}

/// How the stag holds itself for the drawing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// its head raised in a roar, 0..1
    pub lift: f64,
    /// its head lowered to fight, 0..1
    pub lower: f64,
    /// how tired it looks, 0..1
    pub tired: f64,
}

/// A stag from above, in the low sun: its long shadow (the legs walking in it), the body, the dark
/// swollen neck of the rut, the head, and the antlers, laid back over its shoulders as it roars and swung
/// forward to fight.
pub fn stag(c: &mut Chalk, s: &Stag, pose: Pose) {
    let b = Body::new(s.at, s.heading);
    let swing = |ph: f64| (std::f64::consts::TAU * (s.gait + ph)).sin() * (s.speed / 3.0).min(1.0);
    let legs = [
        (-0.22, 0.5, 0.0),
        (0.22, 0.5, 0.5),
        (-0.22, -0.65, 0.5),
        (0.22, -0.65, 0.0),
    ];
    // the long shadow first: the legs walking in it between the hooves and the belly's shadow
    let sh = |p: [f64; 2], h: f64| [p[0] + SHADOW_DIR[0] * h, p[1] + SHADOW_DIR[1] * h];
    for (x, y, ph) in legs {
        let hoof = b.at(x, y + swing(ph) * 0.45);
        c.stroke(hoof, sh(b.at(x, y), 1.0), 0.12, SHADOW, 0.7);
    }
    c.stroke(
        sh(b.at(0.0, -0.8), 1.15),
        sh(b.at(0.0, 0.6), 1.25),
        0.65,
        SHADOW,
        0.7,
    );
    let head_y = 1.3 - 0.25 * pose.lower;
    c.stroke(
        sh(b.at(0.0, 0.6), 1.3),
        sh(b.at(0.0, head_y), 1.6 + 0.4 * pose.lift),
        0.4,
        SHADOW,
        0.6,
    );
    // legs that show beyond the body as it walks and runs
    if s.speed > 0.3 {
        for (x, y, ph) in legs {
            let k = swing(ph) * 0.5;
            c.stroke(b.at(x, y), b.at(x * 1.3, y + k), 0.1, MANE, 1.0);
        }
    }
    body(c, &b, pose);
    let neck_end = neck(c, &b, pose);
    head(c, &b, neck_end, pose);
    antlers(c, &b, neck_end + 0.01, pose);
}

/// The body, rubbed in as a mass along the spine (narrow rump, round haunch, deep chest), dark on its
/// shadowed side, the hair laid along it and lit on its sunward side; the pale rump and the tail.
fn body(c: &mut Chalk, b: &Body, pose: Pose) {
    let coat = mixc(COAT, MANE, pose.tired as f32 * 0.35);
    let profile = [
        (-0.95, 0.2),
        (-0.78, 0.29),
        (-0.55, 0.32),
        (-0.3, 0.27),
        (-0.05, 0.26),
        (0.22, 0.3),
        (0.42, 0.31),
    ];
    for (y, r) in profile {
        c.rub(b.at(0.0, y), r * 1.12, MANE, 0.8);
    }
    for (y, r) in profile {
        c.rub(b.at(-0.02, y), r * 0.92, coat, 1.4);
        c.rub(b.at(r * 0.55, y), r * 0.5, MANE, 0.5);
    }
    for (y, r) in profile {
        for _ in 0..2 {
            let x = -r * (0.35 + 0.45 * c.rng.unit());
            let jy = y + c.rng.signed() * 0.08;
            let lean = c.rng.signed() * 0.05;
            c.stroke(
                b.at(x, jy - 0.08),
                b.at(x + lean, jy + 0.08),
                0.06,
                COAT_LIT,
                1.0,
            );
        }
    }
    c.rub(b.at(0.0, -0.9), 0.13, RUMP, 1.2);
    c.rub(b.at(0.0, -0.97), 0.1, RUMP, 1.0);
    c.stroke(b.at(0.0, -1.0), b.at(0.0, -1.12), 0.07, MANE, 1.0);
}

/// The neck, swollen in the rut and shaggy with its dark mane; where it ends (y).
fn neck(c: &mut Chalk, b: &Body, pose: Pose) -> f64 {
    let end = 1.0 + 0.1 * pose.lift - 0.12 * pose.lower;
    for k in 0..5 {
        let u = k as f64 / 4.0;
        let y = 0.45 + (end - 0.45) * u;
        c.rub(b.at(0.0, y), 0.3 - 0.1 * u, MANE, 1.4);
    }
    for k in 0..6 {
        let y = 0.5 + (end - 0.5) * k as f64 / 6.0;
        for side in [-1.0, 1.0] {
            let x = side * (0.22 + c.rng.unit() * 0.06);
            let hair = [x + side * (0.1 + c.rng.unit() * 0.06), y - 0.08];
            c.stroke(b.at(x, y), b.at(hair[0], hair[1]), 0.05, MANE, 1.2);
        }
    }
    c.stroke(
        b.at(-0.15, 0.5),
        b.at(-0.11, end - 0.05),
        0.06,
        [0.62, 0.38, 0.24],
        0.7,
    );
    end
}

/// The head: grey-brown, tapering to the dark nose, the ears out to the sides; raised in a roar it is
/// foreshortened from above and its mouth open to the sky.
fn head(c: &mut Chalk, b: &Body, base: f64, pose: Pose) {
    let len = 0.5 * (1.0 - 0.55 * pose.lift) + 0.08 * pose.lower;
    let tip = base + len;
    c.rub(b.at(0.0, base + 0.06), 0.17, HEAD, 1.4);
    c.stroke(
        b.at(0.0, base + 0.06),
        b.at(0.0, tip - 0.05),
        0.2,
        HEAD,
        1.4,
    );
    c.stroke(b.at(0.0, tip - 0.12), b.at(0.0, tip), 0.12, HEAD, 1.2);
    c.stroke(
        b.at(-0.06, base + 0.05),
        b.at(-0.04, tip - 0.06),
        0.06,
        COAT_LIT,
        0.7,
    );
    c.rub(b.at(0.0, tip), 0.06, MANE, 1.2);
    if pose.lift > 0.2 {
        c.rub(b.at(0.0, tip - 0.02), 0.08 * pose.lift, CARD, 1.6);
    }
    for side in [-1.0, 1.0] {
        let ear = b.at(side * 0.3, base - 0.02);
        c.stroke(b.at(side * 0.09, base + 0.04), ear, 0.09, HEAD, 1.2);
        c.stroke(b.at(side * 0.12, base + 0.03), ear, 0.03, RUMP, 0.6);
    }
}

/// A royal's antlers seen from above: two beams sweeping out from the head with their brow tines
/// forward and a cup of tines at the top. Upright they rise and spread; laid back in a roar they lie
/// over the shoulders; lowered to fight they point forward.
fn antlers(c: &mut Chalk, b: &Body, base: f64, pose: Pose) {
    let back = pose.lift * 0.6;
    let fwd = pose.lower;
    // a point of the antler (x out to the side, y forward of the burr), as the head is held
    let at = |side: f64, x: f64, y: f64| b.at(side * x, base + y);
    for side in [-1.0, 1.0] {
        let mid = (0.55 - 0.12 * fwd, 0.2 - 0.45 * back + 0.45 * fwd);
        let top = (0.78 - 0.25 * fwd, -0.15 - 0.7 * back + 1.0 * fwd);
        let w = at(side, 0.1, 0.0);
        let m = at(side, mid.0, mid.1);
        let t = at(side, top.0, top.1);
        // its shadow first, then the beam: dark at the burr, pale bone toward the tips
        let sh = |p: [f64; 2]| [p[0] + SHADOW_DIR[0] * 1.6, p[1] + SHADOW_DIR[1] * 1.6];
        c.stroke(sh(w), sh(m), 0.06, SHADOW, 0.35);
        c.stroke(sh(m), sh(t), 0.05, SHADOW, 0.3);
        c.stroke(w, m, 0.16, ANTLER_DARK, 1.8);
        c.stroke(w, m, 0.09, mixc(ANTLER_DARK, ANTLER, 0.6), 1.4);
        c.stroke(m, t, 0.13, mixc(ANTLER_DARK, ANTLER, 0.8), 1.8);
        // brow and bez tines, forward
        let brow = at(side, 0.3, 0.38 + 0.15 * fwd);
        c.stroke(at(side, 0.16, 0.06), brow, 0.09, ANTLER, 1.6);
        let bez = at(side, 0.48, 0.45 + 0.3 * fwd - 0.25 * back);
        c.stroke(at(side, 0.3, 0.1), bez, 0.08, ANTLER, 1.5);
        let trez = at(side, 0.75, 0.3 + 0.35 * fwd - 0.4 * back);
        c.stroke(m, trez, 0.07, ANTLER, 1.4);
        // the cup at the top: three tines
        for k in 0..3 {
            let a = -0.5 + k as f64 * 0.5;
            let tip = at(
                side,
                top.0 + 0.16 * (1.0 + a * 0.5),
                top.1 + 0.2 * (a + 0.4) + 0.12 * fwd,
            );
            c.stroke(t, tip, 0.065, ANTLER, 1.6);
            c.rub(tip, 0.03, [1.0, 0.97, 0.9], 0.8);
        }
    }
}

/// A puff of breath on the cold air.
pub fn puff(c: &mut Chalk, p: &Puff) {
    if p.size <= 0.0 {
        return;
    }
    let k = (p.age / 2.4).clamp(0.0, 1.0);
    let r = p.size * (0.16 + 0.45 * k.sqrt());
    let a = ((1.0 - k) * (1.0 - k) * 1.1) as f32;
    // a breath is a few wisps, curling apart as they rise and thin
    let n = [p.vel[1], -p.vel[0]];
    let len = n[0].hypot(n[1]).max(1e-6);
    let n = [n[0] / len, n[1] / len];
    for w in [-1.0, 0.0, 1.0] {
        let spread = w * r * (0.4 + k);
        let at = [p.at[0] + n[0] * spread, p.at[1] + n[1] * spread];
        c.rub(
            at,
            r * (0.7 - 0.15 * w * w),
            BREATH,
            a * (1.0 - 0.3 * w as f32 * w as f32),
        );
    }
}

/// A hind lying in the heather (a won round), or the flattened bed of one not yet won.
pub fn hind(c: &mut Chalk, at: [f64; 2], heading: f64, won: f64) {
    let b = Body::new(at, heading);
    if won < 0.99 {
        // the bed: a pale oval of flattened grass where a hind will lie
        let a = (1.0 - won) as f32;
        c.rub(b.at(0.0, 0.0), 0.5, PEAT, 0.6 * a);
        for k in 0..8 {
            let t = k as f64 / 8.0 * std::f64::consts::TAU;
            let p = b.at(t.cos() * 0.32, t.sin() * 0.58);
            let q = b.at((t + 0.7).cos() * 0.32, (t + 0.7).sin() * 0.58);
            c.stroke(p, q, 0.06, LAWN_LIT, 0.7 * a);
        }
    }
    if won <= 0.01 {
        return;
    }
    let a = won as f32;
    c.rub(b.at(0.45, 0.1), 0.42, SHADOW, 0.8 * a);
    c.rub(b.at(0.0, -0.2), 0.34, HIND, 1.4 * a);
    c.rub(b.at(0.0, 0.15), 0.3, HIND, 1.4 * a);
    c.stroke(b.at(-0.2, -0.4), b.at(-0.18, 0.25), 0.12, COAT_LIT, 1.0 * a);
    c.rub(b.at(0.0, -0.5), 0.13, RUMP, 1.1 * a);
    // the head up and turned to watch, the long ears
    c.stroke(b.at(0.05, 0.3), b.at(-0.14, 0.7), 0.17, HIND, 1.5 * a);
    c.stroke(b.at(-0.14, 0.68), b.at(-0.34, 0.62), 0.06, HIND, 1.3 * a);
    c.stroke(b.at(-0.14, 0.68), b.at(0.02, 0.82), 0.06, HIND, 1.3 * a);
}

/// One of the count-in's three marks between the stags: a stone chalked pale as its beat sounds.
pub fn beat(c: &mut Chalk, at: [f64; 2], lit: f64) {
    c.rub(at, 0.16, STONE, (0.3 + 0.7 * lit) as f32);
    c.rub(at, 0.09, [0.95, 0.9, 0.8], lit as f32);
}

/// Mist drifting down the glen, rubbed in very thinly and moved a little every state.
pub fn mist(c: &mut Chalk, t: f64) {
    let [rv, ru] = c.view.reach();
    for k in 0..6 {
        let kf = k as f64;
        let u = (kf / 5.0 - 0.5) * 2.0 * ru * 0.9;
        let v = ((t * 0.08 + kf * 0.37) % 1.0) * (2.0 * rv + 6.0) - rv - 3.0;
        let len = 2.5 + (kf * 1.7) % 1.5;
        c.stroke([v - len, u], [v + len, u + 0.3], 1.2, BREATH, 0.07);
    }
}
