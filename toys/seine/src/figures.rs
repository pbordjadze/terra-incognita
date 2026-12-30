//! The people, as a coastal sign painter paints them on a poster: each limb a stroke of the flat brush,
//! its dark side laid over it, a contour round it in black, and a dab of hot light on the shoulder and the
//! calf. A hauler leans back on the rope with both hands on it; the caller faces the lines and raises his arm
//! on the call.

use crate::brush::Brush;
use crate::lay::Lay;

/// Skin, its shadow taken by the brush's form, its light dabbed on.
pub const SKIN: [f32; 4] = [0.50, 0.28, 0.16, 1.0];
pub const SKIN_LIGHT: [f32; 4] = [0.97, 0.64, 0.36, 0.95];
/// The players' colours, by seat, the same on every phone: vermilion, cobalt, chrome yellow, emerald.
pub const SEAT: [[f32; 4]; 4] = [
    [0.90, 0.16, 0.08, 1.0],
    [0.10, 0.30, 0.86, 1.0],
    [0.98, 0.80, 0.08, 1.0],
    [0.06, 0.62, 0.30, 1.0],
];
/// The crew's cloths: faded wrappers and shorts.
pub const CLOTH: [[f32; 4]; 5] = [
    [0.92, 0.90, 0.82, 1.0],
    [0.55, 0.22, 0.16, 1.0],
    [0.20, 0.22, 0.40, 1.0],
    [0.62, 0.52, 0.30, 1.0],
    [0.30, 0.40, 0.32, 1.0],
];

/// One hauler's pose, in the world (metres: x across, z out to sea, up from the sand), drawn through the
/// beach's perspective so a man leaning back on a rope that runs away from you is seen as one would see him.
#[derive(Clone, Copy, Debug)]
pub struct Hauler {
    pub lay: Lay,
    /// where he stands (m)
    pub x: f32,
    pub z: f32,
    /// toward the sea along the rope, on the sand (a unit, x and z)
    pub fwd: [f32; 2],
    /// how far back he leans on the rope (0 standing, 1 hauling hard; below 0 pulled forward)
    pub lean: f32,
    /// where in his step (0..1)
    pub step: f32,
    /// a wrapper (crew) or a singlet and cap in a player's colour
    pub cloth: [f32; 4],
    pub player: bool,
    /// how solid (0 gone .. 1): a leaving friend fades, an arriving one comes in
    pub alpha: f32,
    /// a hand raised (a leaving friend waving), 0..1
    pub wave: f32,
    /// his hands on the rope (0: he has let go)
    pub holding: f32,
}

/// A point of his body in his own upright frame (m): forward toward the sea, up from the sand, and a little
/// across (near side positive) to part the near limbs from the far.
type P3 = [f32; 3];

fn a3(a: P3, b: P3, k: f32) -> P3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn n3(v: P3) -> P3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-5);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn mix3(a: P3, b: P3, k: f32) -> P3 {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

fn alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// His joints, [near, far] where there are two.
struct Joints {
    head: P3,
    sh: [P3; 2],
    hip: [P3; 2],
    knee: [P3; 2],
    foot: [P3; 2],
    hand: [P3; 2],
    elbow: [P3; 2],
    axis: P3,
}

impl Hauler {
    /// Which way he faces on the screen: toward the middle, where the rope runs to the sea.
    fn facing(&self) -> f32 {
        if self.fwd[0] >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// A screen point of a point of his body: drawn upright in profile at his place, as a poster painter
    /// draws a figure, whatever the beach's perspective does to the ground.
    pub fn px(&self, p: P3) -> [f32; 2] {
        let f = self.foot_px();
        let m = self.m();
        [
            f[0] + (p[0] * self.facing() + p[2] * 0.35) * m,
            f[1] - (p[1] - p[2] * 0.25) * m,
        ]
    }

    /// Pixels a metre where he stands.
    pub fn m(&self) -> f32 {
        self.lay.m(self.z)
    }

    pub fn foot_px(&self) -> [f32; 2] {
        self.lay.at(self.x, self.z)
    }

    /// His hands, on the screen (the one nearer the sea).
    pub fn hands(&self) -> [f32; 2] {
        self.px(self.joints().hand[0])
    }

    /// The rope's way to the sea from his hands, on the screen (a unit): toward where it comes out of the
    /// water.
    pub fn rope_dir(&self) -> [f32; 2] {
        let a = self.hands();
        let side = if self.x < 0.0 { -1.0 } else { 1.0 };
        let b = self.lay.up(side * crate::lay::ROPE_X, 0.0, 0.3);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-5);
        [d[0] / l, d[1] / l]
    }

    fn joints(&self) -> Joints {
        let f: P3 = [1.0, 0.0, 0.0];
        let up: P3 = [0.0, 1.0, 0.0];
        let side: P3 = [0.0, 0.0, 1.0];
        let lean = self.lean.clamp(-0.4, 1.0);
        let tilt = 0.12 + 0.5 * lean;
        let axis = n3(a3(up, f, -tilt));
        let pelvis: P3 = [-0.16 * lean, 0.9 - 0.08 * lean.max(0.0), 0.0];
        let chest = a3(pelvis, axis, 0.56);
        let s = (self.step * std::f32::consts::TAU).sin();
        let feet = [
            a3([0.36 + 0.06 * s, 0.0, 0.0], side, 0.08),
            a3([-0.34 + 0.06 * s, 0.0, 0.0], side, -0.08),
        ];
        let hip = [a3(pelvis, side, 0.08), a3(pelvis, side, -0.08)];
        let knee = [0, 1].map(|k| {
            a3(
                mix3(hip[k], feet[k], 0.5),
                f,
                0.06 + 0.1 * lean.max(0.0) * (1.0 - k as f32 * 0.6),
            )
        });
        let sh = [a3(chest, side, 0.14), a3(chest, side, -0.14)];
        // both hands on the rope in front of him, at the waist, one ahead of the other
        let grip0 = [0.42 + 0.1 * (1.0 - lean), 1.0 - 0.05 * lean, 0.04];
        let grips = [grip0, a3(grip0, f, -0.22)];
        let free = [0, 1].map(|k| a3(a3(sh[k], up, -0.62), f, 0.05));
        let held = self.holding.clamp(0.0, 1.0);
        let mut hand = [0, 1].map(|k| mix3(free[k], grips[k], held));
        let wave = self.wave.clamp(0.0, 1.0);
        if wave > 0.0 {
            let w = (wave * 9.0).sin() * 0.12;
            let raised = a3(a3(sh[0], up, 0.6), f, 0.15 + w);
            hand[0] = mix3(hand[0], raised, wave);
        }
        let elbow = [0, 1].map(|k| a3(mix3(sh[k], hand[k], 0.5), up, -0.07));
        Joints {
            head: a3(a3(chest, axis, 0.27), f, 0.04),
            sh,
            hip,
            knee,
            foot: feet,
            hand,
            elbow,
            axis,
        }
    }

    pub fn paint(&self, b: &mut Brush) {
        let a = self.alpha.clamp(0.0, 1.0);
        if a < 0.01 {
            return;
        }
        let m = self.m();
        let ink = (m * 0.03).max(0.8);
        let j = self.joints();
        let p = |q: P3| self.px(q);
        // his shadow on the sand, laid first, falling away from the sun
        let foot = self.foot_px();
        let back = -self.facing();
        b.flat(
            [foot[0] + back * 0.9 * m, foot[1] + 0.12 * m],
            [foot[0] - back * 0.45 * m, foot[1]],
            [0.2 * m, 0.12 * m],
            [0.30, 0.16, 0.08, 0.35 * a],
            0.5,
        );
        let skin = alpha(SKIN, a);
        let near = 0;
        self.far_limbs(b, &j, m, ink, a);
        // the near leg, its calf lit
        b.form(
            p(j.hip[near]),
            p(j.knee[near]),
            [0.12 * m, 0.1 * m],
            skin,
            ink,
        );
        b.form(
            p(j.knee[near]),
            p(j.foot[near]),
            [0.095 * m, 0.07 * m],
            skin,
            ink,
        );
        let calf = mix3(j.knee[near], j.foot[near], 0.3);
        b.dab(
            p(calf),
            p(mix3(j.knee[near], j.foot[near], 0.6)),
            0.022 * m,
            alpha(SKIN_LIGHT, a * 0.85),
        );
        // the back and shoulders: bare, or a player's singlet
        let mid_hip = mix3(j.hip[0], j.hip[1], 0.5);
        let mid_sh = mix3(j.sh[0], j.sh[1], 0.5);
        let body = if self.player {
            alpha(self.cloth, a)
        } else {
            skin
        };
        b.form(p(mid_hip), p(mid_sh), [0.15 * m, 0.2 * m], body, ink);
        b.form(p(j.sh[0]), p(j.sh[1]), [0.1 * m, 0.1 * m], body, ink);
        // the wrapper (or shorts) at the hips
        let wrap = if self.player {
            alpha([0.12, 0.10, 0.09, 1.0], a)
        } else {
            alpha(self.cloth, a)
        };
        b.form(
            p(a3(mid_hip, j.axis, 0.04)),
            p(a3(mid_hip, [0.0, 1.0, 0.0], -0.2)),
            [0.16 * m, 0.14 * m],
            wrap,
            ink,
        );
        // the head, and a player's cap
        b.form(
            p(a3(j.head, j.axis, -0.07)),
            p(a3(j.head, j.axis, 0.06)),
            [0.145 * m, 0.138 * m],
            skin,
            ink,
        );
        if self.player {
            b.form(
                p(a3(j.head, j.axis, 0.06)),
                p(a3(j.head, j.axis, 0.13)),
                [0.160 * m, 0.131 * m],
                alpha(self.cloth, a),
                ink,
            );
        }
        // the near arm, to the rope
        b.form(
            p(j.sh[near]),
            p(j.elbow[near]),
            [0.109 * m, 0.087 * m],
            skin,
            ink,
        );
        b.form(
            p(j.elbow[near]),
            p(j.hand[near]),
            [0.087 * m, 0.065 * m],
            skin,
            ink,
        );
        self.light(b, &j, m, a);
    }

    /// The far leg and arm, in shadow.
    fn far_limbs(&self, b: &mut Brush, j: &Joints, m: f32, ink: f32, a: f32) {
        let p = |q: P3| self.px(q);
        let dark = alpha([0.32, 0.17, 0.10, 1.0], a);
        let far = 1;
        // the far leg and arm, in shadow
        b.form(
            p(j.hip[far]),
            p(j.knee[far]),
            [0.11 * m, 0.095 * m],
            dark,
            ink,
        );
        b.form(
            p(j.knee[far]),
            p(j.foot[far]),
            [0.09 * m, 0.065 * m],
            dark,
            ink,
        );
        b.form(
            p(j.sh[far]),
            p(j.elbow[far]),
            [0.094 * m, 0.080 * m],
            dark,
            ink,
        );
        b.form(
            p(j.elbow[far]),
            p(j.hand[far]),
            [0.080 * m, 0.065 * m],
            dark,
            ink,
        );
    }

    /// The light: dabs on the shoulder, the head and a player's singlet.
    fn light(&self, b: &mut Brush, j: &Joints, m: f32, a: f32) {
        let p = |q: P3| self.px(q);
        let mid_sh = mix3(j.sh[0], j.sh[1], 0.5);
        let near = 0;
        // the light: a hot dab on the shoulder and down the back, as the coastal painters lit their heroes
        let lit = alpha(SKIN_LIGHT, a);
        b.dab(
            p(a3(j.sh[near], j.axis, 0.02)),
            p(a3(j.sh[near], j.axis, -0.2)),
            0.035 * m,
            lit,
        );
        b.dab(
            p(a3(j.head, j.axis, 0.03)),
            p(a3(j.head, j.axis, -0.03)),
            0.028 * m,
            lit,
        );
        if self.player {
            let hi = [
                (self.cloth[0] * 1.2 + 0.3).min(1.0),
                (self.cloth[1] * 1.2 + 0.3).min(1.0),
                (self.cloth[2] * 1.2 + 0.3).min(1.0),
                a,
            ];
            let back_edge = |q: P3| a3(q, [-1.0, 0.0, 0.0], 0.12);
            b.dab(
                p(back_edge(a3(mid_sh, j.axis, -0.04))),
                p(back_edge(a3(mid_sh, j.axis, -0.3))),
                0.04 * m,
                hi,
            );
        }
    }
}

fn add(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-5);
    [v[0] / l, v[1] / l]
}

/// The point between `a` and `b`, bent out by `bow` (an elbow, a knee).
fn mid(a: [f32; 2], b: [f32; 2], bow: f32) -> [f32; 2] {
    let d = norm([b[0] - a[0], b[1] - a[1]]);
    [
        (a[0] + b[0]) * 0.5 + d[1] * bow,
        (a[1] + b[1]) * 0.5 - d[0] * bow,
    ]
}

/// The caller between the lines, facing them: he raises his arm on the call and drops it on the pull.
pub fn caller(b: &mut Brush, foot: [f32; 2], m: f32, call: f32) {
    let ink = (m * 0.035).max(0.8);
    let up = [0.0, -1.0];
    b.flat(
        add(foot, [-1.0, 0.0], 0.45 * m),
        add(foot, [1.0, 0.0], 0.45 * m),
        [0.08 * m, 0.08 * m],
        [0.25, 0.14, 0.08, 0.35],
        0.5,
    );
    let hip = add(foot, up, 0.92 * m);
    let sh = add(hip, up, 0.6 * m);
    for side in [-1.0f32, 1.0] {
        let f = add(foot, [side, 0.0], 0.16 * m);
        b.form(
            add(hip, [side, 0.0], 0.07 * m),
            f,
            [0.08 * m, 0.06 * m],
            SKIN,
            ink,
        );
    }
    b.form(hip, sh, [0.15 * m, 0.17 * m], [0.95, 0.94, 0.90, 1.0], ink);
    b.form(
        add(hip, up, 0.06 * m),
        add(hip, up, -0.3 * m),
        [0.17 * m, 0.17 * m],
        [0.15, 0.30, 0.20, 1.0],
        ink,
    );
    let head = add(sh, up, 0.24 * m);
    b.form(
        add(head, up, -0.06 * m),
        add(head, up, 0.05 * m),
        [0.095 * m, 0.09 * m],
        SKIN,
        ink,
    );
    // the left arm at his side, the right raised on the call
    let l = add(sh, [-1.0, 0.0], 0.17 * m);
    b.form(
        l,
        add(add(l, up, -0.55 * m), [-1.0, 0.0], 0.05 * m),
        [0.06 * m, 0.045 * m],
        SKIN,
        ink,
    );
    let r = add(sh, [1.0, 0.0], 0.17 * m);
    let c = call.clamp(0.0, 1.0);
    let hand = [r[0] + (0.08 + 0.12 * c) * m, r[1] + (0.55 - 1.15 * c) * m];
    let elbow = mid(r, hand, -0.05 * m);
    b.form(r, elbow, [0.06 * m, 0.05 * m], SKIN, ink);
    b.form(elbow, hand, [0.05 * m, 0.04 * m], SKIN, ink);
    b.dab(
        add(sh, [1.0, 0.0], 0.1 * m),
        add(add(sh, [1.0, 0.0], 0.1 * m), up, -0.15 * m),
        0.035 * m,
        SKIN_LIGHT,
    );
    b.dab(
        add(head, [1.0, 0.0], 0.04 * m),
        add(head, up, 0.03 * m),
        0.025 * m,
        SKIN_LIGHT,
    );
}
