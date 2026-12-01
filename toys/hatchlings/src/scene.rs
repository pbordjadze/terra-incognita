//! A drawing of the beach, painted afresh each time as Schwizgebel paints each cel: large touches of colour
//! with a hard brush, no outline, laid back to front (the sky, the crescent, the sea and its surf, the wet
//! sand, the dry sand), every stroke placed again a little differently in the next drawing so the paint
//! boils (`Pen`). The colours are Paint by Moonlight's paints: its night, midnight blue, lavender and paper,
//! the plum of its signature on the dune, and its gold only for the crescent and the sparkles.

use crate::beach::{hash, Camera, Surf, BREAK, DUNE_RUN, DUNE_Y, MOON_AZ, MOON_EL, SHORE};
use crate::brush::{Stroke, MOST};
use std::f32::consts::TAU;

pub type Rgb = [f32; 3];

/// Paint by Moonlight's paints (its brand tokens, dark theme), as sRGB 0..1.
pub const NIGHT: Rgb = [0.078, 0.067, 0.090];
pub const NIGHT2: Rgb = [0.122, 0.106, 0.137];
pub const NIGHT3: Rgb = [0.165, 0.141, 0.188];
pub const MUTED: Rgb = [0.655, 0.624, 0.682];
pub const OUTLINE: Rgb = [0.431, 0.408, 0.455];
pub const PAPER: Rgb = [0.957, 0.937, 0.902];
pub const PLUM: Rgb = [0.482, 0.247, 0.494];
pub const GOLD: Rgb = [0.788, 0.635, 0.290];
pub const MIDNIGHT: Rgb = [0.184, 0.247, 0.439];
pub const ROSE: Rgb = [0.753, 0.541, 0.561];
pub const LAVENDER: Rgb = [0.608, 0.541, 0.706];
pub const MOSS: Rgb = [0.357, 0.459, 0.263];

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub fn shade(a: Rgb, k: f32) -> Rgb {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// What a drawing is painted with: the cel, the drawing's number (each a new placing of every stroke), the
/// screen's pixels a point, and while the camera turns, how far the view has slid (`ox`, pixels) and how
/// far each stroke is dragged out sideways by the turn (`smear`, pixels).
pub struct Pen<'a> {
    pub strokes: &'a mut Vec<Stroke>,
    pub d: f32,
    pub ppp: f32,
    pub ox: f32,
    pub smear: f32,
}

impl Pen<'_> {
    /// A stroke from `a` through `b` to `c` (pixels), `w` half width in points; `key` names it so it keeps
    /// its own bristles while it boils.
    #[allow(clippy::too_many_arguments)] // a stroke is its curve, its size, its paint and its name: grouped, the calls would hide which is which
    pub fn lay(
        &mut self,
        a: [f32; 2],
        b: [f32; 2],
        c: [f32; 2],
        w: f32,
        color: Rgb,
        alpha: f32,
        dry: f32,
        key: f32,
    ) {
        if self.strokes.len() >= MOST {
            return;
        }
        // the turn drags every stroke out along it, the brush swept sideways
        let s = if a[0] <= c[0] {
            self.smear
        } else {
            -self.smear
        } * 0.5;
        self.strokes.push(Stroke {
            a: [a[0] + self.ox - s, a[1]],
            b: [b[0] + self.ox, b[1]],
            c: [c[0] + self.ox + s, c[1]],
            w: w * self.ppp,
            seed: hash(key, self.d) * 97.0,
            dry,
            bristle: 1.8,
            color: [color[0], color[1], color[2], alpha],
        });
    }
    /// A straight stroke.
    #[allow(clippy::too_many_arguments)] // a stroke is its curve, its size, its paint and its name: grouped, the calls would hide which is which
    pub fn line(
        &mut self,
        a: [f32; 2],
        c: [f32; 2],
        w: f32,
        color: Rgb,
        alpha: f32,
        dry: f32,
        key: f32,
    ) {
        let b = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5];
        self.lay(a, b, c, w, color, alpha, dry, key);
    }
    /// The boil: this drawing's wobble for the stroke `key`, -1..1.
    pub fn j(&self, key: f32, k: f32) -> f32 {
        hash(key * 1.37 + k, self.d * 0.71 + k * 3.1) * 2.0 - 1.0
    }
    /// A small dab.
    #[allow(clippy::too_many_arguments)] // a stroke is its curve, its size, its paint and its name: grouped, the calls would hide which is which
    pub fn dab(
        &mut self,
        p: [f32; 2],
        len: f32,
        angle: f32,
        w: f32,
        color: Rgb,
        alpha: f32,
        key: f32,
    ) {
        let (s, c) = angle.sin_cos();
        let h = len * self.ppp * 0.5;
        self.line(
            [p[0] - c * h, p[1] - s * h],
            [p[0] + c * h, p[1] + s * h],
            w,
            color,
            alpha,
            0.2,
            key,
        );
    }
}

/// The sand's rows of strokes, fixed in the world (the camera slides only along the beach, so a row keeps
/// its place on screen): their distance out (m), and their spacing on screen (pixels).
pub struct Rows {
    pub sand: Vec<(f32, f32)>,
    pub sea: Vec<(f32, f32)>,
}

impl Rows {
    pub fn new(cam: &Camera, ppp: f32) -> Rows {
        let mut sand = Vec::new();
        let mut sea = Vec::new();
        let hz = cam.horizon();
        let mut y = cam.h + 6.0 * ppp;
        while y > hz + 1.0 && sand.len() + sea.len() < 4000 {
            let Some(g) = cam.unproject([cam.w * 0.5, y]) else {
                break;
            };
            // looking landward, the dune hides what lies past its crest
            if g[1] < DUNE_Y - DUNE_RUN {
                break;
            }
            // rows closer together toward the horizon, never thinner than a few points
            let step = ((y - hz) * 0.075).clamp(1.4 * ppp, 13.0 * ppp).max(1.0);
            if g[1] < SHORE + 0.9 {
                sand.push((g[1], step));
            } else {
                sea.push((g[1], step));
            }
            y -= step;
        }
        Rows { sand, sea }
    }
}

/// The night sky: wide sweeping strokes, darkest overhead, paling to lavender and paper low over the sea
/// (the brightest, lowest horizon the hatchlings crawl to), round the crescent in rings.
pub fn sky(pen: &mut Pen, cam: &Camera, moon: Option<([f32; 2], f32)>) {
    let hz = cam.horizon();
    // over the sea the low sky is bright; over the land, darker (the hatchlings' cue)
    let low = if cam.face > 0.0 { 0.95 } else { 0.62 };
    let p = pen.ppp;
    let rowh = 16.0 * p;
    let rows = (hz / rowh).ceil() as i32 + 1;
    for r in 0..rows {
        let y = r as f32 * rowh;
        let k = (y / hz).clamp(0.0, 1.0);
        let k3 = k * k * k;
        let base = mix(
            mix(NIGHT2, shade(PLUM, 0.42), k * 1.3),
            mix(LAVENDER, PAPER, 0.25),
            k3 * k3 * low,
        );
        // the ground laid first, flat, so no gap shows the card
        let under = [-20.0 * p, y + 4.0 * p];
        pen.line(
            under,
            [cam.w + 20.0 * p, y + 4.0 * p],
            14.0,
            base,
            1.0,
            0.0,
            400.0 + r as f32,
        );
        let len = cam.w * (0.32 + 0.1 * hash(r as f32, 3.0));
        let n = (cam.w / (len * 0.62)).ceil() as i32 + 2;
        // each row's strokes start at their own place, so no join lines up with the row's above
        let shift = hash(r as f32, 9.0);
        for i in 0..n {
            let key = r as f32 * 31.0 + i as f32;
            let x = (i as f32 - 0.3 - shift + 0.25 * hash(key, 1.0)) * len * 0.62
                + pen.j(key, 1.0) * 6.0 * p;
            let yy = y + pen.j(key, 2.0) * 3.0 * p;
            let bend = pen.j(key, 3.0) * 5.0 * p;
            let tint = 0.9 + 0.2 * hash(key, 5.0);
            // brighter toward the crescent
            let c = [x + len * 0.5, yy];
            let glow = moon.map_or(0.0, |(m, r)| {
                let dm = ((c[0] - m[0]).powi(2) + (c[1] - m[1]).powi(2)).sqrt() / (r * 14.0);
                (1.0 - dm).max(0.0).powi(2) * 0.55
            });
            let col = mix(shade(base, tint), mix(LAVENDER, PAPER, 0.2), glow);
            pen.lay(
                [x, yy],
                [x + len * 0.5, yy + bend],
                [x + len, yy - 0.3 * bend],
                11.0,
                col,
                0.95,
                0.4,
                key,
            );
        }
    }
    // the glow round the crescent, laid round it in a few swirling strokes
    let Some((moon, moon_r)) = moon else {
        return;
    };
    for ring in 0..4 {
        let rr = moon_r * (2.0 + ring as f32 * 1.9);
        let fade = 1.0 - ring as f32 / 4.0;
        let arcs = 3 + ring;
        for a in 0..arcs {
            let key = 900.0 + ring as f32 * 17.0 + a as f32;
            let t0 = a as f32 / arcs as f32 * TAU + pen.j(key, 1.0) * 0.2;
            let t1 = t0 + TAU / arcs as f32 * 1.25;
            let tm = (t0 + t1) * 0.5;
            let at = |t: f32, r: f32| [moon[0] + t.cos() * r, moon[1] + t.sin() * r];
            let col = mix(shade(PLUM, 0.6), mix(LAVENDER, PAPER, 0.3), fade * 0.8);
            pen.lay(
                at(t0, rr),
                at(tm, rr * 1.1),
                at(t1, rr * 1.05),
                9.0,
                col,
                0.1 + 0.18 * fade,
                0.6,
                key,
            );
        }
    }
}

/// Stars, in gold (the only colour Paint by Moonlight gives them), a few of them blinking from drawing to
/// drawing as the paint boils.
pub fn stars(pen: &mut Pen, cam: &Camera) {
    let hz = cam.horizon();
    // the other half of the sky has its own stars
    let half = if cam.face > 0.0 { 0.0 } else { 500.0 };
    for i in 0..46 {
        let k = i as f32 + half;
        let x = hash(k, 11.0) * cam.w;
        let y = hash(k, 12.0).powf(1.6) * hz * 0.82;
        let big = hash(k, 13.0);
        if hash(k, pen.d) < 0.12 {
            continue;
        }
        let r = (0.9 + 1.6 * big * big) * pen.ppp;
        let col = mix(GOLD, PAPER, 0.15 * big);
        pen.dab(
            [x, y],
            r * 1.2 / pen.ppp,
            pen.j(k, 4.0),
            0.9 + 1.1 * big * big,
            col,
            0.9,
            2000.0 + k,
        );
        if big > 0.85 {
            pen.dab(
                [x, y],
                r * 3.0 / pen.ppp,
                1.57 + pen.j(k, 5.0) * 0.3,
                0.6,
                col,
                0.7,
                2100.0 + k,
            );
        }
    }
}

/// Where the crescent stands on screen, and its radius (pixels): over the sea, so behind a camera that
/// looks landward.
pub fn moon_at(cam: &Camera) -> Option<([f32; 2], f32)> {
    if cam.face < 0.0 {
        return None;
    }
    let x = cam.w * 0.5 + cam.f * MOON_AZ.tan();
    let y = cam.h * 0.5 - cam.f * (MOON_EL + cam.pitch).tan();
    Some(([x, y], cam.f * 0.03))
}

/// The waning crescent, rising in the east before dawn, lit along its lower limb (the sun is below the
/// horizon there): a few curved strokes of gold.
pub fn crescent(pen: &mut Pen, moon: [f32; 2], r: f32) {
    let tilt = 1.9f32;
    for k in 0..4 {
        let key = 3000.0 + k as f32;
        let inner = 1.0 - k as f32 * 0.17;
        let span = 2.5 - k as f32 * 0.35;
        let t0 = tilt - span * 0.5;
        let t1 = tilt + span * 0.5;
        let rr = r * (0.82 + 0.06 * k as f32);
        let off = r * 0.18 * (1.0 - inner);
        let at = |t: f32| [moon[0] + t.cos() * rr, moon[1] + t.sin() * rr - off];
        pen.lay(
            at(t0),
            at(tilt),
            at(t1),
            (2.0 - 0.35 * k as f32) * r / pen.ppp * 0.12,
            mix(GOLD, PAPER, 0.08 * k as f32),
            0.97,
            0.1,
            key,
        );
    }
}

/// The sea: long strokes along the swell, lightest low under the bright sky, the crescent's glitter in
/// short gold touches on its way to us, the bores' foam rolling in.
pub fn sea(pen: &mut Pen, cam: &Camera, rows: &Rows, moon: Option<[f32; 2]>) {
    let hz = cam.horizon();
    for (j, &(y, step)) in rows.sea.iter().enumerate().rev() {
        let Some((p0, depth)) = cam.ground(cam.x, y) else {
            continue;
        };
        let k = ((p0[1] - hz) / (cam.h * 0.14)).clamp(0.0, 1.0);
        // far: the sky's light on it; near: the deep blue
        let base = mix(mix(LAVENDER, PAPER, 0.18), MIDNIGHT, k.powf(0.55));
        pen.line(
            [-10.0, p0[1]],
            [cam.w + 10.0, p0[1]],
            (step * 0.9 / pen.ppp).max(1.0),
            base,
            1.0,
            0.0,
            4000.0 + j as f32,
        );
        let len = (cam.w * 0.22) * (0.6 + 0.4 * (1.0 - k));
        let n = (cam.w / (len * 0.7)).ceil() as i32 + 2;
        let ox = (cam.x * cam.scale(depth)) % (len * 0.7);
        for i in -1..n {
            let key = 5000.0 + j as f32 * 41.0 + i as f32;
            let x = i as f32 * len * 0.7 - ox + pen.j(key, 1.0) * 4.0 * pen.ppp;
            let yy = p0[1] + pen.j(key, 2.0) * step * 0.25;
            let sw = (step * 0.75 / pen.ppp).max(1.2);
            let tint = 0.85 + 0.3 * hash(key, 7.0);
            pen.lay(
                [x, yy],
                [x + len * 0.5, yy - step * 0.2],
                [x + len, yy],
                sw,
                shade(base, tint),
                0.92,
                0.3,
                key,
            );
        }
        if let Some(moon) = moon {
            glitter(pen, cam, moon, p0[1], step, j, k);
        }
    }
}

/// The crescent's glitter on the sea: gold touches in a path below it, spreading as it comes nearer.
fn glitter(pen: &mut Pen, cam: &Camera, moon: [f32; 2], y: f32, step: f32, j: usize, k: f32) {
    let width = cam.w * (0.03 + 0.2 * k);
    let n = (3.0 + 6.0 * k) as i32;
    for i in 0..n {
        let key = 7000.0 + j as f32 * 13.0 + i as f32;
        if hash(key, pen.d) < 0.45 {
            continue;
        }
        let x = moon[0] + pen.j(key, 1.0) * width;
        let len = (2.0 + 9.0 * k) * (0.6 + 0.8 * hash(key, 3.0));
        pen.dab(
            [x, y + pen.j(key, 2.0) * step * 0.4],
            len,
            0.0,
            (0.5 + step / pen.ppp * 0.18).min(1.6),
            GOLD,
            0.85,
            key,
        );
    }
}

/// The bores themselves, drawn from the surf's state (called with it).
pub fn bores(pen: &mut Pen, cam: &Camera, surf: &Surf, t: f64) {
    let half = cam.w * 0.5 / cam.f;
    for (b, (y, life)) in surf.bores(t).enumerate() {
        let Some((_, depth)) = cam.ground(cam.x, y) else {
            continue;
        };
        let reach = half * depth * 1.3;
        let px_m = cam.scale(depth);
        let seg = 0.9f32.max(1.6 * depth / 8.0);
        let x0 = ((cam.x - reach) / seg).floor() as i32;
        let x1 = ((cam.x + reach) / seg).ceil() as i32;
        // a swell far out, a white wall as it breaks, a broad tumble of foam after
        let broken = ((BREAK - y) / 3.0).clamp(0.0, 1.0);
        let thick = (0.05 + 0.18 * broken) * px_m / pen.ppp;
        let col = mix(mix(LAVENDER, MIDNIGHT, 0.3), PAPER, 0.35 + 0.6 * broken);
        for i in x0..x1 {
            let key = 8000.0 + (b as f32) * 7.0 + i as f32 * 0.37 + y.floor();
            let x = i as f32 * seg + pen.j(key, 1.0) * seg * 0.2;
            let wob = (x * 0.9 + y).sin() * 0.12;
            let a = cam.ground(x, y + wob);
            let c = cam.ground(x + seg * 1.2, y - wob);
            if let (Some((a, _)), Some((c, _))) = (a, c) {
                let m = [
                    (a[0] + c[0]) * 0.5,
                    (a[1] + c[1]) * 0.5 - thick * pen.ppp * 0.8,
                ];
                pen.lay(
                    a,
                    m,
                    c,
                    thick.clamp(0.7, 9.0),
                    col,
                    (0.25 + 0.7 * broken) * (life / 0.35).clamp(0.0, 1.0),
                    0.55,
                    key,
                );
                if broken > 0.3 {
                    // the foam behind the break, spread and thinning
                    let back = cam.ground(x + seg * 0.4, y + 0.6 + 0.8 * broken);
                    if let Some((q, _)) = back {
                        pen.dab(
                            q,
                            seg * px_m * 0.9 / pen.ppp,
                            0.0,
                            thick * 0.6,
                            mix(LAVENDER, PAPER, 0.5),
                            0.35 * broken,
                            key + 0.5,
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod rows_tests {
    use super::*;
    use crate::beach::Camera;

    /// A zero size or scale stepped the ground's rows by nothing and the painting never finished (steam
    /// press: regression).
    #[test]
    fn the_rows_end_at_any_size_or_scale() {
        for (w, h) in [
            (0.0, 0.0),
            (1.0, 1.0),
            (1.0, 4000.0),
            (4000.0, 1.0),
            (1170.0, 2532.0),
        ] {
            for ppp in [0.0, 1e-9, 1.0, 3.0] {
                for cam in [Camera::new(0.0, w, h), Camera::landward(0.0, w, h)] {
                    let rows = Rows::new(&cam, ppp);
                    // every row steps on by a pixel at least, so the loop ends without its cap
                    let steps = rows.sand.iter().chain(&rows.sea).map(|r| r.1);
                    assert!(steps.clone().all(|s| s >= 1.0), "{w}x{h} at {ppp}");
                    assert!(rows.sand.len() + rows.sea.len() <= 4000, "{w}x{h} at {ppp}");
                }
            }
        }
    }
}
