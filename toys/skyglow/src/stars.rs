//! The stars, from the Yale Bright Star Catalogue: each where the sidereal time puts it, seen or not as the
//! eye's threshold against the sky behind it says (optics.rs), and drawn as a planetarium's projector does,
//! a pinhole each, its size by the star's brightness. A star the eye regains rings (sound.rs).

use crate::camera::Camera;
use crate::glow::Glow;
use crate::optics::{airmass, alt_az, limiting_magnitude, mu, natural, EXTINCTION};
use toy_kit::paint::Painter;

pub struct Sky {
    /// RA, Dec (degrees), V, B-V
    cat: Vec<[f32; 4]>,
    /// each star's altitude and azimuth now, how much the eye sees it (0..1, eased), and how far it stands
    /// above the threshold (magnitudes)
    pub pos: Vec<[f32; 2]>,
    pub seen: Vec<f32>,
    margin: Vec<f32>,
    lst0: f64,
    lat: f32,
    /// which share of the catalogue this frame works out (a star moves 15 arcseconds a second, and the eye's
    /// ease is a third of a second, so a quarter each frame is plenty)
    turn: usize,
}

const SHARES: usize = 4;

/// A star's colour from its B-V index (blue-white to orange), soft.
fn colour(bv: f32) -> [f32; 3] {
    let t = ((bv + 0.3) / 2.0).clamp(0.0, 1.0);
    [
        0.78 + 0.22 * t.min(0.5) * 2.0,
        0.84 + 0.06 * (1.0 - (t - 0.35).abs() * 2.0),
        1.0 - 0.45 * t,
    ]
}

/// What the stars did this frame: those regained (catalogue index), for the sound.
pub type Regained = Vec<usize>;

impl Sky {
    pub fn new(cat: Vec<[f32; 4]>, lst0: f64, lat: f32) -> Sky {
        let n = cat.len();
        Sky {
            cat,
            pos: vec![[-90.0, 0.0]; n],
            seen: vec![0.0; n],
            margin: vec![-9.0; n],
            lst0,
            lat,
            turn: 0,
        }
    }

    /// The sidereal time `t` seconds after the opening (hours).
    pub fn lst(&self, t: f64) -> f64 {
        self.lst0 + t * 1.002_737_9 / 3600.0
    }

    /// Moves the stars on and works out which the eye sees, against the sky and the eye's adaptation
    /// (`adapt`, cd/m²); the glow's `gain` is the haze's breathing. Returns the stars regained, if `ears`.
    pub fn step(&mut self, t: f64, dt: f32, glow: &Glow, adapt: f32, gain: f32) -> Regained {
        let lst = self.lst(t);
        let mut back = Vec::new();
        let k = 1.0 - (-dt * SHARES as f32 / 0.35).exp();
        self.turn = (self.turn + 1) % SHARES;
        for (i, s) in self.cat.iter().enumerate().skip(self.turn).step_by(SHARES) {
            let (alt, az) = alt_az(s[0], s[1], lst, self.lat);
            self.pos[i] = [alt, az];
            if alt < -1.0 {
                self.seen[i] = 0.0;
                continue;
            }
            let x = airmass(alt);
            let b = natural(alt) + glow.at(alt, az) * gain;
            let m = limiting_magnitude(mu(b.max(adapt))) - (s[2] + EXTINCTION * x);
            self.margin[i] = m;
            let want = (m / 0.45 + 0.5).clamp(0.0, 1.0);
            let was = self.seen[i];
            self.seen[i] += (want - was) * k;
            if was < 0.5 && self.seen[i] >= 0.5 {
                back.push(i);
            }
        }
        back
    }

    /// Every star at once to what the eye sees now (the toy opens with an eye already adapted).
    pub fn settle(&mut self) {
        for (s, m) in self.seen.iter_mut().zip(&self.margin) {
            *s = (m / 0.45 + 0.5).clamp(0.0, 1.0);
        }
    }

    /// A star's V magnitude and where it is (alt, az).
    pub fn star(&self, i: usize) -> (f32, [f32; 2]) {
        (self.cat[i][2], self.pos[i])
    }

    /// Paints every star the eye sees in view: a pinhole each (premultiplied light), twinkling near the
    /// horizon unless `still`.
    pub fn paint(&self, p: &mut Painter, cam: &Camera, ppp: f32, t: f32, still: bool) {
        let half = cam.half_across() + 1.0;
        let top = cam.top() + 1.0;
        for (i, s) in self.cat.iter().enumerate() {
            let v = self.seen[i];
            let [alt, az] = self.pos[i];
            if v <= 0.01 || alt < -0.5 || alt > top {
                continue;
            }
            if crate::camera::wrap(az - cam.az0).abs() > half {
                continue;
            }
            let pt = cam.to_pt(alt, az);
            let m = self.margin[i].max(0.0);
            // a pinhole a size for its brightness: 0.5 px at the threshold, a few px for the brightest
            let r = ppp * (0.32 + 0.2 * m.min(6.0));
            let twinkle = if still {
                1.0
            } else {
                let sc = (1.0 - alt / 60.0).clamp(0.0, 1.0) * 0.35;
                1.0 + sc * ((t * (11.0 + (i % 7) as f32) + i as f32).sin())
            };
            let a = v * (0.42 + 0.58 * (1.0 - (-0.55 * m).exp())) * twinkle;
            let c = colour(s[3]);
            let px = [pt[0] * ppp, pt[1] * ppp];
            p.glow(px, px, r, 0.8 * ppp, [c[0], c[1], c[2], a.min(1.0)]);
            if m > 3.5 {
                // the brightest scatter a little in the eye
                p.glow(px, px, r * 2.2, 2.5 * ppp, [c[0], c[1], c[2], 0.08 * v]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bright_glow_hides_faint_stars_and_darkness_brings_them_back() {
        // two stars at the zenith from latitude 35: a bright one and a faint one
        let cat = vec![[0.0, 35.0, 1.0, 0.6], [0.0, 35.0, 5.8, 0.6]];
        let mut s = Sky::new(cat, 0.0, 35.0);
        let g = Glow::new(0.0);
        // dark, dark-adapted
        for _ in 0..60 {
            s.step(0.0, 0.05, &g, 2e-4, 1.0);
        }
        assert!(s.seen[0] > 0.9 && s.seen[1] > 0.6, "{:?}", s.seen);
        // the eye dazzled: a light-adapted eye loses the faint one, keeps the bright
        for _ in 0..60 {
            s.step(0.0, 0.05, &g, 0.05, 1.0);
        }
        assert!(s.seen[0] > 0.9 && s.seen[1] < 0.1, "{:?}", s.seen);
        let back = (0..60)
            .flat_map(|_| s.step(0.0, 0.05, &g, 2e-4, 1.0))
            .collect::<Vec<_>>();
        assert_eq!(back, vec![1]);
    }
}
