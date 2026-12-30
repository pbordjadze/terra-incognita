//! The teapot (a berrad, its metal painted in acrylic bands), the host's hand and striped sleeve that
//! hold it, and the stream: a strip of amber paper cut to the stream's arc and its thinning, which past
//! the point where it breaks is cut instead into beads, redrawn by hand each frame; the drops thrown
//! off, and the crown where the stream strikes the tea.

use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::glass::{Pose, TEA};
use crate::pour::{exit, fall, Pour, DEPTH};

/// The spout's tip, in the pot's own centimetres (y up, from the middle of its belly).
pub const SPOUT: [f32; 2] = [9.2, 3.4];
/// How far the pot turns over at a full tip (radians).
pub const TURN: f32 = 1.15;

/// The pot's belly, foot, neck, lid and finial (cm, y up).
const BELLY: [[f32; 2]; 12] = [
    [-2.9, -4.4],
    [2.9, -4.4],
    [4.5, -3.0],
    [5.3, -1.0],
    [5.0, 1.2],
    [3.9, 2.8],
    [2.4, 3.6],
    [-2.4, 3.6],
    [-3.9, 2.8],
    [-5.0, 1.2],
    [-5.3, -1.0],
    [-4.5, -3.0],
];
const FOOT: [[f32; 2]; 4] = [[-3.3, -4.3], [3.3, -4.3], [2.7, -5.3], [-2.7, -5.3]];
const NECK: [[f32; 2]; 4] = [[-2.3, 3.5], [2.3, 3.5], [1.9, 4.9], [-1.9, 4.9]];
const LID: [[f32; 2]; 7] = [
    [-2.3, 4.8],
    [2.3, 4.8],
    [1.9, 5.8],
    [1.0, 6.6],
    [0.0, 6.9],
    [-1.0, 6.6],
    [-1.9, 5.8],
];

/// A point of the pot (its own cm) where the pot is now: its belly's middle in the glass's frame
/// (cm) and its turn (radians clockwise as seen, the spout going down).
#[derive(Clone, Copy, Debug)]
pub struct PotPose {
    pub belly: [f32; 2],
    pub turn: f32,
}

impl PotPose {
    /// Where the pot must be for its spout to be at `spout` (cm, the glass's frame) turned `turn`.
    pub fn holding(spout: [f32; 2], turn: f32) -> PotPose {
        let (s, c) = (-turn).sin_cos();
        let r = [c * SPOUT[0] - s * SPOUT[1], s * SPOUT[0] + c * SPOUT[1]];
        PotPose {
            belly: [spout[0] - r[0], spout[1] - r[1]],
            turn,
        }
    }
    pub fn cm(&self, p: [f32; 2]) -> [f32; 2] {
        let (s, c) = (-self.turn).sin_cos();
        [
            self.belly[0] + c * p[0] - s * p[1],
            self.belly[1] + s * p[0] + c * p[1],
        ]
    }
}

/// Lays the pot, its handle, the hand and the sleeve, at `pp` seen through `glass` (the frame's px).
pub fn lay_pot(st: &mut Stand, pp: PotPose, glass: Pose, w: f32) {
    let px = |p: [f32; 2]| glass.px(pp.cm(p));
    let all = |pts: &[[f32; 2]]| pts.iter().map(|p| px(*p)).collect::<Vec<_>>();
    let k = glass.k;
    let metal = [0.66, 0.68, 0.72];
    let origin = px([-5.3, 0.0]);
    let turn = pp.turn;
    // the handle: a strip bent round behind the belly
    let handle: Vec<[f32; 2]> = (0..=8)
        .map(|i| {
            let u = i as f32 / 8.0 * std::f32::consts::PI;
            [-5.0 - 2.9 * u.sin(), 2.0 - 2.1 * (1.0 - u.cos())]
        })
        .collect();
    for pair in handle.windows(2) {
        let (a, b) = (px(pair[0]), px(pair[1]));
        st.piece(
            &bar(a, b, 0.75 * k),
            a,
            turn,
            Look::plain([0.42, 0.42, 0.46], 31.0),
        );
    }
    // the spout: a tapering curve from the belly to the tip
    let p0 = [4.4, -1.9];
    let p1 = [8.4, -1.4];
    let n = 10;
    let mut left = Vec::with_capacity(2 * n + 2);
    let mut right = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let q = [
            (1.0 - u) * (1.0 - u) * p0[0] + 2.0 * u * (1.0 - u) * p1[0] + u * u * SPOUT[0],
            (1.0 - u) * (1.0 - u) * p0[1] + 2.0 * u * (1.0 - u) * p1[1] + u * u * SPOUT[1],
        ];
        let d = [
            2.0 * (1.0 - u) * (p1[0] - p0[0]) + 2.0 * u * (SPOUT[0] - p1[0]),
            2.0 * (1.0 - u) * (p1[1] - p0[1]) + 2.0 * u * (SPOUT[1] - p1[1]),
        ];
        let l = d[0].hypot(d[1]).max(1e-3);
        let wid = 0.85 - 0.5 * u;
        let nrm = [-d[1] / l * wid, d[0] / l * wid];
        left.push(px([q[0] + nrm[0], q[1] + nrm[1]]));
        right.push(px([q[0] - nrm[0], q[1] - nrm[1]]));
    }
    right.reverse();
    left.extend(right);
    st.piece(
        &left,
        origin,
        turn,
        Look::inked(metal, Ink::Metal, 4.0 * k, 0.0, 32.0),
    );
    st.piece(
        &all(&FOOT),
        origin,
        turn,
        Look::inked(metal, Ink::Metal, 10.6 * k, 0.0, 33.0),
    );
    st.piece(
        &all(&BELLY),
        origin,
        turn,
        Look::inked(metal, Ink::Metal, 10.6 * k, 0.0, 34.0),
    );
    st.piece(
        &all(&NECK),
        origin,
        turn,
        Look::inked([0.58, 0.6, 0.64], Ink::Metal, 10.6 * k, 0.0, 35.0),
    );
    st.piece(
        &all(&LID),
        origin,
        turn,
        Look::inked(metal, Ink::Metal, 10.6 * k, 0.0, 36.0),
    );
    let fin = px([0.0, 7.5]);
    st.piece(
        &ellipse(fin, [0.6 * k, 0.75 * k], 8, 0.0),
        fin,
        0.0,
        Look::plain([0.75, 0.75, 0.8], 37.0),
    );
    lay_hand(st, px([-6.6, 1.4]), k, w);
}

/// The host's hand round the handle's top at `grip` (px), and its sleeve from the top left.
fn lay_hand(st: &mut Stand, grip: [f32; 2], k: f32, w: f32) {
    // the hand round the handle's top, and its sleeve from the top left
    let wrist = [grip[0] - 2.4 * k, grip[1] - 2.8 * k];
    // the forearm, its length a forearm's, to the elbow; the upper arm rises steeply from it out of the
    // frame's top left, so a pot carried to a far glass is reached for, the arm never stretched across
    let elbow = [wrist[0] - 10.3 * k, wrist[1] - 3.8 * k];
    let reach = (elbow[0] + w * 0.2).max(0.0);
    let shoulder = [-w * 0.2, elbow[1] - (5.2 * k).max(reach * 1.2)];
    let stripes = |seed: f32| Look::inked([0.93, 0.89, 0.8], Ink::Stripes, 2.2 * k, 0.0, seed);
    st.piece(&bar(shoulder, elbow, 4.8 * k), shoulder, 1.2, stripes(36.0));
    st.piece(
        &ellipse(elbow, [2.4 * k, 2.4 * k], 12, 0.3),
        elbow,
        1.0,
        stripes(37.5),
    );
    st.piece(&bar(elbow, wrist, 4.4 * k), elbow, 0.9, stripes(38.0));
    let cuff = bar(
        [wrist[0] - 0.6 * k, wrist[1] - 0.8 * k],
        [wrist[0] + 0.5 * k, wrist[1] + 0.6 * k],
        4.6 * k,
    );
    st.piece(&cuff, wrist, 0.9, Look::plain([0.17, 0.22, 0.45], 39.0));
    // the hand: a palm round the handle, four fingers curled over it, the thumb along its top
    let skin = [0.8, 0.56, 0.4];
    let palm = ellipse(
        [grip[0] - 0.5 * k, grip[1] - 0.4 * k],
        [1.5 * k, 1.2 * k],
        11,
        0.6,
    );
    st.piece(&palm, grip, 0.0, Look::plain(skin, 40.0));
    for f in 0..4 {
        let ff = f as f32;
        let a = [grip[0] - 1.2 * k + ff * 0.7 * k, grip[1] + 0.1 * k];
        let b = [a[0] + 0.5 * k, a[1] + 1.3 * k];
        st.piece(
            &bar(a, b, 0.62 * k),
            a,
            0.0,
            Look::plain([0.74, 0.5, 0.36], 41.0 + ff),
        );
    }
    let thumb = bar(
        [grip[0] - 0.6 * k, grip[1] - 1.0 * k],
        [grip[0] + 1.5 * k, grip[1] - 1.5 * k],
        0.7 * k,
    );
    st.piece(&thumb, grip, 0.0, Look::plain(skin, 45.0));
}

/// Lays the stream from the spout down to the tea: whole, a tapering strip; past where it breaks, beads.
pub fn lay_stream(
    st: &mut Stand,
    p: &Pour,
    spout: [f32; 2],
    surface: f32,
    glass: Pose,
    drawing: i64,
) {
    if p.q < 0.5 {
        return;
    }
    let k = glass.k;
    let (v0, _, w0) = exit(p.q);
    let fall_to = (spout[1] - (surface - DEPTH)).max(0.5);
    let whole = p.broken_at.min(fall_to);
    let n = 20;
    let mut left = Vec::with_capacity(2 * n + 2);
    let mut right = Vec::with_capacity(n + 1);
    // the lag of the hand: the stream lands off the middle by the throw it wasn't aimed for
    for i in 0..=n {
        let d = whole * i as f32 / n as f32;
        let (_, x, v) = fall(p.q, d);
        let wid = (w0 * (v0 / v.max(1.0)).sqrt()).max(0.12);
        // near the break the stream necks: a ripple growing along it
        let neck = if p.broken_at < fall_to {
            let u = d / whole.max(0.1);
            1.0 + 0.3 * u * u * (d * 1.7 + drawing as f32 * 1.3).sin()
        } else {
            1.0
        };
        let c = [spout[0] + x, spout[1] - d];
        let h = wid * 0.5 * neck;
        left.push(glass.px([c[0] - h, c[1]]));
        right.push(glass.px([c[0] + h, c[1]]));
    }
    let light: Vec<[f32; 2]> = left
        .iter()
        .zip(right.iter())
        .map(|(a, b)| [a[0] * 0.7 + b[0] * 0.3, a[1] * 0.7 + b[1] * 0.3])
        .collect();
    right.reverse();
    left.extend(right);
    let origin = glass.px(spout);
    st.flat(
        &left,
        origin,
        0.0,
        Look::inked(TEA, Ink::Tea, 30.0 * k, 0.0, 51.0),
        0.95,
    );
    // the light along it: a thin strip of pale paper
    for pair in light.windows(2).step_by(2) {
        st.flat(
            &bar(pair[0], pair[1], 0.12 * k + 0.6),
            pair[0],
            0.0,
            Look::plain([1.0, 0.86, 0.55], 52.0),
            0.8,
        );
    }
    if p.broken_at < fall_to {
        // beads, cut fresh each frame: wider apart and further off the line the further they fall
        let span = fall_to - p.broken_at;
        let count = (span * 0.9).clamp(3.0, 26.0) as usize;
        let d0 = drawing as f32;
        for i in 0..count {
            let fi = i as f32;
            let u = ((fi + 0.5) / count as f32 + hash(fi, d0) * 0.5 / count as f32).min(1.0);
            let d = p.broken_at + span * u;
            let (_, x, v) = fall(p.q, d);
            let off = (hash(fi, d0 + 0.5) - 0.5) * 2.0 * p.spread * u;
            let c = glass.px([spout[0] + x + off, spout[1] - d]);
            let r = (w0 * (v0 / v.max(1.0)).sqrt() * (0.7 + 0.5 * hash(fi, 9.0))).max(0.18) * k;
            st.flat(
                &ellipse(c, [r * 0.85, r * 1.25], 7, fi),
                c,
                0.0,
                Look::inked(TEA, Ink::Tea, 2.0 * r, 0.0, 60.0 + fi),
                0.95,
            );
        }
    }
}

/// The crown where the stream strikes: a ring of pale paper flecks round the plunge, wider for a harder
/// strike.
pub fn lay_crown(st: &mut Stand, p: &Pour, surface: f32, glass: Pose, drawing: i64) {
    if p.q < 0.5 || p.inside < 0.2 || surface < 0.3 {
        return;
    }
    let k = glass.k;
    let x = p.lands.clamp(-2.5, 2.5);
    let y = surface - DEPTH + 0.1;
    let hard = (p.hits - 1.0).clamp(0.0, 2.5);
    let n = 5 + (hard * 3.0) as usize;
    for i in 0..n {
        let fi = i as f32;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let reach = (0.3 + 0.5 * hash(fi, drawing as f32)) * (0.4 + hard * 0.5);
        let up = (0.15 + 0.35 * hash(fi + 3.0, drawing as f32)) * (0.4 + hard * 0.4);
        let c = glass.px([x + side * reach, y + up]);
        let r = (0.1 + 0.06 * hash(fi, 2.0)) * k;
        st.flat(
            &ellipse(c, [r, r], 6, fi),
            c,
            0.0,
            Look::inked([1.0, 0.95, 0.82], Ink::Pastel, 0.0, 0.0, 70.0 + fi),
            0.9,
        );
    }
}

/// The drops in the air, each a bead of the tea's paper.
pub fn lay_drops(st: &mut Stand, p: &Pour, glass: Pose) {
    let k = glass.k;
    for (i, d) in p.drops.iter().enumerate() {
        let c = glass.px(d.p);
        let r = 0.2 * k;
        st.flat(
            &ellipse(c, [r, r * 1.2], 6, i as f32),
            c,
            0.0,
            Look::inked(TEA, Ink::Tea, 2.0 * r, 0.0, 80.0 + i as f32),
            0.95,
        );
    }
}
