//! A sea otter on its back, drawn as a 1934 cartoon character is: an inked outline painted flat, a round
//! head with pie-cut eyes, arms of rubber hose, and every pose a fresh drawing (no part slides on a rig).
//! It lies along its player's half, tail at their edge and head toward the middle, its stone on its chest
//! and a shell in its paws, seen from above as from the bridge at Moss Landing.
//!
//! Units: the otter is 3 long (tail tip at 0, crown at 3) and about 1 wide; `Pen` takes them to pixels.

use crate::cel::{ellipse, Cels, Rgb, INK};
use crate::game::{Doing, Otter, Prey, DIVE_S, ROLL_S};
use std::f32::consts::{PI, TAU};
use toy_kit::seats::Seat;

/// Where an otter lies on the screen and how big: a seat's frame, its origin there (points), points a unit.
#[derive(Clone, Copy)]
pub struct Pen {
    pub seat: Seat,
    pub origin: [f64; 2],
    pub k: f64,
    pub ppp: f32,
    /// The roll: the otter's width squeezed (1 flat on its back, -1 face down).
    pub sx: f32,
}

impl Pen {
    /// A point in otter units on the screen, in pixels.
    pub fn p(&self, x: f32, y: f32) -> [f32; 2] {
        let q = [
            self.origin[0] + (x * self.sx) as f64 * self.k,
            self.origin[1] + y as f64 * self.k,
        ];
        let s = self.seat.to_screen(q);
        [s[0] as f32 * self.ppp, s[1] as f32 * self.ppp]
    }
    pub fn px(&self, units: f32) -> f32 {
        units * self.k as f32 * self.ppp
    }
    /// An outline given in units.
    pub fn all(&self, pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
        pts.iter().map(|q| self.p(q[0], q[1])).collect()
    }
    pub fn oval(&self, c: [f32; 2], r: [f32; 2], n: usize, turn: f32) -> Vec<[f32; 2]> {
        self.all(&ellipse(c, r, n, turn))
    }
}

/// The two otters' coats: the first a warm brown, the second darker and grizzled about the head, as an
/// old male's is.
pub struct Coat {
    pub fur: Rgb,
    pub back: Rgb,
    pub face: Rgb,
}

pub const COATS: [Coat; 2] = [
    Coat {
        fur: [0.66, 0.40, 0.22],
        back: [0.52, 0.31, 0.17],
        face: [0.92, 0.80, 0.62],
    },
    Coat {
        fur: [0.45, 0.28, 0.18],
        back: [0.36, 0.22, 0.14],
        face: [0.96, 0.9, 0.78],
    },
];

const STONE: Rgb = [0.62, 0.66, 0.74];
const PAW: Rgb = [0.22, 0.14, 0.10];
const MEAT: Rgb = [0.95, 0.62, 0.38];
const WHITE: Rgb = [0.97, 0.95, 0.9];

/// The body's half width at `y` (units), from the hips to the neck.
fn girth(y: f32) -> f32 {
    let u = ((y - 0.45) / 1.95).clamp(0.0, 1.0);
    // widest a little below the chest, narrowing to the neck
    0.16 + 0.36 * (PI * u.powf(0.8)).sin()
}

/// What the picture needs that the duel doesn't keep: the clock, the round's mood.
#[derive(Clone, Copy, Default)]
pub struct Mood {
    /// Seconds, for the idle wiggles (whole drawings, so they move on the drawing's step).
    pub t: f32,
    /// Won the round just played (paws up), lost it (head down), or neither.
    pub joy: bool,
    pub glum: bool,
    /// The stone is on the chest (the first switch).
    pub stone: bool,
    /// Won the whole match: the bigger bounce, the shell held higher.
    pub champ: bool,
    /// The player's own colour (its stone's tint and its score's paint).
    pub mark: Rgb,
}

pub fn draw(c: &mut Cels, pen: Pen, o: &Otter, coat: &Coat, mood: Mood) {
    if mood.joy {
        // the winner up on the surface whatever it was at, bouncing
        return body(c, bounce(pen, mood), coat, false, mood, Some(o));
    }
    if mood.glum {
        return body(c, pen, coat, false, mood, Some(o));
    }
    match o.doing {
        Doing::Diving { for_s } => return under(c, pen, coat, (for_s / DIVE_S) as f32),
        Doing::Rolling { for_s } => {
            // a roll is drawn as the cartoon draws a spin: never edge on (that read as a log), but a body
            // narrowed only a little, flipping from belly to back between drawings, with the spin's arcs
            // and a churn of water either side
            let u = (for_s / ROLL_S) as f32;
            let sx = (TAU * u).cos();
            let pen = Pen {
                sx: sx.signum() * sx.abs().max(0.7),
                ..pen
            };
            spin(c, pen, u);
            return body(c, pen, coat, sx < 0.0, mood, None);
        }
        _ => {}
    }
    body(c, pen, coat, false, mood, Some(o));
}

/// The spin's marks round a rolling otter: two arcs either side of the chest sweeping the way it turns,
/// and white churn at its sides.
fn spin(c: &mut Cels, pen: Pen, u: f32) {
    let pen = Pen { sx: 1.0, ..pen };
    for s in [-1.0f32, 1.0] {
        for (j, y0) in [1.3f32, 2.1].iter().enumerate() {
            let arc: Vec<[f32; 2]> = (0..7)
                .map(|i| {
                    let a = (i as f32 / 6.0 - 0.5) * 2.0 + 3.0 * u + j as f32;
                    pen.p(s * (0.66 + 0.06 * a.cos()), y0 + 0.28 * a.sin())
                })
                .collect();
            c.line(&arc, false, 2.4, INK, 0.9);
        }
        for k in 0..4 {
            let q = pen.p(s * (0.7 + 0.08 * k as f32), 0.9 + 0.45 * k as f32);
            c.dot(q, pen.px(0.05), WHITE, 0.85);
        }
    }
}

/// The ComiColor bounce, on the band's beat (two a second): squashed flat as it lands, stretched long and
/// lifted toward the middle as it springs, each a whole new drawing. The match's winner bounces higher.
pub fn bounce(pen: Pen, mood: Mood) -> Pen {
    let big = if mood.champ { 1.6 } else { 1.0 };
    let p = (mood.t * 2.0).fract();
    let (stretch, hop) = if p < 0.18 {
        // the squash on landing
        (-0.09 * (1.0 - p / 0.18), 0.0)
    } else {
        let u = (p - 0.18) / 0.82;
        let up = (PI * u).sin();
        (0.08 * up * (1.0 - u), up)
    };
    let s = 1.0 + stretch * big;
    Pen {
        k: pen.k * s as f64,
        sx: pen.sx / (s * s),
        origin: [
            pen.origin[0],
            pen.origin[1] + (0.12 * big * hop - 1.5 * (s - 1.0)) as f64 * pen.k,
        ],
        ..pen
    }
}

/// The otter's shadow in the water and its ripple, under everything.
pub fn wake(c: &mut Cels, pen: Pen, o: &Otter, t: f32) {
    if matches!(o.doing, Doing::Diving { .. }) {
        return;
    }
    let shade = pen.oval([0.06, 1.45], [0.62, 1.5], 28, 0.0);
    c.paint(&shade, [0.08, 0.18, 0.38], 0.4);
    // the little ripples at its sides, cycling every eight drawings, as cartoon water's do
    let u = (t * 1.5).fract();
    for s in [-1.0f32, 1.0] {
        for (j, y0) in [1.0f32, 1.75].iter().enumerate() {
            let v = (u + 0.5 * j as f32).fract();
            let x = s * (girth(*y0) + 0.1 + 0.22 * v);
            let arc: Vec<[f32; 2]> = (0..5)
                .map(|i| {
                    let a = (i as f32 / 4.0 - 0.5) * 1.6;
                    pen.p(x - s * 0.08 * (1.0 - a.cos()), y0 + 0.3 * a)
                })
                .collect();
            c.line(&arc, false, 1.6, [0.85, 0.9, 0.95], 0.75 * (1.0 - v));
        }
    }
}

fn body(c: &mut Cels, pen: Pen, coat: &Coat, face_down: bool, mood: Mood, o: Option<&Otter>) {
    let fur = if face_down { coat.back } else { coat.fur };
    // the tail, a flat paddle
    let tail = pen.all(&[
        [-0.13, 0.62],
        [-0.17, 0.3],
        [-0.12, 0.05],
        [0.0, -0.02],
        [0.12, 0.05],
        [0.17, 0.3],
        [0.13, 0.62],
    ]);
    c.shape(&tail, coat.back);
    // the hind flippers, held up out of the water, splayed
    for s in [-1.0f32, 1.0] {
        let f = pen.oval([0.3 * s, 0.62], [0.15, 0.3], 14, 0.55 * s);
        c.shape(&f, PAW);
        for toe in [-0.06f32, 0.0, 0.06] {
            let a = pen.p(0.3 * s + toe, 0.45);
            let b = pen.p(0.3 * s + toe * 1.6 + 0.12 * s, 0.78);
            c.ink(&[a, b], false, 1.0);
        }
    }
    // the body
    let mut out = Vec::with_capacity(34);
    for i in 0..=16 {
        let y = 0.45 + 1.95 * i as f32 / 16.0;
        out.push([girth(y), y]);
    }
    for i in (0..=16).rev() {
        let y = 0.45 + 1.95 * i as f32 / 16.0;
        out.push([-girth(y), y]);
    }
    let body = pen.all(&out);
    c.shape(&body, fur);
    if !face_down {
        // the paler chest
        let chest = pen.oval([0.0, 1.85], [0.3, 0.42], 18, 0.0);
        c.paint(&chest, mix(fur, coat.face, 0.45), 1.0);
    }
    head(c, pen, coat, face_down, mood, o);
    if face_down {
        return;
    }
    let Some(o) = o else {
        // rolling on its back: the paws folded on the chest
        paws_on_chest(c, pen, coat);
        return;
    };
    if mood.stone {
        stone(c, pen, o, mood.mark);
    }
    hands(c, pen, coat, o, mood);
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn head(c: &mut Cels, pen: Pen, coat: &Coat, face_down: bool, mood: Mood, o: Option<&Otter>) {
    let tilt = if mood.glum { -0.08 } else { 0.0 };
    let hy = 2.62 + tilt;
    for s in [-1.0f32, 1.0] {
        let ear = pen.oval([0.38 * s, hy + 0.3], [0.1, 0.09], 10, 0.0);
        c.shape(&ear, coat.back);
    }
    let fill = if face_down { coat.back } else { coat.face };
    let h = pen.oval([0.0, hy], [0.47, 0.43], 26, 0.0);
    c.shape(&h, fill);
    if face_down {
        return;
    }
    // the muzzle
    let m = pen.oval([0.0, hy - 0.16], [0.24, 0.15], 16, 0.0);
    c.shape(&m, WHITE);
    let nose = pen.all(&[[-0.08, hy - 0.06], [0.08, hy - 0.06], [0.0, hy - 0.15]]);
    c.shape(&nose, INK);
    // whiskers
    for s in [-1.0f32, 1.0] {
        for (i, dy) in [0.02f32, -0.04, -0.1].iter().enumerate() {
            let a = pen.p(0.12 * s, hy - 0.15 + dy * 0.5);
            let b = pen.p((0.42 + 0.03 * i as f32) * s, hy - 0.12 + dy);
            c.ink(&[a, b], false, 0.9);
        }
    }
    let chewing = o.is_some_and(|o| matches!(o.doing, Doing::Eating { .. }));
    let robbed = o.is_some_and(|o| o.robbed < 1.4);
    // the mouth: open on a bite
    let open = chewing && o.is_some_and(|o| o.chew < 0.12 || (mood.t * 6.0).fract() < 0.5);
    if mood.joy {
        // a wide grin, open, the cartoon's laugh
        let grin: Vec<[f32; 2]> = (0..=10)
            .map(|i| {
                let a = PI * i as f32 / 10.0;
                pen.p(-0.17 * a.cos(), hy - 0.2 - 0.13 * a.sin())
            })
            .collect();
        c.shape(&grin, [0.45, 0.1, 0.08]);
    } else if mood.glum {
        let a = pen.p(-0.1, hy - 0.28);
        let b = pen.p(0.0, hy - 0.22);
        let d = pen.p(0.1, hy - 0.28);
        c.ink(&[a, b, d], false, 1.4);
    } else if open {
        let mo = pen.oval([0.0, hy - 0.25], [0.08, 0.05], 10, 0.0);
        c.shape(&mo, [0.45, 0.1, 0.08]);
    } else {
        let a = pen.p(-0.08, hy - 0.24);
        let b = pen.p(0.0, hy - 0.21);
        let d = pen.p(0.08, hy - 0.24);
        c.ink(&[a, b, d], false, 1.1);
    }
    // the eyes: black ovals with a pie cut out of each
    let blink = (mood.t * 0.37).fract() < 0.04;
    for s in [-1.0f32, 1.0] {
        let ex = 0.17 * s;
        let ey = hy + 0.1;
        if mood.joy {
            // eyes squeezed shut with delight: arcs bowed up
            let arc: Vec<[f32; 2]> = (0..=6)
                .map(|i| {
                    let a = PI * i as f32 / 6.0;
                    pen.p(ex - 0.08 * a.cos(), ey - 0.03 + 0.07 * a.sin())
                })
                .collect();
            c.ink(&arc, false, 2.0);
            continue;
        }
        if blink || mood.glum {
            let a = pen.p(ex - 0.06, ey);
            let b = pen.p(ex + 0.06, ey);
            c.ink(&[a, b], false, 1.6);
            continue;
        }
        let e = pen.oval([ex, ey], [0.075, 0.105], 14, 0.0);
        c.paint(&e, INK, 1.0);
        let cut = pen.all(&[
            [ex + 0.015 * s, ey + 0.01],
            [ex + 0.05 * s, ey + 0.07],
            [ex + 0.065 * s, ey + 0.02],
        ]);
        c.paint(&cut, WHITE, 1.0);
        if robbed {
            // a cross brow over each eye
            let a = pen.p(ex - 0.08 * s, ey + 0.17);
            let b = pen.p(ex + 0.07 * s, ey + 0.11);
            c.ink(&[a, b], false, 1.8);
        }
    }
}

fn stone(c: &mut Cels, pen: Pen, o: &Otter, mark: Rgb) {
    // squashed a little by a hard blow
    let squash = 1.0 - 0.12 * o.hit;
    let s = pen.oval([0.0, 1.5], [0.3 / squash, 0.21 * squash], 18, 0.08);
    // each player's stone carries a wash of their colour, the colour of their score
    c.shape(&s, mix(STONE, mark, 0.45));
    let a = pen.p(-0.12, 1.47);
    let b = pen.p(0.02, 1.55);
    c.ink(&[a, b], false, 0.8);
    let a = pen.p(0.1, 1.42);
    let b = pen.p(0.18, 1.5);
    c.ink(&[a, b], false, 0.8);
    if o.hit > 0.55 {
        // the knock: strokes out from the stone, and chips flying
        for k in 0..7 {
            let ang = PI * (0.1 + 0.8 * k as f32 / 6.0) + PI;
            let (x, y) = (ang.cos(), ang.sin());
            let r0 = 0.38;
            let r1 = 0.38 + 0.25 * o.hit;
            let a = pen.p(x * r0, 1.5 + y * r0 * 0.75);
            let b = pen.p(x * r1, 1.5 + y * r1 * 0.75);
            c.ink(&[a, b], false, 1.4);
        }
        for k in 0..3 {
            let s = [-1.0f32, 0.3, 1.0][k];
            let q = pen.p(0.45 * s, 1.35 - 0.12 * k as f32 + 0.3 * (1.0 - o.hit));
            c.dot(q, pen.px(0.035), STONE, 1.0);
        }
    }
}

fn paws_on_chest(c: &mut Cels, pen: Pen, coat: &Coat) {
    for s in [-1.0f32, 1.0] {
        let a = pen.p(0.36 * s, 2.15);
        let b = pen.p(0.12 * s, 1.75);
        hose(c, pen, &[a, b], coat.fur);
        c.shape(&pen.oval([0.1 * s, 1.72], [0.09, 0.08], 10, 0.0), PAW);
    }
}

/// A rubber-hose arm: an even tube of fur with its ink either side.
fn hose(c: &mut Cels, pen: Pen, pts: &[[f32; 2]], fur: Rgb) {
    let w = pen.px(0.15) / pen.ppp;
    c.line(pts, false, w + 2.0 * c.ink_pt, INK, 1.0);
    c.line(pts, false, w, fur, 1.0);
}

fn hands(c: &mut Cels, pen: Pen, coat: &Coat, o: &Otter, mood: Mood) {
    if let Some(r) = o.reach {
        // one paw stays on the chest with the otter's own shell; the other is out (scene.rs draws it)
        let _ = r;
        shell_at(c, pen, o.prey, [0.0, 1.72], 0.0, 1.0, o.opened());
        paws_on_chest(c, pen, coat);
        return;
    }
    if mood.joy {
        // the prize held up to the sky (toward the camera above: bigger), open and full, in both paws
        let (at, scale) = if mood.champ {
            ([0.0, 1.9], 1.9)
        } else {
            ([0.0, 1.85], 1.6)
        };
        let sh = pen.oval([0.1, 1.72], [0.36, 0.2], 16, 0.0);
        c.paint(&sh, [0.1, 0.06, 0.04], 0.35);
        shell_at(c, pen, o.prey, at, 2.0, scale, 0.0);
        grip(c, pen, coat, [at[0], at[1] + 0.1], scale * 1.25);
        return;
    }
    if mood.glum {
        // empty paws folded: nothing to show
        paws_on_chest(c, pen, coat);
        return;
    }
    let (at, scale, open) = match o.doing {
        Doing::Eating { bites, stolen } => {
            let left = 1.0 - bites as f32 / crate::game::BITES as f32;
            let prey = if stolen { Prey::Gaper } else { o.prey };
            let at = [0.0, 2.2];
            shell_at(c, pen, prey, at, 1.0, 1.0, 1.0 + left);
            grip(c, pen, coat, at, 1.0);
            return;
        }
        _ => {
            let lift = o.lift();
            ([0.0, 1.7 + 0.42 * lift], 1.0 + 0.4 * lift, o.opened())
        }
    };
    // the shell's shadow on the chest grows as it comes up
    let lift = (scale - 1.0) / 0.4;
    if lift > 0.05 {
        let sh = pen.oval([0.06, at[1] - 0.12 - 0.1 * lift], [0.2, 0.12], 14, 0.0);
        c.paint(&sh, [0.1, 0.06, 0.04], 0.35);
    }
    shell_at(c, pen, o.prey, at, 0.0, scale, open);
    grip(c, pen, coat, at, scale);
}

/// The two paws holding a shell at `at`.
fn grip(c: &mut Cels, pen: Pen, coat: &Coat, at: [f32; 2], scale: f32) {
    for s in [-1.0f32, 1.0] {
        let paw = [at[0] + 0.27 * s * scale, at[1] - 0.02];
        let a = pen.p(0.36 * s, 2.15);
        let m = pen.p(0.42 * s, (2.15 + paw[1]) * 0.5);
        let b = pen.p(paw[0], paw[1]);
        hose(c, pen, &[a, m, b], coat.fur);
        c.shape(&pen.oval(paw, [0.09 * scale, 0.085 * scale], 10, 0.0), PAW);
    }
}

/// A clam's outline about `c`: an oval drawn to a beak at the hinge (toward +y, the otter's head), turned.
fn clam(pen: Pen, c: [f32; 2], r: [f32; 2], turn: f32, beak: f32) -> Vec<[f32; 2]> {
    let (sn, co) = turn.sin_cos();
    (0..20)
        .map(|i| {
            let a = TAU * i as f32 / 20.0;
            let (mut x, y) = (a.cos(), a.sin());
            if y > 0.0 {
                x *= 1.0 - beak * y * y;
            }
            let (x, y) = (x * r[0], y * r[1] * (1.0 + 0.25 * beak * y.max(0.0)));
            pen.p(c[0] + co * x - sn * y, c[1] + sn * x + co * y)
        })
        .collect()
}

/// A shell at `at` (units), `gape` 0 shut to 1 split open (above 1: open and full), `cracked` how far its
/// blows have got (lines across it).
pub fn shell_at(
    c: &mut Cels,
    pen: Pen,
    prey: Prey,
    at: [f32; 2],
    gape: f32,
    scale: f32,
    cracked: f32,
) {
    let (r, col) = match prey {
        Prey::Mussel => ([0.27, 0.14], [0.14, 0.16, 0.32]),
        Prey::Gaper => ([0.28, 0.2], [0.96, 0.9, 0.78]),
        Prey::Butter => ([0.25, 0.22], [0.8, 0.74, 0.66]),
    };
    let r = [r[0] * scale, r[1] * scale];
    if gape > 0.5 {
        // two valves fanned apart with the meat on them
        let full = (gape - 1.0).clamp(0.0, 1.0);
        for s in [-1.0f32, 1.0] {
            let cx = at[0] + s * r[0] * 0.75;
            let v = clam(pen, [cx, at[1]], [r[0] * 0.8, r[1]], s * 0.5, 0.5);
            c.shape(&v, col);
            if full > 0.0 {
                let m = pen.oval(
                    [cx, at[1]],
                    [r[0] * 0.55 * full.sqrt(), r[1] * 0.6],
                    12,
                    s * 0.35,
                );
                c.shape(&m, MEAT);
            }
        }
        return;
    }
    let beak = if prey == Prey::Mussel { 0.85 } else { 0.5 };
    let s = clam(pen, at, r, 0.0, beak);
    c.shape(&s, col);
    // growth lines
    let line = if prey == Prey::Mussel {
        [0.5, 0.55, 0.7]
    } else {
        mix(col, INK, 0.45)
    };
    for k in 1..3 {
        let f = 0.33 * k as f32;
        let mut arc = Vec::with_capacity(9);
        for i in 0..=8 {
            let a = PI * (0.15 + 0.7 * i as f32 / 8.0);
            arc.push(pen.p(
                at[0] + r[0] * f * 1.6 * a.cos(),
                at[1] - r[1] + r[1] * f * 2.0 * a.sin(),
            ));
        }
        c.line(&arc, false, 0.9, line, 0.8);
    }
    if cracked > 0.2 {
        // a crack zigzagging across, longer as the blows add up
        let n = (2.0 + 5.0 * cracked) as usize;
        let mut z = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let u = i as f32 / 7.0;
            let y = at[1] + if i % 2 == 0 { 0.03 } else { -0.03 } * scale;
            z.push(pen.p(at[0] - r[0] * 0.9 + 1.8 * r[0] * u, y));
        }
        c.ink(&z, false, 1.3);
    }
}

/// Under the water: the otter seen through it, face down, a clear shape a shade deeper with each moment
/// down and paler again coming up, its outline in the water's own deep blue; bubbles over it, and a splash
/// where it breaks the surface again.
fn under(c: &mut Cels, pen: Pen, coat: &Coat, u: f32) {
    let deep = (PI * u.clamp(0.0, 1.0)).sin();
    let pen = Pen {
        k: pen.k * (1.0 - 0.12 * deep) as f64,
        origin: [pen.origin[0], pen.origin[1] + 0.18 * deep as f64 * pen.k],
        ..pen
    };
    // seen through the water: mostly the water's own deeper blue, a hint of the coat's brown in it (a grey
    // mix of the two read as a ghost), its outline in the deep channel's blue
    let veil: Rgb = [0.2, 0.4, 0.66];
    let fur = mix(coat.fur, veil, 0.68 + 0.14 * deep);
    let line: Rgb = [0.06, 0.14, 0.32];
    let w = c.ink_pt;
    let fill_line = |c: &mut Cels, pts: &[[f32; 2]], col: Rgb| {
        c.paint(pts, col, 1.0);
        c.line(pts, true, w, line, 0.9);
    };
    let tail = pen.all(&[
        [-0.13, 0.62],
        [-0.17, 0.3],
        [-0.12, 0.05],
        [0.0, -0.02],
        [0.12, 0.05],
        [0.17, 0.3],
        [0.13, 0.62],
    ]);
    fill_line(c, &tail, fur);
    for s in [-1.0f32, 1.0] {
        let f = pen.oval([0.3 * s, 0.62], [0.15, 0.3], 14, 0.55 * s);
        fill_line(c, &f, mix(PAW, veil, 0.6 + 0.2 * deep));
    }
    let mut out = Vec::with_capacity(34);
    for i in 0..=16 {
        let y = 0.45 + 1.95 * i as f32 / 16.0;
        out.push([girth(y), y]);
    }
    for i in (0..=16).rev() {
        let y = 0.45 + 1.95 * i as f32 / 16.0;
        out.push([-girth(y), y]);
    }
    fill_line(c, &pen.all(&out), fur);
    for s in [-1.0f32, 1.0] {
        let ear = pen.oval([0.38 * s, 2.92], [0.1, 0.09], 10, 0.0);
        fill_line(c, &ear, fur);
    }
    fill_line(c, &pen.oval([0.0, 2.62], [0.47, 0.43], 26, 0.0), fur);
    // the water's surface over it: long painted highlights running right across the otter and out past
    // it, as cartoon water's are, so it reads as under the water and not as a shadow on it
    for (j, y) in [0.35f32, 0.95, 1.55, 2.15, 2.75].iter().enumerate() {
        let arc: Vec<[f32; 2]> = (0..11)
            .map(|i| {
                let x = (i as f32 / 10.0 - 0.5) * 1.5;
                pen.p(x, y + 0.06 * (x * 5.0 + u * 9.0 + j as f32 * 1.7).sin())
            })
            .collect();
        c.line(&arc, false, 2.0, [0.88, 0.93, 0.98], 0.85);
    }
    // bubbles
    for k in 0..5 {
        let ph = (u * 2.5 + k as f32 * 0.21).fract();
        let q = pen.p(0.25 * ((k * 37 % 7) as f32 / 3.5 - 1.0), 1.6 + 1.2 * ph);
        let r = pen.px(0.04 + 0.03 * ph);
        let ring = crate::cel::ellipse(q, [r, r], 10, 0.0);
        c.line(&ring, true, 1.1, [0.85, 0.9, 0.86], 0.8 * (1.0 - ph));
    }
    if u > 0.75 {
        // coming up: a splash of strokes out from where the head breaks the surface
        let v = (u - 0.75) / 0.25;
        for k in 0..9 {
            let a = TAU * k as f32 / 9.0 + 0.3;
            let (x, y) = (a.cos(), a.sin());
            let r0 = 0.5 + 0.2 * v;
            let r1 = r0 + 0.18;
            let a0 = pen.p(x * r0, 2.62 + y * r0);
            let b = pen.p(x * r1, 2.62 + y * r1);
            c.line(&[a0, b], false, 2.0, WHITE, 0.9 * (1.0 - v * 0.5));
        }
    }
}
