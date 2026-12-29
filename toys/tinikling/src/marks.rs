//! The marks a cartoonist puts on a moment so it can't be missed: on every step, a burst of strokes off
//! the foot and the bandurria's note itself drawn rising out of it (two beamed for a perfect step, a
//! crooked, wilting one for a rough); faint footprints where the next step should land; and the round's
//! score scratched big in the plaza's dust as tallies, five to a gate, with the best round's tallies
//! ghosted ahead of them and a paper flag on a stick where it ended.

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
    if took != Took::Rough {
        // the burst: strokes thrown out round the foot, quick to fly and slow to fade
        let n = if took == Took::Perfect { 11 } else { 7 };
        for i in 0..n {
            let t = PI * (i as f64 + 0.5) / n as f64;
            let (r0, r1) = (0.18 + 0.3 * out, 0.32 + 0.42 * out.sqrt());
            let (r0, r1) = (r0 * big, r1 * big);
            p.line(
                [f[0] + r0 * t.cos(), f[1] + r0 * t.sin() * 0.75],
                [f[0] + r1 * t.cos(), f[1] + r1 * t.sin() * 0.75],
                2.0,
                k.sqrt(),
            );
        }
    }
    // the note she played, rising off the foot
    // (thrown out to her side, clear of her skirt, and up)
    let rise = 0.2 + 0.85 * out;
    let c = [f[0] + side * (0.6 + 0.3 * out) - 0.1, f[1] + rise];
    let size = 0.2 * big + 0.06;
    let dark = k.sqrt();
    match took {
        Took::Perfect => beamed(p, c, size, dark, side),
        Took::Good => note(p, c, size, dark, 0.0),
        Took::Rough => note(p, c, size, dark, 0.9 + 0.6 * out),
    }
}

/// A quaver: a hatched oval head, its stem, its flag; `wilt` bends the stem over (a sour note).
fn note(p: &mut Pencil, c: [f64; 2], s: f64, dark: f64, wilt: f64) {
    head(p, c, s, dark);
    let foot = [c[0] + s * 0.5, c[1] + s * 0.1];
    let top = [
        foot[0] + s * 1.2 * wilt.sin(),
        foot[1] + s * 2.2 * wilt.cos().max(0.2),
    ];
    let mid = [foot[0] + s * 0.4 * wilt, foot[1] + s * 1.3];
    p.curve(foot, mid, top, 1.8, dark);
    // the flag curls from the stem's top
    let dir = if wilt > 0.0 { -1.0 } else { 1.0 };
    p.curve(
        top,
        [top[0] + s * 0.9, top[1] - s * 0.5 * dir],
        [top[0] + s * 0.5, top[1] - s * 1.3 * dir],
        1.6,
        dark,
    );
}

/// Two quavers beamed: a perfect step's.
fn beamed(p: &mut Pencil, c: [f64; 2], s: f64, dark: f64, side: f64) {
    // the second away from her, a little higher
    let c2 = [c[0] + side * s * 1.5, c[1] + s * 0.45];
    let tops = [
        [c[0] + s * 0.5, c[1] + s * 2.3],
        [c2[0] + s * 0.5, c2[1] + s * 2.3],
    ];
    for (q, t) in [(c, tops[0]), (c2, tops[1])] {
        head(p, q, s, dark);
        p.line([q[0] + s * 0.5, q[1] + s * 0.1], t, 1.8, dark);
    }
    for k in [0.0, 0.38] {
        p.line(
            [tops[0][0], tops[0][1] - s * k],
            [tops[1][0], tops[1][1] - s * k],
            2.6,
            dark,
        );
    }
}

fn head(p: &mut Pencil, c: [f64; 2], s: f64, dark: f64) {
    let (rx, ry) = (s * 0.5, s * 0.34);
    p.paper(c, s * 0.6);
    p.ellipse(c, rx, ry, 1.6, dark);
    p.hatch(
        [c[0] - rx, c[1] - ry],
        [c[0] + rx, c[1] + ry],
        0.5,
        1.6,
        1.2,
        &|q| ((q[0] - c[0]) / rx).powi(2) + ((q[1] - c[1]) / ry).powi(2) < 1.0,
        &|_| dark,
    );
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
/// round's ghosted where these haven't reached, with a flag on a stick after its last.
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
        pennant(p, [q[0] + 0.2, q[1]], h, n > best);
    }
}

/// The best round's mark: a stick pushed into the dust after its last tally, a paper flag on it (the
/// fiesta's, off the string), standing taller once this round has passed it.
fn pennant(p: &mut Pencil, q: [f64; 2], h: f64, passed: bool) {
    let tall = if passed { 1.6 } else { 1.35 } * h;
    let top = [q[0] + 0.02, q[1] + tall];
    p.line([q[0], q[1] - 0.03], top, 2.0, 1.0);
    let flag = [top, [top[0] + 0.3, top[1] - 0.09], [top[0], top[1] - 0.2]];
    p.paper(flag[1], 0.05);
    p.path(&[flag[0], flag[1], flag[2]], 1.5, 1.0);
    let inside = move |r: [f64; 2]| {
        let u = (r[0] - top[0]) / 0.3;
        (0.0..1.0).contains(&u) && (r[1] - (top[1] - 0.1)).abs() < 0.1 * (1.0 - u)
    };
    p.hatch(
        [top[0], top[1] - 0.2],
        [top[0] + 0.3, top[1]],
        0.9,
        2.0,
        1.0,
        &inside,
        &|_| if passed { 0.9 } else { 0.6 },
    );
}
