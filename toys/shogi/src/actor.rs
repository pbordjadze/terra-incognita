//! The toy's player at a seat, drawn as an Osaka actor print draws an actor: a head and shoulders in a
//! cartouche (an ōkubi-e), the face left as bare paper inside the key block's line, the wig solid sumi,
//! the make-up in vermilion. Its strength is its role: a gentle young lover with no make-up (wagoto), a
//! hero with the light red lines of mukimi-guma, or the wild red sujiguma of aragoto on a black ground,
//! brass sifted on its robe. When the toy is thinking its eyes go to the board; at the end the winner
//! strikes a mie, its head turned and its eyes crossed (nirami), the cartouche filling its side.

use crate::carve::{Block, Cut, Lay, Shape};
use crate::scene::Scene;
use std::f64::consts::PI;

/// The role of a seat a person plays: a townsman of the arcade, plainer than any actor.
pub const PERSON: usize = 3;

/// How fierce a role plays (0 to 1): a person's figure is as calm as the gentlest actor.
fn fierce(role: usize) -> f64 {
    if role >= PERSON {
        0.0
    } else {
        role as f64 * 0.5
    }
}

/// How the actor is posed.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Its role, 0 to 2 (the toy's strength), or `PERSON`.
    pub role: usize,
    /// Whether it is its move (0: at rest, eyes shut, the fan folded; 1: awake, eyes open, the fan or the
    /// hand lifted).
    pub awake: f64,
    /// Where its eyes look, in its own frame (-1 to 1 each way; up is toward the board).
    pub look: [f64; 2],
    /// How far into the mie (0: none, 1: the eyes crossed, the head turned).
    pub mie: f64,
    /// How far the arms are flung out (0: not seen, 1: one hand thrust up open, the other a fist).
    pub spread: f64,
    /// The frame's half width for its half height: the arms reach no further than it.
    pub room: f64,
}

/// One actor's cuts: `mid` and `k` (the cartouche's half height) in table points, `up` the angle its head
/// points (0 for seat 0, pi for seat 1).
pub struct Actor<'s, 'a> {
    pub s: &'s mut Scene<'a>,
    pub layer: usize,
    pub mid: [f64; 2],
    pub k: f64,
    pub up: f64,
}

impl Actor<'_, '_> {
    /// A point of the actor's frame (x right, y down, the cartouche's half height 1) on the table.
    fn at(&self, u: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.up.sin_cos();
        [
            self.mid[0] + self.k * (u[0] * c - u[1] * s),
            self.mid[1] + self.k * (u[0] * s + u[1] * c),
        ]
    }

    fn cut(&self, shape: Shape, u: [f64; 2], half: [f64; 2], a: f64) -> Cut {
        self.s.shape(
            shape,
            self.at(u),
            [half[0] * self.k, half[1] * self.k],
            a + self.up,
        )
    }

    fn over(&mut self, c: Cut) {
        self.s.put(self.layer, Lay::Over, c);
    }

    fn ink(&mut self, c: Cut) {
        self.s.put(self.layer, Lay::Ink, c);
    }

    /// A brush stroke from `a` (radius `r1`) to `b` (radius `r2`), in the actor's frame.
    fn stroke(&self, a: [f64; 2], b: [f64; 2], r1: f64, r2: f64) -> Cut {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-4);
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let ratio = (r2 / r1.max(1e-4)).clamp(0.05, 4.0) as f32;
        self.cut(Shape::Taper(ratio), mid, [len * 0.5, r1], d[1].atan2(d[0]))
    }

    /// A line of the key block round a shape, then the shape itself over it.
    fn outlined(&mut self, shape: Shape, u: [f64; 2], half: [f64; 2], a: f64, fill: Cut) {
        let line = 0.022;
        let edge = self.cut(shape, u, [half[0] + line, half[1] + line], a);
        self.over(edge.ink(Block::Sumi, 1.0));
        self.over(fill);
    }

    /// The cartouche: a brass-dusted frame, the key line, the ground the role is played on.
    pub fn cartouche(&mut self, half_w: f64, role: usize) {
        let r = self.s.len(self.k * 0.06);
        let frame = self.cut(Shape::Box(r * 1.5), [0.0, 0.0], [half_w + 0.07, 1.07], 0.0);
        // a person's frame is plain wood; an actor's is dusted with brass
        let frame = if role == PERSON {
            frame.ink(Block::Kaya, 0.8).ink(Block::Shitan, 0.25)
        } else {
            frame.ink(Block::Brass, 1.0).ink(Block::Kaya, 0.55)
        };
        self.over(frame);
        let ground = self.cut(Shape::Box(r), [0.0, 0.0], [half_w, 1.0], 0.0);
        let ground = match role {
            0 => ground.ink(Block::Ai, 0.3),
            1 => ground.ink(Block::Beni, 0.38),
            PERSON => ground.ink(Block::Usuzumi, 0.14),
            _ => ground.ink(Block::Sumi, 0.88),
        };
        let edge = self.cut(Shape::Box(r), [0.0, 0.0], [half_w + 0.025, 1.025], 0.0);
        self.over(edge.ink(Block::Sumi, 1.0));
        self.over(ground);
    }

    /// The head and shoulders, posed.
    pub fn draw(&mut self, pose: Pose) {
        let role = pose.role.min(PERSON);
        // the figure a little smaller than its frame and lower in it, so its topknot and its shoulders'
        // cut stay inside
        let (keep_mid, keep_k) = (self.mid, self.k);
        // in the mie the figure fills its wide frame's height
        let (shift, scale) = if pose.spread > 0.0 {
            (0.06, 0.9)
        } else {
            (0.1, 0.84)
        };
        self.mid = self.at([0.0, shift]);
        self.k *= scale;
        if pose.spread > 0.0 {
            self.arms(role, pose.spread, pose.mie, pose.room / scale);
        }
        self.shoulders(role);
        // the head turns in the mie, a jerk of the chin (the shoulders stay)
        let turn = 0.16 * pose.mie;
        let keep = self.up;
        self.up += turn;
        self.head(role);
        self.wig(role);
        self.brows(role, pose.mie);
        self.eyes(role, pose);
        self.kumadori(role, pose.mie);
        self.mouth(role, pose.mie);
        self.up = keep;
        if pose.spread == 0.0 {
            self.gesture(role, pose.awake);
        }
        self.mid = keep_mid;
        self.k = keep_k;
    }

    /// The robe's colour for a role, on a cut.
    fn robe(role: usize, c: Cut) -> Cut {
        match role {
            0 => c.ink(Block::Beni, 0.75),
            1 => c.ink(Block::Ai, 0.9),
            // the townsman's plain brown cotton
            PERSON => c.ink(Block::Shitan, 0.55).ink(Block::Usuzumi, 0.3),
            _ => c.ink(Block::Sumi, 0.6).ink(Block::Brass, 0.9),
        }
    }

    /// The arms of the mie, behind the shoulders: the near arm thrust up and out with the hand open, the
    /// other flung down and out in a fist, each wide sleeve hanging from it (the costume's furisode),
    /// each inside the key line. `spread` brings them out; `mie` stiffens them on the blow.
    /// `room` is the frame's half width in the figure's own units: in a narrow frame the arms reach as far
    /// as it allows and are flung higher instead.
    fn arms(&mut self, role: usize, spread: f64, mie: f64, room: f64) {
        let most = (room - 0.62 - 0.3).clamp(0.35, 1.3);
        let high = (1.3 - most) * 0.5;
        for (side, up) in [(1.0f64, true), (-1.0, false)] {
            let shoulder = [side * 0.62, 0.78];
            let reach = (0.55 + 0.75 * spread).min(most);
            let lift = if up { -0.75 - high } else { -0.1 - high * 0.6 } * spread - 0.06 * mie;
            let hand = [side * (0.62 + reach), 0.78 + lift];
            // the sleeve: a wide panel hanging under the arm
            let d = [hand[0] - shoulder[0], hand[1] - shoulder[1]];
            let a = d[1].atan2(d[0]);
            let len = d[0].hypot(d[1]);
            let hang = if up { 0.15 } else { 0.1 };
            let m = [shoulder[0] + d[0] * 0.45, shoulder[1] + d[1] * 0.45 + hang];
            let half = [len * 0.44, hang + 0.08];
            let tilt = if side > 0.0 { a } else { a - PI };
            let r = self.s.len(self.k * 0.06);
            // the great sleeves of aragoto in persimmon, lined in vermilion at the hem
            let sleeve = self
                .cut(Shape::Box(r), m, half, tilt)
                .ink(Block::Beni, 0.75)
                .ink(Block::Kaya, 0.7);
            self.outlined(Shape::Box(r), m, half, tilt, sleeve);
            let hem = [
                m[0] - tilt.sin() * (half[1] - 0.06),
                m[1] + tilt.cos() * (half[1] - 0.06),
            ];
            let lining = self
                .cut(Shape::Box(0.0), hem, [half[0] * 0.92, 0.04], tilt)
                .ink(Block::Beni, 1.0);
            self.ink(lining);
            // the arm in its sleeve's cuff, to the wrist
            let arm = Self::robe(role, self.stroke(shoulder, hand, 0.17, 0.1));
            let line = self
                .stroke(shoulder, hand, 0.195, 0.125)
                .ink(Block::Sumi, 1.0);
            self.over(line);
            self.over(arm);
            if up {
                self.open_hand(hand, a, spread);
            } else {
                let fist = self.cut(Shape::Oval, hand, [0.15, 0.12], a);
                self.outlined(Shape::Oval, hand, [0.15, 0.12], a, fist);
                // the fingers folded over: three short strokes of the key block
                let (sn, cs) = a.sin_cos();
                for f in [-0.06, 0.0, 0.06] {
                    let c = [hand[0] - sn * f, hand[1] + cs * f];
                    let tip = [c[0] + cs * 0.07, c[1] + sn * 0.07];
                    let crease = self.stroke(c, tip, 0.012, 0.008).ink(Block::Sumi, 1.0);
                    self.ink(crease);
                }
            }
        }
    }

    /// Whose move it is, in the figure: an actor lifts its gold fan open beside its face when it is its
    /// move and holds it folded at its chest when it waits; a person's figure lifts an open hand, ready
    /// to take a piece, and lowers it out of sight. `awake` 0 to 1.
    fn gesture(&mut self, role: usize, awake: f64) {
        let w = awake.clamp(0.0, 1.0);
        let person = role == PERSON;
        let shoulder = [0.5, 0.86];
        let rest = [0.3, 1.02];
        let lifted = if person { [0.78, 0.42] } else { [0.6, 0.84] };
        let hand = [
            rest[0] + (lifted[0] - rest[0]) * w,
            rest[1] + (lifted[1] - rest[1]) * w,
        ];
        if person {
            if w < 0.05 {
                return;
            }
            let arm = Self::robe(role, self.stroke(shoulder, hand, 0.13, 0.08));
            let line = self
                .stroke(shoulder, hand, 0.152, 0.1)
                .ink(Block::Sumi, 1.0);
            self.over(line);
            self.over(arm);
            self.open_hand(hand, -PI * 0.5 + 0.2, w);
            return;
        }
        // the fan: its paper an annulus round the hand, opening from a folded stick to a third of a
        // circle; its leaning from across the chest to up beside the face
        let lean = -1.1 + 1.3 * w;
        let open = 0.05 + 0.55 * w;
        let (r, t) = (0.43, 0.18);
        let paper = Shape::Leaf(open as f32);
        let line = self.cut(paper, hand, [r, t], lean);
        let mut line = line.ink(Block::Sumi, 1.0);
        let key = self.s.len(self.k * 0.022);
        line.half = [line.half[0], line.half[1] + key];
        line.a[2] += key / line.half[0].max(1.0);
        self.over(line);
        let leaf = self
            .cut(paper, hand, [r, t], lean)
            .ink(Block::Brass, 1.0)
            .ink(Block::Kaya, 0.6);
        self.over(leaf);
        // the red sun on the gold leaf, once it is open enough to show it
        if w > 0.4 {
            let a = lean - PI * 0.5;
            let sun = [hand[0] + a.cos() * r, hand[1] + a.sin() * r];
            // its own block, the glue kept off it
            let disc = self
                .cut(Shape::Oval, sun, [t * 0.6, t * 0.6], 0.0)
                .ink(Block::Beni, 1.0);
            self.over(disc);
        }
        // its sticks, from the rivet out
        for i in 0..7 {
            let a = lean - open + 2.0 * open * i as f64 / 6.0 - PI * 0.5;
            let (cs, sn) = (a.cos(), a.sin());
            let root = [hand[0] + cs * 0.11, hand[1] + sn * 0.11];
            let tip = [hand[0] + cs * (r + t), hand[1] + sn * (r + t)];
            let stick = self.stroke(root, tip, 0.012, 0.008).ink(Block::Sumi, 0.9);
            self.ink(stick);
        }
        let fist = self.cut(Shape::Oval, hand, [0.1, 0.085], lean);
        self.outlined(Shape::Oval, hand, [0.1, 0.085], lean, fist);
    }

    /// An open hand at the end of an arm pointing at angle `a`: the palm, four fingers spread and the
    /// thumb, bare paper inside the key line.
    fn open_hand(&mut self, at: [f64; 2], a: f64, spread: f64) {
        let palm = self.cut(Shape::Oval, at, [0.14, 0.12], a);
        let (sn, cs) = a.sin_cos();
        for (i, fan) in [-0.55f64, -0.2, 0.15, 0.5, 1.4].iter().enumerate() {
            let f = a + fan * (0.4 + 0.6 * spread);
            let long = if i == 4 { 0.16 } else { 0.24 };
            let base = [at[0] + cs * 0.08, at[1] + sn * 0.08];
            let tip = [base[0] + f.cos() * long, base[1] + f.sin() * long];
            let line = self.stroke(base, tip, 0.06, 0.046).ink(Block::Sumi, 1.0);
            self.over(line);
            let finger = self.stroke(base, tip, 0.038, 0.026);
            self.over(finger);
        }
        self.outlined(Shape::Oval, at, [0.14, 0.12], a, palm);
    }

    fn shoulders(&mut self, role: usize) {
        let robe = self.cut(
            Shape::Box(self.s.len(self.k * 0.2)),
            [0.0, 0.86],
            [0.8, 0.3],
            0.0,
        );
        let robe = Self::robe(role, robe);
        let shape = Shape::Box(self.s.len(self.k * 0.2));
        self.outlined(shape, [0.0, 0.86], [0.8, 0.3], 0.0, robe);
        // the neck, bare paper, and the white under-collar crossing left over right
        let neck = self.cut(Shape::Box(0.0), [0.0, 0.58], [0.15, 0.2], 0.0);
        self.outlined(Shape::Box(0.0), [0.0, 0.58], [0.15, 0.2], 0.0, neck);
        for (a, b) in [([-0.42, 0.6], [0.12, 1.05]), ([0.42, 0.6], [-0.05, 0.98])] {
            let band = self.stroke(a, b, 0.07, 0.09);
            let line = self.stroke(a, b, 0.095, 0.115).ink(Block::Sumi, 1.0);
            self.over(line);
            let band = match role {
                2 => band.ink(Block::Beni, 0.9),
                _ => band,
            };
            self.over(band);
        }
    }

    fn head(&mut self, _role: usize) {
        // the face: bare paper inside the key line (the printer leaves it unprinted)
        let face = self.cut(Shape::Oval, [0.0, 0.02], [0.44, 0.56], 0.0);
        self.outlined(Shape::Oval, [0.0, 0.02], [0.44, 0.56], 0.0, face);
        // the ears
        for x in [-0.45, 0.45] {
            let ear = self.cut(Shape::Oval, [x, 0.06], [0.06, 0.11], 0.0);
            self.outlined(Shape::Oval, [x, 0.06], [0.06, 0.11], 0.0, ear);
        }
    }

    fn wig(&mut self, role: usize) {
        // the wig's mass over the brow, the sidelocks, the topknot
        let hair = self.cut(Shape::Oval, [0.0, -0.5], [0.56, 0.36], 0.0);
        self.over(hair.ink(Block::Sumi, 1.0));
        for side in [-1.0, 1.0] {
            let lock = self
                .stroke([side * 0.4, -0.35], [side * 0.47, 0.12], 0.1, 0.035)
                .ink(Block::Sumi, 1.0);
            self.over(lock);
        }
        let knot = self
            .stroke([0.0, -0.8], [0.0, -1.02], 0.1, 0.07)
            .ink(Block::Sumi, 1.0);
        self.over(knot);
        // the shaved crown (sakayaki), blue as the prints show a young man's, outlined
        let crown = self.cut(Shape::Oval, [0.0, -0.6], [0.27, 0.15], 0.0);
        let crown = crown.ink(Block::Ai, if role == 2 { 0.85 } else { 0.55 });
        self.outlined(Shape::Oval, [0.0, -0.6], [0.27, 0.15], 0.0, crown);
        // the hairline over the brow, its points at the temples
        let line = self.cut(Shape::Arc(1.25), [0.0, -0.02], [0.4, 0.035], 0.0);
        self.over(line.ink(Block::Sumi, 1.0));
    }

    fn brows(&mut self, role: usize, mie: f64) {
        let f = fierce(role).max(mie);
        for side in [-1.0, 1.0] {
            // a calm brow lies level; a fierce one is a heavy stroke flung up to the temple
            let inner = [side * 0.06, -0.15 + 0.03 * f];
            let outer = [side * 0.34, -0.17 - 0.13 * f];
            let brow = self
                .stroke(inner, outer, 0.026 + 0.03 * f, 0.01 + 0.012 * f)
                .ink(Block::Sumi, 1.0);
            self.ink(brow);
        }
    }

    fn eyes(&mut self, role: usize, pose: Pose) {
        let f = fierce(role).max(pose.mie);
        let wide = 1.0 + 0.3 * pose.mie;
        // shut at rest: the lid's line only, curving down
        let open = pose.awake.max(pose.mie).clamp(0.0, 1.0);
        if open < 0.3 {
            for side in [-1.0f64, 1.0] {
                let slant = -side * (0.12 + 0.3 * f);
                let lid = self
                    .cut(
                        Shape::Arc(1.0),
                        [side * 0.19, -0.06],
                        [0.1, 0.014],
                        slant + PI,
                    )
                    .ink(Block::Sumi, 1.0);
                self.ink(lid);
            }
            self.nose();
            return;
        }
        let wide = wide * (0.35 + 0.65 * open);
        for side in [-1.0f64, 1.0] {
            let c = [side * 0.19, -0.04];
            // the eye: a long almond inside the key line, slanting up to the temple as the role grows
            // fierce
            let slant = -side * (0.12 + 0.3 * f);
            let half = [0.1, 0.036 * wide + 0.008 * f];
            let line = self
                .cut(Shape::Oval, c, [half[0] + 0.018, half[1] + 0.018], slant)
                .ink(Block::Sumi, 1.0);
            self.over(line);
            let white = self.cut(Shape::Oval, c, half, slant);
            self.over(white);
            // the pupil: toward the look, or drawn in to the nose in the mie (nirami)
            let cross = -side * 0.06 * pose.mie;
            let dx = pose.look[0] * 0.04 * (1.0 - pose.mie) + cross;
            let dy = pose.look[1] * 0.012 * (1.0 - pose.mie);
            let r = half[1] * 0.92;
            let pupil = self
                .cut(Shape::Oval, [c[0] + dx, c[1] + dy], [r, r], 0.0)
                .ink(Block::Sumi, 1.0);
            self.ink(pupil);
            // the upper lid, heavier
            let lid = self
                .cut(Shape::Arc(1.2), [c[0], c[1] + 0.09], [0.12, 0.016], slant)
                .ink(Block::Sumi, 1.0);
            self.ink(lid);
        }
        self.nose();
    }

    fn nose(&mut self) {
        // the nose: one stroke and its wing
        let nose = self
            .stroke([0.015, 0.06], [-0.03, 0.2], 0.012, 0.02)
            .ink(Block::Sumi, 1.0);
        self.ink(nose);
    }

    fn kumadori(&mut self, role: usize, mie: f64) {
        if (role == 0 || role == PERSON) && mie == 0.0 {
            return;
        }
        // painted on with the brush and then smudged with the finger, so its edges blur (the make-up's
        // own bokashi)
        let soft = self.s.len(self.k * 0.03) + 0.8;
        let bold = role == 2 || mie > 0.0;
        let mut lines: Vec<([f64; 2], [f64; 2], f64, f64)> = vec![
            // mehari: the eye's red line, out and up to the temple
            ([0.28, -0.07], [0.42, -0.22], 0.022, 0.006),
            // from the brow's root up the forehead
            ([0.07, -0.2], [0.24, -0.4], 0.024, 0.006),
        ];
        if bold {
            lines = vec![
                ([0.27, -0.06], [0.43, -0.24], 0.034, 0.008),
                ([0.06, -0.21], [0.2, -0.44], 0.045, 0.008),
                ([0.17, -0.25], [0.38, -0.38], 0.04, 0.008),
                // the cheek's sweep from the nose's wing up to the ear
                ([0.06, 0.2], [0.4, 0.04], 0.045, 0.01),
                // the mouth's corner down to the chin
                ([0.12, 0.4], [0.27, 0.3], 0.03, 0.008),
            ];
        }
        for side in [-1.0, 1.0] {
            for &(a, b, r1, r2) in &lines {
                let c = self
                    .stroke([a[0] * side, a[1]], [b[0] * side, b[1]], r1, r2)
                    .ink(Block::Beni, 0.95)
                    .soft(soft);
                self.ink(c);
            }
        }
    }

    fn mouth(&mut self, role: usize, mie: f64) {
        let f = fierce(role).max(mie);
        // calm: closed lips; fierce: the corners pulled down (the hemi-guchi of aragoto)
        let lips = self
            .cut(
                Shape::Arc((0.9 + 0.5 * f) as f32),
                [0.0, 0.4 + 0.06 * f],
                [0.09 + 0.04 * f, 0.022],
                0.0,
            )
            .ink(Block::Beni, 0.9);
        self.ink(lips);
        let line = self
            .cut(
                Shape::Arc((0.9 + 0.5 * f) as f32),
                [0.0, 0.4 + 0.06 * f],
                [0.09 + 0.04 * f, 0.009],
                0.0,
            )
            .ink(Block::Sumi, 1.0);
        self.ink(line);
    }
}
