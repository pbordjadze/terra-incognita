//! The guests' heads, as Masaoka's cherubs: a big round face painted a warm pale flesh, traced in one thin
//! line apart from the hair, soft rose on the cheeks, big dark eyes with a catchlight, small brows and a
//! small mouth, and the mood in them: eager, slurping with the eyes shut, bowing, or robbed and glum
//! (the start of the loss drawn as the cartoon drew a shock, the gloom after it a little rain cloud).

use crate::cels::{Brush, Moment, INK_C, NOODLE};
use crate::people::{Look, Mood, Pose, SKIN, WHITE};

const CHEEK: [f32; 4] = [0.96, 0.58, 0.54, 0.5];
const HAIR: [f32; 4] = [0.12, 0.10, 0.10, 1.0];
const GREY_HAIR: [f32; 4] = [0.80, 0.80, 0.78, 1.0];
const RIBBON: [f32; 4] = [0.86, 0.30, 0.34, 1.0];
const STRAW: [f32; 4] = [0.90, 0.80, 0.50, 1.0];
/// How long the shock of a bundle taken shows (s).
const SHOCK: f64 = 0.7;

pub fn head(b: &mut Brush, p: &Pose, look: Look, m: Moment) {
    let (h, u) = (p.head, p.u);
    b.figure(|b| hair_behind(b, h, u, look));
    b.figure(|b| {
        // the neck under the chin, then the face
        b.part(
            [h[0], h[1] + 3.0 * u],
            [h[0], h[1] + 5.0 * u],
            1.2 * u,
            1.3 * u,
            SKIN,
        );
        b.flat(h, 4.0 * u, SKIN);
        b.wash(
            [h[0] + 1.0 * u, h[1] + 1.2 * u],
            [h[0] + 1.5 * u, h[1] + 1.6 * u],
            1.9 * u,
            1.2 * u,
            [0.86, 0.70, 0.60, 0.35],
        );
    });
    hair_front(b, h, u, look);
    // cheeks, rosier when eating
    let puff = if p.mood == Mood::Eating { 1.3 } else { 1.0 };
    for e in [-1.0, 1.0] {
        let c = [h[0] + e * 2.3 * u + 0.6 * u, h[1] + 1.4 * u];
        b.wash(c, c, 0.8 * u * puff, 0.6 * u, CHEEK);
    }
    eyes(b, p, m);
    mouth(b, p, m);
    if p.robbed < SHOCK {
        shock(b, h, u, p.robbed / SHOCK);
    }
    if p.mood == Mood::Dismayed {
        gloom(b, h, u, m);
    }
}

/// The start of a loss: the asker's start of surprise, jagged strokes thrown out round the head the
/// moment another's chopsticks take their bundle, and a drop of sweat flung off.
fn shock(b: &mut Brush, h: [f64; 2], u: f64, k: f64) {
    let out = 1.0 - (1.0 - k) * (1.0 - k);
    for i in 0..8 {
        let a = -std::f64::consts::PI * (0.05 + 0.9 * i as f64 / 7.0);
        let r0 = (5.2 + 1.6 * out) * u;
        let r1 = r0 + (1.6 + 0.8 * (i % 2) as f64) * u * (1.0 - k * 0.6);
        let mid = (r0 + r1) * 0.5;
        let kink = 0.35 * u;
        let p0 = [h[0] + a.cos() * r0, h[1] + a.sin() * r0];
        let pm = [
            h[0] + a.cos() * mid - a.sin() * kink,
            h[1] + a.sin() * mid + a.cos() * kink,
        ];
        let p1 = [h[0] + a.cos() * r1, h[1] + a.sin() * r1];
        b.line(p0, pm, 0.28 * u, INK_C);
        b.line(pm, p1, 0.28 * u, INK_C);
    }
}

/// The cartoon's little rain cloud over a glum head, raining on it a drawing at a time.
fn gloom(b: &mut Brush, h: [f64; 2], u: f64, m: Moment) {
    let c = [h[0] + 0.4 * u, h[1] - 7.6 * u];
    let grey = [0.46, 0.48, 0.52, 1.0];
    b.figure(|b| {
        for (dx, dy, r) in [(-1.9, 0.4, 1.4), (0.0, -0.5, 1.9), (1.9, 0.3, 1.5)] {
            b.flat([c[0] + dx * u, c[1] + dy * u], r * u, grey);
        }
    });
    for i in 0..3 {
        let x = c[0] + (i as f64 - 1.0) * 1.5 * u;
        let k = ((m.drawing as f64 * 0.5 + i as f64 * 0.37).fract()) * 2.4 * u;
        let y = c[1] + 1.8 * u + k;
        b.line(
            [x, y],
            [x - 0.2 * u, y + 0.9 * u],
            0.22 * u,
            [0.62, 0.78, 0.92, 1.0],
        );
    }
}

/// The eyes as the mood shows them (and a loss's brows and sweat).
fn eyes(b: &mut Brush, p: &Pose, m: Moment) {
    let (h, u) = (p.head, p.u);
    let look_x = 0.6 * u;
    let eye_y = h[1] + 0.2 * u;
    match p.mood {
        Mood::Eating | Mood::Bowing(_) => {
            // shut in contentment: two little arches, lashes down
            for e in [-1.0, 1.0] {
                let c = [h[0] + e * 1.5 * u + look_x, eye_y];
                b.line(
                    [c[0] - 0.7 * u, c[1] + 0.25 * u],
                    [c[0], c[1] - 0.3 * u],
                    0.22 * u,
                    INK_C,
                );
                b.line(
                    [c[0], c[1] - 0.3 * u],
                    [c[0] + 0.7 * u, c[1] + 0.25 * u],
                    0.22 * u,
                    INK_C,
                );
            }
        }
        _ => {
            for e in [-1.0, 1.0] {
                let c = [h[0] + e * 1.5 * u + look_x, eye_y];
                let tall = if p.mood == Mood::Asking { 0.42 } else { 0.3 };
                b.line(
                    [c[0], c[1] - tall * u],
                    [c[0], c[1] + tall * u],
                    0.55 * u,
                    INK_C,
                );
                b.disc([c[0] - 0.18 * u, c[1] - 0.28 * u], 0.2 * u, WHITE);
                // a lash at the outer corner
                b.line(
                    [c[0] + e * 0.45 * u, c[1] - 0.45 * u],
                    [c[0] + e * 0.85 * u, c[1] - 0.8 * u],
                    0.12 * u,
                    INK_C,
                );
            }
        }
    }
    // the brows: small arcs, raised in the middle when glum
    let glum = p.mood == Mood::Dismayed;
    for e in [-1.0, 1.0] {
        let c = [h[0] + e * 1.5 * u + look_x, eye_y - 1.5 * u];
        let (inner, outer) = if glum { (-0.45, 0.15) } else { (0.0, 0.0) };
        b.line(
            [c[0] - e * 0.55 * u, c[1] + inner * u],
            [c[0], c[1] - 0.2 * u],
            0.14 * u,
            INK_C,
        );
        b.line(
            [c[0], c[1] - 0.2 * u],
            [c[0] + e * 0.55 * u, c[1] + outer * u],
            0.14 * u,
            INK_C,
        );
    }
    // the nose: a touch of the shadow tone
    b.wash(
        [h[0] + look_x + 0.2 * u, h[1] + 1.1 * u],
        [h[0] + look_x + 0.4 * u, h[1] + 1.2 * u],
        0.22 * u,
        0.15 * u,
        [0.80, 0.56, 0.48, 0.8],
    );
    if glum {
        let wob = ((m.drawing as f64) * 1.1).sin() * 0.2 * u;
        b.blob(
            [h[0] + 4.4 * u, h[1] - 2.0 * u + wob],
            0.55 * u,
            [0.70, 0.86, 0.96, 1.0],
        );
    }
}

/// The mouth as the mood shows it: eager, slurping, aghast or smiling.
fn mouth(b: &mut Brush, p: &Pose, m: Moment) {
    let (h, u) = (p.head, p.u);
    let mouth = [h[0] + 0.8 * u, h[1] + 2.2 * u];
    let lip = [0.62, 0.22, 0.20, 1.0];
    match p.mood {
        Mood::Asking => {
            b.flat(mouth, 0.6 * u, lip);
        }
        Mood::Eating => {
            b.flat(mouth, 0.65 * u, [0.45, 0.12, 0.12, 1.0]);
            // the slurp: noodles drawn in, and the cartoon's lines for the sound of it
            for i in 0..3 {
                let x = mouth[0] - 0.3 * u + i as f64 * 0.3 * u;
                b.line(
                    [x, mouth[1]],
                    [x + 0.1 * u, mouth[1] + 2.6 * u],
                    0.14 * u,
                    NOODLE,
                );
            }
            let wig = ((m.drawing as f64) * 2.1).sin() * 0.3 * u;
            for i in 0..3 {
                let a = 0.2 + i as f64 * 0.45;
                let r0 = 1.6 * u + wig;
                let c = [mouth[0] + 0.6 * u, mouth[1]];
                b.line(
                    [c[0] + a.cos() * r0, c[1] - a.sin() * r0 * 0.6],
                    [
                        c[0] + a.cos() * (r0 + 1.2 * u),
                        c[1] - a.sin() * (r0 + 1.2 * u) * 0.6,
                    ],
                    0.16 * u,
                    INK_C,
                );
            }
        }
        Mood::Dismayed => {
            // turned down
            b.line(
                [mouth[0] - 0.55 * u, mouth[1] + 0.25 * u],
                [mouth[0], mouth[1] - 0.15 * u],
                0.16 * u,
                INK_C,
            );
            b.line(
                [mouth[0], mouth[1] - 0.15 * u],
                [mouth[0] + 0.55 * u, mouth[1] + 0.25 * u],
                0.16 * u,
                INK_C,
            );
        }
        _ => {
            // a small smile, a little lip in it
            b.wash(mouth, mouth, 0.35 * u, 0.2 * u, [0.86, 0.46, 0.42, 0.9]);
            b.line(
                [mouth[0] - 0.55 * u, mouth[1] - 0.15 * u],
                [mouth[0], mouth[1] + 0.15 * u],
                0.15 * u,
                INK_C,
            );
            b.line(
                [mouth[0], mouth[1] + 0.15 * u],
                [mouth[0] + 0.55 * u, mouth[1] - 0.15 * u],
                0.15 * u,
                INK_C,
            );
        }
    }
}

fn hair_behind(b: &mut Brush, head: [f64; 2], u: f64, look: Look) {
    match look {
        Look::Bob => b.flat([head[0], head[1] - 0.4 * u], 4.5 * u, HAIR),
        Look::Bun => {
            b.flat([head[0] - 0.8 * u, head[1] - 4.2 * u], 1.9 * u, GREY_HAIR);
            b.flat([head[0], head[1] - 0.7 * u], 4.3 * u, GREY_HAIR);
            b.tone(
                [head[0], head[1] - 0.7 * u],
                [head[0], head[1] - 0.7 * u],
                4.3 * u,
                GREY_HAIR,
            );
        }
        Look::Ribbon => {
            b.flat([head[0] - 0.4 * u, head[1] - 0.4 * u], 4.4 * u, HAIR);
            for c in [[-3.9, -2.9], [-2.4, -4.1]] {
                b.flat([head[0] + c[0] * u, head[1] + c[1] * u], 1.4 * u, RIBBON);
            }
        }
        Look::Hat => {}
    }
}

fn hair_front(b: &mut Brush, head: [f64; 2], u: f64, look: Look) {
    // the sheen on black hair: a soft pale arc, as the painters left it
    let sheen = |b: &mut Brush| {
        b.wash(
            [head[0] - 2.6 * u, head[1] - 3.0 * u],
            [head[0] - 0.4 * u, head[1] - 3.9 * u],
            0.35 * u,
            0.35 * u,
            [0.55, 0.55, 0.58, 0.7],
        );
    };
    match look {
        // the fringe cut straight
        Look::Bob => {
            b.part(
                [head[0] - 2.9 * u, head[1] - 2.3 * u],
                [head[0] + 2.9 * u, head[1] - 2.3 * u],
                1.2 * u,
                1.2 * u,
                HAIR,
            );
            sheen(b);
        }
        Look::Ribbon => {
            b.part(
                [head[0] - 2.7 * u, head[1] - 2.6 * u],
                [head[0] + 2.5 * u, head[1] - 3.0 * u],
                1.0 * u,
                0.9 * u,
                HAIR,
            );
            sheen(b);
        }
        Look::Bun => b.part(
            [head[0] - 2.8 * u, head[1] - 2.6 * u],
            [head[0] + 2.6 * u, head[1] - 3.0 * u],
            0.8 * u,
            0.8 * u,
            GREY_HAIR,
        ),
        Look::Hat => {
            b.figure(|b| {
                b.part(
                    [head[0] - 6.4 * u, head[1] - 2.4 * u],
                    [head[0] + 6.4 * u, head[1] - 2.4 * u],
                    0.8 * u,
                    0.8 * u,
                    STRAW,
                );
                b.part(
                    [head[0], head[1] - 2.6 * u],
                    [head[0], head[1] - 4.2 * u],
                    3.0 * u,
                    2.4 * u,
                    STRAW,
                );
                b.tone(
                    [head[0], head[1] - 2.6 * u],
                    [head[0], head[1] - 4.2 * u],
                    2.6 * u,
                    STRAW,
                );
            });
            b.line(
                [head[0] - 2.9 * u, head[1] - 2.9 * u],
                [head[0] + 2.9 * u, head[1] - 2.9 * u],
                0.5 * u,
                [0.3, 0.2, 0.12, 1.0],
            );
        }
    }
}
