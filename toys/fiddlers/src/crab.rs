//! The crabs from above, as soft shapes: a carapace broad in front and narrowing behind, with its groove, its
//! mottle and the low sun on it; four pairs of jointed walking legs, each crab's splayed its own way; the eyes
//! on their stalks; the small claw (both, for a female) feeding, scooping mud to the mouth over and over; and
//! a male's big claw from shoulder to fingertips, its arm red-brown, the palm yellow going orange underneath,
//! knobbed, the fingers paling to white tips. A seat's male is painted in its player's colour.

use super::{hash, rgba, Picture, MUD_DARK, SUN};
use crate::beach::{Female, Male};
use std::f32::consts::TAU;

/// A crab's frame on the screen: its middle and its right and forward axes, pixels a carapace width.
#[derive(Clone, Copy)]
pub(super) struct Frame {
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
    fn new(pos: [f32; 2], face: f32, w: f32) -> Frame {
        let (fx, fy) = (face.cos() * w, face.sin() * w);
        Frame {
            o: pos,
            x: [-fy, fx],
            y: [fx, fy],
        }
    }
}

const CARAPACE: [f32; 3] = [0.34, 0.27, 0.2];
const MOTTLE: [f32; 3] = [0.58, 0.52, 0.42];
const LEG: [f32; 3] = [0.3, 0.22, 0.16];
const TIP: [f32; 3] = [0.97, 0.95, 0.88];

/// The big claw's colours from the arm to the fingers: yellow (Detto 2007), or grey with the switch off.
#[derive(Clone, Copy)]
pub(super) struct ClawPaint {
    arm: [f32; 3],
    wrist: [f32; 3],
    palm: [f32; 3],
    under: [f32; 3],
    shine: [f32; 3],
}

impl ClawPaint {
    pub(super) fn yellow() -> ClawPaint {
        ClawPaint {
            arm: [0.62, 0.3, 0.13],
            wrist: [0.86, 0.55, 0.14],
            palm: [0.98, 0.8, 0.16],
            under: [0.86, 0.5, 0.1],
            shine: [1.0, 0.96, 0.7],
        }
    }
    pub(super) fn grey() -> ClawPaint {
        ClawPaint {
            arm: [0.4, 0.38, 0.35],
            wrist: [0.5, 0.49, 0.46],
            palm: [0.6, 0.59, 0.56],
            under: [0.45, 0.44, 0.42],
            shine: [0.8, 0.8, 0.78],
        }
    }
    /// A seat's claw: its own colour, darker at the arm and paler at the palm, so no two seats' are alike.
    pub(super) fn seat(c: [f32; 3]) -> ClawPaint {
        ClawPaint {
            arm: mix(c, [0.1, 0.07, 0.05], 0.55),
            wrist: mix(c, [0.1, 0.07, 0.05], 0.3),
            palm: mix(c, [1.0, 0.97, 0.9], 0.22),
            under: mix(c, [0.1, 0.07, 0.05], 0.18),
            shine: mix(c, [1.0; 3], 0.75),
        }
    }
    fn shadow() -> ClawPaint {
        let k = [0.0; 3];
        ClawPaint {
            arm: k,
            wrist: k,
            palm: k,
            under: k,
            shine: k,
        }
    }
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

impl Picture {
    /// The legs, one side (`s` +1 right, -1 left), walking at `gait` (0..1) as much as `moving`; each crab's
    /// own splay from `seed`.
    /// `take`, for a seat's male: the strip's exposure, each catching every joint a little apart.
    #[allow(clippy::too_many_arguments)] // the frame, side and gait, and the strip's exposure
    fn legs(
        &mut self,
        f: &Frame,
        s: f32,
        gait: f32,
        moving: f32,
        alpha: f32,
        seed: f32,
        take: Option<f32>,
    ) {
        let w = f.len();
        // splayed from the body's side, the front pair reaching forward, the back pair back
        const ANGLES: [f32; 4] = [0.55, 0.18, -0.2, -0.6];
        for (i, &ang) in ANGLES.iter().enumerate() {
            let strip = take.map_or(0.0, |k| (hash(k * 0.37 + i as f32 * 1.7 + s) - 0.5) * 0.16);
            let own = (hash(seed * 2.3 + i as f32 + s) - 0.5) * 0.22 + strip;
            let phase = gait + i as f32 * 0.25 + if s > 0.0 { 0.5 } else { 0.0 };
            let swing = (TAU * phase).sin() * 0.14 * moving;
            let a = ang + swing + own;
            let rootl = [s * 0.3, 0.1 - i as f32 * 0.1];
            let reach = 0.3 + 0.04 * (1.5 - (i as f32 - 1.5).abs());
            let kneel = [rootl[0] + s * a.cos() * reach, rootl[1] + a.sin() * reach];
            // the lower leg bends down to the mud, back from the knee, then the pointed last joint
            let b2 = a - 0.55;
            let anklel = [kneel[0] + s * b2.cos() * 0.2, kneel[1] + b2.sin() * 0.2];
            let b3 = b2 - 0.45;
            let tipl = [anklel[0] + s * b3.cos() * 0.12, anklel[1] + b3.sin() * 0.12];
            let (root, knee, ankle, tip) = (f.at(rootl), f.at(kneel), f.at(anklel), f.at(tipl));
            self.line(root, knee, 0.075 * w, 0.02 * w, rgba(LEG, alpha));
            // the light along the long joint's top
            let mid = [(root[0] + knee[0]) * 0.5, (root[1] + knee[1]) * 0.5];
            self.line(
                mid,
                knee,
                0.03 * w,
                0.02 * w,
                rgba([0.48, 0.38, 0.28], alpha * 0.6),
            );
            self.line(
                knee,
                ankle,
                0.05 * w,
                0.018 * w,
                rgba([0.34, 0.26, 0.19], alpha),
            );
            self.line(
                ankle,
                tip,
                0.03 * w,
                0.012 * w,
                rgba([0.22, 0.16, 0.12], alpha),
            );
        }
    }

    /// The carapace: broad in front, narrowing behind, its H-shaped groove, its mottle and the sun on it.
    /// `rim`: where this strip caught the rim, off the back by a hair for a seat's male (else the back's own).
    fn carapace(&mut self, f: &Frame, rim: &Frame, seed: f32, a: f32, paint: [[f32; 3]; 2]) {
        let [colour, mottle] = paint;
        let w = f.len();
        let dark = mix(colour, MUD_DARK, 0.7);
        // the rim, a shade darker, so the back stands off the mud
        for (y, half, r) in [(0.1, 0.27, 0.25), (-0.06, 0.22, 0.25), (-0.21, 0.12, 0.19)] {
            self.line(
                rim.at([-half, y]),
                rim.at([half, y]),
                r * w + 0.025 * w,
                0.03 * w,
                rgba(dark, a),
            );
        }
        for (y, half, r) in [(0.1, 0.27, 0.25), (-0.06, 0.22, 0.25), (-0.21, 0.12, 0.19)] {
            self.line(
                f.at([-half, y]),
                f.at([half, y]),
                r * w,
                0.03 * w,
                rgba(colour, a),
            );
        }
        for k in 0..9 {
            let kx = (hash(seed + k as f32) - 0.5) * 0.72;
            let ky = (hash(seed * 1.7 + k as f32) - 0.5) * 0.56 - 0.02;
            let r = (0.025 + 0.045 * hash(seed * 3.1 + k as f32)) * w;
            self.disc(f.at([kx, ky]), r, r * 0.7, rgba(mottle, a * 0.5));
        }
        // the fine granules all over it, each catching the light on its sunward side
        for k in 0..16 {
            let kx = (hash(seed * 0.7 + k as f32 * 1.3) - 0.5) * 0.62;
            let ky = (hash(seed * 2.9 + k as f32 * 0.7) - 0.5) * 0.46;
            let p = f.at([kx, ky]);
            let r = 0.014 * w;
            self.disc(
                [p[0] - SUN[0] * r, p[1] - SUN[1] * r],
                r,
                r * 0.8,
                rgba(mix(colour, [1.0; 3], 0.35), a * 0.6),
            );
            self.disc(p, r * 0.8, r * 0.8, rgba(dark, a * 0.35));
        }
        // the H of grooves across the back
        for (p, q) in [
            ([-0.15, -0.02], [0.15, -0.02]),
            ([-0.1, 0.12], [-0.12, -0.16]),
            ([0.1, 0.12], [0.12, -0.16]),
        ] {
            self.line(f.at(p), f.at(q), 0.013 * w, 0.016 * w, rgba(dark, a * 0.55));
        }
        // the low sun on the top of the back
        let c = f.at([0.0, 0.02]);
        self.disc(
            [c[0] - SUN[0] * 0.12 * w, c[1] - SUN[1] * 0.12 * w],
            0.13 * w,
            0.12 * w,
            rgba(mix(colour, [1.0, 0.98, 0.92], 0.45), a * 0.5),
        );
    }

    fn eyes(&mut self, f: &Frame, a: f32, lift: f32) {
        let w = f.len();
        for s in [-1.0f32, 1.0] {
            let base = f.at([s * 0.2, 0.26]);
            let top = f.at([s * (0.33 + 0.03 * lift), 0.52 + 0.05 * lift]);
            self.line(base, top, 0.026 * w, 0.014 * w, rgba([0.5, 0.43, 0.32], a));
            self.disc(top, 0.055 * w, 0.02 * w, rgba([0.1, 0.085, 0.07], a));
            self.disc(
                [top[0] - 0.015 * w, top[1] - 0.015 * w],
                0.018 * w,
                0.01 * w,
                rgba([0.8, 0.8, 0.75], a * 0.7),
            );
        }
    }

    /// A small claw on side `s`, feeding: scooping from the mud to the mouth at `phase` (0..1).
    fn small_claw(&mut self, f: &Frame, s: f32, phase: f32, a: f32, c: [f32; 3]) {
        let w = f.len();
        // down to the mud quickly, back up to the mouth more slowly
        let k = if phase < 0.35 {
            phase / 0.35
        } else {
            1.0 - (phase - 0.35) / 0.65
        };
        let k = k * k * (3.0 - 2.0 * k);
        let shoulder = [s * 0.22, 0.28];
        let mouth = [s * 0.07, 0.38];
        let mud = [s * 0.36, 0.56];
        let tip = [
            mouth[0] + (mud[0] - mouth[0]) * k,
            mouth[1] + (mud[1] - mouth[1]) * k,
        ];
        let elbow = [
            (shoulder[0] + tip[0]) * 0.5 + s * 0.08,
            (shoulder[1] + tip[1]) * 0.5,
        ];
        self.line(
            f.at(shoulder),
            f.at(elbow),
            0.045 * w,
            0.015 * w,
            rgba(c, a),
        );
        self.line(
            f.at(elbow),
            f.at(tip),
            0.05 * w,
            0.015 * w,
            rgba(mix(c, TIP, 0.3), a),
        );
        self.disc(f.at(tip), 0.03 * w, 0.012 * w, rgba(TIP, a * 0.8));
    }

    pub(super) fn female(&mut self, fe: &Female, at: [f32; 2], u: f32, time: f32, seed: f32) {
        let a = (1.0 - fe.down).powf(0.7);
        let w = u * (1.0 - 0.35 * fe.down);
        let f = Frame::new(at, fe.heading, w);
        let sh = f.shifted([SUN[0] * 0.2 * w, SUN[1] * 0.2 * w]);
        self.disc(sh.o, 0.42 * w, 0.18 * w, [0.0, 0.0, 0.0, 0.3 * a]);
        for s in [-1.0, 1.0] {
            self.legs(
                &sh.shifted([SUN[0] * 0.06 * w, SUN[1] * 0.06 * w]),
                s,
                fe.gait,
                fe.moving,
                0.18 * a,
                seed,
                None,
            );
            self.legs(&f, s, fe.gait, fe.moving, a, seed, None);
        }
        self.carapace(&f, &f, seed, a, [[0.4, 0.31, 0.22], MOTTLE]);
        // both claws small, both feeding as she goes, a little apart
        let feed = (time * 2.1 + hash(seed)).fract();
        self.small_claw(&f, -1.0, feed, a, [0.66, 0.56, 0.44]);
        self.small_claw(&f, 1.0, (feed + 0.5).fract(), a, [0.66, 0.56, 0.44]);
        self.eyes(&f, a, 0.0);
    }

    /// A male at `at` (pixels), `w` pixels a carapace width; his paint, if he is a seat's.
    pub(super) fn male(
        &mut self,
        m: &Male,
        at: [f32; 2],
        w: f32,
        time: f32,
        claw: ClawPaint,
        paint: Option<[f32; 3]>,
    ) {
        let a = (1.0 - m.down).powf(0.7);
        let w = w * (1.0 - 0.35 * m.down);
        // never quite still: he shifts on his legs and sways, so each exposure catches him a hair apart and
        // his edges print in the strips' colours, as the Cantrills' still subjects did
        let sway = if paint.is_some() { 0.05 } else { 0.025 };
        let ph = time * 1.7 + m.seed;
        let at = [
            at[0] + (ph * 1.3).sin() * sway * w,
            at[1] + (ph * 0.9 + 1.0).sin() * sway * w,
        ];
        let f = Frame::new(at, m.face + (ph * 0.7).sin() * sway * 0.8, w);
        let claw = paint.map_or(claw, ClawPaint::seat);
        // a seat's male is printed through the separation outline and all: each strip's exposure (a new one
        // every second drawing, as his flecks are) catches his legs and his rim a hair apart, so no clean
        // line is left round him even at the winner's full size
        let take = paint.map(|_| (time * 12.0).floor());
        let jit = take.map_or([0.0; 2], |k| {
            [
                (hash(k * 0.53 + m.seed) - 0.5) * 0.06 * w,
                (hash(k * 0.91 + m.seed * 1.3) - 0.5) * 0.06 * w,
            ]
        });
        let lf = f.shifted(jit);
        let rim = f.shifted([-jit[1], jit[0]]);
        let shuffle = (time * 0.45 + hash(m.seed)).fract();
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
            ClawPaint::shadow(),
            0.24 * a * (1.0 - 0.3 * h),
            0.12 * w,
        );
        for side in [-1.0, 1.0] {
            self.legs(
                &sh.shifted([SUN[0] * 0.06 * w, SUN[1] * 0.06 * w]),
                side,
                shuffle,
                0.3,
                0.16 * a,
                m.seed,
                None,
            );
            self.legs(&lf, side, shuffle, 0.3, a, m.seed, take);
        }
        // the small claw feeds while the big one is down
        let feed = (time * 2.4 + hash(m.seed)).fract();
        let feed = if h > 0.05 { 0.0 } else { feed };
        self.small_claw(&f, -s, feed, a, [0.7, 0.62, 0.5]);
        let (body, mottle) = match paint {
            Some(c) => (mix(c, [0.0; 3], 0.12), mix(c, [1.0; 3], 0.4)),
            None => (CARAPACE, MOTTLE),
        };
        self.carapace(&f, &rim, m.seed, a, [body, mottle]);
        if let Some(c) = paint {
            self.plates(&f, m.seed, a, c, time);
        }
        self.eyes(&f, a, h);
        self.claw(&f, s, h, claw, a, 0.0);
        if let Some(c) = paint {
            self.claw_plates(&f, s, h, m.seed, a, c, time);
        }
    }

    /// A seat's colour as the print makes it: no flat fill, but the dye of each strip laid down in its own
    /// blotches, which differ from one exposure to the next (each strip was a separate negative), so the
    /// back reads as its colour built of separated flecks, darker and paler, never a sticker.
    fn plates(&mut self, f: &Frame, seed: f32, a: f32, c: [f32; 3], time: f32) {
        let w = f.len();
        // a new set of blotches every second drawing: each filter's exposure gets its own
        let take = (time * 12.0).floor();
        for k in 0..22 {
            let h = |x: f32| hash(seed * 1.9 + k as f32 * 3.7 + take * 0.61 + x);
            let kx = (h(0.1) - 0.5) * 0.66;
            let ky = (h(0.7) - 0.5) * 0.5;
            let r = (0.03 + 0.05 * h(1.3)) * w;
            let tone = if h(2.9) < 0.5 {
                mix(c, [0.06, 0.05, 0.04], 0.55)
            } else {
                mix(c, [1.0, 0.98, 0.9], 0.45)
            };
            self.disc(f.at([kx, ky]), r, r * 0.8, rgba(tone, a * 0.42));
        }
        // and round the rim, the dark edge itself broken into this strip's flecks
        for k in 0..16 {
            let h = |x: f32| hash(seed * 0.7 + k as f32 * 2.3 + take * 0.29 + x);
            let ang = (k as f32 + h(0.3)) / 16.0 * TAU;
            let rx = 0.47 + 0.06 * (h(0.8) - 0.5);
            let p = [ang.cos() * rx, ang.sin() * 0.34 - 0.03];
            let r = (0.025 + 0.035 * h(1.9)) * w;
            let tone = mix(c, [0.06, 0.05, 0.04], 0.45 + 0.35 * h(2.4));
            self.disc(f.at(p), r, r * 0.8, rgba(tone, a * 0.5));
        }
    }

    /// The same separated blotches over a seat's big claw, along the palm and fingers.
    #[allow(clippy::too_many_arguments)] // the claw's frame, side and height, and the seat's paint
    fn claw_plates(
        &mut self,
        f: &Frame,
        s: f32,
        h: f32,
        seed: f32,
        a: f32,
        c: [f32; 3],
        time: f32,
    ) {
        let w = f.len();
        let take = (time * 12.0).floor();
        let lerp = |p: [f32; 2], q: [f32; 2]| [p[0] + (q[0] - p[0]) * h, p[1] + (q[1] - p[1]) * h];
        // as `claw` places them, nearer the camera as it goes up
        let z = 1.0 + 0.16 * h;
        let sc = |p: [f32; 2]| [s * 0.4 + (p[0] - s * 0.4) * z, 0.24 + (p[1] - 0.24) * z];
        let heel = sc(lerp([s * 0.08, 0.6], [s * 1.12, 0.62]));
        let palm = sc(lerp([-s * 0.14, 0.64], [s * 1.3, 0.72]));
        let finger = sc(lerp([-s * 0.56, 0.8], [s * 1.3, 1.04]));
        for k in 0..10 {
            let hh = |x: f32| hash(seed * 2.3 + k as f32 * 5.1 + take * 0.43 + x);
            let along = hh(0.2);
            let (p, q) = if k < 7 { (heel, palm) } else { (palm, finger) };
            let at = [
                p[0] + (q[0] - p[0]) * along + (hh(0.5) - 0.5) * 0.1,
                p[1] + (q[1] - p[1]) * along + (hh(0.9) - 0.5) * 0.1,
            ];
            let r = (0.025 + 0.035 * hh(1.7)) * w;
            let tone = if hh(3.3) < 0.5 {
                mix(c, [0.06, 0.05, 0.04], 0.5)
            } else {
                mix(c, [1.0; 3], 0.55)
            };
            self.disc(f.at(at), r, r * 0.8, rgba(tone, a * 0.4));
        }
    }

    /// The big claw at height `h` (0 folded across the front, 1 raised out to the side), in `c`; a shadow
    /// when `blur` > 0.
    fn claw(&mut self, f: &Frame, s: f32, h: f32, c: ClawPaint, a: f32, blur: f32) {
        let w = f.len();
        let lerp = |p: [f32; 2], q: [f32; 2]| [p[0] + (q[0] - p[0]) * h, p[1] + (q[1] - p[1]) * h];
        // nearer the camera as it goes up: a little larger
        let k = 1.0 + 0.16 * h;
        let sc = |p: [f32; 2]| {
            let o = [s * 0.4, 0.24];
            [o[0] + (p[0] - o[0]) * k, o[1] + (p[1] - o[1]) * k]
        };
        let shoulder = [s * 0.36, 0.22];
        let elbow = sc(lerp([s * 0.42, 0.42], [s * 0.78, 0.38]));
        let wrist = sc(lerp([s * 0.26, 0.54], [s * 1.0, 0.52]));
        let heel = sc(lerp([s * 0.08, 0.6], [s * 1.12, 0.62]));
        let palm = sc(lerp([-s * 0.14, 0.64], [s * 1.3, 0.72]));
        let thumb = sc(lerp([-s * 0.64, 0.66], [s * 1.54, 0.88]));
        let finger = sc(lerp([-s * 0.56, 0.8], [s * 1.3, 1.04]));
        let soft = 0.02 * w + blur;
        let col = |c: [f32; 3]| rgba(c, a);
        self.line(f.at(shoulder), f.at(elbow), 0.075 * w, soft, col(c.arm));
        self.line(f.at(elbow), f.at(wrist), 0.1 * w, soft, col(c.arm));
        self.line(f.at(wrist), f.at(heel), 0.14 * w, soft, col(c.wrist));
        // the palm: orange underneath, yellow over it
        self.line(f.at(heel), f.at(palm), 0.22 * w, soft, col(c.under));
        if blur > 0.0 {
            self.line(f.at(palm), f.at(thumb), 0.085 * w, soft, col(c.palm));
            self.line(f.at(palm), f.at(finger), 0.07 * w, soft, col(c.palm));
            return;
        }
        let up = [0.0, 0.035];
        let off = |p: [f32; 2]| [p[0] + up[0], p[1] + up[1]];
        self.line(
            f.at(off(heel)),
            f.at(off(palm)),
            0.17 * w,
            soft,
            col(c.palm),
        );
        self.line(
            f.at(palm),
            f.at(thumb),
            0.085 * w,
            soft,
            col(mix(c.palm, c.under, 0.3)),
        );
        self.line(f.at(palm), f.at(finger), 0.07 * w, soft, col(c.palm));
        // the fingers paling to white
        for (from, to, r) in [(thumb, palm, 0.07), (finger, palm, 0.06)] {
            let q = [
                from[0] + (to[0] - from[0]) * 0.3,
                from[1] + (to[1] - from[1]) * 0.3,
            ];
            self.line(f.at(from), f.at(q), r * w, soft, col(mix(c.palm, TIP, 0.7)));
            self.disc(f.at(from), r * 0.7 * w, 0.02 * w, col(TIP));
        }
        // the knobs on the palm, and the light along its top
        for k in 0..5 {
            let t = 0.15 + 0.16 * k as f32;
            let p = [
                heel[0] + (palm[0] - heel[0]) * t,
                heel[1] + (palm[1] - heel[1]) * t + 0.02,
            ];
            self.disc(f.at(p), 0.016 * w, 0.01 * w, col(c.under));
        }
        let hi = [(heel[0] + palm[0]) * 0.5, (heel[1] + palm[1]) * 0.5 + 0.08];
        self.disc(f.at(hi), 0.08 * w, 0.06 * w, rgba(c.shine, a * 0.6));
    }
}
