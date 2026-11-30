//! The sets, drawn as Zeman's crew lined theirs: the glacier and every berg a cut-out of paper with its
//! lines rolled on (`ink::hatch`, in the piece's own frame, so a rolling berg's lines roll with it and the
//! glacier's slide with its flow), heavier toward the side away from the low sun, darker under water, darkest
//! on the wet underside a roll turns up; outlines cut firm on the shadow side and fine on the lit side, as the
//! engravers after Riou and Benett cut them. Crevasses are uncut black; spray is paper with a few nicks.

use crate::body::{Body, Kind};
use crate::fjord::{self, Fjord};
use crate::ink::{hatch, Ink, INK, PAPER};

/// Where the light comes from (a unit vector, y up): the low sun, from the left, behind cloud.
const SUN: [f32; 2] = [-0.8, 0.6];

/// The plate's projection: px a metre, the world x at the left edge, the waterline (px), px a point.
#[derive(Clone, Copy)]
pub struct View {
    pub s: f32,
    pub x0: f32,
    pub wl: f32,
    pub pt: f32,
    pub w: f32,
    pub h: f32,
}

impl View {
    pub fn of(width: u32, height: u32, ppp: f64) -> View {
        let (w, h) = (width as f32, height as f32);
        // close on the front and the waterline: the sill to the front across, the slabs' draft below and
        // the sky and the brash large above; the deep basin's floor and the rock under it cut away
        let wl = 0.52 * h;
        let s = (w / fjord::VIEW_W).min((h - wl) / 560.0);
        View {
            s,
            x0: fjord::VIEW_CX - w * 0.5 / s,
            wl,
            pt: ppp as f32,
            w,
            h,
        }
    }
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [(p[0] - self.x0) * self.s, self.wl - p[1] * self.s]
    }
    pub fn world(&self, q: [f32; 2]) -> [f32; 2] {
        [q[0] / self.s + self.x0, (self.wl - q[1]) / self.s]
    }
    /// The horizon (px): the far end of the fjord, above the waterline.
    pub fn horizon(&self) -> f32 {
        self.wl - 0.2 * self.h
    }
    pub fn right(&self) -> f32 {
        self.x0 + self.w / self.s
    }
}

/// A splash's drop or a burst of white water: paper with a nick of shadow, falling.
#[derive(Clone, Copy)]
pub struct Spray {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub r: f32,
    pub life: f32,
}

/// Rolled lines across a shape: `tone(world point) -> 0..1` sets each piece's weight (a share of the pitch).
fn rolled(
    ink: &mut Ink,
    v: &View,
    poly_px: &[[f32; 2]],
    ang: f32,
    gap: f32,
    phase: f32,
    tone: impl Fn([f32; 2]) -> f32,
) {
    let piece = 5.0 * v.pt;
    let mut segs: Vec<([f32; 2], [f32; 2], f32)> = Vec::new();
    hatch(poly_px, ang, gap, phase, piece, |a, b| {
        let m = v.world([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
        segs.push((a, b, tone(m)));
    });
    for (a, b, t) in segs {
        let w = t.clamp(0.0, 0.95) * gap;
        if w > 0.15 {
            ink.line(a, b, w, INK);
        }
    }
}

/// The outline: each edge cut heavy where it faces away from the sun, fine where it faces it.
fn outline(ink: &mut Ink, v: &View, world: &[[f32; 2]], heavy: f32) {
    let n = world.len();
    let mut area = 0.0;
    for i in 0..n {
        let (a, b) = (world[i], world[(i + 1) % n]);
        area += a[0] * b[1] - b[0] * a[1];
    }
    let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
    for i in 0..n {
        let (a, b) = (world[i], world[(i + 1) % n]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let out = [sgn * d[1] / l, -sgn * d[0] / l];
        let lit = out[0] * SUN[0] + out[1] * SUN[1];
        let w = if lit > 0.1 { 0.7 } else { heavy } * v.pt;
        ink.line(v.px(a), v.px(b), w, INK);
    }
}

/// The glacier: its front, its top with the seracs and crevasses, down to the bed and off to the right.
pub fn glacier(ink: &mut Ink, v: &View, f: &Fjord) {
    let g = &f.glacier;
    let right = v.right() + 40.0;
    let world = glacier_shape(f, right);
    let top = f.surface(g.cliff);
    let px: Vec<[f32; 2]> = world.iter().map(|p| v.px(*p)).collect();
    ink.fill(&px, PAPER);
    let gap = 1.5 * v.pt;
    let slide = (g.travel * v.s).rem_euclid(gap);
    let front = g.front;
    rolled(ink, v, &px, std::f32::consts::FRAC_PI_2, gap, -slide, |m| {
        let bed = fjord::bed(m[0], true);
        let above = m[1] > 0.0;
        let mut t = if above {
            0.1
        } else {
            0.3 + 0.2 * (-m[1] / 700.0)
        };
        // the blue bands: old layers in the ice, bent by the flow, riding with it
        let xg = m[0] + g.travel;
        let band = ((m[1] * 0.045 + (xg * 0.004).sin() * 2.0).sin()).max(0.0);
        t += 0.12 * band * band * band;
        // the dirty ice at the bed
        if m[1] - bed < 45.0 {
            t = t.max(0.62);
        }
        // the face's shadow under the cliff, deepening into the hollow
        if !above && m[0] - front < 40.0 {
            t += 0.1;
        }
        t
    });
    glacier_layers(ink, v, f, right);
    outline(ink, v, &world, 2.0);
    glacier_marks(ink, v, f, right, top);
}

/// The glacier's section in the world: the top notched at the seracs, the bed, the face with its hollow and notch.
fn glacier_shape(f: &Fjord, right: f32) -> Vec<[f32; 2]> {
    let g = &f.glacier;
    let mut world: Vec<[f32; 2]> = Vec::new();
    let top = f.surface(g.cliff);
    // the top, from the cliff inland, notched at the seracs
    world.push([g.cliff, top]);
    for (i, &s) in g.seracs.iter().enumerate() {
        // the seracs stand apart: a V between each, the outermost's opening as its crack runs
        let dent = if i == 0 {
            12.0 + 26.0 * g.serac_crack.min(1.0)
        } else {
            14.0 + 8.0 * ((s * 0.37).sin() * 0.5 + 0.5)
        };
        let jag = 3.0 * (s * 1.7).sin();
        world.push([s - 5.0, f.surface(s) + jag]);
        world.push([s, f.surface(s) - dent]);
        world.push([s + 5.0, f.surface(s) - jag]);
    }
    world.push([right, f.surface(right)]);
    let bed_r = fjord::bed(right, true);
    world.push([right, bed_r]);
    // along the bed back to the face
    let mut x = right;
    while x > g.front + 20.0 {
        x -= 25.0;
        world.push([
            x.max(g.front + 20.0),
            fjord::bed(x.max(g.front + 20.0), true),
        ]);
    }
    // up the face: the hollow at the bed, the face, the foot, the notch, the cliff
    let b = fjord::bed(g.front, true);
    let steps = 10;
    for k in 0..=steps {
        let y = b + 2.0 + (k as f32 / steps as f32) * 150.0;
        world.push([f.face(y), y]);
    }
    for y in [-60.0f32, -14.0, -6.0, 0.0, 2.0, 8.0, 14.0] {
        world.push([f.face(y), y]);
    }
    world.push([g.cliff, top - 1.0]);
    world
}

/// The ice's old layers, bent by the flow and riding with it: fine broken lines from the face inland.
fn glacier_layers(ink: &mut Ink, v: &View, f: &Fjord, right: f32) {
    let g = &f.glacier;
    for k in 1..9 {
        let fr = k as f32 / 9.0;
        let mut prev: Option<[f32; 2]> = None;
        let mut x = g.front + 2.0;
        while x < right {
            let xg = x + g.travel;
            let y = f.surface(x) * (1.0 - fr)
                + fjord::bed(x, true) * fr
                + 9.0 * ((xg / 130.0) + fr * 7.0).sin()
                - 30.0 * fr * (-(x - g.front) / 120.0).exp();
            let inside = x > f.face(y) + 2.0;
            let p = v.px([x, y]);
            let gap = ((xg * 0.05 + k as f32 * 3.7).sin() * 43758.5).fract().abs() < 0.18;
            if let (Some(a), true, false) = (prev, inside, gap) {
                ink.line(a, p, 0.7 * v.pt, INK);
            }
            prev = Some(p);
            x += 8.0;
        }
    }
}

/// The crevasses, the outermost serac's crack and the cliff's fluting.
fn glacier_marks(ink: &mut Ink, v: &View, f: &Fjord, right: f32, top: f32) {
    let g = &f.glacier;
    // crevasses: uncut black wedges
    for c in &g.crevs {
        if c.x > right || c.depth < 4.0 {
            continue;
        }
        let top = f.surface(c.x);
        let half = 3.0 + c.depth * 0.03;
        let tip = [c.x + c.depth * 0.04, top - c.depth];
        let wedge = [
            v.px([c.x - half, top + 0.5]),
            v.px([c.x + half, top + 0.5]),
            v.px(tip),
        ];
        ink.fill(&wedge, INK);
        // a sliver of light down its lit wall
        let a = v.px([c.x + half * 0.6, top]);
        let b = v.px([tip[0] + 1.0, tip[1] + c.depth * 0.3]);
        ink.line(a, b, 0.6 * v.pt, PAPER);
    }
    // the outermost serac's crack, running down from the top
    if let Some(&s) = g.seracs.first() {
        let depth = g.serac_crack.min(1.0) * fjord::FREEBOARD * 0.9;
        let top = f.surface(s);
        let a = v.px([s, top]);
        let b = v.px([s - 2.0, top - depth]);
        ink.line(a, b, 1.4 * v.pt, INK);
    }
    // the cliff's face: ruled downward strokes of its fluting, cut fine (it faces the sun)
    let foot = v.px([g.cliff, 0.0]);
    let head = v.px([g.cliff, top]);
    for k in 0..3 {
        let dx = (2.0 + 3.0 * k as f32) * v.s;
        ink.line(
            [head[0] + dx, head[1] + 4.0 * v.pt],
            [foot[0] + dx, foot[1] - 3.0 * v.pt],
            0.5 * v.pt,
            INK,
        );
    }
}

/// A berg: its paper, its rolled lines turning with it, its outline.
/// A berg's edge drawn again over whatever was laid after it, so bergs touching stay apart.
pub fn edge(ink: &mut Ink, v: &View, b: &Body) {
    outline(ink, v, &b.world(), 1.4);
}

pub fn body(ink: &mut Ink, v: &View, b: &Body, sea_h: impl Fn(f32) -> f32) {
    let world = b.world();
    let px: Vec<[f32; 2]> = world.iter().map(|p| v.px(*p)).collect();
    ink.fill(&px, PAPER);
    let gap = 1.5 * v.pt;
    let ang = std::f32::consts::FRAC_PI_2 - b.ang;
    let n = [-(ang.sin()), ang.cos()];
    let c = v.px(b.pos);
    let phase = c[0] * n[0] + c[1] * n[1];
    let (lo, hi) = b.extent();
    let size = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1.0);
    // the wet edges (lately under water and now above it): the dark of clear, wet ice
    let m = world.len();
    let wet: Vec<(usize, f32)> = (0..m)
        .filter(|&k| b.wet[k] > 0.05)
        .map(|k| (k, b.wet[k]))
        .collect();
    let small = b.kind != Kind::Slab;
    rolled(ink, v, &px, ang, gap, phase, |q| {
        let under = q[1] < sea_h(q[0]);
        let r = [q[0] - b.pos[0], q[1] - b.pos[1]];
        let away = -(r[0] * SUN[0] + r[1] * SUN[1]) / (size * 0.5);
        let mut t = if under {
            0.26 + 0.3 * away.clamp(0.0, 1.0)
        } else {
            0.03 + 0.4 * away.clamp(0.0, 1.0).powi(2)
        };
        if !under {
            for &(k, w) in &wet {
                let a = world[k];
                let e = world[(k + 1) % m];
                let d = seg_dist(q, a, e);
                if d < size * 0.12 {
                    t = t.max(0.55 * w * (1.0 - d / (size * 0.12)));
                }
            }
        }
        if small {
            t *= 0.8;
        }
        t
    });
    // its layers, as they lay in the glacier: they turn with it, so a rolled slab shows them standing up
    if !small {
        let lang = -b.ang;
        let ln = [-(lang.sin()), lang.cos()];
        let lphase = c[0] * ln[0] + c[1] * ln[1] + b.id as f32 * 7.0;
        let lgap = 48.0 * v.s;
        let mut k = 0u32;
        hatch(&px, lang, lgap, lphase, 8.0 * v.pt, |a, e| {
            k = k.wrapping_add(1);
            let skip = ((k as f32 * 12.9898).sin() * 43758.5).fract().abs() < 0.2;
            if !skip {
                ink.line(a, e, 0.7 * v.pt, INK);
            }
        });
    }
    outline(ink, v, &world, if small { 1.4 } else { 2.0 });
    // the sea's line across what is under it
    let (x0, x1) = (lo[0], hi[0]);
    let steps = ((x1 - x0) / 8.0).ceil().clamp(2.0, 120.0) as usize;
    let mut prev: Option<[f32; 2]> = None;
    for k in 0..=steps {
        let x = x0 + (x1 - x0) * k as f32 / steps as f32;
        let y = sea_h(x);
        let q = [x, y];
        let inside = crate::body::inside(&world, q);
        let p = v.px(q);
        if let (Some(a), true) = (prev, inside) {
            ink.line(a, p, 0.8 * v.pt, INK);
        }
        prev = if inside { Some(p) } else { None };
    }
}

fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1])
        / (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-6))
    .clamp(0.0, 1.0);
    let d = [p[0] - a[0] - ab[0] * t, p[1] - a[1] - ab[1] * t];
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

/// Spray: paper blobs, each with a nick of shadow under it and a dot or two.
pub fn spray(ink: &mut Ink, v: &View, drops: &[Spray]) {
    for d in drops {
        let c = v.px(d.p);
        let r = (d.r * v.s).max(1.2 * v.pt) * (0.5 + 0.5 * d.life.min(1.0));
        let poly: Vec<[f32; 2]> = (0..8)
            .map(|k| {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                [c[0] + a.cos() * r, c[1] + a.sin() * r]
            })
            .collect();
        ink.fill(&poly, PAPER);
        // the shadow side's nick
        let a0 = -0.3f32;
        let pts: Vec<[f32; 2]> = (0..5)
            .map(|k| {
                let a = a0 + k as f32 * 0.45;
                [c[0] + a.cos() * r, c[1] + a.sin() * r]
            })
            .collect();
        ink.path(&pts, 0.9 * v.pt, INK);
    }
}

/// Brash ice on the cut's waterline: chips of paper riding the surface, an underline each.
pub fn brash(ink: &mut Ink, v: &View, floes: &[[f32; 3]], sea_h: impl Fn(f32) -> f32) {
    for f in floes {
        let (x, size, seed) = (f[0], f[1], f[2]);
        let y = sea_h(x);
        let tilt = (seed * 7.0).sin() * 0.15 + (sea_h(x + 4.0) - sea_h(x - 4.0)) * 0.1;
        let (s, c) = tilt.sin_cos();
        // a flat chip, longer than it is high, each its own: a jagged top, a deeper keel
        let r = |k: f32| ((seed * 91.7 + k * 13.1).sin() * 43758.5).fract().abs();
        let hw = size * (0.7 + 0.8 * r(1.0));
        let up = size * (0.1 + 0.12 * r(2.0));
        let dn = size * (0.25 + 0.15 * r(3.0));
        let local = [
            [-hw, 0.0],
            [-hw * (0.5 + 0.3 * r(4.0)), up * (0.6 + 0.6 * r(5.0))],
            [hw * (0.2 * r(6.0) - 0.1), up * (1.0 + 0.5 * r(7.0))],
            [hw * (0.5 + 0.3 * r(8.0)), up * 0.7],
            [hw, 0.0],
            [hw * 0.6, -dn],
            [-hw * (0.3 + 0.3 * r(9.0)), -dn * (0.8 + 0.3 * r(10.0))],
        ];
        let world: Vec<[f32; 2]> = local
            .iter()
            .map(|p| [x + p[0] * c - p[1] * s, y + p[0] * s + p[1] * c])
            .collect();
        let px: Vec<[f32; 2]> = world.iter().map(|p| v.px(*p)).collect();
        ink.fill(&px, PAPER);
        outline(ink, v, &world, 1.2);
    }
}
