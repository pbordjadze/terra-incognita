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
const SKIN: [f32; 4] = [0.27, 0.23, 0.21, 1.0];
const IRIS: [f32; 4] = [0.74, 0.64, 0.52, 1.0];
const GLINT: [f32; 4] = [0.95, 0.95, 0.97, 1.0];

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

    /// A rounded limb or body from `a` to `b` of radius `r` (metres), modelled by the low sun on our left:
    /// the shade side wide and dark, the body's own tone, the light on its left falling off round it, and
    /// along its outline fine hairs standing out, catching the light on the left and dark on the right.
    fn limb(&mut self, a: [f32; 2], b: [f32; 2], r: f32, t: Tone) {
        let sc = self.sc;
        let rp = r * sc;
        let off = |q: [f32; 2], dx: f32, dy: f32| [q[0] + dx * rp, q[1] + dy * rp];
        let (pa, pb) = (self.at(a), self.at(b));
        let fur = self.soft + 0.12 * rp;
        // the shade: the whole form, its dark side
        self.p.line(
            off(pa, 0.08, 0.03),
            off(pb, 0.08, 0.03),
            0.92 * rp,
            fur,
            t.0[2],
        );
        // the turning from shade into light, soft and broad
        let mid = mix(t.0[2], t.0[1], 0.55);
        self.p.line(
            off(pa, -0.03, -0.01),
            off(pb, -0.03, -0.01),
            0.86 * rp,
            0.3 * rp + self.soft,
            mid,
        );
        self.p.line(
            off(pa, -0.16, -0.06),
            off(pb, -0.16, -0.06),
            0.76 * rp,
            0.4 * rp + self.soft,
            t.0[1],
        );
        // the light, on the left and a little above
        self.p.line(
            off(pa, -0.38, -0.14),
            off(pb, -0.38, -0.14),
            0.42 * rp,
            0.32 * rp + self.soft,
            t.0[0],
        );
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if rp < 3.0 * self.soft || len < 1e-3 {
            return;
        }
        // hairs: short fine strokes across the outline, a new set each exposure
        let n = ((len / (0.18 * rp)) as u32 + 6).min(26);
        let nrm = [-d[1] / len, d[0] / len];
        let shade_hair = mix(t.0[2], t.0[1], 0.45);
        for _ in 0..n {
            self.seed = self.seed.wrapping_add(1);
            let u = hash(self.seed * 3 + 1);
            for side in [-1.0f32, 1.0] {
                let j = hash(self.seed * 7 + side as u32 + 3);
                let c = [pa[0] + d[0] * u, pa[1] + d[1] * u];
                let out = [nrm[0] * side, nrm[1] * side];
                let tilt = (j - 0.5) * 1.1;
                let dir = [out[0] + tilt * d[0] / len, out[1] + tilt * d[1] / len];
                let at = rp * (0.66 + 0.22 * hash(self.seed * 11 + side as u32));
                let q0 = [c[0] + out[0] * at, c[1] + out[1] * at];
                let l = rp * (0.12 + 0.16 * j);
                let q1 = [q0[0] + dir[0] * l, q0[1] + dir[1] * l];
                let lit = out[0] < -0.2 || out[1] < -0.6;
                let mut col = if lit { t.0[0] } else { shade_hair };
                col[3] = 0.3 + 0.3 * j;
                self.p
                    .line(q0, q1, (0.035 * rp).max(0.4 * self.soft), self.soft, col);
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
        br.limb(leg[0], leg[1], 0.066, WHITE);
        br.limb(leg[1], leg[2], 0.038, CREAM);
        // the long foot seen from the front: foreshortened, dark, the toes spread a little
        let (a, z) = (br.at(leg[2]), br.at(leg[3]));
        let z = [
            a[0] + (z[0] - a[0]) * 0.45,
            a[1] + (z[1] - a[1]) * 0.45 + 0.008 * sc,
        ];
        br.p.line(a, z, 0.013 * sc, br.soft + 0.004 * sc, SKIN);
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
        br.limb(arm[0], arm[1], 0.033, BROWN);
        br.limb(arm[1], arm[2], 0.027, BROWN);
        let dir = [arm[2][0] - arm[1][0], arm[2][1] - arm[1][1]];
        let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-4);
        let tip = add(arm[2], [dir[0] / l * 0.024, dir[1] / l * 0.024]);
        let (a, z) = (br.at(arm[2]), br.at(tip));
        br.p.line(a, z, 0.008 * sc, br.soft, SKIN);
    }
    head(&mut br, b, s);
}

/// The head from the front: round and white, the dark brown cap over its crown from brow to nape, and the
/// bare black face, narrowing to the muzzle, with the two eyes set wide at its top, each with the light in it.
fn head(br: &mut Brush, b: &Bones, s: &Sifaka) {
    let sc = br.sc;
    let h = b.head;
    let turn = s.look * 0.016;
    let down = s.down * 0.012;
    br.ball(h, 0.066, WHITE);
    // the cap: a dome over the top of the head, the white of the brow and cheeks below it
    br.ball(add(h, [turn * 0.3, 0.033]), 0.046, CAP);
    br.limb(
        add(h, [turn * 0.6 - 0.024, -0.026]),
        add(h, [turn * 0.6 + 0.024, -0.026]),
        0.036,
        WHITE,
    );
    // the bare face: wide at the eyes, down to the muzzle, a little forward of the head
    let f = add(h, [turn, -0.010 - down]);
    let soft = br.soft;
    let root = br.root;
    let face = |q: [f32; 2]| [root[0] + q[0] * sc, root[1] - q[1] * sc];
    let top = face(add(f, [0.0, 0.004]));
    let chin = face(add(f, [0.0, -0.034]));
    br.p.line(top, chin, 0.016 * sc, soft, FACE);
    br.p.disc(
        face(add(f, [0.0, -0.002])),
        0.021 * sc,
        soft + 0.004 * sc,
        FACE,
    );
    // the muzzle's top catching the sun, the nose's sheen
    br.p.line(
        face(add(f, [-0.004, -0.012])),
        face(add(f, [-0.003, -0.030])),
        0.003 * sc,
        soft,
        [0.30, 0.28, 0.28, 0.8],
    );
    br.p.disc(
        face(add(f, [-0.003, -0.034])),
        0.004 * sc,
        soft,
        [0.35, 0.33, 0.33, 0.9],
    );
    for e in [-1.0f32, 1.0] {
        let q = face(add(f, [e * 0.016 + turn * 0.2, 0.006]));
        br.p.disc(q, 0.011 * sc, soft, IRIS);
        br.p.disc(q, 0.0055 * sc, soft, FACE);
        // the light caught in each eye, up and to the left, toward the sun
        let g = [q[0] - 0.004 * sc, q[1] - 0.004 * sc];
        br.p.disc(g, 0.003 * sc, soft * 0.6, GLINT);
    }
}
