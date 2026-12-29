//! The go's clock and the finger's answer, both in the world.
//!
//! The clock: each go begins with the current slack and it builds as the herd crosses (a tide's turning,
//! which takes hours, pressed into the go: invented for the game, `SOURCES.md`). A sea mark stands
//! in the shallows by the landing, a pole notched like a tide gauge with a broom at its top (Norway's
//! old sea marks): as the go runs the water falls down it notch by notch and the current's wake round
//! its foot grows longer, so how long the tide still allows is read off the pole.
//!
//! The finger's answer: wherever a finger touches, the chalk answers at once with a ring of ripples,
//! and while it leads the boat, a dotted course from the bow to the finger.

use crate::chalk::Hand;
use crate::sim::{turned, Sim};
use crate::view::View;
use crate::water::TIDE_MAX;

/// Where the sea mark stands: in the shallows just up-current of the landing.
pub fn stake_at(sim: &Sim) -> [f64; 2] {
    let w = &sim.water;
    let up = if w.tide < 0.0 { 1.0 } else { -1.0 };
    let x = w.beach + up * (w.half + 34.0);
    [x, w.far(x) - 36.0]
}

/// The sea mark, its water line where the tide has fallen to and its wake as long as the current runs.
pub fn stake(h: &mut Hand, v: &View, sim: &Sim) {
    let p = stake_at(sim);
    let s = v.px(p);
    let k = (v.scale(p[1]) * crate::chalk::FIG).max(3.0 * v.ppp);
    let tall = 30.0 * k;
    let top = [s[0], s[1] - tall];
    // the water has fallen down the pole by this much
    let fell = turned(sim.t.max(0.0)) * 0.62 * tall;
    let line = s[1] - 0.66 * tall + fell;
    // the pole, standing out of the water, and its broom
    h.line([s[0], line], top, 1.15, 0.95);
    for a in [-0.5f64, -0.15, 0.2, 0.55] {
        h.line(
            top,
            [top[0] + a.sin() * 3.2 * k, top[1] - a.cos().abs() * 3.0 * k],
            0.7,
            0.85,
        );
    }
    // the gauge's notches, each bared as the water falls past it
    for i in 0..6 {
        let y = top[1] + (0.3 + 0.12 * f64::from(i)) * tall;
        if y < line - 0.5 * k {
            let wide = if i % 2 == 0 { 2.2 } else { 1.3 };
            h.line([s[0], y], [s[0] + wide * k, y], 0.8, 0.85);
        }
    }
    // the weed and wet left on the bared pole
    if fell > 1.5 * k {
        h.line(
            [s[0] - 0.9 * k, s[1] - 0.66 * tall],
            [s[0] - 0.9 * k, line - 0.5 * k],
            0.6,
            0.4,
        );
    }
    // the water line round it, and the current's wake off its foot, down-current
    h.line([s[0] - 3.0 * k, line], [s[0] + 3.0 * k, line], 0.9, 0.8);
    let run = sim.water.tide_now();
    let u = (run.abs() / (TIDE_MAX * 0.3)).min(1.6) * f64::from(u8::from(sim.water.runs));
    if u > 0.05 {
        let dir = run.signum();
        let len = (4.0 + 16.0 * u) * k;
        for (side, j) in [(-1.0, 0.0), (1.0, 0.5)] {
            let a = [s[0] + dir * 0.8 * k, line + side * 0.4 * k];
            let b = [a[0] + dir * len, a[1] + side * (1.2 + 1.2 * u) * k + j * k];
            h.line(a, b, 0.75, 0.55 + 0.25 * u.min(1.0));
            h.line(b, [b[0] - dir * 1.5 * k, b[1] - 0.9 * k], 0.6, 0.5);
        }
    }
}

/// The chalk's answer to a touch `age` seconds ago at `c` (px): rings going out.
pub fn touch(h: &mut Hand, v: &View, c: [f64; 2], age: f64) {
    if !(0.0..0.75).contains(&age) {
        return;
    }
    let f = age / 0.75;
    for (i, k) in [(0.0, 0.95), (0.45, 0.7)] {
        let g = f - i * 0.35;
        if g < 0.0 {
            continue;
        }
        let r = (16.0 + 34.0 * g) * v.ppp;
        h.ring(c, r, 0.8, k * (1.0 - 0.8 * g));
    }
    if age < 0.2 {
        h.dot(c, 1.6, 0.95);
    }
}

/// The boat's course to the finger: dots from its bow to where the finger holds.
pub fn course(h: &mut Hand, v: &View, from: [f64; 2], to: [f64; 2]) {
    let (a, b) = (v.px(from), v.px(to));
    let l = (b[0] - a[0]).hypot(b[1] - a[1]);
    let n = (l / (9.0 * v.ppp)).floor().min(60.0) as usize;
    for i in 1..n {
        let f = i as f64 / n as f64;
        h.dot(
            [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f],
            0.75,
            0.75,
        );
    }
}
