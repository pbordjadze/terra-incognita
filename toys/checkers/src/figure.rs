//! The toy's player: a man in a coat, a white shirt and tie, and a felt hat, sitting at his end of the table,
//! seen from high across it as Woodruff cut the people of Atlanta: a figure left standing in ink, its forms
//! told apart by the white line the gouge cuts round each (the arm from the coat, the face from the collar,
//! the brim from the face), its features a few cut strokes. Seen from his opponent's side he sits upright,
//! his hat at the top, his chest toward the board, his forearms on the table.
//!
//! His arms are a real arm's length (a man's reach is about his shoulders' width twice over): a two-bone
//! arm from the shoulder to the wrist, bent at an elbow that rests out and back, worked out in three
//! dimensions (across, along the table, up) and seen from above and in front, so an upper arm hanging down
//! is short in the picture. A cap past his reach brings him up out of his chair, leaning in over the board:
//! his shoulders come forward and down and his head bows. The non-reaching hand props him on the table.
//!
//! All in the board's frame of White's player (who sits past row 7, `v` > 4); Black's is the same turned half
//! round (`up` -1: every point negated).

use crate::print::{Cutter, Hand, CUT, INK};

/// Half his shoulders' width (joint to joint), how high his shoulders are over the table, the upper arm,
/// the forearm to the wrist, the hand from the wrist to the fingertips; each times his scale (squares).
const HALF: f64 = 1.8;
const HIGH: f64 = 3.0;
const UPPER: f64 = 2.8;
const FORE: f64 = 2.5;
const HAND: f64 = 1.15;
/// How far up the picture a thing a square higher is seen (the view from above and in front).
const TILT: f64 = 0.45;

/// Where a seated player is and what his hands are doing (the board's frame, White's way up).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// The middle of his shoulders in the picture as he sits back (before leaning in).
    pub at: [f64; 2],
    pub scale: f64,
    /// Where each hand's fingertips are on the table (left, right).
    pub tips: [[f64; 2]; 2],
    /// How high each hand is lifted (0 resting on the table, 1 carrying a cap).
    pub lift: [f64; 2],
    /// His right hand turned on its side to shake (0 to 1); clasped: the other's hand is in it (the clasp
    /// is cut on its own, over both).
    pub shake: f64,
    pub clasped: bool,
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn unit(d: [f64; 2]) -> [f64; 2] {
    let l = d[0].hypot(d[1]).max(1e-6);
    [d[0] / l, d[1] / l]
}

fn along(p: [f64; 2], d: [f64; 2], k: f64) -> [f64; 2] {
    [p[0] + d[0] * k, p[1] + d[1] * k]
}

fn proj(p: [f64; 3]) -> [f64; 2] {
    [p[0], p[1] + TILT * p[2]]
}

/// A shoulder joint (`side` -1 left, +1 right) where it is: across, along the table, up.
fn shoulder3(at: [f64; 2], s: f64, side: f64, lean: [f64; 2], bow: f64) -> [f64; 3] {
    [
        side * HALF * s + lean[0],
        at[1] - TILT * HIGH * s + lean[1],
        HIGH * s * (1.0 - 0.3 * bow),
    ]
}

/// The middle of his shoulders, seen (for a reach aimed from it).
pub fn shoulder(at: [f64; 2], s: f64, side: f64) -> [f64; 2] {
    [at[0] + side * HALF * s, at[1] - TILT * HIGH * s]
}

/// How far he must lean in (across, along) for that hand's fingertips to reach `tip`.
fn need(at: [f64; 2], s: f64, side: f64, tip: [f64; 2], lift: f64) -> [f64; 2] {
    let sh = shoulder3(at, s, side, [0.0, 0.0], 0.0);
    let w = along(tip, hand_dir(sh, tip, s, side), -HAND * s);
    let d = sub(w, [sh[0], sh[1]]);
    let wrist_h = d[0].hypot(d[1]);
    let u = unit(d);
    let dz = sh[2] - wrist_z(s, lift);
    let reach = (UPPER + FORE) * s * 0.8;
    let most = (reach * reach - dz * dz).max(0.0).sqrt();
    let l = (wrist_h - most).max(0.0);
    [u[0] * l, u[1] * l]
}

/// Which way the hand points: from about where his elbow rests (out beside him) to the fingertips, so a
/// hand at rest points at the board and a reaching one along the arm.
fn hand_dir(sh: [f64; 3], tip: [f64; 2], s: f64, side: f64) -> [f64; 2] {
    let e = [sh[0] + side * 0.7 * s, sh[1] + 0.6 * s];
    unit(sub(tip, e))
}

fn wrist_z(s: f64, lift: f64) -> f64 {
    (0.25 + 0.6 * lift) * s
}

/// The elbow for a shoulder and a wrist (the wrist drawn in if out of reach), bent out and back.
fn elbow(sh: [f64; 3], w: [f64; 3], s: f64, side: f64) -> ([f64; 3], [f64; 3]) {
    let (u, f) = (UPPER * s, FORE * s);
    let d = [w[0] - sh[0], w[1] - sh[1], w[2] - sh[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
    let dir = [d[0] / len, d[1] / len, d[2] / len];
    let len = len.clamp((u - f).abs() + 1e-3, (u + f) * 0.999);
    let w = [
        sh[0] + dir[0] * len,
        sh[1] + dir[1] * len,
        sh[2] + dir[2] * len,
    ];
    let a = (u * u - f * f + len * len) / (2.0 * len);
    let h = (u * u - a * a).max(0.0).sqrt();
    let pole = [side * 0.35, -0.1, -1.0];
    let pd = pole[0] * dir[0] + pole[1] * dir[1] + pole[2] * dir[2];
    let n = [
        pole[0] - dir[0] * pd,
        pole[1] - dir[1] * pd,
        pole[2] - dir[2] * pd,
    ];
    let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    let e = [
        sh[0] + dir[0] * a + n[0] / nl * h,
        sh[1] + dir[1] * a + n[1] / nl * h,
        sh[2] + dir[2] * a + n[2] / nl * h,
    ];
    // a hand drawn in close folds the arm: its elbow drops at his side rather than winging out (the arm
    // then seen end on, shorter in the picture)
    let e = [
        e[0].clamp(sh[0] - 1.0 * s, sh[0] + 1.0 * s),
        e[1].min(sh[1] + 0.5 * s),
        e[2],
    ];
    (e, w)
}

/// One arm as seen: shoulder, elbow, wrist and fingertips (his frame, in the picture), whether the elbow
/// is back behind him (the coat hides the upper arm), how high the hand is, and which side.
struct Arm {
    shoulder: [f64; 2],
    elbow: [f64; 2],
    wrist: [f64; 2],
    tip: [f64; 2],
    back: bool,
    lift: f64,
    side: f64,
}

fn arm(sh: [f64; 3], tip: [f64; 2], lift: f64, s: f64, side: f64) -> Arm {
    let d = hand_dir(sh, tip, s, side);
    let w0 = along(tip, d, -HAND * s);
    let (el, w) = elbow(sh, [w0[0], w0[1], wrist_z(s, lift)], s, side);
    // the fingertips where the wrist could take them
    let short = ((w[0] - w0[0]).hypot(w[1] - w0[1])).min(2.0 * s);
    Arm {
        shoulder: proj(sh),
        elbow: proj(el),
        wrist: proj(w),
        tip: along(tip, d, -short),
        back: el[1] > sh[1] - 0.6 * s,
        lift,
        side,
    }
}

/// The figure's frame: his own points (White's frame) onto the board's, for his side's `up`.
#[derive(Clone, Copy)]
struct Turn(f64);

impl Turn {
    fn p(&self, p: [f64; 2]) -> [f64; 2] {
        [p[0] * self.0, p[1] * self.0]
    }
}

impl Cutter<'_> {
    /// An oval in his frame: half-lengths `a` along `dir` and `b` across it, cut in strips along it.
    fn oval(&mut self, tn: Turn, c: [f64; 2], dir: [f64; 2], a: f64, b: f64, what: [f32; 4]) {
        let d = unit(dir);
        let n = [-d[1], d[0]];
        let rows = ((b / 0.07).ceil() as usize).clamp(3, 9);
        let r = b / rows as f64 * 1.2;
        for k in 0..rows {
            let y = -b + (k as f64 + 0.5) * 2.0 * b / rows as f64;
            let half = a * (1.0 - (y / b).powi(2)).max(0.0).sqrt();
            let w = (half - r).max(0.0);
            let m = along(c, n, y);
            self.line(tn.p(along(m, d, -w)), tn.p(along(m, d, w)), r, what);
        }
    }

    fn seg(&mut self, tn: Turn, a: [f64; 2], b: [f64; 2], r: f64, what: [f32; 4]) {
        self.line(tn.p(a), tn.p(b), r, what);
    }

    /// The player in `pose`, for a side whose up is `up` (+1 White's, -1 Black's), `seed` his own cuts.
    pub fn player(&mut self, pose: &Pose, up: f64, seed: u64) {
        let tn = Turn(up);
        let s = pose.scale;
        let at = pose.at;
        // how far he leans in: as far as the hand that reaches furthest needs
        let needs = [
            need(at, s, -1.0, pose.tips[0], pose.lift[0]),
            need(at, s, 1.0, pose.tips[1], pose.lift[1]),
        ];
        let mag = |v: [f64; 2]| v[0].hypot(v[1]);
        let far = usize::from(mag(needs[1]) > mag(needs[0]));
        let lean = needs[far];
        let bow = (mag(lean) / (2.4 * s)).min(1.0);
        // the other hand props him, coming forward with him
        let mut tips = pose.tips;
        let other = 1 - far;
        let prop = sub(lean, needs[other]);
        tips[other] = along(tips[other], [prop[0], prop[1]], 0.55);
        let shl = proj(shoulder3(at, s, -1.0, lean, bow));
        let shr = proj(shoulder3(at, s, 1.0, lean, bow));
        let m = [(shl[0] + shr[0]) * 0.5, (shl[1] + shr[1]) * 0.5];
        let arms = [
            arm(
                shoulder3(at, s, -1.0, lean, bow),
                tips[0],
                pose.lift[0],
                s,
                -1.0,
            ),
            arm(
                shoulder3(at, s, 1.0, lean, bow),
                tips[1],
                pose.lift[1],
                s,
                1.0,
            ),
        ];
        // an upper arm back at his side is behind the coat; one reaching forward is in front of it
        for a in arms.iter().filter(|a| a.back) {
            self.upper(tn, a, s);
        }
        let mut h = Hand::new(seed);
        self.torso(tn, m, s, &mut h);
        // the head bows as he leans: forward over his chest, his face going under the brim
        let hc = [m[0] + lean[0] * 0.12, m[1] + (0.95 - 0.15 * bow) * s];
        self.head(tn, hc, m, s, bow, &mut h);
        for a in arms.iter().filter(|a| !a.back) {
            self.upper(tn, a, s);
        }
        for (i, a) in arms.iter().enumerate() {
            let shake = if i == 1 { pose.shake } else { 0.0 };
            let hand = !(i == 1 && pose.clasped);
            self.fore(tn, a, s, shake, hand, seed + i as u64);
        }
    }

    /// The coat: shoulders, chest down to the table's edge before him, the lapels, the shirt and the tie.
    fn torso(&mut self, tn: Turn, m: [f64; 2], s: f64, h: &mut Hand) {
        let bottom = m[1] - 1.6 * s;
        for (grow, what) in [(0.12, CUT), (0.0, INK)] {
            // from the waist (the table's edge cuts him there) to the shoulders, wider as it goes up
            let rows = 7;
            for k in 0..rows {
                let f = k as f64 / (rows - 1) as f64;
                let y = bottom + f * 1.6 * s;
                let half = (1.7 + 0.35 * f) * s + grow;
                let r = 0.15 * s + grow;
                self.seg(tn, [m[0] - half + r, y], [m[0] + half - r, y], r, what);
            }
            // the shoulders, rounded, falling a little to each side
            self.seg(
                tn,
                [m[0] - 1.75 * s, m[1] - 0.08 * s],
                [m[0] + 1.75 * s, m[1] - 0.08 * s],
                0.5 * s + grow,
                what,
            );
            self.seg(
                tn,
                [m[0] - 0.9 * s, m[1] + 0.12 * s],
                [m[0] + 0.9 * s, m[1] + 0.12 * s],
                0.42 * s + grow,
                what,
            );
        }
        // the table's edge across his waist: a long cut, a little wavering
        let j = 0.03 * h.signed() as f64 * s;
        self.seg(
            tn,
            [m[0] - 2.4 * s, bottom - 0.02 * s + j],
            [m[0] + 2.4 * s, bottom - j],
            0.05 * s,
            CUT,
        );
        // the shirt: a V cleared between the lapels, from the collar down to the coat's button
        let vy = m[1] - 1.05 * s;
        for k in 0..9 {
            let f = k as f64 / 8.0;
            let y = vy + f * 1.25 * s;
            let half = 0.04 * s + f * 0.44 * s;
            self.seg(tn, [m[0] - half, y], [m[0] + half, y], 0.1 * s, CUT);
        }
        // the lapels' edges, cut: from the collar out over the chest and in to the button
        for side in [-1.0, 1.0] {
            let top = [m[0] + side * 0.62 * s, m[1] + 0.25 * s];
            let notch = [m[0] + side * 1.0 * s, m[1] - 0.4 * s];
            let foot = [m[0] + side * 0.12 * s, vy - 0.2 * s];
            self.seg(tn, top, notch, 0.035 * s, CUT);
            self.seg(tn, notch, foot, 0.035 * s, CUT);
            // a fold where the sleeve meets the coat, and one down the chest
            let jj = 0.08 * h.signed() as f64 * s;
            self.seg(
                tn,
                [m[0] + side * 1.55 * s, m[1] - 0.3 * s + jj],
                [m[0] + side * 1.35 * s, bottom + 0.3 * s],
                0.03 * s,
                CUT,
            );
        }
        // the button
        self.ring(
            [m[0] * tn.0, (vy - 0.42 * s) * tn.0],
            0.07 * s,
            0.025 * s,
            CUT,
        );
        // the tie: knotted under the collar, down the shirt, its stripes cut
        let knot = [m[0], m[1] + 0.12 * s];
        let tip = [m[0], vy + 0.05 * s];
        self.seg(tn, knot, tip, 0.12 * s, INK);
        self.disc(tn.p(knot), 0.15 * s, INK);
        for k in 0..2 {
            let y = knot[1] - (0.4 + 0.3 * k as f64) * s;
            self.seg(
                tn,
                [m[0] - 0.1 * s, y + 0.06 * s],
                [m[0] + 0.1 * s, y - 0.06 * s],
                0.022 * s,
                CUT,
            );
        }
    }

    /// The neck, the face (its features cut in a few strokes) and the hat over it.
    fn head(&mut self, tn: Turn, hc: [f64; 2], m: [f64; 2], s: f64, bow: f64, h: &mut Hand) {
        let tall = 0.7 * (1.0 - 0.2 * bow);
        for (grow, what) in [(0.11, CUT), (0.0, INK)] {
            self.seg(
                tn,
                [m[0], m[1] + 0.15 * s],
                [hc[0], hc[1] - 0.3 * s],
                0.3 * s + grow,
                what,
            );
            for side in [-1.0, 1.0] {
                self.disc(
                    tn.p([hc[0] + side * 0.6 * s, hc[1] + 0.02 * s]),
                    0.15 * s + grow,
                    what,
                );
            }
            self.oval(tn, hc, [0.0, 1.0], tall * s + grow, 0.57 * s + grow, what);
        }
        // the collar's two points, white either side of the knot
        for side in [-1.0, 1.0] {
            self.seg(
                tn,
                [m[0] + side * 0.42 * s, m[1] + 0.34 * s],
                [m[0] + side * 0.12 * s, m[1] - 0.02 * s],
                0.08 * s,
                CUT,
            );
        }
        // the face's features as the gouge finds them: the lit cheek, the nose's ridge and its wing, the
        // lips, the brow under the brim and the eyes' lids
        let y = |k: f64| hc[1] + k * tall / 0.7 * s;
        let j = 0.02 * h.signed() as f64 * s;
        self.seg(
            tn,
            [hc[0] - 0.42 * s, y(0.2)],
            [hc[0] - 0.46 * s, y(-0.05)],
            0.03 * s,
            CUT,
        );
        self.seg(
            tn,
            [hc[0] - 0.46 * s, y(-0.05)],
            [hc[0] - 0.36 * s, y(-0.35)],
            0.03 * s,
            CUT,
        );
        self.seg(
            tn,
            [hc[0] + 0.04 * s, y(0.14)],
            [hc[0] - 0.03 * s + j, y(-0.18)],
            0.035 * s,
            CUT,
        );
        self.seg(
            tn,
            [hc[0] - 0.13 * s, y(-0.24)],
            [hc[0] + 0.06 * s, y(-0.27)],
            0.025 * s,
            CUT,
        );
        self.seg(
            tn,
            [hc[0] - 0.2 * s, y(-0.43)],
            [hc[0] + 0.17 * s, y(-0.41) + j],
            0.03 * s,
            CUT,
        );
        self.seg(
            tn,
            [hc[0] - 0.1 * s, y(-0.53)],
            [hc[0] + 0.06 * s, y(-0.53)],
            0.02 * s,
            CUT,
        );
        if bow < 0.6 {
            for side in [-1.0, 1.0] {
                let e = [hc[0] + side * 0.24 * s, y(0.14)];
                self.seg(
                    tn,
                    [e[0] - 0.08 * s, e[1]],
                    [e[0] + 0.08 * s, e[1] - 0.02 * s],
                    0.022 * s,
                    CUT,
                );
            }
        }
        self.hat(tn, [hc[0], y(0.5)], s, h);
    }

    /// A felt hat seen from in front and above: the brim's oval, its front edge catching the light, the
    /// crown with its band and the pinch in its front, the dent along its top.
    fn hat(&mut self, tn: Turn, c: [f64; 2], s: f64, h: &mut Hand) {
        for (grow, what) in [(0.11, CUT), (0.0, INK)] {
            self.oval(tn, c, [1.0, 0.0], 1.32 * s + grow, 0.44 * s + grow, what);
        }
        // the brim's front edge, cut as a long curve just inside it
        let n = 9;
        let mut last: Option<[f64; 2]> = None;
        for k in 0..=n {
            let a = std::f64::consts::PI * (1.12 + 0.76 * k as f64 / n as f64);
            let p = [c[0] + a.cos() * 1.2 * s, c[1] + a.sin() * 0.33 * s];
            if let Some(q) = last {
                self.seg(tn, q, p, 0.03 * s, CUT);
            }
            last = Some(p);
        }
        // the crown: from the band up, narrowing a little
        let y0 = c[1] + 0.05 * s;
        let top = c[1] + 0.85 * s;
        for (grow, what) in [(0.1, CUT), (0.0, INK)] {
            let rows = 6;
            for k in 0..rows {
                let f = k as f64 / (rows - 1) as f64;
                let y = y0 + f * (top - y0);
                let half = (0.82 - 0.16 * f) * s + grow;
                let r = 0.12 * s + grow;
                self.seg(tn, [c[0] - half + r, y], [c[0] + half - r, y], r, what);
            }
        }
        // the dent along the top, and the pinch either side of the front
        self.disc(tn.p([c[0], top + 0.14 * s]), 0.15 * s, CUT);
        self.seg(
            tn,
            [c[0], top - 0.02 * s],
            [c[0], top - 0.3 * s],
            0.035 * s,
            CUT,
        );
        for side in [-1.0, 1.0] {
            let jj = 0.03 * h.signed() as f64 * s;
            self.seg(
                tn,
                [c[0] + side * 0.36 * s, top - 0.08 * s],
                [c[0] + side * 0.22 * s, top - 0.42 * s + jj],
                0.03 * s,
                CUT,
            );
        }
        // the band: its two edges cut, and the bow on his left
        for k in [0.1, 0.34] {
            self.seg(
                tn,
                [c[0] - 0.8 * s, y0 + k * s],
                [c[0] + 0.8 * s, y0 + k * s],
                0.025 * s,
                CUT,
            );
        }
        self.disc(tn.p([c[0] - 0.55 * s, y0 + 0.22 * s]), 0.06 * s, CUT);
    }

    /// The upper arm, shoulder to elbow, its sleeve cut round.
    fn upper(&mut self, tn: Turn, a: &Arm, s: f64) {
        self.seg(tn, a.shoulder, a.elbow, 0.47 * s + 0.11, CUT);
        self.seg(tn, a.shoulder, a.elbow, 0.47 * s, INK);
        // the crook of the elbow
        let d = unit(sub(a.elbow, a.shoulder));
        let p = along(a.elbow, d, -0.25 * s);
        self.seg(
            tn,
            along(p, [-d[1], d[0]], -0.25 * s),
            along(p, [-d[1], d[0]], 0.1 * s),
            0.025 * s,
            CUT,
        );
    }

    /// The forearm from the elbow to the shirt's cuff, and the hand (flat on the table, or turned on its side
    /// to shake).
    fn fore(&mut self, tn: Turn, a: &Arm, s: f64, shake: f64, hand: bool, seed: u64) {
        let (pe, pw, tip, lift, side) = (a.elbow, a.wrist, a.tip, a.lift, a.side);
        let fd = unit(sub(pw, pe));
        // the forearm's own edge cut only from past the elbow, so the sleeve bends there unbroken
        let past = along(pe, fd, 0.45 * s);
        self.seg(tn, past, pw, 0.38 * s + 0.11, CUT);
        self.seg(tn, pe, pw, 0.38 * s, INK);
        self.disc(tn.p(pe), 0.42 * s, INK);
        // the sleeve's folds: a few cuts near the elbow and along the forearm
        let mut h = Hand::new(seed ^ 0x31);
        let fl = (pw[0] - pe[0]).hypot(pw[1] - pe[1]);
        let n = [-fd[1], fd[0]];
        for k in 0..3 {
            let p = along(pe, fd, (0.15 + 0.2 * k as f64) * fl.min(2.0 * s));
            let t = 0.25 * h.signed() as f64;
            let a = along(along(p, n, -0.2 * s), fd, t * 0.1 * s);
            self.seg(tn, a, along(p, n, 0.12 * s), 0.025 * s, CUT);
        }
        // the shirt's cuff, white between the sleeve and the hand
        let cuff = along(pw, fd, -0.1 * s);
        self.seg(
            tn,
            along(cuff, n, -0.34 * s),
            along(cuff, n, 0.34 * s),
            0.08 * s,
            CUT,
        );
        if hand {
            let grow = 1.0 + 0.1 * lift;
            if shake > 0.5 {
                self.offered(tn, pw, tip, s * grow, side);
            } else {
                self.hand(tn, pw, tip, s * grow, side, seed);
            }
        }
    }

    /// A hand flat on the table or a cap, its back seen: the palm, four fingers with the gaps between them
    /// cut, the thumb toward his middle, the knuckles nicked.
    fn hand(&mut self, tn: Turn, wrist: [f64; 2], tip: [f64; 2], s: f64, side: f64, seed: u64) {
        let d = unit(sub(tip, wrist));
        let mut n = [-d[1], d[0]];
        // n toward his middle (the thumb's side)
        if n[0] * side > 0.0 {
            n = [-n[0], -n[1]];
        }
        let pc = along(wrist, d, 0.38 * s);
        for (grow, what) in [(0.1, CUT), (0.0, INK)] {
            self.oval(tn, pc, d, 0.38 * s + grow, 0.34 * s + grow, what);
            let th0 = along(along(pc, n, 0.22 * s), d, -0.1 * s);
            self.seg(
                tn,
                th0,
                along(along(pc, n, 0.46 * s), d, 0.22 * s),
                0.1 * s + grow,
                what,
            );
        }
        let mut h = Hand::new(seed ^ 0x77);
        for k in 0..4 {
            let off = (k as f64 - 1.5) * 0.15 * s;
            let base = along(along(pc, d, 0.2 * s), n, off);
            let l = (0.5 - 0.1 * (k as f64 - 1.2).abs() + 0.03 * h.signed() as f64) * s;
            self.seg(tn, base, along(base, d, l), 0.1 * s, CUT);
            self.seg(tn, base, along(base, d, l), 0.075 * s, INK);
        }
        // the knuckles: a nick each, the light on the back of the hand
        for k in 0..4 {
            let off = (k as f64 - 1.5) * 0.15 * s;
            let p = along(along(pc, d, 0.16 * s), n, off);
            self.seg(tn, p, along(p, d, 0.07 * s), 0.02 * s, CUT);
        }
        let e = along(pc, n, -0.24 * s);
        self.seg(
            tn,
            along(e, d, -0.2 * s),
            along(e, d, 0.12 * s),
            0.025 * s,
            CUT,
        );
    }

    /// A hand held out to shake: on its side, the fingers together, the thumb up.
    fn offered(&mut self, tn: Turn, wrist: [f64; 2], tip: [f64; 2], s: f64, side: f64) {
        let d = unit(sub(tip, wrist));
        let mut n = [-d[1], d[0]];
        if n[0] * side > 0.0 {
            n = [-n[0], -n[1]];
        }
        let pc = along(wrist, d, 0.35 * s);
        for (grow, what) in [(0.1, CUT), (0.0, INK)] {
            self.oval(tn, pc, d, 0.4 * s + grow, 0.22 * s + grow, what);
            self.seg(
                tn,
                along(pc, d, 0.2 * s),
                along(pc, d, 0.75 * s),
                0.14 * s + grow,
                what,
            );
        }
        // the fingers' line, and the thumb along the top, outlined
        self.seg(
            tn,
            along(pc, d, 0.25 * s),
            along(pc, d, 0.7 * s),
            0.02 * s,
            CUT,
        );
        let t0 = along(along(pc, n, 0.16 * s), d, -0.15 * s);
        let t1 = along(along(pc, n, 0.2 * s), d, 0.3 * s);
        self.seg(tn, t0, t1, 0.12 * s, CUT);
        self.seg(tn, t0, t1, 0.08 * s, INK);
    }

    /// Two right hands clasped at `c` (the board's frame), the arms coming from either end: the grip, each
    /// one's fingers round the other's hand, the two thumbs crossed over it.
    pub fn clasp(&mut self, c: [f64; 2], s: f64) {
        let tn = Turn(1.0);
        for (grow, what) in [(0.11, CUT), (0.0, INK)] {
            self.oval(tn, c, [0.0, 1.0], 0.62 * s + grow, 0.4 * s + grow, what);
        }
        for side in [-1.0, 1.0] {
            // the fingers wrapped round the far side of the other's hand: the gaps between them cut
            for k in 0..3 {
                let y = c[1] + side * (0.05 + 0.13 * k as f64) * s;
                let x = c[0] + side * 0.4 * s;
                self.seg(
                    tn,
                    [x, y],
                    [x - side * 0.17 * s, y + side * 0.02 * s],
                    0.022 * s,
                    CUT,
                );
            }
            // the thumbs: over the top, each from its own hand's side
            let t0 = [c[0] - side * 0.12 * s, c[1] + side * 0.42 * s];
            let t1 = [c[0] + side * 0.1 * s, c[1] + side * 0.02 * s];
            self.seg(tn, t0, t1, 0.12 * s, CUT);
            self.seg(tn, t0, t1, 0.08 * s, INK);
        }
    }
}
