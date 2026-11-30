//! The lake as the camera sees it: the view from a hummock off Listvyanka out over the black ice toward
//! the Khamar-Daban on the far shore, and the things on and in the ice that stay put: the methane bubbles
//! frozen in stacks, old cracks seen down through the clear ice, the far mountains, and Marey's two
//! instruments set up in front of the camera (the metre rule lying on the ice and the chronometric dial on
//! its post). Everything here is drawn as light on the plate (`shot`), once for every exposure.

use crate::shot::Shot;

/// The camera's eye above the ice (m): up on a frame, as Marey raised his camera over the track to look
/// down on what moved.
pub const EYE: f32 = 6.0;
/// Where the horizon sits, from the top of the screen.
const HORIZON: f32 = 0.17;
/// The ice's thickness (m) in March.
pub const ICE_M: f32 = 1.0;
/// How deep a thing in the ice seems to lie, for its true depth (clear ice's refraction, about 1/1.31).
const SEEM: f32 = 0.76;

/// A small hash to 0..1.
pub fn h(x: u32) -> f32 {
    let mut v = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFF_FFFF) as f32 / 16_777_216.0
}

/// A seeded stream of numbers in 0..1.
pub struct Rng(pub u32);

impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// The camera: a pinhole at `EYE` over the origin, looking along +z (out over the lake), tilted down.
#[derive(Clone, Copy)]
pub struct View {
    pub f: f32,
    pub cx: f32,
    pub cy: f32,
    cos: f32,
    sin: f32,
    pub ppp: f32,
    pub w: f32,
    pub hgt: f32,
}

impl View {
    pub fn new(w: u32, h: u32, ppp: f64) -> View {
        let (w, hh) = (w as f32, h as f32);
        // a long lens: some 37 degrees across a phone; on a wide screen, enough height to hold the lake
        let f = (0.5 * w / 0.34).min(0.5 * hh / 0.55);
        let pitch = ((0.5 - HORIZON) * hh / f).atan();
        View {
            f,
            cx: 0.5 * w,
            cy: 0.5 * hh,
            cos: pitch.cos(),
            sin: pitch.sin(),
            ppp: ppp as f32,
            w,
            hgt: hh,
        }
    }

    /// A point (x right, y up, z out, m) on the screen (px), and its distance along the view.
    pub fn project(&self, p: [f32; 3]) -> Option<([f32; 2], f32)> {
        let y = p[1] - EYE;
        let yc = y * self.cos + p[2] * self.sin;
        let zc = -y * self.sin + p[2] * self.cos;
        if zc < 0.4 {
            return None;
        }
        Some((
            [self.cx + self.f * p[0] / zc, self.cy - self.f * yc / zc],
            zc,
        ))
    }

    /// A point in the ice, `depth` m under its top, where it seems to be.
    pub fn project_in(&self, x: f32, z: f32, depth: f32) -> Option<([f32; 2], f32)> {
        self.project([x, -depth * SEEM, z])
    }

    /// The point on the ice (x, z) under a screen point (px), if it is below the horizon.
    pub fn ground(&self, px: [f32; 2]) -> Option<[f32; 2]> {
        let dx = (px[0] - self.cx) / self.f;
        let dy = (self.cy - px[1]) / self.f;
        let y = dy * self.cos - self.sin;
        let z = dy * self.sin + self.cos;
        if y > -0.004 {
            return None;
        }
        let t = EYE / -y;
        Some([dx * t, z * t])
    }

    /// The horizon's height on the screen (px from the top).
    pub fn horizon(&self) -> f32 {
        self.cy - self.f * self.sin / self.cos
    }

    /// The size on the screen (px) of `m` metres at distance `z`.
    pub fn px(&self, m: f32, z: f32) -> f32 {
        self.f * m / z.max(0.4)
    }
}

/// A stack of methane bubbles frozen in the ice: flat discs one under another, each caught by the
/// growing ice as the next rose under it.
pub struct Stack {
    pub x: f32,
    pub z: f32,
    /// each disc: its radius (m), its depth under the ice's top (m), and how far it drifted off the
    /// column (x, z, m): the gas came up a little aside each time
    pub discs: Vec<(f32, f32, f32, f32)>,
}

/// An old crack, frozen over: its line across the ice (x, z points) and how white its face is.
pub struct OldCrack {
    pub pts: Vec<[f32; 2]>,
    pub white: f32,
}

pub struct Lake {
    pub stacks: Vec<Stack>,
    pub cracks: Vec<OldCrack>,
    /// the far shore's skyline: (bearing, height above the horizon), radians
    pub hills: Vec<[f32; 2]>,
}

/// Where Marey's instruments stand: the metre rule lies on the ice across the view, and the dial on its post.
pub const RULE_AT: [f32; 2] = [1.6, 4.4];
pub const DIAL_AT: [f32; 3] = [-2.3, 1.05, 6.6];
pub const DIAL_R: f32 = 0.24;
/// The dial's needle turns once in a second and a half, and its face is cut into eighteen.
pub const DIAL_TURN_S: f64 = 1.5;

impl Lake {
    pub fn new(seed: u32) -> Lake {
        let mut r = Rng(seed | 1);
        let mut stacks = Vec::new();
        // the bubbles come up in fields over the seeps: a few clusters, each of many stacks
        for _ in 0..10 {
            let cz = r.range(3.5, 30.0);
            let cx = r.range(-0.4, 0.4) * (cz + 5.0);
            let n = (4.0 + 10.0 * r.f()) as usize;
            for _ in 0..n {
                let z = (cz + r.range(-1.0, 1.0) * (1.0 + 0.1 * cz)).max(3.0);
                let x = cx + r.range(-1.0, 1.0) * (0.8 + 0.06 * cz);
                let big = r.range(0.05, 0.26);
                let k = (4.0 + 9.0 * r.f()) as usize;
                let drift = [r.range(-0.03, 0.03), r.range(-0.03, 0.03)];
                let mut d = r.range(0.06, 0.2);
                let discs = (0..k)
                    .map(|j| {
                        let disc = (
                            big * r.range(0.45, 1.1),
                            d,
                            drift[0] * j as f32,
                            drift[1] * j as f32,
                        );
                        d += r.range(0.04, 0.11);
                        disc
                    })
                    .filter(|&(_, d, _, _)| d < ICE_M - 0.05)
                    .collect();
                stacks.push(Stack { x, z, discs });
            }
        }
        let mut cracks = Vec::new();
        for i in 0..5 {
            let z0 = r.range(8.0, 200.0);
            let a = r.range(-0.5, 0.5) + if i % 2 == 0 { 0.0 } else { 1.2 };
            let (dx, dz) = (a.cos(), a.sin());
            let mut p = [r.range(-0.3, 0.3) * z0 - dx * 400.0, z0 - dz * 400.0];
            let mut pts = Vec::new();
            for _ in 0..160 {
                pts.push(p);
                let wob = r.range(-0.25, 0.25);
                p = [p[0] + 5.0 * (dx - dz * wob), p[1] + 5.0 * (dz + dx * wob)];
            }
            cracks.push(OldCrack {
                pts,
                white: r.range(0.012, 0.03),
            });
        }
        let mut hills = Vec::new();
        let mut hgt = 0.006;
        for i in 0..=240 {
            let b = -0.75 + 1.5 * i as f32 / 240.0;
            hgt = (hgt + r.range(-1.0, 1.0) * 0.0009).clamp(0.002, 0.024);
            let ridge =
                0.004 * ((b * 9.0).sin() * 0.5 + 0.5) + 0.006 * ((b * 3.1 + 1.0).sin() * 0.5 + 0.5);
            hills.push([b, hgt + ridge]);
        }
        Lake {
            stacks,
            cracks,
            hills,
        }
    }

    /// What stands still on every exposure: the bubbles, the old cracks, the far shore, the instruments.
    pub fn expose(&self, s: &mut Shot, v: &View, t: f64) {
        self.hills(s, v);
        for c in &self.cracks {
            old_crack(s, v, c);
        }
        for (i, st) in self.stacks.iter().enumerate() {
            stack(s, v, st, i as u32);
        }
        rule(s, v);
        dial(s, v, t);
    }

    /// The Khamar-Daban across the lake, its snow the faintest light on the plate: it comes up only as a
    /// take goes on.
    fn hills(&self, s: &mut Shot, v: &View) {
        let hz = v.horizon();
        let at = |p: [f32; 2]| [v.cx + v.f * p[0].tan(), hz - v.f * p[1]];
        for w in self.hills.windows(2) {
            let (a, b) = (at(w[0]), at(w[1]));
            s.line(a, b, 0.7 * v.ppp, 0.8 * v.ppp, 0.035);
            // the snowfields under the crest, in a few runs down the slope
            let sn = h((w[0][0] * 1000.0) as i32 as u32);
            if sn > 0.8 && w[0][1] > 0.012 {
                let d = (w[0][1] * v.f * 0.45).max(1.0);
                let lean = if sn > 0.9 { 0.8 } else { -0.8 };
                s.line(
                    a,
                    [a[0] + lean * d, a[1] + d],
                    0.5 * v.ppp,
                    1.2 * v.ppp,
                    0.008,
                );
            }
        }
        // the shore's ice edge, a long low glint at the foot of the hills
        s.line([0.0, hz], [v.w, hz], 0.5 * v.ppp, 1.2 * v.ppp, 0.01);
    }
}

/// An old crack: its top line, and its face going down through the clear ice, catching the light.
fn old_crack(s: &mut Shot, v: &View, c: &OldCrack) {
    for w in c.pts.windows(2) {
        let (Some((a, za)), Some((b, _))) = (
            v.project_in(w[0][0], w[0][1], 0.0),
            v.project_in(w[1][0], w[1][1], 0.0),
        ) else {
            continue;
        };
        if !s.on_screen(a, v, 40.0) && !s.on_screen(b, v, 40.0) {
            continue;
        }
        let near = (12.0 / za).clamp(0.25, 1.6);
        s.line(a, b, 0.5 * v.ppp * near, 0.7 * v.ppp, c.white * 1.4);
        // the face going down through the clear ice: two faint lines, half way and at the foot
        {
            let (dd, k) = (0.9, 0.3);
            if let (Some((a2, _)), Some((b2, _))) = (
                v.project_in(w[0][0], w[0][1], dd),
                v.project_in(w[1][0], w[1][1], dd),
            ) {
                s.line(a2, b2, 0.4 * v.ppp * near, 1.0 * v.ppp, c.white * k);
            }
        }
    }
}

/// A stack of bubbles: each disc a flat ellipse seen down through the ice, its rim brightest.
fn stack(s: &mut Shot, v: &View, st: &Stack, i: u32) {
    for (k, &(r, d, ox, oz)) in st.discs.iter().enumerate() {
        let Some((c, z)) = v.project_in(st.x + ox, st.z + oz, d) else {
            continue;
        };
        if !s.on_screen(c, v, 30.0) {
            continue;
        }
        let rx = v.px(r, z);
        // seen from above at a slant: flat in the view's tilt
        let ry = (rx * (EYE / z.max(EYE)).max(0.08)).max(0.4 * v.ppp);
        let lum = (0.016 + 0.018 * h(i * 31 + k as u32)) * (1.0 - 0.6 * d);
        // the far ones are lost in the ice's sheen
        let lum = lum * (1.0 - (z / 60.0)).clamp(0.0, 1.0);
        s.ellipse(c, rx, ry, lum, v.ppp * (0.6 + 2.5 * d));
    }
}

/// The metre rule lying on the ice: two metres in tenths, white and black in turn.
fn rule(s: &mut Shot, v: &View) {
    let [x0, z0] = RULE_AT;
    // lying on the ice, pointing away from the camera: two metres in tenths
    for k in (0..20).step_by(2) {
        let a = v.project([x0, 0.02, z0 + 0.1 * k as f32]);
        let b = v.project([x0, 0.02, z0 + 0.1 * (k + 1) as f32]);
        if let (Some((a, z)), Some((b, _))) = (a, b) {
            s.line(a, b, v.px(0.022, z), 0.6 * v.ppp, 0.022);
        }
    }
    for side in [-0.03f32, 0.03] {
        let a = v.project([x0 + side, 0.02, z0]);
        let b = v.project([x0 + side, 0.02, z0 + 2.0]);
        if let (Some((a, _)), Some((b, _))) = (a, b) {
            s.line(a, b, 0.35 * v.ppp, 0.5 * v.ppp, 0.015);
        }
    }
}

/// Marey's chronometric dial: black velvet cut into eighteen by white lines, its bright needle turning
/// once in a second and a half, so every exposure catches it at a new angle.
fn dial(s: &mut Shot, v: &View, t: f64) {
    let Some((c, z)) = v.project(DIAL_AT) else {
        return;
    };
    let r = v.px(DIAL_R, z);
    // its stand: three legs to the ice, painted black but catching a little sun
    for k in 0..3 {
        let a = k as f32 * 2.1 + 0.4;
        let foot = [
            DIAL_AT[0] + 0.35 * a.cos(),
            0.0,
            DIAL_AT[2] + 0.35 * a.sin(),
        ];
        if let Some((f, _)) = v.project(foot) {
            s.line([c[0], c[1] + r], f, 0.5 * v.ppp, 0.6 * v.ppp, 0.006);
        }
    }
    s.ring(c, r, 0.6 * v.ppp, 0.7 * v.ppp, 0.03);
    for k in 0..18 {
        let a = k as f32 / 18.0 * std::f32::consts::TAU;
        let (sx, sy) = (a.sin(), -a.cos());
        let o = [c[0] + sx * r * 0.86, c[1] + sy * r * 0.86];
        let e = [c[0] + sx * r * 0.98, c[1] + sy * r * 0.98];
        s.line(o, e, 0.45 * v.ppp, 0.5 * v.ppp, 0.03);
    }
    let a = ((t / DIAL_TURN_S).fract() as f32) * std::f32::consts::TAU;
    let tip = [c[0] + a.sin() * r * 0.84, c[1] - a.cos() * r * 0.84];
    s.line(c, tip, 0.75 * v.ppp, 0.6 * v.ppp, 0.2);
    s.disc(c, 1.8 * v.ppp, 0.6 * v.ppp, 0.04);
}
