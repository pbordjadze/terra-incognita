//! The fog: each bank is a scatter of thin paper wisps torn by hand and laid low over the sea, as the
//! dawn's are: not a sheet nor a ridge but seven short strips of their own lengths, each about as tall as
//! a boat, flat along the top with a torn ragged edge, standing one before another through the bank's
//! depth with gaps between them, some lying on the water and some lifted off it with their under edge
//! torn too, one or two torn right through. Each drifts on its own as the bank goes by on the wind. A torn
//! edge shows the paper's white core as a ragged fringe, so each wisp is laid over a hair larger piece of
//! the core's colour. The paper is opaque, as paper is: what stands behind a wisp is hidden below its top,
//! and what stands above it (a tower's lantern) is seen. A thicker bank has its wisps a little taller,
//! never a wall; at dawn it thins and sinks into the sea.

use crate::cut::{hash, mix, Look, Stand};
use crate::scene::Shot;
use crate::sea::{Bank, AT, LIGHTS};

/// Corners along a wisp's torn top.
const TORN: usize = 20;
/// Wisps a bank.
pub const WISPS: usize = 7;
/// Where a bank's back and front wisps stand, in from its far edge (radii nearer than its middle).
const BACK: f32 = 0.1;
const FRONT: f32 = 0.85;

/// Where wisp `k` of bank `b` stands (its distance on the plane).
pub fn wisp_depth(b: &Bank, k: usize) -> f32 {
    let f = k as f32 / (WISPS - 1) as f32;
    b.d - b.rd * (BACK + (FRONT - BACK) * f)
}

/// One wisp's cut, from its bank's seed: its middle (across the bank, -1..1), its half length (of the
/// bank's), its height (of the bank's), how far it is lifted off the sea (of its height), and where it is
/// torn half through (or below 0, not).
struct Wisp {
    mid: f32,
    half: f32,
    tall: f32,
    lift: f32,
    tear: f32,
}

impl Wisp {
    fn of(seed: f32, k: usize, t: f32) -> Wisp {
        let kf = k as f32;
        let h = |n: f32| hash(seed + 11.0 * kf, n);
        // each drifts a little on its own, slowly (the bank's place is the keeper's, and so is its clock)
        let drift = 0.16 * (t * (0.04 + 0.05 * h(8.0)) + seed + 1.7 * kf).sin();
        // spread across the bank in their own lanes, so two never lie end to end as one band
        let lane = (kf + 0.5) / WISPS as f32 * 2.0 - 1.0;
        Wisp {
            mid: (lane * 0.8 + (h(1.0) - 0.5) * 0.35).clamp(-1.0, 1.0) + drift,
            half: 0.15 + 0.17 * h(2.0),
            tall: (0.18 + 0.2 * h(3.0)) * (1.0 - 0.2 * kf / WISPS as f32),
            lift: if h(4.0) > 0.35 {
                0.5 + 1.6 * h(5.0)
            } else {
                0.0
            },
            tear: if h(6.0) > 0.6 {
                0.25 + 0.5 * h(7.0)
            } else {
                -1.0
            },
        }
    }
}

impl Shot<'_> {
    /// Bank `i`'s wisp `k` (0 the furthest).
    pub fn bank(&self, st: &mut Stand, i: usize, k: usize) {
        let Some(b) = self.w.banks.get(i) else {
            return;
        };
        let tall = 0.1 * b.thick.clamp(0.0, 1.6).sqrt();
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
                pale * (1.0 - p.day) * 0.3,
            );
            mix(c, [0.6, 0.52, 0.4], warm.min(0.4))
        };
        let back = sheet([0.17, 0.2, 0.29], [0.93, 0.9, 0.9]);
        let front = sheet([0.13, 0.16, 0.24], [0.86, 0.84, 0.86]);
        let f = k as f32 / (WISPS - 1) as f32;
        let rgb = mix(back, front, f);
        let core = mix(back, [0.7, 0.72, 0.8], 0.3 + 0.3 * p.day);
        let w = Wisp::of(b.seed, k, self.w.t);
        self.wisp(st, b, &w, wisp_depth(b, k), tall, [rgb, core], k as f32);
    }

    /// One torn wisp at distance `d`, `tall` eye-heights the bank's height.
    #[allow(clippy::too_many_arguments)] // a wisp's cut, place, height and two papers, laid as one
    fn wisp(
        &self,
        st: &mut Stand,
        b: &Bank,
        w: &Wisp,
        d: f32,
        tall: f32,
        [rgb, core]: [[f32; 3]; 2],
        k: f32,
    ) {
        let at = &self.at;
        let seed = b.seed + 17.0 * k;
        let rag = at.pt(1.1);
        let high = tall * w.tall;
        let lift = high * w.lift;
        let (x0, len) = (b.x + b.rx * w.mid, b.rx * w.half);
        let roll0 = seed + hash(seed, 9.0) * 6.0;
        let mut pts: Vec<[f32; 2]> = Vec::with_capacity(2 * TORN + 2);
        let mut lows: Vec<[f32; 2]> = Vec::with_capacity(TORN + 1);
        for j in 0..=TORN {
            let f = j as f32 / TORN as f32;
            let x = x0 + len * (2.0 * f - 1.0);
            // a long low strip tapering to torn ends, its top rolling in a few low lumps
            let end = (f.min(1.0 - f) / 0.32).clamp(0.0, 1.0);
            let hump = (end * end * (3.0 - 2.0 * end)).powf(0.6);
            let roll = f * std::f32::consts::TAU * (1.5 + hash(seed, 1.0)) + roll0;
            let lump = 0.88 + 0.07 * roll.sin() + 0.05 * (roll * 2.7).sin();
            let notch = if w.tear > 0.0 {
                1.0 - (-((f - w.tear) / 0.04).powi(2)).exp()
            } else {
                1.0
            };
            let up = lift + high * hump * lump * notch;
            let mut c = at.px(x, d, up);
            c[1] += (hash(seed, j as f32) - 0.5) * 2.0 * rag;
            pts.push(c);
            // the under edge: on the water, or torn too where the wisp is lifted off it
            let down = if lift > 0.0 {
                (lift - high * 0.45 * hump * notch).max(0.0)
            } else {
                -0.01
            };
            let mut q = at.px(x, d, down.min(up));
            if lift > 0.0 {
                q[1] += (hash(seed + 5.0, j as f32) - 0.5) * 2.0 * rag;
            }
            lows.push(q);
        }
        pts.extend(lows.into_iter().rev());
        let o = at.px(x0, d, lift);
        // the white core of the torn edge, showing a little above the wisp's top
        let core_lift = at.pt(1.2);
        let fringe: Vec<[f32; 2]> = pts
            .iter()
            .enumerate()
            .map(|(j, q)| {
                if j <= TORN {
                    [q[0], q[1] - core_lift * (0.5 + hash(seed + 3.0, j as f32))]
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
    fn a_bank_lays_its_wisps() {
        let w = World::new(5);
        assert!(!w.banks.is_empty());
        let shot = Shot::new(&w, Layout::of(1179.0, 2556.0, 3.0), 0, View::default());
        let mut st = Stand::new(3.0);
        let n0 = st.verts.len();
        for k in 0..crate::fog::WISPS {
            shot.bank(&mut st, 0, k);
        }
        assert!(
            st.verts.len() > n0 + 40,
            "{} {:?}",
            st.verts.len(),
            w.banks[0]
        );
    }
}
