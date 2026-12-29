//! The curtain call: when a played round is over and the curtain is down, its tower takes its bow in
//! front of the curtain under the spotlight. A tower that stood through the centuries comes back on a
//! rope as it stood (its own lean, its own bends, its wedges in the player's colour), its storeys
//! counted below it in Roman numerals cut from gold paper as the bells ring them, and flowers thrown from
//! the stalls, one for each storey. A tower whose ground gave way bows as the heap it fell to, each stone
//! hopping in turn, nothing counted, one flower. Then the curtain opens on bare ground, and the tower
//! (or its heap) is a mark on the ledge.

use crate::build::{heap_fit, Cutting};
use crate::cut::{bar, ellipse, hash, Ink, Look, Stand};
use crate::stage::{Shot, COLOURS};
use crate::tower::chain;

const GOLD: [f32; 3] = [0.95, 0.74, 0.25];
const FLOWERS: [[f32; 3]; 4] = [
    [0.92, 0.2, 0.3],
    [0.98, 0.85, 0.3],
    [0.95, 0.55, 0.7],
    [0.98, 0.96, 0.9],
];

impl Shot<'_> {
    pub(crate) fn call(&self, st: &mut Stand) {
        let Some((m, u)) = self.game.call() else {
            return;
        };
        let at = self.at;
        let floor = at.h * 0.66;
        let spot = ellipse(
            [at.w * 0.5, floor - at.h * 0.18],
            [at.w * 0.42, at.h * 0.3],
            28,
            0.0,
        );
        st.flat(
            &spot,
            [0.0, 0.0],
            0.0,
            Look::plain([1.0, 0.88, 0.55], 300.0),
            0.14 * (u / 0.08).min(1.0),
        );
        let colour = COLOURS[m.colour as usize % 4];
        let mut cut = Cutting {
            foot: [at.w * 0.5, floor],
            s: 1.0,
            ppp: at.ppp,
            colour,
            tinted: false,
            seed: 310.0,
        };
        let n = m.storeys.len();
        if let Some(h) = &m.heap {
            // a tower whose ground gave way bows as the heap it fell to, each stone hopping as it is
            // knocked; nothing is counted, and one flower comes for the trying
            // the stones as big as a standing tower's at its bow, drawn together onto the stage's middle
            cut.s = (at.h * 0.4 / 56.0).min(at.w / 40.0);
            let (squeeze, mid) = heap_fit(h, cut.s, at.w * 0.72);
            cut.foot[0] = at.w * 0.5 - mid * cut.s;
            let lift = at.h * 0.02;
            cut.heap(st, m, h, squeeze, |k| {
                let at_u = 0.16 + 0.45 * k as f32 / n.max(1) as f32;
                let v = ((u - at_u) / 0.05).clamp(0.0, 1.0);
                (std::f32::consts::PI * v).sin() * lift
            });
            self.flowers(st, 1, u, floor);
            return;
        }
        let ch = chain(m.storeys.iter().copied(), m.lean, [0.0, 0.0]);
        let height: f32 = m.storeys.iter().map(|(k, _)| k.h()).sum::<f32>().max(30.0);
        let s = at.h * 0.4 / height;
        // centred on the curtain by its own middle (a leaning tower's top stands off its foot)
        let (lo, hi) = ch.storeys().iter().fold((0.0f32, 0.0f32), |(lo, hi), d| {
            let a = d.p.at(-1.0, 1.0)[0].min(d.p.at(-1.0, 0.0)[0]);
            let b = d.p.at(1.0, 1.0)[0].max(d.p.at(1.0, 0.0)[0]);
            (lo.min(a), hi.max(b))
        });
        // it comes down on its rope, and settles
        let drop = (1.0 - (u / 0.14).min(1.0)).powi(2) * at.h * 0.5;
        cut.foot = [at.w * 0.5 - 0.5 * (lo + hi) * s, floor - drop];
        cut.s = s;
        if let Some(top) = ch.storeys().last() {
            let hook = cut.px(top.p.at(0.0, 1.0));
            st.piece(
                &bar([hook[0], -10.0], hook, 0.9 * at.ppp),
                hook,
                0.0,
                Look::plain([0.42, 0.28, 0.14], 301.0),
            );
        }
        cut.tower(st, &ch, true);
        // the count, a numeral at a time as the bells ring it
        let shown = ((u - 0.16) / 0.45 * n as f32).ceil().clamp(0.0, n as f32) as usize;
        numeral(st, shown, [at.w * 0.5, floor + at.h * 0.075], at.h * 0.055);
        // each storey counted gets its gold tally strip beside it, so the numeral says what it counts
        for (k, d) in ch.storeys().iter().take(shown).enumerate() {
            let q = cut.px(d.p.at(-1.0, 0.5));
            let (a, b) = ([q[0] - 5.0 * at.ppp, q[1]], [q[0] - 22.0 * at.ppp, q[1]]);
            st.piece(
                &bar(a, b, 5.0 * at.ppp),
                a,
                0.0,
                Look::inked(GOLD, Ink::Dots, 3.0, 0.0, 345.0 + 0.1 * k as f32),
            );
        }
        self.flowers(st, n, u, floor);
    }

    /// Flowers thrown from the stalls onto the stage's front, one for each storey.
    fn flowers(&self, st: &mut Stand, n: usize, u: f32, floor: f32) {
        let at = self.at;
        for k in 0..n {
            let kf = k as f32;
            let start = 0.2 + 0.04 * kf;
            let v = ((u - start) / 0.16).clamp(0.0, 1.0);
            if v <= 0.0 {
                continue;
            }
            let from = [at.w * (0.15 + 0.7 * hash(kf, 11.0)), at.h + 20.0];
            let to = [
                at.w * (0.18 + 0.64 * hash(kf, 12.0)),
                floor + at.h * (0.13 + 0.08 * hash(kf, 13.0)),
            ];
            let c = [
                from[0] + (to[0] - from[0]) * v,
                from[1] + (to[1] - from[1]) * v - at.h * 0.25 * 4.0 * v * (1.0 - v),
            ];
            let spin = kf * 1.7 + (1.0 - v) * 6.0;
            let r = (7.0 + 3.0 * hash(kf, 14.0)) * at.ppp;
            let stem_end = [c[0] - spin.sin() * r * 2.4, c[1] + spin.cos() * r * 2.4];
            st.piece(
                &bar(c, stem_end, 1.6 * at.ppp),
                c,
                0.0,
                Look::plain([0.2, 0.5, 0.22], 320.0 + kf),
            );
            let petals: Vec<[f32; 2]> = (0..15)
                .map(|j| {
                    let a = spin + std::f32::consts::TAU * j as f32 / 15.0;
                    let rr = r * (0.55 + 0.45 * (2.5 * a - 2.5 * spin).cos().abs());
                    [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
                })
                .collect();
            let paint = FLOWERS[k % FLOWERS.len()];
            st.piece(
                &petals,
                c,
                spin,
                Look::inked(paint, Ink::Dots, 3.0, 0.0, 330.0 + kf),
            );
            st.piece(
                &ellipse(c, [r * 0.3, r * 0.3], 8, 0.0),
                c,
                0.0,
                Look::plain([0.95, 0.7, 0.15], 340.0 + kf),
            );
        }
    }
}

/// A number in Roman numerals, cut from gold paper strips, centred at `c`, `h` tall.
fn numeral(st: &mut Stand, n: usize, c: [f32; 2], h: f32) {
    if n == 0 {
        return;
    }
    let mut glyphs = [b' '; 8];
    let mut len = 0;
    let mut v = n.min(39);
    for (value, text) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while v >= value {
            for b in text.bytes() {
                if len < glyphs.len() {
                    glyphs[len] = b;
                    len += 1;
                }
            }
            v -= value;
        }
    }
    let wide = |g: u8| if g == b'I' { 0.42 } else { 0.85 };
    let total: f32 =
        glyphs[..len].iter().map(|&g| wide(g) * h).sum::<f32>() + 0.15 * h * (len - 1) as f32;
    let mut x = c[0] - total * 0.5;
    let (top, foot) = (c[1] - h * 0.5, c[1] + h * 0.5);
    let w = 0.16 * h;
    let look = |k: f32| Look::inked(GOLD, Ink::Dots, 3.0, 0.0, 350.0 + k);
    for (i, &g) in glyphs[..len].iter().enumerate() {
        let gw = wide(g) * h;
        let k = i as f32;
        let mid = x + gw * 0.5;
        match g {
            b'I' => st.piece(&bar([mid, top], [mid, foot], w), [mid, top], 0.0, look(k)),
            b'V' => {
                st.piece(&bar([x, top], [mid, foot], w), [x, top], 0.0, look(k));
                st.piece(
                    &bar([x + gw, top], [mid, foot], w),
                    [x, top],
                    0.0,
                    look(k + 0.5),
                );
            }
            _ => {
                st.piece(&bar([x, top], [x + gw, foot], w), [x, top], 0.0, look(k));
                st.piece(
                    &bar([x + gw, top], [x, foot], w),
                    [x, top],
                    0.0,
                    look(k + 0.5),
                );
            }
        }
        // the serifs, a strip across the head and the foot
        for y in [top, foot] {
            st.piece(
                &bar([x - 0.05 * h, y], [x + gw + 0.05 * h, y], 0.1 * h),
                [x, y],
                0.0,
                look(k + 0.25),
            );
        }
        x += gw + 0.15 * h;
    }
}
