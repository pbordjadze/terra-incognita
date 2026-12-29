//! The sifaka as a photograph of it would show it: every part a rounded volume of white fur, lit on its
//! left by the low sun and falling into a cool shade on its right, its outline broken into tufts that the
//! light catches, a little different in each exposure. The flanks, crown and arms are washed brown; the
//! bare face, hands and soles are black. `figure::pose` gives the skeleton.

use crate::figure::Bones;
use crate::troop::Sifaka;
use crate::view::View;
use toy_kit::paint::Painter;

/// One fur's three tones: lit, its own, in shade.
#[derive(Clone, Copy)]
struct Tone([[f32; 4]; 3]);

const WHITE: Tone = Tone([
    [1.00, 0.99, 0.96, 1.0],
    [0.86, 0.85, 0.82, 1.0],
    [0.50, 0.50, 0.52, 1.0],
]);
const CREAM: Tone = Tone([
    [0.97, 0.94, 0.88, 1.0],
    [0.80, 0.77, 0.70, 1.0],
    [0.46, 0.44, 0.42, 1.0],
]);
const BROWN: Tone = Tone([
    [0.78, 0.64, 0.50, 1.0],
    [0.58, 0.45, 0.34, 1.0],
    [0.30, 0.23, 0.18, 1.0],
]);
const CAP: Tone = Tone([
    [0.50, 0.36, 0.25, 1.0],
    [0.34, 0.23, 0.15, 1.0],
    [0.18, 0.12, 0.09, 1.0],
]);
const FACE: [f32; 4] = [0.07, 0.06, 0.06, 1.0];
const SKIN: [f32; 4] = [0.20, 0.17, 0.16, 1.0];
const EYE: [f32; 4] = [0.85, 0.62, 0.15, 1.0];

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85eb_ca6b;
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Draws in screen pixels from the skeleton's metres.
struct Brush<'a> {
    p: &'a mut Painter,
    root: [f32; 2],
    sc: f32,
    soft: f32,
    seed: u32,
}

impl Brush<'_> {
    fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [self.root[0] + q[0] * self.sc, self.root[1] - q[1] * self.sc]
    }

    /// A rounded limb or body from `a` to `b` of radius `r` (metres): its shade, its own tone, the light
    /// on its left, and tufts along its outline.
    fn limb(&mut self, a: [f32; 2], b: [f32; 2], r: f32, t: Tone) {
        let sc = self.sc;
        let fur = self.soft + 0.18 * r * sc;
        let off = |q: [f32; 2], dx: f32| [q[0] + dx, q[1]];
        let (pa, pb) = (self.at(a), self.at(b));
        let rp = r * sc;
        self.p
            .line(off(pa, 0.22 * rp), off(pb, 0.22 * rp), rp, fur, t.0[2]);
        self.p.line(
            off(pa, -0.12 * rp),
            off(pb, -0.12 * rp),
            0.82 * rp,
            fur,
            t.0[1],
        );
        self.p.line(
            off(pa, -0.40 * rp),
            off(pb, -0.40 * rp),
            0.42 * rp,
            0.5 * rp + self.soft,
            t.0[0],
        );
        // tufts: the outline broken where the fur stands out, lit on the left, dark on the right
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if rp < 2.5 || len < 1e-3 {
            return;
        }
        let n = ((len / (0.9 * rp)) as u32 + 2).min(7);
        let nrm = [-d[1] / len, d[0] / len];
        for i in 0..n {
            self.seed = self.seed.wrapping_add(1);
            let u = (i as f32 + 0.5) / n as f32 + (hash(self.seed) - 0.5) * 0.2;
            for side in [-1.0f32, 1.0] {
                let j = hash(self.seed * 7 + side as u32 + 3);
                let c = [pa[0] + d[0] * u, pa[1] + d[1] * u];
                let q = [
                    c[0] + nrm[0] * side * rp * (0.85 + 0.25 * j),
                    c[1] + nrm[1] * side * rp * (0.85 + 0.25 * j),
                ];
                let lit = q[0] < c[0];
                let mut col = if lit { t.0[0] } else { t.0[2] };
                col[3] = 0.55 + 0.35 * j;
                self.p
                    .disc(q, rp * (0.22 + 0.12 * j), rp * 0.25 + self.soft, col);
            }
        }
    }

    fn ball(&mut self, c: [f32; 2], r: f32, t: Tone) {
        self.limb(c, [c[0], c[1] + 1e-4], r, t);
    }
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
    };
    // the tail behind, thick and soft at its root, thinning
    for (i, w) in b.tail.windows(2).enumerate() {
        let r = 0.030 - 0.003 * i as f32;
        br.limb(w[0], w[1], r, CREAM);
    }
    // the long hind legs: great white thighs, cream shins, black soles
    for leg in &b.legs {
        br.limb(leg[0], leg[1], 0.050, WHITE);
        br.limb(leg[1], leg[2], 0.030, CREAM);
        let (a, z) = (br.at(leg[2]), br.at(leg[3]));
        br.p.line(a, z, 0.016 * sc, br.soft, SKIN);
    }
    // the body: broad haunches washed brown on the flanks, the chest and belly white
    br.ball(add(b.pelvis, [0.0, 0.03]), 0.095, BROWN);
    br.limb(b.pelvis, b.chest, 0.080, BROWN);
    br.limb(
        add(b.pelvis, [-0.01, 0.04]),
        add(b.chest, [-0.01, 0.0]),
        0.058,
        WHITE,
    );
    if s.baby {
        // the infant clinging at its mother's chest, its small face peeping out
        let c = add(b.chest, [0.0, -0.08]);
        br.ball(c, 0.042, WHITE);
        let q = br.at(add(c, [0.0, -0.008]));
        br.p.disc(q, 0.015 * sc, br.soft, FACE);
        let q = br.at(add(c, [0.0, 0.028]));
        br.p.disc(q, 0.016 * sc, br.soft, CAP.0[1]);
    }
    // the arms, washed brown, with black hands
    for arm in &b.arms {
        br.limb(arm[0], arm[1], 0.026, BROWN);
        br.limb(arm[1], arm[2], 0.021, BROWN);
        let dir = [arm[2][0] - arm[1][0], arm[2][1] - arm[1][1]];
        let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-4);
        let tip = add(arm[2], [dir[0] / l * 0.024, dir[1] / l * 0.024]);
        let (a, z) = (br.at(arm[2]), br.at(tip));
        br.p.line(a, z, 0.010 * sc, br.soft, SKIN);
    }
    head(&mut br, b, s);
}

fn head(br: &mut Brush, b: &Bones, s: &Sifaka) {
    let sc = br.sc;
    let h = b.head;
    let turn = s.look * 0.018;
    let down = s.down * 0.012;
    br.ball(h, 0.062, WHITE);
    // the dark brown cap over the crown, ear to ear
    br.limb(
        add(h, [turn * 0.4 - 0.030, 0.036]),
        add(h, [turn * 0.4 + 0.030, 0.036]),
        0.024,
        CAP,
    );
    // the bare black face and muzzle
    let f = add(h, [turn, -0.014 - down]);
    let (a, z) = (br.at(add(f, [0.0, 0.006])), br.at(add(f, [0.0, -0.022])));
    br.p.line(a, z, 0.019 * sc, br.soft, FACE);
    for e in [-1.0f32, 1.0] {
        let q = br.at(add(f, [e * 0.017, 0.010]));
        br.p.disc(q, 0.0075 * sc, br.soft, EYE);
        br.p.disc(q, 0.0035 * sc, br.soft, FACE);
    }
    // the light caught in the eye
    let q = br.at(add(f, [-0.019, 0.012]));
    br.p.disc(q, 0.002 * sc, br.soft, [1.0, 1.0, 1.0, 0.9]);
}
