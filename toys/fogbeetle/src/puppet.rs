//! What is drawn over the set in shapes (`Painter`): the puppet's legs (lacquered rods with wooden ball
//! joints) and feelers, its paint mark, the beads of fog water on its back, the fog's drops on the wind,
//! and the beetles kept at the dune's foot. Its body is the set's (`set.wgsl`). Everything is in pixels.

use crate::dune::{self, Bead, Dune, Mote, Phase, PLAYERS};
use toy_kit::paint::Painter;

/// The painted marks (enamel dots, as field workers mark beetles) that tell the players apart.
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
    /// Where the kept beetle of `player` stands (px, its middle) and its length.
    pub fn slot(&self, player: usize) -> ([f64; 2], f64) {
        let [w, h] = self.size;
        let l = (self.length() * 0.5).min(w * 0.17);
        ([w * (0.17 + 0.22 * player as f64), h * 0.88 - l * 0.2], l)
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

fn joint(p: &mut Painter, at: [f64; 2], r: f32, shade: f32) {
    p.disc(
        f(at),
        r,
        0.8,
        [JOINT[0] * shade, JOINT[1] * shade, JOINT[2] * shade, 1.0],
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
            joint(p, kn, r * 1.5, shade);
            joint(p, hip, r * 1.3, shade);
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
        joint(p, mid, r * 0.9, 1.0);
    }
}

/// The player's paint mark on its back: filled once it is theirs, a faint ring for the next player before.
pub fn mark_dot(p: &mut Painter, pose: &Pose, player: Option<usize>, next: usize) {
    let x = dune::along(0.5);
    let at = pose.to_screen([x, dune::back_at(x) * 0.78]);
    let r = (pose.length * 0.035) as f32;
    match player {
        Some(k) => {
            let c = COLOURS[k % PLAYERS];
            p.disc(f(at), r, 1.0, [c[0], c[1], c[2], 1.0]);
            p.disc(
                [at[0] as f32 - r * 0.3, at[1] as f32 - r * 0.35],
                r * 0.3,
                1.0,
                [1.0, 1.0, 1.0, 0.6],
            );
        }
        None => {
            let c = COLOURS[next % PLAYERS];
            p.ring(f(at), r, r * 0.22, 1.0, [c[0], c[1], c[2], 0.55]);
        }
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
/// drop that ran off the front of the back carried over the head into its mouth (`sip` s ago).
pub fn drinking(p: &mut Painter, pose: &Pose, catching: f64, fog: f64, sip: f64, drops: f64) {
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
    const GULP: f64 = 0.5;
    if sip < GULP {
        let k = sip / GULP;
        let from = pose.to_screen([dune::along(0.0), dune::back_at(dune::along(0.0))]);
        let mouth = pose.to_screen([-0.7, -0.05]);
        let go = smooth(0.0, 0.7, k);
        let at = lerp2(from, mouth, go);
        let r =
            (dune::BEAD * drops.max(1.0).cbrt() * 1.15 * l).max(2.5) * (1.0 - smooth(0.6, 1.0, k));
        let r = r as f32;
        p.disc(f(at), r, 0.9, [0.7, 0.8, 0.86, 0.55]);
        p.disc(
            [at[0] as f32 - r * 0.35, at[1] as f32 - r * 0.4],
            r * 0.3,
            0.8,
            [1.0, 1.0, 1.0, 0.95],
        );
        // and the mouth glistens as it swallows
        let shine = (smooth(0.6, 0.8, k) * (1.0 - smooth(0.8, 1.0, k))) as f32;
        p.disc(
            f(mouth),
            (l * 0.03) as f32,
            (l * 0.03) as f32,
            [1.0, 1.0, 0.95, 0.8 * shine],
        );
    }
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

/// A kept beetle at its place by the dune's foot, its paint mark on its back and its belly as full as it
/// drank: swollen round and shining with water if it drank well, a thin black wafer if it didn't.
pub fn kept(p: &mut Painter, at: [f64; 2], l: f64, drank: f64, player: usize, lamps: f64) {
    let s = lamps.clamp(0.0, 1.0) as f32;
    let belly = (drank / FULL).clamp(0.0, 1.25);
    let c = [LACQUER[0] * s, LACQUER[1] * s, LACQUER[2] * s, 1.0];
    let ground = at[1] + l * 0.26;
    let br = l * (0.04 + 0.42 * belly);
    // the body rides up on a full belly
    let y = ground - l * 0.16 - br * 1.1;
    p.disc(
        [at[0] as f32, ground as f32],
        (l * 0.5) as f32,
        (l * 0.15) as f32,
        [0.1, 0.05, 0.02, 0.35 * s],
    );
    for k in 0..3 {
        let hx = at[0] + (k as f64 - 1.0) * l * 0.22;
        let fx = hx + (k as f64 - 1.0) * l * 0.14;
        p.line(
            f([hx, y]),
            f([fx, ground]),
            (l * 0.03).max(0.8) as f32,
            0.8,
            c,
        );
    }
    // the belly: its plates pushed apart as it fills, the pale joints between them showing
    let bc = [at[0] + l * 0.05, y + br * 0.35];
    // black and thin when empty, amber with the water when full
    let w = belly.min(1.0) as f32;
    let amber = |a: f32, b: f32| (a + (b - a) * w) * s;
    p.disc(
        f(bc),
        br as f32,
        0.9,
        [amber(0.12, 0.46), amber(0.08, 0.28), amber(0.06, 0.13), 1.0],
    );
    for k in 0..3 {
        let dy = (k as f64 - 1.0) * br * 0.42;
        p.line(
            f([bc[0] - br * 0.75, bc[1] + dy]),
            f([bc[0] + br * 0.75, bc[1] + dy]),
            (br * 0.06) as f32,
            0.9,
            [0.66 * s, 0.53 * s, 0.4 * s, belly.min(1.0) as f32],
        );
    }
    // the water in it shining through the stretched joints
    p.disc(
        [(bc[0] - br * 0.35) as f32, (bc[1] - br * 0.3) as f32],
        (br * 0.28) as f32,
        (br * 0.2) as f32,
        [1.0, 0.97, 0.9, 0.7 * s * belly.min(1.0) as f32],
    );
    // the wing cases, the shield and head
    p.line(
        f([at[0] - l * 0.22, y]),
        f([at[0] + l * 0.2, y]),
        (l * 0.2) as f32,
        0.9,
        c,
    );
    p.disc(
        f([at[0] - l * 0.47, y + l * 0.02]),
        (l * 0.11) as f32,
        0.9,
        c,
    );
    p.disc(
        f([at[0] - l * 0.6, y + l * 0.05]),
        (l * 0.07) as f32,
        0.9,
        c,
    );
    p.line(
        f([at[0] - l * 0.15, y - l * 0.14]),
        f([at[0] + l * 0.12, y - l * 0.15]),
        (l * 0.03) as f32,
        1.5,
        [1.0, 0.92, 0.8, 0.45 * s],
    );
    let k = COLOURS[player % PLAYERS];
    p.disc(
        f([at[0] + l * 0.05, y - l * 0.12]),
        (l * 0.07) as f32,
        1.0,
        [k[0] * s, k[1] * s, k[2] * s, 1.0],
    );
}

/// An empty place by the foot for the next player: a small painted peg in their colour.
pub fn place(p: &mut Painter, at: [f64; 2], l: f64, player: usize, lamps: f64) {
    let k = COLOURS[player % PLAYERS];
    let s = lamps.clamp(0.0, 1.0) as f32;
    p.line(
        f([at[0], at[1] - l * 0.05]),
        f([at[0], at[1] + l * 0.25]),
        (l * 0.03).max(1.0) as f32,
        0.8,
        [0.3 * s, 0.22 * s, 0.15 * s, 1.0],
    );
    p.disc(
        f([at[0], at[1] - l * 0.07]),
        (l * 0.06) as f32,
        0.8,
        [k[0] * s, k[1] * s, k[2] * s, 1.0],
    );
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
    };
    match d.phase {
        Phase::Climb => {
            let k = (d.t / dune::CLIMB).clamp(0.0, 1.0);
            let x = crest[0] + (1.0 - k) * l * 1.1;
            let lamps = (d.t / 0.6).clamp(0.25, 1.0);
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
            p.lamps = 1.0 - 0.75 * smooth(5.2, dune::SHOW, k);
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
