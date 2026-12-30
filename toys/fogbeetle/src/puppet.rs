//! What is drawn over the set in shapes (`Painter`): the puppet's legs (lacquered rods with wooden ball
//! joints, painted in its player's enamel once it is theirs) and feelers, the beads of fog water on its back, the fog's drops on the wind,
//! and the beetles kept at the dune's foot. Its body is the set's (`set.wgsl`). Everything is in pixels.

use crate::dune::{self, Bead, Dune, Mote, Phase, PLAYERS};
use toy_kit::paint::Painter;

/// The enamels (as field workers mark beetles) its ball joints are painted in, that tell the players apart.
pub const COLOURS: [[f32; 3]; PLAYERS] = [
    [0.98, 0.76, 0.1],
    [0.88, 0.2, 0.12],
    [0.18, 0.42, 0.9],
    [0.3, 0.72, 0.32],
];
/// Where the crest is down the screen, as the set has it (`set.wgsl` CREST).
pub const CREST: f64 = 0.5;
pub use dune::FULL;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// The target (px).
    pub size: [f64; 2],
}

impl View {
    /// The beetle's length (px).
    pub fn length(&self) -> f64 {
        (self.size[0] * 0.5).min(self.size[1] * 0.24).max(1.0)
    }
    /// The near dune's height (px down) at x: as `set.wgsl` dune_y.
    pub fn dune_y(&self, x: f64) -> f64 {
        let [w, h] = self.size;
        let d = x - w * 0.5;
        let k = w * 0.06;
        let (s1, s2) = (0.22, 0.67);
        h * CREST + (s2 - s1) * 0.5 * d + (s1 + s2) * 0.5 * ((d * d + k * k).sqrt() - k)
    }
    /// Where the beetle stands on the crest (px across): a little to windward of the brink.
    pub fn stand(&self) -> f64 {
        self.size[0] * 0.5 - self.length() * 0.12
    }
    /// Where the kept beetle of `player` stands (px, its middle) and its length: every other one a step
    /// further back up the sand, so they can be big and still all fit across.
    pub fn slot(&self, player: usize) -> ([f64; 2], f64) {
        let [w, h] = self.size;
        let l = (self.length() * 0.9).min(w * 0.26);
        let back = (player % 2) as f64 * l * 0.3;
        (
            [
                w * (0.17 + 0.235 * player as f64),
                h * 0.89 - l * 0.3 - back,
            ],
            l,
        )
    }
}

/// The air as photographed: the wind (lengths a second), the gust and the fog.
#[derive(Clone, Copy, Debug, Default)]
pub struct Air {
    pub wind: f64,
    pub gust: f64,
    pub fog: f64,
}

/// The puppet as photographed: its middle (px), length (px), angle (degrees, head down), belly (0..1),
/// how far its legs have walked (strides) and whether it is tumbling (its spin, radians).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub at: [f64; 2],
    pub length: f64,
    pub angle: f64,
    pub belly: f64,
    pub stride: f64,
    pub spin: Option<f64>,
    pub lamps: f64,
    /// Whose it is: its ball joints painted in that player's enamel.
    pub paint: Option<usize>,
}

impl Pose {
    /// From the beetle's frame (lengths, x toward its tail, y up) to the screen (px).
    pub fn to_screen(&self, p: [f64; 2]) -> [f64; 2] {
        let a = (self.angle.to_radians()) + self.spin.unwrap_or(0.0);
        let (s, c) = a.sin_cos();
        let (x, y) = (p[0] * c - p[1] * s, p[0] * s + p[1] * c);
        [self.at[0] + x * self.length, self.at[1] - y * self.length]
    }
}

fn f(v: [f64; 2]) -> [f32; 2] {
    [v[0] as f32, v[1] as f32]
}

/// A two-rod leg from `hip` to `foot` (px), the knee bent up and out: each rod `rod` long.
fn knee(hip: [f64; 2], foot: [f64; 2], rod: f64, out: f64) -> [f64; 2] {
    let d = [foot[0] - hip[0], foot[1] - hip[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let reach = (l * 0.5).min(rod);
    let h = (rod * rod - reach * reach).max(0.0).sqrt();
    let m = [hip[0] + d[0] * 0.5, hip[1] + d[1] * 0.5];
    // perpendicular, toward up and out
    let mut p = [-d[1] / l, d[0] / l];
    if p[1] > 0.0 || (p[1] == 0.0 && p[0] * out < 0.0) {
        p = [-p[0], -p[1]];
    }
    [m[0] + p[0] * h, m[1] + p[1] * h]
}

const LACQUER: [f32; 4] = [0.035, 0.03, 0.026, 1.0];
const JOINT: [f32; 4] = [0.36, 0.25, 0.17, 1.0];

/// A lacquered rod with its highlight.
fn rod(p: &mut Painter, a: [f64; 2], b: [f64; 2], r: f32, shade: f32) {
    let c = [
        LACQUER[0] * shade,
        LACQUER[1] * shade,
        LACQUER[2] * shade,
        1.0,
    ];
    p.line(f(a), f(b), r, 0.8, c);
    let hl = [a[0] - r as f64 * 0.35, a[1] - r as f64 * 0.35];
    let hb = [b[0] - r as f64 * 0.35, b[1] - r as f64 * 0.35];
    p.line(f(hl), f(hb), r * 0.22, 0.8, [1.0, 0.92, 0.8, 0.28 * shade]);
}

/// The wood of a ball joint, or the enamel it is painted in once the beetle is a player's.
fn wood(paint: Option<usize>) -> [f32; 3] {
    match paint {
        Some(k) => {
            let c = COLOURS[k % PLAYERS];
            [
                0.8 * c[0] + 0.2 * JOINT[0],
                0.8 * c[1] + 0.2 * JOINT[1],
                0.8 * c[2] + 0.2 * JOINT[2],
            ]
        }
        None => [JOINT[0], JOINT[1], JOINT[2]],
    }
}

fn joint(p: &mut Painter, at: [f64; 2], r: f32, shade: f32, c: [f32; 3]) {
    p.disc(
        f(at),
        r,
        0.8,
        [c[0] * shade, c[1] * shade, c[2] * shade, 1.0],
    );
    p.disc(
        [at[0] as f32 - r * 0.3, at[1] as f32 - r * 0.3],
        r * 0.35,
        0.8,
        [1.0, 0.9, 0.75, 0.5 * shade],
    );
}

/// The legs and feelers of the hero (the body is the set's): `ground` gives the sand's height at x.
pub fn legs(p: &mut Painter, pose: &Pose, ground: impl Fn(f64) -> f64) {
    let l = pose.length;
    let r = (l * 0.024).max(1.0) as f32;
    // hips along its underside (x toward its tail), and where each foot stands, ahead or behind
    const HIPS: [(f64, f64); 3] = [(-0.36, -0.06), (-0.12, -0.08), (0.12, -0.08)];
    const REACH: [f64; 3] = [-0.2, -0.02, 0.24];
    for side in [1.0f32, 0.0] {
        // the far legs (side 0) a little behind and darker
        let shade = if side > 0.5 { 1.0 } else { 0.55 };
        let shift = if side > 0.5 { 0.0 } else { 0.06 };
        for k in 0..3 {
            let hip = pose.to_screen([HIPS[k].0 + shift, HIPS[k].1]);
            let phase = pose.stride + k as f64 * 0.33 + side as f64 * 0.5;
            let step = (phase * std::f64::consts::TAU).sin();
            let foot = if let Some(spin) = pose.spin {
                // tumbling: the legs reach about
                let a = spin * 1.7 + k as f64 * 2.1 + side as f64;
                [hip[0] + a.cos() * l * 0.4, hip[1] + a.sin() * l * 0.4]
            } else {
                let fx = hip[0] + (REACH[k] + shift * 0.5) * l + step * l * 0.05;
                let lift = if pose.stride != 0.0 {
                    step.max(0.0) * l * 0.03
                } else {
                    0.0
                };
                [fx, ground(fx) - lift]
            };
            let kn = knee(hip, foot, l * 0.21, -(REACH[k]).signum());
            rod(p, hip, kn, r * 1.15, shade);
            rod(p, kn, foot, r, shade);
            joint(p, kn, r * 1.5, shade, wood(pose.paint));
            joint(p, hip, r * 1.3, shade, wood(None));
            // the foot's claw
            p.line(
                f(foot),
                f([foot[0] - l * 0.03, foot[1]]),
                r * 0.6,
                0.8,
                LACQUER,
            );
        }
    }
    // its eye, a glass bead set in the carved head
    let eye = pose.to_screen([-0.655, 0.0]);
    let er = (l * 0.022).max(1.0) as f32;
    p.disc(f(eye), er, 0.8, [0.12, 0.1, 0.08, 1.0]);
    p.disc(
        [eye[0] as f32 - er * 0.3, eye[1] as f32 - er * 0.35],
        er * 0.35,
        0.6,
        [1.0, 0.95, 0.85, 0.85],
    );
    // the feelers, two jointed rods forward from the head
    for (k, lift) in [(0, 0.1), (1, 0.03)] {
        let base = pose.to_screen([-0.66, 0.0]);
        let mid = pose.to_screen([-0.8, lift]);
        let tip = pose.to_screen([-0.93, lift + 0.07 + 0.02 * k as f64]);
        rod(p, base, mid, r * 0.7, 1.0);
        rod(p, mid, tip, r * 0.6, 1.0);
        joint(p, mid, r * 0.9, 1.0, wood(pose.paint));
    }
}

/// The beads of fog water on its back, each a glass bead as big as it holds, a running one leaving a wet
/// trail behind it up the back.
pub fn beads(p: &mut Painter, pose: &Pose, beads: &[Bead]) {
    let l = pose.length;
    let on_back = |u: f64, lift: f64| {
        let x = dune::along(u.clamp(0.0, 1.0));
        pose.to_screen([x, dune::back_at(x) + lift])
    };
    for b in beads.iter().filter(|b| b.v > 0.0) {
        let size = dune::BEAD * b.v.cbrt();
        let r = (size * 1.15 * l).max(2.5) as f32;
        if b.run > 0.02 {
            // the wet trail: the lacquer darkened and shining where it has run
            let tail = (b.run * 0.8).min(0.3);
            let mut a = on_back(b.u, 0.005);
            for k in 1..=4 {
                let c = on_back(b.u + tail * k as f64 / 4.0, 0.005);
                let fade = 1.0 - k as f32 / 5.0;
                p.line(
                    f(a),
                    f(c),
                    r * 0.5 * fade,
                    0.8,
                    [0.85, 0.92, 0.96, 0.6 * fade],
                );
                a = c;
            }
        }
        let at = f(on_back(b.u, size * 0.5));
        p.disc(at, r, 0.9, [0.7, 0.8, 0.86, 0.5]);
        p.ring(at, r * 0.85, r * 0.3, 0.9, [0.15, 0.18, 0.2, 0.4]);
        p.disc(
            [at[0] - r * 0.35, at[1] - r * 0.4],
            r * 0.3,
            0.8,
            [1.0, 1.0, 1.0, 0.95],
        );
    }
}

/// Fog settling thick on a back turned well into the wind (`catching` 0..1), and the last gulp: the
/// drop that ran off the front of the back carried over the head into its mouth (`sip` s ago), and those
/// pooled at the front waiting to follow it.
pub fn drinking(p: &mut Painter, pose: &Pose, air: (f64, f64), sip: f64, drops: f64, pool: f64) {
    let (catching, fog) = air;
    let l = pose.length;
    let a = (catching.clamp(0.0, 1.2) * fog.clamp(0.0, 1.0)) as f32;
    if a > 0.02 {
        for k in 0..7 {
            let u = k as f64 / 6.0;
            let x = dune::along(u);
            let at = pose.to_screen([x, dune::back_at(x) + 0.03]);
            let r = (l * (0.08 + 0.035 * (k % 3) as f64)) as f32;
            p.disc(f(at), r, r * 0.9, [0.93, 0.95, 0.97, 0.36 * a]);
        }
    }
    let glass = |p: &mut Painter, at: [f64; 2], r: f32| {
        p.disc(f(at), r, 0.9, [0.7, 0.8, 0.86, 0.62]);
        p.ring(f(at), r * 0.85, r * 0.3, 0.9, [0.15, 0.18, 0.2, 0.45]);
        p.disc(
            [at[0] as f32 - r * 0.35, at[1] as f32 - r * 0.4],
            r * 0.3,
            0.8,
            [1.0, 1.0, 1.0, 0.95],
        );
    };
    let size = |drops: f64| (dune::BEAD * drops.max(1.0).cbrt() * 1.5).max(0.05) * l;
    // the beads that ran off the front, pooled there while the one before them goes down
    if pool > 0.0 {
        glass(p, pose.to_screen(gulp_path(0.0)), size(pool) as f32);
    }
    if sip < dune::GULP {
        let k = sip / dune::GULP;
        let r = (size(drops) * (1.0 - 0.7 * smooth(0.8, 1.0, k))) as f32;
        // the wet way it came, darkened and shining behind it
        let mut a = pose.to_screen(gulp_path(0.0));
        let steps = 10;
        for i in 1..=steps {
            let u = k.min(0.97) * i as f64 / steps as f64;
            let b = pose.to_screen(gulp_path(u));
            let fade = 0.3 + 0.7 * i as f32 / steps as f32;
            p.line(
                f(a),
                f(b),
                r * 0.45 * fade,
                0.8,
                [0.85, 0.92, 0.96, 0.6 * fade],
            );
            a = b;
        }
        if k < 0.97 {
            glass(p, pose.to_screen(gulp_path(k)), r);
        }
        // and the mouth glistens as it swallows
        let mouth = pose.to_screen(gulp_path(1.0));
        let shine = (smooth(0.8, 0.92, k) * (1.0 - smooth(0.95, 1.0, k))) as f32;
        p.disc(
            f(mouth),
            (l * 0.045) as f32,
            (l * 0.035) as f32,
            [1.0, 1.0, 0.95, 0.9 * shine],
        );
    }
}

/// The way a drop goes from the front of its back to its mouth (`k` 0..1), in the beetle's frame:
/// down the front of its wing cases, over its shield and down its face.
fn gulp_path(k: f64) -> [f64; 2] {
    let x0 = dune::along(0.0);
    let pts = [
        [x0, dune::back_at(x0) + 0.02],
        [-0.52, 0.15],
        [-0.6, 0.1],
        [-0.68, 0.035],
        [-0.71, -0.045],
    ];
    // slow over the back, quicker down the face
    let t = (k * k * 0.4 + k * 0.6) * (pts.len() - 1) as f64;
    let i = (t.floor() as usize).min(pts.len() - 2);
    lerp2(pts[i], pts[i + 1], (t - i as f64).clamp(0.0, 1.0))
}

/// The fog on the wind: soft banks of it drifting across, thicker in some places than others, each with
/// the glint of its drops, bending round the beetle as the air does (the drops that meet it are caught).
pub fn motes(
    p: &mut Painter,
    view: &View,
    middle: [f64; 2],
    air: &Air,
    motes: &[Mote],
    blown: f64,
) {
    let l = view.length();
    let a = (0.6 + 0.4 * air.gust) * air.fog.clamp(0.0, 1.0);
    if a <= 0.01 {
        return;
    }
    // the air parts round its body, a body's length across
    let r2 = 0.45 * 0.45;
    let speck = (l * 0.006).max(0.9) as f32;
    for (k, m) in motes.iter().enumerate().filter(|(_, m)| m.alive) {
        let y = m.y - 0.1;
        let dy = y * r2 / (m.x * m.x + y * y + 0.12);
        let x = middle[0] + m.x * l;
        let y = middle[1] - (m.y + dy) * l;
        // where it came from on the wind, so a bank keeps together as it drifts
        let s = m.x - blown;
        let bank = (0.5 + 0.5 * (s * 0.9).sin() * (s * 0.37 + m.y * 0.8).cos()).powi(2);
        let h = ((k as f64 * 0.618_034).fract() * 0.8 + 0.6) * l;
        let r = (h * 0.3) as f32;
        p.disc(
            [x as f32, y as f32],
            r,
            r,
            [0.93, 0.94, 0.96, (0.02 + 0.07 * bank) as f32 * a as f32],
        );
        p.disc(
            [x as f32, y as f32],
            speck,
            0.8,
            [1.0, 1.0, 1.0, (0.25 + 0.35 * bank) as f32 * a as f32],
        );
    }
}

/// A gust coming in the fog: a front of thicker fog rolling in from upwind (the left), leaning ahead
/// at the top where the wind is freest, reaching the beetle `until` s from now and passing on; `peak` its strength.
pub fn squall(p: &mut Painter, view: &View, middle: [f64; 2], until: f64, peak: f64, fog: f64) {
    let l = view.length();
    let x = -until * dune::FRONT_SPEED;
    // it thickens as it nears, and thins once it has passed
    let a = (peak * fog.clamp(0.0, 1.0)) as f32
        * (1.0 - smooth(dune::GUST_LEAD * 0.6, dune::GUST_LEAD, until)) as f32
        * (1.0 - smooth(-0.3, -1.5, until)) as f32;
    if a <= 0.01 {
        return;
    }
    for k in 0..14 {
        let y = -0.3 + k as f64 * 0.13;
        let h = (k as f64 * 0.618_034).fract();
        // the front leans ahead where the wind is freest, high over the dune, and billows
        let lean = 0.28 * y + 0.1 * (y * 3.1 + until * 2.0).sin() + (h - 0.5) * 0.12;
        let high = (1.0 - smooth(0.6, 1.5, y)) as f32;
        // the billow at its edge, and the thicker fog it drives, behind it
        for (back, size, alpha) in [(0.0, 0.26, 0.12), (0.45, 0.36, 0.065), (0.95, 0.44, 0.035)] {
            let at = [middle[0] + (x + lean - back) * l, middle[1] - y * l];
            let r = (l * (size + 0.08 * h)) as f32;
            p.disc(f(at), r, r, [0.95, 0.96, 0.97, alpha * a * high]);
        }
    }
}

/// A kept beetle at its place by the dune's foot, its joints in its player's enamel and its belly as full
/// as it drank: swollen round with clear water and shining if it drank well, a flat line of
/// plates under its cases if it didn't. Each has its own small lamp, so they stay lit as the set dims.
pub fn kept(p: &mut Painter, at: [f64; 2], l: f64, drank: f64, player: usize, lamps: f64) {
    let s = lamps.clamp(0.0, 1.0).max(0.85) as f32;
    let belly = (drank / FULL).clamp(0.0, 1.25);
    let w = belly.min(1.0) as f32;
    let c = [LACQUER[0] * s, LACQUER[1] * s, LACQUER[2] * s, 1.0];
    let ground = at[1] + l * 0.3;
    let br = l * (0.025 + 0.3 * belly);
    let bw = l * (0.34 + 0.08 * belly);
    // the cases' underside: the body rides up on a full belly
    let y = ground - l * 0.15 - br;
    let x0 = at[0] + l * 0.06;
    p.line(
        f([at[0] - l * 0.4, ground]),
        f([at[0] + l * 0.3, ground]),
        (l * 0.04) as f32,
        (l * 0.06) as f32,
        [0.1, 0.05, 0.02, 0.35 * s],
    );
    // the far legs, then the belly, the cases, the head, then the near legs over them
    let legs = |p: &mut Painter, far: bool| {
        let shade = if far { 0.6 } else { 1.0 };
        for k in 0..3 {
            let hx = at[0] + (k as f64 - 1.0) * l * 0.2 + if far { l * 0.04 } else { 0.0 };
            let fx = hx + (k as f64 - 1.0) * l * 0.16;
            let hip = [hx, y + br * 0.2];
            let foot = [fx, ground];
            let kn = knee(hip, foot, (ground - y) * 0.62 + l * 0.02, -(k as f64 - 1.0));
            let r = (l * 0.028).max(0.8) as f32;
            rod(p, hip, kn, r, shade * s);
            rod(p, kn, foot, r * 0.85, shade * s);
            joint(p, kn, r * 1.6, shade * s, wood(Some(player)));
        }
    };
    legs(p, true);
    kept_belly(p, [x0, y], bw, br, w, s);
    // the wing cases, the shield and head
    p.line(
        f([at[0] - l * 0.2, y - l * 0.07]),
        f([at[0] + l * 0.22, y - l * 0.07]),
        (l * 0.13) as f32,
        0.9,
        c,
    );
    p.disc(
        f([at[0] - l * 0.43, y - l * 0.04]),
        (l * 0.1) as f32,
        0.9,
        c,
    );
    p.disc(
        f([at[0] - l * 0.56, y - l * 0.01]),
        (l * 0.065) as f32,
        0.9,
        c,
    );
    p.line(
        f([at[0] - l * 0.15, y - l * 0.17]),
        f([at[0] + l * 0.14, y - l * 0.18]),
        (l * 0.025) as f32,
        1.5,
        [1.0, 0.92, 0.8, 0.4 * s],
    );
    legs(p, false);
}

/// A kept beetle's belly (its middle `at`, half its width `bw` and its depth `br`, px), as full of clear
/// water as `w` (0..1), lit `s`.
fn kept_belly(p: &mut Painter, at: [f64; 2], bw: f64, br: f64, w: f32, s: f32) {
    let [x0, y] = at;
    let belly = w;
    let water = |a: f32, b: f32| (a + (b - a) * w) * s;
    let half = (bw - br).max(0.0);
    p.line(
        f([x0 - half, y]),
        f([x0 + half, y]),
        br as f32,
        0.9,
        [water(0.09, 0.1), water(0.06, 0.22), water(0.045, 0.26), 1.0],
    );
    if belly > 0.05 {
        // the sand's light coming through the clear water, brightest at the bottom of the swell, and the
        // water's level surface inside it
        p.line(
            f([x0 - half * 0.8, y + br * 0.6]),
            f([x0 + half * 0.8, y + br * 0.6]),
            (br * 0.5) as f32,
            (br * 0.45) as f32,
            [0.55 * s, 0.85 * s, 0.88 * s, 0.5 * w],
        );
        p.line(
            f([x0 - half * 0.9, y + br * 0.3]),
            f([x0 + half * 0.9, y + br * 0.3]),
            (br * 0.05).max(0.7) as f32,
            0.8,
            [0.85 * s, 0.97 * s, 1.0 * s, 0.8 * w],
        );
        // the stretched pale joints between its plates
        for k in 0..5 {
            let x = x0 + (k as f64 - 2.0) * bw * 0.36;
            let dy = br * (1.0 - ((x - x0) / bw).powi(2)).max(0.0).sqrt();
            p.line(
                f([x, y + dy * 0.2]),
                f([x, y + dy * 0.85]),
                (br * 0.04).max(0.6) as f32,
                0.8,
                [0.8 * s, 0.78 * s, 0.7 * s, 0.6 * w],
            );
        }
        // the lamp's window on the swell
        p.disc(
            f([x0 + bw * 0.35, y + br * 0.35]),
            (br * 0.22) as f32,
            (br * 0.12) as f32,
            [1.0, 0.98, 0.92, 0.9 * w * s],
        );
    }
}

/// The hero's pose on the set this moment: on the crest, climbing, tumbling or shown.
pub fn pose(view: &View, d: &Dune, shown_angle: f64) -> Pose {
    let l = view.length();
    let [w, h] = view.size;
    let crest = [view.stand(), view.dune_y(view.stand())];
    let belly = d.belly();
    let standing = |angle: f64| Pose {
        at: [crest[0], crest[1] - d.lift() * l],
        length: l,
        angle,
        belly,
        stride: 0.0,
        spin: None,
        lamps: 1.0,
        paint: d.player,
    };
    match d.phase {
        Phase::Climb => {
            let k = (d.t / dune::CLIMB).clamp(0.0, 1.0);
            let x = crest[0] + (1.0 - k) * l * 1.1;
            let lamps = (0.65 + d.t / 0.4).min(1.0);
            Pose {
                at: [x, view.dune_y(x) - dune::STANCE * l],
                angle: -18.0 * (1.0 - k),
                stride: d.t * 2.5,
                lamps,
                ..standing(0.0)
            }
        }
        Phase::Bask => match d.tumble {
            Some(at) => {
                let k = ((d.t - at) / dune::TUMBLE).clamp(0.0, 1.0);
                // down the slip face rolling, then back up on its feet
                let down = (k / 0.45).min(1.0);
                let up = ((k - 0.45) / 0.55).clamp(0.0, 1.0);
                let reach = l * 0.85 * (down - up);
                let x = crest[0] + reach;
                let rolling = down < 1.0;
                Pose {
                    at: [x, view.dune_y(x) - l * if rolling { 0.22 } else { 0.17 }],
                    angle: if rolling { 0.0 } else { -14.0 },
                    stride: d.t * 2.5,
                    spin: rolling.then_some(down * std::f64::consts::TAU * 1.5),
                    ..standing(0.0)
                }
            }
            None => standing(shown_angle),
        },
        Phase::Show(at) => {
            let k = d.t - at;
            let big = (l * 1.45).min(w * 0.55);
            let front = [w * 0.6, h * 0.66];
            let come = smooth(0.0, 1.6, k);
            // its belly filled up before you as the tune is played, a note a tenth
            let fill = smooth(0.5, 0.6 + 0.16 * (belly * 10.0).clamp(1.0, 10.0), k);
            let mut p = Pose {
                at: lerp2(standing(0.0).at, front, come),
                belly: belly * (0.25 + 0.75 * fill),
                length: l + (big - l) * come,
                angle: shown_angle * (1.0 - come),
                stride: if k < 1.6 { k * 2.5 } else { 0.0 },
                ..standing(0.0)
            };
            let go = smooth(3.8, 5.2, k);
            if go > 0.0 {
                // to its place by the foot if it was someone's, or off the set
                let (to, tl) = match d.player {
                    Some(pl) => view.slot(pl),
                    None => ([w * 1.3, h * 0.72], l),
                };
                p.at = lerp2(front, to, go);
                p.length = big + (tl - big) * go;
                p.stride = k * 2.5;
            }
            p.lamps = 1.0 - 0.35 * smooth(5.2, dune::SHOW, k);
            p
        }
    }
}

fn lerp2(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Sand trickling from under its feet down the slip face as it loses its hold (`slip` 0..1), the
/// photograph's number `n` placing the grains.
pub fn trickle(p: &mut Painter, view: &View, pose: &Pose, slip: f64, n: i64) {
    if slip < 0.05 {
        return;
    }
    let l = pose.length;
    let foot = pose.at[0] + l * 0.3;
    let count = (slip * 18.0) as i64;
    for k in 0..count {
        let h = ((k * 7919 + n * 104_729) % 1000) as f64 / 1000.0;
        let g = ((k * 6271 + n * 3571) % 1000) as f64 / 1000.0;
        let x = foot + h * l * 0.9;
        let y = view.dune_y(x) - l * 0.01 - g * l * 0.03;
        p.disc(
            f([x, y]),
            (l * 0.007).max(0.8) as f32,
            0.6,
            [0.72, 0.45, 0.26, 0.9],
        );
    }
}
