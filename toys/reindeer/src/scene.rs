//! What is chalked once a go, quickly, as a lightning sketch is: Kvaløya's hills with the spring's last
//! snow on them, its shore and the landing's pale beach between the rocks, the sound's far ripples, the
//! mainland's stony edge and its tussocks, a cloud or two. In the order the hand would draw it: far to
//! near. And on Kvaløya's pasture the herds already brought over, grazing: three drawn for each.

use crate::chalk::{Hand, Mark};
use crate::herd::{At, Deer};
use crate::sim::Rng;
use crate::view::View;
use crate::water::Water;

/// Kvaløya's fells above its shore at `x` (m above the water line, as drawn): rounded tops, a saddle.
fn hill(x: f64, ph: f64) -> f64 {
    let a = (x / 120.0 + ph).sin();
    let b = (x / 47.0 + 2.3 * ph).sin();
    let c = (x / 300.0 + 0.7 * ph).cos();
    (140.0 + 55.0 * a + 14.0 * b + 40.0 * c).max(40.0)
}

/// The marks of the scenery for this go's water, far to near.
pub fn scenery(v: &View, water: &Water, seed: u64, wins: u32, r: f32) -> Vec<Mark> {
    let mut marks = Vec::with_capacity(1600);
    let mut h = Hand {
        marks: &mut marks,
        rng: Rng::new(seed ^ 0x5CE1E),
        r,
    };
    sky(&mut h, v);
    hills(&mut h, v, water);
    far_shore(&mut h, v, water);
    pasture(&mut h, v, water, wins);
    sound(&mut h, v, water);
    near_shore(&mut h, v, water);
    marks
}

fn sky(h: &mut Hand, v: &View) {
    let (w, top) = (v.size[0], v.size[1] * 0.025);
    for i in 0..2 {
        let y = top + (0.025 * i as f64 + 0.01 * h.rng.unit()) * v.size[1];
        let x0 = h.rng.unit() * w * 0.5 - w * 0.15 + i as f64 * w * 0.3;
        let len = w * (0.35 + 0.2 * h.rng.unit());
        let n = 8;
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|k| {
                let f = k as f64 / n as f64;
                [x0 + len * f, y + (f * 6.0 + i as f64).sin() * 3.0 * v.ppp]
            })
            .collect();
        h.poly(&pts, 0.9, 0.32);
    }
}

/// Kvaløya's fells: the far ridge faint, the near one firm, each shaded on its far side with the chalk's
/// side in slanting strokes, and the spring's snow left bare near the tops.
fn hills(h: &mut Hand, v: &View, water: &Water) {
    let [x0, x1] = v.span(crate::water::SOUND, 60.0);
    let n = 64;
    let ph = water.far_ph;
    let s = v.scale(crate::water::SOUND);
    for layer in 0..2 {
        let k = if layer == 0 { 0.5 } else { 0.95 };
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|i| {
                let x = x0 + (x1 - x0) * i as f64 / n as f64;
                let base = v.px([x, water.far(x)]);
                let near = hill(x, ph) * 0.8;
                let up = if layer == 0 {
                    near + 60.0 + 0.4 * hill(x * 0.8 + 400.0, ph + 1.7)
                } else {
                    near
                };
                [base[0], base[1] - up * s]
            })
            .collect();
        h.poly(&pts, if layer == 0 { 0.8 } else { 1.1 }, k);
        for i in 0..n {
            let (p, q) = (pts[i], pts[i + 1]);
            let fall = q[1] - p[1];
            // the shaded side: where the ridge falls away to the right, strokes down the slope
            if fall <= 0.4 * v.ppp || h.rng.unit() < 0.25 {
                continue;
            }
            let reach = (fall * 3.0).min(40.0 * s) * (0.6 + 0.4 * h.rng.unit());
            let snow = 10.0 * s + h.rng.unit() * 18.0 * s;
            for j in 0..2 {
                let f = j as f64 / 2.0;
                let top = [p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f + snow];
                h.line(top, [top[0] - 0.35 * reach, top[1] + reach], 0.55, 0.3 * k);
            }
        }
    }
}

fn far_shore(h: &mut Hand, v: &View, water: &Water) {
    let [x0, x1] = v.span(crate::water::SOUND, 40.0);
    let n = 90;
    let pts: Vec<[f64; 2]> = (0..=n)
        .map(|i| {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            v.px([x, water.far(x)])
        })
        .collect();
    // the water line: pressed hard along the landing's beach, lighter under the rocks
    for (i, w) in pts.windows(2).enumerate() {
        let x = x0 + (x1 - x0) * (i as f64 + 0.5) / n as f64;
        let (wd, k) = if water.on_beach(x) {
            (1.4, 1.0)
        } else {
            (0.9, 0.6)
        };
        h.line(w[0], w[1], wd, k);
    }
    let s = v.scale(600.0);
    for i in 0..n {
        let x = x0 + (x1 - x0) * (i as f64 + h.rng.unit()) / n as f64;
        let q = v.px([x, water.far(x)]);
        if water.on_beach(x) {
            // the landing: pale sand, hatched with the chalk's side and dotted, running up from the water
            for _ in 0..9 {
                let up = h.rng.unit().powf(0.7) * 34.0 * s;
                let dx = h.rng.signed() * 5.0 * s;
                let a = [q[0] + dx, q[1] - up - 1.5 * s];
                h.line(a, [a[0] + 7.0 * s, a[1] - 3.0 * s], 1.3, 0.8);
            }
            let up = 18.0 * s * h.rng.unit();
            h.dot([q[0], q[1] - up], 0.7, 0.6);
        } else {
            // rocks: a crag's jagged face and its shadow, a boulder now and then
            let tall = (7.0 + 9.0 * h.rng.unit()) * s;
            let step = (x1 - x0) / n as f64 * v.scale(600.0);
            h.poly(
                &[
                    [q[0] - 0.5 * step, q[1] - 0.5 * s],
                    [q[0] - 0.1 * step, q[1] - tall],
                    [q[0] + 0.3 * step, q[1] - 0.6 * tall],
                    [q[0] + 0.5 * step, q[1] - 0.5 * s],
                ],
                0.6,
                0.36,
            );
            h.line(
                [q[0] + 0.05 * step, q[1] - 0.8 * tall],
                [q[0] + 0.25 * step, q[1] - 1.0 * s],
                0.5,
                0.3,
            );
            if h.rng.unit() < 0.25 {
                h.ring([q[0], q[1] - 2.0 * s], 3.0 * s, 0.6, 0.45);
            }
        }
    }
    // the beach's two ends: a big boulder either side, pressed hard, the landing between them
    for e in [-1.0, 1.0] {
        let x = water.beach + e * water.half;
        let q = v.px([x, water.far(x)]);
        h.ring([q[0], q[1] - 12.0 * s], 18.0 * s, 1.4, 0.97);
        h.ring([q[0], q[1] - 12.0 * s], 12.0 * s, 0.8, 0.6);
        h.ring([q[0] + e * 18.0 * s, q[1] - 6.0 * s], 10.0 * s, 1.1, 0.9);
        h.line(
            [q[0] - 4.0 * s, q[1] - 9.0 * s],
            [q[0] + 2.0 * s, q[1] - 3.0 * s],
            0.6,
            0.5,
        );
    }
    // the pasture above the landing: tussocks
    for _ in 0..24 {
        let x = water.beach + h.rng.signed() * water.half * 1.6;
        let y = water.far(x) + 30.0 + h.rng.unit() * 80.0;
        tussock(h, v, [x, y], 0.5);
    }
}

fn sound(h: &mut Hand, v: &View, water: &Water) {
    // the far water's long faint ripples: the sound is wide and the eye sees only lines far off
    for i in 0..14 {
        let y = 330.0 + 260.0 * (i as f64 / 14.0) + h.rng.signed() * 6.0;
        let [x0, x1] = v.span(y, 0.0);
        let a = x0 + (x1 - x0) * h.rng.unit();
        let len = (x1 - x0) * (0.06 + 0.12 * h.rng.unit());
        if water.wet([a, y]) {
            h.line(v.px([a, y]), v.px([a + len, y]), 0.6, 0.28);
        }
    }
}

fn near_shore(h: &mut Hand, v: &View, water: &Water) {
    let [x0, x1] = v.span(0.0, 30.0);
    let n = 70;
    let pts: Vec<[f64; 2]> = (0..=n)
        .map(|i| {
            let x = x0 + (x1 - x0) * i as f64 / n as f64;
            v.px([x, water.near(x)])
        })
        .collect();
    h.poly(&pts, 1.2, 0.95);
    let s = v.scale(0.0);
    // the stones along the edge
    for _ in 0..60 {
        let x = x0 + (x1 - x0) * h.rng.unit();
        let y = water.near(x) - 2.0 - 8.0 * h.rng.unit();
        let q = v.px([x, y]);
        let rad = (0.8 + 1.4 * h.rng.unit()) * s;
        h.ring(q, rad, 0.7, 0.6);
    }
    // the mainland's slope: tussocks, thinning, and the edge of an old snowfield
    let [b0, b1] = v.span(-200.0, 0.0);
    for _ in 0..70 {
        let x = b0 + (b1 - b0) * h.rng.unit();
        let y = -20.0 - 210.0 * h.rng.unit();
        tussock(h, v, [x, y], 0.55);
    }
    // an old snowfield's edge, hatched along its lower side
    let sx = b0 + (b1 - b0) * (0.1 + 0.25 * h.rng.unit());
    for i in 0..16 {
        let f = i as f64 / 15.0;
        let p = [sx + f * 90.0, -170.0 + 14.0 * (f * 3.1).sin()];
        let q = v.px(p);
        let s = v.scale(p[1]);
        h.line([q[0], q[1]], [q[0] + 3.0 * s, q[1] + 2.0 * s], 0.6, 0.45);
    }
}

fn tussock(h: &mut Hand, v: &View, p: [f64; 2], k: f64) {
    let q = v.px(p);
    let s = v.scale(p[1]);
    for i in -1..=1 {
        let lean = f64::from(i) * 1.4 + h.rng.signed() * 0.4;
        let tall = (2.6 + h.rng.unit()) * s;
        h.line(q, [q[0] + lean * s, q[1] - tall], 0.55, k);
    }
}

/// The herds already brought over, grazing on Kvaløya's pasture: three for each, up to forty.
fn pasture(h: &mut Hand, v: &View, water: &Water, wins: u32) {
    let [x0, x1] = v.span(crate::water::SOUND, -20.0);
    let mut rng = Rng::new(0x9A57);
    for i in 0..(wins * 3).min(40) {
        let x = x0 + (x1 - x0) * rng.unit();
        let y = water.far(x) + 45.0 + 110.0 * rng.unit();
        let mut d = Deer::new([x, y], 0.8 + 0.3 * rng.unit());
        d.at = At::Home;
        d.face = if rng.unit() < 0.5 {
            0.2
        } else {
            std::f64::consts::PI - 0.2
        };
        d.gait = f64::from(i);
        crate::chalk::deer(h, v, &d, false);
    }
}
