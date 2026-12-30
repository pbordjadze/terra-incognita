//! The people, as the film's cels draw them: in profile after the old Egyptian paintings, long-limbed, each
//! limb traced in one even line and coloured flat, no shading, the big white eye. A hauler leans back on the
//! rope with both hands on it; the caller faces the lines and raises his arm on the call.

use crate::brush::Brush;
use crate::lay::Lay;

/// Skin, one flat deep brown, a little deeper on the far limbs; hair; the eye's white; a shadow on sand.
pub const SKIN: [f32; 4] = [0.36, 0.20, 0.12, 1.0];
pub const SKIN_FAR: [f32; 4] = [0.27, 0.15, 0.09, 1.0];
pub const HAIR: [f32; 4] = [0.10, 0.07, 0.06, 1.0];
pub const PALE: [f32; 4] = [0.98, 0.96, 0.88, 1.0];
pub const SHADOW: [f32; 4] = [0.72, 0.52, 0.32, 1.0];
/// The players' colours, by seat, the same on every phone: vermilion, cobalt, saffron, a bright leaf green.
pub const SEAT: [[f32; 4]; 4] = [
    [0.92, 0.20, 0.10, 1.0],
    [0.14, 0.36, 0.92, 1.0],
    [1.00, 0.76, 0.10, 1.0],
    [0.30, 0.78, 0.22, 1.0],
];
/// The crew's wrappers: indigo, a dull madder, undyed cotton, a dark earth, none a player's.
pub const CLOTH: [[f32; 4]; 5] = [
    [0.86, 0.82, 0.72, 1.0],
    [0.50, 0.24, 0.20, 1.0],
    [0.18, 0.20, 0.36, 1.0],
    [0.48, 0.38, 0.24, 1.0],
    [0.26, 0.30, 0.34, 1.0],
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
    /// a hand raised and waving goodbye over his head (a leaving friend), 0..1
    pub wave: f32,
    /// both arms flung up with the beach as the catch comes in, 0..1
    pub cheer: f32,
    /// where his waving hand or his cheering arms are in their sway (radians)
    pub swing: f32,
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
        let cheer = self.cheer.clamp(0.0, 1.0);
        let hop = 0.06 * cheer * (self.swing * 0.5).sin().abs();
        let pelvis: P3 = [-0.16 * lean, 0.9 - 0.08 * lean.max(0.0) + hop, 0.0];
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
        if cheer > 0.0 {
            // both hands high and open, a little apart, shaken with the shout
            let sway = self.swing.sin() * 0.06;
            for (k, out) in [(0usize, 0.3f32), (1, -0.22)] {
                let high = a3(a3(sh[k], up, 0.64), f, out + sway);
                hand[k] = mix3(hand[k], high, cheer);
            }
        }
        let wave = self.wave.clamp(0.0, 1.0);
        if wave > 0.0 {
            // one hand up above the head, swung side to side: goodbye (the far one, if the near is still on
            // the rope)
            let k = usize::from(held >= 0.5);
            let raised = a3(a3(sh[k], up, 0.58), f, 0.02 + self.swing.sin() * 0.26);
            hand[k] = mix3(hand[k], raised, wave);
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
        self.paint_marked(b, false);
    }

    /// Him drawn as the film's people are: in profile, long-limbed, his line traced round each limb and
    /// the colour laid flat inside, nothing shaded; the near limbs over the far. `mine`: this phone's own
    /// hauler, drawn with a heavier line and a pennant of his colour over his head.
    pub fn paint_marked(&self, b: &mut Brush, mine: bool) {
        let a = self.alpha.clamp(0.0, 1.0);
        if a < 0.01 {
            return;
        }
        let m = self.m();
        let ink = (m * if mine { 0.05 } else { 0.026 }).max(0.8);
        let j = self.joints();
        let p = |q: P3| self.px(q);
        // his shadow on the sand, one flat shape, laid first
        let foot = self.foot_px();
        let back = -self.facing();
        b.fill(
            [foot[0] + back * 0.95 * m, foot[1] + 0.1 * m],
            [foot[0] - back * 0.35 * m, foot[1]],
            [0.16 * m, 0.1 * m],
            alpha(SHADOW, a),
        );
        let skin = alpha(SKIN, a);
        let far = alpha(SKIN_FAR, a);
        // the far leg and arm, behind
        for (x, y, w) in [
            (j.hip[1], j.knee[1], [0.1, 0.085]),
            (j.knee[1], j.foot[1], [0.08, 0.055]),
            (j.sh[1], j.elbow[1], [0.08, 0.07]),
            (j.elbow[1], j.hand[1], [0.07, 0.055]),
        ] {
            b.form(p(x), p(y), [w[0] * m, w[1] * m], far, ink);
        }
        // the near leg
        b.form(p(j.hip[0]), p(j.knee[0]), [0.105 * m, 0.088 * m], skin, ink);
        b.form(
            p(j.knee[0]),
            p(j.foot[0]),
            [0.082 * m, 0.058 * m],
            skin,
            ink,
        );
        // his foot, flat on the sand
        let toe = a3(j.foot[0], [1.0, 0.0, 0.0], 0.14);
        b.form(p(j.foot[0]), p(toe), [0.05 * m, 0.035 * m], skin, ink);
        // the bare back and chest, long and narrow
        let mid_hip = mix3(j.hip[0], j.hip[1], 0.5);
        let mid_sh = mix3(j.sh[0], j.sh[1], 0.5);
        b.form(p(mid_hip), p(mid_sh), [0.12 * m, 0.155 * m], skin, ink);
        // the wrapper at the hips: a player's in their colour, with its border of the line's colour
        let wrap = alpha(self.cloth, a);
        let top = a3(mid_hip, j.axis, 0.03);
        let hem = a3(mid_hip, [0.0, 1.0, 0.0], -0.24);
        b.form(p(top), p(hem), [0.125 * m, 0.15 * m], wrap, ink);
        if self.player {
            let band = a3(hem, [0.0, 1.0, 0.0], 0.05);
            b.fill(
                p(a3(band, [1.0, 0.0, 0.0], -0.15)),
                p(a3(band, [1.0, 0.0, 0.0], 0.15)),
                [0.022 * m, 0.022 * m],
                alpha(PALE, a),
            );
        }
        self.head(b, &j, m, ink, a, mine);
        // the near arm, to the rope
        b.form(p(j.sh[0]), p(j.elbow[0]), [0.085 * m, 0.07 * m], skin, ink);
        b.form(
            p(j.elbow[0]),
            p(j.hand[0]),
            [0.07 * m, 0.055 * m],
            skin,
            ink,
        );
    }

    /// The head in profile: the skull, the nose and lips' line, the big white eye of the film's people with
    /// its dark pupil; a crewman's close hair, a player's headwrap in their colour; this phone's own a
    /// pennant over it.
    fn head(&self, b: &mut Brush, j: &Joints, m: f32, ink: f32, a: f32, mine: bool) {
        let p = |q: P3| self.px(q);
        let f: P3 = [1.0, 0.0, 0.0];
        let skin = alpha(SKIN, a);
        let neck = a3(j.head, j.axis, -0.12);
        b.form(
            p(neck),
            p(a3(neck, j.axis, 0.06)),
            [0.05 * m, 0.05 * m],
            skin,
            ink,
        );
        let crown = a3(j.head, j.axis, 0.04);
        b.form(
            p(a3(j.head, j.axis, -0.04)),
            p(crown),
            [0.1 * m, 0.105 * m],
            skin,
            ink,
        );
        // the nose, a short drawn point forward
        let nose = a3(j.head, f, 0.1);
        b.form(
            p(a3(j.head, f, 0.05)),
            p(nose),
            [0.03 * m, 0.012 * m],
            skin,
            ink * 0.7,
        );
        b.fill(
            p(a3(j.head, j.axis, -0.02)),
            p(a3(j.head, f, 0.06)),
            [0.045 * m, 0.03 * m],
            skin,
        );
        // the hair, or a headwrap
        let cap = if self.player { self.cloth } else { HAIR };
        b.form(
            p(a3(a3(crown, f, -0.02), j.axis, 0.035)),
            p(a3(a3(crown, f, -0.07), j.axis, 0.0)),
            [0.075 * m, 0.07 * m],
            alpha(cap, a),
            ink,
        );
        if m > 14.0 {
            let eye = a3(a3(j.head, f, 0.045), j.axis, 0.012);
            b.dab(p(eye), p(a3(eye, f, 0.018)), 0.02 * m, alpha(PALE, a));
            b.dab(
                p(a3(eye, f, 0.02)),
                p(a3(eye, f, 0.025)),
                0.011 * m,
                alpha(crate::brush::LINE, a),
            );
        }
        if mine {
            // a little pennant on a stick over his head, in his colour, drawn like everything else
            let top = self.px(a3(crown, [0.0, 1.0, 0.0], 0.55));
            let base = self.px(a3(crown, [0.0, 1.0, 0.0], 0.18));
            b.line(
                base,
                top,
                (0.012 * m).max(0.8),
                alpha(crate::brush::LINE, a),
            );
            let fl = [top[0] - self.facing() * 0.32 * m, top[1] + 0.08 * m];
            b.form(
                top,
                fl,
                [0.075 * m, 0.02 * m],
                alpha(self.cloth, a),
                ink * 0.7,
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
    b.fill(
        add(foot, [-1.0, 0.0], 0.45 * m),
        add(foot, [1.0, 0.0], 0.45 * m),
        [0.08 * m, 0.08 * m],
        SHADOW,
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
}

/// The market women's wrappers and headwraps: indigo, madder, a deep teal, plum (none a player's colour).
pub const WRAPS: [[f32; 4]; 4] = [
    [0.20, 0.22, 0.42, 1.0],
    [0.58, 0.22, 0.18, 1.0],
    [0.10, 0.40, 0.40, 1.0],
    [0.40, 0.20, 0.34, 1.0],
];

/// A market woman walking straight up or down the beach, seen from in front or behind as the caller is: a
/// long wrapper, a pale blouse, a headwrap, her arms at her sides or raised to steady the pan on her head
/// (`arms` 0..1); `step` where in her stride (0..1). Returns where on the screen the top of her head is.
pub fn woman(
    b: &mut Brush,
    foot: [f32; 2],
    m: f32,
    step: f32,
    wrap: [f32; 4],
    arms: f32,
) -> [f32; 2] {
    let ink = (m * 0.03).max(0.8);
    let up = [0.0, -1.0];
    let s = (step * std::f32::consts::TAU).sin();
    let bob = 0.025 * s.abs();
    b.fill(
        add(foot, [-1.0, 0.0], 0.32 * m),
        add(foot, [1.0, 0.0], 0.32 * m),
        [0.07 * m, 0.07 * m],
        SHADOW,
    );
    let hip = add(foot, up, (0.95 + bob) * m);
    for (side, lift) in [(-1.0f32, s.max(0.0)), (1.0, (-s).max(0.0))] {
        let f = add(add(foot, [side, 0.0], 0.1 * m), up, 0.07 * lift * m);
        b.form(
            add(hip, [side, 0.0], 0.06 * m),
            f,
            [0.07 * m, 0.05 * m],
            SKIN,
            ink,
        );
    }
    let sh = add(hip, up, 0.48 * m);
    // the arms behind the body: down at her sides, or up to the pan's rim
    let k = arms.clamp(0.0, 1.0);
    for side in [-1.0f32, 1.0] {
        let a = add(sh, [side, 0.0], 0.14 * m);
        let down = add(add(a, [side, 0.0], 0.05 * m), up, -0.6 * m);
        let high = add(add(a, [side, 0.0], 0.1 * m), up, 0.5 * m);
        let hand = [
            down[0] + (high[0] - down[0]) * k,
            down[1] + (high[1] - down[1]) * k,
        ];
        let elbow = mid(a, hand, side * (0.06 + 0.06 * k) * m);
        b.form(a, elbow, [0.055 * m, 0.045 * m], SKIN, ink);
        b.form(elbow, hand, [0.045 * m, 0.035 * m], SKIN, ink);
    }
    b.form(add(hip, up, 0.05 * m), sh, [0.14 * m, 0.15 * m], PALE, ink);
    // the wrapper, from the waist to the calf
    b.form(
        add(hip, up, 0.12 * m),
        add(hip, up, -0.62 * m),
        [0.15 * m, 0.17 * m],
        wrap,
        ink,
    );
    let head = add(sh, up, 0.2 * m);
    b.form(
        add(head, up, -0.06 * m),
        add(head, up, 0.05 * m),
        [0.085 * m, 0.08 * m],
        SKIN,
        ink,
    );
    // the headwrap, a pad for the pan
    b.form(
        add(head, up, 0.06 * m),
        add(head, up, 0.12 * m),
        [0.1 * m, 0.08 * m],
        wrap,
        ink * 0.8,
    );
    add(head, up, 0.15 * m)
}
