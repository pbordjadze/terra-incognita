//! The deer, in pastel, seen as from the hill above the glen: a little from the side, so every animal
//! shows its legs, its flank, a neck and a head (a point `h` metres up is drawn `OBL * h` toward +v, the
//! same way for both players, so neither's stag is favoured). The sun is low across the glen from +v and
//! each animal's long shadow falls toward −v: the same skeleton laid flat on the ground in deep violet,
//! its legs walking in it (`Look::Shadow`). One skeleton for a stag (the swollen dark neck of the rut, a
//! royal's antlers) and for a hind (no antlers, the big ears), standing, walking, running or lying.

use crate::pastel::{
    Body, Chalk, Rgb, ANTLER, ANTLER_DARK, COAT, COAT_LIT, HEAD, HIND, MANE, RUMP, SHADOW,
};
use std::f64::consts::TAU;

/// How far a point's height leans it across the drawing (v per metre up): the hill's view.
pub const OBL: f64 = 1.0;
/// How much of an animal's breadth (its depth from the hill) is seen.
const DEPTH: f64 = 0.4;
/// Where a point's shadow falls (v, u per metre up): the low sun from +v, behind the deer as the hill
/// sees them, so their shadows reach out toward it.
pub const SUN: [f64; 2] = [-0.6, 0.1];

/// Where a stag is drawn across the glen from where it stands (v, m): standing tall in the hill's view,
/// it is moved over so the stag and its shadow together sit in the middle.
pub const SHIFT: f64 = -0.95;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Shadow,
    Figure,
}

/// What animal: its size and coat, and whether it is a stag.
#[derive(Clone, Copy)]
pub struct Kind {
    pub scale: f64,
    pub coat: Rgb,
    pub stag: bool,
}

pub const STAG: Kind = Kind {
    scale: 1.0,
    coat: COAT,
    stag: true,
};
pub const HINDK: Kind = Kind {
    scale: 0.82,
    coat: HIND,
    stag: false,
};

/// Where it is and how it holds itself.
#[derive(Clone, Copy, Default)]
pub struct Stance {
    pub at: [f64; 2],
    pub heading: f64,
    /// the legs' phase (cycles) and how fast it goes (m/s)
    pub gait: f64,
    pub speed: f64,
    /// the head raised in a roar, lowered to fight, 0..1
    pub lift: f64,
    pub lower: f64,
    pub tired: f64,
    /// 0 standing, 1 lying in the heather
    pub lie: f64,
    /// how much of it is drawn yet (fading in), 0..1
    pub alpha: f32,
    /// its player's chalk, rubbed round it as a glow
    pub mine: Option<Rgb>,
}

/// A point of the animal: body frame (x right, y forward, h up), metres before its scale.
type P3 = [f64; 3];

struct Sk<'a> {
    b: Body,
    k: &'a Kind,
    look: Look,
    /// the head's pitch: + forward and down (to fight), − up and back (to roar)
    pitch: f64,
    /// the back's height, the withers', the poll's (the top of the head) and where it is
    hb: f64,
    poll: P3,
    a: f32,
}

impl Sk<'_> {
    fn p(&self, q: P3) -> [f64; 2] {
        let s = self.k.scale;
        let g = self.b.at(q[0] * s, q[1] * s);
        let h = q[2] * s;
        match self.look {
            Look::Shadow => [g[0] + SUN[0] * h, g[1] + SUN[1] * h],
            Look::Figure => {
                let o = self.b.origin();
                [o[0] + (g[0] - o[0]) * DEPTH + OBL * h, g[1]]
            }
        }
    }

    /// A point in the head's frame (relative to the poll), turned by the head's pitch.
    fn head(&self, x: f64, y: f64, h: f64) -> P3 {
        let (s, c) = self.pitch.sin_cos();
        [
            self.poll[0] + x,
            self.poll[1] + y * c + h * s,
            self.poll[2] - y * s + h * c,
        ]
    }

    fn col(&self, c: Rgb) -> Rgb {
        if self.look == Look::Shadow {
            SHADOW
        } else {
            c
        }
    }

    fn al(&self, a: f32) -> f32 {
        let a = a * self.a;
        if self.look == Look::Shadow {
            a.min(1.0) * 0.5
        } else {
            a
        }
    }

    fn line(&self, c: &mut Chalk, a: P3, b: P3, w: f64, col: Rgb, al: f32) {
        let (pa, pb) = (self.p(a), self.p(b));
        c.stroke(pa, pb, w * self.k.scale, self.col(col), self.al(al));
    }

    fn rub(&self, c: &mut Chalk, a: P3, r: f64, col: Rgb, al: f32) {
        let pa = self.p(a);
        c.rub(pa, r * self.k.scale, self.col(col), self.al(al));
    }
}

/// The body's outline along the spine (y, half its depth), rump to chest.
const PROFILE: [(f64, f64); 7] = [
    (-0.8, 0.2),
    (-0.6, 0.27),
    (-0.38, 0.27),
    (-0.15, 0.25),
    (0.1, 0.26),
    (0.32, 0.29),
    (0.5, 0.27),
];

/// One deer: its shadow on the ground, its player's glow, then the animal.
pub fn deer(c: &mut Chalk, k: &Kind, s: &Stance) {
    let b = Body::new(s.at, s.heading);
    let lie = s.lie.clamp(0.0, 1.0);
    let hb = 1.05 - 0.7 * lie;
    let pitch = 0.95 * s.lower - 1.05 * s.lift;
    let up = 0.15 * s.lift - 0.62 * s.lower;
    let poll = [0.0, 0.92 + 0.08 * s.lower - 0.15 * s.lift, hb + 0.55 + up];
    let mut sk = Sk {
        b,
        k,
        look: Look::Shadow,
        pitch,
        hb,
        poll,
        a: s.alpha,
    };
    skeleton(c, &sk, s);
    sk.look = Look::Figure;
    if let Some(m) = s.mine {
        glow(c, &sk, m);
    }
    skeleton(c, &sk, s);
}

fn skeleton(c: &mut Chalk, sk: &Sk, s: &Stance) {
    let lie = s.lie.clamp(0.0, 1.0);
    // the legs on the far side first, then the body, then the near ones (the viewer is up the hill at −v)
    let near_sign = if sk.b.right_v() > 0.0 { -1.0 } else { 1.0 };
    if lie < 0.6 {
        legs(c, sk, s, -near_sign);
    }
    body(c, sk, s);
    if lie < 0.6 {
        legs(c, sk, s, near_sign);
    }
    neck(c, sk);
    if sk.k.stag {
        antlers(c, sk, -near_sign, false);
    }
    head(c, sk, s, near_sign);
    if sk.k.stag {
        antlers(c, sk, near_sign, true);
    }
}

/// The player's chalk rubbed round the animal: a glow on the card that says whose it is.
fn glow(c: &mut Chalk, sk: &Sk, m: Rgb) {
    let hb = sk.hb;
    for (y, r) in PROFILE {
        sk.rub(c, [0.0, y, hb], r + 0.2, m, 0.7);
    }
    sk.rub(c, [0.0, 0.7, hb + 0.3], 0.34, m, 0.6);
    sk.rub(c, sk.poll, 0.3, m, 0.6);
}

fn legs(c: &mut Chalk, sk: &Sk, s: &Stance, side: f64) {
    let hb = sk.hb;
    let run = (s.speed / 3.0).min(1.0);
    for (y, ph, fore) in [(0.4, 0.0, true), (-0.6, 0.5, false)] {
        let ph = ph + if side > 0.0 { 0.25 } else { 0.0 };
        let sw = (TAU * (s.gait + ph)).sin() * run;
        let lift = (TAU * (s.gait + ph)).cos().max(0.0) * run * 0.25;
        let x = side * 0.15;
        // the far legs stand a little apart from the near ones, so all four show
        let y = y + if side * sk.b.right_v() > 0.0 {
            0.12
        } else {
            0.0
        };
        let top = [x, y, hb - 0.2];
        let knee = [
            x,
            y + sw * 0.18 + if fore { 0.02 } else { -0.1 },
            (hb - 0.25) * 0.5 + lift,
        ];
        let hoof = [x, y + sw * 0.42, lift * 0.6];
        sk.line(c, top, knee, 0.17, sk.k.coat, 1.8);
        sk.line(c, knee, hoof, 0.1, mix(sk.k.coat, MANE, 0.6), 1.8);
        sk.rub(c, hoof, 0.05, MANE, 1.4);
    }
}

fn body(c: &mut Chalk, sk: &Sk, s: &Stance) {
    let hb = sk.hb;
    let coat = mix(sk.k.coat, MANE, s.tired as f32 * 0.35);
    for (y, r) in PROFILE {
        sk.rub(c, [0.0, y, hb], r * 1.08, MANE, 1.2);
    }
    for (y, r) in PROFILE {
        sk.rub(c, [0.0, y, hb + 0.03], r * 0.9, coat, 1.6);
        // the belly in shadow, the back catching the low sun
        sk.rub(c, [0.0, y, hb - 0.2], r * 0.5, MANE, 0.6);
    }
    if sk.look == Look::Figure {
        for (y, r) in PROFILE {
            for k in 0..2 {
                let jy = y + (k as f64 - 0.5) * 0.12 + c.rng.signed() * 0.04;
                let hh = hb + r * 0.75 + c.rng.signed() * 0.04;
                sk.line(
                    c,
                    [0.0, jy - 0.09, hh],
                    [0.0, jy + 0.09, hh],
                    0.07,
                    COAT_LIT,
                    1.2,
                );
            }
        }
    }
    // the pale rump patch and the short tail, small, at the very back
    let rump = mix(RUMP, sk.k.coat, 0.55);
    sk.rub(c, [0.0, -0.86, hb + 0.08], 0.08, rump, 1.0);
}

fn neck(c: &mut Chalk, sk: &Sk) {
    let hb = sk.hb;
    let base = [0.0, 0.48, hb + 0.12];
    let top = [0.0, sk.poll[1] - 0.06, sk.poll[2] - 0.04];
    let thick = if sk.k.stag { 0.27 } else { 0.15 };
    let dark = if sk.k.stag { MANE } else { sk.k.coat };
    for k in 0..6 {
        let u = k as f64 / 5.0;
        let q = lerp3(base, top, u);
        sk.rub(c, q, thick - 0.09 * u, dark, 1.6);
    }
    if !sk.k.stag || sk.look == Look::Shadow {
        return;
    }
    // the mane of the rut: long dark hair hanging from the throat and the neck's underside
    for k in 0..9 {
        let u = 0.1 + 0.8 * k as f64 / 8.0;
        let q = lerp3(base, top, u);
        let hang = 0.22 + 0.1 * c.rng.unit();
        let from = [q[0], q[1] + 0.04, q[2] - 0.1];
        let to = [q[0], q[1] - 0.05 + c.rng.signed() * 0.04, q[2] - 0.1 - hang];
        sk.line(c, from, to, 0.07, MANE, 1.6);
    }
    // the light along the crest of the neck
    sk.line(
        c,
        [0.0, base[1], base[2] + 0.2],
        [0.0, top[1] - 0.05, top[2] + 0.12],
        0.07,
        [0.62, 0.36, 0.22],
        0.9,
    );
}

fn head(c: &mut Chalk, sk: &Sk, s: &Stance, near: f64) {
    let poll = sk.poll;
    let muzzle = sk.head(0.0, 0.6, -0.3);
    let cheek = sk.head(0.0, 0.22, -0.13);
    let col = if sk.k.stag { HEAD } else { sk.k.coat };
    // the ears, back and out from the poll; a hind's are big
    let ear = if sk.k.stag { 0.24 } else { 0.34 };
    for side in [-near, near] {
        let tip = sk.head(side * ear * 0.8, -0.1, ear * 0.7);
        sk.line(
            c,
            sk.head(side * 0.05, 0.0, 0.02),
            tip,
            ear * 0.45,
            col,
            1.6,
        );
        if sk.look == Look::Figure {
            sk.line(
                c,
                sk.head(side * 0.06, 0.0, 0.03),
                lerp3(sk.head(side * 0.06, 0.0, 0.03), tip, 0.75),
                ear * 0.18,
                RUMP,
                0.8,
            );
        }
    }
    sk.rub(c, sk.head(0.0, 0.08, -0.06), 0.17, col, 1.8);
    sk.line(c, cheek, muzzle, 0.22, col, 1.8);
    sk.line(c, poll, cheek, 0.3, col, 1.8);
    if sk.look == Look::Shadow {
        return;
    }
    // the open mouth of a roar, the dark muzzle, the eye
    if s.lift > 0.2 {
        let jaw = sk.head(0.0, 0.42, -0.42 * s.lift.min(1.0) - 0.2);
        sk.line(c, cheek, jaw, 0.1, col, 1.4);
        sk.rub(c, lerp3(muzzle, jaw, 0.5), 0.06, MANE, 1.4 * s.lift as f32);
    }
    sk.rub(c, muzzle, 0.08, MANE, 1.8);
    sk.line(
        c,
        sk.head(0.0, 0.08, 0.05),
        sk.head(0.0, 0.3, -0.03),
        0.06,
        COAT_LIT,
        0.8,
    );
    sk.rub(c, sk.head(near * 0.08, 0.16, -0.02), 0.045, MANE, 2.0);
}

/// One antler of a royal (twelve points): the beam rising and sweeping back from the head, brow, bez and
/// trez tines forward, a cup of three at the crown. All in the head's frame, so it lies back in a roar
/// and swings forward to fight.
fn antlers(c: &mut Chalk, sk: &Sk, side: f64, near: bool) {
    let x = |v: f64| side * v;
    // the far antler is in the head's shade
    let shade = |col: Rgb| {
        if near {
            col
        } else {
            mix(col, ANTLER_DARK, 0.45)
        }
    };
    let b0 = sk.head(x(0.08), -0.02, 0.08);
    let b1 = sk.head(x(0.28), -0.24, 0.5);
    let b2 = sk.head(x(0.42), -0.22, 0.98);
    sk.line(c, b0, b1, 0.22, ANTLER_DARK, 1.9);
    sk.line(c, b0, b1, 0.13, shade(mix(ANTLER_DARK, ANTLER, 0.55)), 1.5);
    sk.line(c, b1, b2, 0.17, shade(mix(ANTLER_DARK, ANTLER, 0.8)), 1.9);
    let tines = [
        // brow, bez and trez, forward and a little up, each longer than the one above
        (sk.head(x(0.1), 0.0, 0.12), sk.head(x(0.18), 0.46, 0.06)),
        (sk.head(x(0.16), -0.08, 0.27), sk.head(x(0.26), 0.36, 0.3)),
        (b1, sk.head(x(0.36), 0.14, 0.72)),
        // the crown's cup, splayed
        (b2, sk.head(x(0.5), 0.12, 1.22)),
        (b2, sk.head(x(0.44), -0.12, 1.3)),
        (b2, sk.head(x(0.38), -0.42, 1.16)),
    ];
    for (a, t) in tines {
        sk.line(c, a, t, 0.12, shade(ANTLER), 1.8);
        if sk.look == Look::Figure && near {
            sk.rub(c, t, 0.045, [1.0, 0.98, 0.92], 1.0);
        }
    }
}

fn lerp3(a: P3, b: P3, t: f64) -> P3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
