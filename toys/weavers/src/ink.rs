//! The pen and the brush: how a line of ink is laid on the drawtoon's paper (a nib pressed harder in the
//! middle of a stroke, a little pool where it lifts), how a wash is brushed, and the figures the
//! cartoonist draws again for every exposure: the weavers, the genet, the falcon, the sun and the moon.

use crate::nest::{self, mix, unit};
use toy_kit::paint::Painter;

/// The page on the screen: world units (the page's width is 1, the ground at 0, up is up) to pixels.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub s: f64,
    pub ox: f64,
    pub oy: f64,
    pub w: f64,
    pub h: f64,
    pub ppp: f64,
}

impl View {
    pub fn new(w: f64, h: f64, ppp: f64) -> View {
        // close on the nest: it spans the page, the ground near the bottom, sky only over the crown
        let s = (w / 0.84).min(h / 1.45).max(1.0);
        View {
            s,
            ox: w * 0.5,
            oy: h * 0.9,
            w,
            h,
            ppp: ppp.max(0.5),
        }
    }
    pub fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [
            (self.ox + p[0] * self.s) as f32,
            (self.oy - p[1] * self.s) as f32,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [(px[0] - self.ox) / self.s, (self.oy - px[1]) / self.s]
    }
    /// How far across the page reaches at this size (world x of the screen's edges).
    pub fn reach(&self) -> f64 {
        self.ox / self.s
    }
    /// The page's top and bottom in world y.
    pub fn top(&self) -> f64 {
        self.oy / self.s
    }
    pub fn bottom(&self) -> f64 {
        (self.oy - self.h) / self.s
    }
}

/// The inks: India ink, then the four friends' coloured inks (vermilion, ultramarine, viridian, violet).
pub const INKS: [[f32; 3]; 5] = [
    [0.07, 0.06, 0.06],
    [0.80, 0.21, 0.09],
    [0.12, 0.22, 0.64],
    [0.04, 0.46, 0.34],
    [0.44, 0.16, 0.54],
];
pub const PENCIL: [f32; 3] = [0.40, 0.40, 0.43];
/// The colourists' washes.
pub const STRAW: [f32; 3] = [0.74, 0.60, 0.34];
pub const SAND: [f32; 3] = [0.80, 0.36, 0.16];
pub const BARK: [f32; 3] = [0.30, 0.24, 0.20];
pub const LEAF: [f32; 3] = [0.55, 0.62, 0.36];
pub const BUFF: [f32; 3] = [0.80, 0.68, 0.50];
pub const EMBER: [f32; 3] = [0.95, 0.45, 0.12];
pub const FROST: [f32; 3] = [0.92, 0.95, 1.0];
pub const WHITE: [f32; 3] = [0.98, 0.96, 0.90];

pub fn ink(owner: u8) -> [f32; 3] {
    match owner {
        // a friend gone: their straws keep their ink, the work still theirs
        5..=8 => INKS[owner as usize - 4],
        _ => INKS[(owner as usize).min(INKS.len() - 1)],
    }
}

pub fn lerp3(a: [f32; 3], b: [f32; 3], f: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
    ]
}

/// A stroke of the pen along `pts` (world), `w` its widest (world), laid as far as `upto` (0..1) of its
/// length: thin where the nib lands and lifts, fuller in the middle, a small pool at the lift.
pub fn pen(p: &mut Painter, v: &View, pts: &[[f64; 2]], w: f64, col: [f32; 3], a: f32, upto: f64) {
    if pts.len() < 2 || upto <= 0.0 || a <= 0.0 {
        return;
    }
    let mut len = 0.0;
    for k in 1..pts.len() {
        len += nest::dist2(pts[k - 1], pts[k]).sqrt();
    }
    if len <= 0.0 {
        return;
    }
    let stop = len * upto.min(1.0);
    let c = [col[0], col[1], col[2], a];
    let soft = (0.55 * v.ppp) as f32;
    let mut run = 0.0;
    let mut last = pts[0];
    for k in 1..pts.len() {
        let seg = nest::dist2(pts[k - 1], pts[k]).sqrt();
        if seg <= 0.0 {
            continue;
        }
        let steps = ((seg * v.s / (3.0 * v.ppp)).ceil() as usize).clamp(1, 24);
        for i in 1..=steps {
            let f = i as f64 / steps as f64;
            let q = [
                pts[k - 1][0] + (pts[k][0] - pts[k - 1][0]) * f,
                pts[k - 1][1] + (pts[k][1] - pts[k - 1][1]) * f,
            ];
            let at = run + seg * f;
            let (q, last_step) = if at >= stop {
                let g = ((stop - run) / seg).clamp(0.0, 1.0);
                (
                    [
                        pts[k - 1][0] + (pts[k][0] - pts[k - 1][0]) * g,
                        pts[k - 1][1] + (pts[k][1] - pts[k - 1][1]) * g,
                    ],
                    true,
                )
            } else {
                (q, false)
            };
            let u = (at.min(stop) / len).clamp(0.0, 1.0);
            let press = 0.35 + 0.65 * (std::f64::consts::PI * u).sin().powf(0.6);
            let r = (w * 0.5 * press * v.s).max(0.45 * v.ppp) as f32;
            p.line(v.px(last), v.px(q), r, soft, c);
            last = q;
            if last_step {
                if upto >= 1.0 {
                    p.disc(v.px(q), (w * 0.42 * v.s).max(0.6 * v.ppp) as f32, soft, c);
                }
                return;
            }
        }
        run += seg;
    }
}

/// A brushed wash: a soft blot of thin colour (it pools a little darker at its rim in the shader's paper).
pub fn wash(p: &mut Painter, v: &View, at: [f64; 2], r: f64, col: [f32; 3], a: f32) {
    let rr = (r * v.s) as f32;
    p.disc(v.px(at), rr * 0.8, rr * 0.35, [col[0], col[1], col[2], a]);
}

/// A wash along a line (a brush dragged).
pub fn wash_line(
    p: &mut Painter,
    v: &View,
    a: [f64; 2],
    b: [f64; 2],
    r: f64,
    col: [f32; 3],
    alpha: f32,
) {
    let rr = (r * v.s) as f32;
    p.line(
        v.px(a),
        v.px(b),
        rr * 0.8,
        rr * 0.35,
        [col[0], col[1], col[2], alpha],
    );
}

/// A straw's line in the thatch: where in its cell, how it lies (along the roof's slope on top, pushed
/// up from below underneath), the same on every phone.
pub fn straw(c: usize, slot: usize) -> [[f64; 2]; 3] {
    let h = mix((c as u32) * 131 + slot as u32 * 7919 + 17);
    let o = nest::cell_centre(c);
    let jx = (unit(h) - 0.5) * nest::CW * 1.3;
    let jy = (unit(h ^ 0xA5A5) - 0.5) * nest::CH * 1.2;
    // the later straws of a cell lie further out, so a cell filling at the rim swells the nest
    let out = [
        (o[0] - nest::CENTRE[0]) / nest::RX,
        (o[1] - nest::CENTRE[1]) / nest::RY,
    ];
    let dd = (out[0] * out[0] + out[1] * out[1]).sqrt().max(1e-6);
    let grow = slot as f64 / nest::SLOTS as f64 * 0.8 * dd.min(1.0);
    let at = [
        o[0] + jx + out[0] / dd * grow * nest::CW,
        o[1] + jy + out[1] / dd * grow * nest::CH * 1.4,
    ];
    let rel = (at[0] - nest::CENTRE[0]) / nest::RX;
    let top = at[1] > nest::CENTRE[1] - nest::RY * 0.2;
    let noise = (unit(h ^ 0x3C3C) - 0.5) * 0.7;
    let ang = if top {
        // down the roof, outward
        -rel.clamp(-1.0, 1.0) * 0.9 - rel.signum() * 0.25
            + noise
            + if rel < 0.0 { std::f64::consts::PI } else { 0.0 }
    } else {
        // pushed in from below: steep, splayed
        std::f64::consts::FRAC_PI_2 + rel * 0.6 + noise * 1.6
    };
    let len = 0.045 + 0.03 * unit(h ^ 0x7777);
    let (s, cth) = ang.sin_cos();
    let a = [at[0] - cth * len * 0.5, at[1] - s * len * 0.5];
    let b = [at[0] + cth * len * 0.5, at[1] + s * len * 0.5];
    let bow = (unit(h ^ 0x1234) - 0.5) * len * 0.25;
    let m = [
        (a[0] + b[0]) * 0.5 - s * bow,
        (a[1] + b[1]) * 0.5 + cth * bow,
    ];
    [a, m, b]
}

/// How a weaver is drawn: where, which way, its ink, whether flying (and its wingbeat), carrying, asleep,
/// how much is inked yet (a figure sketched in: pencil first, then ink, for an arrival).
pub struct Pose {
    pub at: [f64; 2],
    pub dir: f64,
    pub owner: u8,
    pub flying: bool,
    pub beat: f64,
    /// how much of a straw is in its bill (0 none, 1 a whole one)
    pub carry: f64,
    pub inked: f64,
    pub size: f64,
    pub fluffed: bool,
    /// the drawing's number: each new drawing's lines fall a little differently (the boil; 0 holds still)
    pub boil: u32,
}

/// How far a drawn point wanders from one drawing to the next (of the figure's size).
const BOIL: f64 = 0.22;

/// The wander of the point drawn at (`x`, `y`) of a figure in drawing `boil`.
pub fn jig(boil: u32, x: f64, y: f64) -> [f64; 2] {
    if boil == 0 {
        return [0.0, 0.0];
    }
    let h = mix(boil.wrapping_mul(0x9E37_79B9)
        ^ ((x * 40.0).round() as i32 as u32).wrapping_mul(0x85EB_CA6B)
        ^ ((y * 40.0).round() as i32 as u32).wrapping_mul(0xC2B2_AE35));
    [unit(h) - 0.5, unit(h ^ 0x5555) - 0.5]
}

/// A figure's point (`x`, `y` in its own size, facing right) on the page, boiled for its drawing.
fn figure_pt(q: &Pose) -> impl Fn(f64, f64) -> [f64; 2] + '_ {
    let l = q.size;
    let d = q.dir.signum();
    move |x: f64, y: f64| {
        let j = jig(q.boil, x, y);
        [
            q.at[0] + x * l * d + j[0] * BOIL * l,
            q.at[1] + y * l + j[1] * BOIL * l,
        ]
    }
}

/// The animator's construction under a figure: its body's and head's ovals and its line of action in
/// pencil, each sketched again with the drawing, peeking out past the ink.
fn construction(p: &mut Painter, v: &View, q: &Pose) {
    let l = q.size;
    let pt = figure_pt(q);
    let j = jig(q.boil ^ 0xC0DE, 0.0, 0.0);
    let w = (0.7 * v.ppp) as f32;
    let a = 0.45 * (1.0 - 0.5 * q.inked.clamp(0.0, 1.0)) as f32 + 0.1;
    let c = [PENCIL[0], PENCIL[1], PENCIL[2], a];
    let body = pt(-0.06 + 0.06 * j[0], 0.03 + 0.05 * j[1]);
    p.ring(v.px(body), (0.46 * l * v.s) as f32, w, w, c);
    let head = pt(0.42 + 0.05 * j[1], 0.26 + 0.05 * j[0]);
    p.ring(v.px(head), (0.31 * l * v.s) as f32, w, w, c);
    pen(
        p,
        v,
        &[pt(-0.95, -0.12), pt(0.0, 0.08 + 0.1 * j[0]), pt(0.95, 0.32)],
        0.03 * l,
        PENCIL,
        a,
        1.0,
    );
}

/// A sociable weaver: a stout buff bird with a black bib, a pale heavy bill, a scaled back, drawn as a
/// cartoonist draws it at speed: an outline in ink over a buff wash, the wings a few strokes.
pub fn weaver(p: &mut Painter, v: &View, q: &Pose) {
    let l = q.size;
    let pt = figure_pt(q);
    if q.boil != 0 {
        construction(p, v, q);
    }
    let inked = q.inked.clamp(0.0, 1.0) as f32;
    let col = lerp3(PENCIL, ink(q.owner), inked);
    let soft = (0.6 * v.ppp) as f32;
    let edge = 0.09 * l;
    let fat = if q.fluffed { 1.18 } else { 1.0 };
    let fill = [BUFF[0], BUFF[1], BUFF[2], 0.97 * (0.35 + 0.65 * inked)];
    let inkc = [col[0], col[1], col[2], 0.95];
    // the outline's weight drawn again each drawing too, a little heavier or lighter
    let heavy = 1.0 + 0.5 * jig(q.boil ^ 0xB0B, 1.0, 2.0)[0];
    let blob = |p: &mut Painter, a: [f64; 2], b: [f64; 2], r: f64| {
        p.line(v.px(a), v.px(b), (r * v.s) as f32, soft, inkc);
        p.line(
            v.px(a),
            v.px(b),
            ((r - edge * heavy).max(0.0) * v.s) as f32,
            soft,
            fill,
        );
    };
    let flap = (q.beat * std::f64::consts::TAU).sin();
    // the far wing, behind the body
    if q.flying {
        let tip = pt(-0.15, 0.25 + 0.95 * flap);
        pen(
            p,
            v,
            &[pt(0.05, 0.15), pt(-0.05, 0.2 + 0.5 * flap), tip],
            0.16 * l,
            col,
            0.8,
            1.0,
        );
    }
    // tail, body and head, in one outline
    let tail_end = pt(-0.78, if q.flying { 0.02 } else { -0.22 });
    pen(p, v, &[pt(-0.25, 0.02), tail_end], 0.22 * l, col, 0.95, 1.0);
    blob(p, pt(-0.22, 0.0), pt(0.12, 0.06), 0.34 * l * fat);
    let head = pt(0.4, 0.24);
    p.disc(v.px(head), (0.25 * l * fat * v.s) as f32, soft, inkc);
    p.disc(
        v.px(head),
        ((0.25 * l * fat - edge) * v.s) as f32,
        soft,
        fill,
    );
    // the body's join to the head, washed over so the outline runs round both
    p.line(
        v.px(pt(0.1, 0.06)),
        v.px(pt(0.34, 0.2)),
        ((0.24 * l - edge) * v.s) as f32,
        soft,
        fill,
    );
    // the heavy pale bill, the black bib below it, the eye
    pen(
        p,
        v,
        &[pt(0.58, 0.27), pt(0.84, 0.21)],
        0.17 * l,
        col,
        0.95,
        1.0,
    );
    p.line(
        v.px(pt(0.6, 0.26)),
        v.px(pt(0.78, 0.22)),
        (0.045 * l * v.s) as f32,
        soft,
        [0.78, 0.8, 0.82, 0.9],
    );
    p.disc(v.px(pt(0.5, 0.1)), (0.13 * l * v.s) as f32, soft, inkc);
    p.disc(
        v.px(pt(0.45, 0.3)),
        (0.045 * l * v.s).max(0.6 * v.ppp) as f32,
        soft,
        inkc,
    );
    // the scaled back: short scallops
    for k in 0..3 {
        let x = -0.2 + 0.15 * k as f64;
        pen(
            p,
            v,
            &[pt(x - 0.06, 0.2), pt(x, 0.14), pt(x + 0.06, 0.2)],
            0.055 * l,
            col,
            0.85,
            1.0,
        );
    }
    if q.boil != 0 {
        boiled_line(p, v, q, col);
    }
    weaver_wings(p, v, q, col, flap);
}

/// The outline drawn again by hand each drawing, as an animator's line falls: the back and belly round
/// the body, then round the head, each a loose stroke whose start, end and swell move from drawing to
/// drawing, so a bird at rest still boils.
fn boiled_line(p: &mut Painter, v: &View, q: &Pose, col: [f32; 3]) {
    let l = q.size;
    let d = q.dir.signum();
    let fat = if q.fluffed { 1.18 } else { 1.0 };
    // (centre, radii, from, to) in the figure's own units, angles from facing forward
    let arcs = [
        ([-0.05, 0.03], [0.5 * fat, 0.35 * fat], 1.0, 5.9),
        ([0.4, 0.24], [0.26 * fat, 0.26 * fat], -1.2, 3.4),
    ];
    for (i, &(c, r, from, to)) in arcs.iter().enumerate() {
        // a smooth wobble, its phase new each drawing: the line swells and dents in new places
        let j = jig(q.boil ^ 0xA11, i as f64, 3.0);
        let k = jig(q.boil ^ 0x5EED, i as f64, 5.0);
        let (a0, a1) = (from + 0.35 * j[0], to + 0.35 * j[1]);
        let (f2, f3) = (k[0] * 12.0, k[1] * 12.0);
        let pts: [[f64; 2]; 15] = std::array::from_fn(|n| {
            let th = a0 + (a1 - a0) * n as f64 / 14.0;
            let w = 1.0 + 0.09 * (2.0 * th + f2).sin() + 0.05 * (3.0 * th + f3).sin();
            let x = c[0] + r[0] * w * th.cos();
            let y = c[1] + r[1] * w * th.sin();
            [q.at[0] + x * l * d, q.at[1] + y * l]
        });
        pen(p, v, &pts, 0.06 * l * (1.0 + 0.3 * j[0]), col, 0.9, 1.0);
    }
}

/// The near wing (or the folded wing and feet), the straw in the bill, the fluffed feathers.
fn weaver_wings(p: &mut Painter, v: &View, q: &Pose, col: [f32; 3], flap: f64) {
    let l = q.size;
    let pt = figure_pt(q);
    if q.flying {
        // the near wing over the body: a sweep of three feathers
        for k in 0..3 {
            let s = 0.12 * k as f64;
            let tip = pt(-0.35 - s, 0.25 + 1.05 * flap - s * flap.signum());
            pen(
                p,
                v,
                &[pt(0.0, 0.18), pt(-0.12 - s * 0.5, 0.22 + 0.6 * flap), tip],
                0.13 * l,
                col,
                0.95,
                1.0,
            );
        }
    } else {
        // the folded wing, and feet on the twig
        pen(
            p,
            v,
            &[pt(0.12, 0.14), pt(-0.12, 0.08), pt(-0.45, -0.06)],
            0.11 * l,
            col,
            0.9,
            1.0,
        );
        pen(
            p,
            v,
            &[pt(0.0, -0.3), pt(0.04, -0.46)],
            0.06 * l,
            col,
            0.9,
            1.0,
        );
        pen(
            p,
            v,
            &[pt(-0.1, -0.3), pt(-0.08, -0.46)],
            0.06 * l,
            col,
            0.9,
            1.0,
        );
    }
    if q.carry > 0.0 {
        carried(p, v, q, col);
    }
    if q.fluffed {
        for k in 0..3 {
            let x = -0.25 + 0.25 * k as f64;
            pen(
                p,
                v,
                &[pt(x, 0.45), pt(x + 0.05, 0.58)],
                0.05 * l,
                col,
                0.7,
                1.0,
            );
        }
    }
}

/// The straw in a weaver's bill, shortening as it is worked in. A person's weaver carries a long
/// bunch in its own ink, so it can be followed from the grass to the nest.
fn carried(p: &mut Painter, v: &View, q: &Pose, col: [f32; 3]) {
    let l = q.size;
    let pt = figure_pt(q);
    let k = q.carry.clamp(0.0, 1.0);
    if q.owner == 0 {
        let tip = [0.5 + 0.9 * k, 0.12 + 0.22 * k];
        pen(
            p,
            v,
            &[pt(0.5, 0.12), pt(tip[0], tip[1])],
            0.07 * l,
            lerp3(STRAW, col, 0.35),
            0.95,
            1.0,
        );
        return;
    }
    for s in 0..3 {
        let fan = 0.14 * (s as f64 - 1.0);
        let len = (1.5 + 0.25 * (s % 2) as f64) * k;
        let tip = [0.6 + len, 0.18 + len * (0.32 + fan)];
        let mid = [0.6 + len * 0.5, 0.18 + len * (0.18 + fan * 0.5)];
        pen(
            p,
            v,
            &[pt(0.55, 0.16), pt(mid[0], mid[1]), pt(tip[0], tip[1])],
            (0.16 - 0.03 * s as f64) * l,
            col,
            0.95,
            1.0,
        );
    }
}

/// A sleeping weaver's head in a chamber's mouth: the black bib and pale bill under a buff crown.
pub fn sleeper(p: &mut Painter, v: &View, at: [f64; 2], l: f64, owner: u8, a: f32) {
    let col = ink(owner);
    p.disc(
        v.px(at),
        (0.3 * l * v.s) as f32,
        (0.6 * v.ppp) as f32,
        [col[0], col[1], col[2], a],
    );
    p.disc(
        v.px(at),
        (0.2 * l * v.s) as f32,
        (0.6 * v.ppp) as f32,
        [BUFF[0], BUFF[1], BUFF[2], a],
    );
    p.disc(
        v.px([at[0], at[1] - 0.12 * l]),
        (0.12 * l * v.s) as f32,
        (0.5 * v.ppp) as f32,
        [col[0], col[1], col[2], a],
    );
}

/// The pygmy falcon at its borrowed chamber: small, upright, white below, grey above.
pub fn falcon(p: &mut Painter, v: &View, at: [f64; 2], l: f64, a: f32) {
    let k = INKS[0];
    let pt = |x: f64, y: f64| [at[0] + x * l, at[1] + y * l];
    let c = [k[0], k[1], k[2], a];
    p.line(
        v.px(pt(0.0, -0.4)),
        v.px(pt(0.0, 0.3)),
        (0.3 * l * v.s) as f32,
        (0.6 * v.ppp) as f32,
        c,
    );
    p.line(
        v.px(pt(0.0, -0.4)),
        v.px(pt(0.0, 0.3)),
        (0.2 * l * v.s) as f32,
        (0.6 * v.ppp) as f32,
        [WHITE[0], WHITE[1], WHITE[2], a],
    );
    p.disc(
        v.px(pt(0.02, 0.55)),
        (0.24 * l * v.s) as f32,
        (0.6 * v.ppp) as f32,
        c,
    );
    p.disc(
        v.px(pt(0.02, 0.55)),
        (0.15 * l * v.s) as f32,
        (0.6 * v.ppp) as f32,
        [WHITE[0], WHITE[1], WHITE[2], a],
    );
    pen(
        p,
        v,
        &[pt(-0.1, 0.25), pt(-0.18, -0.3), pt(-0.1, -0.75)],
        0.13 * l,
        [0.45, 0.47, 0.5],
        a,
        1.0,
    );
    pen(
        p,
        v,
        &[pt(0.0, -0.45), pt(-0.02, -1.0)],
        0.12 * l,
        INKS[0],
        a,
        1.0,
    );
    pen(
        p,
        v,
        &[pt(0.2, 0.6), pt(0.32, 0.5), pt(0.28, 0.42)],
        0.07 * l,
        INKS[0],
        a,
        1.0,
    );
    p.disc(
        v.px(pt(0.08, 0.6)),
        (0.05 * l * v.s) as f32,
        (0.4 * v.ppp) as f32,
        c,
    );
}

/// The sun as a lightning sketch draws it: a ring and its rays, a wash of yellow inside.
pub fn sun(p: &mut Painter, v: &View, at: [f64; 2], a: f32, turn: f64) {
    let r = 0.045;
    wash(p, v, at, r * 1.1, [0.98, 0.82, 0.35], 0.55 * a);
    let mut ring = [[0.0; 2]; 25];
    for (i, q) in ring.iter_mut().enumerate() {
        let th = i as f64 / 24.0 * std::f64::consts::TAU + 0.3;
        *q = [at[0] + r * th.cos(), at[1] + r * th.sin()];
    }
    pen(p, v, &ring, 0.0035, INKS[0], 0.9 * a, 1.0);
    for k in 0..12 {
        let th = k as f64 / 12.0 * std::f64::consts::TAU + turn;
        let (s, c) = th.sin_cos();
        let r1 = r * 1.35;
        let r2 = r * (1.75 + 0.15 * (k % 2) as f64);
        pen(
            p,
            v,
            &[
                [at[0] + c * r1, at[1] + s * r1],
                [at[0] + c * r2, at[1] + s * r2],
            ],
            0.003,
            INKS[0],
            0.85 * a,
            1.0,
        );
    }
}

/// The moon and the stars, left as white paint on the night's wash.
pub fn night_sky(p: &mut Painter, v: &View, a: f32, t: f64) {
    if a <= 0.01 {
        return;
    }
    let moon = [-0.3, 1.42];
    wash(p, v, moon, 0.07, WHITE, 0.25 * a);
    p.disc(
        v.px(moon),
        (0.034 * v.s) as f32,
        (1.0 * v.ppp) as f32,
        [WHITE[0], WHITE[1], WHITE[2], 0.95 * a],
    );
    let reach = v.reach();
    for k in 0..70u32 {
        let x = (unit(k * 3 + 1) - 0.5) * 2.0 * reach;
        let y = 1.12 + (v.top() - 1.12) * unit(k * 3 + 2);
        if nest::dist2([x, y], moon) < 0.01 {
            continue;
        }
        let tw = 0.75 + 0.25 * ((t * 1.3 + k as f64).sin());
        let r = (0.0016 + 0.0026 * unit(k * 3 + 3)) * v.s;
        p.disc(
            v.px([x, y]),
            r.max(0.6 * v.ppp) as f32,
            (0.6 * v.ppp) as f32,
            [WHITE[0], WHITE[1], WHITE[2], a * tw as f32],
        );
    }
}
