//! The horns, seen: each tower's horn is a trumpet of black paper on its gallery. Each blast throws one
//! thick curved strip of paper out of its mouth, so a tower's pattern is seen there (Ar-Men's three, La
//! Vieille's two and one); a sounding lays one ring on the sea, spreading from the tower's foot, a few
//! short thick pieces torn from the same paper, never longer than a boat: Ar-Men's five, La Vieille's
//! three, each piece a little longer.
//! The paper is the colour of whoever keeps that light (rust for La Vieille's keeper, blue for Ar-Men's,
//! the pale paper of a light that keeps itself), muted as gouache is. A ring tears thinner as it goes
//! and is gone in about two seconds.

use crate::cut::{hash, Look, Stand};
use crate::keepers::coat;
use crate::scene::Shot;
use crate::sea::{AR_MEN, AT, LIGHTS};

/// How a tower's ring is cut: pieces round it, and how much of each slot a piece fills when new.
const PIECES: [usize; LIGHTS] = [5, 3];
const FILL: [f32; LIGHTS] = [0.5, 0.78];
/// The longest a piece is along its ring, and how thick it is at the least (plane units; points).
const LONGEST: [f32; LIGHTS] = [0.07, 0.1];
const THINNEST: f32 = 4.0;
/// How long a ring is seen on the sea (seconds; it is still heard as far as it carries).
const SEEN: f32 = 2.2;
/// Corners along a piece's arc.
const ARC: usize = 7;
/// How long a blast is seen leaving the horn's mouth (seconds).
const MOUTH: f32 = 0.9;

impl Shot<'_> {
    /// Which way light `i`'s horn faces (towards the middle of the sea).
    pub fn horn_side(i: usize) -> f32 {
        if i == AR_MEN {
            1.0
        } else {
            -1.0
        }
    }

    /// The colour of light `i`'s horn strips now.
    pub fn strips(&self, i: usize) -> [f32; 3] {
        let c = coat(self.w.lights[i].kept, i);
        // muted towards the night's grey, as a gouache is, and paler by day
        let c = crate::cut::mix(c, [0.42, 0.42, 0.45], 0.28);
        crate::cut::mix(c, [1.0, 1.0, 1.0], 0.06 + 0.2 * self.p.day)
    }

    /// The horn on light `i`'s gallery, its mouth at `m` (px), facing `side`; `u` the tower's eye-height.
    pub fn horn(&self, st: &mut Stand, i: usize, m: [f32; 2], u: f32) {
        let side = Self::horn_side(i);
        let p = &self.p;
        let dark = p.lit(p.at([0.06, 0.06, 0.07], [0.16, 0.16, 0.18]));
        let (len, bell, neck) = (u * 0.07, u * 0.03, u * 0.008);
        let back = m[0] - side * len;
        let pts = [
            [back, m[1] - neck],
            [m[0], m[1] - bell],
            [m[0], m[1] + bell],
            [back, m[1] + neck],
        ];
        st.piece(&pts, m, Look::paper(dark, 270.0 + i as f32));
        // each blast leaving it: one thick curved strip thrown out of the mouth, growing as it goes
        let rgb = self.strips(i);
        for r in self
            .w
            .rings
            .iter()
            .filter(|r| r.light == i && r.age < MOUTH)
        {
            let g = (r.age / MOUTH).clamp(0.0, 1.0);
            let reach = u * (0.05 + 0.3 * g);
            let half = bell * (1.4 + 3.0 * g);
            let c = [m[0] + side * reach, m[1]];
            let thick = (u * 0.024 * (1.0 - g * 0.55)).max(self.at.pt(2.0));
            // torn, not cut: the strip's width wavers along it
            let seed = r.born;
            let curve = |off: f32| {
                (0..=ARC).map(move |j| {
                    let a = (j as f32 / ARC as f32 - 0.5) * 1.5;
                    let bow = half * 0.7 * (a.cos() - 1.0);
                    let tear = 1.0 + 0.35 * (hash(seed, j as f32) - 0.5);
                    let taper = 1.0 - 0.6 * (2.0 * j as f32 / ARC as f32 - 1.0).abs().powi(2);
                    [
                        c[0] + side * (bow + off * tear * taper),
                        c[1] + half * a.sin(),
                    ]
                })
            };
            let mut pts: Vec<[f32; 2]> = curve(0.0).collect();
            let outer: Vec<[f32; 2]> = curve(thick).collect();
            pts.extend(outer.into_iter().rev());
            st.flat(&pts, c, Look::paper(rgb, 280.0 + r.born));
        }
    }

    /// The rings on the sea: strips of paper round each tower's foot, thinning and breaking as they spread.
    pub fn rings(&self, st: &mut Stand) {
        let at = &self.at;
        let reach = self.w.reach();
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(2 * ARC + 2);
        for r in self.w.rings.iter().filter(|r| r.lead) {
            let rad = r.radius();
            let far = reach * (0.35 + 0.65 * r.power);
            let left = (1.0 - rad / far.max(0.01))
                .min(1.0 - r.age / SEEN)
                .clamp(0.0, 1.0);
            if left <= 0.0 || rad < 0.02 {
                continue;
            }
            let i = r.light.min(LIGHTS - 1);
            let [x, d] = AT[i];
            let rgb = self.strips(i);
            let width = (0.016 + 0.012 * r.power) * left.powf(0.5);
            let n = PIECES[i];
            let fill = FILL[i] * (0.35 + 0.65 * left);
            let seed = hash(r.born, i as f32) * 50.0;
            for k in 0..n {
                let kf = k as f32;
                // each piece a little off its slot, and the pieces drop away as the ring goes
                if hash(seed + kf, 3.0) > 0.25 + 0.75 * left.powf(0.5) {
                    continue;
                }
                let slot = std::f32::consts::TAU / n as f32;
                let a0 = slot * (kf + (hash(seed + kf, 1.0) - 0.5) * 0.3);
                let span = (slot * fill * (0.8 + 0.4 * hash(seed + kf, 2.0)))
                    .min(LONGEST[i] * (0.8 + 0.4 * hash(seed + kf, 4.0)) / rad);
                // as thick on the stand near as far: a strip cut to one width, lying in perspective
                let mid = d + rad * (a0 + span * 0.5).sin() / 1.6;
                // and never cut thinner than a few points, however far it lies
                // (half a width a side; where a strip runs across, its width lies along the depth,
                // squeezed by 1.6 and by the perspective's 5 s² eye-heights a unit)
                let s = at.s(mid);
                let least = at.pt(THINNEST) * 0.5 * 1.6 / ((at.base - at.hy) * 5.0 * s * s);
                let width = (width * at.s(d) / at.s(mid)).max(least);
                pts.clear();
                for j in 0..=ARC {
                    let a = a0 + span * j as f32 / ARC as f32;
                    pts.push(at.px(
                        x + (rad - width) * a.cos(),
                        d + (rad - width) * a.sin() / 1.6,
                        0.0,
                    ));
                }
                for j in (0..=ARC).rev() {
                    let a = a0 + span * j as f32 / ARC as f32;
                    pts.push(at.px(
                        x + (rad + width) * a.cos(),
                        d + (rad + width) * a.sin() / 1.6,
                        0.0,
                    ));
                }
                let o = pts[0];
                st.flat(&pts, o, Look::paper(rgb, 400.0 + kf + seed));
            }
        }
    }
}
