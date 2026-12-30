//! The deer, in pastel, each drawn for its own player: seen from behind and above, as from where that
//! player sits at their end of the glen, so their stag stands up the right way for them, rump toward them,
//! legs down toward their edge, neck, head and antlers rising toward the rival (a point `h` metres up is
//! drawn `OBL * h` toward the middle, its depth from them foreshortened by `DEPTH`). Each player sees the
//! other's stag upside down, as the other player does theirs. The sun is low across the glen from +v and
//! each animal's long shadow falls toward −v on the ground both share: the same skeleton laid flat in deep
//! violet, its legs walking in it (`Look::Shadow`). One skeleton for a stag (the swollen dark neck of the
//! rut, a royal's antlers) and for a hind (no antlers, the big ears), standing, walking, galloping or lying.

use crate::pastel::{
    Body, Chalk, Rgb, ANTLER, ANTLER_DARK, COAT, COAT_LIT, HEAD, HIND, MANE, RUMP, SHADOW,
};
use std::f64::consts::TAU;

/// How far a point's height leans it toward the middle (u per metre up): the player's view from behind.
pub const OBL: f64 = 0.85;
/// The brightest chalk on a deer: the low sun on its coat.
const SUNLIT: Rgb = [1.0, 0.9, 0.66];
/// How much of an animal's depth (along the line from its player) is seen.
const DEPTH: f64 = 0.6;
/// How far round the player's view is turned from straight behind (radians): enough to see a flank.
const AZ: f64 = 0.62;
/// How far to the player's right an animal is drawn (m), so that two stags facing each other, each
/// turned so for its own player, meet head to head in the middle.
const LEAN: f64 = 0.62;
/// Where a point's shadow falls (v, u per metre up): the low sun from +v, behind the deer as the hill
/// sees them, so their shadows reach out toward it.
pub const SUN: [f64; 2] = [-0.6, 0.1];

/// Where a point near a stag standing at `o`, `h` up, is drawn for the player `vd` (+1 bottom, −1 top):
/// its breath, the turf it flings (`Sk::cam`).
pub fn seen_by(o: [f64; 2], g: [f64; 2], h: f64, vd: f64) -> [f64; 2] {
    seen(o, g, h, vd, LEAN)
}

fn seen(o: [f64; 2], g: [f64; 2], h: f64, vd: f64, lean: f64) -> [f64; 2] {
    let (dx, dy) = ((g[0] - o[0]) * vd, (g[1] - o[1]) * vd);
    let (sa, ca) = AZ.sin_cos();
    let x = dx * ca - dy * sa + lean;
    let y = (dx * sa + dy * ca) * DEPTH + OBL * h;
    [o[0] + vd * x, o[1] + vd * y]
}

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
    scale: 0.9,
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
    /// whose eyes it is drawn for: +1 the bottom player's (stag 0's), −1 the top's
    pub view: f64,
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
    /// +1 seen from the bottom player's end, −1 from the top's
    vd: f64,
}

impl Sk<'_> {
    fn p(&self, q: P3) -> [f64; 2] {
        let s = self.k.scale;
        let g = self.b.at(q[0] * s, q[1] * s);
        let h = q[2] * s;
        match self.look {
            Look::Shadow => self.cam([g[0] + SUN[0] * h, g[1] + SUN[1] * h], 0.0),
            Look::Figure => self.cam(g, h),
        }
    }

    /// The player's camera: a point on the ground near the animal (v, u) and `h` up, on the drawing. In
    /// the player's own frame (x to their right, y toward the middle) the view is turned `AZ` round, from
    /// behind and a little to the side, the depth foreshortened and the height leaning toward the middle.
    fn cam(&self, g: [f64; 2], h: f64) -> [f64; 2] {
        let lean = if self.k.stag { LEAN } else { 0.0 };
        seen(self.b.origin(), g, h, self.vd, lean)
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

    /// How near a point of the body frame (x, y) is to the viewer (m; + nearer).
    fn near(&self, x: f64, y: f64) -> f64 {
        let g = self.b.at(x, y);
        let o = self.b.origin();
        let (dx, dy) = ((g[0] - o[0]) * self.vd, (g[1] - o[1]) * self.vd);
        let (sa, ca) = AZ.sin_cos();
        -(dx * sa + dy * ca)
    }

    /// Which side of the body (+x or −x) faces the low sun from +v.
    fn sun_side(&self) -> f64 {
        let r = self.b.at(1.0, 0.0);
        if r[0] >= self.b.origin()[0] {
            1.0
        } else {
            -1.0
        }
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
        vd: if s.view < 0.0 { -1.0 } else { 1.0 },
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
    // what is further from the viewer first: the far legs, the body, the near legs, the neck and head;
    // the antler on the far side of the head behind it, the near one over it
    if lie < 0.6 {
        legs(c, sk, s, false);
    }
    body(c, sk, s);
    if lie < 0.6 {
        legs(c, sk, s, true);
    } else {
        folded(c, sk);
    }
    neck(c, sk);
    let near_x = if sk.near(1.0, 0.0) > 0.0 { 1.0 } else { -1.0 };
    // facing away, both antlers rise clear over the back of the head
    let away = sk.near(0.0, 1.0) < -0.7;
    if sk.k.stag && !away {
        antlers(c, sk, -near_x, false);
    }
    head(c, sk, s, near_x);
    if sk.k.stag {
        if away {
            antlers(c, sk, -near_x, true);
        }
        antlers(c, sk, near_x, true);
    }
}

/// A lying deer's legs folded under it: a knee showing at the chest, a hock at the haunch.
fn folded(c: &mut Chalk, sk: &Sk) {
    let hb = sk.hb;
    let side = if sk.near(1.0, 0.0) > 0.0 { 1.0 } else { -1.0 };
    let x = side * 0.2;
    sk.line(
        c,
        [x, 0.42, hb - 0.12],
        [x, 0.62, hb - 0.3],
        0.1,
        sk.k.coat,
        1.6,
    );
    sk.rub(c, [x, 0.64, hb - 0.32], 0.05, MANE, 1.4);
    sk.line(
        c,
        [x, -0.5, hb - 0.05],
        [x, -0.72, hb - 0.3],
        0.13,
        sk.k.coat,
        1.6,
    );
}

/// The player's chalk round the animal: a few strokes of it scumbled into the ground about it, at the
/// slant of the floor's own hatching, and a faint rub with the stick's side, so it says whose it is as a
/// mark in the drawing rather than a halo.
fn glow(c: &mut Chalk, sk: &Sk, m: Rgb) {
    let hb = sk.hb;
    let mut at: Vec<([f64; 2], f64)> = PROFILE
        .iter()
        .step_by(2)
        .map(|&(y, r)| (sk.p([0.0, y, hb]), r))
        .collect();
    at.push((sk.p(sk.poll), 0.2));
    let (sa, ca) = 0.42f64.sin_cos();
    for (p, r) in at {
        let s = sk.k.scale;
        c.rub(p, (r + 0.18) * s, m, 0.22 * sk.a);
        for _ in 0..4 {
            let q = [
                p[0] + c.rng.signed() * (r + 0.3) * s,
                p[1] + c.rng.signed() * (r + 0.3) * s,
            ];
            let l = (0.12 + 0.1 * c.rng.unit()) * s;
            c.stroke(
                [q[0] - ca * l, q[1] - sa * l],
                [q[0] + ca * l, q[1] + sa * l],
                0.08 * s,
                m,
                0.6 * sk.a,
            );
        }
    }
}

/// Faster than this (m/s) a deer gallops: fore and hind legs in pairs, reaching out and gathered in.
const GALLOP: f64 = 2.6;

/// The four legs, those nearer the viewer than the body's middle (`near`) or further.
fn legs(c: &mut Chalk, sk: &Sk, s: &Stance, near: bool) {
    let hb = sk.hb;
    let gallop = s.speed > GALLOP;
    let run = (s.speed / 2.4).min(1.0);
    // a gallop drawn on its four clear poses (gathered, pushing off, flying, landing): between them the
    // chain of mixes would blur a stride into a tangle
    let gait = if gallop {
        (s.gait * 4.0).round() / 4.0
    } else {
        s.gait
    };
    for (y, fore) in [(0.4, true), (-0.6, false)] {
        for side in [-1.0, 1.0] {
            let x = side * 0.16;
            if (sk.near(x, y) >= 0.0) != near {
                continue;
            }
            let ph = if gallop {
                (if fore { 0.0 } else { 0.5 }) + if side > 0.0 { 0.06 } else { 0.0 }
            } else {
                (if fore { 0.0 } else { 0.5 }) + if side > 0.0 { 0.25 } else { 0.0 }
            };
            let a = TAU * (gait + ph);
            let (sw, up) = (a.sin(), a.cos().max(0.0));
            let (reach, lift) = if gallop { (0.62, 0.42) } else { (0.42, 0.25) };
            let sw = sw * run;
            let lift = up * run * lift;
            let top = [x, y, hb - 0.2];
            // a lifted foreleg folds its knee forward and its hoof back; a hind leg its hock back
            let fold = if fore { 0.18 } else { -0.18 } * lift / 0.42;
            let knee = [
                x,
                y + sw * reach * 0.45 + if fore { 0.02 } else { -0.1 } + fold,
                (hb - 0.25) * 0.5 + lift,
            ];
            let hoof = [x, y + sw * reach - fold * 0.5, lift * 0.5];
            // the haunch or shoulder the leg hangs from, the thigh tapering to the knee, the shank
            let mass = if fore { 0.15 } else { 0.2 };
            sk.rub(c, [x, y - 0.03, hb - 0.08], mass, sk.k.coat, 1.5);
            sk.line(c, top, knee, 0.24, MANE, 1.6);
            sk.line(c, top, knee, 0.17, sk.k.coat, 1.8);
            sk.line(c, knee, hoof, 0.13, mix(sk.k.coat, MANE, 0.55), 1.9);
            if sk.look == Look::Figure && side == sk.sun_side() {
                let lit = mix(sk.k.coat, COAT_LIT, 0.7);
                let off = [x + side * 0.05, 0.0, 0.0];
                sk.line(
                    c,
                    [off[0], top[1], top[2]],
                    [off[0], knee[1], knee[2]],
                    0.05,
                    lit,
                    1.2,
                );
            }
            sk.rub(c, hoof, 0.065, MANE, 1.6);
        }
    }
}

fn body(c: &mut Chalk, sk: &Sk, s: &Stance) {
    let hb = sk.hb;
    let coat = mix(sk.k.coat, MANE, s.tired as f32 * 0.35);
    // first the dark: the whole form rubbed in with the side of a dark stick
    for (y, r) in PROFILE {
        sk.rub(c, [0.0, y, hb], r * 1.08, MANE, 1.2);
    }
    if sk.look == Look::Shadow {
        return;
    }
    // then the colour, hatched across the form in short slanting strokes, the belly left dark
    let sun = sk.sun_side();
    for (y, r) in PROFILE {
        sk.rub(c, [0.0, y, hb + 0.05], r * 0.7, coat, 0.9);
        for k in 0..4 {
            let h = hb - r * 0.35 + r * 0.32 * k as f64 + c.rng.signed() * 0.03;
            let jy = y + c.rng.signed() * 0.06;
            let col = if k == 0 { mix(coat, MANE, 0.4) } else { coat };
            sk.line(
                c,
                [sun * 0.05, jy - 0.11, h - 0.07],
                [sun * 0.05, jy + 0.11, h + 0.07],
                0.08,
                col,
                1.5,
            );
        }
    }
    // the lights where the low sun catches the back and the sunward flank: broken strokes of a pale
    // stick dragged over the colour, so the card's tooth shows through, and a few dots of the lightest
    for (n, (y, r)) in PROFILE.iter().enumerate() {
        for k in 0..2 {
            let jy = y + (k as f64 - 0.5) * 0.12 + c.rng.signed() * 0.04;
            let hh = hb + r * 0.72 + c.rng.signed() * 0.04;
            sk.line(
                c,
                [sun * 0.1, jy - 0.1, hh - 0.02],
                [sun * 0.1, jy + 0.1, hh + 0.02],
                0.07,
                COAT_LIT,
                1.5,
            );
        }
        let lift = (n == 1 || n == 5) as u8 as f32;
        sk.line(
            c,
            [sun * 0.2, *y - 0.08, hb + r * 0.3],
            [sun * 0.2, *y + 0.06, hb + r * 0.45],
            0.06,
            mix(COAT_LIT, SUNLIT, 0.5),
            1.0 + 0.4 * lift,
        );
        if c.rng.unit() < 0.7 {
            let at = [sun * 0.15, y + c.rng.signed() * 0.1, hb + r * 0.85];
            sk.rub(c, at, 0.035, SUNLIT, 1.4);
        }
    }
    // the flank the player sees, worked up in lights where the sun is on it and a warm middle tone
    // where it isn't (soft-edged chiaroscuro: the form turning from light into the belly's dark)
    let near = if sk.near(1.0, 0.0) > 0.0 { 1.0 } else { -1.0 };
    let lit = if near == sun {
        COAT_LIT
    } else {
        mix(coat, COAT_LIT, 0.35)
    };
    for (y, r) in PROFILE.iter().skip(1).take(5) {
        for k in 0..2 {
            let h = hb + r * (0.05 + 0.3 * k as f64) + c.rng.signed() * 0.03;
            let jy = y + c.rng.signed() * 0.05;
            sk.line(
                c,
                [near * 0.2, jy - 0.1, h - 0.05],
                [near * 0.2, jy + 0.1, h + 0.05],
                0.06,
                lit,
                1.3,
            );
        }
    }
    // the pale rump patch and the short tail, small, at the very back
    let rump = mix(RUMP, sk.k.coat, 0.4);
    sk.rub(c, [0.0, -0.86, hb + 0.08], 0.09, rump, 1.2);
}

fn neck(c: &mut Chalk, sk: &Sk) {
    let hb = sk.hb;
    let base = [0.0, 0.48, hb + 0.12];
    let top = [0.0, sk.poll[1] - 0.06, sk.poll[2] - 0.04];
    let thick = if sk.k.stag { 0.27 } else { 0.17 };
    let dark = if sk.k.stag { MANE } else { sk.k.coat };
    for k in 0..6 {
        let u = k as f64 / 5.0;
        let q = lerp3(base, top, u);
        sk.rub(c, q, thick - 0.09 * u, dark, 1.6);
    }
    if sk.look == Look::Shadow {
        return;
    }
    if !sk.k.stag {
        // a hind's slender neck: dark along its back edge, pale down the throat, so it reads apart
        // from the body and the head
        sk.line(
            c,
            [0.0, base[1] - 0.06, base[2] + 0.12],
            [0.0, top[1] - 0.1, top[2] + 0.04],
            0.05,
            MANE,
            1.1,
        );
        sk.line(
            c,
            [0.0, base[1] + 0.12, base[2] - 0.08],
            [0.0, top[1] + 0.08, top[2] - 0.14],
            0.07,
            RUMP,
            1.1,
        );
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
        0.08,
        mix(COAT_LIT, MANE, 0.25),
        1.3,
    );
}

fn head(c: &mut Chalk, sk: &Sk, s: &Stance, near: f64) {
    let poll = sk.poll;
    let away = sk.near(0.0, 1.0) < -0.7;
    let muzzle = sk.head(0.0, 0.6, -0.3);
    let cheek = sk.head(0.0, 0.22, -0.13);
    let col = if sk.k.stag { HEAD } else { sk.k.coat };
    let figure = sk.look == Look::Figure;
    // facing away, the face is beyond the back of the head: drawn first, under it
    if away {
        sk.line(c, cheek, muzzle, 0.22, col, 1.8);
        if figure {
            sk.rub(c, muzzle, 0.08, MANE, 1.4);
        }
    }
    if figure && !sk.k.stag {
        // a dark contour under the hind's head, so the head stands off her neck
        sk.rub(c, sk.head(0.0, 0.14, -0.1), 0.2, MANE, 0.9);
        sk.line(c, cheek, muzzle, 0.27, MANE, 0.9);
    }
    sk.rub(c, sk.head(0.0, 0.08, -0.06), 0.17, col, 1.8);
    sk.line(c, poll, cheek, 0.3, col, 1.8);
    if !away {
        sk.line(c, cheek, muzzle, 0.22, col, 1.8);
    }
    // the ears, back and out from the poll; a hind's are big, rimmed dark, pale inside
    let ear = if sk.k.stag { 0.24 } else { 0.3 };
    for side in [-near, near] {
        let base = sk.head(side * 0.06, -0.02, 0.05);
        // a hind's two ears splay in a V, one pricked forward and one turned back, so both show
        // from either side; each is a leaf, broad in the middle and pointed
        let splay = if sk.k.stag { 0.0 } else { side * near * 0.24 };
        let tip = sk.head(side * ear * 0.7, -0.08 + splay, ear * 0.95);
        if sk.k.stag {
            sk.line(c, base, tip, ear * 0.45, col, 1.7);
            if figure {
                sk.line(c, base, lerp3(base, tip, 0.75), ear * 0.2, RUMP, 1.0);
            }
            continue;
        }
        let mid = lerp3(base, tip, 0.45);
        if figure {
            sk.line(c, base, mid, ear * 0.62, MANE, 1.4);
            sk.line(c, mid, tip, ear * 0.36, MANE, 1.4);
        }
        sk.line(c, base, mid, ear * 0.46, col, 1.7);
        sk.line(c, mid, tip, ear * 0.22, col, 1.7);
        if figure {
            sk.rub(c, mid, ear * 0.12, RUMP, 1.0);
        }
    }
    if !figure || away {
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
    for side in [-1.0, 1.0] {
        if sk.near(side, 0.0) > -0.5 {
            sk.rub(c, sk.head(side * 0.1, 0.16, -0.02), 0.05, MANE, 2.0);
        }
    }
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
