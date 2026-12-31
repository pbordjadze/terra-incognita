//! The hand's block: a hand coming from its cuff, holding a card out between thumb and fingers, pressed
//! once in the log on the day a card was carried the last of its way and handed over. No whaler's box held
//! one: it is the toy's, cut in the same manner as the others (`designs.rs`), the knife's lines parting the
//! fingers and marking the cuff, and a few lines of an address cut across the card's face.

use crate::designs::{path, smooth, Design, Stuff};

pub fn hand() -> Design {
    // the sleeve's cuff
    let cuff = vec![[0.02, 0.07], [0.19, 0.10], [0.20, 0.35], [0.03, 0.38]];
    // the hand from the wrist: its back rising to the knuckles, the fingers curled under, their tips
    // in front holding the card's corner
    let hand = smooth(
        &[
            [0.215, 0.13],
            [0.30, 0.105],
            [0.36, 0.09],
            [0.42, 0.105],
            [0.47, 0.09],
            [0.53, 0.11],
            [0.58, 0.10],
            [0.635, 0.135],
            [0.665, 0.20],
            [0.655, 0.27],
            [0.62, 0.33],
            [0.54, 0.365],
            [0.42, 0.37],
            [0.30, 0.345],
            [0.215, 0.33],
        ],
        5,
    );
    // the thumb, reaching up and forward to pinch the card
    let thumb = smooth(
        &[
            [0.46, 0.33],
            [0.58, 0.385],
            [0.68, 0.43],
            [0.725, 0.455],
            [0.715, 0.48],
            [0.66, 0.47],
            [0.55, 0.42],
            [0.45, 0.37],
        ],
        4,
    );
    // the card, held up at a slant
    let card = vec![[0.60, 0.30], [0.97, 0.37], [0.925, 0.595], [0.555, 0.525]];
    let mut cuts = vec![
        // the cuff's edge and its seam
        (
            path(&[[0.205, 0.10], [0.21, 0.23], [0.208, 0.35]], 3),
            0.008,
        ),
        (
            path(&[[0.07, 0.10], [0.075, 0.23], [0.073, 0.36]], 3),
            0.006,
        ),
        // the curled fingers parted
        (path(&[[0.42, 0.11], [0.43, 0.17], [0.44, 0.21]], 3), 0.0055),
        (
            path(&[[0.53, 0.115], [0.535, 0.17], [0.545, 0.215]], 3),
            0.0055,
        ),
        (path(&[[0.36, 0.10], [0.37, 0.15]], 2), 0.005),
        // the thumb against the hand and over the card
        (
            path(&[[0.46, 0.335], [0.56, 0.37], [0.64, 0.405]], 4),
            0.006,
        ),
        (
            path(&[[0.62, 0.415], [0.68, 0.445], [0.71, 0.455]], 3),
            0.0045,
        ),
        // the fingertips against the card
        (path(&[[0.60, 0.31], [0.645, 0.26]], 2), 0.006),
    ];
    // the address, three short lines written across the card
    for (y, x0, x1) in [
        (0.50_f32, 0.62_f32, 0.88_f32),
        (0.455, 0.70, 0.90),
        (0.41, 0.76, 0.88),
    ] {
        let rise = |x: f32| y + (x - 0.6) * 0.19;
        let m = (x0 + x1) * 0.5;
        cuts.push((
            path(&[[x0, rise(x0)], [m, rise(m) + 0.006], [x1, rise(x1)]], 4),
            0.0085,
        ));
    }
    Design {
        aspect: 0.62,
        width_pt: 84.0,
        stuff: Stuff::Wood,
        fill: vec![cuff, hand, thumb, card],
        holes: vec![],
        cuts,
    }
}
