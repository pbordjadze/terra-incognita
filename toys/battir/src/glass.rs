//! The slipping glasses: what moves, painted on glass laid over the photograph and slid by the
//! lanternist, as moving slides were made (SOURCES.md). The water is a banded glass drawn along under a
//! cut channel, so light marches down it; figures and birds are lever slides, two poses swapped by a lever;
//! the train is a panorama slid across. Each is laid on both plates of the dissolving view: by day in the
//! print's sepia and the colourist's dyes, by night washed blue with its lamps painted in yellow.

use crate::life::Life;
use crate::scene::{self, riser, wall, POOL, SPINE, STICK};
use crate::valley::{Valley, PLOTS, TERRACES};
use toy_kit::paint::Painter;

/// The design unit: a 400th of the slide's width.
pub struct Pen<'a> {
    pub painter: &'a mut Painter,
    pub w: f32,
    pub h: f32,
    pub night: bool,
    pub t: f32,
    /// How much bigger than the design unit a thing is drawn (the creatures, near the glass).
    pub zoom: f32,
}

/// The print's sepia (slide.wgsl `sepia`), the same.
fn sepia(l: f32) -> [f32; 3] {
    let x = l.clamp(0.0, 1.0);
    let lo = [0.13, 0.08, 0.05];
    let mid = [0.60, 0.44, 0.29];
    let hi = [0.99, 0.95, 0.86];
    let (a, b, f) = if x < 0.5 {
        (lo, mid, x * 2.0)
    } else {
        (mid, hi, (x - 0.5) * 2.0)
    };
    [
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
    ]
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub const LEAF: [f32; 3] = [0.58, 0.9, 0.48];
pub const DRY_LEAF: [f32; 3] = [1.0, 0.86, 0.5];
pub const OLIVE_LEAF: [f32; 3] = [0.68, 0.86, 0.62];
pub const DRESS: [f32; 3] = [0.95, 0.58, 0.62];
pub const WATER: [f32; 3] = [0.70, 0.86, 1.0];
pub const PLAIN: [f32; 3] = [1.0, 1.0, 1.0];
pub const AUBERGINE: [f32; 3] = [0.75, 0.55, 0.85];

impl Pen<'_> {
    fn colour(&self, lum: f32, dye: [f32; 3], a: f32) -> [f32; 4] {
        if self.night {
            let l = (lum * 0.34 + 0.015) * 1.6;
            let l = l.clamp(0.0, 1.0);
            let lo = [0.02, 0.03, 0.08];
            let hi = [0.46, 0.58, 0.86];
            return [
                lo[0] + (hi[0] - lo[0]) * l,
                lo[1] + (hi[1] - lo[1]) * l,
                lo[2] + (hi[2] - lo[2]) * l,
                a,
            ];
        }
        let c = sepia(lum);
        let s = 0.9 * smooth(0.12, 0.6, lum);
        [
            c[0] * (1.0 + (dye[0] - 1.0) * s),
            c[1] * (1.0 + (dye[1] - 1.0) * s),
            c[2] * (1.0 + (dye[2] - 1.0) * s),
            a,
        ]
    }

    /// A point of the slide (u, v) on this plate, px.
    pub fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [
            q[0] * self.w,
            q[1] * self.h + if self.night { self.h } else { 0.0 },
        ]
    }

    /// Design units to px.
    pub fn k(&self) -> f32 {
        self.w / 400.0 * self.zoom
    }

    pub fn disc(&mut self, q: [f32; 2], r: f32, lum: f32, dye: [f32; 3], a: f32) {
        let c = self.colour(lum, dye, a);
        let (p, k) = (self.at(q), self.k());
        self.painter.disc(p, r * k, 0.7 * k, c);
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, lum: f32, dye: [f32; 3], alpha: f32) {
        let c = self.colour(lum, dye, alpha);
        let (pa, pb, k) = (self.at(a), self.at(b), self.k());
        self.painter.line(pa, pb, r * k, 0.6 * k, c);
    }

    /// A lamp painted on the night plate in yellow (light, added); nothing by day.
    pub fn lamp(&mut self, q: [f32; 2], r: f32, strength: f32) {
        if self.night {
            let (p, k) = (self.at(q), self.k());
            self.painter
                .glow(p, p, r * k, 2.5 * r * k, [1.0, 0.78, 0.36, 0.55 * strength]);
            self.painter
                .glow(p, p, 0.4 * r * k, 0.6 * k, [1.0, 0.92, 0.6, strength]);
        }
    }

    /// Water's light: on the day plate the sky's glint in it, on the night the moon's.
    pub fn shine(&mut self, a: [f32; 2], b: [f32; 2], r: f32, strength: f32) {
        let (pa, pb, k) = (self.at(a), self.at(b), self.k());
        let c = if self.night {
            [0.6, 0.72, 1.0, 0.5 * strength]
        } else {
            [1.0, 0.98, 0.92, 0.55 * strength]
        };
        self.painter.glow(pa, pb, r * k, 0.8 * k, c);
    }
}

/// The aspect of the slide (its height over its width), for round things.
fn aspect(pen: &Pen) -> f32 {
    pen.h / pen.w
}

/// The water down the spine and along the branches: a banded glass slid under the channel's cut, bands
/// of light marching downhill as fast as the water runs, as bright as there is water.
pub fn water(pen: &mut Pen, v: &Valley) {
    let t = pen.t;
    let top = [SPINE, POOL[3]];
    let mut a = top;
    for j in 0..TERRACES + 1 {
        let flow = if j == 0 {
            v.out
        } else {
            v.spine[(j - 1).min(TERRACES - 1)]
        };
        let b = [SPINE, riser(j as f32 + 0.999, SPINE) - 0.002];
        if j < TERRACES {
            run(pen, a, b, flow.min(v.spine[j] * 1.5 + 0.01), t, 1.8);
        } else if v.tail > 0.005 {
            run(pen, a, [SPINE, scene::RAIL - 0.03], v.tail, t, 1.8);
        }
        // the little fall over each riser's wall
        if j < TERRACES && v.spine[j] > 0.01 {
            let f = riser(j as f32 + 1.0, SPINE);
            let s = (v.spine[j] * 4.0).min(1.0);
            let wf = wall(j as f32 + 1.0);
            pen.shine([SPINE, f], [SPINE, f + wf], 1.6 * s + 0.3, s);
            let foam = 0.5 + 0.5 * (t * 23.0 + j as f32).sin();
            pen.disc([SPINE, f + wf], 1.8 + foam, 0.95, WATER, 0.6 * s);
        }
        a = [SPINE, riser(j as f32 + 1.0, SPINE) + wall(j as f32 + 1.0)];
    }
    for p in 0..PLOTS {
        let flow = v.branch[p];
        if flow < 0.003 {
            continue;
        }
        let (u0, u1) = scene::plot_span(p);
        let (from, to) = if p % 2 == 0 {
            (u1 + 0.03, u0)
        } else {
            (u0 - 0.03, u1)
        };
        let n = 6;
        for i in 0..n {
            let ua = from + (to - from) * i as f32 / n as f32;
            let ub = from + (to - from) * (i + 1) as f32 / n as f32;
            run(
                pen,
                [ua, scene::branch_v(p, ua)],
                [ub, scene::branch_v(p, ub)],
                flow,
                t,
                1.1,
            );
        }
        // the water let in through the gap at the sluice stone, spreading over the soil
        let mid = (u0 + u1) * 0.5;
        let (rt, rb) = scene::plot_rows(p, mid);
        let spread = (flow * 6.0).min(1.0);
        for i in 0..5 {
            let u = u0 + (u1 - u0) * (0.1 + 0.2 * i as f32);
            let wob = 0.004 * ((t * 1.3 + i as f32 * 1.7).sin());
            let y = rt + (rb - rt) * (0.25 + 0.5 * ((i * 7) % 5) as f32 / 5.0) + wob;
            pen.shine([u - 0.02, y], [u + 0.02, y], 0.8, 0.5 * spread);
        }
        // without the walls it runs on down the slope
        if v.runoff[p] > 0.005 {
            let s = (v.runoff[p] * 8.0).min(1.0);
            for i in 0..4 {
                let u = u0 + (u1 - u0) * (0.15 + 0.23 * i as f32);
                let y0 = scene::plot_rows(p, u).1 - 0.01;
                let drip = (t * 0.7 + i as f32 * 0.31).fract();
                pen.shine([u, y0], [u + 0.004, y0 + 0.03 + 0.04 * drip], 0.9, s);
            }
        }
    }
}

/// One run of water from `a` to `b`: the channel's line lit by the bands that march along it.
fn run(pen: &mut Pen, a: [f32; 2], b: [f32; 2], flow: f32, t: f32, width: f32) {
    if flow < 0.003 {
        return;
    }
    let s = (flow * 6.0).sqrt().min(1.0);
    pen.line(a, b, width * 1.1, 0.2, WATER, 0.9 * s);
    pen.line(a, b, width * 0.75, 0.7, WATER, 0.95 * s);
    let len = ((b[0] - a[0]).hypot((b[1] - a[1]) * aspect(pen)) * 400.0).max(1.0);
    let bands = (len / 7.0).ceil() as usize;
    let speed = 2.2 + 3.0 * s;
    for i in 0..bands {
        let f = ((i as f32 + t * speed) / bands as f32).fract();
        let g = (f + 3.5 / len).min(1.0);
        let pa = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
        let pb = [a[0] + (b[0] - a[0]) * g, a[1] + (b[1] - a[1]) * g];
        pen.shine(pa, pb, width * 0.6, 1.4 * s);
    }
}

/// The pool's water: the spring's spout in, rings where it falls, and when let out, a swirl at the
/// outlet; and the stick, read when touched.
pub fn pool(pen: &mut Pen, v: &Valley, life: &Life) {
    let t = pen.t;
    let lev = POOL[3] - 0.012 - (POOL[3] - POOL[1] - 0.02) * (0.12 + 0.86 * v.pool);
    let lev = lev.max(POOL[1] + 0.012);
    let inlet = [POOL[0] + 0.02, lev];
    if v.on[0] {
        pen.line(
            [POOL[0] + 0.005, POOL[1] + 0.012],
            inlet,
            0.9,
            0.85,
            WATER,
            0.8,
        );
        let r = (t * 1.3).fract();
        pen.painter_ring(inlet, 2.0 + 7.0 * r, 0.6, 1.0 - r);
    }
    if v.open && v.out > 0.01 {
        let c = [SPINE, POOL[3] - 0.01];
        for i in 0..3 {
            let r = ((t * 0.9 + i as f32 / 3.0) % 1.0) * 10.0 + 2.0;
            pen.painter_ring(c, r, 0.7, 0.6 * (v.out * 4.0).min(1.0));
        }
    }
    // the stick: a post banded in notches up its length, standing proud of the rim; read, the notches
    // under the water's line light one by one from the floor up, and the line itself flashes
    let base = POOL[3] - 0.010;
    let top = POOL[1] - 0.05;
    let a = aspect(pen);
    pen.line([STICK, top], [STICK, base], 2.4, 0.16, PLAIN, 1.0);
    pen.disc([STICK, top], 2.8, 0.16, PLAIN, 1.0);
    let read = (2.4 - life.stick).max(0.0) / 0.9;
    let span = base - (POOL[1] + 0.008);
    for i in 0..9 {
        let y = base - span * i as f32 / 8.0;
        let under = y >= lev - 0.002;
        let lit = life.stick > 0.0 && under && read * 9.0 >= i as f32;
        let w = if i % 2 == 0 { 0.013 } else { 0.009 };
        pen.line(
            [STICK - w, y],
            [STICK + w, y],
            0.9,
            if lit { 0.98 } else { 0.82 },
            PLAIN,
            0.95,
        );
        if lit {
            pen.shine([STICK - w, y], [STICK + w, y], 1.4, life.stick.min(1.0));
        }
    }
    if life.stick > 0.0 && read >= 1.0 {
        let s = life.stick.min(1.0);
        pen.shine([POOL[0] + 0.01, lev], [POOL[2] - 0.01, lev], 1.6, s);
        pen.painter_ring([STICK, lev + 0.002 / a], 4.0 + 10.0 * (1.0 - s), 0.8, s);
    }
}

impl Pen<'_> {
    /// A ring of water light (px radius in design units).
    pub fn painter_ring(&mut self, q: [f32; 2], r: f32, width: f32, strength: f32) {
        let (p, k) = (self.at(q), self.k());
        let c = if self.night {
            [0.5, 0.62, 0.95, 0.4 * strength]
        } else {
            [1.0, 0.98, 0.92, 0.45 * strength]
        };
        // squashed by the view down onto the water: two rings, one a little wider than tall
        self.painter.glow_ring(p, r * k, width * k, 0.6 * k, c);
    }
}

/// The aubergines in their rows: standing or wilting with their soil's water, grown over the days since
/// their last turn, the fruit dark under the leaves once grown.
pub fn plants(pen: &mut Pen, v: &Valley, rows: &[(usize, [f32; 2])]) {
    let a = aspect(pen);
    for &(p, q) in rows {
        let g = v.growth[p];
        let stand = v.turgor[p];
        let r = (3.0 + 4.4 * g) * scene::near(q[1]);
        let droop = (1.0 - stand) * 0.6;
        let dy = |d: f32| d * r / 400.0 / a;
        // the stem and its shadow
        pen.disc([q[0] + 0.004, q[1] + dy(0.5)], r * 0.8, 0.3, PLAIN, 0.35);
        // the leaves: big, soft, drooping to the ground when thirsty
        // thirsty, the leaves hang yellowing; watered, they stand dark and green
        let lum = 0.58 - 0.18 * stand;
        let dye = [
            DRY_LEAF[0] + (LEAF[0] - DRY_LEAF[0]) * stand,
            DRY_LEAF[1] + (LEAF[1] - DRY_LEAF[1]) * stand,
            DRY_LEAF[2] + (LEAF[2] - DRY_LEAF[2]) * stand,
        ];
        let spread = 1.0 + droop * 0.6;
        for (i, &(x, y)) in [
            (-0.9, -0.5),
            (0.9, -0.6),
            (0.0, -1.2),
            (-0.4, -0.1),
            (0.5, -0.05),
        ]
        .iter()
        .enumerate()
        {
            let ox = x * r * spread / 400.0;
            let oy = dy(y * (1.0 - droop) + droop * 0.6);
            pen.disc(
                [q[0] + ox, q[1] + oy],
                r * (0.62 - 0.05 * i as f32),
                lum - 0.04 * i as f32,
                dye,
                1.0,
            );
        }
        if g > 0.55 {
            let f = ((g - 0.55) / 0.45).min(1.0);
            pen.disc(
                [q[0] + 0.3 * r / 400.0, q[1] + dy(0.3)],
                1.1 + 1.0 * f,
                0.12,
                AUBERGINE,
                0.95,
            );
        }
    }
}

/// The olives: twisted trunks and grey crowns, shaken when touched; their shadows on the soil.
pub fn olives(pen: &mut Pen, life: &Life) {
    let a = aspect(pen);
    for (i, o) in life.olives().iter().enumerate() {
        let s = o.size * scene::near(o.at[1]);
        let sh = life.shake[i];
        let sway = sh * (pen.t * 26.0).sin() * 0.006;
        let base = o.at;
        let dy = |d: f32| d / 400.0 / a;
        // its shadow thrown across the soil, wide and broken
        for j in 0..3 {
            let x = base[0] + (0.006 + 0.012 * j as f32) * s;
            pen.disc(
                [x, base[1] + dy(1.5)],
                (5.0 - j as f32) * s,
                0.3,
                PLAIN,
                0.3,
            );
        }
        let crown = [base[0] + sway, base[1] - dy(13.0 * s)];
        // a gnarled trunk: two stems twisting apart from one foot
        let fork = [base[0] + 0.002 * s, base[1] - dy(4.0 * s)];
        pen.line(base, fork, 2.2 * s, 0.16, PLAIN, 1.0);
        pen.line(
            fork,
            [base[0] - 0.012 * s + sway * 0.5, base[1] - dy(10.0 * s)],
            1.3 * s,
            0.2,
            PLAIN,
            1.0,
        );
        pen.line(
            fork,
            [base[0] + 0.011 * s + sway * 0.5, base[1] - dy(11.0 * s)],
            1.1 * s,
            0.22,
            PLAIN,
            1.0,
        );
        // the crown: broad and ragged, clumps of grey leaves with sky between, dark beneath, silver on top
        let mut seed = o.seed;
        for _ in 0..12 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let rx = ((seed >> 9) & 0xff) as f32 / 255.0 - 0.5;
            let ry = ((seed >> 17) & 0xff) as f32 / 255.0 - 0.5;
            let rr = ((seed >> 25) & 0x7f) as f32 / 127.0;
            let q = [
                crown[0] + rx * 0.085 * s,
                crown[1] + dy(ry * 9.0 * s - 2.0 * rx.abs() * s),
            ];
            let lum = 0.3 + 0.32 * (0.5 - ry) + 0.06 * rr;
            pen.disc(q, (2.6 + 2.2 * rr) * s, lum, OLIVE_LEAF, 1.0);
        }
    }
}

/// A woman of the day's family at its plot's sluice, lifting its stone: a lever slide's two poses.
pub fn keeper(pen: &mut Pen, v: &Valley) {
    if v.light() < 0.3 {
        return;
    }
    let p = v.target();
    let (u0, u1) = scene::plot_span(p);
    let left = p.is_multiple_of(2);
    let u = if left { u1 + 0.012 } else { u0 - 0.012 };
    let y = scene::branch_v(p, u) + 0.004;
    let working = v.branch[p] > 0.01 || v.open;
    let bent = working && (pen.t * 1.1).fract() < 0.5;
    figure(pen, [u, y], bent, if left { -1.0 } else { 1.0 });
}

/// A figure in the long dress and white head veil of a village woman, standing or bent to the stone.
pub fn figure(pen: &mut Pen, foot: [f32; 2], bent: bool, facing: f32) {
    let a = aspect(pen);
    let z = 1.5 * scene::near(foot[1]);
    let dy = |d: f32| d * z / 400.0 / a;
    let lean = z * if bent { 3.0 * facing } else { 0.0 };
    let hip = [foot[0], foot[1] - dy(8.0)];
    let neck = [
        foot[0] + lean / 400.0,
        foot[1] - dy(if bent { 13.0 } else { 16.0 }),
    ];
    pen.line([foot[0], foot[1] - dy(1.0)], hip, 2.6 * z, 0.18, DRESS, 1.0);
    pen.line(hip, neck, 2.0 * z, 0.2, DRESS, 1.0);
    // embroidered panel down the front
    pen.line(
        hip,
        [hip[0], hip[1] - dy(5.0)],
        0.6 * z,
        0.55,
        [1.0, 0.6, 0.6],
        0.9,
    );
    let head = [neck[0] + facing * 0.4 * z / 400.0, neck[1] - dy(2.4)];
    pen.disc(head, 2.3 * z, 0.94, PLAIN, 1.0);
    pen.line(
        head,
        [neck[0] - facing * 1.5 * z / 400.0, hip[1]],
        1.3 * z,
        0.92,
        PLAIN,
        0.95,
    );
    let hand = if bent {
        [foot[0] + facing * 5.0 * z / 400.0, foot[1] - dy(2.0)]
    } else {
        [foot[0] + facing * 3.0 * z / 400.0, foot[1] - dy(9.0)]
    };
    pen.line(
        [neck[0], neck[1] + dy(2.0)],
        hand,
        0.8 * z,
        0.22,
        DRESS,
        1.0,
    );
}

/// The creatures' size on the glass: drawn larger than life, as the lever slides were, to be seen.
const Z: f32 = 1.9;

/// The birds, goats, falling olives, smoke and rings.
pub fn creatures(pen: &mut Pen, life: &Life) {
    let a = aspect(pen);
    let dy = |d: f32| d * Z / 400.0 / a;
    pen.zoom = Z;
    for g in &life.goats {
        let up = g.hop * 0.4;
        let p = [g.p[0], g.p[1] - dy(4.0 * up)];
        let head = [p[0] + g.dir * 4.5 * Z / 400.0, p[1] - dy(3.0)];
        pen.line(
            [p[0] - g.dir * 2.5 * Z / 400.0, p[1]],
            [p[0] + g.dir * 2.5 * Z / 400.0, p[1]],
            2.0,
            0.1,
            PLAIN,
            1.0,
        );
        pen.line(
            [p[0] + g.dir * 2.5 * Z / 400.0, p[1]],
            head,
            1.0,
            0.1,
            PLAIN,
            1.0,
        );
        for x in [-2.0f32, 2.0] {
            pen.line(
                [p[0] + x * Z / 400.0, p[1]],
                [p[0] + x * Z / 400.0 + up * 0.003, p[1] + dy(4.0)],
                0.45,
                0.1,
                PLAIN,
                1.0,
            );
        }
    }
    for m in &life.motes {
        match m.kind {
            0 => pen.disc(m.p, 1.1, 0.1, PLAIN, 1.0),
            1 => {
                let f = m.age / 4.0;
                pen.disc(m.p, 3.0 + 9.0 * f, 0.78, PLAIN, 0.4 * (1.0 - f));
            }
            2 => {
                let f = m.age / 1.6;
                pen.painter_ring(m.p, 2.0 + 14.0 * f, 0.6, 1.0 - f);
            }
            _ => {
                let f = m.age;
                pen.disc(m.p, 2.0 + 5.0 * f, 0.8, PLAIN, 0.35 * (1.0 - f));
            }
        }
    }
    for b in &life.birds {
        let wings = ((b.age * if b.kind == 1 { 9.0 } else { 6.0 } + b.phase) % 1.0) < 0.5;
        let s = if b.kind == 1 { 2.4 } else { 3.2 };
        let tilt = if wings { -1.2 } else { 1.0 };
        let dir = b.v[0].signum();
        if b.kind == 1 {
            pen.disc(b.p, 1.6, 0.5, PLAIN, 1.0);
            pen.disc(
                [b.p[0] + dir * 1.4 * Z / 400.0, b.p[1] - dy(0.6)],
                0.9,
                0.5,
                PLAIN,
                1.0,
            );
        }
        pen.line(
            b.p,
            [b.p[0] - s * Z / 400.0, b.p[1] + dy(tilt * s * 0.5)],
            0.5,
            0.12,
            PLAIN,
            1.0,
        );
        pen.line(
            b.p,
            [b.p[0] + s * Z / 400.0, b.p[1] + dy(tilt * s * 0.5)],
            0.5,
            0.12,
            PLAIN,
            1.0,
        );
    }
    pen.zoom = 1.0;
}

/// The 1930s train along the valley floor: an engine and four coaches slid across as a panorama strip.
pub fn train(pen: &mut Pen, life: &Life) {
    let Some(t) = &life.train else {
        return;
    };
    let a = aspect(pen);
    let z = 2.0;
    let dy = |d: f32| d * z / 400.0 / a;
    let y = scene::RAIL - 0.001;
    let wy = y + dy(1.0);
    let at = |x: f32| [x, y - dy(4.0)];
    // the engine at the front, its coaches behind
    let front = t.x;
    let back = -t.dir;
    let eng0 = front + back * 0.06 * z;
    pen.line(at(front), at(eng0), 3.6 * z, 0.1, PLAIN, 1.0);
    pen.line(
        [front + back * 0.012 * z, y - dy(7.0)],
        [front + back * 0.012 * z, y - dy(11.0)],
        1.2 * z,
        0.08,
        PLAIN,
        1.0,
    );
    pen.line(
        [eng0 - back * 0.012 * z, y - dy(9.5)],
        [eng0 - back * 0.004 * z, y - dy(9.5)],
        3.0 * z,
        0.12,
        PLAIN,
        1.0,
    );
    for c in 0..4 {
        let c0 = eng0 + back * (0.01 + 0.075 * c as f32) * z;
        let c1 = c0 + back * 0.066 * z;
        pen.line(
            [c0, y - dy(5.0)],
            [c1, y - dy(5.0)],
            4.2 * z,
            0.55,
            STONE,
            1.0,
        );
        for w in 0..5 {
            let wx = c0 + (c1 - c0) * (0.15 + 0.17 * w as f32);
            pen.disc([wx, y - dy(6.0)], 0.8 * z, 0.12, PLAIN, 1.0);
            if pen.night {
                pen.lamp([wx, y - dy(6.0)], 1.0, 0.5);
            }
        }
        pen.disc([c0 + (c1 - c0) * 0.2, wy], 1.2 * z, 0.08, PLAIN, 1.0);
        pen.disc([c0 + (c1 - c0) * 0.8, wy], 1.2 * z, 0.08, PLAIN, 1.0);
    }
    for w in 0..3 {
        pen.disc(
            [front + back * (0.012 + 0.018 * w as f32) * z, wy],
            1.7 * z,
            0.08,
            PLAIN,
            1.0,
        );
    }
    pen.lamp([front, y - dy(4.0)], 2.2 * z, 1.0);
}

const STONE: [f32; 3] = [0.95, 0.9, 0.8];

/// The night plate's own painting: the moon, stars, the lamps in windows, the tower's lamp.
pub fn night(pen: &mut Pen, life: &Life, v: &Valley) {
    if !pen.night {
        return;
    }
    let (_, f) = v.day();
    // the moon across the night sky, a little different each night
    let m = ((f - 0.68) / 0.32).clamp(0.0, 1.0);
    let mx = 0.15 + 0.7 * m;
    let my = 0.1 - 0.06 * (m * std::f32::consts::PI).sin();
    let (p, k) = (pen.at([mx, my]), pen.k());
    pen.painter
        .glow(p, p, 30.0 * k, 30.0 * k, [0.55, 0.65, 0.95, 0.25]);
    pen.painter
        .disc(p, 9.0 * k, 0.8 * k, [0.92, 0.94, 0.98, 1.0]);
    // the same stars every night: one sky
    let mut s: u32 = 0x5eed_0001;
    for _ in 0..90 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let u = (s & 0xffff) as f32 / 65535.0;
        let vv = ((s >> 16) & 0xffff) as f32 / 65535.0 * 0.15;
        if vv < scene::HILLS - 0.01 {
            let tw = 0.6 + 0.4 * ((pen.t * 3.0 + u * 40.0).sin());
            let q = pen.at([u, vv]);
            pen.painter
                .glow(q, q, 0.7 * k, 0.5 * k, [0.85, 0.9, 1.0, 0.7 * tw]);
        }
    }
    for (i, h) in life.houses().iter().enumerate() {
        if life.lamps[i] || life.doors[i] > 0.0 {
            let w = h.r[2] - h.r[0];
            let q = [h.r[0] + w * 0.48, h.r[1] + (h.r[3] - h.r[1]) * 0.35];
            pen.lamp(q, 1.6, if life.lamps[i] { 1.0 } else { 0.6 });
        }
        if life.doors[i] > 0.0 {
            let q = [h.r[0] + w_of(h) * 0.5, h.r[3] - 0.006];
            pen.lamp(q, 2.4, (life.doors[i] / 2.5).min(1.0));
        }
    }
    if life.tower_lamp {
        let base = scene::tower_base() - 0.01;
        pen.lamp([scene::TOWER.0 - 0.006, base], 2.6, 1.0);
    }
}

fn w_of(h: &scene::House) -> f32 {
    h.r[2] - h.r[0]
}

/// A figure on the watchtower's roof, waving when called.
pub fn tower(pen: &mut Pen, life: &Life) {
    if life.tower_wave <= 0.0 {
        return;
    }
    let base = scene::tower_base() - 0.058;
    let up = (pen.t * 3.0).fract() < 0.5;
    let a = aspect(pen);
    let dy = |d: f32| d / 400.0 / a;
    let foot = [scene::TOWER.0, base];
    pen.line(foot, [foot[0], foot[1] - dy(10.0)], 1.8, 0.18, PLAIN, 1.0);
    pen.disc([foot[0], foot[1] - dy(12.0)], 1.8, 0.85, PLAIN, 1.0);
    let hand = if up {
        [foot[0] + 0.012, foot[1] - dy(17.0)]
    } else {
        [foot[0] + 0.014, foot[1] - dy(12.0)]
    };
    pen.line([foot[0], foot[1] - dy(9.0)], hand, 0.7, 0.2, PLAIN, 1.0);
}
