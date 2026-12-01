//! The patch of savanna the camera looks at, in centimetres: the ground is y = 0, x to the right, z away
//! from the lens. One flytrap rosette stands in focus a hand's breadth from the lens, the camera low on the
//! sand as F. Percy Smith set his close to the plant; a second rosette, the wiregrass, a flower stalk and the
//! pitcher plants stand about it, the longleaf pines far behind (drawn by the background pass).

pub type V3 = [f32; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-9);
    mul(a, 1.0 / l)
}
/// `a + b*k`.
pub fn madd(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

/// The lens: where it stands, which way it looks, its focal length in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub eye: V3,
    pub right: V3,
    pub up: V3,
    pub fwd: V3,
    pub f: f32,
    pub cx: f32,
    pub cy: f32,
}

/// Where the lens is focused (cm along its axis): the hero trap.
pub const FOCUS_CM: f32 = 18.5;

impl Cam {
    /// The lens for a target of `w`×`h` pixels.
    pub fn new(w: f32, h: f32) -> Cam {
        // aimed so the hero trap sits a little above the middle, the near rosettes below it
        // (the layout is fixed: where the hero's trap sits is worked out once)
        static HERO: std::sync::OnceLock<V3> = std::sync::OnceLock::new();
        let hero = *HERO.get_or_init(|| leaves()[0].frame().mid);
        let at = [hero[0] + 0.6, hero[1] - 0.9, hero[2] + 1.0];
        let eye = [at[0] - 0.6, 6.0, -10.5];
        let fwd = norm(sub(at, eye));
        let right = norm(cross([0.0, 1.0, 0.0], fwd));
        let up = cross(fwd, right);
        // the hero trap about half the width across; on a wide screen, not so close the scene is a sliver
        let f = 2.5 * w.min(0.62 * h);
        Cam {
            eye,
            right,
            up,
            fwd,
            f,
            cx: 0.5 * w,
            cy: 0.47 * h,
        }
    }

    /// A place on the screen (px) and its depth (cm along the axis); None behind the lens.
    pub fn project(&self, p: V3) -> Option<[f32; 3]> {
        let d = sub(p, self.eye);
        let z = dot(d, self.fwd);
        if z < 0.5 {
            return None;
        }
        Some([
            self.cx + self.f * dot(d, self.right) / z,
            self.cy - self.f * dot(d, self.up) / z,
            z,
        ])
    }

    /// Pixels a centimetre measures at depth `z`.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z.max(0.5)
    }

    /// The ray through a screen point (px), as a unit direction.
    pub fn ray(&self, px: [f32; 2]) -> V3 {
        let x = (px[0] - self.cx) / self.f;
        let y = (self.cy - px[1]) / self.f;
        norm(add(self.fwd, add(mul(self.right, x), mul(self.up, y))))
    }

    /// The screen's height (px from the top) of the horizon.
    pub fn horizon(&self) -> f32 {
        // a direction level with the ground, straight ahead
        let level = norm([self.fwd[0], 0.0, self.fwd[2]]);
        self.cy - self.f * dot(level, self.up) / dot(level, self.fwd)
    }
}

/// One leaf of a rosette: its petiole lies along the ground from the rosette's heart, the trap at its end.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    /// The rosette's heart on the ground.
    pub heart: V3,
    /// The petiole's heading (radians in the ground plane, 0 toward the lens) and length (cm).
    pub heading: f32,
    pub petiole: f32,
    /// The trap's length along its midrib, and a lobe's width (cm).
    pub length: f32,
    pub width: f32,
    /// How far the trap's mouth leans back toward the lens (radians from straight up).
    pub lean: f32,
    /// How far the midrib turns from the petiole's line (radians about the vertical).
    pub turn: f32,
}

/// A trap's frame: its hinge's middle, the midrib's direction, its mouth's up and its side (X × U).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub base: V3,
    pub mid: V3,
    pub x: V3,
    pub u: V3,
    pub s: V3,
}

impl Leaf {
    /// The petiole's direction on the ground.
    pub fn dir(&self) -> V3 {
        [self.heading.sin(), 0.0, -self.heading.cos()]
    }

    /// Where the petiole ends and the trap begins (a little off the ground).
    pub fn neck(&self) -> V3 {
        let d = self.dir();
        add(
            self.heart,
            [
                d[0] * self.petiole,
                0.5 + 0.12 * self.petiole,
                d[2] * self.petiole,
            ],
        )
    }

    pub fn frame(&self) -> Frame {
        let d = self.dir();
        let (c, s) = (self.turn.cos(), self.turn.sin());
        // the midrib carries on from the petiole, rising a little, turned by `turn`
        let (hx, hz) = (d[0] * c - d[2] * s, d[0] * s + d[2] * c);
        // and never broadside to the lens: at least three-quarter on, so the gape and both fringes of
        // teeth show as a mouth rather than one lobe's flat face
        let l = (hx * hx + hz * hz).sqrt().max(1e-6);
        let (hx, hz) = (hx / l, hz / l);
        let z = if hz < 0.0 {
            -hz.abs().max(QUARTER)
        } else {
            hz.max(QUARTER)
        };
        let x = hx.signum() * (1.0 - z * z).max(0.0).sqrt();
        let x0 = norm([x, 0.28, z]);
        // the mouth up, leaned back toward the lens about the midrib's side
        let side0 = norm(cross(x0, [0.0, 1.0, 0.0]));
        let up0 = norm(cross(side0, x0));
        let to_lens = norm([0.0, 0.35, -1.0]);
        // lean the mouth toward the lens: rotate up0 toward the lens's direction, within the plane ⟂ x0
        let t = norm(sub(to_lens, mul(x0, dot(to_lens, x0))));
        let u = norm(add(mul(up0, self.lean.cos()), mul(t, self.lean.sin())));
        let x = x0;
        let s = norm(cross(x, u));
        let base = self.neck();
        Frame {
            base,
            mid: madd(base, x, 0.5 * self.length),
            x,
            u,
            s,
        }
    }
}

/// The patch's rosettes: the hero's, whose first trap lies broadside in focus mid-frame; one behind and
/// to the left; a young one close to the lens at the bottom, out of focus; a small one at the back right.
/// How much of their listed lean the traps other than the hero keep.
const LEAN_REST: f32 = 0.0;

/// The least a midrib turns from broadside (its share along the lens's line of sight).
const QUARTER: f32 = 0.45;

pub fn leaves() -> Vec<Leaf> {
    // (heading deg, petiole, length, width, lean deg, turn deg)
    type L = (f32, f32, f32, f32, f32, f32);
    let rosettes: [(V3, &[L]); 6] = [
        (
            HERO_HEART,
            &[
                (-70.0, 1.8, 3.8, 1.65, 40.0, -15.0),
                (-25.0, 1.6, 3.0, 1.3, 32.0, 20.0),
                (30.0, 1.7, 3.0, 1.3, 26.0, -15.0),
                (125.0, 1.7, 2.7, 1.2, 20.0, 0.0),
                (180.0, 1.7, 2.6, 1.15, 18.0, -10.0),
                (-130.0, 1.7, 2.6, 1.1, 20.0, 15.0),
            ],
        ),
        (
            BACK_HEART,
            &[
                (20.0, 2.0, 3.0, 1.3, 28.0, -10.0),
                (-50.0, 2.0, 2.8, 1.2, 26.0, 12.0),
                (85.0, 1.9, 2.7, 1.2, 22.0, -8.0),
                (-120.0, 1.8, 2.5, 1.1, 18.0, 10.0),
                (150.0, 1.8, 2.6, 1.1, 18.0, -10.0),
            ],
        ),
        (
            [-4.4, 0.0, 0.2],
            &[
                (40.0, 1.5, 2.6, 1.15, 34.0, -20.0),
                (110.0, 1.5, 2.4, 1.05, 28.0, 0.0),
                (-35.0, 1.4, 2.3, 1.0, 34.0, 10.0),
                (-150.0, 1.4, 2.3, 1.0, 20.0, 0.0),
            ],
        ),
        (
            [2.6, 0.0, -0.6],
            &[
                (-95.0, 1.5, 2.4, 1.05, 34.0, 10.0),
                (-30.0, 1.4, 2.3, 1.0, 30.0, -10.0),
                (170.0, 1.4, 2.0, 0.9, 20.0, 0.0),
                (40.0, 1.4, 2.1, 0.95, 24.0, 0.0),
            ],
        ),
        (
            [-0.6, 0.0, -3.4],
            &[
                (-60.0, 1.1, 1.8, 0.8, 40.0, 10.0),
                (45.0, 1.1, 1.7, 0.75, 36.0, -10.0),
                (170.0, 1.0, 1.5, 0.7, 24.0, 0.0),
            ],
        ),
        (
            [6.5, 0.0, 16.0],
            &[
                (-60.0, 1.6, 2.1, 0.95, 30.0, 10.0),
                (20.0, 1.5, 2.0, 0.9, 26.0, -10.0),
                (150.0, 1.4, 1.8, 0.8, 20.0, 0.0),
            ],
        ),
    ];
    let mut v = Vec::new();
    for (heart, ls) in rosettes {
        for &(h, p, l, w, lean, turn) in ls {
            // the hero leans its mouth to the lens; the rest stand nearer upright, so their jaws show
            let lean = if v.is_empty() {
                0.55 * lean
            } else {
                LEAN_REST * lean
            };
            v.push(Leaf {
                heart,
                heading: h.to_radians(),
                petiole: p,
                length: l,
                width: w,
                lean: lean.to_radians(),
                turn: turn.to_radians(),
            });
        }
    }
    v
}

/// The rosette hearts (for the flower stalk and the ground's darker sphagnum about them).
pub const HERO_HEART: V3 = [1.6, 0.0, 6.4];
/// The back rosette's heart, from which the flower stalk rises.
pub const BACK_HEART: V3 = [-4.5, 0.0, 14.0];

/// A small hash, for placing things the same way every time.
pub fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0xFF_FFFF) as f32 / 16_777_216.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_trap_is_in_view_and_in_focus() {
        let cam = Cam::new(1170.0, 2532.0);
        let leaf = leaves()[0];
        let fr = leaf.frame();
        let p = cam.project(fr.mid).expect("in front of the lens");
        assert!(p[0] > 200.0 && p[0] < 970.0, "x {p:?}");
        assert!(p[1] > 0.35 * 2532.0 && p[1] < 0.8 * 2532.0, "y {p:?}");
        assert!((p[2] - FOCUS_CM).abs() < 4.0, "depth {}", p[2]);
        // the mouth faces the lens a little
        assert!(dot(fr.u, sub(cam.eye, fr.mid)) > 0.0);
    }

    #[test]
    fn the_horizon_is_in_the_upper_third() {
        let cam = Cam::new(1170.0, 2532.0);
        let h = cam.horizon();
        assert!(h > 0.03 * 2532.0 && h < 0.4 * 2532.0, "{h}");
    }
}

#[cfg(test)]
mod layout {
    use super::*;
    #[test]
    #[ignore]
    fn print_layout() {
        let (w, h) = (1170.0, 2532.0);
        let cam = Cam::new(w, h);
        println!("horizon {:.2}", cam.horizon() / h);
        for (i, l) in leaves().iter().enumerate() {
            let fr = l.frame();
            if let Some(p) = cam.project(fr.mid) {
                let tc = norm(sub(cam.eye, fr.mid));
                println!(
                    "{i}: {:.2} {:.2} z {:.1} len_px/w {:.2}  U.c {:.2} X.c {:.2}",
                    p[0] / w,
                    p[1] / h,
                    p[2],
                    l.length * cam.scale(p[2]) / w,
                    dot(fr.u, tc),
                    dot(fr.x, tc)
                );
            }
        }
        for p in [[-3.0f32, 12.5, 15.0], HERO_HEART] {
            if let Some(s) = cam.project(p) {
                println!("{p:?}: {:.2} {:.2}", s[0] / w, s[1] / h);
            }
        }
    }
}
