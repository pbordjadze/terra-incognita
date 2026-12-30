//! The drawing, in colour pastel on dark card, as McLaren drew *A Phantasy*: soft-edged chiaroscuro and
//! broken texture, which he found the chain of mixes suits best (*Norman McLaren on the creative
//! process*). Every mark is a pastel stroke: a stick dragged so it leaves a few rough, overlapping lines
//! (`Chalk::stroke`), never a hard edge.
//!
//! The glen floor is drawn once (`ground`) and kept; what moves is drawn again for every state of the
//! drawing (`stag`, `puff`, `hind`), as McLaren changed only the part of interest between two mixes.
//! The light is the October sun low over the glen, from across the line between the players (−v), so the
//! long shadows fall the same way for both and show the legs at work.

use crate::deer;
use crate::duel::{Puff, Rng, Stag};
use toy_kit::paint::Painter;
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

/// The card: a toned pastel card, a dusk violet-grey (as `camera.wgsl` has it).
pub const CARD: Rgb = [0.40, 0.35, 0.47];
const LAWN: Rgb = [0.58, 0.64, 0.30];
const LAWN_LIT: Rgb = [0.98, 0.90, 0.50];
const HEATHER: Rgb = [0.70, 0.26, 0.56];
const HEATHER_LIT: Rgb = [1.0, 0.56, 0.84];
const BRACKEN: Rgb = [0.80, 0.44, 0.18];
const PEAT: Rgb = [0.24, 0.16, 0.24];
const SKY_WATER: Rgb = [0.86, 0.90, 1.0];
const STONE: Rgb = [0.70, 0.68, 0.72];
/// Grass pressed flat where a hind has lain: a pale, dry, chalky straw.
const DRY_GRASS: Rgb = [0.93, 0.88, 0.72];
pub(crate) const COAT: Rgb = [0.66, 0.31, 0.15];
pub(crate) const HEAD: Rgb = [0.74, 0.58, 0.44];
pub(crate) const COAT_LIT: Rgb = [1.0, 0.68, 0.36];
pub(crate) const MANE: Rgb = [0.17, 0.09, 0.08];
pub(crate) const RUMP: Rgb = [0.96, 0.86, 0.64];
pub(crate) const ANTLER: Rgb = [0.98, 0.94, 0.80];
pub(crate) const ANTLER_DARK: Rgb = [0.36, 0.25, 0.17];
/// The long shadows: a cool deep violet pastel, not black (the dusk's sky is in them).
pub(crate) const SHADOW: Rgb = [0.16, 0.12, 0.30];
const BREATH: Rgb = [1.0, 1.0, 1.0];
pub(crate) const HIND: Rgb = [0.80, 0.56, 0.38];
/// Turned peat where hooves dig, and the grass on a clod.
pub const FURROW: Rgb = [0.20, 0.12, 0.14];
pub const TURF: Rgb = [0.70, 0.74, 0.34];
/// Each player's chalk: the glow round their stag, their hinds' beds and the ring under their thumb.
pub const MINE: [Rgb; 2] = [[1.0, 0.80, 0.28], [0.45, 0.92, 1.0]];

/// Which way a tuft's or a stone's shadow falls (v, u per metre): from the low sun across the glen.
const SHADOW_DIR: [f64; 2] = [deer::SUN[0] * 0.5, deer::SUN[1] * 0.5];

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
    pub fn origin(&self) -> [f64; 2] {
        self.o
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
    let k = (((at[0] + 4.5) / 9.0).clamp(0.0, 1.0)) as f32;
    let k = k * k * (3.0 - 2.0 * k);
    let warm = [1.15, 1.04, 0.86];
    let cool = [0.86, 0.84, 1.08];
    [
        c[0] * (cool[0] + (warm[0] - cool[0]) * k),
        c[1] * (cool[1] + (warm[1] - cool[1]) * k),
        c[2] * (cool[2] + (warm[2] - cool[2]) * k),
    ]
}

/// The glen floor's chalk: in the evening's light, and sunk toward the card (darker, greyer) so it stays
/// behind the deer, which carry the drawing's lights, as the area of interest does in McLaren's drawings.
fn floor(c: Rgb, at: [f64; 2]) -> Rgb {
    let c = evening(c, at);
    let (k, d) = (0.22, 0.86);
    [
        c[0] * d + (CARD[0] - c[0] * d) * k,
        c[1] * d + (CARD[1] - c[1] * d) * k,
        c[2] * d + (CARD[2] - c[2] * d) * k,
    ]
}

impl Chalk<'_> {
    fn px_m(&self) -> f32 {
        (self.view.s * self.view.ppp) as f32
    }

    /// A stroke from `a` to `b` (m), `w` wide (m): a few rough lines laid over each other.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: Rgb, alpha: f32) {
        let c = if self.lit { floor(c, a) } else { c };
        let (pa, pb) = (self.view.px(a), self.view.px(b));
        let wpx = (w as f32 * self.px_m()).max(0.8);
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let n = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let nrm = [-d[1] / n, d[0] / n];
        // a broad soft pass, then thinner, harder lines where the stick's edge bit
        let col = |a: f32| [c[0], c[1], c[2], (alpha * a * self.strength).min(1.0)];
        let soft = (self.view.ppp as f32 * 0.9).max(0.8);
        self.p.line(pa, pb, wpx * 0.3, soft + wpx * 0.12, col(0.45));
        for _ in 0..3 {
            let j = self.rng.signed() as f32 * 0.3 * wpx;
            let k = self.rng.signed() as f32 * 0.15 * wpx;
            let off = [nrm[0] * j + d[0] / n * k, nrm[1] * j + d[1] / n * k];
            let thin = 0.14 + 0.12 * self.rng.unit() as f32;
            self.p.line(
                [pa[0] + off[0], pa[1] + off[1]],
                [pb[0] + off[0] * 0.6, pb[1] + off[1] * 0.6],
                wpx * thin,
                soft,
                col(0.55),
            );
        }
    }

    /// A soft patch rubbed in with the side of the stick (m).
    pub fn rub(&mut self, at: [f64; 2], r: f64, c: Rgb, alpha: f32) {
        let c = if self.lit { floor(c, at) } else { c };
        let p = self.view.px(at);
        let rpx = (r as f32 * self.px_m()).max(0.8);
        let col = [c[0], c[1], c[2], (alpha * 0.6 * self.strength).min(1.0)];
        for _ in 0..2 {
            let j = [
                self.rng.signed() as f32 * 0.25 * rpx,
                self.rng.signed() as f32 * 0.25 * rpx,
            ];
            self.p
                .disc([p[0] + j[0], p[1] + j[1]], rpx * 0.8, rpx * 0.25, col);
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
        (0.55, 1.1, 0.5, 0.8, 1.0),
        (0.42, 1.0, 0.38, 1.0, 0.5),
        (0.4, 0.55, 0.07, 1.3, 0.08),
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
                let a = 0.42 + c.rng.signed() * if n == 2 { 0.2 } else { 0.4 };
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
                        if n == 2 { 0.4 * (tone - 0.3) } else { 0.45 },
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
    for _ in 0..20 {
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
                0.3,
            );
            for _ in 0..4 {
                let q = [
                    at[0] + c.rng.signed() * r * 0.6,
                    at[1] + c.rng.signed() * r * 0.4,
                ];
                c.rub(q, r * 0.55, col, 0.5);
            }
            c.stroke(
                [at[0] - r * 0.5, at[1] - r * 0.3],
                [at[0] - r * 0.7, at[1] + r * 0.3],
                r * 0.25,
                lit,
                0.25,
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

/// A stag in the low sun, with its long shadow and its player's glow (`deer.rs`).
pub fn stag(c: &mut Chalk, s: &Stag, pose: Pose, mine: Rgb, view: f64) {
    let st = deer::Stance {
        at: s.at,
        view,
        heading: s.heading,
        gait: s.gait,
        speed: s.speed,
        lift: pose.lift,
        lower: pose.lower,
        tired: pose.tired,
        lie: 0.0,
        alpha: 1.0,
        mine: Some(mine),
    };
    deer::deer(c, &deer::STAG, &st);
}

/// A puff of breath on the cold air.
pub fn puff(c: &mut Chalk, p: &Puff, view: f64, stag: [f64; 2]) {
    if p.size <= 0.0 {
        return;
    }
    let k = (p.age / 2.4).clamp(0.0, 1.0);
    let r = p.size * (0.16 + 0.45 * k.sqrt());
    let a = ((1.0 - k) * (1.0 - k) * 1.1) as f32;
    // breathed out at the mouth's height, it rises as it drifts (its player's view leans it toward the
    // middle)
    let p = &Puff {
        at: deer::seen_by(stag, p.at, 1.45 + 0.6 * k, view),
        ..*p
    };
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

/// A hind's bed in the heather: grass pressed flat and pale, rubbed in with the side of a light chalk
/// and touched with its player's colour (a round still to win), and the hind on it or walking to it (a
/// round won).
pub fn hind(c: &mut Chalk, bed: [f64; 2], mine: Rgb, hind: Option<&deer::Stance>) {
    let pale = mixc(DRY_GRASS, mine, 0.25);
    // laid out the same every state from the bed's place, so it doesn't crawl
    let mut lay = Rng::new((bed[0] * 1000.0).abs() as u64 ^ (bed[1] * 977.0).abs() as u64);
    for _ in 0..6 {
        let q = [bed[0] + lay.signed() * 0.4, bed[1] + lay.signed() * 0.14];
        c.rub(q, 0.2 + 0.1 * lay.unit(), pale, 0.22);
    }
    // the flattened stems, laid the way she turned before lying down: a few, unevenly
    for _ in 0..6 {
        let t = lay.unit() * std::f64::consts::TAU;
        let (rx, ry) = (0.3 + 0.25 * lay.unit(), 0.1 + 0.12 * lay.unit());
        let p = [bed[0] + t.cos() * rx, bed[1] + t.sin() * ry];
        let q = [bed[0] + (t + 0.4).cos() * rx, bed[1] + (t + 0.4).sin() * ry];
        c.stroke(p, q, 0.045, mixc(pale, [1.0, 1.0, 0.95], 0.3), 0.5);
    }
    c.rub(bed, 0.16, mixc(pale, mine, 0.35), 0.3);
    if let Some(s) = hind {
        deer::deer(c, &deer::HINDK, s);
    }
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
