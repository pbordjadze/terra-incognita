//! The puppets as Ingeborg Gude's were made for her son's films: forms modelled round and covered, the oxen
//! in fur fabric glued over the form, the calves and the wolves in felt with stitched seams, glass beads
//! for eyes, legs on stiff wires with pinned joints; each one hung on strings from the keyboard above the
//! set and moved live by the hand that played it, so it sways and bobs as no machine would. A part is an
//! ellipsoid or a rod on the puppet's own frame (forward, side, up, metres), projected by the camera
//! (`view.rs`) into the frame's parts (`felt.rs`). The oxen are `ox_puppet.rs`, the wolves `wolf_puppet.rs`.

use crate::felt::{Part, Parts, BEAD, PUFF, ROD, SHADOW, THREAD};
use crate::view::{add, mul, View};

/// The players' wool, seat by seat: madder red, cornflower blue, ochre, green, each knitted with a white
/// rose, and their strings spun of it.
pub const YARN: [[f32; 3]; 4] = [
    [0.84, 0.14, 0.1],
    [0.2, 0.42, 0.96],
    [0.92, 0.66, 0.12],
    [0.18, 0.6, 0.32],
];

/// The keyboard's strings run up to this height over the set (m).
const KEYBOARD: f64 = 8.0;

/// A puppet's own frame on the set: where it stands and which way its forward, side and up point.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub o: [f64; 3],
    pub f: [f64; 3],
    pub s: [f64; 3],
    pub u: [f64; 3],
}

impl Frame {
    /// Standing at `at` (x, z) on the snow, `lift` above it, facing `yaw`, leaning forward `pitch` and
    /// rolled `roll` (rad).
    pub fn stand(at: [f64; 2], lift: f64, yaw: f64, pitch: f64, roll: f64) -> Frame {
        let f0 = [yaw.cos(), 0.0, yaw.sin()];
        let s0 = [-yaw.sin(), 0.0, yaw.cos()];
        let u0 = [0.0, 1.0, 0.0];
        // pitch: forward dips toward the ground
        let (cp, sp) = (pitch.cos(), pitch.sin());
        let f1 = add(mul(f0, cp), mul(u0, -sp));
        let u1 = add(mul(u0, cp), mul(f0, sp));
        let (cr, sr) = (roll.cos(), roll.sin());
        let u2 = add(mul(u1, cr), mul(s0, sr));
        let s2 = add(mul(s0, cr), mul(u1, -sr));
        Frame {
            o: [at[0], lift, at[1]],
            f: f1,
            s: s2,
            u: u2,
        }
    }

    pub fn at(&self, l: [f64; 3]) -> [f64; 3] {
        add(
            self.o,
            add(mul(self.f, l[0]), add(mul(self.s, l[1]), mul(self.u, l[2]))),
        )
    }

    pub fn vec(&self, l: [f64; 3]) -> [f64; 3] {
        add(mul(self.f, l[0]), add(mul(self.s, l[1]), mul(self.u, l[2])))
    }

    /// The frame of a head turned `yaw` and nodded `nod` (rad, down) about `pivot` on this one.
    pub fn head(&self, pivot: [f64; 3], yaw: f64, nod: f64) -> Frame {
        let (cy, sy) = (yaw.cos(), yaw.sin());
        let f1 = add(mul(self.f, cy), mul(self.s, sy));
        let s1 = add(mul(self.s, cy), mul(self.f, -sy));
        let (cn, sn) = (nod.cos(), nod.sin());
        Frame {
            o: self.at(pivot),
            f: add(mul(f1, cn), mul(self.u, -sn)),
            s: s1,
            u: add(mul(self.u, cn), mul(f1, sn)),
        }
    }
}

pub fn rgba(c: [f32; 3], k: f32, a: f32) -> [f32; 4] {
    [c[0] * k, c[1] * k, c[2] * k, a]
}

/// The hand on the keyboard: never still. A slow sway and roll from the strings' swing, a quicker
/// tremble, and a hitch and bob at each step, for a puppet whose seed is `seed`, at `t` (s), walking at
/// `gait` (its legs' cycle) with `stride` (0 still).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hand {
    /// Off its place (m, along forward and side), lifted (m), rolled and pitched (rad).
    pub fwd: f64,
    pub side: f64,
    pub lift: f64,
    pub roll: f64,
    pub pitch: f64,
    /// Where the hand above is, off the puppet (m, on the ground: x, z), so the strings lean.
    pub over: [f64; 2],
}

pub fn hand(t: f64, seed: f64, gait: f64, stride: f64) -> Hand {
    let s = seed * 1.618;
    let sway = (t * 1.25 + s * 7.0).sin() + 0.45 * (t * 2.9 + s * 3.0).sin();
    let surge = (t * 0.95 + s * 5.0).sin();
    let tremble = (t * 7.3 + s * 11.0).sin() * (t * 5.1 + s).sin();
    let tau = std::f64::consts::TAU;
    let step = (tau * gait * 2.0).sin().abs();
    let st = stride.min(1.6);
    // the hand that holds the control is never still: a sway the strings carry down, a bob as it breathes,
    // a rock fore and aft, all a puppeteer's arm's slow drift, and each footfall lifted
    let bob = (t * 1.7 + s * 2.0).sin();
    Hand {
        fwd: 0.05 * surge + 0.07 * st * (tau * gait * 2.0).sin(),
        side: 0.07 * sway,
        lift: 0.035 * (0.5 + 0.5 * bob) + 0.012 * tremble + 0.09 * st * step,
        roll: 0.09 * sway + 0.015 * tremble + 0.045 * st * (tau * gait).sin(),
        pitch: 0.05 * surge + 0.025 * bob - 0.05 * st * (tau * gait * 2.0).cos(),
        over: [0.9 * sway + 0.3 * surge, 0.45 * surge],
    }
}

/// How a puppet's strings hang: the herd's, linen; a player's, spun of their wool. `down` is how far the
/// strings have been lowered to the puppet from above (1: tied on); `held` whether the hand above still
/// holds them (0: let go, fallen slack on the snow).
#[derive(Clone, Copy, Debug)]
pub struct Hang {
    pub yarn: Option<[f32; 3]>,
    pub down: f32,
    pub held: f32,
}

impl Hang {
    pub const HERD: Hang = Hang {
        yarn: None,
        down: 1.0,
        held: 1.0,
    };
}

/// The painter of puppets for one frame.
pub struct Maker<'a> {
    pub view: &'a View,
    pub parts: &'a mut Parts,
    /// The lamp's direction on the snow (where shadows fall) and how long they are a metre of height.
    pub shade: [f64; 2],
}

impl Maker<'_> {
    /// An ellipsoid at `c` on `fr` with half-axes `ax` along its forward, side and up.
    #[allow(clippy::too_many_arguments)] // a part is its frame, place, size, kind, colour, hair and seed
    pub fn blob(
        &mut self,
        fr: &Frame,
        c: [f64; 3],
        ax: [f64; 3],
        kind: f32,
        col: [f32; 4],
        hair: f32,
        seed: f32,
        bias: f64,
    ) {
        self.blob_p(fr, c, ax, kind, col, [hair, seed, 0.0, 0.0], bias);
    }

    /// As `blob`, with the kind's own numbers whole (`Part::p`).
    #[allow(clippy::too_many_arguments)] // the same, with the part's four numbers in one
    pub fn blob_p(
        &mut self,
        fr: &Frame,
        c: [f64; 3],
        ax: [f64; 3],
        kind: f32,
        col: [f32; 4],
        p: [f32; 4],
        bias: f64,
    ) {
        let axes = [
            fr.vec([ax[0], 0.0, 0.0]),
            fr.vec([0.0, ax[1], 0.0]),
            fr.vec([0.0, 0.0, ax[2]]),
        ];
        if let Some(e) = self.view.ellipse(fr.at(c), &axes) {
            self.parts.push(
                e.depth + bias,
                Part {
                    a: [e.c[0] as f32, e.c[1] as f32],
                    b: [0.0, 0.0],
                    r: [e.r[0] as f32, e.r[1] as f32],
                    rk: [e.rot as f32, kind],
                    col,
                    p,
                },
            );
        }
    }

    /// A glass bead (an eye) at `c` on `fr`, `r` across (m).
    pub fn bead(&mut self, fr: &Frame, c: [f64; 3], r: f64, col: [f32; 3]) {
        self.blob(fr, c, [r, r, r], BEAD, rgba(col, 1.0, 1.0), 0.0, 0.0, -0.03);
    }

    /// A rod from `a` to `b` on the set (m), its radius `ra` to `rb` (m); `p` as `Part::p`.
    #[allow(clippy::too_many_arguments)] // a rod is its two ends, two radii, colour, the kind's own and a bias
    pub fn rod(
        &mut self,
        a: [f64; 3],
        b: [f64; 3],
        ra: f64,
        rb: f64,
        col: [f32; 4],
        p: [f32; 4],
        bias: f64,
    ) {
        let (Some((pa, za)), Some((pb, zb))) = (self.view.project(a), self.view.project(b)) else {
            return;
        };
        let z = 0.5 * (za + zb);
        self.parts.push(
            z + bias,
            Part {
                a: [pa[0] as f32, pa[1] as f32],
                b: [pb[0] as f32, pb[1] as f32],
                r: [
                    (ra * self.view.scale(za)) as f32,
                    (rb * self.view.scale(zb)) as f32,
                ],
                rk: [0.0, ROD],
                col,
                p,
            },
        );
    }

    /// A soft shadow on the snow under something `len` long and `wide` across, `high` tall, at `at`.
    pub fn shadow(&mut self, at: [f64; 2], yaw: f64, len: f64, wide: f64, high: f64, dark: f32) {
        let c = [
            at[0] + self.shade[0] * high * 0.35,
            0.0,
            at[1] + self.shade[1] * high * 0.35,
        ];
        let axes = [
            [len * yaw.cos(), 0.0, len * yaw.sin()],
            [-wide * yaw.sin(), 0.0, wide * yaw.cos()],
            [
                self.shade[0] * high * 0.3,
                0.001,
                self.shade[1] * high * 0.3,
            ],
        ];
        if let Some(e) = self.view.ellipse(c, &axes) {
            self.parts.under(Part {
                a: [e.c[0] as f32, e.c[1] as f32],
                b: [0.0, 0.0],
                r: [e.r[0] as f32, e.r[1] as f32],
                rk: [e.rot as f32, SHADOW],
                col: [0.05, 0.07, 0.16, dark],
                p: [0.0; 4],
            });
        }
    }

    /// One straight length of string, `w` points wide, drawn just in front of `depth`.
    fn strand(&mut self, a: [f64; 3], b: [f64; 3], w: f64, col: [f32; 4], wool: bool, depth: f64) {
        let (Some((pa, _)), Some((pb, _))) = (self.view.project(a), self.view.project(b)) else {
            return;
        };
        let w = w * self.view.ppp;
        self.parts.push(
            depth,
            Part {
                a: [pa[0] as f32, pa[1] as f32],
                b: [pb[0] as f32, pb[1] as f32],
                r: [w as f32, w as f32],
                rk: [0.0, THREAD],
                col,
                p: [if wool { 1.0 } else { 0.0 }, (a[0] * 3.1) as f32, 0.0, 0.0],
            },
        );
    }

    /// The puppet's strings from the points `points` on `fr` up to the keyboard over the set, leaning to
    /// where the hand is (`over`), as `hang` says.
    pub fn strings(&mut self, fr: &Frame, points: &[[f64; 3]], hang: &Hang, over: [f64; 2]) {
        let (wool, col, w) = match hang.yarn {
            Some(y) => (true, [y[0], y[1], y[2], 0.95], 1.15),
            None => (false, [0.95, 0.92, 0.84, 0.6], 0.6),
        };
        let down = hang.down.clamp(0.0, 1.0) as f64;
        let held = hang.held.clamp(0.0, 1.0) as f64;
        if down <= 0.0 {
            return;
        }
        let alpha = col[3] * (held / 0.25).min(1.0) as f32;
        let col = [col[0], col[1], col[2], alpha];
        for p in points {
            let a = fr.at(*p);
            let Some((_, za)) = self.view.project(a) else {
                continue;
            };
            // every string of a puppet meets the one control above it, as a marionette's do
            let top = self.toward_keyboard(fr.o, a, over);
            if held >= 1.0 {
                // from above, lowered to the puppet: the end that is tied on comes down last
                let end = [
                    top[0] + (a[0] - top[0]) * down,
                    top[1] + (a[1] - top[1]) * down,
                    top[2] + (a[2] - top[2]) * down,
                ];
                self.strand(end, top, w, col, wool, za - 0.3);
                continue;
            }
            // let go: the top end falls past the puppet and the string lies slack across its back and the snow
            let u = 1.0 - held;
            let lie = [a[0] + 0.6 * fr.s[0] + 0.3, 0.02, a[2] + 0.6 * fr.s[2] - 0.4];
            let fall = [
                top[0] + (lie[0] - top[0]) * u,
                top[1] + (lie[1] - top[1]) * u * u,
                top[2] + (lie[2] - top[2]) * u,
            ];
            let mid = [
                0.5 * (a[0] + fall[0]) + 0.2 * u,
                (0.5 * (a[1] + fall[1]) - 0.8 * u * (1.0 - u)).max(0.02),
                0.5 * (a[2] + fall[2]),
            ];
            self.strand(a, mid, w, col, wool, za - 0.3);
            self.strand(mid, fall, w, col, wool, za - 0.3);
        }
    }

    /// The string's top: from `a` up to the control over the puppet standing at `o` (leaning by `over`),
    /// but never past the lens.
    fn toward_keyboard(&self, o: [f64; 3], a: [f64; 3], over: [f64; 2]) -> [f64; 3] {
        let full = [o[0] + over[0], KEYBOARD, o[2] + over[1]];
        let mut k = 1.0;
        for _ in 0..6 {
            let p = [
                a[0] + (full[0] - a[0]) * k,
                a[1] + (full[1] - a[1]) * k,
                a[2] + (full[2] - a[2]) * k,
            ];
            match self.view.project(p) {
                Some((s, z)) if z > 0.6 && s[1] > -self.view.h => return p,
                _ => k *= 0.7,
            }
        }
        [a[0], a[1] + 1.0, a[2]]
    }

    /// A puff of cotton wool (breath, kicked snow) at `c` (x, height, z on the set, m), `r` across, tinted
    /// `tint`.
    #[allow(clippy::too_many_arguments)] // a puff is its place, size, alpha, seed, depth and tint
    pub fn puff_tinted(
        &mut self,
        c: [f64; 3],
        r: f64,
        alpha: f32,
        seed: f32,
        bias: f64,
        tint: [f32; 3],
    ) {
        if alpha <= 0.003 || r <= 0.0 {
            return;
        }
        // a frame's own order is forward, side, up: on the set's frame that is x, z, height
        let fr = Frame::stand([0.0, 0.0], 0.0, 0.0, 0.0, 0.0);
        self.blob(
            &fr,
            [c[0], c[2], c[1]],
            [r, r, r * 0.85],
            PUFF,
            [tint[0], tint[1], tint[2], alpha],
            0.0,
            seed,
            bias,
        );
    }

    /// A puff of white cotton wool.
    pub fn puff(&mut self, c: [f64; 3], r: f64, alpha: f32, seed: f32, bias: f64) {
        self.puff_tinted(c, r, alpha, seed, bias, [0.96, 0.96, 0.98]);
    }
}
