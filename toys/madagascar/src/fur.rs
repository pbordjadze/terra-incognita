//! The sifaka as a photograph of it would show it: every part a rounded volume of white fur, lit on its
//! left by the low sun and falling into a cool shade on its right, its outline broken into tufts that the
//! light catches, a little different in each exposure. The flanks, crown and arms are washed brown; the
//! bare face, hands and soles are black. `figure::pose` gives the skeleton.

use crate::figure::Bones;
use crate::troop::Sifaka;
use crate::view::View;
use toy_kit::paint::Painter;

/// One fur's three tones: lit, its own, in shade. The white is kept below what the plate burns out, so the
/// lit side and the shade side both hold detail.
#[derive(Clone, Copy)]
struct Tone([[f32; 4]; 3]);

const WHITE: Tone = Tone([
    [0.70, 0.69, 0.67, 1.0],
    [0.54, 0.53, 0.52, 1.0],
    [0.25, 0.25, 0.27, 1.0],
]);
const CREAM: Tone = Tone([
    [0.66, 0.63, 0.58, 1.0],
    [0.50, 0.48, 0.44, 1.0],
    [0.23, 0.22, 0.21, 1.0],
]);
const BROWN: Tone = Tone([
    [0.62, 0.52, 0.42, 1.0],
    [0.44, 0.36, 0.28, 1.0],
    [0.19, 0.15, 0.12, 1.0],
]);
const CAP: Tone = Tone([
    [0.40, 0.29, 0.20, 1.0],
    [0.24, 0.17, 0.11, 1.0],
    [0.10, 0.07, 0.05, 1.0],
]);
const FACE: [f32; 4] = [0.04, 0.035, 0.035, 1.0];
const SKIN: [f32; 4] = [0.15, 0.12, 0.11, 1.0];
const IRIS: [f32; 4] = [0.50, 0.39, 0.22, 1.0];
const GLINT: [f32; 4] = [0.62, 0.60, 0.57, 1.0];

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        1.0,
    ]
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85eb_ca6b;
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x & 0xFFFF) as f32 / 65535.0
}

/// One rounded part of the animal, from `a` (radius `ra`) to `b` (radius `rb`), in metres.
#[derive(Clone, Copy)]
struct Part {
    a: [f32; 2],
    b: [f32; 2],
    ra: f32,
    rb: f32,
    t: Tone,
    /// how shaggy its fur: the plume of the tail stands out further than a limb's
    shag: f32,
}

/// The four tones every part is laid in, all parts of one mass a tone at a time, so the mass reads as one
/// furred body with no seam at a shoulder, hip or knee: (offset across, offset down, radius, softness, tone).
const PASSES: [(f32, f32, f32, f32); 4] = [
    (0.02, 0.01, 1.0, 0.18),
    (-0.10, -0.03, 0.84, 0.30),
    (-0.24, -0.08, 0.66, 0.40),
    (-0.44, -0.16, 0.36, 0.34),
];

fn tone_of(t: Tone, pass: usize) -> [f32; 4] {
    match pass {
        0 => t.0[2],
        1 => mix(t.0[2], t.0[1], 0.55),
        2 => t.0[1],
        _ => t.0[0],
    }
}

/// Draws in screen pixels from the skeleton's metres.
struct Brush<'a> {
    p: &'a mut Painter,
    root: [f32; 2],
    sc: f32,
    soft: f32,
    seed: u32,
    parts: Vec<Part>,
}

impl Brush<'_> {
    fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [self.root[0] + q[0] * self.sc, self.root[1] - q[1] * self.sc]
    }

    /// A part of the mass being laid, tapering from `ra` to `rb`.
    fn part(&mut self, a: [f32; 2], b: [f32; 2], ra: f32, rb: f32, t: Tone) {
        self.parts.push(Part {
            a,
            b,
            ra,
            rb,
            t,
            shag: 1.0,
        });
    }

    fn ball(&mut self, c: [f32; 2], r: f32, t: Tone) {
        self.part(c, [c[0], c[1] + 1e-4], r, r, t);
    }

    /// Lays the mass gathered so far: each tone over every part (a tapering part as short pieces), then
    /// the fur along the whole outline.
    fn lay(&mut self) {
        let parts = std::mem::take(&mut self.parts);
        for (pass, &(dx, dy, rf, sf)) in PASSES.iter().enumerate() {
            for q in &parts {
                let k = if (q.ra - q.rb).abs() > 0.004 { 4 } else { 1 };
                for i in 0..k {
                    let (u0, u1) = (i as f32 / k as f32, (i + 1) as f32 / k as f32);
                    let r = (q.ra + (q.rb - q.ra) * (u0 + u1) * 0.5) * self.sc;
                    let pa = self.at(lerp(q.a, q.b, u0));
                    let pb = self.at(lerp(q.a, q.b, u1));
                    let o = [dx * r, dy * r];
                    self.p.line(
                        add(pa, o),
                        add(pb, o),
                        rf * r,
                        sf * r + self.soft,
                        tone_of(q.t, pass),
                    );
                }
            }
        }
        for q in &parts {
            self.fur(q, &parts);
        }
    }

    /// Tufts of hair across a part's outline, a few hairs each, fanned and broken, the lit ones on the
    /// left and the shaded on the right, a new set each exposure.
    fn fur(&mut self, q: &Part, mass: &[Part]) {
        let (pa, pb) = (self.at(q.a), self.at(q.b));
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let rmax = q.ra.max(q.rb) * self.sc;
        if rmax < 3.0 * self.soft {
            return;
        }
        let (u, nrm) = if len < 1e-3 {
            ([1.0, 0.0], [0.0, 1.0])
        } else {
            ([d[0] / len, d[1] / len], [-d[1] / len, d[0] / len])
        };
        let round = len < 0.5 * rmax;
        let n = ((len + 3.0 * rmax) * q.shag / (0.16 * rmax)) as u32;
        let shade = mix(q.t.0[2], q.t.0[1], 0.4);
        for _ in 0..n.clamp(12, 90) {
            self.seed = self.seed.wrapping_add(1);
            let h = |k: u32| hash(self.seed.wrapping_mul(13).wrapping_add(k));
            let w = h(1);
            let r = (q.ra + (q.rb - q.ra) * w) * self.sc;
            let out = if round {
                let a = h(2) * std::f32::consts::TAU;
                [a.cos(), a.sin()]
            } else {
                let side = if h(2) < 0.5 { -1.0 } else { 1.0 };
                [nrm[0] * side, nrm[1] * side]
            };
            let c = lerp(pa, pb, w);
            let q0 = [
                c[0] + out[0] * r * (0.72 + 0.2 * h(3)),
                c[1] + out[1] * r * (0.72 + 0.2 * h(3)),
            ];
            if self.inside(q0, q, mass) {
                continue;
            }
            let lit = out[0] < -0.25 || out[1] < -0.6;
            let base = if lit { q.t.0[0] } else { shade };
            let l = r * (0.12 + 0.22 * h(4)) * q.shag;
            let lean = (h(5) - 0.5) * 1.2;
            for f in [-0.35f32, 0.0, 0.35] {
                let t = lean + f;
                let dir = [out[0] + t * u[0], out[1] + t * u[1]];
                let ll = l * (0.7 + 0.5 * h(6 + (f * 10.0) as u32));
                let q1 = [q0[0] + dir[0] * ll, q0[1] + dir[1] * ll];
                let mut col = base;
                col[3] = 0.18 + 0.30 * h(7);
                self.p
                    .line(q0, q1, (0.03 * r).max(0.4 * self.soft), self.soft, col);
            }
        }
    }

    /// Whether a hair's root lies within another part of the mass, so the fur stands only on its outline.
    fn inside(&self, c: [f32; 2], own: &Part, mass: &[Part]) -> bool {
        mass.iter().any(|o| {
            if std::ptr::eq(o, own) {
                return false;
            }
            let (a, b) = (self.at(o.a), self.at(o.b));
            let d = [b[0] - a[0], b[1] - a[1]];
            let dd = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
            let t = (((c[0] - a[0]) * d[0] + (c[1] - a[1]) * d[1]) / dd).clamp(0.0, 1.0);
            let e = [c[0] - a[0] - d[0] * t, c[1] - a[1] - d[1] * t];
            let r = (o.ra + (o.rb - o.ra) * t) * self.sc;
            e[0] * e[0] + e[1] * e[1] < r * r * 0.7
        })
    }

    /// A dark hand or foot at the end of a limb running `from` → `to`: a short palm and the fingers or toes
    /// fanned past it, the thumb or great toe set apart, as a sifaka grips a trunk.
    fn grip(&mut self, from: [f32; 2], to: [f32; 2], palm: f32, digit: f32, w: f32) {
        let d = [to[0] - from[0], to[1] - from[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
        let u = [d[0] / l, d[1] / l];
        let end = add(to, [u[0] * palm, u[1] * palm]);
        let (a, z) = (self.at(to), self.at(end));
        let sc = self.sc;
        self.p.line(a, z, w * sc, self.soft + 0.2 * w * sc, SKIN);
        for (i, spread) in [-0.6f32, -0.2, 0.2, 0.6, -1.5].iter().enumerate() {
            let (s, c) = spread.sin_cos();
            let dir = [u[0] * c - u[1] * s, u[0] * s + u[1] * c];
            let len = digit
                * if i == 4 {
                    0.8
                } else {
                    1.0 - 0.15 * spread.abs()
                };
            let base = if i == 4 { to } else { end };
            let tip = add(base, [dir[0] * len, dir[1] * len]);
            self.p
                .line(self.at(base), self.at(tip), 0.24 * w * sc, self.soft, SKIN);
        }
    }
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The animal itself, as exposed.
pub fn body(p: &mut Painter, v: &View, s: &Sifaka, b: &Bones, picture: u32) {
    let sc = v.scale(s.pos[2]) * s.size;
    let seed = picture.wrapping_mul(977).wrapping_add(s.lane as u32 * 131);
    let mut br = Brush {
        p,
        root: v.project(s.pos),
        sc,
        soft: 0.7 * v.k,
        seed,
        parts: Vec::with_capacity(24),
    };
    // the tail behind: long and full, a plume nearly as thick at its tip as at its root
    for (i, w) in b.tail.windows(2).enumerate() {
        let f = |k: f32| 0.040 - 0.002 * k;
        br.part(w[0], w[1], f(i as f32), f(i as f32 + 1.0), CREAM);
        if let Some(q) = br.parts.last_mut() {
            q.shag = 2.0;
        }
    }
    br.lay();
    // one mass: the haunches and the long legs tapering to the ankle, the body, the arms out of the shoulders
    for leg in &b.legs {
        br.part(leg[0], leg[1], 0.072, 0.046, WHITE);
        br.part(leg[1], leg[2], 0.042, 0.022, CREAM);
    }
    br.ball(add(b.pelvis, [0.0, 0.03]), 0.098, BROWN);
    br.part(b.pelvis, b.chest, 0.096, 0.084, BROWN);
    br.part(
        add(b.pelvis, [-0.01, 0.04]),
        add(b.chest, [-0.01, 0.0]),
        0.070,
        0.062,
        WHITE,
    );
    for arm in &b.arms {
        br.part(arm[0], arm[1], 0.046, 0.030, BROWN);
        br.part(arm[1], arm[2], 0.030, 0.018, BROWN);
    }
    br.lay();
    // the long feet with their toes spread on the sand or the bark, the hands with their fingers
    for leg in &b.legs {
        let toe = lerp(leg[2], leg[3], 0.5);
        br.grip(leg[2], toe, 0.016, 0.046, 0.015);
    }
    for arm in &b.arms {
        br.grip(arm[1], arm[2], 0.010, 0.032, 0.011);
    }
    if s.baby {
        // the infant clinging at its mother's chest, its small face peeping out
        let c = add(b.chest, [0.0, -0.08]);
        br.ball(c, 0.042, WHITE);
        br.lay();
        let q = br.at(add(c, [0.0, -0.008]));
        br.p.disc(q, 0.012 * sc, br.soft, FACE);
        let q = br.at(add(c, [0.0, 0.028]));
        br.p.disc(q, 0.016 * sc, br.soft, CAP.0[1]);
    }
    head(&mut br, b, s);
}

/// The head from the front: round and white, the dark brown cap over its crown from brow to nape, and the
/// bare black face, narrow, running down to the muzzle, the small dark eyes close at its top.
fn head(br: &mut Brush, b: &Bones, s: &Sifaka) {
    let sc = br.sc;
    let h = b.head;
    let turn = s.look * 0.016;
    let down = s.down * 0.012;
    // the neck's ruff, so the head grows out of the shoulders
    br.part(add(b.chest, [0.0, 0.05]), h, 0.050, 0.052, WHITE);
    br.ball(h, 0.057, WHITE);
    if let Some(q) = br.parts.last_mut() {
        q.shag = 0.6;
    }
    br.lay();
    // the cap: a dome over the top of the head, the white of the brow and cheeks below it
    br.part(
        add(h, [turn * 0.3 - 0.020, 0.036]),
        add(h, [turn * 0.3 + 0.020, 0.036]),
        0.016,
        0.016,
        BROWN,
    );
    if let Some(q) = br.parts.last_mut() {
        q.shag = 0.6;
    }
    br.lay();
    // the bare face: narrow, from between the eyes down to the muzzle, a little forward of the head
    let f = add(h, [turn, -0.007 - down]);
    let soft = br.soft;
    let root = br.root;
    let face = |q: [f32; 2]| [root[0] + q[0] * sc, root[1] - q[1] * sc];
    for i in 0..8 {
        let k = i as f32 / 7.0;
        br.p.disc(
            face(add(f, [0.0, 0.002 - 0.040 * k])),
            (0.021 - 0.014 * k) * sc,
            soft + 0.003 * sc,
            FACE,
        );
    }
    // the nose's sheen
    br.p.disc(
        face(add(f, [-0.002, -0.039])),
        0.003 * sc,
        soft,
        [0.28, 0.26, 0.26, 0.8],
    );
    for e in [-1.0f32, 1.0] {
        let q = face(add(f, [e * 0.0115 + turn * 0.2, 0.006]));
        br.p.disc(q, 0.0058 * sc, soft, IRIS);
        br.p.disc(q, 0.0032 * sc, soft, FACE);
        // the light caught in each eye, toward the sun
        let g = [q[0] - 0.0018 * sc, q[1] - 0.0018 * sc];
        br.p.disc(g, 0.0011 * sc, soft * 0.6, GLINT);
    }
}
