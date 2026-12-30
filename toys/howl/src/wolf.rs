//! A wolf in wax, painted as the film's figures are: blocked in dark with a loaded brush (bone black and
//! burnt umber), the half-light scumbled over it dry, the moonlight laid on last in thick cream along the
//! edges it catches, and the fur scraped into the wax with the brush's handle. Its shape is a wolf's, not
//! a dog's or a horse's: long legs under a deep chest, the high shoulders, a thick ruff, a long muzzle, and
//! a heavy tail hung low; howling, it throws its head back, ears laid flat, and opens its jaw.

use crate::layout::{CREAM, HALF, UMBER};
use crate::scene::{dab, mix3, stroke};
use crate::wax::Strokes;

/// A wolf's colouring: its player's pigment (on its back, its ruff and in its light), or none for the
/// place's own and the pack across, whose light is the moon's cream.
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub pigment: Option<[f32; 3]>,
    /// how much of the light (the moon on it), 0..1
    pub light: f32,
}

/// How it stands: its head from level (0) to thrown back in a howl (1), its legs' swing while it walks,
/// and which way it faces (1 right, -1 left).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub lift: f32,
    pub gait: f32,
    pub face: f32,
}

/// The brush on one figure: its strokes in the figure's own units (`len` long, from its feet).
struct Pen<'a> {
    s: &'a mut Strokes,
    foot: [f32; 2],
    len: f32,
    face: f32,
    seed: f32,
    alpha: f32,
}

impl Pen<'_> {
    fn p(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.foot[0] + q[0] * self.len * self.face,
            self.foot[1] + q[1] * self.len,
        ]
    }

    /// A stroke from `a` to `b` (the figure's units) `w` wide, of `c`, with `al` of wax.
    #[allow(clippy::too_many_arguments)] // (a stroke's every word)
    fn at(&mut self, a: [f32; 2], b: [f32; 2], w: f32, c: [f32; 3], al: f32, ds: f32, grain: f32) {
        let (a, b) = (self.p(a), self.p(b));
        let ridge = 0.35 + 0.5 * grain;
        dab(
            &mut self.s.paint,
            a,
            b,
            w * self.len,
            c,
            al * self.alpha,
            self.seed + ds,
            grain,
            ridge,
        );
    }

    /// A line scraped into the wax.
    fn scrape(&mut self, a: [f32; 2], b: [f32; 2], w: f32, depth: f32, ds: f32) {
        let (a, b) = (self.p(a), self.p(b));
        let r = (w * self.len).max(0.7);
        stroke(
            &mut self.s.scrape,
            a,
            b,
            r,
            [-1.0; 3],
            depth * self.alpha,
            self.seed + ds,
            0.3,
        );
    }
}

fn add(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

fn lerp2(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

/// The head's frame: where the skull sits, which way the muzzle points and which way is up from it.
struct Head {
    base: [f32; 2],
    dir: [f32; 2],
    up: [f32; 2],
}

impl Head {
    fn new(lift: f32) -> Head {
        // (resting, the head is carried low, the skull at the shoulder's height and the nose a little down,
        // as a wolf stands; howling, it is thrown back over the shoulders)
        let base = lerp2([0.37, -0.525], [0.32, -0.76], lift);
        let ang = (-28.0 + 86.0 * lift).to_radians();
        let dir = [ang.cos(), -ang.sin()];
        Head {
            base,
            dir,
            up: [dir[1], -dir[0]],
        }
    }

    /// `k` along the muzzle and `u` up from it.
    fn at(&self, k: f32, u: f32) -> [f32; 2] {
        add(add(self.base, self.dir, k), self.up, u)
    }
}

/// Paints a wolf on `foot`, `len` long; gives where its muzzle is (screen px).
#[allow(clippy::too_many_arguments)] // (a figure's every word)
pub fn wolf(
    s: &mut Strokes,
    foot: [f32; 2],
    len: f32,
    pose: Pose,
    coat: Coat,
    alpha: f32,
    seed: f32,
) -> [f32; 2] {
    let mut pen = Pen {
        s,
        foot,
        len,
        face: if pose.face < 0.0 { -1.0 } else { 1.0 },
        seed,
        alpha: alpha.clamp(0.0, 1.0),
    };
    let lift = pose.lift.clamp(0.0, 1.0);
    let head = Head::new(lift);
    let sw = 0.05 * pose.gait.sin();
    block_in(&mut pen, &head, sw);
    half_light(&mut pen, &head, coat);
    moonlight(&mut pen, &head, coat);
    fur(&mut pen, &head, lift);
    pen.p(head.at(MUZZLE + 0.01, -0.012))
}

/// The muzzle's length from the skull's back (figure units): short and blunt, a wolf's, not a horse's.
const MUZZLE: f32 = 0.175;

/// The dark mass: far legs, tail, body, near legs, ruff and head, in bone black and umber.
fn block_in(pen: &mut Pen, h: &Head, sw: f32) {
    let far = mix3(UMBER, [0.0; 3], 0.4);
    legs(pen, far, -0.045, sw);
    // the tail, thick and hung low, a brush of fur at its tip
    let tail = [
        ([-0.37, -0.57], 0.055),
        ([-0.47, -0.535], 0.075),
        ([-0.555, -0.45], 0.088),
        ([-0.595, -0.34], 0.082),
        ([-0.60, -0.25], 0.05),
    ];
    for (i, w) in tail.windows(2).enumerate() {
        pen.at(
            w[0].0,
            w[1].0,
            w[0].1,
            UMBER,
            1.25,
            0.3 + i as f32 * 0.1,
            0.6,
        );
    }
    // haunch, barrel and the deep chest, the belly tucked up behind it
    pen.at([-0.31, -0.50], [-0.18, -0.50], 0.115, UMBER, 1.3, 1.0, 0.5);
    pen.at([-0.20, -0.49], [0.10, -0.50], 0.12, UMBER, 1.3, 1.1, 0.5);
    pen.at([0.10, -0.50], [0.24, -0.44], 0.15, UMBER, 1.3, 1.2, 0.5);
    pen.at([0.10, -0.42], [0.24, -0.40], 0.07, UMBER, 1.2, 1.25, 0.6);
    pen.at([-0.18, -0.45], [0.06, -0.41], 0.055, UMBER, 1.2, 1.3, 0.6);
    legs(pen, UMBER, 0.0, -sw);
    // the neck under its ruff, the ruff standing out round it
    pen.at(
        [0.13, -0.56],
        h.at(-0.02, -0.01),
        0.15,
        UMBER,
        1.3,
        1.4,
        0.7,
    );
    for i in 0..7 {
        let k = i as f32 / 6.0;
        let from = lerp2([0.06, -0.62], h.at(-0.06, 0.02), k);
        let tuft = add(add(from, h.up, 0.06 - 0.03 * k), h.dir, -0.10);
        pen.at(from, tuft, 0.05, UMBER, 1.1, 1.5 + k, 0.9);
    }
    // the throat's ruff under the jaw, hanging in a bib, and the cheeks' fur standing out behind it
    pen.at(h.at(0.0, -0.06), [0.30, -0.49], 0.11, UMBER, 1.2, 1.8, 0.8);
    pen.at(
        h.at(-0.03, -0.03),
        h.at(-0.06, -0.09),
        0.07,
        UMBER,
        1.1,
        1.85,
        0.9,
    );
    head(pen, h);
}

/// The head: the skull, the short muzzle tapering to its nose, the jaw and the ears.
fn head(pen: &mut Pen, h: &Head) {
    // the skull, the short muzzle tapering to its nose, the jaw
    pen.at(
        h.at(-0.02, 0.0),
        h.at(0.06, -0.004),
        0.085,
        UMBER,
        1.3,
        2.0,
        0.5,
    );
    pen.at(
        h.at(0.06, -0.008),
        h.at(0.13, -0.014),
        0.05,
        UMBER,
        1.3,
        2.1,
        0.4,
    );
    pen.at(
        h.at(0.13, -0.014),
        h.at(MUZZLE, -0.016),
        0.034,
        UMBER,
        1.3,
        2.2,
        0.3,
    );
    let open = (h.dir[1] < -0.5) as u8 as f32;
    pen.at(
        h.at(0.05, -0.04),
        h.at(0.14, -0.05 - 0.04 * open),
        0.024,
        UMBER,
        1.2,
        2.3,
        0.4,
    );
    // the ears, short and pointed: pricked when it listens, laid back when it howls
    let back = -h.dir[1].min(0.0);
    let tip = lerp2(h.at(-0.01, 0.14), h.at(-0.10, 0.08), back);
    pen.at(h.at(0.0, 0.045), tip, 0.032, UMBER, 1.2, 2.4, 0.3);
    pen.at(
        h.at(-0.035, 0.045),
        add(tip, h.dir, -0.03),
        0.026,
        UMBER,
        1.2,
        2.45,
        0.3,
    );
}

/// The legs of one side (`dx` along, `c` their colour), the hind and the fore, swung by `sw`.
fn legs(pen: &mut Pen, c: [f32; 3], dx: f32, sw: f32) {
    let hip = [-0.28 + dx, -0.47];
    let stifle = [-0.19 + dx, -0.29];
    let hock = [-0.32 + dx + sw, -0.13];
    let hpaw = [-0.29 + dx + 1.4 * sw, -0.012];
    pen.at(hip, stifle, 0.075, c, 1.3, 0.1 + dx, 0.5);
    pen.at(stifle, hock, 0.04, c, 1.3, 0.2 + dx, 0.4);
    pen.at(hock, hpaw, 0.026, c, 1.3, 0.25 + dx, 0.3);
    pen.at(
        hpaw,
        [hpaw[0] + 0.055, -0.01],
        0.026,
        c,
        1.2,
        0.27 + dx,
        0.3,
    );
    let sh = [0.21 + dx, -0.44];
    let elbow = [0.22 + dx, -0.28];
    let wrist = [0.21 + dx - sw, -0.07];
    pen.at(sh, elbow, 0.062, c, 1.3, 0.3 + dx, 0.5);
    pen.at(elbow, wrist, 0.028, c, 1.3, 0.4 + dx, 0.3);
    pen.at(
        wrist,
        [wrist[0] + 0.055, -0.012],
        0.027,
        c,
        1.2,
        0.45 + dx,
        0.3,
    );
}

/// The half-light, scumbled dry over the dark: raw umber, and the player's pigment on its back and ruff.
fn half_light(pen: &mut Pen, h: &Head, coat: Coat) {
    let mid = match coat.pigment {
        Some(p) => mix3(p, UMBER, 0.4),
        None => HALF,
    };
    let a = if coat.pigment.is_some() { 0.9 } else { 0.7 };
    // the moon's side of the haunch and the shoulder, broad and dry
    pen.at([-0.30, -0.54], [-0.24, -0.44], 0.06, mid, a * 0.7, 2.8, 1.0);
    pen.at([0.18, -0.55], [0.22, -0.42], 0.06, mid, a * 0.7, 2.9, 1.0);
    pen.at([-0.30, -0.56], [0.12, -0.58], 0.07, mid, a, 3.0, 1.0);
    pen.at([0.12, -0.60], h.at(-0.03, 0.02), 0.075, mid, a, 3.1, 1.0);
    pen.at([-0.50, -0.51], [-0.59, -0.32], 0.05, mid, a * 0.8, 3.2, 1.0);
    pen.at([0.27, -0.55], [0.29, -0.42], 0.05, mid, a * 0.7, 3.3, 1.0);
    pen.at(
        h.at(0.0, 0.025),
        h.at(0.13, 0.012),
        0.035,
        mid,
        a * 0.8,
        3.4,
        1.0,
    );
    // the pale cheeks, muzzle and throat of an eastern wolf, which set the head off from the dark ruff
    let pale = mix3(mid, CREAM, 0.45);
    pen.at(
        h.at(0.0, -0.03),
        h.at(0.12, -0.03),
        0.03,
        pale,
        a * 0.85,
        3.5,
        1.0,
    );
    pen.at(
        h.at(-0.01, -0.07),
        [0.29, -0.50],
        0.04,
        pale,
        a * 0.55,
        3.6,
        1.0,
    );
}

/// The moon on it, laid last in thick cream along every edge facing up and toward the moon.
fn moonlight(pen: &mut Pen, h: &Head, coat: Coat) {
    let lit = match coat.pigment {
        Some(p) => mix3(p, CREAM, 0.5),
        None => CREAM,
    };
    let a = (0.75 + 0.5 * coat.light).min(1.25);
    let back = [
        [-0.40, -0.585],
        [-0.28, -0.615],
        [-0.08, -0.615],
        [0.10, -0.645],
    ];
    for (i, w) in back.windows(2).enumerate() {
        pen.at(w[0], w[1], 0.022, lit, a, 4.0 + i as f32 * 0.1, 1.0);
    }
    // the ruff's crest, lit where it stands over the shoulders; the head below it lit on its own
    pen.at(
        [0.10, -0.655],
        lerp2([0.10, -0.655], h.at(-0.06, 0.06), 0.55),
        0.024,
        lit,
        a,
        4.4,
        1.0,
    );
    pen.at(
        h.at(-0.02, 0.10),
        h.at(0.0, 0.05),
        0.014,
        lit,
        a * 0.8,
        4.45,
        0.8,
    );
    pen.at(
        h.at(-0.03, 0.05),
        h.at(0.05, 0.035),
        0.016,
        lit,
        a,
        4.5,
        0.9,
    );
    // (the nose's bridge only touched, so the head doesn't read as striped)
    pen.at(
        h.at(0.11, 0.018),
        h.at(MUZZLE - 0.01, 0.006),
        0.008,
        lit,
        a * 0.6,
        4.6,
        0.8,
    );
    // the chest's front and the forelegs' fronts
    pen.at([0.32, -0.50], [0.30, -0.44], 0.014, lit, a * 0.45, 4.7, 1.0);
    // the tail's top
    pen.at(
        [-0.42, -0.575],
        [-0.56, -0.48],
        0.022,
        lit,
        a * 0.7,
        4.9,
        1.0,
    );
}

/// The fur scraped in with the brush's handle: the ruff's long hair, the flank's, and a howling wolf's
/// open mouth.
fn fur(pen: &mut Pen, h: &Head, lift: f32) {
    for i in 0..7 {
        let k = i as f32 / 6.0;
        let from = lerp2([0.12, -0.60], h.at(-0.04, 0.0), k);
        let to = add(add(from, h.dir, -0.07), h.up, -0.05);
        pen.scrape(from, to, 0.006, 0.7, 6.0 + k);
    }
    for i in 0..5 {
        let x = -0.26 + 0.09 * i as f32;
        pen.scrape([x, -0.57], [x - 0.05, -0.47], 0.005, 0.55, 7.0 + i as f32);
    }
    pen.scrape([-0.57, -0.42], [-0.61, -0.27], 0.006, 0.5, 8.0);
    // the tail's long guard hairs
    pen.scrape([-0.53, -0.48], [-0.58, -0.27], 0.006, 0.5, 8.3);
    if lift > 0.45 {
        pen.scrape(
            h.at(0.07, -0.028),
            h.at(0.14, -0.04 - 0.02 * lift),
            0.008,
            lift,
            9.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_howling_wolf_points_its_muzzle_up() {
        let mut s = Strokes::new();
        let coat = Coat {
            pigment: None,
            light: 1.0,
        };
        let level = Pose {
            lift: 0.0,
            gait: 0.0,
            face: 1.0,
        };
        let howl = Pose { lift: 1.0, ..level };
        let a = wolf(&mut s, [500.0, 500.0], 100.0, level, coat, 1.0, 1.0);
        let b = wolf(&mut s, [500.0, 500.0], 100.0, howl, coat, 1.0, 1.0);
        assert!(b[1] < a[1] - 20.0, "{a:?} {b:?}");
        assert!(!s.paint.is_empty() && !s.scrape.is_empty());
        let left = wolf(
            &mut s,
            [500.0, 500.0],
            100.0,
            Pose { face: -1.0, ..howl },
            coat,
            1.0,
            1.0,
        );
        assert!(left[0] < 500.0 && b[0] > 500.0);
    }
}
