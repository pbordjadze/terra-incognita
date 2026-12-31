//! The sphere under the globe's hand (Adrift's camera.rs): turning, dragging, pinching and twisting the camera,
//! and the quaternions Home's flight is slerped by.

use crate::model::{Camera, Disc, LonLat};

pub(super) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Terra's ease: cubic in, cubic out.
pub(super) fn ease_in_out(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// The globe turned as a finger moving (dx, dy) points would drag the point at the screen's centre:
/// a trackball about the view's axis (dy, dx, 0) by hypot(dx, dy) / r.
pub(super) fn turn(cam: Camera, disc: &Disc, dx: f64, dy: f64) -> Camera {
    if disc.r <= 0.0 || (dx == 0.0 && dy == 0.0) {
        return cam;
    }
    cam.turned([dy, dx, 0.0], dx.hypot(dy) / disc.r)
}

/// A drag: `grab`, the place the finger took, exactly under the finger at (x, y), by the one rotation
/// carrying its view direction to the finger's; off the disc, or the place gone round the back, the
/// finger's own move turns the globe by `turn`.
pub(super) fn drag(
    cam: Camera,
    disc: &Disc,
    grab: Option<LonLat>,
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
) -> Camera {
    let Some(grab) = grab else {
        return turn(cam, disc, dx, dy);
    };
    let vx = (x - disc.cx) / disc.r;
    let vy = (disc.cy - y) / disc.r;
    let r2 = vx * vx + vy * vy;
    let a = cam.view(grab.to_xyz());
    if r2 >= 1.0 || a[2] <= 0.0 {
        return turn(cam, disc, dx, dy);
    }
    let b = [vx, vy, (1.0 - r2).sqrt()];
    let axis = cross(a, b);
    if dot(axis, axis) < 1e-24 {
        return cam;
    }
    cam.turned(axis, dot(a, b).clamp(-1.0, 1.0).acos())
}

/// Two fingers: zoom by `factor`, and the place under (ax, ay) moved to (bx, by). Returns the camera
/// and the disc as it is drawn now (grown with the zoom).
#[allow(clippy::too_many_arguments)] // the camera, the disc and two fingers' points: each argument is one thing the pinch reads
pub(super) fn pinch(
    cam: Camera,
    disc: &Disc,
    grab: Option<LonLat>,
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    factor: f64,
    min: f64,
    max: f64,
) -> (Camera, Disc) {
    let mut cam = cam;
    let z0 = cam.zoom;
    cam.zoom = (z0 * factor).clamp(min, max);
    let grown = Disc {
        r: disc.r * cam.zoom / z0,
        ..*disc
    };
    (drag(cam, &grown, grab, bx, by, bx - ax, by - ay), grown)
}

/// The twist: the orb rolled about the place under (x, y) by the fingers' turn on the screen
/// (y down: positive is clockwise), so what they hold turns with them.
pub(super) fn twist(cam: Camera, disc: &Disc, x: f64, y: f64, angle: f64) -> Camera {
    if angle == 0.0 || disc.r <= 0.0 {
        return cam;
    }
    let vx = (x - disc.cx) / disc.r;
    let vy = (disc.cy - y) / disc.r;
    let r2 = vx * vx + vy * vy;
    let axis = if r2 < 1.0 {
        [vx, vy, (1.0 - r2).sqrt()]
    } else {
        [0.0, 0.0, 1.0]
    };
    // view z toward the reader: a positive turn about it is counterclockwise on the screen
    cam.turned(axis, -angle)
}

/// A rotation (columns) as a unit quaternion (w, x, y, z).
pub(super) fn mat_quat(c: [[f64; 3]; 3]) -> [f64; 4] {
    let m = |i: usize, j: usize| c[j][i];
    let tr = m(0, 0) + m(1, 1) + m(2, 2);
    let q = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        [
            0.25 * s,
            (m(2, 1) - m(1, 2)) / s,
            (m(0, 2) - m(2, 0)) / s,
            (m(1, 0) - m(0, 1)) / s,
        ]
    } else if m(0, 0) > m(1, 1) && m(0, 0) > m(2, 2) {
        let s = (1.0 + m(0, 0) - m(1, 1) - m(2, 2)).sqrt() * 2.0;
        [
            (m(2, 1) - m(1, 2)) / s,
            0.25 * s,
            (m(0, 1) + m(1, 0)) / s,
            (m(0, 2) + m(2, 0)) / s,
        ]
    } else if m(1, 1) > m(2, 2) {
        let s = (1.0 + m(1, 1) - m(0, 0) - m(2, 2)).sqrt() * 2.0;
        [
            (m(0, 2) - m(2, 0)) / s,
            (m(0, 1) + m(1, 0)) / s,
            0.25 * s,
            (m(1, 2) + m(2, 1)) / s,
        ]
    } else {
        let s = (1.0 + m(2, 2) - m(0, 0) - m(1, 1)).sqrt() * 2.0;
        [
            (m(1, 0) - m(0, 1)) / s,
            (m(0, 2) + m(2, 0)) / s,
            (m(1, 2) + m(2, 1)) / s,
            0.25 * s,
        ]
    };
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// A unit quaternion as a rotation (columns).
pub(super) fn quat_mat(q: [f64; 4]) -> [[f64; 3]; 3] {
    let [w, x, y, z] = q;
    let r = [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ];
    [
        [r[0][0], r[1][0], r[2][0]],
        [r[0][1], r[1][1], r[2][1]],
        [r[0][2], r[1][2], r[2][2]],
    ]
}

/// The shortest turn from `a` to `b`, a share `t` of the way.
pub(super) fn slerp(a: [f64; 4], b: [f64; 4]) -> impl Fn(f64) -> [f64; 4] {
    let mut b = b;
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if d < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        d = -d;
    }
    move |t| {
        let (wa, wb) = if d > 0.9995 {
            (1.0 - t, t)
        } else {
            let th = d.clamp(-1.0, 1.0).acos();
            (((1.0 - t) * th).sin() / th.sin(), (t * th).sin() / th.sin())
        };
        let q = [
            wa * a[0] + wb * b[0],
            wa * a[1] + wb * b[1],
            wa * a[2] + wb * b[2],
            wa * a[3] + wb * b[3],
        ];
        let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
    }
}
