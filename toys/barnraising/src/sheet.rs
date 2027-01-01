//! What a plate is exposed from: a list of flat shapes in the picture, each with the tone the wet plate took
//! from it (its exposure, 0 black to 1 white: blue and white things bright, red, green and brown ones dark, as
//! collodion saw them) and, where the colourist laid one, a dye. Shapes are put in by depth, nearest last, and
//! sorted before they go to the GPU (`draw.rs`).
//!
//! The camera (`Cam`) is a view camera on its stand: a wide lens, its front raised to bring the frame's top
//! into the plate without tipping the camera (so verticals stay upright, as the period's photographers kept
//! them).

pub type V3 = [f32; 3];

/// One corner of a shape: where (pixels), its exposure, the dye's two numbers (0.5 none) and its cover.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    pub p: [f32; 2],
    pub c: [f32; 4],
}

/// A dye, as the colourist's two numbers (`plate.wgsl` turns them to a colour): none is [0, 0].
pub type Dye = [f32; 2];
pub const NO_DYE: Dye = [0.0, 0.0];

/// Each seat's dye, the same on every phone: Prussian blue, madder, verdigris, gamboge, then again.
pub fn dye(seat: u8) -> Dye {
    match seat % 4 {
        0 => [0.62, -0.08],
        1 => [-0.1, 0.62],
        2 => [0.22, -0.6],
        _ => [-0.66, 0.12],
    }
}

/// What a shape is put in with.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub tone: f32,
    pub dye: Dye,
    /// how much of the dye (0..1)
    pub wash: f32,
    /// cover: 1 solid, less for a ghost (a thing that moved while the plate was open)
    pub a: f32,
}

impl Ink {
    pub fn tone(tone: f32) -> Ink {
        Ink {
            tone,
            dye: NO_DYE,
            wash: 0.0,
            a: 1.0,
        }
    }
    pub fn dyed(tone: f32, dye: Dye, wash: f32) -> Ink {
        Ink {
            tone,
            dye,
            wash,
            a: 1.0,
        }
    }
    pub fn ghost(self, a: f32) -> Ink {
        Ink {
            a: self.a * a,
            ..self
        }
    }
    pub fn shade(self, k: f32) -> Ink {
        Ink {
            tone: self.tone * k,
            ..self
        }
    }
    fn c(&self) -> [f32; 4] {
        let w = self.wash.clamp(0.0, 1.0);
        [
            self.tone.clamp(0.0, 1.0),
            0.5 + 0.5 * self.dye[0] * w,
            0.5 + 0.5 * self.dye[1] * w,
            self.a.clamp(0.0, 1.0),
        ]
    }
}

use crate::frame::DECK_NEAR;

#[derive(Clone, Copy, Debug)]

pub struct Cam {
    pub pos: V3,
    pub yaw: f32,
    pub pitch: f32,
    /// focal length in pixels, and the picture's centre
    pub f: f32,
    pub cx: f32,
    pub cy: f32,
}

impl Cam {
    /// The camera for a picture `w` by `h` pixels, on its stand in front of the bent at `z` (the one being
    /// raised), a little to its left, its lens level and its front raised.
    pub fn new(w: f32, h: f32) -> Cam {
        Cam::facing(w, h, 20.0)
    }

    pub fn facing(w: f32, h: f32, z: f32) -> Cam {
        // a wide-angle lens of the 1860s (a globe lens covers near ninety degrees) on a tall plate
        let across = (w / h).clamp(0.3, 1.6);
        let hfov = (52.0f32 - 10.0 * (across - 0.46).clamp(0.0, 1.0)).to_radians();
        Cam {
            pos: [-0.7, 2.7, (z - 12.8).max(DECK_NEAR + 0.4)],
            yaw: 3.0f32.to_radians(),
            pitch: 0.0,
            f: (w * 0.5) / (hfov * 0.5).tan(),
            cx: w * 0.5,
            // the raised front: the horizon sits above the middle, the floor and the crews below it
            cy: h * (0.36 + 0.08 * (across - 0.46).clamp(0.0, 1.0)),
        }
    }

    /// The stand carried in among a crew, on its side of the deck (`hand` -1 the left), lower, `back`
    /// metres before the bent at `z`: the plate made once the bent is high enough to stand under.
    pub fn near(w: f32, h: f32, z: f32, hand: f32, back: f32) -> Cam {
        let mut c = Cam::facing(w, h, z);
        c.pos = [2.1 * hand, 2.1, (z - back).max(DECK_NEAR + 0.4)];
        c.yaw = (-3.0 * hand).to_radians();
        c
    }

    /// The camera's own frame: right, up, forward.
    fn axes(&self) -> (V3, V3, V3) {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let fwd = [sy * cp, sp, cy * cp];
        let right = [cy, 0.0, -sy];
        let up = [-sy * sp, cp, -cy * sp];
        (right, up, fwd)
    }

    /// A world point in the picture: pixels and its depth (metres ahead), or None behind.
    pub fn project(&self, p: V3) -> Option<[f32; 3]> {
        let d = sub(p, self.pos);
        let (r, u, f) = self.axes();
        let z = dot(d, f);
        if z < 0.3 {
            return None;
        }
        let x = dot(d, r);
        let y = dot(d, u);
        Some([self.cx + self.f * x / z, self.cy - self.f * y / z, z])
    }

    /// Pixels a metre at this depth.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z.max(0.3)
    }

    /// What the land's shader needs: the camera's place, its turn, and the lens.
    pub fn uniform(&self) -> [f32; 8] {
        [
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.yaw,
            self.pitch,
            self.f,
            self.cx,
            self.cy,
        ]
    }
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    add(a, mul(sub(b, a), t))
}

/// A group of shapes at one depth.
#[derive(Clone, Copy, Debug)]
struct Item {
    z: f32,
    from: u32,
    to: u32,
}

/// The plate's shapes as they are put in, then in depth order.
pub struct Sheet {
    pub cam: Cam,
    pub w: f32,
    pub h: f32,
    /// pixels a point
    pub ppp: f32,
    /// the floor: drawn first, in the order given
    floor: Vec<Vert>,
    /// everything standing, grouped by depth
    raw: Vec<Vert>,
    items: Vec<Item>,
    open: Option<(f32, u32)>,
    /// dyes laid over the finished plate (the colourist's marks), drawn last into the dye alone
    pub dyes: Vec<Vert>,
    /// all standing shapes, sorted (what `draw.rs` uploads after the floor)
    pub sorted: Vec<Vert>,
    to_floor: bool,
}

impl Sheet {
    pub fn new(w: f32, h: f32, ppp: f32) -> Sheet {
        Sheet {
            cam: Cam::new(w, h),
            w,
            h,
            ppp,
            floor: Vec::with_capacity(4096),
            raw: Vec::with_capacity(32768),
            items: Vec::with_capacity(512),
            open: None,
            dyes: Vec::with_capacity(1024),
            sorted: Vec::with_capacity(32768),
            to_floor: false,
        }
    }

    pub fn clear(&mut self) {
        self.floor.clear();
        self.raw.clear();
        self.items.clear();
        self.dyes.clear();
        self.sorted.clear();
        self.open = None;
        self.to_floor = false;
    }

    /// What follows goes on the floor (in order, under everything standing).
    pub fn floor(&mut self, on: bool) {
        self.end();
        self.to_floor = on;
    }

    /// What follows is one thing at this depth (sorted with the others).
    pub fn begin(&mut self, z: f32) {
        self.end();
        self.open = Some((z, self.raw.len() as u32));
    }

    pub fn end(&mut self) {
        if let Some((z, from)) = self.open.take() {
            let to = self.raw.len() as u32;
            if to > from {
                self.items.push(Item { z, from, to });
            }
        }
    }

    /// Sorts the standing shapes far to near.
    pub fn finish(&mut self) {
        self.end();
        self.items
            .sort_by(|a, b| b.z.partial_cmp(&a.z).unwrap_or(std::cmp::Ordering::Equal));
        self.sorted.clear();
        self.sorted.extend_from_slice(&self.floor);
        for it in &self.items {
            self.sorted
                .extend_from_slice(&self.raw[it.from as usize..it.to as usize]);
        }
    }

    fn out(&mut self) -> &mut Vec<Vert> {
        if self.to_floor {
            &mut self.floor
        } else {
            &mut self.raw
        }
    }

    pub fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], ink: Ink) {
        let col = ink.c();
        let o = self.out();
        o.push(Vert { p: a, c: col });
        o.push(Vert { p: b, c: col });
        o.push(Vert { p: c, c: col });
    }

    /// A convex polygon, as a fan.
    pub fn poly(&mut self, pts: &[[f32; 2]], ink: Ink) {
        for i in 1..pts.len().saturating_sub(1) {
            self.tri(pts[0], pts[i], pts[i + 1], ink);
        }
    }

    pub fn quad(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], ink: Ink) {
        self.tri(a, b, c, ink);
        self.tri(a, c, d, ink);
    }

    /// A thick line in the picture, `wa` and `wb` pixels wide at its ends, square-ended.
    pub fn seg(&mut self, a: [f32; 2], b: [f32; 2], wa: f32, wb: f32, ink: Ink) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
        let n = [-d[1] / l, d[0] / l];
        let (ha, hb) = (wa * 0.5, wb * 0.5);
        self.quad(
            [a[0] + n[0] * ha, a[1] + n[1] * ha],
            [b[0] + n[0] * hb, b[1] + n[1] * hb],
            [b[0] - n[0] * hb, b[1] - n[1] * hb],
            [a[0] - n[0] * ha, a[1] - n[1] * ha],
            ink,
        );
    }

    /// An ellipse in the picture.
    pub fn oval(&mut self, c: [f32; 2], rx: f32, ry: f32, ink: Ink) {
        let n = if rx.max(ry) > 12.0 { 16 } else { 9 };
        let mut prev = [c[0] + rx, c[1]];
        for i in 1..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let p = [c[0] + rx * a.cos(), c[1] + ry * a.sin()];
            self.tri(c, prev, p, ink);
            prev = p;
        }
    }

    /// A square timber from `a` to `b` (world), `w` metres thick: its lit face and its shaded face, the
    /// lit one toward `lit` (the picture's left, -1, or right, 1).
    pub fn timber(&mut self, a: V3, b: V3, w: f32, ink: Ink, lit: f32) {
        let (Some(pa), Some(pb)) = (self.cam.project(a), self.cam.project(b)) else {
            return;
        };
        let wa = w * self.cam.scale(pa[2]);
        let wb = w * self.cam.scale(pb[2]);
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
        let mut n = [-d[1] / l, d[0] / l];
        if n[0] * lit < 0.0 {
            n = [-n[0], -n[1]];
        }
        let (a2, b2) = ([pa[0], pa[1]], [pb[0], pb[1]]);
        let off = |p: [f32; 2], k: f32| [p[0] + n[0] * k, p[1] + n[1] * k];
        // the lit face a little wider than the shaded one: the sun is to one side and above
        self.quad(
            off(a2, -wa * 0.42),
            off(b2, -wb * 0.42),
            off(b2, wb * 0.08),
            off(a2, wa * 0.08),
            ink.shade(0.55),
        );
        self.quad(
            off(a2, wa * 0.08),
            off(b2, wb * 0.08),
            off(b2, wb * 0.58),
            off(a2, wa * 0.58),
            ink,
        );
    }

    /// A flat four-cornered piece of the world (a board, the deck, a lane).
    pub fn plane(&mut self, q: [V3; 4], ink: Ink) {
        let p: Vec<Option<[f32; 3]>> = q.iter().map(|&v| self.cam.project(v)).collect();
        if let [Some(a), Some(b), Some(c), Some(d)] = p[..] {
            self.quad([a[0], a[1]], [b[0], b[1]], [c[0], c[1]], [d[0], d[1]], ink);
        }
    }

    /// A dye laid on the finished plate: a soft round wash, `r` pixels, in the colourist's way (it shows
    /// only in the dye; the picture's tones stay).
    pub fn wash(&mut self, c: [f32; 2], r: f32, d: Dye, k: f32) {
        let n = 14;
        let mid = Ink::dyed(0.0, d, k).c();
        let rim = [mid[0], 0.5, 0.5, 0.0];
        let mut prev = [c[0] + r, c[1]];
        for i in 1..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            // a brush's wash is never round
            let rr = r * (0.85 + 0.15 * (a * 3.0 + c[0] * 0.01).sin());
            let p = [c[0] + rr * a.cos(), c[1] + rr * a.sin()];
            self.dyes.push(Vert { p: c, c: mid });
            self.dyes.push(Vert { p: prev, c: rim });
            self.dyes.push(Vert { p, c: rim });
            prev = p;
        }
    }
}
