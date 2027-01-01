//! The camera on its stand over the set: an eye looking down across the steppe toward the backcloth,
//! framed so the harem and the wolves round it fit the screen's width whatever its shape. When the
//! stallion runs at a wolf the camera is pushed in on its stand toward them, and drawn back after.

/// Where the camera stands and looks from when it is not pushed in.
const EYE: V3 = [0.0, 7.5, -8.5];
const LOOK: V3 = [0.0, 0.0, 10.0];

pub type V3 = [f64; 3];

fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: V3,
    pub fwd: V3,
    pub right: V3,
    pub up: V3,
    /// tan of half the vertical field, and width / height
    pub tanv: f64,
    pub aspect: f64,
    /// the screen in pixels
    pub size: [f64; 2],
}

impl View {
    pub fn new(size: [f64; 2]) -> View {
        View::framed(size, 0.0, [0.0, 0.0])
    }

    /// The view pushed in by `push` (0 not at all .. 1 fully) toward a point on the ground.
    pub fn framed(size: [f64; 2], push: f64, at: [f64; 2]) -> View {
        let aspect = (size[0] / size[1].max(1.0)).clamp(0.2, 5.0);
        // the herd's ground ~17 m off: at least ~17 m of it across the screen
        let tanv = (0.36 / aspect).clamp(0.5, 1.1);
        let k = push.clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let to = [at[0], 0.4, at[1] + 5.5];
        let look = [
            LOOK[0] + (to[0] - LOOK[0]) * k * 0.9,
            LOOK[1] + (to[1] - LOOK[1]) * k * 0.9,
            LOOK[2] + (to[2] - LOOK[2]) * k * 0.9,
        ];
        // nearer, and looking down more steeply over the herd to the clash, never so near that a horse
        // between passes under the lens
        let (back, high) = (1.0 - 0.3 * k, 1.0 - 0.05 * k);
        let eye = [
            look[0] + (EYE[0] - LOOK[0]) * back,
            look[1] + (EYE[1] - LOOK[1]) * high,
            look[2] + (EYE[2] - LOOK[2]) * back,
        ];
        let fwd = unit(sub3(look, eye));
        let right = unit(cross([0.0, 1.0, 0.0], fwd));
        let up = cross(fwd, right);
        View {
            eye,
            fwd,
            right,
            up,
            tanv,
            aspect,
            size,
        }
    }

    /// The ray through a pixel.
    pub fn ray(&self, px: [f64; 2]) -> V3 {
        let x = (px[0] / self.size[0] * 2.0 - 1.0) * self.tanv * self.aspect;
        let y = (1.0 - px[1] / self.size[1] * 2.0) * self.tanv;
        unit([
            self.fwd[0] + self.right[0] * x + self.up[0] * y,
            self.fwd[1] + self.right[1] * x + self.up[1] * y,
            self.fwd[2] + self.right[2] * x + self.up[2] * y,
        ])
    }

    /// The ground (x, z) under a pixel, if it looks down at it (far points are clamped to the set).
    pub fn ground(&self, px: [f64; 2]) -> [f64; 2] {
        let d = self.ray(px);
        let dy = d[1].min(-0.05);
        let t = (-self.eye[1] / dy).min(80.0);
        [
            (self.eye[0] + d[0] * t).clamp(-30.0, 30.0),
            (self.eye[2] + d[2] * t).clamp(-14.0, 40.0),
        ]
    }

    /// A point of the set on the screen (pixels).
    pub fn screen(&self, p: V3) -> [f64; 2] {
        let d = sub3(p, self.eye);
        let z = (d[0] * self.fwd[0] + d[1] * self.fwd[1] + d[2] * self.fwd[2]).max(1e-3);
        let x = (d[0] * self.right[0] + d[1] * self.right[1] + d[2] * self.right[2]) / z;
        let y = (d[0] * self.up[0] + d[1] * self.up[1] + d[2] * self.up[2]) / z;
        [
            (x / (self.tanv * self.aspect) + 1.0) * 0.5 * self.size[0],
            (1.0 - y / self.tanv) * 0.5 * self.size[1],
        ]
    }
}
