//! The lights beside the board, drawn on card like the chessmen: the toy's candle (three lengths, for
//! its three strengths), three flames swapped under the camera so it flickers, the smoke when one goes
//! out, and a person's lamp.

use crate::cards::{Palette, IVORY};

/// Iron, for the candle's dish and the lamp.
const IRON: Palette = Palette {
    card: [0.55, 0.52, 0.49],
    shade: [0.42, 0.40, 0.38],
    deep: [0.30, 0.28, 0.27],
    ink: [0.08, 0.07, 0.07],
    light: [0.80, 0.77, 0.72],
};

/// The candle's tallow and its iron pricket.
const CANDLE: Palette = Palette {
    card: IVORY.card,
    light: IVORY.light,
    shade: IRON.shade,
    deep: IRON.deep,
    ink: IVORY.ink,
};

/// A flame's colours: its yellow, its orange edge, the white heart, the blue root.
const FLAME_YELLOW: C = [1.0, 0.84, 0.40];
const FLAME_EDGE: C = [0.80, 0.36, 0.08];
const FLAME_HEART: C = [1.0, 0.98, 0.86];
const FLAME_ROOT: C = [0.30, 0.30, 0.52];
use crate::pen::*;

const OUT: f32 = 0.022;
const MID: f32 = 0.013;
const FINE: f32 = 0.008;
/// A candle in its dish: a pricket candlestick's dish and a wax candle `len` tall (figure units), the
/// drips down its side, the wick.
fn candle(s: &mut Sheet, p: Palette, len: f32) {
    let top = 0.12 + len;
    let mut wax = vec![[-0.075, 0.1], [0.075, 0.1]];
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        wax.push([0.07 + 0.012 * (t * 9.0).sin(), 0.1 + t * len]);
    }
    wax.push([0.0, top + 0.015]);
    for i in (0..=8).rev() {
        let t = i as f32 / 8.0;
        wax.push([-0.07 - 0.01 * (t * 7.0 + 1.0).sin(), 0.1 + t * len]);
    }
    s.shape(&wax, p.light, p.ink, MID);
    // the tallow round: shaded on the side away from the lamp
    s.fill(
        &[
            [0.02, 0.105],
            [0.066, 0.105],
            [0.064, top - 0.02],
            [0.02, top - 0.03],
        ],
        IVORY.shade,
        false,
    );
    s.fill(
        &[
            [0.0, 0.105],
            [0.02, 0.105],
            [0.02, top - 0.03],
            [0.0, top - 0.02],
        ],
        IVORY.card,
        false,
    );
    // the drips
    for (x, l) in [(-0.05, 0.12), (0.04, 0.2), (0.0, 0.07)] {
        let y = top - 0.02;
        s.pen(
            &[[x, y], [x + 0.005, y - l * len.min(0.5) * 2.0]],
            &[0.014, 0.02],
            p.card,
            false,
        );
        s.line(
            &[[x + 0.012, y], [x + 0.016, y - l * len.min(0.5) * 2.0]],
            FINE * 0.7,
            p.ink,
        );
    }
    s.line(&[[0.0, top], [0.004, top + 0.04]], MID, p.ink);
    // the dish and its foot
    s.shape(&ellipse([0.0, 0.09], [0.26, 0.04], 30), p.shade, p.ink, OUT);
    s.shape(
        &[[-0.04, 0.0], [0.04, 0.0], [0.03, 0.06], [-0.03, 0.06]],
        p.deep,
        p.ink,
        MID,
    );
    s.shape(
        &ellipse([0.0, 0.015], [0.14, 0.022], 24),
        p.deep,
        p.ink,
        MID,
    );
}

/// A flame cut from card, one of three that are swapped under the camera so it flickers: a tongue of
/// light leaning with `lean`, its inner line, a dark root at the wick.
fn flame(s: &mut Sheet, lean: f32, tall: f32) {
    // round at the root, drawn up to a point: half-width sqrt(s) (1 - s)^1.3, s from root to tip
    let shape = |s: f32| s.sqrt() * (1.0 - s).powf(1.3);
    let peak = shape(0.28);
    let mut f = Vec::new();
    for i in 0..=24 {
        let t = i as f32 / 24.0;
        let y = 0.04 + t * tall;
        f.push([0.1 * shape(t) / peak + lean * t * t, y]);
    }
    for i in (1..24).rev() {
        let t = i as f32 / 24.0;
        let y = 0.04 + t * tall;
        f.push([-0.1 * shape(t) / peak + lean * t * t, y]);
    }
    s.shape(&f, FLAME_YELLOW, FLAME_EDGE, MID);
    let inner: Vec<P> = f
        .iter()
        .map(|q| [q[0] * 0.45, 0.04 + (q[1] - 0.04) * 0.55])
        .collect();
    s.pen(
        &[inner.clone(), vec![inner[0]]].concat(),
        &[FINE],
        [0.98, 0.66, 0.22],
        false,
    );
    s.fill(&inner, FLAME_HEART, false);
    s.fill(&ellipse([0.0, 0.07], [0.025, 0.04], 12), FLAME_ROOT, false);
}

/// A wisp of smoke from a candle put out.
fn smoke(s: &mut Sheet) {
    let mut w = Vec::new();
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        w.push([0.06 * (t * 9.0).sin() * t, 0.02 + t * 0.6]);
    }
    s.pen(&w, &[0.035, 0.05, 0.02], [0.66, 0.64, 0.62], true);
}

/// An iron pan lamp of the crusie kind (pans of iron or brass that burned fish oil on a wick of twisted
/// cloth; SOURCES.md), on a stand: a person's light, as the toy's is a candle.
fn lamp(s: &mut Sheet, p: Palette) {
    s.shape(
        &ellipse([0.0, 0.015], [0.15, 0.022], 24),
        p.deep,
        p.ink,
        MID,
    );
    s.shape(
        &[[-0.025, 0.02], [0.025, 0.02], [0.02, 0.2], [-0.02, 0.2]],
        p.deep,
        p.ink,
        MID,
    );
    let pan = vec![
        [-0.22, 0.26],
        [-0.18, 0.2],
        [0.1, 0.19],
        [0.24, 0.24],
        [0.3, 0.3],
        [0.12, 0.28],
        [-0.2, 0.3],
    ];
    s.shape(&pan, p.deep, p.ink, OUT);
    s.line(&[[-0.18, 0.27], [0.2, 0.265]], FINE, p.light);
    // its hook and the wick lying in the spout
    s.pen(
        &curve([-0.2, 0.29], [-0.3, 0.45], [-0.18, 0.5], 10),
        &[0.02],
        p.deep,
        true,
    );
    s.line(&[[0.22, 0.27], [0.29, 0.31]], MID, p.ink);
}

/// The other cards on the table: candles of three lengths (0 to 2), three flames (3 to 5), smoke (6),
/// the lamp (7), the toy's player (8).
pub fn draw_other(i: usize, n: usize) -> (Vec<C>, Vec<f32>) {
    let mut s = Sheet::new(n, crate::cards::CARD_STOCK);
    match i {
        0..=2 => candle(&mut s, CANDLE, [0.22, 0.46, 0.72][i]),
        7 => lamp(&mut s, IRON),
        8 => player(&mut s),
        3..=5 => flame(&mut s, [-0.15, 0.0, 0.18][i - 3], [0.3, 0.36, 0.32][i - 3]),
        _ => smoke(&mut s),
    }
    let alpha = s.cut(n as f32 * 0.01);
    (s.tone, alpha)
}

/// The toy's player, who sits by its candle: an old islander in a hooded cloak of green wool, his
/// white beard in his hand as he thinks. Two of them face each other when the toy plays itself; a side a
/// person takes has no one sitting by its lamp.
fn player(s: &mut Sheet) {
    let wool = Palette {
        card: [0.34, 0.47, 0.41],
        shade: [0.26, 0.37, 0.32],
        deep: [0.19, 0.27, 0.23],
        ink: IVORY.ink,
        light: [0.95, 0.93, 0.88],
    };
    let skin = Palette {
        card: [0.94, 0.80, 0.67],
        shade: [0.85, 0.68, 0.55],
        deep: [0.7, 0.52, 0.4],
        ink: IVORY.ink,
        light: [1.0, 0.98, 0.94],
    };
    // the stool he sits on
    s.shape(
        &[[-0.26, 0.0], [-0.22, 0.0], [-0.2, 0.16], [-0.24, 0.16]],
        IRON.card,
        IVORY.ink,
        MID,
    );
    s.shape(
        &[[0.22, 0.0], [0.26, 0.0], [0.24, 0.16], [0.2, 0.16]],
        IRON.card,
        IVORY.ink,
        MID,
    );
    // the cloak from his hood to the ground, wide over his knees
    let cloak = vec![
        [-0.19, 0.66],
        [0.19, 0.66],
        [0.27, 0.42],
        [0.33, 0.14],
        [0.3, 0.06],
        [-0.3, 0.06],
        [-0.33, 0.14],
        [-0.27, 0.42],
    ];
    s.shape(&cloak, wool.card, wool.ink, OUT);
    s.hatch(&cloak, 1.25, 0.05, wool.deep);
    for k in 0..5 {
        let x = -0.2 + k as f32 * 0.1;
        s.line(&[[x * 0.6, 0.5], [x, 0.08]], FINE, wool.ink);
    }
    // his feet
    for side in [-1.0f32, 1.0] {
        s.shape(
            &ellipse([side * 0.12, 0.05], [0.08, 0.035], 18),
            wool.deep,
            wool.ink,
            MID,
        );
    }
    player_head(s, wool, skin);
}

/// The player's hood, face and beard, and his arms.
fn player_head(s: &mut Sheet, wool: Palette, skin: Palette) {
    // the hood, pointed, round his face
    let hood = vec![
        [-0.2, 0.6],
        [-0.19, 0.8],
        [-0.1, 0.92],
        [0.03, 0.98],
        [0.1, 0.9],
        [0.19, 0.8],
        [0.2, 0.6],
    ];
    s.shape(&hood, wool.shade, wool.ink, OUT);
    let c = [0.0, 0.75];
    let r = [0.1, 0.11];
    crate::cards::face(s, c, r, skin, true);
    // the long white beard
    let beard = vec![
        [-0.1, 0.7],
        [0.1, 0.7],
        [0.09, 0.56],
        [0.03, 0.42],
        [-0.03, 0.42],
        [-0.09, 0.56],
    ];
    s.shape(&beard, wool.light, wool.ink, MID);
    for k in 0..4 {
        let x = -0.05 + k as f32 * 0.033;
        s.line(&[[x, 0.66], [x * 0.6, 0.47]], FINE, wool.ink);
    }
    // his right arm up, the beard in his hand; his left hand on his knee
    s.shape(
        &[
            [-0.26, 0.6],
            [-0.18, 0.62],
            [-0.04, 0.53],
            [-0.08, 0.47],
            [-0.25, 0.42],
        ],
        wool.shade,
        wool.ink,
        MID,
    );
    s.shape(
        &ellipse([-0.04, 0.5], [0.05, 0.045], 18),
        skin.card,
        skin.ink,
        MID,
    );
    s.shape(
        &[[0.18, 0.62], [0.26, 0.58], [0.28, 0.34], [0.18, 0.32]],
        wool.shade,
        wool.ink,
        MID,
    );
    s.shape(
        &ellipse([0.22, 0.3], [0.055, 0.045], 18),
        skin.card,
        skin.ink,
        MID,
    );
}
