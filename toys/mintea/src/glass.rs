//! A tea glass as cut paper: its tinted film behind, the tea and its head of foam cut to the level they
//! stand at this frame, the air drawn down rising through the tea in pastel dots, and its painted gold
//! laid over the front. Every glass is drawn here, at any place, size and turn (`Pose`): the one under
//! the spout, the host's poured back into the pot, the served one held up, the kept ones on the tray.

use crate::cut::{ellipse, hash, Ink, Look, Stand};
use crate::pour::{radius, Glass, DEPTH, R_FOOT, R_TOP};

/// The players' glasses: madder, cobalt, mint and violet tints (none the tea's amber, so a glass's colour
/// is never read as tea in it); the host's own is clear.
pub const TINTS: [[f32; 3]; 4] = [
    [0.78, 0.16, 0.2],
    [0.14, 0.3, 0.72],
    [0.1, 0.56, 0.36],
    [0.5, 0.22, 0.62],
];
pub const CLEAR: [f32; 3] = [0.86, 0.9, 0.86];
/// The tea, amber, as the papers mix it; the foam's cream.
pub const TEA: [f32; 3] = [0.74, 0.38, 0.05];
pub const FOAM: [f32; 3] = [1.0, 0.95, 0.83];
/// The glass's wall and foot (cm), outside the inside's radii.
const WALL: f32 = 0.28;
pub const BASE: f32 = 1.1;

/// Where a glass is: its mouth's middle (px), its turn (radians, anticlockwise as seen), its scale
/// (px a cm).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: [f32; 2],
    pub turn: f32,
    pub k: f32,
}

impl Pose {
    /// A point of the glass (cm, y up from the mouth's middle) on the screen.
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (c * p[0] - s * p[1], s * p[0] + c * p[1]);
        [self.at[0] + x * self.k, self.at[1] - y * self.k]
    }
    fn all(&self, pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
        pts.iter().map(|p| self.px(*p)).collect()
    }
}

/// The tint of a glass by its player.
pub fn tint(player: Option<usize>) -> [f32; 3] {
    player.map_or(CLEAR, |p| TINTS[p % 4])
}

/// The outline of the inside between two heights (cm above the inside foot), as a band across it.
fn band(y0: f32, y1: f32, inset: f32) -> Vec<[f32; 2]> {
    let (a, b) = (y0.min(y1), y0.max(y1));
    let r0 = radius(a) - inset;
    let r1 = radius(b) - inset;
    let (ya, yb) = (a - DEPTH, b - DEPTH);
    vec![[-r0, ya], [r0, ya], [r1, yb], [-r1, yb]]
}

/// The foam's outline: from the tea's surface up to the head, its top domed and lumpy (the "turban").
fn head(surface: f32, top: f32, seed: f32) -> Vec<[f32; 2]> {
    let (rs, rt) = (radius(surface) - 0.05, radius(top) - 0.05);
    let thick = top - surface;
    let dome = (thick * 0.35).min(0.45);
    let mut pts = vec![[-rs, surface - DEPTH], [rs, surface - DEPTH]];
    let n = 9;
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let x = rt * (1.0 - 2.0 * u);
        let lump = (hash(seed, i as f32) - 0.5) * 0.12 * thick.min(1.0);
        let y = top - DEPTH + dome * (1.0 - (2.0 * u - 1.0).powi(2)) + lump;
        pts.push([x, y]);
    }
    pts
}

/// The glass's outside outline (cm).
fn outside() -> Vec<[f32; 2]> {
    let (rt, rf) = (R_TOP + WALL, R_FOOT + WALL);
    vec![
        [-rt, 0.0],
        [rt, 0.0],
        [rf, -DEPTH],
        [rf + 0.25, -DEPTH - BASE * 0.6],
        [rf + 0.1, -DEPTH - BASE],
        [-rf - 0.1, -DEPTH - BASE],
        [-rf - 0.25, -DEPTH - BASE * 0.6],
        [-rf, -DEPTH],
    ]
}

/// What a glass shows besides its tea: its rising air (pastel dots), and a seed for its paper.
pub struct Extra {
    pub rising: bool,
    pub seed: f32,
    /// the drawing's number, for what is redrawn each frame (the rising dots)
    pub drawing: i64,
    /// a glass never poured, set out: clear glass, what is behind it showing through
    pub dry: bool,
}

/// Lays one glass: back, tea, foam, rising air, gold front, the light on it.
pub fn lay(st: &mut Stand, g: &Glass, pose: Pose, x: &Extra) {
    let tint = tint(g.player);
    let s = x.seed;
    let out = pose.all(&outside());
    if x.dry {
        lay_dry(st, &out, tint, pose, s);
        return;
    }
    st.piece(
        &out,
        pose.at,
        -pose.turn,
        Look::inked(tint, Ink::Acrylic, 0.0, 0.0, s),
    );
    // the film's alpha is the piece's: the shadowed piece is laid at full, so cover it with the paper
    // behind showing through a pale wash of the tint
    let wash = mix(tint, [0.9, 0.84, 0.72], 0.45);
    st.flat(
        &pose.all(&band(0.0, DEPTH, 0.0)),
        pose.at,
        -pose.turn,
        Look::plain(wash, s + 0.3),
        0.85,
    );
    let surface = g.surface();
    if g.tea > 0.3 {
        let depth_px = surface * pose.k;
        st.flat(
            &pose.all(&band(0.0, surface, 0.0)),
            pose.px([0.0, surface - DEPTH]),
            -pose.turn,
            Look::inked(TEA, Ink::Tea, depth_px, 0.0, s + 1.0),
            0.95,
        );
    }
    let top = g.head_top();
    if top - surface > 0.03 {
        // the line where the head sits on the tea, darker
        let line = band(surface - 0.12, surface + 0.05, 0.05);
        st.flat(
            &pose.all(&line),
            pose.at,
            -pose.turn,
            Look::plain([0.45, 0.2, 0.04], s + 1.5),
            0.9,
        );
        st.flat(
            &pose.all(&head(surface, top, s + 2.0)),
            pose.at,
            -pose.turn,
            Look::inked(FOAM, Ink::Foam, 0.32 * pose.k, 0.0, s + 2.0),
            1.0,
        );
    }
    if x.rising && g.rising > 0.2 && surface > 0.6 {
        rising(st, g, pose, x);
    }
    // the gold painted on the outside, and the light down its side
    st.flat(
        &out,
        pose.at,
        -pose.turn,
        Look::inked(tint, Ink::GlassGold, (DEPTH + BASE) * pose.k, 0.0, s + 3.0),
        0.16,
    );
    let shine = [
        [-R_TOP + 0.35, -0.5],
        [-R_TOP + 0.75, -0.5],
        [-R_FOOT + 0.55, -DEPTH + 0.6],
        [-R_FOOT + 0.3, -DEPTH + 0.6],
    ];
    st.flat(
        &pose.all(&shine),
        pose.at,
        -pose.turn,
        Look::inked([1.0, 1.0, 0.96], Ink::Pastel, 0.0, 0.0, s + 4.0),
        0.7,
    );
    // the rim, a line of light
    let rim = [
        [-R_TOP - WALL, 0.12],
        [R_TOP + WALL, 0.12],
        [R_TOP + WALL, -0.12],
        [-R_TOP - WALL, -0.12],
    ];
    st.flat(
        &pose.all(&rim),
        pose.at,
        -pose.turn,
        Look::plain([0.98, 0.95, 0.85], s + 5.0),
        0.8,
    );
}

/// A glass never poured: only a thin wash of its tint over what is behind it, its gold, its rim and the
/// light down its side, so it reads as clear and empty.
fn lay_dry(st: &mut Stand, out: &[[f32; 2]], tint: [f32; 3], pose: Pose, s: f32) {
    st.flat(out, pose.at, -pose.turn, Look::plain(tint, s), 0.22);
    st.flat(
        out,
        pose.at,
        -pose.turn,
        Look::inked(tint, Ink::GlassGold, (DEPTH + BASE) * pose.k, 0.0, s + 3.0),
        0.3,
    );
    // its walls, the edges of the glass seen through
    for side in [-1.0f32, 1.0] {
        let wall = [
            [side * (R_TOP + WALL), 0.0],
            [side * R_TOP, 0.0],
            [side * R_FOOT, -DEPTH],
            [side * (R_FOOT + WALL), -DEPTH],
        ];
        st.flat(
            &pose.all(&wall),
            pose.at,
            -pose.turn,
            Look::plain(tint, s + 1.0),
            0.75,
        );
    }
    let foot = [
        [-R_FOOT - 0.25, -DEPTH],
        [R_FOOT + 0.25, -DEPTH],
        [R_FOOT + 0.1, -DEPTH - BASE],
        [-R_FOOT - 0.1, -DEPTH - BASE],
    ];
    st.flat(
        &pose.all(&foot),
        pose.at,
        -pose.turn,
        Look::plain(tint, s + 2.0),
        0.6,
    );
    let shine = [
        [-R_TOP + 0.35, -0.5],
        [-R_TOP + 0.75, -0.5],
        [-R_FOOT + 0.55, -DEPTH + 0.6],
        [-R_FOOT + 0.3, -DEPTH + 0.6],
    ];
    st.flat(
        &pose.all(&shine),
        pose.at,
        -pose.turn,
        Look::inked([1.0, 1.0, 0.96], Ink::Pastel, 0.0, 0.0, s + 4.0),
        0.7,
    );
    let rim = [
        [-R_TOP - WALL, 0.12],
        [R_TOP + WALL, 0.12],
        [R_TOP + WALL, -0.12],
        [-R_TOP - WALL, -0.12],
    ];
    st.flat(
        &pose.all(&rim),
        pose.at,
        -pose.turn,
        Look::plain([0.98, 0.95, 0.85], s + 5.0),
        0.8,
    );
}

/// The air drawn down, rising: dots of white pastel in the tea, more the more is rising.
fn rising(st: &mut Stand, g: &Glass, pose: Pose, x: &Extra) {
    let surface = g.surface();
    let s = x.seed;
    // the air drawn down, rising: dots of white pastel in the tea, more the more is rising
    let n = (g.rising * 6.0).min(26.0) as usize;
    let d = x.drawing as f32;
    for i in 0..n {
        let fi = i as f32;
        let u = (hash(fi, 3.0) + d * 0.11 * (0.6 + hash(fi, 4.0))).fract();
        let y = (0.2 + 0.8 * u) * surface;
        let r = radius(y) - 0.35;
        let xx = (hash(fi, 5.0) * 2.0 - 1.0) * r * (0.35 + 0.65 * u);
        let c = pose.px([xx, y - DEPTH]);
        let rad = (0.08 + 0.1 * hash(fi, 6.0)) * pose.k;
        st.flat(
            &ellipse(c, [rad, rad], 6, fi),
            c,
            0.0,
            Look::inked([1.0, 0.98, 0.92], Ink::Pastel, 0.0, 0.0, s + fi),
            0.9,
        );
    }
}

pub fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// A sprig of mint standing in a glass (the best kept glass wears it).
pub fn sprig(st: &mut Stand, pose: Pose, seed: f32) {
    let k = pose.k;
    let stem_a = pose.px([0.6, -2.5]);
    let stem_b = pose.px([1.4, 2.6]);
    st.piece(
        &crate::cut::bar(stem_a, stem_b, 0.22 * k),
        stem_a,
        0.0,
        Look::plain([0.25, 0.42, 0.16], seed),
    );
    let leaves: [([f32; 2], f32); 4] = [
        ([1.4, 2.6], 0.4),
        ([1.2, 2.0], -1.1),
        ([1.0, 1.4], 2.2),
        ([1.3, 2.3], 1.2),
    ];
    for (i, (p, a)) in leaves.iter().enumerate() {
        let c = pose.px(*p);
        let (len, wid) = (1.5 * k, 0.75 * k);
        let (sa, ca) = a.sin_cos();
        let pts: Vec<[f32; 2]> = (0..10)
            .map(|j| {
                let u = j as f32 / 10.0 * std::f32::consts::TAU;
                // a leaf: pointed at its tip, round at its base
                let (lx, ly) = (
                    u.cos() * len * 0.5 + len * 0.5,
                    u.sin() * wid * 0.5 * (1.0 - 0.4 * u.cos()),
                );
                [c[0] + ca * lx - sa * ly, c[1] + sa * lx + ca * ly]
            })
            .collect();
        st.piece(
            &pts,
            c,
            -*a,
            Look::inked(
                [0.2 + 0.05 * i as f32, 0.55, 0.22],
                Ink::Leaf,
                len,
                0.0,
                seed + i as f32,
            ),
        );
    }
}
