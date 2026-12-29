//! The fog: each bank is two sheets of thin paper torn by hand and laid on the sea, a taller paler one
//! behind and a lower one in front. A torn edge shows the paper's white core as a ragged fringe, so each
//! sheet is laid over a hair larger piece of the core's colour. The sheets are opaque, as paper is: what
//! stands behind a bank is hidden below its top, and what stands above it (a tower's lantern) is seen.
//! A bank stands as tall as it is thick; at dawn it thins and sinks into the sea.

use crate::cut::{hash, mix, Look, Stand};
use crate::scene::Shot;
use crate::sea::{AT, LIGHTS};

/// Corners along a sheet's torn top.
const TORN: usize = 22;
/// Where a bank's back and front sheets stand, in from its far edge (radii nearer than its middle).
pub const BACK: f32 = 0.1;
pub const FRONT: f32 = 0.85;

impl Shot<'_> {
    /// Bank `i`'s back sheet, or its front one.
    pub fn bank(&self, st: &mut Stand, i: usize, front: bool) {
        let Some(b) = self.w.banks.get(i) else {
            return;
        };
        let tall = 0.3 * b.thick.min(1.6);
        if tall < 0.02 {
            return;
        }
        let p = &self.p;
        // the fog takes the colour of the lights near it
        let mut warm = 0.0f32;
        for l in 0..LIGHTS {
            let a = AT[l];
            let near = (-((b.x - a[0]).powi(2) + ((b.d - a[1]) * 1.6).powi(2)) / 0.15).exp();
            warm += self.w.bright(l) * near * 0.3;
        }
        let pale = (b.thick / 2.0).clamp(0.0, 0.5);
        let sheet = |night: [f32; 3], dawn: [f32; 3]| {
            let c = mix(
                p.at(night, dawn),
                [0.42, 0.44, 0.5],
                pale * (1.0 - p.day) * 0.6,
            );
            mix(c, [0.6, 0.52, 0.4], warm.min(0.4))
        };
        let back = sheet([0.17, 0.2, 0.29], [0.93, 0.9, 0.9]);
        let core = mix(back, [0.7, 0.72, 0.8], 0.3 + 0.3 * p.day);
        if front {
            let rgb = sheet([0.13, 0.16, 0.24], [0.86, 0.84, 0.86]);
            self.torn_sheet(st, b, b.d - b.rd * FRONT, tall * 0.62, rgb, core, 1.0);
        } else {
            self.torn_sheet(st, b, b.d - b.rd * BACK, tall, back, core, 0.0);
        }
    }

    /// One torn sheet: its foot along the sea at `d`, its top billowing `tall` eye-heights over it.
    #[allow(clippy::too_many_arguments)] // a sheet's place, height and two papers, laid as one
    fn torn_sheet(
        &self,
        st: &mut Stand,
        b: &crate::sea::Bank,
        d: f32,
        tall: f32,
        rgb: [f32; 3],
        core: [f32; 3],
        k: f32,
    ) {
        let at = &self.at;
        let mut top = [[0.0f32; 2]; TORN + 1];
        let seed = b.seed + 17.0 * k;
        let rag = at.pt(2.6);
        for (j, q) in top.iter_mut().enumerate() {
            let f = j as f32 / TORN as f32;
            let x = b.x + b.rx * (2.0 * f - 1.0);
            // billows: a few humps across, each sheet its own, its edge torn in little teeth
            let hump = (f * std::f32::consts::PI).sin().max(0.0).powf(0.35);
            let roll = f * std::f32::consts::TAU * (2.0 + 1.5 * hash(seed, 1.0)) + seed;
            let lump = 0.74 + 0.18 * roll.sin() + 0.08 * (roll * 2.3).sin();
            let up = tall * hump * lump;
            let mut c = at.px(x, d, up);
            c[1] += (hash(seed, j as f32) - 0.5) * 2.0 * rag;
            *q = c;
        }
        let foot_l = at.px(b.x - b.rx, d, -0.01);
        let foot_r = at.px(b.x + b.rx, d, -0.01);
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(TORN + 3);
        pts.extend_from_slice(&top);
        pts.push(foot_r);
        pts.push(foot_l);
        let o = at.px(b.x, d, 0.0);
        // the white core of the torn edge, showing a little above the sheet
        let lift = at.pt(1.8);
        let fringe: Vec<[f32; 2]> = pts
            .iter()
            .enumerate()
            .map(|(j, q)| {
                if j <= TORN {
                    [q[0], q[1] - lift * (0.5 + hash(seed + 3.0, j as f32))]
                } else {
                    *q
                }
            })
            .collect();
        st.flat(&fringe, o, Look::paper(core, seed + 0.5));
        st.piece(&pts, o, Look::paper(rgb, seed));
    }
}

#[cfg(test)]
mod tests {
    use crate::cut::Stand;
    use crate::scene::{Layout, Shot, View};
    use crate::sea::World;

    #[test]
    fn a_bank_lays_its_two_sheets() {
        let w = World::new(5);
        assert!(!w.banks.is_empty());
        let shot = Shot::new(&w, Layout::of(1179.0, 2556.0, 3.0), 0, View::default());
        let mut st = Stand::new(3.0);
        let n0 = st.verts.len();
        shot.bank(&mut st, 0, false);
        shot.bank(&mut st, 0, true);
        assert!(
            st.verts.len() > n0 + 40,
            "{} {:?}",
            st.verts.len(),
            w.banks[0]
        );
    }
}
