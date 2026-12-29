//! The guests along the flume and the players' trays, on cels as `cels.rs`.

use crate::cels::{trough, Brush, Moment, INK, INK_C, NOODLE};
use crate::flume::{Flume, Where, AT, BUNDLES, GUESTS, LIFT, SLIP};
use crate::look::View;

const SKIN: [f32; 4] = [0.94, 0.80, 0.68, 1.0];
const HAIR: [f32; 4] = [0.10, 0.08, 0.08, 1.0];
const LACQUER: [f32; 4] = [0.13, 0.08, 0.07, 1.0];
const VERMILION: [f32; 4] = [0.86, 0.30, 0.16, 1.0];
const PORCELAIN: [f32; 4] = [0.96, 0.96, 0.94, 1.0];
const COBALT: [f32; 4] = [0.18, 0.28, 0.62, 1.0];
const CHOPSTICK: [f32; 4] = [0.80, 0.66, 0.42, 1.0];

/// Each guest: their size, the garment's paint, and how their hair is done.
struct Kind {
    size: f64,
    cloth: [f32; 4],
    look: Look,
}

#[derive(Clone, Copy)]
enum Look {
    Bob,
    Bun,
    Hat,
    Ribbon,
}

const KINDS: [Kind; GUESTS] = [
    Kind {
        size: 0.84,
        cloth: [0.82, 0.30, 0.24, 1.0],
        look: Look::Bob,
    },
    Kind {
        size: 1.0,
        cloth: [0.42, 0.48, 0.64, 1.0],
        look: Look::Bun,
    },
    Kind {
        size: 1.08,
        cloth: [0.15, 0.20, 0.42, 1.0],
        look: Look::Hat,
    },
    Kind {
        size: 0.94,
        cloth: [0.90, 0.90, 0.94, 1.0],
        look: Look::Ribbon,
    },
];

fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn ease(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The guests' bodies and heads, behind the flume.
pub fn bodies(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    for g in 0..GUESTS {
        let k = &KINDS[g];
        let u = v.stage().1 * 0.015 * k.size;
        let hips = v.seat(g);
        let asking = f.asker == g && f.lead().is_some();
        let bob = if asking {
            ((m.drawing as f64) * 0.9).sin().abs() * u * 0.8
        } else {
            0.0
        };
        let sh = [hips[0], hips[1] - 7.0 * u - bob];
        b.bar(hips, sh, 4.3 * u, k.cloth);
        // the collar's crossing
        b.line(
            [sh[0] - 1.6 * u, sh[1] + 0.3 * u],
            [sh[0] + 0.6 * u, sh[1] + 3.2 * u],
            0.45 * u,
            [0.95, 0.94, 0.9, 1.0],
        );
        let head = [sh[0], sh[1] - 4.6 * u];
        hair_behind(b, head, u, k.look);
        b.blob(head, 3.5 * u, SKIN);
        hair_front(b, head, u, k.look);
        // eyes, and the mouth open while noodles come up to it
        let eating =
            f.strands.iter().flatten().any(
                |s| matches!(s.at, Where::Caught(gg, at) if gg == g && f.t - at > LIFT * 0.55),
            );
        let look = if g == 0 { 0.8 } else { 0.6 };
        for e in [-1.0, 1.0] {
            b.disc(
                [head[0] + e * 1.2 * u + look * u, head[1] - 0.2 * u],
                0.42 * u,
                INK_C,
            );
        }
        let mouth = [head[0] + 0.9 * u, head[1] + 1.7 * u];
        if eating {
            b.disc(mouth, 0.8 * u, [0.35, 0.1, 0.1, 1.0]);
        } else {
            b.line(
                [mouth[0] - 0.5 * u, mouth[1]],
                [mouth[0] + 0.5 * u, mouth[1]],
                0.25 * u,
                INK_C,
            );
        }
    }
}

fn hair_behind(b: &mut Brush, head: [f64; 2], u: f64, look: Look) {
    match look {
        Look::Bob => b.blob([head[0], head[1] - 0.4 * u], 3.9 * u, HAIR),
        Look::Bun => {
            b.blob(
                [head[0] - 0.6 * u, head[1] - 3.4 * u],
                1.7 * u,
                [0.72, 0.72, 0.72, 1.0],
            );
            b.blob(
                [head[0], head[1] - 0.6 * u],
                3.7 * u,
                [0.72, 0.72, 0.72, 1.0],
            );
        }
        Look::Ribbon => {
            b.blob([head[0] - 0.4 * u, head[1] - 0.3 * u], 3.8 * u, HAIR);
            b.blob(
                [head[0] - 3.4 * u, head[1] - 2.6 * u],
                1.2 * u,
                [0.85, 0.25, 0.3, 1.0],
            );
            b.blob(
                [head[0] - 2.0 * u, head[1] - 3.6 * u],
                1.2 * u,
                [0.85, 0.25, 0.3, 1.0],
            );
        }
        Look::Hat => {}
    }
}

fn hair_front(b: &mut Brush, head: [f64; 2], u: f64, look: Look) {
    match look {
        // the fringe cut straight
        Look::Bob => b.line(
            [head[0] - 2.6 * u, head[1] - 1.9 * u],
            [head[0] + 2.6 * u, head[1] - 1.9 * u],
            1.25 * u,
            HAIR,
        ),
        Look::Ribbon => b.line(
            [head[0] - 2.4 * u, head[1] - 2.2 * u],
            [head[0] + 2.2 * u, head[1] - 2.6 * u],
            1.0 * u,
            HAIR,
        ),
        Look::Bun => b.line(
            [head[0] - 2.6 * u, head[1] - 2.0 * u],
            [head[0] + 2.4 * u, head[1] - 2.4 * u],
            0.9 * u,
            [0.72, 0.72, 0.72, 1.0],
        ),
        Look::Hat => {
            let straw = [0.86, 0.76, 0.46, 1.0];
            b.bar(
                [head[0] - 5.8 * u, head[1] - 2.0 * u],
                [head[0] + 5.8 * u, head[1] - 2.0 * u],
                0.8 * u,
                straw,
            );
            b.blob([head[0], head[1] - 3.2 * u], 2.7 * u, straw);
            b.line(
                [head[0] - 2.6 * u, head[1] - 2.5 * u],
                [head[0] + 2.6 * u, head[1] - 2.5 * u],
                0.55 * u,
                [0.3, 0.2, 0.12, 1.0],
            );
        }
    }
}

/// The guests' arms: the chopsticks reaching into the flume (snapping, lifting what they catch) and the
/// bowl in the other hand, raised high by the guest who is asking.
pub fn arms(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let (_, n) = View::along(f.shown());
    let w = trough(v);
    for g in 0..GUESTS {
        let k = &KINDS[g];
        let u = v.stage().1 * 0.015 * k.size;
        let hips = v.seat(g);
        let sh = [hips[0], hips[1] - 7.0 * u];
        let head = [sh[0], sh[1] - 4.6 * u];
        let mouth = [head[0] + 1.6 * u, head[1] + 2.0 * u];
        let dip = v.at(AT[g], f.shown());
        let dip = [dip[0] + n[0] * w * 0.1, dip[1] + n[1] * w * 0.1];
        // how far up a caught mouthful is (0 in the water .. 1 at the mouth)
        let mut up: f64 = 0.0;
        for s in f.strands.iter().flatten() {
            if let Where::Caught(gg, at) = s.at {
                if gg == g {
                    up = up.max((f.t - at) / LIFT);
                }
            }
        }
        let tip = lerp(dip, [mouth[0] + 1.0 * u, mouth[1] + 1.4 * u], ease(up));
        let hand = [tip[0] - 1.6 * u, tip[1] - 6.0 * u];
        let shoulder = [sh[0] + 2.6 * u, sh[1] + 0.8 * u];
        let elbow = [
            (shoulder[0] + hand[0]) * 0.5 + 2.2 * u,
            (shoulder[1] + hand[1]) * 0.5 + 1.5 * u,
        ];
        b.bar(shoulder, elbow, 1.45 * u, k.cloth);
        b.bar(elbow, hand, 1.2 * u, k.cloth);
        // the chopsticks: open while waiting, shut just after a snap
        let gu = &f.guests[g];
        let since = f.t - gu.last_snap;
        let open = if since < 0.14 { 0.15 } else { 0.9 };
        let (side, _) = View::along(f.shown());
        for e in [-1.0, 1.0] {
            let t2 = [
                tip[0] + side[0] * e * open * u,
                tip[1] + side[1] * e * open * u,
            ];
            b.line(hand, t2, 0.32 * u + 0.3, INK_C);
            b.line(hand, t2, 0.2 * u, CHOPSTICK);
        }
        b.blob(hand, 1.1 * u, SKIN);
        // what hangs from them
        if up > 0.0 {
            for i in 0..4 {
                let o = (i as f64 - 1.5) * 0.45 * u;
                let pts: Vec<[f64; 2]> = (0..5)
                    .map(|j| {
                        let y = j as f64 * 1.3 * u;
                        [
                            tip[0] + o + (j as f64 * 1.9 + i as f64).sin() * 0.4 * u,
                            tip[1] + y,
                        ]
                    })
                    .collect();
                b.strand(&pts, 0.28 * u + 0.25, NOODLE);
            }
        }
        // a snap that caught nothing at speed throws up drops
        if since < 0.3 && gu.last_caught == 0 && f.water * 0.9 > SLIP * 0.85 && up <= 0.0 {
            for i in 0..4 {
                let a = -1.2 - i as f64 * 0.35;
                let r = (1.2 + since * 12.0) * u;
                b.blob(
                    [dip[0] + a.cos() * r, dip[1] + a.sin() * r],
                    0.35 * u,
                    [0.6, 0.8, 0.92, 1.0],
                );
            }
        }
        bowl_arm(b, f, g, u, sh, head, m);
        // the asker, given what they asked for: delight, drawn as the cartoon drew it
        let joy = f.t - f.cheered;
        if f.asker == g && (0.0..1.1).contains(&joy) {
            for i in 0..7 {
                let a = -2.9 + i as f64 * 0.42;
                let r0 = (5.0 + joy * 3.0) * u;
                let r1 = r0 + 2.4 * u * (1.0 - joy / 1.1);
                b.line(
                    [head[0] + a.cos() * r0, head[1] + a.sin() * r0],
                    [head[0] + a.cos() * r1, head[1] + a.sin() * r1],
                    0.4 * u,
                    INK_C,
                );
            }
        }
    }
}

fn bowl_arm(b: &mut Brush, f: &Flume, g: usize, u: f64, sh: [f64; 2], head: [f64; 2], m: Moment) {
    let k = &KINDS[g];
    let asking = f.asker == g && f.lead().is_some();
    let shoulder = [sh[0] - 2.6 * u, sh[1] + 0.8 * u];
    let bob = ((m.drawing as f64) * 0.9).sin().abs() * u * 0.8;
    let bowl = if asking {
        [head[0] - 3.2 * u, head[1] - 6.5 * u - bob]
    } else {
        [sh[0] - 3.6 * u, sh[1] + 3.6 * u]
    };
    let elbow = [
        shoulder[0] - 2.8 * u,
        (shoulder[1] + bowl[1]) * 0.5 + 1.2 * u,
    ];
    b.bar(shoulder, elbow, 1.45 * u, k.cloth);
    b.bar(elbow, [bowl[0], bowl[1] + 1.6 * u], 1.2 * u, k.cloth);
    // the bowl, its noodles heaped as they are eaten
    let heap = (f.guests[g].eaten as f64 / 40.0).min(1.0);
    if heap > 0.0 {
        b.blob([bowl[0], bowl[1] - 0.6 * u], (1.0 + 1.4 * heap) * u, NOODLE);
    }
    b.bar(
        [bowl[0] - 2.0 * u, bowl[1]],
        [bowl[0] + 2.0 * u, bowl[1]],
        1.0 * u,
        PORCELAIN,
    );
    b.line(
        [bowl[0] - 1.8 * u, bowl[1] + 0.2 * u],
        [bowl[0] + 1.8 * u, bowl[1] + 0.2 * u],
        0.3 * u,
        COBALT,
    );
    if asking {
        // the cartoon's lines round a held-up bowl, drawn again each drawing
        for i in 0..3 {
            let a = -2.2 + i as f64 * 0.75 + ((m.drawing as f64) * 1.3 + i as f64).sin() * 0.12;
            let r0 = 3.6 * u;
            let r1 = 5.6 * u;
            let c = [bowl[0], bowl[1] - 0.5 * u];
            b.line(
                [c[0] + a.cos() * r0, c[1] + a.sin() * r0],
                [c[0] + a.cos() * r1, c[1] + a.sin() * r1],
                0.35 * u,
                INK_C,
            );
        }
    }
}

/// A player's tray: black lacquer in their own pattern, five small bowls, each filled by how much of its
/// bundle reached the guest who asked. `shown` bowls (from the left) show their noodles.
pub fn tray(
    b: &mut Brush,
    c: [f64; 2],
    half: f64,
    player: usize,
    fills: &[f32; BUNDLES],
    shown: usize,
    current: Option<usize>,
) {
    let r = half * 0.4;
    b.bar([c[0] - half + r, c[1]], [c[0] + half - r, c[1]], r, LACQUER);
    b.line(
        [c[0] - half + r, c[1] - r * 0.78],
        [c[0] + half - r, c[1] - r * 0.78],
        r * 0.08,
        VERMILION,
    );
    pattern(b, c, half, r, player);
    let step = (half * 2.0 - r * 1.2) / BUNDLES as f64;
    for (i, fill) in fills.iter().enumerate() {
        let x = c[0] - half + r * 0.6 + step * (i as f64 + 0.5);
        let br = step * 0.4;
        if current == Some(i) {
            b.ring([x, c[1]], br * 1.35, br * 0.16, PORCELAIN);
        }
        b.blob([x, c[1]], br, PORCELAIN);
        // the glaze inside, dark, so what is in the bowl shows
        b.disc([x, c[1]], br * 0.74, COBALT);
        let f = (*fill as f64).clamp(0.0, 1.0);
        if i < shown && f > 0.0 {
            let nr = br * 0.72 * f.sqrt();
            b.disc([x, c[1]], nr, NOODLE);
            b.ring(
                [x, c[1]],
                nr * 0.55,
                (br * 0.06).max(0.4),
                [0.80, 0.79, 0.72, 1.0],
            );
        }
    }
}

/// Each player's mark, in vermilion on the lacquer: stripes, dots, checks or waves.
fn pattern(b: &mut Brush, c: [f64; 2], half: f64, r: f64, player: usize) {
    let y = c[1] + r * 0.72;
    let n = 9u32;
    for i in 0..n {
        let x = c[0] - half + r + (half * 2.0 - r * 2.0) * (i as f64 + 0.5) / n as f64;
        match player % 4 {
            0 => b.line([x, y - r * 0.16], [x, y + r * 0.16], r * 0.05, VERMILION),
            1 => b.disc([x, y], r * 0.09, VERMILION),
            2 => {
                if i.is_multiple_of(2) {
                    b.line(
                        [x - r * 0.07, y - r * 0.07],
                        [x + r * 0.07, y - r * 0.07],
                        r * 0.09,
                        VERMILION,
                    );
                } else {
                    b.line(
                        [x - r * 0.07, y + r * 0.1],
                        [x + r * 0.07, y + r * 0.1],
                        r * 0.09,
                        VERMILION,
                    );
                }
            }
            _ => b.ring([x, y + r * 0.14], r * 0.16, r * 0.04, VERMILION),
        }
    }
    let _ = INK;
}
