//! The frame's geometry, built on the CPU once a drawing (sixteen a second): every trap's lobes, teeth and
//! trigger hairs, the petioles, the insects, the wiregrass, the flower stalk, the pitcher plants, the
//! probe. Each vertex carries its place on the screen and its depth, the grey the orthochromatic stock
//! gives it in the light (the print), and which dye's stencil it falls under (the colouring).

use crate::scene::{self, Cam, V3};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Screen pixels (full size) and depth (cm).
    pub pos: [f32; 3],
    /// The print's grey for this face, and (lobes) for the other face.
    pub lum: f32,
    pub alt: f32,
    /// The material's own coordinates (a lobe's s and ρ; a body's ellipse coordinates).
    pub uv: [f32; 2],
    pub mat: f32,
    pub dye: f32,
    /// Lobes: which face the lens sees (>0 the inner).
    pub face: f32,
}

/// Materials (`Vert::mat`).
pub const M_FLAT: f32 = 0.0;
pub const M_LOBE: f32 = 1.0;
pub const M_BODY: f32 = 2.0;
pub const M_PETAL: f32 = 4.0;
pub const M_LINE: f32 = 5.0;

/// Dyes (`Vert::dye`), one stencil each; a lobe's (10) is chosen by face in the shader.
pub const D_NONE: f32 = 0.0;
pub const D_CARMINE: f32 = 1.0;
pub const D_GREEN: f32 = 2.0;
pub const D_YELLOW: f32 = 4.0;
pub const D_AMBER: f32 = 5.0;
pub const D_GOLD: f32 = 6.0;
pub const D_LOBE: f32 = 10.0;

/// The light: the morning sun from the upper left behind the lens's shoulder.
pub const SUN: V3 = [-0.45, 0.78, -0.43];

pub struct Mesh {
    pub v: Vec<Vert>,
    pub cam: Cam,
}

impl Mesh {
    pub fn new(cam: Cam) -> Mesh {
        Mesh::reuse(cam, Vec::with_capacity(60_000))
    }

    /// A mesh writing into last drawing's vertex buffer, emptied (no allocation once it has grown).
    pub fn reuse(cam: Cam, mut v: Vec<Vert>) -> Mesh {
        v.clear();
        Mesh { v, cam }
    }

    pub fn tri(&mut self, a: Vert, b: Vert, c: Vert) {
        self.v.extend_from_slice(&[a, b, c]);
    }

    pub fn quad(&mut self, a: Vert, b: Vert, c: Vert, d: Vert) {
        self.v.extend_from_slice(&[a, b, c, a, c, d]);
    }

    /// A vertex at a place in the patch.
    pub fn at(&self, p: V3, lum: f32, dye: f32, mat: f32) -> Option<Vert> {
        let s = self.cam.project(p)?;
        Some(Vert {
            pos: s,
            lum,
            alt: lum,
            dye,
            mat,
            ..Default::default()
        })
    }

    /// A tapered stroke between two places: `w0`, `w1` its widths in cm (at least `min_px` pixels).
    #[allow(clippy::too_many_arguments)] // a stroke's ends, widths, grey, dye and floor, said together
    pub fn line(&mut self, a: V3, b: V3, w0: f32, w1: f32, lum: f32, dye: f32, min_px: f32) {
        let (Some(pa), Some(pb)) = (self.cam.project(a), self.cam.project(b)) else {
            return;
        };
        self.line_px(pa, pb, w0, w1, lum, dye, min_px);
    }

    /// The same between screen points (with depths).
    #[allow(clippy::too_many_arguments)] // as `line`
    pub fn line_px(
        &mut self,
        pa: [f32; 3],
        pb: [f32; 3],
        w0: f32,
        w1: f32,
        lum: f32,
        dye: f32,
        min_px: f32,
    ) {
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
        let n = [-d[1] / l, d[0] / l];
        let ra = (0.5 * w0 * self.cam.scale(pa[2])).max(0.5 * min_px);
        let rb = (0.5 * w1 * self.cam.scale(pb[2])).max(0.5 * min_px);
        let mk = |p: [f32; 3], r: f32, side: f32| Vert {
            pos: [p[0] + n[0] * r * side, p[1] + n[1] * r * side, p[2]],
            lum,
            alt: lum,
            uv: [side, 0.0],
            mat: M_LINE,
            dye,
            ..Default::default()
        };
        self.quad(
            mk(pa, ra, -1.0),
            mk(pa, ra, 1.0),
            mk(pb, rb, 1.0),
            mk(pb, rb, -1.0),
        );
    }

    /// A flat ellipse facing the lens at `c`, its long axis along `fwd`: half-length `a`, half-width `b`
    /// (cm). `mat` M_BODY gives it a shine.
    #[allow(clippy::too_many_arguments)] // an ellipse's place, axes, grey, dye and material
    pub fn ellipse(&mut self, c: V3, fwd: V3, a: f32, b: f32, lum: f32, dye: f32, mat: f32) {
        let Some(pc) = self.cam.project(c) else {
            return;
        };
        let Some(pf) = self.cam.project(scene::madd(c, fwd, a)) else {
            return;
        };
        let k = self.cam.scale(pc[2]);
        let mut ax = [pf[0] - pc[0], pf[1] - pc[1]];
        let la = (ax[0] * ax[0] + ax[1] * ax[1]).sqrt();
        // seen end-on, a body still has some length
        let min_a = 0.55 * b * k;
        if la < min_a {
            let s = if la > 1e-4 { min_a / la } else { 0.0 };
            ax = if la > 1e-4 {
                [ax[0] * s, ax[1] * s]
            } else {
                [min_a, 0.0]
            };
        }
        let la = (ax[0] * ax[0] + ax[1] * ax[1]).sqrt().max(1e-4);
        let bx = [-ax[1] / la * b * k, ax[0] / la * b * k];
        const N: usize = 12;
        let centre = Vert {
            pos: pc,
            lum,
            alt: lum,
            uv: [0.0, 0.0],
            mat,
            dye,
            ..Default::default()
        };
        let rim = |i: usize| {
            let t = i as f32 / N as f32 * std::f32::consts::TAU;
            let (c, s) = (t.cos(), t.sin());
            Vert {
                pos: [
                    pc[0] + ax[0] * c + bx[0] * s,
                    pc[1] + ax[1] * c + bx[1] * s,
                    pc[2],
                ],
                uv: [c, s],
                ..centre
            }
        };
        for i in 0..N {
            self.tri(centre, rim(i), rim(i + 1));
        }
    }
}

/// How lit a face is (0.3 in shade … 1 full sun), from its normal.
pub fn light(n: V3) -> f32 {
    0.32 + 0.68 * scene::dot(scene::norm(n), scene::norm(SUN)).max(0.0)
}
