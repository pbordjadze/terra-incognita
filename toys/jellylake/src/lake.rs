//! Ongeim'l Tketau, Jellyfish Lake, on Eil Malk in Palau, seen from the side under water: the golden
//! jellyfish (Mastigias papua etpisoni) and the lake's few moon jellies, the sun crossing, and the shadows
//! the trees on its banks throw. The rules are Hamner & Hauri's (1981) and Dawson & Hamner's (2003),
//! SOURCES.md:
//!
//! - By day the golden jellies swim toward the sun, east in the morning and back west in the afternoon,
//!   "stopped, not by the edge of the lake, but by the shadows cast by overhanging trees"; at the shade
//!   they turn (between 30 and 180 degrees; in this lake most go a little way in, turn, and come out).
//!   At noon, with the sun high, they mill. In cloud they lose their bearing.
//! - The anemones (Entacmaea medusivora) that eat them live on the banks, densest where the banks reach
//!   past the shade into the light; a jelly that touches the bank there is caught.
//! - At night they swim up and down between the surface and the chemocline instead.
//! - A medusa moves on its bell's beat: a quick contraction pushes, then it glides as the bell opens. The
//!   beat is the disc's (`disc.rs`): a drawing a flash.
//! - The moon jellies (Aurelia) don't migrate across the lake at all.
//!
//! Everything is in points on the screen; the lake is squeezed into it (the real one is 460 m across).

use crate::disc::{Kind, RINGS, SLOTS};
use crate::trace::hash;

/// The water's surface and the chemocline, as fractions of the screen's height.
pub const SURFACE: f32 = 0.13;
pub const CHEMOCLINE: f32 = 0.9;
/// The switches: [the sun compass, turning back from shade].
pub const RULES: [&str; 2] = ["They swim toward the sun", "They turn back from shade"];

/// The banks at a height `v` (fraction of the screen's): the water's left and right edges as fractions
/// of its width. Limestone, undercut in a notch at the waterline as the rock islands' shores are, then
/// sloping out under the water.
pub fn bank_fracs(v: f32) -> (f32, f32) {
    let d = ((v - SURFACE) / (CHEMOCLINE - SURFACE)).clamp(0.0, 1.0);
    let notch = (-((v - SURFACE - 0.012) / 0.018).powi(2)).exp() * 0.022;
    // limestone, not a glass: an undercut notch at the waterline, ledges and a prominence that
    // reaches out into the light on each side, then the slope easing down to the chemocline
    let ledge = |at: f32, reach: f32, wide: f32| (-((d - at) / wide).powi(2)).exp() * reach;
    let rough = 0.006 * (d * 41.0).sin() + 0.004 * (d * 97.0 + 1.3).sin();
    let l = 0.03 + 0.07 * d.powf(1.2) + ledge(0.36, 0.05, 0.07) + ledge(0.7, 0.025, 0.05) + rough
        - notch;
    let r = 0.035 + 0.06 * d.powf(1.3) + ledge(0.24, 0.065, 0.06) + ledge(0.58, 0.03, 0.08)
        - rough * 0.8
        - notch;
    (l, 1.0 - r)
}

/// How many medusae are drawn.
pub const COUNT: usize = 200;
/// The water's index of refraction.
const WATER_N: f32 = 1.333;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Free,
    /// turning back out of shade: until when (lake seconds), and the heading it turns to
    Turning(f32, f32),
    /// in an anemone's tentacles since `t`, at the bank
    Caught(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Medusa {
    pub at: [f32; 2],
    /// 1 near .. 4 far: its size on screen is 1/z of its own, and the water pales it
    pub z: f32,
    /// heading, radians (0 = east, toward the right; y down)
    pub heading: f32,
    /// the drawn lean of its bell, radians from upright
    pub lean: f32,
    /// its own size, in points of bell radius at z = 1
    pub size: f32,
    pub ring: usize,
    /// which of the ring's twelve drawings it shows at flash 0
    pub offset: usize,
    /// the depth it keeps to by day (fraction of the water)
    pub keep: f32,
    pub wander: f32,
    pub state: State,
}

/// What the sim tells the sound and the picture this step.
#[derive(Default)]
pub struct Events {
    /// medusae near the glass beginning a stroke: (x fraction, y fraction, ring, nearness 0..1)
    pub strokes: Vec<[f32; 4]>,
    /// medusae caught by an anemone: x fraction
    pub caught: Vec<f32>,
    /// medusae turning back at a shadow's edge: x fraction
    pub turned: Vec<f32>,
}

pub struct Lake {
    pub w: f32,
    pub h: f32,
    pub jellies: Vec<Medusa>,
    pub on: [bool; 2],
    /// the time of day: 0 sunrise (6 am) .. 1 sunset (6 pm), on to `1 + NIGHT` and round
    pub day: f32,
    /// a cloud across the sun, 0..1
    pub cloud: f32,
    cloud_left: f32,
    pub t: f32,
    seed: u32,
}

/// The night, in units of the day's length (squeezed, like the day: a lake can't wait twelve hours).
pub const NIGHT: f32 = 0.25;

impl Lake {
    pub fn new(w: f32, h: f32, seed: u32) -> Lake {
        let mut lake = Lake {
            w,
            h,
            jellies: Vec::with_capacity(COUNT),
            on: [true; 2],
            day: 0.2,
            cloud: 0.0,
            cloud_left: 0.0,
            t: 0.0,
            seed,
        };
        for i in 0..COUNT {
            let m = lake.born(i as u32, true);
            lake.jellies.push(m);
        }
        lake
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(0x9E37_79B9);
        hash(self.seed, 17)
    }

    /// A medusa: most are golden, some small, a few moon jellies; near ones few and large, far ones many.
    fn born(&mut self, _i: u32, anywhere: bool) -> Medusa {
        let r = self.rnd();
        let ring = if r < 0.05 {
            2
        } else if r < 0.42 {
            0
        } else if r < 0.86 {
            1
        } else {
            3
        };
        // depth into the picture: a square law puts most of them far
        let z = 1.0 + 2.4 * self.rnd().powf(0.8);
        let size = match ring {
            0 => 30.0 + 12.0 * self.rnd(),
            1 => 19.0 + 7.0 * self.rnd(),
            2 => 24.0 + 8.0 * self.rnd(),
            _ => 12.0 + 4.0 * self.rnd(),
        };
        // this morning they are on their way east: most of them in the western half and the middle
        let x = if anywhere {
            self.w * (0.08 + 0.5 * self.rnd().powf(1.3))
        } else {
            self.w * (0.25 + 0.5 * self.rnd())
        };
        let keep = 0.03 + 0.85 * self.rnd().powf(1.2);
        let y = self.h * (SURFACE + (CHEMOCLINE - SURFACE) * (keep + 0.05 * self.rnd()));
        Medusa {
            at: [x, y],
            z,
            heading: (self.rnd() - 0.5) * 0.8,
            lean: 0.0,
            size,
            ring,
            offset: (self.rnd() * SLOTS as f32) as usize % SLOTS,
            keep,
            wander: 0.0,
            state: State::Free,
        }
    }

    /// The sun's height (radians) and side (+1 east, -1 west); a height below zero is night.
    pub fn sun(&self) -> (f32, f32) {
        let d = self.day.rem_euclid(1.0 + NIGHT);
        if d > 1.0 {
            return (-0.3, 1.0);
        }
        // Palau is 7 degrees north: the sun stands high at noon
        let e = (std::f32::consts::PI * d).sin() * 1.38;
        (e, if d < 0.5 { 1.0 } else { -1.0 })
    }

    /// How much daylight there is, 0 (night) .. 1, through dawn and dusk.
    pub fn daylight(&self) -> f32 {
        let d = self.day.rem_euclid(1.0 + NIGHT);
        // (dusk and dawn are the day's own first and last moments: the night is dark from end to end)
        if d > 1.0 {
            return 0.0;
        }
        (self.sun().0 / 0.12).clamp(0.0, 1.0).max(0.0)
    }

    /// The refracted sun's lean under water from straight down (radians), toward its side.
    pub fn refracted(&self) -> f32 {
        let (e, _) = self.sun();
        let zenith = std::f32::consts::FRAC_PI_2 - e.max(0.02);
        (zenith.sin() / WATER_N).asin()
    }

    /// How far the shade's edge leans across the picture for each point down. The picture squeezes the
    /// lake's 460 m into its width and its 15 m of water into most of its height, so the refracted sun's
    /// true lean would draw a curtain all but upright; it is drawn leaning a third as much as the light.
    pub fn slant(&self) -> f32 {
        self.refracted().tan() * 0.35
    }

    /// The banks: the water's edge on the left and right at a depth `y` (points).
    pub fn banks(&self, y: f32) -> (f32, f32) {
        let (l, r) = bank_fracs(y / self.h);
        (self.w * l, self.w * r)
    }

    /// Where the shade of the trees on the sun's bank ends at the surface (points from that bank), 0 at
    /// night or noon.
    pub fn shade_width(&self) -> f32 {
        let (e, _) = self.sun();
        if e <= 0.0 {
            return 0.0;
        }
        // the forest on the limestone stands a little above the water: its shade reaches a tenth of the
        // way across with the sun a third of the way up
        let trees = self.w * 0.1;
        (trees / e.tan()).min(self.w * 0.3) * (1.0 - self.cloud)
    }

    /// How deep in shade a point is, 0 (sunlit) .. 1: traced up toward the sun to the surface, is it under
    /// the shade of the sun's bank?
    pub fn shade(&self, p: [f32; 2]) -> f32 {
        let (e, side) = self.sun();
        if e <= 0.0 {
            return 0.0;
        }
        let depth = (p[1] - self.h * SURFACE).max(0.0);
        let x = p[0] + side * depth * self.slant();
        let (l, r) = self.banks(self.h * SURFACE);
        let edge = if side > 0.0 {
            r - self.shade_width()
        } else {
            l + self.shade_width()
        };
        // (measured from where the drawn shade's soft, leafy edge begins to darken the water)
        let into = (x - edge) * side + self.w * 0.04;
        (into / (self.w * 0.03)).clamp(0.0, 1.0)
    }

    pub fn cloud_over(&mut self) {
        self.cloud_left = 9.0;
    }

    /// One step of `dt` lake seconds; `flash` the shutter's count (the medusae's beat), `beat` true on the
    /// step a new flash began.
    pub fn step(&mut self, dt: f32, flash: u64, beat: bool, ev: &mut Events) {
        self.t += dt;
        self.cloud_left = (self.cloud_left - dt).max(0.0);
        let want = if self.cloud_left > 0.0 { 1.0 } else { 0.0 };
        self.cloud += (want - self.cloud) * (1.0 - (-dt / 1.2).exp());
        let (e, side) = self.sun();
        let light = self.daylight();
        // their bearing: strongest with the sun low, gone at noon, at night and under cloud
        let bearing = if self.on[0] {
            light * (1.0 - self.cloud) * ((1.25 - e) / 0.6).clamp(0.0, 1.0)
        } else {
            0.0
        };
        for i in 0..self.jellies.len() {
            self.swim(i, dt, flash, beat, bearing, side, ev);
        }
    }

    #[allow(clippy::too_many_arguments)] // one medusa's step reads the lake's whole state
    fn swim(
        &mut self,
        i: usize,
        dt: f32,
        flash: u64,
        beat: bool,
        bearing: f32,
        side: f32,
        ev: &mut Events,
    ) {
        let mut m = self.jellies[i];
        if let State::Caught(t0) = m.state {
            if self.t - t0 > 4.0 {
                m = self.born(i as u32 + flash as u32, false);
                // a new one drifts in from far off
                m.z = 3.6 + 0.4 * self.rnd();
            }
            self.jellies[i] = m;
            return;
        }
        let ring = RINGS[m.ring];
        let idx = (flash as usize + m.offset) % SLOTS;
        let phase = (idx % ring.phases) as f32 / ring.phases as f32;
        if beat && idx.is_multiple_of(ring.phases) && m.z < 1.9 {
            ev.strokes.push([
                m.at[0] / self.w,
                m.at[1] / self.h,
                m.ring as f32,
                ((1.9 - m.z) / 0.9).clamp(0.0, 1.0),
            ]);
        }
        // the push of the stroke, then the glide
        let thrust = 0.3 + 1.7 * (-((phase - 0.16) / 0.12).powi(2)).exp();
        let moon = ring.kind == Kind::Moon;
        let speed =
            self.h * if moon { 0.008 } else { 0.036 } * thrust * (0.8 + 0.4 * hash(i as u32, 5));
        let desired = self.desire(&mut m, i, dt, bearing, side, moon, ev);
        // turn toward it, as fast as a medusa turns
        let mut d = desired - m.heading;
        d = (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        m.heading += d * (1.0 - (-dt * 1.6).exp());
        m.at[0] += m.heading.cos() * speed * dt;
        m.at[1] += m.heading.sin() * speed * dt;
        self.walls(&mut m, i, dt, ev);
        // a bell leans the way it swims, never past 55 degrees; a short turn out of the shade barely
        // tips it, a steady course does
        let tip = if moon { 0.3 } else { 0.96 };
        let lean = (m.heading.cos() * 0.95).clamp(-tip, tip);
        let rate = if matches!(m.state, State::Turning(..)) {
            0.35
        } else {
            1.4
        };
        m.lean += (lean - m.lean) * (1.0 - (-dt * rate).exp());
        self.jellies[i] = m;
    }

    /// Where a medusa wants to head now.
    #[allow(clippy::too_many_arguments)] // the lake's state a medusa weighs
    fn desire(
        &mut self,
        m: &mut Medusa,
        i: usize,
        dt: f32,
        bearing: f32,
        side: f32,
        moon: bool,
        ev: &mut Events,
    ) -> f32 {
        m.wander += (hash(i as u32 ^ (self.t * 3.0) as u32, 9) - 0.5) * dt * 2.4;
        m.wander *= 1.0 - dt * 0.15;
        let night = self.daylight() < 0.5;
        // depth: by day the depth it keeps; at night up and down between the surface and the chemocline
        let water = self.h * (CHEMOCLINE - SURFACE);
        let keep = if night {
            let k = (self.t * 0.06 + hash(i as u32, 3) * 6.0).sin() * 0.5 + 0.5;
            0.03 + 0.88 * k
        } else {
            m.keep
        };
        let dy = (self.h * SURFACE + water * keep - m.at[1]) / (water * 0.15);
        let up = dy.clamp(-1.0, 1.0);
        if let State::Turning(until, to) = m.state {
            if self.t > until {
                m.state = State::Free;
            } else {
                return to;
            }
        }
        // each sees the shadowline from its own distance: some turn well before it, some only in it
        let look = self.w * 0.14 * hash(i as u32, 61).powf(1.5);
        let shaded = self.shade([
            m.at[0] + m.heading.cos() * look,
            m.at[1] + m.heading.sin() * look,
        ]);
        if !moon && self.on[1] && shaded > 0.35 {
            // in the shade: a turn of 30 to 180 degrees back toward the light, held a little while
            let turn = (30.0 + 150.0 * hash(i as u32, self.t as i32)).to_radians();
            // of the two ways to turn that far, the one that ends heading more away from the sun
            let (a, b) = (m.heading + turn, m.heading - turn);
            let to = if a.cos() * side < b.cos() * side {
                a
            } else {
                b
            };
            m.state = State::Turning(self.t + 1.5 + 2.5 * hash(i as u32 ^ self.t as u32, 77), to);
            if m.z < 2.0 {
                ev.turned.push(m.at[0] / self.w);
            }
            return to;
        }
        let east = if side > 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        let pull = if moon { 0.0 } else { bearing };
        // a weighted mean of directions: the sun's side, the depth it keeps, its own wandering
        let mut v = [east.cos() * pull * 1.4, up * 0.6];
        let w = m.heading + m.wander * 1.5;
        let free = 1.0 - pull * 0.7;
        v[0] += w.cos() * free;
        v[1] += w.sin() * free * 0.5;
        v[1].atan2(v[0])
    }

    /// The banks, the surface and the chemocline; the anemones on the banks.
    fn walls(&mut self, m: &mut Medusa, i: usize, dt: f32, ev: &mut Events) {
        let (l, r) = self.banks(m.at[1]);
        let pad = m.size * 0.6 / m.z;
        let top = self.h * SURFACE + pad;
        let bottom = self.h * (CHEMOCLINE - 0.02);
        if m.at[1] < top {
            m.at[1] = top;
            m.heading = m.heading.abs() * 0.5;
        }
        if m.at[1] > bottom {
            m.at[1] = bottom;
            m.heading = -m.heading.abs();
        }
        let near_anemones =
            m.at[1] < self.h * (SURFACE + 0.3 * (CHEMOCLINE - SURFACE)) && m.z < 3.0;
        for (wall, out) in [(l + pad, 1.0f32), (r - pad, -1.0)] {
            if (m.at[0] - wall) * out < 0.0 {
                m.at[0] = wall;
                m.heading =
                    if out > 0.0 { 0.0 } else { std::f32::consts::PI } + m.heading.sin() * 0.5;
                // the anemones there catch what touches them in the light
                // touching the bank, about one in three is caught each second
                let p = hash(i as u32 ^ 0x5A5A, (self.t * 240.0) as i32);
                if near_anemones && p < 0.4 * dt && RINGS[m.ring].kind == Kind::Golden {
                    m.state = State::Caught(self.t);
                    ev.caught.push(m.at[0] / self.w);
                }
            }
        }
    }

    /// The screen changed: everything keeps its place as a fraction of it.
    pub fn resize(&mut self, w: f32, h: f32) {
        // (a floor on the old size would squeeze the swarm after a shrink below it and back)
        let ratio = |new: f32, old: f32| if old > 0.0 { new / old } else { 1.0 };
        let (sx, sy) = (ratio(w, self.w), ratio(h, self.h));
        for m in &mut self.jellies {
            m.at = [m.at[0] * sx, m.at[1] * sy];
        }
        self.w = w;
        self.h = h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_never_jumps_through_a_day_and_a_night() {
        let mut lake = Lake::new(390.0, 844.0, 7);
        let mut light = |i: usize| {
            lake.day = i as f32 / 6600.0;
            lake.daylight()
        };
        // a sixtieth of a second at a time, through a day, a night and the next dawn
        let jump = (1..9000)
            .map(|i| (light(i) - light(i - 1)).abs())
            .fold(0.0, f32::max);
        assert!(jump < 0.02, "{jump}");
    }

    #[test]
    fn a_shrink_to_less_than_a_point_and_back_keeps_the_swarm_in_place() {
        let mut lake = Lake::new(390.0, 844.0, 7);
        let before: Vec<[f32; 2]> = lake.jellies.iter().map(|m| m.at).collect();
        lake.resize(0.33, 0.33);
        lake.resize(390.0, 844.0);
        for (m, b) in lake.jellies.iter().zip(&before) {
            assert!(
                (m.at[0] - b[0]).abs() < 0.01 && (m.at[1] - b[1]).abs() < 0.01,
                "{:?} {b:?}",
                m.at
            );
        }
    }
}
