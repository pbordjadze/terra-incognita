//! The dolls: jointed figures as Chomón's were, a wooden body, limbs on pins, a turned head, clothed in
//! cloth, each set in its pose by hand on the stage for every exposure. Each limb is a turned piece of
//! wood (a capsule) lit by the studio's light from the upper left, so it is drawn twice: its body in
//! shade, then the face that catches the light, smaller and softer, toward the lamp.
//!
//! Colours are the cloth's and paint's own; the camera's shader takes them through orthochromatic film,
//! which sees blue as light and red as dark (`camera.wgsl`), so a red shirt photographs near black and a
//! blue one pale.

use crate::game::Rng;
use toy_kit::paint::{pm, Painter};

/// The world (metres: x right of the tower's axis, y up from the arena's sand, z toward the camera) on
/// the screen (pixels).
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// pixels a metre
    pub s: f64,
    /// where the axis meets the sand (px)
    pub origin: [f64; 2],
    pub ppp: f64,
    pub size: [f64; 2],
}

/// How far nearer things sit lower on the screen, per metre toward the camera (the camera looks a
/// little down from the stands).
pub const DROP: f64 = 0.11;

impl View {
    pub fn px(&self, p: [f64; 2], z: f64) -> [f64; 2] {
        let k = 1.0 + 0.035 * z;
        [
            self.origin[0] + p[0] * self.s * k,
            self.origin[1] - (p[1] - z * DROP) * self.s,
        ]
    }
    /// A point on the screen (px) as world x at the sand's front (z = 0).
    pub fn world_x(&self, px: f64) -> f64 {
        (px - self.origin[0]) / self.s
    }
}

pub const WHITE: [f32; 3] = [0.93, 0.91, 0.86];
pub const BLACK: [f32; 3] = [0.07, 0.06, 0.06];
pub const SKIN: [f32; 3] = [0.86, 0.64, 0.52];
pub const HAIR: [f32; 3] = [0.16, 0.11, 0.08];
/// the colla's shirt: a deep red, which the film sees nearly black
pub const SHIRT: [f32; 3] = [0.76, 0.24, 0.24];
/// the same shirt on the folre, standing up out of the pinya's shade into the light: a tone lighter on film
pub const FOLRE_SHIRT: [f32; 3] = [0.95, 0.52, 0.5];

/// The stencil dyes, one a seat, brushed through a stencil onto each print as Pathé's colourists did: on the
/// light parts of the picture they show, on the dark ones hardly at all. Chosen to stay apart from each
/// other and from the amber bath.
pub const DYES: [[f32; 3]; 6] = [
    [1.0, 0.34, 0.2],
    [0.2, 0.78, 0.42],
    [0.32, 0.5, 1.0],
    [0.86, 0.36, 0.9],
    [0.2, 0.86, 0.96],
    [0.96, 0.94, 0.3],
];

/// The stencil's sheet is a quarter the picture's size, below it in the same layer (`camera.wgsl`).
pub const STRIP: f64 = 0.25;

/// The hand that sets the dolls for one exposure.
pub struct Pen<'a> {
    pub p: &'a mut Painter,
    pub v: View,
    pub rng: Rng,
    /// how far the animator's hand misses a pose this exposure (m)
    pub miss: f64,
    /// where the stencil's sheet starts (px, the picture's height)
    pub strip: f64,
    /// each dye's stencil laid a little off the picture this print (px)
    pub reg: [[f64; 2]; 6],
    /// how strongly the dye takes where it is brushed (0..1; faint for the night's losers at its end)
    pub dye_alpha: f32,
}

/// A doll's pose, all in world metres.
#[derive(Clone, Copy, Debug)]
pub struct Doll {
    pub hip: [f64; 2],
    pub z: f64,
    /// 1: a grown casteller; a child of the pom de dalt about 0.62
    pub size: f64,
    /// the trunk's lean from upright (radians, positive to the right)
    pub tilt: f64,
    /// the hands' targets, left and right
    pub hands: [[f64; 2]; 2],
    /// the feet's targets
    pub feet: [[f64; 2]; 2],
    /// the head bowed (0..1): the pinya's heads go down
    pub bow: f64,
    pub shirt: [f32; 3],
    pub helmet: bool,
    /// a turn of the whole doll about its hip (a thrown one tumbling)
    pub turn: f64,
    /// how much this doll was moved for this exposure (0..1): the hand's miss grows with it
    pub moved: f64,
    /// shade: further dolls are a little greyer in the haze of the plaza
    pub far: f32,
    /// a seat's dye brushed on the shirt (a finger's doll)
    pub dye: Option<u8>,
    /// hidden below the waist by the people in front: only the trunk, arms and head are set
    pub lite: bool,
    /// how much light reaches the legs: inside the pinya they are in the crowd's shadow
    pub legs: f32,
}

impl Doll {
    pub fn standing(hip: [f64; 2], z: f64, size: f64, shirt: [f32; 3]) -> Doll {
        let s = size;
        Doll {
            hip,
            z,
            size,
            tilt: 0.0,
            hands: [
                [hip[0] - 0.22 * s, hip[1] - 0.05 * s],
                [hip[0] + 0.22 * s, hip[1] - 0.05 * s],
            ],
            feet: [
                [hip[0] - 0.12 * s, hip[1] - 0.86 * s],
                [hip[0] + 0.12 * s, hip[1] - 0.86 * s],
            ],
            bow: 0.0,
            shirt,
            helmet: false,
            turn: 0.0,
            moved: 0.0,
            far: 0.0,
            dye: None,
            lite: false,
            legs: 1.0,
        }
    }
    /// The shoulders' midpoint for this pose.
    pub fn shoulders(&self) -> [f64; 2] {
        let l = 0.5 * self.size;
        [
            self.hip[0] + self.tilt.sin() * l,
            self.hip[1] + self.tilt.cos() * l,
        ]
    }
}

fn shade(c: [f32; 3], k: f32, far: f32) -> [f32; 4] {
    let haze = [0.62, 0.6, 0.6];
    let mut o = [0.0; 4];
    for i in 0..3 {
        let v = (c[i] * k).min(1.0);
        o[i] = v + (haze[i] - v) * far;
    }
    o[3] = 1.0;
    pm(o)
}

/// Rotates `p` about `c` by `a` (radians, clockwise on the screen for positive a, as y is up).
fn rot(p: [f64; 2], c: [f64; 2], a: f64) -> [f64; 2] {
    if a == 0.0 {
        return p;
    }
    let (s, co) = a.sin_cos();
    let d = [p[0] - c[0], p[1] - c[1]];
    [c[0] + d[0] * co + d[1] * s, c[1] - d[0] * s + d[1] * co]
}

/// The joint between `a` and its target `b` for two bones of `l1` and `l2`, bent toward `side`.
fn joint(a: [f64; 2], b: [f64; 2], l1: f64, l2: f64, side: f64) -> ([f64; 2], [f64; 2]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let reach = (l1 + l2) * 0.999;
    let (len_c, end) = if len > reach {
        (
            reach,
            [a[0] + d[0] / len * reach, a[1] + d[1] / len * reach],
        )
    } else {
        (len, b)
    };
    let along = (l1 * l1 - l2 * l2 + len_c * len_c) / (2.0 * len_c);
    let up = (l1 * l1 - along * along).max(0.0).sqrt();
    let u = [d[0] / len, d[1] / len];
    let n = [-u[1] * side, u[0] * side];
    (
        [
            a[0] + u[0] * along + n[0] * up,
            a[1] + u[1] * along + n[1] * up,
        ],
        end,
    )
}

impl Pen<'_> {
    /// A stroke of dye through the stencil, from `a` to `b` on the picture (px), `r` its half-width there.
    pub fn stencil(&mut self, a: [f64; 2], b: [f64; 2], r: f64, dye: u8) {
        let k = (dye as usize).min(DYES.len() - 1);
        let o = self.reg[k];
        let q = |p: [f64; 2]| {
            [
                ((p[0] + o[0]) * STRIP) as f32,
                (self.strip + (p[1] + o[1]) * STRIP) as f32,
            ]
        };
        let c = DYES[k];
        // the dye spreads a little past the stencil's edge
        let r = (r * STRIP + 0.5) as f32;
        let k = self.dye_alpha.clamp(0.0, 1.0);
        self.p.line(q(a), q(b), r, 0.9, [c[0], c[1], c[2], k]);
    }

    /// The whole picture `size` (px) stencilled in one dye, `alpha` of the way.
    pub fn wash(&mut self, dye: u8, alpha: f64, size: [f64; 2]) {
        let k = (dye as usize).min(DYES.len() - 1);
        let c = DYES[k];
        let a = alpha.clamp(0.0, 1.0) as f32;
        let (w, h) = ((size[0] * STRIP) as f32, (size[1] * STRIP) as f32);
        let y = self.strip as f32 + h * 0.5;
        self.p.line(
            [0.0, y],
            [w, y],
            h * 0.5 + 2.0,
            0.5,
            [c[0] * a, c[1] * a, c[2] * a, a],
        );
    }

    /// A ring of dye, centre `c` and radius `r` on the picture (px).
    pub fn stencil_ring(&mut self, c: [f64; 2], r: f64, w: f64, dye: u8, alpha: f32) {
        let k = (dye as usize).min(DYES.len() - 1);
        let o = self.reg[k];
        let q = [
            ((c[0] + o[0]) * STRIP) as f32,
            (self.strip + (c[1] + o[1]) * STRIP) as f32,
        ];
        let col = DYES[k];
        self.p.ring(
            q,
            (r * STRIP) as f32,
            (w * STRIP + 0.6) as f32,
            0.9,
            [col[0], col[1], col[2], alpha],
        );
    }

    fn dye_piece(&mut self, a: [f64; 2], b: [f64; 2], z: f64, r: f64, dye: u8) {
        let pa = self.v.px(a, z);
        let pb = self.v.px(b, z);
        self.stencil(pa, pb, r * self.v.s, dye);
    }

    fn nudge(&mut self, p: [f64; 2], k: f64) -> [f64; 2] {
        let m = self.miss * k;
        if m <= 0.0 {
            return p;
        }
        [p[0] + m * self.rng.signed(), p[1] + m * self.rng.signed()]
    }

    /// One turned piece of the doll: its body in shade, then its lit face toward the lamp (upper left).
    pub fn piece(&mut self, a: [f64; 2], b: [f64; 2], z: f64, r: f64, c: [f32; 3], far: f32) {
        let pa = self.v.px(a, z);
        let pb = self.v.px(b, z);
        let r = (r * self.v.s) as f32;
        let soft = (0.7 * self.v.ppp) as f32;
        let a32 = [pa[0] as f32, pa[1] as f32];
        let b32 = [pb[0] as f32, pb[1] as f32];
        self.p.line(a32, b32, r, soft, shade(c, 0.62, far));
        let o = [-0.3 * r, -0.34 * r];
        self.p.line(
            [a32[0] + o[0], a32[1] + o[1]],
            [b32[0] + o[0], b32[1] + o[1]],
            r * 0.6,
            r * 0.32 + soft,
            shade(c, 1.08, far),
        );
    }

    /// A doll in its pose.
    pub fn doll(&mut self, d: &Doll) {
        let s = d.size;
        let miss = d.moved.clamp(0.0, 1.0);
        let hip = self.nudge(d.hip, miss);
        let c = hip;
        let t = |p: [f64; 2]| rot(p, c, d.turn);
        let up = [d.tilt.sin(), d.tilt.cos()];
        let across = [up[1], -up[0]];
        let neck = [hip[0] + up[0] * 0.5 * s, hip[1] + up[1] * 0.5 * s];
        let sh = [
            [
                neck[0] - across[0] * 0.17 * s,
                neck[1] - across[1] * 0.17 * s,
            ],
            [
                neck[0] + across[0] * 0.17 * s,
                neck[1] + across[1] * 0.17 * s,
            ],
        ];
        let hips = [
            [hip[0] - across[0] * 0.08 * s, hip[1] - across[1] * 0.08 * s],
            [hip[0] + across[0] * 0.08 * s, hip[1] + across[1] * 0.08 * s],
        ];
        let far = d.far;
        let z = d.z;
        // legs: thigh and shin, knees out to the sides
        for i in 0..if d.lite { 0 } else { 2 } {
            let foot = self.nudge(d.feet[i], miss * 0.5);
            let side = if i == 0 { -1.0 } else { 1.0 };
            let (knee, end) = joint(hips[i], foot, 0.45 * s, 0.44 * s, side);
            let cloth = [WHITE[0] * d.legs, WHITE[1] * d.legs, WHITE[2] * d.legs];
            self.piece(t(hips[i]), t(knee), z, 0.07 * s, cloth, far);
            self.piece(t(knee), t(end), z, 0.06 * s, cloth, far);
            // espadenyes: the rope-soled shoes, dark
            self.piece(t(end), t(end), z, 0.055 * s, BLACK, far);
        }
        // the trunk, the faixa (the black sash wound tight round the waist), the shoulders
        let belly = [hip[0] + up[0] * 0.12 * s, hip[1] + up[1] * 0.12 * s];
        self.piece(t(belly), t(neck), z, 0.15 * s, d.shirt, far);
        let waist = [hip[0] + up[0] * 0.05 * s, hip[1] + up[1] * 0.05 * s];
        let wl = [
            waist[0] - across[0] * 0.1 * s,
            waist[1] - across[1] * 0.1 * s,
        ];
        let wr = [
            waist[0] + across[0] * 0.1 * s,
            waist[1] + across[1] * 0.1 * s,
        ];
        self.piece(t(wl), t(wr), z, 0.07 * s, BLACK, far);
        self.piece(t(sh[0]), t(sh[1]), z, 0.075 * s, d.shirt, far);
        if let Some(k) = d.dye {
            self.dye_piece(t(belly), t(neck), z, 0.15 * s, k);
            self.dye_piece(t(sh[0]), t(sh[1]), z, 0.075 * s, k);
        }
        // arms: upper and fore, elbows down
        for i in 0..2 {
            let hand = self.nudge(d.hands[i], miss);
            let side = if i == 0 { 1.0 } else { -1.0 };
            let (elbow, end) = joint(sh[i], hand, 0.3 * s, 0.29 * s, side);
            self.piece(t(sh[i]), t(elbow), z, 0.055 * s, d.shirt, far);
            self.piece(t(elbow), t(end), z, 0.048 * s, d.shirt, far);
            self.piece(t(end), t(end), z, 0.045 * s, SKIN, far);
            if let Some(k) = d.dye {
                self.dye_piece(t(sh[i]), t(elbow), z, 0.055 * s, k);
                self.dye_piece(t(elbow), t(end), z, 0.048 * s, k);
            }
        }
        // the head, bowed or up
        let bow = d.bow.clamp(0.0, 1.0);
        let hd = [
            neck[0] + up[0] * 0.17 * s + up[1] * 0.0 - up[0] * 0.08 * s * bow,
            neck[1] + up[1] * (0.17 - 0.09 * bow) * s,
        ];
        let hd = self.nudge(hd, miss * 0.6);
        self.piece(t(neck), t(neck), z, 0.06 * s, SKIN, far);
        self.piece(t(hd), t(hd), z, 0.105 * s, SKIN, far);
        let crown = [hd[0] + up[0] * 0.065 * s, hd[1] + up[1] * 0.065 * s];
        if d.helmet {
            // the pom de dalt's helmets: pale shells over the top of the head
            self.piece(t(crown), t(crown), z, 0.085 * s, WHITE, far);
        } else {
            // hair: a cap of dark paint on the crown, the face left bare
            let a = [crown[0] - up[1] * 0.03 * s, crown[1] + up[0] * 0.03 * s];
            let b = [crown[0] + up[1] * 0.03 * s, crown[1] - up[0] * 0.03 * s];
            self.piece(t(a), t(b), z, 0.06 * s, HAIR, far);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joint_reaches_or_stops_short() {
        let (k, e) = joint([0.0, 0.0], [0.0, -5.0], 0.45, 0.44, 1.0);
        assert!(k[0].is_finite() && (e[1] + 0.889).abs() < 0.01);
        let (k, _) = joint([0.0, 0.0], [0.0, -0.5], 0.45, 0.44, 1.0);
        assert!(k[0].abs() > 0.1);
    }
}
