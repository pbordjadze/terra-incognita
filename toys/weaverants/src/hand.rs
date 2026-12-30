//! The artist's hand. In *Cartoons of the Moment* the hand of the artist comes into the frame and draws in
//! the details of a white cut-out, the sketch unfolding before the audience (SOURCES.md). Here it is a cut
//! card hand itself, its folds inked: it inks each newcomer's features as the ant arrives, and on a phone
//! it shows the gesture, a finger pressing and dragging down.

use crate::dye::Dye;
use crate::stand::{Kind, Stand};

/// The hand's outline, the finger's tip at the origin pointing down (+y), one unit about a hand's length.
const OUTLINE: [[f32; 2]; 17] = [
    [0.0, 0.02],
    [-0.07, -0.03],
    [-0.1, -0.15],
    [-0.1, -0.5],
    [-0.2, -0.55],
    [-0.26, -0.7],
    [-0.22, -0.9],
    [-0.17, -1.0],
    [-0.2, -1.45],
    [0.3, -1.45],
    [0.31, -1.0],
    [0.39, -0.85],
    [0.37, -0.62],
    [0.26, -0.52],
    [0.1, -0.5],
    [0.1, -0.15],
    [0.07, -0.03],
];

/// The inked folds: the nail, the finger's joint, the knuckles, the cuff.
const FOLDS: [&[[f32; 2]]; 6] = [
    &[[-0.05, -0.08], [0.0, -0.12], [0.05, -0.08]],
    &[[-0.08, -0.3], [0.0, -0.32], [0.08, -0.3]],
    &[[0.1, -0.62], [0.2, -0.6], [0.3, -0.63]],
    &[[0.08, -0.74], [0.2, -0.72], [0.33, -0.75]],
    &[[-0.22, -0.72], [-0.12, -0.68], [-0.02, -0.7]],
    &[[-0.18, -1.02], [0.06, -0.98], [0.31, -1.02]],
];

/// Lays the hand: its fingertip at `tip`, `len` px long, leaning by `lean` radians (0 straight down), and a
/// pen held in it when `pen`.
pub fn hand(
    st: &mut Stand,
    dye: &mut Dye,
    tip: [f32; 2],
    len: f32,
    lean: f32,
    pen: bool,
    seed: f32,
) {
    let (s, c) = lean.sin_cos();
    // the table's y runs up the hand (negative, up the screen): turned about the fingertip by `lean`
    let at = |p: [f32; 2]| {
        let (x, y) = (p[0] * len, p[1] * len);
        [tip[0] + x * c - y * s, tip[1] + x * s + y * c]
    };
    if pen {
        let a = at([0.02, 0.15]);
        let b = at([0.16, -0.75]);
        st.piece(
            &crate::stand::bar(a, b, 0.035 * len, 0.06 * len),
            a,
            0.0,
            [0.35, Kind::Paper as u32 as f32, 0.0, seed + 3.0],
        );
    }
    let o: Vec<[f32; 2]> = OUTLINE.iter().map(|p| at(*p)).collect();
    let rough = st.rough;
    st.rough = 1.1 * st.ppp;
    st.piece(&o, tip, lean, [0.95, Kind::Paper as u32 as f32, 0.0, seed]);
    st.rough = rough;
    // the colourist leaves the hand white, whatever it lies over
    dye.wash(&o, [1.0, 1.0, 1.0], 1.0, 0.01 * len, seed);
    let w = (0.018 * len).max(1.2 * st.ppp);
    for (k, f) in FOLDS.iter().enumerate() {
        let pts: Vec<[f32; 2]> = f.iter().map(|p| at(*p)).collect();
        st.chalk(&pts, w, 0.9, seed + k as f32, Kind::Ink, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hand_is_cut_whole() {
        let mut st = Stand::new(1.5);
        let mut dye = Dye::new(1.5);
        hand(&mut st, &mut dye, [300.0, 600.0], 224.0, 0.2, false, 9.0);
        // the card's lowest corner is the fingertip's
        let low = st.verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
        let tri_low = st
            .idx
            .iter()
            .map(|&i| st.verts[i as usize].pos[1])
            .fold(0.0, f32::max);
        eprintln!("verts {} low {low} tri_low {tri_low}", st.verts.len());
        assert!(tri_low > 590.0);
    }
}
