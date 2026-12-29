//! The chessmen drawn on card: the Lewis chessmen as they are carved (the British Museum's and National
//! Museums Scotland's pieces; SOURCES.md), drawn front on in pen and wash and cut out, one card a piece.
//! The kings sit on high-backed thrones with swords across their knees; the queens sit with their right
//! hands to their cheeks; the bishops stand in low mitres with croziers; the knights ride small stout
//! horses with spear and shield; the rooks are warders, here all four berserkers biting the tops of their
//! shields; the pawns are plain slabs. White's are the ivory; Black's are stained, as some pieces were red
//! when found (cinnabar red).

use crate::game::board::*;
use crate::pen::*;

/// A side's colours: the card, its shading washes, the pen.
#[derive(Clone, Copy)]
pub struct Palette {
    pub card: C,
    pub shade: C,
    pub deep: C,
    pub ink: C,
    /// the eyes' whites, a highlight
    pub light: C,
}

/// White's pieces: walrus ivory, yellowed with age, drawn in a brown-black ink.
pub const IVORY: Palette = Palette {
    card: [0.96, 0.91, 0.78],
    shade: [0.86, 0.77, 0.60],
    deep: [0.69, 0.58, 0.42],
    ink: [0.15, 0.10, 0.07],
    light: [1.0, 0.99, 0.94],
};

/// Black's pieces: the ivory stained red with cinnabar, as some of the pieces were when found (SOURCES.md).
pub const STAINED: Palette = Palette {
    card: [0.76, 0.26, 0.17],
    shade: [0.60, 0.17, 0.11],
    deep: [0.44, 0.11, 0.07],
    ink: [0.12, 0.04, 0.03],
    light: [0.97, 0.88, 0.72],
};

/// The card the pieces are painted on, showing in the margin the scissors leave.
pub const CARD_STOCK: C = [0.97, 0.95, 0.89];

/// The pen's weights: outline, inner lines, fine marks.
const OUT: f32 = 0.022;
const MID: f32 = 0.013;
const FINE: f32 = 0.008;

/// A Lewis face: a long oval, the great staring eyes, the long nose, a small mouth (`glum` turned down).
pub fn face(s: &mut Sheet, c: P, r: [f32; 2], p: Palette, glum: bool) {
    s.shape(&ellipse(c, r, 40), p.card, p.ink, MID);
    let ey = c[1] + r[1] * 0.18;
    for side in [-1.0, 1.0] {
        let e = [c[0] + side * r[0] * 0.42, ey];
        s.fill(&ellipse(e, [r[0] * 0.27, r[1] * 0.16], 24), p.light, false);
        s.pen(
            &[
                [e[0] - r[0] * 0.28, e[1]],
                [e[0], e[1] + r[1] * 0.16],
                [e[0] + r[0] * 0.28, e[1]],
            ],
            &[FINE * 0.8, FINE * 1.3, FINE * 0.8],
            p.ink,
            false,
        );
        s.line(
            &[
                [e[0] - r[0] * 0.28, e[1]],
                [e[0], e[1] - r[1] * 0.15],
                [e[0] + r[0] * 0.28, e[1]],
            ],
            FINE,
            p.ink,
        );
        s.fill(&ellipse(e, [r[0] * 0.1, r[1] * 0.1], 16), p.ink, false);
        // the brow
        s.line(
            &[
                [e[0] - r[0] * 0.32, e[1] + r[1] * 0.28],
                [e[0] + r[0] * 0.3, e[1] + r[1] * 0.3],
            ],
            FINE,
            p.ink,
        );
    }
    // the nose, straight down from the brow
    s.line(
        &[
            [c[0], ey + r[1] * 0.25],
            [c[0] - r[0] * 0.04, c[1] - r[1] * 0.35],
        ],
        FINE,
        p.ink,
    );
    let my = c[1] - r[1] * 0.55;
    let turn = if glum { -0.06 } else { 0.0 };
    s.line(
        &[
            [c[0] - r[0] * 0.28, my + turn * r[1]],
            [c[0], my + r[1] * 0.04],
            [c[0] + r[0] * 0.28, my + turn * r[1]],
        ],
        FINE,
        p.ink,
    );
}

/// A seated figure's throne: its back rising to the shoulders as the Lewis thrones' backs do (so the
/// head and its crown stand clear above it, and the king and queen read apart even small), rounded at
/// the top and carved with interlace on its face.
fn throne(s: &mut Sheet, p: Palette) {
    let back = arch(0.36, 0.06, 0.68, 0.12, 24);
    s.shape(&back, p.shade, p.ink, OUT);
    s.hatch(&back, 0.9, 0.06, p.ink);
    // the carving: a running scroll down each side of the back
    for side in [-1.0f32, 1.0] {
        let x = side * 0.31;
        let mut pts = Vec::new();
        for i in 0..=30 {
            let t = i as f32 / 30.0;
            let y = 0.14 + t * 0.44;
            pts.push([x + 0.025 * (t * 15.0).sin(), y]);
        }
        s.line(&pts, FINE, p.ink);
        for k in 0..4 {
            let y = 0.18 + k as f32 * 0.1;
            s.pen(
                &curve(
                    [x - 0.03, y],
                    [x + 0.04 * side, y + 0.05],
                    [x - 0.03, y + 0.08],
                    8,
                ),
                &[FINE],
                p.ink,
                false,
            );
        }
    }
}

/// A seated robe: shoulders to hem, the lap across, the folds falling, the feet below.
fn robe(s: &mut Sheet, p: Palette, wide: f32) {
    let r = vec![
        [-0.21 * wide, 0.64],
        [0.21 * wide, 0.64],
        [0.25 * wide, 0.44],
        [0.29, 0.40],
        [0.29, 0.10],
        [-0.29, 0.10],
        [-0.29, 0.40],
        [-0.25 * wide, 0.44],
    ];
    s.shape(&r, p.card, p.ink, OUT);
    // the lap: the knees' line, and the robe falling from them in folds
    s.line(&[[-0.29, 0.40], [0.0, 0.42], [0.29, 0.40]], MID, p.ink);
    for k in 0..6 {
        let x = -0.22 + k as f32 * 0.088;
        s.pen(
            &[[x, 0.38], [x + 0.01, 0.24], [x - 0.005, 0.11]],
            &[FINE * 0.6, FINE, FINE * 1.2],
            p.ink,
            false,
        );
    }
    for k in 0..3 {
        let x = -0.08 + k as f32 * 0.08;
        s.line(&[[x, 0.62], [x * 1.3, 0.45]], FINE, p.ink);
    }
    for side in [-1.0f32, 1.0] {
        s.shape(
            &ellipse([side * 0.12, 0.085], [0.07, 0.035], 20),
            p.shade,
            p.ink,
            MID,
        );
    }
}

fn base(s: &mut Sheet, p: Palette, w: f32) {
    s.shape(
        &[[-w, 0.0], [w, 0.0], [w, 0.06], [-w, 0.06]],
        p.deep,
        p.ink,
        OUT,
    );
}

/// Plaits falling either side of a face, to the shoulders.
fn plaits(s: &mut Sheet, p: Palette, c: P, r: [f32; 2], to: f32) {
    for side in [-1.0f32, 1.0] {
        let x = c[0] + side * (r[0] + 0.02);
        let pl = vec![
            [x - 0.03, c[1] + r[1] * 0.4],
            [x + 0.03, c[1] + r[1] * 0.4],
            [x + 0.035, to],
            [x - 0.035, to],
        ];
        s.shape(&pl, p.shade, p.ink, MID);
        let mut y = to + 0.02;
        while y < c[1] + r[1] * 0.35 {
            s.line(&[[x - 0.03, y], [x + 0.03, y + 0.02]], FINE, p.ink);
            y += 0.035;
        }
    }
}

/// A crown: a band and three trefoil lobes.
fn crown(s: &mut Sheet, p: Palette, y: f32, w: f32) {
    s.shape(
        &[[-w, y], [w, y], [w * 0.95, y + 0.05], [-w * 0.95, y + 0.05]],
        p.shade,
        p.ink,
        MID,
    );
    for k in [-1.0f32, 0.0, 1.0] {
        let x = k * w * 0.7;
        s.shape(
            &ellipse([x, y + 0.075], [0.03, 0.03], 16),
            p.shade,
            p.ink,
            FINE,
        );
    }
}

/// The king's crown, taller than the queen's: a band and three tall points, each tipped with a ball, the
/// middle one highest, so that even small his head stands above hers.
fn king_crown(s: &mut Sheet, p: Palette) {
    let y = 0.855;
    let w = 0.155;
    let pts = vec![
        [-w, y],
        [w, y],
        [w * 1.05, y + 0.09],
        [w * 0.55, y + 0.05],
        [0.0, y + 0.12],
        [-w * 0.55, y + 0.05],
        [-w * 1.05, y + 0.09],
    ];
    s.shape(&pts, p.shade, p.ink, MID);
    s.line(&[[-w, y + 0.03], [w, y + 0.03]], FINE, p.ink);
    for (x, t) in [(-w * 1.05, 0.09), (0.0, 0.12), (w * 1.05, 0.09)] {
        s.shape(
            &ellipse([x, y + t + 0.012], [0.022, 0.022], 12),
            p.deep,
            p.ink,
            FINE,
        );
    }
}

fn king(s: &mut Sheet, p: Palette) {
    throne(s, p);
    robe(s, p, 1.0);
    // his head drawn big, standing above the throne's back
    let c = [0.0, 0.72];
    let r = [0.145, 0.145];
    plaits(s, p, c, r, 0.56);
    // the beard, long and combed, over the chest
    let beard = vec![
        [-0.11, 0.68],
        [0.11, 0.68],
        [0.09, 0.55],
        [0.0, 0.5],
        [-0.09, 0.55],
    ];
    s.shape(&beard, p.shade, p.ink, MID);
    for k in 0..4 {
        let x = -0.06 + k as f32 * 0.04;
        s.line(&[[x, 0.66], [x * 0.7, 0.53]], FINE, p.ink);
    }
    face(s, c, r, p, false);
    king_crown(s, p);
    king_sword(s, p);
    base(s, p, 0.38);
}

/// The king's sword across his knees, drawn broad so it reads at a phone's size: the blade out past
/// his lap on his left, its fuller down the middle, the cross-guard upright at his right hand, the grip
/// and a round pommel; one hand on the hilt, one on the blade.
fn king_sword(s: &mut Sheet, p: Palette) {
    let (y0, y1) = (0.385, 0.465);
    let blade = vec![
        [-0.4, y0],
        [0.17, y0],
        [0.17, y1],
        [-0.4, y1],
        [-0.48, (y0 + y1) * 0.5],
    ];
    s.shape(&blade, p.light, p.ink, OUT);
    s.line(
        &[[-0.4, (y0 + y1) * 0.5], [0.15, (y0 + y1) * 0.5]],
        MID,
        p.ink,
    );
    // the cross-guard, upright, and the grip and pommel beyond it
    s.shape(
        &[[0.17, 0.32], [0.22, 0.32], [0.22, 0.53], [0.17, 0.53]],
        p.deep,
        p.ink,
        MID,
    );
    s.shape(
        &[[0.22, 0.4], [0.37, 0.4], [0.37, 0.45], [0.22, 0.45]],
        p.shade,
        p.ink,
        MID,
    );
    s.shape(
        &ellipse([0.405, 0.425], [0.045, 0.045], 18),
        p.deep,
        p.ink,
        MID,
    );
    for (x, w) in [(0.29, 0.06), (-0.16, 0.055)] {
        s.shape(&ellipse([x, 0.425], [w, 0.05], 18), p.card, p.ink, MID);
    }
}

fn queen(s: &mut Sheet, p: Palette) {
    throne(s, p);
    robe(s, p, 1.05);
    // the veil over her head, falling to her shoulders
    let veil = vec![
        [-0.2, 0.56],
        [-0.2, 0.78],
        [-0.13, 0.88],
        [0.13, 0.88],
        [0.2, 0.78],
        [0.2, 0.56],
        [0.0, 0.6],
    ];
    s.shape(&veil, p.shade, p.ink, OUT);
    for side in [-1.0f32, 1.0] {
        s.line(&[[side * 0.17, 0.82], [side * 0.18, 0.6]], FINE, p.ink);
    }
    let c = [0.02, 0.72];
    let r = [0.13, 0.14];
    face(s, c, r, p, true);
    crown(s, p, 0.865, 0.13);
    // her right hand to her cheek (on the viewer's left), big, its arm bent up hard from the elbow:
    // the Lewis queens' gesture, which tells her from the king at a glance
    let arm = vec![[-0.3, 0.44], [-0.2, 0.42], [-0.07, 0.66], [-0.17, 0.7]];
    s.shape(&arm, p.card, p.ink, OUT);
    s.shape(
        &ellipse([-0.115, 0.71], [0.055, 0.085], 20),
        p.card,
        p.ink,
        OUT,
    );
    // her fingers along her cheek
    for k in 0..3 {
        let x = -0.14 + k as f32 * 0.025;
        s.line(&[[x, 0.68], [x + 0.004, 0.775]], MID, p.ink);
    }
    // the left arm across her lap, holding a drinking horn
    s.shape(
        &[[0.22, 0.58], [0.15, 0.6], [0.02, 0.45], [0.1, 0.43]],
        p.card,
        p.ink,
        MID,
    );
    let horn = vec![
        [-0.02, 0.41],
        [0.24, 0.39],
        [0.34, 0.44],
        [0.31, 0.5],
        [0.22, 0.45],
        [0.0, 0.47],
    ];
    s.shape(&horn, p.light, p.ink, OUT);
    s.line(&[[0.03, 0.44], [0.27, 0.43]], FINE, p.ink);
    base(s, p, 0.38);
}

fn bishop(s: &mut Sheet, p: Palette) {
    // the alb to the feet, the chasuble over it falling in a point
    let alb = vec![[-0.2, 0.5], [0.2, 0.5], [0.26, 0.06], [-0.26, 0.06]];
    s.shape(&alb, p.card, p.ink, OUT);
    for k in 0..5 {
        let x = -0.16 + k as f32 * 0.08;
        s.line(&[[x * 0.8, 0.3], [x, 0.08]], FINE, p.ink);
    }
    let chas = vec![
        [-0.22, 0.66],
        [0.22, 0.66],
        [0.27, 0.42],
        [0.0, 0.22],
        [-0.27, 0.42],
    ];
    s.shape(&chas, p.shade, p.ink, OUT);
    s.hatch(&chas, 1.2, 0.04, p.ink);
    s.line(&[[-0.15, 0.64], [0.0, 0.46], [0.15, 0.64]], MID, p.ink);
    s.line(&[[0.0, 0.46], [0.0, 0.25]], MID, p.ink);
    // the book held to his chest
    s.shape(
        &[[-0.13, 0.42], [-0.02, 0.42], [-0.02, 0.56], [-0.13, 0.56]],
        p.deep,
        p.ink,
        MID,
    );
    s.line(&[[-0.11, 0.44], [-0.11, 0.54]], FINE, p.light);
    s.shape(
        &ellipse([-0.075, 0.43], [0.05, 0.035], 16),
        p.card,
        p.ink,
        MID,
    );
    let c = [0.0, 0.74];
    let r = [0.11, 0.115];
    face(s, c, r, p, false);
    // the mitre, its two peaks rising to either side of the cleft, as a bishop's mitre is known
    let mitre = vec![
        [-0.12, 0.83],
        [0.12, 0.83],
        [0.13, 0.9],
        [0.07, 1.0],
        [0.0, 0.92],
        [-0.07, 1.0],
        [-0.13, 0.9],
    ];
    s.shape(&mitre, p.light, p.ink, MID);
    s.line(&[[0.0, 0.84], [0.0, 0.91]], MID, p.ink);
    s.line(&[[-0.12, 0.855], [0.12, 0.855]], FINE, p.ink);
    // the crozier in his right hand: the staff, its crook curling at the top
    s.pen(&[[0.3, 0.04], [0.3, 0.86]], &[0.03], p.deep, true);
    s.line(&[[0.284, 0.05], [0.285, 0.85]], FINE, p.ink);
    s.line(&[[0.316, 0.05], [0.316, 0.85]], FINE, p.ink);
    let mut crook = Vec::new();
    for i in 0..=40 {
        let t = i as f32 / 40.0;
        let a = std::f32::consts::PI * (1.0 - 2.2 * t);
        let rr = 0.11 * (1.0 - 0.6 * t);
        crook.push([0.3 - rr * a.cos(), 0.86 + rr * a.sin()]);
    }
    s.pen(&crook, &[0.03, 0.026, 0.02], p.deep, true);
    s.line(&crook, FINE, p.ink);
    s.shape(&ellipse([0.3, 0.6], [0.05, 0.045], 18), p.card, p.ink, MID);
    base(s, p, 0.33);
}

fn knight(s: &mut Sheet, p: Palette) {
    // the small stout horse, side on, facing its player's left: short thick legs, a big head
    for (x, lift) in [(-0.2, 0.0), (-0.1, 0.02), (0.17, 0.0), (0.26, 0.02)] {
        let leg = vec![
            [x - 0.045, 0.07 + lift],
            [x + 0.045, 0.07 + lift],
            [x + 0.04, 0.32],
            [x - 0.04, 0.32],
        ];
        s.shape(&leg, p.card, p.ink, MID);
        s.shape(
            &ellipse([x, 0.075 + lift], [0.055, 0.028], 12),
            p.deep,
            p.ink,
            FINE,
        );
    }
    let body = ellipse([0.04, 0.38], [0.29, 0.13], 40);
    s.shape(&body, p.card, p.ink, OUT);
    // the tail
    s.pen(
        &curve([0.31, 0.44], [0.42, 0.36], [0.37, 0.16], 10),
        &[0.045, 0.055, 0.03],
        p.shade,
        true,
    );
    s.line(
        &curve([0.31, 0.44], [0.4, 0.36], [0.36, 0.18], 10),
        FINE,
        p.ink,
    );
    // the neck and the long head bowed, its mane combed in a fringe
    let head = vec![
        [-0.1, 0.48],
        [-0.22, 0.64],
        [-0.27, 0.67],
        [-0.33, 0.63],
        [-0.47, 0.47],
        [-0.47, 0.39],
        [-0.4, 0.37],
        [-0.3, 0.42],
        [-0.2, 0.33],
    ];
    s.shape(&head, p.card, p.ink, OUT);
    s.fill(&ellipse([-0.3, 0.58], [0.028, 0.022], 12), p.ink, false);
    s.line(&[[-0.465, 0.42], [-0.43, 0.425]], FINE, p.ink);
    s.line(
        &curve([-0.4, 0.37], [-0.36, 0.44], [-0.27, 0.45], 8),
        FINE,
        p.ink,
    );
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let a = [-0.24 + 0.13 * t, 0.65 - 0.17 * t];
        s.line(&[a, [a[0] + 0.055, a[1] + 0.035]], FINE * 1.2, p.ink);
    }
    s.shape(
        &[[-0.27, 0.66], [-0.25, 0.74], [-0.22, 0.65]],
        p.card,
        p.ink,
        FINE,
    );
    rider(s, p);
    base(s, p, 0.36);
}

/// The knight's rider and his horse's saddle cloth: body, conical helmet, kite shield, spear.
fn rider(s: &mut Sheet, p: Palette) {
    // the saddle cloth
    s.shape(
        &[[-0.1, 0.3], [0.14, 0.3], [0.16, 0.48], [-0.12, 0.48]],
        p.shade,
        p.ink,
        MID,
    );
    // the rider: his body, his conical helmet with its nasal, his kite shield hung at his side
    s.shape(
        &[[-0.08, 0.48], [0.1, 0.48], [0.08, 0.7], [-0.06, 0.7]],
        p.card,
        p.ink,
        OUT,
    );
    let c = [0.01, 0.76];
    let r = [0.075, 0.07];
    s.shape(&ellipse(c, r, 30), p.card, p.ink, MID);
    s.fill(&ellipse([-0.02, 0.765], [0.012, 0.012], 10), p.ink, false);
    s.fill(&ellipse([0.04, 0.765], [0.012, 0.012], 10), p.ink, false);
    let helm = vec![
        [-0.085, 0.77],
        [0.095, 0.77],
        [0.07, 0.84],
        [0.01, 0.9],
        [-0.06, 0.84],
    ];
    s.shape(&helm, p.shade, p.ink, MID);
    s.shape(
        &[[0.0, 0.77], [0.02, 0.77], [0.02, 0.73], [0.0, 0.73]],
        p.shade,
        p.ink,
        FINE,
    );
    let shield = vec![
        [0.02, 0.66],
        [0.22, 0.66],
        [0.21, 0.52],
        [0.12, 0.3],
        [0.03, 0.52],
    ];
    s.shape(&shield, p.light, p.ink, OUT);
    s.line(&[[0.12, 0.66], [0.12, 0.33]], MID, p.ink);
    s.line(&[[0.035, 0.57], [0.21, 0.57]], MID, p.ink);
    // the spear, upright in his right hand, its leaf head
    s.pen(&[[-0.12, 0.3], [-0.12, 0.92]], &[0.018], p.deep, true);
    s.shape(
        &[[-0.12, 0.9], [-0.095, 0.95], [-0.12, 1.0], [-0.145, 0.95]],
        p.light,
        p.ink,
        MID,
    );
    s.shape(
        &ellipse([-0.11, 0.6], [0.04, 0.035], 14),
        p.card,
        p.ink,
        MID,
    );
}

fn rook(s: &mut Sheet, p: Palette) {
    // a warder on foot: his robe's hem and feet below the shield
    s.shape(
        &[[-0.2, 0.08], [0.2, 0.08], [0.18, 0.3], [-0.18, 0.3]],
        p.card,
        p.ink,
        OUT,
    );
    for k in 0..4 {
        let x = -0.12 + k as f32 * 0.08;
        s.line(&[[x, 0.26], [x, 0.1]], FINE, p.ink);
    }
    // the sword upright in his right hand
    s.shape(
        &[
            [-0.32, 0.16],
            [-0.28, 0.16],
            [-0.285, 0.86],
            [-0.3, 0.9],
            [-0.315, 0.86],
        ],
        p.light,
        p.ink,
        MID,
    );
    s.shape(
        &[[-0.36, 0.2], [-0.24, 0.2], [-0.24, 0.23], [-0.36, 0.23]],
        p.deep,
        p.ink,
        MID,
    );
    s.shape(
        &ellipse([-0.3, 0.13], [0.03, 0.025], 12),
        p.deep,
        p.ink,
        FINE,
    );
    s.shape(&ellipse([-0.3, 0.27], [0.05, 0.04], 14), p.card, p.ink, MID);
    // the head: a helmet, the wild eyes over the shield's rim
    let c = [0.0, 0.76];
    let r = [0.13, 0.12];
    s.shape(&ellipse(c, r, 36), p.card, p.ink, OUT);
    for side in [-1.0f32, 1.0] {
        let e = [side * 0.055, 0.79];
        s.fill(&ellipse(e, [0.042, 0.04], 20), p.light, false);
        s.pen(&ellipse(e, [0.042, 0.04], 20), &[FINE], p.ink, false);
        s.fill(&ellipse(e, [0.018, 0.018], 12), p.ink, false);
        s.line(
            &[[e[0] - 0.05 * side, 0.85], [e[0] + 0.04 * side, 0.83]],
            MID,
            p.ink,
        );
    }
    let helm = vec![
        [-0.14, 0.8],
        [0.14, 0.8],
        [0.12, 0.88],
        [0.0, 0.96],
        [-0.12, 0.88],
    ];
    s.shape(&helm, p.shade, p.ink, MID);
    s.line(&[[-0.13, 0.82], [0.13, 0.82]], FINE, p.ink);
    berserker_shield(s, p);
    base(s, p, 0.36);
}

/// The kite shield before the warder, its top in his teeth, his fingers over its edges.
fn berserker_shield(s: &mut Sheet, p: Palette) {
    // the kite shield before him, its top in his teeth
    let shield = vec![
        [-0.22, 0.72],
        [0.22, 0.72],
        [0.23, 0.52],
        [0.0, 0.14],
        [-0.23, 0.52],
    ];
    s.shape(&shield, p.shade, p.ink, OUT);
    s.hatch(&shield, -0.7, 0.04, p.ink);
    let inner = vec![
        [-0.18, 0.69],
        [0.18, 0.69],
        [0.19, 0.52],
        [0.0, 0.2],
        [-0.19, 0.52],
    ];
    s.pen(
        &[inner.clone(), vec![inner[0]]].concat(),
        &[MID],
        p.ink,
        false,
    );
    s.line(&[[0.0, 0.69], [0.0, 0.22]], MID, p.ink);
    s.line(&[[-0.19, 0.55], [0.19, 0.55]], MID, p.ink);
    for (x, y) in [(-0.09, 0.62), (0.09, 0.62), (-0.08, 0.45), (0.08, 0.45)] {
        s.fill(&ellipse([x, y], [0.022, 0.022], 12), p.ink, false);
    }
    // teeth biting the rim, and his fingers over its edges
    s.shape(
        &[[-0.08, 0.7], [0.08, 0.7], [0.08, 0.745], [-0.08, 0.745]],
        p.light,
        p.ink,
        MID,
    );
    for k in 0..5 {
        let x = -0.06 + k as f32 * 0.03;
        s.line(&[[x, 0.7], [x, 0.745]], FINE, p.ink);
    }
    for side in [-1.0f32, 1.0] {
        s.shape(
            &ellipse([side * 0.22, 0.6], [0.04, 0.05], 14),
            p.card,
            p.ink,
            MID,
        );
    }
}

fn pawn(s: &mut Sheet, p: Palette) {
    // a plain slab with a rounded top, cut with a border and a simple stem of leaves
    let slab = arch(0.22, 0.0, 0.6, 0.12, 20);
    s.shape(&slab, p.card, p.ink, OUT);
    let inner = arch(0.17, 0.05, 0.55, 0.1, 20);
    let mut ring = inner.clone();
    ring.push(inner[0]);
    s.line(&ring, MID, p.ink);
    s.line(&[[0.0, 0.1], [0.0, 0.45]], MID, p.ink);
    for k in 0..3 {
        let y = 0.16 + k as f32 * 0.1;
        for side in [-1.0f32, 1.0] {
            s.pen(
                &curve([0.0, y], [side * 0.08, y + 0.02], [side * 0.1, y + 0.08], 8),
                &[FINE],
                p.ink,
                false,
            );
        }
    }
    s.shape(
        &ellipse([0.0, 0.48], [0.035, 0.035], 14),
        p.shade,
        p.ink,
        FINE,
    );
}

/// Draws a piece's card: (colour, alpha) for each pixel of an `n`-pixel square.
pub fn draw(piece: u8, n: usize) -> (Vec<C>, Vec<f32>) {
    let p = if colour(piece) == WHITE {
        IVORY
    } else {
        STAINED
    };
    let mut s = Sheet::new(n, p.card);
    match kind(piece) {
        KING => king(&mut s, p),
        QUEEN => queen(&mut s, p),
        BISHOP => bishop(&mut s, p),
        KNIGHT => knight(&mut s, p),
        ROOK => rook(&mut s, p),
        _ => pawn(&mut s, p),
    }
    let alpha = s.cut(n as f32 * 0.012);
    // the card's margin outside the outline: the white card it was painted on
    let tone = s
        .tone
        .iter()
        .zip(&s.body)
        .map(|(&t, &b)| if b > 0.01 { t } else { CARD_STOCK })
        .collect();
    (tone, alpha)
}
