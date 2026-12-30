//! The two islanders who sit at the table, drawn on card like the chessmen and swapped under the camera
//! for a new pose, as Smallfilms swapped a figure's cut-outs: the old islander in green wool who is the
//! toy (he sits by its candle and thinks, his beard in his hand), and the young islander in a brown wool
//! cloak, who is a person playing (sitting by a lamp). Each has three cards: sitting at the game, up off the stool with both arms raised
//! (won), and bent over with the face in the hands (lost).

use crate::cards::{face, Palette, IVORY};
use crate::pen::*;

const OUT: f32 = 0.022;
const MID: f32 = 0.013;
const FINE: f32 = 0.008;

/// Who an islander is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The toy's player: old, bearded, in green wool.
    Old,
    /// A person: young, in a brown cloak.
    Young,
}

/// How an islander sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Sitting,
    Won,
    Lost,
}

/// The card on the sheet (`stand.rs`) of an islander in a pose, counted from the first islander's.
pub fn cell(kind: Kind, pose: Pose) -> usize {
    (kind as usize) * 3 + pose as usize
}

/// How many cards the islanders take.
pub const CARDS: usize = 6;

const IRON: C = [0.55, 0.52, 0.49];

const SKIN: Palette = Palette {
    card: [0.94, 0.80, 0.67],
    shade: [0.85, 0.68, 0.55],
    deep: [0.7, 0.52, 0.4],
    ink: IVORY.ink,
    light: [1.0, 0.98, 0.94],
};

fn wool(kind: Kind) -> Palette {
    match kind {
        Kind::Old => Palette {
            card: [0.34, 0.47, 0.41],
            shade: [0.26, 0.37, 0.32],
            deep: [0.19, 0.27, 0.23],
            ink: IVORY.ink,
            light: [0.95, 0.93, 0.88],
        },
        Kind::Young => Palette {
            card: [0.70, 0.47, 0.26],
            shade: [0.58, 0.37, 0.20],
            deep: [0.44, 0.27, 0.14],
            ink: IVORY.ink,
            light: [0.95, 0.93, 0.88],
        },
    }
}

/// Draws islander card `i` (`cell`'s numbering).
pub fn draw(s: &mut Sheet, i: usize) {
    let kind = if i < 3 { Kind::Old } else { Kind::Young };
    let pose = match i % 3 {
        0 => Pose::Sitting,
        1 => Pose::Won,
        _ => Pose::Lost,
    };
    let w = wool(kind);
    stool(s, pose);
    match pose {
        Pose::Sitting => {
            cloak(s, w, 0.66, 0.0);
            head(s, kind, w, [0.0, 0.75], false);
            match kind {
                Kind::Old => beard_in_hand(s, w),
                Kind::Young => hands_on_knees(s, w),
            }
        }
        Pose::Won => {
            // up off the stool: the cloak longer, the head higher, both arms flung up
            cloak(s, w, 0.62, 0.0);
            for side in [-1.0f32, 1.0] {
                s.shape(
                    &[
                        [side * 0.12, 0.6],
                        [side * 0.24, 0.58],
                        [side * 0.42, 0.86],
                        [side * 0.34, 0.9],
                    ],
                    w.shade,
                    w.ink,
                    OUT,
                );
                s.shape(
                    &ellipse([side * 0.39, 0.91], [0.055, 0.06], 18),
                    SKIN.card,
                    SKIN.ink,
                    MID,
                );
            }
            head(s, kind, w, [0.0, 0.72], true);
        }
        Pose::Lost => {
            // bent over the knees: the shoulders hunched up round a head dropped into the hands
            cloak(s, w, 0.52, 0.05);
            head(s, kind, w, [0.03, 0.5], false);
            for side in [-1.0f32, 1.0] {
                s.shape(
                    &[
                        [side * 0.24, 0.5],
                        [side * 0.3, 0.3],
                        [side * 0.12, 0.38],
                        [side * 0.1, 0.46],
                    ],
                    w.shade,
                    w.ink,
                    OUT,
                );
                s.shape(
                    &ellipse([side * 0.075 + 0.03, 0.445], [0.06, 0.07], 18),
                    SKIN.card,
                    SKIN.ink,
                    MID,
                );
                for k in 0..3 {
                    let x = side * 0.075 + 0.03 + (k as f32 - 1.0) * 0.022;
                    s.line(&[[x, 0.41], [x, 0.49]], FINE, SKIN.ink);
                }
            }
        }
    }
}

/// The stool's two legs; kicked back a little when its islander has jumped up.
fn stool(s: &mut Sheet, pose: Pose) {
    let lean = if pose == Pose::Won { 0.04 } else { 0.0 };
    for x in [-0.24f32, 0.24] {
        s.shape(
            &[
                [x - 0.02, 0.0],
                [x + 0.02, 0.0],
                [x + 0.02 + lean, 0.16],
                [x - 0.02 + lean, 0.16],
            ],
            IRON,
            IVORY.ink,
            MID,
        );
    }
}

/// The cloak from the shoulders (`top`) to the ground, wide over the knees, hunched forward by `hunch`.
fn cloak(s: &mut Sheet, w: Palette, top: f32, hunch: f32) {
    let c = vec![
        [-0.19 - hunch, top],
        [0.19 + hunch, top],
        [0.27, top - 0.24],
        [0.33, 0.14],
        [0.3, 0.06],
        [-0.3, 0.06],
        [-0.33, 0.14],
        [-0.27, top - 0.24],
    ];
    s.shape(&c, w.card, w.ink, OUT);
    s.hatch(&c, 1.25, 0.05, w.deep);
    for k in 0..5 {
        let x = -0.2 + k as f32 * 0.1;
        s.line(&[[x * 0.6, top - 0.16], [x, 0.08]], FINE, w.ink);
    }
    for side in [-1.0f32, 1.0] {
        s.shape(
            &ellipse([side * 0.12, 0.05], [0.08, 0.035], 18),
            w.deep,
            w.ink,
            MID,
        );
    }
}

/// The pointed hood and the face in it at `c`; the old islander's long white beard, the young one's
/// dark fringe. `shout`: the mouth open wide.
fn head(s: &mut Sheet, kind: Kind, w: Palette, c: P, shout: bool) {
    let hood = vec![
        [c[0] - 0.2, c[1] - 0.15],
        [c[0] - 0.19, c[1] + 0.05],
        [c[0] - 0.1, c[1] + 0.17],
        [c[0] + 0.03, c[1] + 0.23],
        [c[0] + 0.1, c[1] + 0.15],
        [c[0] + 0.19, c[1] + 0.05],
        [c[0] + 0.2, c[1] - 0.15],
    ];
    s.shape(&hood, w.shade, w.ink, OUT);
    let r = [0.1, 0.11];
    face(s, c, r, SKIN, false);
    match kind {
        Kind::Old => {
            let beard = vec![
                [c[0] - 0.1, c[1] - 0.05],
                [c[0] + 0.1, c[1] - 0.05],
                [c[0] + 0.09, c[1] - 0.19],
                [c[0] + 0.03, c[1] - 0.33],
                [c[0] - 0.03, c[1] - 0.33],
                [c[0] - 0.09, c[1] - 0.19],
            ];
            s.shape(&beard, w.light, w.ink, MID);
            for k in 0..4 {
                let x = -0.05 + k as f32 * 0.033;
                s.line(
                    &[[c[0] + x, c[1] - 0.09], [c[0] + x * 0.6, c[1] - 0.28]],
                    FINE,
                    w.ink,
                );
            }
        }
        Kind::Young => {
            // a dark fringe across the brow, under the hood
            let fringe = vec![
                [c[0] - 0.1, c[1] + 0.05],
                [c[0] - 0.08, c[1] + 0.1],
                [c[0], c[1] + 0.115],
                [c[0] + 0.08, c[1] + 0.1],
                [c[0] + 0.1, c[1] + 0.05],
                [c[0] + 0.05, c[1] + 0.07],
                [c[0], c[1] + 0.055],
                [c[0] - 0.05, c[1] + 0.07],
            ];
            s.shape(&fringe, [0.25, 0.16, 0.1], w.ink, FINE);
        }
    }
    if shout {
        let m = [c[0], c[1] - 0.06];
        let mouth = if kind == Kind::Old {
            // the old one's mouth opens in his beard
            [0.03, 0.035]
        } else {
            [0.03, 0.04]
        };
        s.shape(&ellipse(m, mouth, 14), [0.35, 0.1, 0.08], SKIN.ink, FINE);
    }
}

/// The old islander thinking: his right arm up, his beard in his hand; his left hand on his knee.
fn beard_in_hand(s: &mut Sheet, w: Palette) {
    s.shape(
        &[
            [-0.26, 0.6],
            [-0.18, 0.62],
            [-0.04, 0.53],
            [-0.08, 0.47],
            [-0.25, 0.42],
        ],
        w.shade,
        w.ink,
        MID,
    );
    s.shape(
        &ellipse([-0.04, 0.5], [0.05, 0.045], 18),
        SKIN.card,
        SKIN.ink,
        MID,
    );
    s.shape(
        &[[0.18, 0.62], [0.26, 0.58], [0.28, 0.34], [0.18, 0.32]],
        w.shade,
        w.ink,
        MID,
    );
    s.shape(
        &ellipse([0.22, 0.3], [0.055, 0.045], 18),
        SKIN.card,
        SKIN.ink,
        MID,
    );
}

/// The young islander at the game: both hands on the knees, leaning in.
fn hands_on_knees(s: &mut Sheet, w: Palette) {
    for side in [-1.0f32, 1.0] {
        s.shape(
            &[
                [side * 0.18, 0.62],
                [side * 0.27, 0.58],
                [side * 0.24, 0.36],
                [side * 0.14, 0.38],
            ],
            w.shade,
            w.ink,
            MID,
        );
        s.shape(
            &ellipse([side * 0.18, 0.35], [0.055, 0.045], 18),
            SKIN.card,
            SKIN.ink,
            MID,
        );
    }
}
