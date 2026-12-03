//! The shot: the plain south of Copiapó from a man's height, the coast range's hills along the horizon,
//! the sky white as orthochromatic film printed it; laid on the stand piece by piece, farthest first, as
//! a cut-out animator lays a scene: the card of the sky and hills and plain once (`Stand::still`), then the
//! wet ground, the flowers row by row toward the eye, the bees, the clouds and their rain.

use crate::bloom::{self, Desert, Kind, Stage, NX, NZ, SLOTS};
use crate::cut::{ellipse, hash, Ink, Look, Stand};
use crate::figures::{self, Head};

/// Where things fall on the screen (px).
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// The horizon's height and the lens's focal length (px).
    pub hor: f32,
    pub f: f32,
}

/// A flower's open radius (m): the pata de guanaco's cup is some 4 to 5 cm, drawn a little large so the
/// near ones can be seen to open.
/// The nearest row the haze reaches.
const HAZE: usize = 15;

fn bloom_r(kind: Kind) -> f32 {
    match kind {
        Kind::Ananuca => 0.055,
        Kind::Purple | Kind::Yellow => 0.06,
        Kind::Suspiro => 0.04,
    }
}

impl Layout {
    pub fn of(w: f32, h: f32, ppp: f32) -> Layout {
        let w = w.max(1.0);
        let h = h.max(1.0);
        let hor = h * if w > h { 0.36 } else { 0.27 };
        let f = (h - hor) * bloom::Z_NEAR / bloom::EYE;
        Layout {
            w,
            h,
            ppp: ppp.max(0.1),
            hor,
            f,
        }
    }

    /// The ground at (u across, row) on the screen.
    pub fn ground(&self, u: f32, row: f32) -> [f32; 2] {
        let z = bloom::z_of(row);
        [u * self.w, self.hor + self.f * bloom::EYE / z]
    }

    /// A point `up` metres above the ground at (u, row).
    pub fn above(&self, u: f32, row: f32, up: f32) -> [f32; 2] {
        let z = bloom::z_of(row);
        [u * self.w, self.hor + self.f * (bloom::EYE - up) / z]
    }

    /// Metres at a row, in px.
    pub fn px(&self, m: f32, row: f32) -> f32 {
        m * self.f / bloom::z_of(row)
    }

    /// The ground under a screen point (u, row), or the far edge's row when it is the sky.
    pub fn unground(&self, q: [f32; 2]) -> (f32, f32) {
        let u = (q[0] / self.w).clamp(0.0, 1.0);
        let dy = q[1] - self.hor;
        let row = if dy <= 1.0 {
            NZ as f32 - 1.0
        } else {
            bloom::row_of(self.f * bloom::EYE / dy)
        };
        (u, row.clamp(0.0, NZ as f32 - 1.0))
    }
}

pub struct Shot<'a> {
    pub desert: &'a Desert,
    pub guanaco: &'a crate::guanaco::Guanaco,
    pub at: Layout,
    /// The drawing's number (the pieces move on twos).
    pub drawing: i64,
}

impl Shot<'_> {
    pub fn lay(&self, st: &mut Stand, work: &mut Vec<[f32; 2]>) {
        let at = self.at;
        let key = (at.w as u64) << 32 | (at.h as u64) << 8 | (at.ppp * 8.0) as u64;
        st.still(key, |st| self.still(st));
        self.fair(st);
        self.wet(st);
        for j in (0..NZ).rev() {
            self.row(st, work, j);
            if j == HAZE {
                self.haze(st);
            }
            if j == crate::guanaco::ROW as usize {
                self.guanaco.lay(st, &self.at);
            }
            self.bees(st, j);
        }
        self.seeds(st);
        self.clouds(st);
    }

    /// The card of the sky, the sun, the hills and the plain: laid once.
    fn still(&self, st: &mut Stand) {
        let a = self.at;
        let sky = [
            [0.0, 0.0],
            [a.w, 0.0],
            [a.w, a.hor + 2.0],
            [0.0, a.hor + 2.0],
        ];
        st.flat(&sky, [0.0, 0.0], 0.0, Look::plain(0.95, 1.0), 1.0);
        let sc = [a.w * 0.78, a.hor * 0.3];
        let rim = ellipse(sc, [a.w * 0.07 + 1.2 * a.ppp; 2], 24, 0.0);
        st.piece(&rim, sc, 0.0, Look::plain(figures::INK, 2.0));
        let sun = ellipse(sc, [a.w * 0.07; 2], 24, 0.0);
        st.flat(&sun, sc, 0.0, Look::plain(0.99, 2.0), 1.0);
        // the coast range: three strips of card, the farthest palest
        for (k, (tone, top, seed)) in [(0.8, 0.2, 3.0), (0.7, 0.13, 4.0), (0.62, 0.07, 5.0)]
            .into_iter()
            .enumerate()
        {
            let mut ridge = Vec::with_capacity(48);
            let n = 40;
            for i in 0..=n {
                let x = a.w * i as f32 / n as f32;
                let s = i as f32 / n as f32 * 6.0 + k as f32 * 1.7;
                let y = a.hor
                    - a.hor * top * (0.45 + 0.35 * (s * 1.3).sin() + 0.2 * (s * 3.1 + seed).sin());
                ridge.push([x, y]);
            }
            ridge.push([a.w, a.hor + 3.0]);
            ridge.push([0.0, a.hor + 3.0]);
            st.piece(
                &ridge,
                [0.0, a.hor],
                0.0,
                Look::inked(tone, Ink::Lines, 0.35, seed),
            );
        }
        let plain = [
            [-4.0, a.hor],
            [a.w + 4.0, a.hor],
            [a.w + 4.0, a.h + 4.0],
            [-4.0, a.h + 4.0],
        ];
        st.flat(
            &plain,
            [0.0, a.hor],
            0.0,
            Look::inked(0.8, Ink::Sand, 0.55, 6.0),
            1.0,
        );
    }

    /// The haze over the far plain: thin sheets of pale tissue laid over the far rows and the hills' feet,
    /// overlapping most at the horizon, so the plain pales as it goes away.
    fn haze(&self, st: &mut Stand) {
        let a = self.at;
        let bottom = a.ground(0.0, HAZE as f32)[1];
        let top = a.hor - (bottom - a.hor) * 0.35;
        for k in 0..5 {
            let y = top + (bottom - top) * (k as f32 + 1.0) / 5.0;
            let sheet = [[-4.0, top], [a.w + 4.0, top], [a.w + 4.0, y], [-4.0, y]];
            st.fan(
                [a.w * 0.5, (top + y) * 0.5],
                &sheet,
                0.0,
                Look::plain(0.93, 90.0 + k as f32),
                0.16,
                false,
            );
        }
    }

    /// High fair-weather clouds, cut from pale card and outlined, drifting on the wind.
    fn fair(&self, st: &mut Stand) {
        let a = self.at;
        let d = self.desert;
        for (k, (u0, y, w)) in [
            (0.15f32, 0.2f32, 0.34f32),
            (0.6, 0.38, 0.26),
            (0.95, 0.12, 0.3),
        ]
        .into_iter()
        .enumerate()
        {
            let u = (u0 + d.t * 0.004 + d.drift * 0.03).rem_euclid(1.5) - 0.25;
            let c = [u * a.w, a.hor * y];
            let ww = a.w * w;
            figures::cloud(st, c, ww, 0.0, 80.0 + k as f32);
        }
    }

    /// The wet ground: darker card cut to the wet patch's shape, damp sand round it and wet sand in its
    /// heart, each one sheet (its cells' pieces share their card, so they join without a seam).
    fn wet(&self, st: &mut Stand) {
        let d = self.desert;
        let a = self.at;
        let origin = [0.0, a.hor];
        for (level, tone, seed) in [(0.4f32, 0.72f32, 8.0f32), (3.0, 0.62, 9.0)] {
            let look = Look::inked(tone, Ink::Sand, 0.4, seed);
            for j in (0..NZ).rev() {
                let top = a.ground(0.0, j as f32 + 1.0)[1];
                let bot = a.ground(0.0, j as f32)[1];
                let hh = (bot - top).max(0.5);
                for i in 0..NX {
                    let w = d.wet[bloom::cell(i, j)];
                    if w < level {
                        continue;
                    }
                    // a cell just wet enough is cut smaller: the patch's edge scallops in and out
                    let k = ((w - level) / level).clamp(0.0, 1.0) * 0.45 + 0.55;
                    let f = (j * NX + i) as f32;
                    // a tall near cell is cut as a stack of rounder pieces, so the patch's edge
                    // scallops finely instead of hanging in long lobes
                    let rx = a.w / NX as f32 * 0.85 * k;
                    let n = (hh / (rx * 1.5)).ceil().clamp(1.0, 4.0) as usize;
                    let sub = hh / n as f32;
                    for m in 0..n {
                        let g = f * 5.0 + m as f32;
                        // thrown about its cell and sized at random, so the edge blots unevenly
                        // and never follows the grid
                        let c = [
                            (i as f32 + 0.5 + (hash(g, 1.0) - 0.5) * 0.9) * a.w / NX as f32,
                            top + sub * (m as f32 + 0.5) + (hash(g, 3.0) - 0.5) * sub * 0.8,
                        ];
                        let s = 0.7 + 0.65 * hash(g, 4.0);
                        let r = [rx * s, sub * 0.85 * k.max(0.8) * (1.6 - s * 0.5)];
                        let e = ellipse(c, r, 9, hash(g, 2.0) * 3.0);
                        st.fan_sheet(c, &e, origin, look);
                    }
                }
            }
        }
    }

    /// A row of the plain's flowers, from its far side to its near.
    fn row(&self, st: &mut Stand, work: &mut Vec<[f32; 2]>, j: usize) {
        let d = self.desert;
        let a = self.at;
        let sway = d.wind * 0.06;
        // the far rows cut smaller and fewer, for the depth of the plain
        let far = j as f32 / NZ as f32;
        let keep = SLOTS - ((far * 3.4) as usize).min(SLOTS - 1);
        let small = 1.0 - 0.5 * far;
        for i in 0..NX {
            for k in 0..keep {
                let s = (bloom::cell(i, j)) * SLOTS + k;
                let Some((stage, t)) = d.shown(s) else {
                    continue;
                };
                let slot = &d.slots[s];
                let u = (i as f32 + slot.at[0]) / NX as f32;
                let row = j as f32 + slot.at[1];
                // each plant its own size
                let r = a.px(bloom_r(slot.kind), row) * small * (0.7 + 0.55 * slot.own);
                let grown = match stage {
                    Stage::Growing => t.min(1.0),
                    _ => 1.0,
                };
                let height = bloom::stalk(slot.kind) * (0.3 + 0.7 * grown);
                let foot = a.ground(u, row);
                // the wind leans the stalk; each plant on its own beat
                let lean = sway * (1.0 + 0.4 * (d.t * 2.3 + slot.own * 9.0).sin());
                let top = a.above(
                    u + lean * height * a.f / a.w / bloom::z_of(row),
                    row,
                    height,
                );
                if r < 1.6 * a.ppp {
                    if !slot.cropped {
                        self.speck(st, slot.kind, stage, t, top, r, s as f32);
                    }
                    continue;
                }
                if slot.cropped {
                    figures::stub(st, foot, top, r, s as f32);
                    continue;
                }
                // a few open late, or face away: half-open heads among the open
                let head = match head_of(stage, t) {
                    Head::Open if slot.own < 0.18 => Head::Half,
                    h => h,
                };
                if stage == Stage::Seeding {
                    figures::petals(st, slot.kind, foot, r, t, s as f32);
                }
                figures::flower(st, work, slot.kind, head, foot, top, r, s as f32 * 0.618);
            }
        }
    }

    /// A far flower: a fleck of card, no stalk.
    #[allow(clippy::too_many_arguments)] // a fleck's place, size, kind, stage and card
    fn speck(
        &self,
        st: &mut Stand,
        kind: Kind,
        stage: Stage,
        t: f32,
        c: [f32; 2],
        r: f32,
        seed: f32,
    ) {
        let (tone, size) = match stage {
            Stage::Growing => (figures::GREEN, 0.5 * t.min(1.0)),
            Stage::Open => (figures::petal_tone(kind), 1.0),
            Stage::Seeding => (0.4, 0.7 * (1.0 - t).max(0.0)),
            Stage::Waiting => return,
        };
        let r = (r * size * 2.0).max(0.7 * self.at.ppp);
        let e = ellipse(c, [r, r * 0.6], 5, seed);
        st.fan(c, &e, 0.0, Look::plain(tone, seed), 1.0, false);
        if stage == Stage::Open {
            if let Some(col) = figures::dye(kind, figures::Head::Open) {
                // the dye thins toward the horizon, as colour does through the haze
                let a = self.at;
                let near = (((c[1] - a.hor) / (a.h - a.hor)) * 5.0).clamp(0.0, 1.0);
                let k = 0.3 + 0.7 * near;
                crate::stencil::cut(&mut st.dye, c, &e, col.map(|v| 1.0 + (v - 1.0) * k));
            }
        }
    }

    /// The bees over row `j`.
    fn bees(&self, st: &mut Stand, j: usize) {
        let a = self.at;
        for (k, b) in self.desert.bees.iter().enumerate() {
            if b.row.floor() as usize != j.min(NZ - 1) && !(j == 0 && b.row < 0.0) {
                continue;
            }
            let c = a.above(b.u, b.row.max(0.0), b.h);
            // drawn larger than life, but kept smaller than the near heads they work
            let r = (a.px(0.012, b.row.max(0.0)) * 4.0).clamp(2.2 * a.ppp, 4.5 * a.ppp);
            // the wings flutter every exposure, faster than the pieces move
            let flap = (self.drawing + k as i64) % 2 == 0;
            figures::bee(st, c, r, flap, 0.0, 40.0 + k as f32);
        }
    }

    /// Seeds on the wind: specks of dark card.
    fn seeds(&self, st: &mut Stand) {
        let a = self.at;
        for (k, s) in self.desert.seeds.iter().enumerate() {
            let c = a.above(s.u, s.row, s.h);
            let r = (a.px(0.006, s.row) * 2.0).max(0.8 * a.ppp);
            let e = ellipse(c, [r, r * 0.7], 5, k as f32);
            st.fan(c, &e, 0.0, Look::plain(0.18, k as f32), 1.0, false);
        }
    }

    /// Each cloud with its rain: threads hung from its underside to the ground.
    fn clouds(&self, st: &mut Stand) {
        let a = self.at;
        for (k, c) in self.desert.clouds.iter().enumerate() {
            let far = c.row / NZ as f32;
            let ground = a.ground(c.u, c.row);
            let w = a.w * (0.5 - 0.25 * far);
            let y = a.hor * (0.42 + 0.35 * far);
            let base = figures::cloud(st, [ground[0], y], w, c.dark, 60.0 + k as f32);
            if c.rain < 0.05 {
                continue;
            }
            // the rain: short strips of thread, new each drawing
            let n = (90.0 * c.rain) as usize + 10;
            let d = (self.drawing / 2) as f32;
            let span = (ground[1] - base).max(1.0);
            let slant = self.desert.wind * 0.08;
            for m in 0..n {
                let f = m as f32 + k as f32 * 31.0;
                let y = base + hash(f, d) * span;
                let x = ground[0] + (hash(f, d + 0.5) - 0.5) * w * 0.7 + slant * (y - base);
                let len = span * (0.06 + 0.06 * hash(f, d + 1.5));
                let t = crate::cut::bar([x, y], [x + slant * len, y + len], 1.4 * a.ppp);
                st.fan(
                    [x, y + len * 0.5],
                    &t,
                    0.0,
                    Look::plain(figures::INK + 0.06, f),
                    1.0,
                    false,
                );
            }
        }
    }
}

/// The cut head on the stand for a stage and how far through it a flower is.
pub fn head_of(stage: Stage, t: f32) -> Head {
    match stage {
        Stage::Growing if t < 0.75 => Head::Bud,
        Stage::Growing => Head::Half,
        Stage::Open if t < 0.06 => Head::Half,
        Stage::Open if t < 0.85 => Head::Open,
        Stage::Open => Head::Over,
        Stage::Seeding if t < 0.4 => Head::Over,
        _ => Head::Dry,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guanaco::Guanaco;

    /// What laying one drawing costs on the CPU at a phone's full size, the plain in full bloom (the
    /// pieces are laid twelve times a second): `cargo test --release -p atacama --lib -- --ignored
    /// --nocapture lay_cost`.
    #[test]
    #[ignore]
    fn lay_cost() {
        let mut d = Desert::new(3);
        d.soak_by(|_, _| 12.0);
        for _ in 0..360 {
            d.step(1.0 / 30.0);
        }
        let g = Guanaco::default();
        let at = Layout::of(1179.0, 2556.0, 3.0);
        let mut st = Stand::new(3.0);
        let mut work = Vec::new();
        let n = 40;
        let t = std::time::Instant::now();
        for k in 0..n {
            Shot {
                desert: &d,
                guanaco: &g,
                at,
                drawing: k,
            }
            .lay(&mut st, &mut work);
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        println!(
            "lay: {ms:.2} ms a drawing, {} corners, {} open",
            st.verts.len(),
            d.open_count()
        );
    }
}
