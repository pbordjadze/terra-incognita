//! The drawings on the strips: each behaviour of the courtship as a loop of thirteen drawings (a strip, as the
//! London Stereoscopic Company's and Horne & Thornthwaite's were), each drawing the pair's poses as the
//! engraver's parts: a body, a neck, a head and its bill, a wing, a tail, two legs and their webbed feet, and
//! a twig. `print.wgsl` cuts and colours them; this file only says where each part is in a drawing.
//!
//! A drawing's units are its own height (1.0), its width `CELL_W`, y up from the foot of the picture. The
//! loop has to close (drawing 12 runs into drawing 0) because the drum shows it over and over.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Drawings on a strip (the 13-slit drums of the 1860s: Whipple Museum 9646; Oxford HSM 6507).
pub const FRAMES: usize = 13;
/// A drawing's width against its height: 92.7 cm of strip in 13 drawings, 8.9 cm high (V&A, a strip in
/// Horne & Thornthwaite's manner).
pub const CELL_W: f32 = 0.80;
/// Where the ground is in a drawing of the shore, and the sea's line in one of the fishing.
pub const GROUND: f32 = 0.20;
pub const WATER: f32 = 0.36;
/// The vec4s a bird takes in the press's uniform, and the scene's.
pub const BIRD_V4: usize = 14;
pub const SCENE_V4: usize = 3;

/// The behaviours the strips show: the male's displays (Animal Diversity Web: the high-stepping walk, sky
/// pointing with a whistle, nest material presented) and the fishing that turns the feet bluer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dance {
    Parade,
    Point,
    Present,
    Fish,
}

impl Dance {
    pub fn index(self) -> u32 {
        match self {
            Dance::Parade => 0,
            Dance::Point => 1,
            Dance::Present => 2,
            Dance::Fish => 3,
        }
    }
    pub fn from_index(i: u32) -> Dance {
        match i % 4 {
            0 => Dance::Parade,
            1 => Dance::Point,
            2 => Dance::Present,
            _ => Dance::Fish,
        }
    }
}

/// One bird's pose, as the press reads it (`print.wgsl`'s `Bird`).
#[derive(Clone, Copy, Default)]
pub struct Bird {
    pub v: [[f32; 4]; BIRD_V4],
}

/// How a bird stands in one drawing, in its own terms (facing right, size 1).
#[derive(Clone, Copy)]
struct Stance {
    /// where its feet stand (cell units), which way it faces (1 right, -1 left), its size
    at: [f32; 2],
    face: f32,
    size: f32,
    /// the body's tilt from level (radians, up at the front), the neck's angle and the bill's (from level)
    tilt: f32,
    neck: f32,
    bill: f32,
    /// the wings lifted (0 folded, 1 up as in sky pointing), the tail cocked, each foot lifted (0 to 1)
    wing: f32,
    tail: f32,
    lift: [f32; 2],
    /// the bill open (a call), a twig held, in flight (legs tucked)
    open: f32,
    twig: bool,
    flying: bool,
    /// the whole bird raised off its feet (cell units), and its crouch
    rise: f32,
}

impl Stance {
    fn standing(at: [f32; 2], face: f32, size: f32) -> Stance {
        Stance {
            at,
            face,
            size,
            tilt: 0.55,
            neck: 1.25,
            bill: -0.15,
            wing: 0.0,
            tail: 0.25,
            lift: [0.0, 0.0],
            open: 0.0,
            twig: false,
            flying: false,
            rise: 0.0,
        }
    }
}

fn rot(v: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn dir(a: f32, len: f32) -> [f32; 2] {
    [a.cos() * len, a.sin() * len]
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth 0..1..0 over the loop's phase window [a, b] with ramps of `r`.
fn window(p: f32, a: f32, b: f32, r: f32) -> f32 {
    let up = ((p - a) / r).clamp(0.0, 1.0);
    let down = ((b - p) / r).clamp(0.0, 1.0);
    let x = up.min(down);
    x * x * (3.0 - 2.0 * x)
}

impl Bird {
    /// The parts of a bird so standing, in a drawing's units (`print.wgsl` reads them in this order).
    fn of(s: &Stance) -> Bird {
        let k = s.size;
        // everything is worked out facing right at size 1 about the feet, then mirrored and scaled
        let hip = [-0.01, 0.072 + s.rise];
        let c = add(hip, rot([0.015, 0.05], s.tilt));
        let ax = [0.125, 0.056];
        let shoulder = add(c, rot([0.095, 0.022], s.tilt));
        let head = add(shoulder, dir(s.neck, 0.075 + 0.025 * s.wing.max(0.0)));
        let bill_a = add(head, dir(s.bill, 0.018));
        let bill_b = add(head, dir(s.bill, 0.105));
        let eye = add(head, rot([0.004, 0.009], s.bill));
        // the wing lies folded along the back to the tail and lifts tip-first; raised in display it stands
        // nearly upright, its upper side turned forward, the far wing showing beside it
        let root = add(c, rot([0.06, 0.03], s.tilt));
        let wa = s.tilt + PI - 0.12 - s.wing * 2.0;
        let wing_tip = add(root, dir(wa, 0.2 + 0.03 * s.wing.max(0.0)));
        let tail_a = add(c, rot([-0.11, 0.004], s.tilt));
        let tail_b = add(tail_a, dir(s.tilt + PI - s.tail, 0.07));
        let legs: [[[f32; 2]; 3]; 2] = std::array::from_fn(|i| {
            let side = if i == 0 { 0.012 } else { -0.012 };
            let l = s.lift[i];
            let h = add(c, rot([-0.005 + side, -0.035], s.tilt));
            if s.flying {
                // tucked back under the tail, the webs showing
                let a = add(h, rot([-0.05, -0.012], s.tilt));
                let t = add(a, rot([-0.035, -0.004], s.tilt));
                return [h, a, t];
            }
            let ankle = [hip[0] + side + 0.035 * l, 0.012 + s.rise * 0.2 + 0.07 * l];
            let toe = add(ankle, rot([0.07, -0.01], 0.95 * l));
            [h, ankle, toe]
        });
        let twig = if s.twig {
            let along = dir(s.bill + 0.35, 0.07);
            [
                add(bill_b, [-along[0] * 0.5, -along[1] * 0.5]),
                add(bill_b, [along[0] * 0.6, along[1] * 0.6]),
            ]
        } else {
            [[0.0, 0.0], [0.0, 0.0]]
        };
        let p = |q: [f32; 2]| [s.at[0] + s.face * q[0] * k, s.at[1] + q[1] * k];
        let ang = |a: f32| if s.face > 0.0 { a } else { PI - a };
        let (pc, phd, peye, pba, pbb) = (p(c), p(head), p(eye), p(bill_a), p(bill_b));
        let (psh, pwr, pwt, pta, ptb) = (p(shoulder), p(root), p(wing_tip), p(tail_a), p(tail_b));
        let mut v = [[0.0; 4]; BIRD_V4];
        v[0] = [pc[0], pc[1], ax[0] * k, ax[1] * k];
        v[1] = [ang(s.tilt), 0.030 * k, peye[0], peye[1]];
        v[2] = [psh[0], psh[1], phd[0], phd[1]];
        v[3] = [0.027 * k, phd[0], phd[1], 0.016 * k];
        v[4] = [pba[0], pba[1], pbb[0], pbb[1]];
        v[5] = [pwr[0], pwr[1], pwt[0], pwt[1]];
        v[6] = [
            (0.05 + 0.03 * s.wing.max(0.0)) * k,
            0.024 * k,
            s.open,
            s.face,
        ];
        v[7] = [pta[0], pta[1], ptb[0], ptb[1]];
        for (i, leg) in legs.iter().enumerate() {
            let (h, a, t) = (p(leg[0]), p(leg[1]), p(leg[2]));
            let spread = if s.flying {
                0.011 * k
            } else {
                0.022 * k * (1.0 + 0.4 * s.lift[i])
            };
            v[8 + 2 * i] = [h[0], h[1], a[0], a[1]];
            v[9 + 2 * i] = [t[0], t[1], spread, s.lift[i]];
        }
        let (t0, t1) = (p(twig[0]), p(twig[1]));
        v[12] = if s.twig {
            [t0[0], t0[1], t1[0], t1[1]]
        } else {
            [0.0; 4]
        };
        v[13] = [s.wing.max(0.0), 0.0, 0.0, 0.0];
        Bird { v }
    }
}

/// One drawing: the scene (shore or sea), a twig on the ground, a splash, and the two birds.
#[derive(Clone, Copy)]
pub struct Drawing {
    pub scene: [[f32; 4]; SCENE_V4],
    pub birds: [Bird; 2],
}

/// The male's place and the female's, on the shore: they face each other.
const HIM: [f32; 2] = [0.235, GROUND];
const HER: [f32; 2] = [0.555, GROUND - 0.01];
/// She is the larger (ADW: "the heavier female").
const HER_SIZE: f32 = 1.26;
const HIM_SIZE: f32 = 1.15;

/// Drawing `i` of a strip: the dance, whether she answers him (else she has turned away), and whether he
/// lifts his feet to show them.
pub fn drawing(dance: Dance, answered: bool, shows: bool, i: usize) -> Drawing {
    let p = (i % FRAMES) as f32 / FRAMES as f32;
    let mut scene = [[0.0; 4]; SCENE_V4];
    scene[0] = [0.0, i as f32, 0.0, 0.0];
    let (him, her) = match dance {
        Dance::Parade => parade(p, answered, shows),
        Dance::Point => point(p, answered),
        Dance::Present => {
            let (him, her, twig) = present(p, answered);
            scene[1] = twig;
            (him, her)
        }
        Dance::Fish => {
            let (him, her, splash) = fish(p);
            scene[0][0] = 1.0;
            scene[0][2] = 1.0;
            scene[2] = splash;
            (him, her)
        }
    };
    Drawing {
        scene,
        birds: [Bird::of(&him), Bird::of(&her)],
    }
}

/// Her, turned away from him: she stands with her back to the dance, bill low.
fn turned(p: f32) -> Stance {
    let mut s = Stance::standing([HER[0] + 0.02, HER[1]], 1.0, HER_SIZE);
    s.bill = -0.35 + 0.05 * (TAU * p).sin();
    s.neck = 1.05;
    s
}

/// The parade: he walks on the spot, upright, tail cocked, lifting one blue foot high and then the other.
/// Answered, she parades back, a half step behind him.
fn parade(p: f32, answered: bool, shows: bool) -> (Stance, Stance) {
    let mut him = Stance::standing(HIM, 1.0, HIM_SIZE);
    let w = (TAU * p).sin();
    him.at[0] += 0.012 * w;
    him.tilt = 0.62 + 0.05 * (2.0 * TAU * p).sin();
    him.neck = 1.4;
    him.bill = -0.45;
    him.tail = 0.55;
    let high = if shows { 1.0 } else { 0.15 };
    him.lift = [w.max(0.0).powf(0.8) * high, (-w).max(0.0).powf(0.8) * high];
    let her = if answered {
        let mut s = Stance::standing(HER, -1.0, HER_SIZE);
        let w = (TAU * (p + 0.5)).sin();
        s.at[0] += 0.01 * w;
        s.tilt = 0.58;
        s.neck = 1.4;
        s.bill = -0.4;
        s.tail = 0.5;
        s.lift = [w.max(0.0).powf(0.8) * 0.8, (-w).max(0.0).powf(0.8) * 0.8];
        s
    } else {
        turned(p)
    };
    (him, her)
}

/// Sky pointing: he raises bill, tail and wings to the sky and whistles; answered, she points with him and
/// honks (bill open), a drawing behind.
fn point(p: f32, answered: bool) -> (Stance, Stance) {
    let up = |p: f32| window(p, 0.12, 0.86, 0.2);
    let pose = |s: &mut Stance, u: f32, quiver: f32| {
        s.tilt = mix(0.45, 0.95, u);
        s.neck = mix(1.2, FRAC_PI_2 + 0.05, u);
        s.bill = mix(-0.1, FRAC_PI_2 - 0.02, u);
        s.wing = u * (0.92 + 0.08 * quiver);
        s.tail = mix(0.25, 1.0, u);
        s.rise = 0.006 * u;
    };
    let mut him = Stance::standing(HIM, 1.0, HIM_SIZE);
    pose(&mut him, up(p), (TAU * p * 3.0).sin());
    let her = if answered {
        let mut s = Stance::standing(HER, -1.0, HER_SIZE);
        let q = (p + 1.0 - 1.0 / FRAMES as f32).fract();
        let u = up(q);
        pose(&mut s, u, (TAU * q * 3.0).cos());
        s.open = u * (0.5 + 0.5 * (TAU * q * 2.0).sin().abs());
        s
    } else {
        turned(p)
    };
    (him, her)
}

/// He bows, takes up a twig, carries it to her and lays it at her feet, and bows. Answered, she bows to it.
/// The third value is the twig on the ground (from, to), when no bill holds it.
fn present(p: f32, answered: bool) -> (Stance, Stance, [f32; 4]) {
    let mut him = Stance::standing(HIM, 1.0, HIM_SIZE);
    let down = window(p, 0.0, 0.34, 0.15).max(window(p, 0.62, 0.86, 0.12));
    let carry = window(p, 0.28, 0.72, 0.1);
    him.tilt = mix(0.42, -0.15, down);
    him.neck = mix(1.25, -0.75, down) - 0.35 * carry;
    him.bill = mix(-0.15, -1.2, down);
    him.at[0] += 0.07 * window(p, 0.3, 0.95, 0.25);
    him.tail = 0.35;
    him.twig = p > 0.26 && p < 0.74;
    let twig_from = [HIM[0] + 0.1, GROUND - 0.004];
    let twig_to = [HER[0] - 0.08, GROUND - 0.004];
    let twig = if p <= 0.26 {
        [
            twig_from[0],
            twig_from[1],
            twig_from[0] + 0.055,
            twig_from[1] + 0.008,
        ]
    } else if p >= 0.74 {
        [
            twig_to[0],
            twig_to[1],
            twig_to[0] + 0.055,
            twig_to[1] + 0.008,
        ]
    } else {
        [0.0; 4]
    };
    let her = if answered {
        let mut s = Stance::standing(HER, -1.0, HER_SIZE);
        let b = window(p, 0.7, 1.0, 0.12);
        s.tilt = mix(0.42, 0.0, b);
        s.neck = mix(1.25, -0.5, b);
        s.bill = mix(-0.15, -1.0, b);
        s
    } else {
        turned(p)
    };
    (him, her, twig)
}

/// Fishing: a shoal under the sea; he and then she fly over, fold and plunge, each with its splash.
fn fish(p: f32) -> (Stance, Stance, [f32; 4]) {
    let dive = |q: f32, x0: f32, size: f32| -> (Stance, f32) {
        // 0..0.45 gliding on, 0.45..0.7 folding and falling, then under (hidden below the line)
        let mut s = Stance::standing([x0, 0.0], 1.0, size);
        s.flying = true;
        s.tail = 0.0;
        s.neck = 0.2;
        s.lift = [0.0, 0.0];
        let fall = ((q - 0.42) / 0.3).clamp(0.0, 1.0);
        let glide = q.min(0.42) / 0.42;
        s.at[0] = x0 + 0.16 * glide + 0.03 * fall;
        let y = 0.78 + 0.03 * (TAU * glide).sin() - (0.78 - WATER + 0.12) * fall * fall;
        s.at[1] = y - 0.12 * size;
        let pitch = -FRAC_PI_2 * fall.powf(0.7) * 0.95;
        s.tilt = pitch;
        s.neck = pitch + 0.1;
        s.bill = pitch;
        s.wing = if fall > 0.0 {
            mix(0.3, -0.05, fall.min(1.0))
        } else {
            0.2 + 0.65 * (TAU * glide * 2.0).sin()
        };
        let splash = if q > 0.7 { 1.0 - (q - 0.7) / 0.3 } else { 0.0 };
        (s, splash)
    };
    let (him, s1) = dive(p, 0.13, HIM_SIZE);
    let q = (p + 0.5).fract();
    let (her, s2) = dive(q, 0.30, HER_SIZE);
    let (sx, amount) = if s1 >= s2 {
        (0.13 + 0.2, s1)
    } else {
        (0.30 + 0.2, s2)
    };
    (him, her, [sx, WATER, amount, 0.0])
}

/// A strip's thirteen drawings as the press's uniform data, drawing `i`.
pub fn uniform(d: &Drawing, cell: [f32; 4], seed: f32) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(1 + SCENE_V4 + 2 * BIRD_V4);
    out.push(cell);
    let mut s = d.scene;
    s[0][3] = seed;
    out.extend_from_slice(&s);
    for b in &d.birds {
        out.extend_from_slice(&b.v);
    }
    out
}
