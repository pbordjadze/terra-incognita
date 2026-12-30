//! The players' trays and the bowls on them, on cels as `cels.rs`: a porcelain bowl for each bundle that
//! fed its asker, stacked on a wooden tray in the player's mark, the next one flying to it from the
//! asker's hand; a round's tray counted large in front, the bowls it could have held drawn in chalk.

use crate::cels::{Brush, INK, INK_C, NOODLE};
use crate::flume::{bowls, Flume, BOWL, BUNDLES};

pub const WOOD: [f32; 4] = [0.64, 0.46, 0.27, 1.0];
const VERMILION: [f32; 4] = [0.86, 0.30, 0.16, 1.0];
const PORCELAIN: [f32; 4] = [0.97, 0.97, 0.95, 1.0];
const COBALT: [f32; 4] = [0.20, 0.30, 0.64, 1.0];
/// When, after a bundle that fed its asker is done, their bowl leaves the hand (s), and how long it flies.
pub const FLY_FROM: f64 = 0.35;
const FLY: f64 = 0.6;

fn ease(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A porcelain bowl seen from the side (`r` its half width), a cobalt band round it, `heap` of noodles
/// heaped in it (0 .. 1), and maybe a player's pattern on its band.
pub fn bowl_shape(b: &mut Brush, c: [f64; 2], r: f64, heap: f64, player: Option<usize>) {
    if heap > 0.02 {
        let h = r * (0.25 + 0.55 * heap.sqrt());
        b.blob([c[0], c[1] - r * 0.15], h, NOODLE);
        for i in 0..3 {
            let y = c[1] - r * 0.15 - h * (0.1 + 0.25 * i as f64);
            b.line(
                [c[0] - h * 0.6, y],
                [c[0] + h * 0.6, y - h * 0.15],
                (r * 0.03).max(0.3),
                [0.80, 0.79, 0.72, 1.0],
            );
        }
    }
    // the body, rim to foot: rounded in, as a bowl turned on the wheel, traced as one shape
    let rows = 12;
    let row = |i: usize| {
        let t = i as f64 / (rows - 1) as f64;
        (0.97 - 0.6 * t.powf(1.8), -0.1 + 0.62 * t)
    };
    for (k, col) in [(r * 0.07 + INK, INK_C), (r * 0.07, PORCELAIN)] {
        for i in 0..rows {
            let (wd, y) = row(i);
            b.line(
                [c[0] - r * wd, c[1] + r * y],
                [c[0] + r * wd, c[1] + r * y],
                k,
                col,
            );
        }
        b.line(
            [c[0] - r * 0.3, c[1] + r * 0.62],
            [c[0] + r * 0.3, c[1] + r * 0.62],
            k * 1.2,
            col,
        );
    }
    // its turned shadow, away from the light, and the rim's lip
    b.wash(
        [c[0] + r * 0.45, c[1] + r * 0.12],
        [c[0] + r * 0.25, c[1] + r * 0.4],
        r * 0.18,
        r * 0.16,
        [0.70, 0.70, 0.72, 0.6],
    );
    b.line(
        [c[0] - r * 0.92, c[1] - r * 0.1],
        [c[0] + r * 0.92, c[1] - r * 0.1],
        r * 0.025,
        [0.62, 0.62, 0.64, 1.0],
    );
    b.wash(
        [c[0] - r * 0.5, c[1] + r * 0.05],
        [c[0] - r * 0.2, c[1] + r * 0.3],
        r * 0.08,
        r * 0.08,
        [1.0, 1.0, 1.0, 0.8],
    );
    b.line(
        [c[0] - r * 0.86, c[1] + r * 0.12],
        [c[0] + r * 0.86, c[1] + r * 0.12],
        r * 0.06,
        COBALT,
    );
    if let Some(pl) = player {
        mark(b, [c[0], c[1] + r * 0.12], r * 0.7, r * 0.08, pl);
    }
}

/// A player's mark along a band: stripes, dots, checks or waves, in vermilion.
fn mark(b: &mut Brush, c: [f64; 2], half: f64, r: f64, player: usize) {
    let n = 5u32;
    for i in 0..n {
        let x = c[0] - half + half * 2.0 * (i as f64 + 0.5) / n as f64;
        let y = c[1];
        match player % 4 {
            0 => b.line([x, y - r * 1.6], [x, y + r * 1.6], r * 0.7, VERMILION),
            1 => b.disc([x, y], r * 1.2, VERMILION),
            2 => {
                let o = if i.is_multiple_of(2) { -r } else { r };
                b.line(
                    [x - r * 1.2, y + o],
                    [x + r * 1.2, y + o],
                    r * 0.9,
                    VERMILION,
                );
            }
            _ => b.ring([x, y + r * 1.2], r * 1.8, r * 0.5, VERMILION),
        }
    }
}

/// A player's place on the boards: a wooden tray in their mark with the bowls their round fed stacked on
/// it, the next bowl flying to it; `places` bowls' outlines drawn faint where none was earned (a round's
/// tray counted at the front: what it could have held).
pub fn stack(
    b: &mut Brush,
    c: [f64; 2],
    half: f64,
    player: usize,
    n: usize,
    places: usize,
    flying: Option<([f64; 2], f64)>,
) {
    let r = half * 0.62;
    // its shadow on the boards
    b.wash(
        [c[0] - half * 0.9, c[1] + r * 1.0],
        [c[0] + half * 0.9, c[1] + r * 1.0],
        r * 0.22,
        r * 0.25,
        [0.18, 0.12, 0.07, 0.45],
    );
    // the tray: a low board on two feet, the player's mark along its edge
    b.bar(
        [c[0] - half * 0.7, c[1] + r * 0.7],
        [c[0] - half * 0.7, c[1] + r * 0.95],
        r * 0.1,
        WOOD,
    );
    b.bar(
        [c[0] + half * 0.7, c[1] + r * 0.7],
        [c[0] + half * 0.7, c[1] + r * 0.95],
        r * 0.1,
        WOOD,
    );
    b.bar(
        [c[0] - half, c[1] + r * 0.62],
        [c[0] + half, c[1] + r * 0.62],
        r * 0.1,
        WOOD,
    );
    b.line(
        [c[0] - half, c[1] + r * 0.5],
        [c[0] + half, c[1] + r * 0.5],
        r * 0.05,
        [0.80, 0.64, 0.42, 1.0],
    );
    mark(b, [c[0], c[1] + r * 0.66], half * 0.8, r * 0.035, player);
    let step = r * 0.74;
    for i in 0..n.min(BUNDLES) {
        let at = [
            c[0] + ((i * 7 % 3) as f64 - 1.0) * r * 0.04,
            c[1] - step * i as f64,
        ];
        bowl_shape(b, at, r, 0.0, Some(player));
    }
    for i in n.min(BUNDLES)..places.min(BUNDLES) {
        ghost_bowl(b, [c[0], c[1] - step * i as f64], r);
    }
    if let Some((from, k)) = flying {
        let to = [c[0], c[1] - step * n.min(BUNDLES) as f64];
        let k = ease(k);
        let at = [
            from[0] + (to[0] - from[0]) * k,
            from[1] + (to[1] - from[1]) * k - (k * std::f64::consts::PI).sin() * half * 1.2,
        ];
        bowl_shape(b, at, r * (0.7 + 0.3 * k), 0.0, Some(player));
    }
}

/// A bowl's outline in chalk, faint and broken: a place on the tray that no bundle filled.
fn ghost_bowl(b: &mut Brush, c: [f64; 2], r: f64) {
    let col = [0.96, 0.95, 0.90, 0.42];
    let w = (r * 0.045).max(0.5);
    let n = 14;
    for i in 0..n {
        if i % 2 == 1 {
            continue;
        }
        let pt = |k: f64| {
            let a = std::f64::consts::PI * k;
            [
                c[0] - a.cos() * r * 0.98,
                c[1] - r * 0.12 + a.sin() * r * 0.72,
            ]
        };
        b.line(
            pt(i as f64 / n as f64),
            pt((i + 1) as f64 / n as f64),
            w,
            col,
        );
    }
    for i in 0..5 {
        let x = c[0] - r * 0.98 + r * 1.96 * (i as f64 * 2.0 + 0.5) / 10.0;
        b.line(
            [x, c[1] - r * 0.12],
            [x + r * 0.18, c[1] - r * 0.12],
            w,
            col,
        );
    }
}

/// The bowl in flight to the stack, if one is (0 .. 1 of the way).
pub fn flight(f: &Flume) -> Option<f64> {
    let since = f.t - f.settled_at;
    (f.last_fill >= BOWL && since > FLY_FROM && since < FLY_FROM + FLY && f.player.is_some())
        .then(|| (since - FLY_FROM) / FLY)
}

/// The bowls a round has put on its stack so far (one still flying not yet).
pub fn landed(f: &Flume) -> usize {
    let n = bowls(&f.fills[..f.settled.min(BUNDLES)]);
    if flight(f).is_some() || (f.t - f.settled_at) <= FLY_FROM && f.last_fill >= BOWL {
        n.saturating_sub(1)
    } else {
        n
    }
}
