//! What one spark's exposure lays in the test field (scene.wgsl's `U`): the camera over the model sea, this whale and the
//! others, the rings, the calls' fronts, the ships, the winter.

use crate::look::UNIFORM_VEC4S;
use crate::marks::{ring_light, Mark, Presence};
use crate::season::{Phase, Season};
use crate::ships;
use crate::world::{dist, Who, World, SEE_KM, WHALES};

/// The camera (km): behind the whale, above the sea, looking down at `PITCH`.
pub const BACK_KM: f32 = 650.0;
pub const HIGH_KM: f32 = 600.0;
pub const PITCH: f32 = 0.576; // 33°
/// The focal length as a share of the screen's height.
pub const FOCAL: f32 = 0.563;
/// Where the camera's axis meets the screen, as a share of its height down: below the middle, so the
/// whale stands low on the table with the sea round it.
pub const CY: f32 = 0.58;
const HAZE_KM: f32 = 1900.0;
/// Another whale is drawn, lit round in its rings' style, once this near (km): found.
pub const SHOW_KM: f64 = SEE_KM * 1.6;

/// A call's front shown: its source (km from this whale, east and north), how far out, how bright.
#[derive(Clone, Copy, Debug, Default)]
pub struct Front {
    pub at: [f64; 2],
    pub km: f64,
    pub strength: f64,
    /// Whose call it was (a seat).
    pub who: usize,
}

/// The table for an exposure.
pub struct Lay<'a> {
    pub world: &'a World,
    pub season: &'a Season,
    /// Scene pixels and scene pixels a point.
    pub size: [f32; 2],
    pub k: f32,
    pub t: f64,
    pub cam_heading: f64,
    /// This whale's glow after a call (0..1).
    pub called: f64,
    /// A finger came down (1, easing to 0).
    pub press: f64,
    pub fronts: [Front; 4],
    pub reduce: bool,
    /// The rings' crossings, and who is in the sea.
    pub marks: &'a [Mark],
    pub presence: &'a Presence,
}

fn rel(world: &World, p: [f64; 2]) -> [f32; 2] {
    let me = world.mine().pos;
    [(p[0] - me[0]) as f32, (p[1] - me[1]) as f32]
}

/// Where a point (km from this whale, east and north) lies on the screen (points), if on the chart.
pub fn screen_of(rel: [f64; 2], heading: f64, size: [f64; 2]) -> Option<[f64; 2]> {
    let (x, y) = (
        rel[0] * heading.cos() - rel[1] * heading.sin(),
        rel[0] * heading.sin() + rel[1] * heading.cos(),
    );
    // (the chart runs on under and behind the whale, to the screen's foot)
    if y < -BACK_KM as f64 * 0.8 {
        return None;
    }
    Some(project(x, y, size))
}

/// Where a point of the chart in the camera's terms (km: x across, y ahead of this whale) lies on the
/// screen.
fn project(x: f64, y: f64, size: [f64; 2]) -> [f64; 2] {
    let (phi, d, h) = (PITCH as f64, BACK_KM as f64, HIGH_KM as f64);
    let f = FOCAL as f64 * size[1];
    let (py, pz) = (y + d, -h);
    let fw = py * phi.cos() - pz * phi.sin();
    let up = py * phi.sin() + pz * phi.cos();
    [
        size[0] * 0.5 + f * x / fw,
        size[1] * CY as f64 - f * up / fw,
    ]
}

/// The screen's pixels a km at this whale, across and ahead: the found whales are cut to this scale, so
/// each is as big as this one and seen as this one is.
fn scale_here(size: [f64; 2]) -> [f32; 2] {
    let span = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).hypot(a[1] - b[1]) / 10.0) as f32;
    [
        span(project(5.0, 0.0, size), project(-5.0, 0.0, size)),
        span(project(0.0, 5.0, size), project(0.0, -5.0, size)),
    ]
}

impl Lay<'_> {
    /// A whale's mark, as its rings, its calls and its halo are drawn, the same on every phone: the sea's
    /// own whales plain (0); a whale a person swims (a friend's, and this one while friends are here) by
    /// its seat (1 dashed, 3 doubled, 2 dotted).
    fn style(&self, who: usize) -> f32 {
        let w = &self.world.whales;
        let friends = w.iter().any(|x| x.who == Who::Friend);
        let person = w
            .get(who)
            .is_some_and(|x| x.who == Who::Friend || (x.who == Who::Me && friends));
        if person {
            [1.0, 3.0, 2.0, 1.0][who % WHALES]
        } else {
            0.0
        }
    }

    /// The crossings (u[44..48] on the chart, u[48..52] on the screen and whose, u[57] the answerer's
    /// heading) and the friends' whales at the lens's rim (u[52..56]).
    fn marks(&self, u: &mut [[f32; 4]]) {
        let w = self.world;
        let size = [self.size[0] as f64, self.size[1] as f64];
        for (i, m) in self.marks.iter().take(4).enumerate() {
            let c = rel(w, m.at);
            u[44 + i] = [c[0], c[1], self.style(m.who), m.strength as f32];
            u[57][i] = w
                .whales
                .get(m.who)
                .map_or(0.0, |x| x.heading - self.cam_heading) as f32;
            let r = [c[0] as f64, c[1] as f64];
            if let Some(p) = screen_of(r, self.cam_heading, size) {
                // (px a km there, for the shaft's width)
                let q = screen_of([r[0] + 10.0, r[1]], self.cam_heading, size).unwrap_or(p);
                let kpx = ((q[0] - p[0]).hypot(q[1] - p[1]) / 10.0) as f32;
                // (and whose whale it was, so its cut-out can be drawn at the column's foot)
                u[48 + i] = [p[0] as f32, p[1] as f32, kpx, 1.0 + m.who as f32];
            }
        }
        // (this whale's own gap is at its head, where its calls start)
        for (i, b) in self.presence.gaps.iter().enumerate() {
            if i != w.me {
                u[52 + i] = [b.lit as f32, b.flare as f32, 0.0, 0.0];
            }
        }
    }

    pub fn uniforms(&self) -> Vec<[f32; 4]> {
        let w = self.world;
        let mut u = vec![[0f32; 4]; UNIFORM_VEC4S];
        let (sx, sy) = (self.size[0], self.size[1]);
        u[0] = [sx, sy, (self.t % 1000.0) as f32, self.k];
        u[1] = [BACK_KM, HIGH_KM, PITCH, FOCAL * sy];
        u[2] = [sy * CY, 0.0, self.cam_heading as f32, HAZE_KM];
        let me = w.mine();
        u[3] = [
            me.pos[0] as f32,
            me.pos[1] as f32,
            me.beat as f32,
            (me.heading - self.cam_heading) as f32,
        ];
        let s = self.season;
        let phase = s.phase.code() as f32;
        u[4] = [s.gone(w.now) as f32, s.met.min(12) as f32, phase, 0.0];
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        u[5] = [
            on(w.water.cold),
            on(w.water.pressure),
            on(w.ships_on),
            on(self.reduce),
        ];
        let reveal = s.phase == Phase::Missed;
        for i in 0..WHALES {
            let o = w.whales[i];
            if i == w.me || !o.here() || o.pos[0] > 9e4 {
                continue;
            }
            let d = dist(o.pos, me.pos);
            let near = (1.0 - (d - SHOW_KM * 0.7) / (SHOW_KM * 0.3)).clamp(0.0, 1.0);
            let vis = if reveal { 1.0 } else { near };
            let r = rel(w, o.pos);
            u[6 + i] = [r[0], r[1], o.heading as f32, vis as f32];
            u[10][i] = o.beat as f32;
            // (a friend's whale lit round in its rings' style, the sea's in plain light)
            u[56][i] = if o.who == Who::Friend {
                self.style(i)
            } else {
                -1.0
            };
        }
        let mine = self.style(w.me);
        u[11] = [
            self.called as f32,
            self.press as f32,
            if mine > 0.0 { mine } else { -1.0 },
            (me.speed / crate::world::SWIM_KM_S) as f32,
        ];
        for (i, r) in w.rings.iter().take(12).enumerate() {
            let grow = ((w.now - r.born) / 0.6).clamp(0.0, 1.0);
            let c = rel(w, r.at);
            u[12 + i] = [
                c[0],
                c[1],
                (r.r * (0.7 + 0.3 * grow)) as f32,
                ring_light(r, w.now) as f32,
            ];
            u[24 + i / 4][i % 4] = self.style(r.who);
        }
        for (i, f) in self.fronts.iter().enumerate() {
            let c = rel(w, f.at);
            u[27 + i] = [c[0], c[1], f.km as f32, f.strength as f32];
        }
        if w.ships_on {
            for i in 0..ships::SHIPS.min(12) {
                let (p, h) = ships::ship(i, w.now);
                let c = rel(w, p);
                u[31 + i] = [c[0], c[1], h as f32, 0.0];
            }
        }
        // friends here; the styles of the two calls heard last
        u[43] = [
            w.whales.iter().filter(|x| x.who == Who::Friend).count() as f32,
            0.0,
            self.style(self.fronts[2].who),
            self.style(self.fronts[3].who),
        ];
        // how long since each whale last called (s), for the spark at its head and its rim's pulse
        for i in 0..WHALES {
            let last = w.calls.iter().rev().find(|c| c.from == i);
            u[58][i] = last.map_or(99.0, |c| (w.now - c.t0).clamp(-1.0, 99.0)) as f32;
        }
        let here = scale_here([sx as f64, sy as f64]);
        u[59] = [here[0], here[1], w.me as f32, 0.0];
        self.marks(&mut u);
        u
    }
}
