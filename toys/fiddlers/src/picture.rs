//! What stands in front of the camera at one moment: the mud's pellets, burrows and footprints, the crabs
//! and their shadows under a low sun, and each seat's tally of visits pressed into the mud at its edge, as a
//! list of soft shapes in pixels (`toy_kit::paint::Shape`). The camera photographs one of these through each
//! of its three filters, each taken at its own moment (`separation.rs`).

use crate::beach::{Beach, Female, Male};
use crate::game::Seats;
use toy_kit::paint::{pm, Shape};

/// One moment of the scene.
#[derive(Default)]
pub struct Picture {
    pub over: Vec<Shape>,
    pub add: Vec<Shape>,
    /// The water's level over the mud (0 out .. 1 covered), and the scene's clock.
    pub tide: f32,
    pub time: f32,
    /// A carapace width (points) and the mud's seed, for the mud's own drawing.
    pub unit: f32,
    pub seed: f32,
}

/// Where a seat's score is pressed into the mud, and how much of the seat is shown it.
pub struct Tally<'a> {
    pub seats: &'a Seats,
    pub scores: &'a [u32],
    /// 0 hidden .. 1 shown.
    pub shown: f32,
    pub winner: Option<usize>,
}

/// A crab's frame on the screen: its middle and its right and forward axes, pixels a carapace width.
#[derive(Clone, Copy)]
struct Frame {
    o: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Frame {
    fn at(&self, l: [f32; 2]) -> [f32; 2] {
        [
            self.o[0] + self.x[0] * l[0] + self.y[0] * l[1],
            self.o[1] + self.x[1] * l[0] + self.y[1] * l[1],
        ]
    }
    fn len(&self) -> f32 {
        self.x[0].hypot(self.x[1])
    }
    fn shifted(&self, d: [f32; 2]) -> Frame {
        Frame {
            o: [self.o[0] + d[0], self.o[1] + d[1]],
            ..*self
        }
    }
}

/// The low sun's shadows fall this way (screen, normalised).
const SUN: [f32; 2] = [0.82, 0.57];

const MUD_DARK: [f32; 3] = [0.17, 0.145, 0.12];
const CARAPACE: [f32; 3] = [0.34, 0.27, 0.2];
const MOTTLE: [f32; 3] = [0.58, 0.52, 0.42];
const LEG: [f32; 3] = [0.29, 0.22, 0.16];
const YELLOW: [f32; 3] = [0.98, 0.8, 0.15];
const GREY: [f32; 3] = [0.56, 0.55, 0.52];
const TIP: [f32; 3] = [0.96, 0.93, 0.84];

fn rgba(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a.clamp(0.0, 1.0)]
}

fn hash(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43_758.547).fract().abs()
}

impl Picture {
    fn disc(&mut self, c: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        self.line(c, c, r, soft, color);
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        if color[3] <= 0.002 {
            return;
        }
        self.over.push(Shape {
            a,
            b,
            r,
            ring: 0.0,
            soft,
            _pad: 0.0,
            color: pm(color),
        });
    }
    fn ring(&mut self, c: [f32; 2], r: f32, width: f32, soft: f32, color: [f32; 4]) {
        if color[3] <= 0.002 {
            return;
        }
        self.over.push(Shape {
            a: c,
            b: c,
            r,
            ring: width.max(0.01),
            soft,
            _pad: 0.0,
            color: pm(color),
        });
    }
    fn glow(&mut self, c: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        self.add.push(Shape {
            a: c,
            b: c,
            r,
            ring: 0.0,
            soft,
            _pad: 0.0,
            color: pm(color),
        });
    }

    /// The scene as it is now, at `ppp` pixels a point.
    pub fn take(&mut self, beach: &Beach, tally: &Tally, ppp: f32, tide: f32) {
        self.over.clear();
        self.add.clear();
        self.tide = tide;
        self.time = beach.t;
        self.unit = beach.u;
        self.seed = 0.37;
        let u = beach.u * ppp;
        let px = |p: [f32; 2]| [p[0] * ppp, p[1] * ppp];
        let dry = (1.0 - tide * 1.6).clamp(0.0, 1.0);
        // the feeding pellets, each with its little shadow
        for &(p, r) in &beach.pellets {
            let c = px(p);
            let r = r * ppp;
            self.disc(
                [c[0] + SUN[0] * r * 0.7, c[1] + SUN[1] * r * 0.7],
                r,
                r * 0.5,
                rgba(MUD_DARK, 0.3 * dry),
            );
            self.disc(c, r, r * 0.4, rgba([0.5, 0.46, 0.39], 0.85 * dry));
            self.disc(
                [c[0] - SUN[0] * r * 0.3, c[1] - SUN[1] * r * 0.3],
                r * 0.45,
                r * 0.4,
                rgba([0.62, 0.58, 0.5], 0.5 * dry),
            );
        }
        // footprints, fading as they dry and drowned by the tide
        for pr in &beach.prints {
            let age = beach.t - pr.t;
            let a = (1.0 - age / 45.0).clamp(0.0, 1.0) * 0.5 * dry;
            let c = px(pr.at);
            let d = [pr.turn.cos() * 0.05 * u, pr.turn.sin() * 0.05 * u];
            self.line(
                [c[0] - d[0], c[1] - d[1]],
                [c[0] + d[0], c[1] + d[1]],
                0.035 * u,
                0.02 * u,
                rgba(MUD_DARK, a),
            );
        }
        // mangrove roots, each with its long shadow
        for &(p, r) in &beach.roots {
            let c = px(p);
            let r = r * ppp;
            let tip = [c[0] + SUN[0] * r * 9.0, c[1] + SUN[1] * r * 9.0];
            self.line(c, tip, r * 0.4, r * 0.5, rgba(MUD_DARK, 0.2 * dry));
            self.disc(c, r * 0.7, r * 0.4, rgba([0.3, 0.26, 0.21], 0.8));
            self.disc(c, r * 0.35, r * 0.25, rgba([0.4, 0.35, 0.29], 1.0));
        }
        for m in &beach.males {
            let b = px(m.burrow(beach.u));
            // the mouth: a lip of worked mud, then dark going down
            self.ring(
                b,
                0.3 * u,
                0.14 * u,
                0.07 * u,
                rgba([0.46, 0.41, 0.34], 0.5 * dry),
            );
            self.disc(b, 0.24 * u, 0.08 * u, rgba([0.16, 0.13, 0.1], 0.9));
            self.disc(
                [b[0] - SUN[0] * 0.05 * u, b[1] - SUN[1] * 0.05 * u],
                0.16 * u,
                0.06 * u,
                rgba([0.05, 0.04, 0.035], 0.95),
            );
            self.disc(b, 0.28 * u, 0.05 * u, rgba([0.36, 0.31, 0.26], m.plug));
        }
        self.tally(tally, u, ppp);
        let yellow = if beach.on[2] { YELLOW } else { GREY };
        for (i, f) in beach.females.iter().enumerate() {
            if f.down < 0.98 {
                self.female(f, u, ppp, 7.3 + i as f32 * 3.7);
            }
        }
        for m in &beach.males {
            if m.down < 0.98 {
                self.male(m, beach.u, ppp, yellow);
            }
        }
    }

    fn tally(&mut self, t: &Tally, u: f32, ppp: f32) {
        if t.shown <= 0.01 {
            return;
        }
        let inset = 0.95 * u / ppp;
        for (s, &score) in t.scores.iter().enumerate().take(t.seats.len()) {
            let seat = t.seats.seats[s];
            let width = match seat.edge {
                crate::game::Edge::Bottom | crate::game::Edge::Top => seat.rect[2],
                _ => seat.rect[3],
            } / (t.seats.len() as f32 * 0.5).max(1.0);
            for q in crate::game::tally(score, 14, width * 0.8, inset) {
                let c = t.seats.to_screen(s, q);
                let c = [c[0] * ppp, c[1] * ppp];
                // a female's eight feet pressed into the mud, on a patch she smoothed as she went in
                self.disc(c, 0.4 * u, 0.12 * u, rgba([0.8, 0.74, 0.62], 0.4 * t.shown));
                for k in 0..8 {
                    let a = (k as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
                    let (sx, sy) = (a.cos() * 0.3 * u, a.sin() * 0.24 * u);
                    self.disc(
                        [c[0] + sx, c[1] + sy],
                        0.058 * u,
                        0.03 * u,
                        rgba(MUD_DARK, 0.75 * t.shown),
                    );
                }
                self.disc(
                    c,
                    0.13 * u,
                    0.06 * u,
                    rgba([0.24, 0.2, 0.16], 0.5 * t.shown),
                );
                if t.winner == Some(s) {
                    self.glow(c, 0.25 * u, 0.3 * u, [0.9, 0.85, 0.6, 0.18 * t.shown]);
                }
            }
        }
    }

    fn body_frame(pos: [f32; 2], face: f32, u: f32, ppp: f32, scale: f32) -> Frame {
        let (fx, fy) = (face.cos() * u * ppp * scale, face.sin() * u * ppp * scale);
        Frame {
            o: [pos[0] * ppp, pos[1] * ppp],
            x: [-fy, fx],
            y: [fx, fy],
        }
    }

    /// The legs, one side (`s` +1 right, -1 left), walking at `gait` (0..1) as much as `moving`.
    fn legs(&mut self, f: &Frame, s: f32, gait: f32, moving: f32, alpha: f32) {
        let w = f.len();
        // splayed from the body's side, the front pair reaching forward, the back pair back
        const ANGLES: [f32; 4] = [0.5, 0.15, -0.2, -0.55];
        for (i, &ang) in ANGLES.iter().enumerate() {
            let phase = gait + i as f32 * 0.25 + if s > 0.0 { 0.5 } else { 0.0 };
            let swing = (std::f32::consts::TAU * phase).sin() * 0.12 * moving;
            let a = ang + swing;
            let (c, si) = (a.cos(), a.sin());
            let rootl = [s * 0.36, 0.1 - i as f32 * 0.1];
            let kneel = [rootl[0] + s * c * 0.3, rootl[1] + si * 0.3];
            // the lower leg bends down to the mud, back from the knee
            let b2 = a - 0.5;
            let tipl = [kneel[0] + s * b2.cos() * 0.26, kneel[1] + b2.sin() * 0.26];
            let (root, knee, tip) = (f.at(rootl), f.at(kneel), f.at(tipl));
            self.line(root, knee, 0.085 * w, 0.025 * w, rgba(LEG, alpha));
            self.line(
                knee,
                tip,
                0.055 * w,
                0.025 * w,
                rgba([0.33, 0.26, 0.19], alpha),
            );
            self.disc(tip, 0.022 * w, 0.015 * w, rgba([0.2, 0.15, 0.11], alpha));
        }
    }

    fn carapace(&mut self, f: &Frame, seed: f32, a: f32, colour: [f32; 3]) {
        let w = f.len();
        self.line(
            f.at([-0.24, 0.06]),
            f.at([0.24, 0.06]),
            0.27 * w,
            0.03 * w,
            rgba(colour, a),
        );
        self.line(
            f.at([-0.14, -0.16]),
            f.at([0.14, -0.16]),
            0.22 * w,
            0.03 * w,
            rgba(colour, a),
        );
        for k in 0..7 {
            let kx = (hash(seed + k as f32) - 0.5) * 0.7;
            let ky = (hash(seed * 1.7 + k as f32) - 0.5) * 0.5 - 0.02;
            let r = (0.03 + 0.04 * hash(seed * 3.1 + k as f32)) * w;
            self.disc(f.at([kx, ky]), r, r * 0.6, rgba(MOTTLE, a * 0.45));
        }
        // the groove across the back
        self.line(
            f.at([-0.16, -0.02]),
            f.at([0.16, -0.02]),
            0.012 * w,
            0.015 * w,
            rgba(MUD_DARK, a * 0.5),
        );
    }

    fn eyes(&mut self, f: &Frame, a: f32, lift: f32) {
        let w = f.len();
        for s in [-1.0f32, 1.0] {
            let base = f.at([s * 0.2, 0.26]);
            let top = f.at([s * (0.34 + 0.03 * lift), 0.56 + 0.05 * lift]);
            self.line(base, top, 0.028 * w, 0.015 * w, rgba([0.5, 0.43, 0.32], a));
            self.disc(top, 0.058 * w, 0.02 * w, rgba([0.1, 0.085, 0.07], a));
            self.disc(
                [top[0] - 0.015 * w, top[1] - 0.015 * w],
                0.018 * w,
                0.01 * w,
                rgba([0.8, 0.8, 0.75], a * 0.7),
            );
        }
    }

    fn female(&mut self, fe: &Female, u: f32, ppp: f32, seed: f32) {
        let a = (1.0 - fe.down).powf(0.7);
        let scale = 0.86 * (1.0 - 0.35 * fe.down);
        let f = Self::body_frame(fe.pos, fe.heading, u / ppp, ppp, scale);
        let w = f.len();
        let sh = f.shifted([SUN[0] * 0.2 * w, SUN[1] * 0.2 * w]);
        self.disc(sh.o, 0.42 * w, 0.18 * w, [0.0, 0.0, 0.0, 0.3 * a]);
        for s in [-1.0, 1.0] {
            self.legs(
                &sh.shifted([SUN[0] * 0.06 * w, SUN[1] * 0.06 * w]),
                s,
                fe.gait,
                fe.moving,
                0.18 * a,
            );
            self.legs(&f, s, fe.gait, fe.moving, a);
            // both claws small
            self.line(
                f.at([s * 0.26, 0.3]),
                f.at([s * 0.34, 0.5]),
                0.06 * w,
                0.02 * w,
                rgba([0.7, 0.62, 0.5], a),
            );
        }
        self.carapace(&f, seed, a, [0.38, 0.29, 0.21]);
        self.eyes(&f, a, 0.0);
    }

    fn male(&mut self, m: &Male, u_pt: f32, ppp: f32, yellow: [f32; 3]) {
        let a = (1.0 - m.down).powf(0.7);
        let scale = 1.0 - 0.35 * m.down;
        let f = Self::body_frame(m.at(u_pt), m.face, u_pt, ppp, scale);
        let w = f.len();
        if m.poke > 0.0 {
            // his player's touch: his legs stamp the wet mud, and the ring of it spreads
            let k = 1.0 - m.poke;
            self.ring(
                f.o,
                (0.95 + 0.7 * k) * w,
                0.07 * w,
                0.05 * w,
                rgba([0.86, 0.82, 0.72], 0.45 * m.poke * a),
            );
        }
        let h = m.height();
        let s = if m.right { 1.0 } else { -1.0 };
        // shadows: the body's low, the claw's further off the higher it is
        let sh = f.shifted([SUN[0] * 0.22 * w, SUN[1] * 0.22 * w]);
        self.disc(sh.o, 0.46 * w, 0.18 * w, [0.0, 0.0, 0.0, 0.3 * a]);
        let lift = 0.22 + 1.1 * h;
        let csh = f.shifted([SUN[0] * lift * w, SUN[1] * lift * w]);
        self.claw(
            &csh,
            s,
            h,
            [0.0, 0.0, 0.0],
            0.24 * a * (1.0 - 0.3 * h),
            0.12 * w,
        );
        for side in [-1.0, 1.0] {
            self.legs(
                &sh.shifted([SUN[0] * 0.06 * w, SUN[1] * 0.06 * w]),
                side,
                0.0,
                0.0,
                0.16 * a,
            );
            self.legs(&f, side, 0.0, 0.0, a);
        }
        // the small claw, on the other side
        self.line(
            f.at([-s * 0.22, 0.3]),
            f.at([-s * 0.3, 0.5]),
            0.055 * w,
            0.02 * w,
            rgba([0.72, 0.64, 0.52], a),
        );
        self.carapace(&f, m.seed, a, CARAPACE);
        self.eyes(&f, a, h);
        self.claw(&f, s, h, yellow, a, 0.0);
    }

    /// The big claw at height `h` (0 folded across the front, 1 raised out to the side), drawn in `c`; a
    /// shadow when `blur` > 0.
    fn claw(&mut self, f: &Frame, s: f32, h: f32, c: [f32; 3], a: f32, blur: f32) {
        let w = f.len();
        let lerp = |p: [f32; 2], q: [f32; 2]| [p[0] + (q[0] - p[0]) * h, p[1] + (q[1] - p[1]) * h];
        // nearer the camera as it goes up: a little larger
        let k = 1.0 + 0.16 * h;
        let sc = |p: [f32; 2]| {
            let o = [s * 0.4, 0.24];
            [o[0] + (p[0] - o[0]) * k, o[1] + (p[1] - o[1]) * k]
        };
        let shoulder = [s * 0.4, 0.24];
        let wrist = sc(lerp([s * 0.3, 0.5], [s * 1.0, 0.5]));
        let palm = sc(lerp([-s * 0.1, 0.62], [s * 1.28, 0.7]));
        let thumb = sc(lerp([-s * 0.62, 0.66], [s * 1.52, 0.86]));
        let finger = sc(lerp([-s * 0.55, 0.78], [s * 1.3, 1.02]));
        let soft = 0.02 * w + blur;
        let col = |b: f32| rgba([c[0] * b, c[1] * b, c[2] * b], a);
        self.line(f.at(shoulder), f.at(wrist), 0.1 * w, soft, col(0.82));
        self.line(f.at(wrist), f.at(palm), 0.21 * w, soft, col(1.0));
        self.line(f.at(palm), f.at(thumb), 0.085 * w, soft, col(0.96));
        self.line(f.at(palm), f.at(finger), 0.07 * w, soft, col(0.92));
        if blur == 0.0 {
            // the light on its upper edge, and the pale tips
            let hi = f.at([
                (wrist[0] + palm[0]) * 0.5,
                (wrist[1] + palm[1]) * 0.5 + 0.06,
            ]);
            self.disc(hi, 0.09 * w, 0.06 * w, rgba([1.0, 0.96, 0.75], a * 0.55));
            self.disc(f.at(thumb), 0.055 * w, 0.02 * w, rgba(TIP, a));
            self.disc(f.at(finger), 0.045 * w, 0.02 * w, rgba(TIP, a));
        }
    }
}
