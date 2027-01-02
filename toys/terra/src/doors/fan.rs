//! A crowd that never parts, fanned out: lights of one place, closer than `NEIGHBOURS` (a city's dozen games,
//! Tokyo's or Kyoto's, as Terra grows to about 160 toys), stay one gathering however near the Earth comes. A
//! gathering of more than `FAN_AT` of them, touched, opens into a ring round its place, each light on its own
//! spoke and touched as any light is, instead of handing out its cards one touch at a time. A bare touch on the
//! Earth, or one on another gathering, closes it. A few (two or three) still hand out their cards in turn.

use std::f64::consts::{FRAC_PI_2, TAU};
use toy_kit::paint::Painter;
use toy_kit::{Globe, LonLat};

use super::{Life, Shown};

/// Neighbours past this many fan out when touched.
pub const FAN_AT: usize = 3;
/// The fan's opening and closing (s).
const OPENS: f64 = 0.28;

#[derive(Clone, Debug)]
pub struct Fan {
    pub doors: Vec<usize>,
    /// The Earth's zoom when it opened.
    zoom: f64,
    /// How open (0 to 1), and whether it is closing.
    open: f64,
    pub closing: bool,
}

impl Life {
    /// Fans out the gathered neighbours `all` round their middle, at the Earth's zoom now.
    pub fn open_fan(&mut self, all: Vec<usize>, zoom: f64) {
        self.fan = Some(Fan {
            doors: all,
            zoom,
            open: 0.0,
            closing: false,
        });
    }

    /// The fan's place: its lights' middle, where they are going in the wing shown (a fan opened on a crowd
    /// still travelling stands where it lands).
    fn fan_at(&self, f: &Fan) -> LonLat {
        let n = f.doors.len().max(1) as f64;
        let mut m = [0.0, 0.0, 0.0];
        let w = crate::halls::wing(self.halls.kind);
        for &i in &f.doors {
            let at = self.wings[i][w];
            let p = LonLat::new(at[0], at[1]).to_xyz();
            m = [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n];
        }
        LonLat::from_xyz(m)
    }

    /// Closes the fan once its place has turned away, or the Earth has been pinched far nearer or farther.
    pub fn keep_fan_in_view(&mut self, globe: &Globe) {
        let Some(f) = self.fan.as_ref() else {
            return;
        };
        let ratio = globe.camera.zoom / f.zoom.max(1e-6);
        if globe.project(self.fan_at(f)).1 < 0.35 || !(0.6..1.7).contains(&ratio) {
            self.close_fan();
        }
    }

    /// Where light `i` is shown now (points) and how far it faces the reader: on its spoke if fanned, else at
    /// its place.
    pub fn seen_at(&self, globe: &Globe, i: usize) -> ([f64; 2], f64) {
        self.fan_shown(globe)
            .into_iter()
            .find(|s| s.doors[0] == i)
            .map(|s| (s.at, s.facing))
            .unwrap_or_else(|| self.spot(globe, i))
    }

    /// Closes the fan, if one is open.
    pub fn close_fan(&mut self) {
        if let Some(f) = self.fan.as_mut() {
            f.closing = true;
        }
    }

    /// Whether these neighbours are fanned out now.
    pub fn fanned(&self, all: &[usize]) -> bool {
        self.fan
            .as_ref()
            .is_some_and(|f| !f.closing && f.doors == all)
    }

    pub(super) fn fan_step(&mut self, dt: f64) {
        let Some(f) = self.fan.as_mut() else {
            return;
        };
        let step = dt / OPENS;
        f.open = if f.closing {
            f.open - step
        } else {
            f.open + step
        }
        .clamp(0.0, 1.0);
        if f.closing && f.open <= 0.0 {
            self.fan = None;
        }
    }

    /// The fanned lights as shown: each alone, on its spoke round the place (taken out of `lit` by the caller).
    pub(super) fn fan_shown(&self, globe: &Globe) -> Vec<Shown> {
        let Some(f) = self.fan.as_ref() else {
            return Vec::new();
        };
        let (c, facing) = globe.project(self.fan_at(f));
        let n = f.doors.len();
        let r = Self::size(globe);
        let reach = (r * (1.4 + 0.36 * n as f64)).max(r * 3.0) * ease(f.open);
        f.doors
            .iter()
            .enumerate()
            .map(|(k, &i)| {
                let a = -FRAC_PI_2 + TAU * k as f64 / n as f64;
                Shown {
                    doors: vec![i],
                    at: [c[0] + a.cos() * reach, c[1] + a.sin() * reach],
                    facing,
                }
            })
            .collect()
    }

    /// The fan's spokes, from its place to each light, under the lights (pixels: `k` a point).
    pub(super) fn paint_fan(&self, p: &mut Painter, globe: &Globe, k: f64, fade: f64) {
        let Some(f) = self.fan.as_ref() else {
            return;
        };
        let (c, facing) = globe.project(self.fan_at(f));
        if facing <= 0.3 {
            return;
        }
        let px = |q: [f64; 2]| [(q[0] * k) as f32, (q[1] * k) as f32];
        let al = (0.6 * ease(f.open) * fade) as f32;
        for s in self.fan_shown(globe) {
            let t = self.doors[s.doors[0]].tint;
            p.line(px(c), px(s.at), 0.7 * k as f32, 0.7, [t[0], t[1], t[2], al]);
        }
        p.disc(px(c), 2.2 * k as f32, 1.0, [1.0, 1.0, 1.0, al]);
    }
}

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u).powi(3)
}
