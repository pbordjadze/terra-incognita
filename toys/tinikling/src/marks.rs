//! The marks a cartoonist puts on a moment so it can't be missed: on every step, a burst of strokes off
//! the foot (a double ring for a perfect step, a few crooked ones for a rough); faint footprints where the next step should land; and the round's
//! score scratched big in the plaza's dust as tallies, five to a gate, with the best round's tallies
//! ghosted ahead of them and a board lettered BEST where it ended.

use crate::pencil::Pencil;
use crate::scene::{g, OUT};
use std::f64::consts::PI;

/// How the last step went, for its mark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Took {
    #[default]
    Perfect,
    Good,
    Rough,
}

/// The step's mark: `k` 1 the moment it was taken, fading to 0; `a` where the dancer lands (across
/// the poles, −1..1), `side` the foot (−1 left).
pub fn step(p: &mut Pencil, k: f64, a: f64, side: f64, took: Took) {
    if k <= 0.0 {
        return;
    }
    let f = g(a * OUT + side * 0.08, 0.0, 0.0);
    let big = match took {
        Took::Perfect => 1.0,
        Took::Good => 0.75,
        Took::Rough => 0.5,
    };
    let out = 1.0 - k;
    // the burst: strokes thrown out all round the foot, quick to fly and slow to fade; a perfect
    // step's a ring of them with a second ring of dashes beyond; a rough one's a few crooked, short
    let n = match took {
        Took::Perfect => 16,
        Took::Good => 10,
        Took::Rough => 5,
    };
    let (weight, dark) = match took {
        Took::Rough => (1.4, 0.75 * k.sqrt()),
        _ => (2.6, k.sqrt()),
    };
    for i in 0..n {
        let t = PI * 2.0 * (i as f64 + 0.5) / n as f64 + 0.1;
        let (r0, r1) = (0.2 + 0.32 * out, 0.38 + 0.5 * out.sqrt());
        let (r0, r1) = (r0 * big, r1 * big);
        let bend = if took == Took::Rough { 0.5 } else { 0.0 };
        p.line(
            [f[0] + r0 * t.cos(), f[1] + r0 * t.sin() * 0.6],
            [
                f[0] + r1 * (t + bend).cos(),
                f[1] + r1 * (t + bend).sin() * 0.6,
            ],
            weight,
            dark,
        );
        if took == Took::Perfect {
            let (r2, r3) = (r1 + 0.08, r1 + 0.16);
            let t = t + PI / n as f64;
            p.line(
                [f[0] + r2 * t.cos(), f[1] + r2 * t.sin() * 0.6],
                [f[0] + r3 * t.cos(), f[1] + r3 * t.sin() * 0.6],
                2.0,
                dark,
            );
        }
    }
}

/// Footprints where the next step lands (`a` across the poles), pressed darker as its beat nears (`k`):
/// a pair of bare soles, their balls shaded, as a dance teacher chalks them.
pub fn footprints(p: &mut Pencil, a: f64, k: f64) {
    let dark = 0.4 + 0.6 * k * k;
    for side in [-1.0, 1.0] {
        let c = g(a * OUT + side * 0.13, 0.0, side * 0.05);
        let (ball, heel) = ([c[0], c[1] + 0.05], [c[0], c[1] - 0.07]);
        p.ellipse(ball, 0.085, 0.055, 1.6, dark);
        p.ellipse(heel, 0.06, 0.04, 1.6, dark);
        p.hatch(
            [ball[0] - 0.085, ball[1] - 0.055],
            [ball[0] + 0.085, ball[1] + 0.055],
            0.6,
            2.2,
            0.9,
            &|q| ((q[0] - ball[0]) / 0.085).powi(2) + ((q[1] - ball[1]) / 0.055).powi(2) < 1.0,
            &|_| dark * 0.8,
        );
        for t in 0..4 {
            let x = c[0] + (t as f64 - 1.5) * 0.04 - side * 0.01;
            p.circle(
                [x, c[1] + 0.13 - (t as f64 - 1.5).abs() * 0.012],
                0.018,
                1.2,
                dark,
            );
        }
    }
}

/// Where tally `i` is scratched: fifteen to a row, five to a gate, in the plaza's dust to the right of
/// the poles' near end (two rows), then beyond the dance's far end.
fn tally_at(i: usize) -> ([f64; 2], bool) {
    let row = i / 15;
    let gate = ((i % 15) / 5) as f64;
    let j = i % 5;
    let (x0, y) = if row < 2 {
        (0.45, -0.98 - row as f64 * 0.7)
    } else {
        (-1.62, 2.2)
    };
    (
        [x0 + gate * 0.55 + j.min(3) as f64 * 0.11, y],
        j == 4, // the fifth crosses the four
    )
}

/// The score in the dust: `n` tallies this round, the newest freshly cut (`fresh` 1 → 0), and the best
/// round's ghosted where these haven't reached, with a BEST sign after its last.
pub fn tally(p: &mut Pencil, n: usize, best: usize, fresh: f64) {
    let h = 0.54;
    for i in 0..n.max(best) {
        let (q, cross) = tally_at(i);
        let ghost = i >= n;
        let newest = !ghost && i + 1 == n && fresh > 0.0;
        let dark = if ghost { 0.34 } else { 1.0 };
        let weight = if ghost {
            1.0
        } else if newest {
            3.4 + 1.6 * fresh
        } else {
            3.2
        };
        let lean = (i as f64 * 1.7).sin() * 0.02;
        let (a, b) = if cross {
            ([q[0] - 0.4, q[1] + h * 0.22], [q[0] + 0.08, q[1] + h * 0.7])
        } else {
            ([q[0] - lean, q[1]], [q[0] + lean, q[1] + h])
        };
        p.line(a, b, weight, dark);
        if newest {
            // the dust thrown up as it is cut
            for k in 0..5 {
                let t = PI * (0.1 + 0.2 * k as f64);
                let r = 0.1 + 0.16 * (1.0 - fresh);
                let c = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                p.circle([c[0] + r * t.cos(), c[1] + r * t.sin()], 0.02, 1.0, fresh);
            }
        }
    }
    if best > 0 {
        let (q, _) = tally_at(best - 1);
        sign(p, [q[0] + 0.2, q[1]], h, n > best);
    }
}

/// The best round's mark: a board on a stake pushed into the dust after its last tally, BEST lettered on
/// it by hand; once this round's tallies pass it, it is knocked askew.
fn sign(p: &mut Pencil, q: [f64; 2], h: f64, passed: bool) {
    let tall = 1.3 * h;
    let tilt: f64 = if passed { -0.42 } else { 0.03 };
    let (sn, cs) = tilt.sin_cos();
    let top = [q[0] - sn * tall, q[1] + cs * tall];
    p.line([q[0], q[1] - 0.03], top, 2.2, 1.0);
    // the board: kept on the sheet (the near end's tallies run to its edge), turned with its stake
    let (bw, bh) = (0.74, 0.27);
    let c = [(top[0] - 0.05).min(1.62), top[1] + 0.02];
    let at = |u: f64, v: f64| {
        let (x, y) = ((u - 0.5) * bw, (v - 0.5) * bh);
        [c[0] + x * cs - y * sn, c[1] + x * sn + y * cs]
    };
    let corners = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
    p.paper_band(at(0.0, 0.5), at(1.0, 0.5), bh * 0.55);
    p.path(
        &[corners[0], corners[1], corners[2], corners[3], corners[0]],
        1.8,
        1.0,
    );
    // its grain, faint
    for v in [0.3, 0.7] {
        p.line(at(0.04, v), at(0.96, v), 0.8, 0.25);
    }
    // the letters, each in a box 0..1 a side, four to the board
    let letters: [&[&[(f64, f64)]]; 4] = [
        &[
            &[
                (0.0, 0.0),
                (0.0, 1.0),
                (0.55, 1.0),
                (0.78, 0.84),
                (0.55, 0.52),
                (0.0, 0.52),
            ],
            &[(0.55, 0.52), (0.82, 0.3), (0.62, 0.0), (0.0, 0.0)],
        ],
        &[
            &[(0.78, 1.0), (0.0, 1.0), (0.0, 0.0), (0.78, 0.0)],
            &[(0.0, 0.52), (0.62, 0.52)],
        ],
        &[&[
            (0.78, 0.88),
            (0.55, 1.0),
            (0.2, 1.0),
            (0.02, 0.82),
            (0.12, 0.6),
            (0.66, 0.42),
            (0.8, 0.2),
            (0.6, 0.0),
            (0.2, 0.0),
            (0.0, 0.14),
        ]],
        &[&[(0.0, 1.0), (0.84, 1.0)], &[(0.42, 1.0), (0.42, 0.0)]],
    ];
    for (k, strokes) in letters.iter().enumerate() {
        for stroke in strokes.iter() {
            let pts: Vec<[f64; 2]> = stroke
                .iter()
                .map(|&(u, v)| at(0.1 + 0.21 * (k as f64 + u * 0.72), 0.2 + 0.6 * v))
                .collect();
            p.path(&pts, 2.2, 1.0);
        }
    }
}
