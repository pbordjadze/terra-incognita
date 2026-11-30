//! The town: Flagstaff's lights from OpenStreetMap (`data.rs`), gathered into projectors, one a square of the
//! town (the build tool's groups). A projector is what a finger switches: all its lamps on or off, its fixtures
//! shielded or bare. Each sends light down (lighting the ground, which sends a share back up: its albedo, five
//! or six times more under snow) and, if bare, a share straight up, the light that makes most of the glow far
//! off; the up light is also what McCall's film draws in the air (`beams.rs`).
//!
//! Flagstaff's code has shielded its lights since 1958–1989 (SOURCES.md); a few old fixtures still throw light
//! up (here a handful of squares with floodlit pitches or lots), and the rule's switch bares every one.

use crate::data::{Data, Kind, Lamp};

/// Lumens a lamp gives, by kind (street, window, floodlight, lot), and the share a bare fixture sends above the
/// horizontal (my estimates: SOURCES.md).
fn lumens(k: Kind) -> f32 {
    match k {
        Kind::Street => 6000.0,
        Kind::Window => 250.0,
        Kind::Flood => 60000.0,
        Kind::Lot => 15000.0,
    }
}
fn bare_up(k: Kind) -> f32 {
    match k {
        Kind::Street => 0.12,
        Kind::Window => 0.04,
        Kind::Flood => 0.15,
        Kind::Lot => 0.12,
    }
}

/// The ground's albedo bare (pine forest, asphalt, roofs) and under fresh snow.
pub const ALBEDO_BARE: f32 = 0.12;
pub const ALBEDO_SNOW: f32 = 0.8;
/// A lamp switched on comes up in this long (s): a low-pressure sodium lamp strikes pink in its neon and warms
/// to amber over minutes (here compressed); a white LED is on at once.
const WARM_S: f32 = 2.6;
const OFF_S: f32 = 0.25;
/// McCall's line takes this long to describe the whole circle here (his took thirty minutes).
const DRAW_S: f32 = 2.4;

pub struct Projector {
    /// the lamps' middle, metres from the eye
    pub at: [f32; 3],
    /// horizontal distance (m) and direction (degrees) from the eye
    pub dist: f32,
    pub az: f32,
    pub alt: f32,
    /// all its lamps' lumens, lit, and the share bare fixtures would send up
    pub lumens: f32,
    pub up_share: f32,
    /// its fixtures are shielded (while the rule holds)
    pub shield: bool,
    pub on: bool,
    /// how lit it is (0..1), and how warmed up (0 pink .. 1 amber)
    pub level: f32,
    pub warm: f32,
    /// how much of the circle the film's line has drawn (0..1), where it began (turns), and its lamp's width
    pub arc: f32,
    pub arc0: f32,
    pub seed: f32,
    pub lamps: Vec<u32>,
}

impl Projector {
    /// Whether its fixtures keep light from going up now (`rule`: the shielding rule is in force).
    pub fn shielded(&self, rule: bool) -> bool {
        rule && self.shield
    }
    /// The lumens it sends straight up now.
    pub fn up(&self, rule: bool) -> f32 {
        if self.shielded(rule) {
            0.0
        } else {
            self.level * self.lumens * self.up_share
        }
    }
    /// The lumens it sends down to the ground now.
    pub fn down(&self, rule: bool) -> f32 {
        self.level * self.lumens - self.up(rule)
    }
}

pub struct Town {
    pub projectors: Vec<Projector>,
    pub lamps: Vec<Lamp>,
    /// each window lit or not
    pub window_on: Vec<bool>,
    seed: u32,
}

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / (1u32 << 24) as f32
}

impl Town {
    pub fn new(data: &Data) -> Town {
        let mut projectors: Vec<Projector> = data
            .groups
            .iter()
            .enumerate()
            .map(|(i, &g)| {
                let (alt, az) = crate::camera::direction(g);
                Projector {
                    at: g,
                    dist: (g[0] * g[0] + g[1] * g[1]).sqrt(),
                    az,
                    alt,
                    lumens: 0.0,
                    up_share: 0.0,
                    shield: true,
                    on: true,
                    level: 1.0,
                    warm: 1.0,
                    arc: 0.0,
                    arc0: unit(i as u32 * 7 + 3),
                    seed: unit(i as u32 * 13 + 1),
                    lamps: Vec::new(),
                }
            })
            .collect();
        let mut up = vec![0.0f32; projectors.len()];
        for (i, l) in data.lamps.iter().enumerate() {
            let p = &mut projectors[l.group];
            p.lamps.push(i as u32);
            p.lumens += lumens(l.kind);
            up[l.group] += lumens(l.kind) * bare_up(l.kind);
        }
        for (p, u) in projectors.iter_mut().zip(&up) {
            p.up_share = if p.lumens > 0.0 { u / p.lumens } else { 0.0 };
        }
        let mut town = Town {
            window_on: data
                .lamps
                .iter()
                .enumerate()
                .map(|(i, _)| unit(i as u32 * 31 + 5) < 0.42)
                .collect(),
            projectors,
            lamps: data.lamps.clone(),
            seed: 0x5EED,
        };
        town.bare_the_old_ones(data.view.az0);
        town
    }

    /// A few old fixtures, unshielded, in squares the eye sees (the brightest of those 4 to 11 km off, within
    /// 13 degrees of `az0`).
    /// The old unshielded fixtures in view at the opening: a few of the town's squares, not yet refitted.
    fn bare_the_old_ones(&mut self, az0: f32) {
        let mut cand: Vec<(f32, usize)> = self
            .projectors
            .iter()
            .enumerate()
            .filter(|(_, p)| p.dist > 4000.0 && p.dist < 11000.0 && p.lumens > 0.0)
            .filter(|(_, p)| crate::camera::wrap(p.az - az0).abs() < 16.0)
            .map(|(i, p)| (p.lumens * p.up_share * (0.6 + 0.8 * p.seed), i))
            .collect();
        cand.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(_, i) in cand.iter().take(OLD_BARE) {
            self.projectors[i].shield = false;
            self.projectors[i].arc = 1.0;
        }
    }

    /// Time moves: each projector eases toward on or off, its line draws toward what its up light asks, and a
    /// few windows go on or off.
    pub fn step(&mut self, dt: f32, rule: bool, white: f32) {
        let warm_s = WARM_S * (1.0 - white) + 0.05 * white;
        for p in &mut self.projectors {
            let (target, tau) = if p.on { (1.0, warm_s) } else { (0.0, OFF_S) };
            p.level += (target - p.level) * (1.0 - (-dt / tau).exp());
            if p.on {
                p.warm = (p.warm + dt / warm_s).min(1.0);
            } else {
                p.warm = 0.0;
            }
            let want = if p.on && !p.shielded(rule) { 1.0 } else { 0.0 };
            let step = dt / DRAW_S;
            p.arc = if p.arc < want {
                (p.arc + step).min(want)
            } else {
                (p.arc - step * 1.6).max(want)
            };
        }
        // windows: about one in seven hundred a second changes, as people get up, read, go to bed
        let n = self.window_on.len().max(1) as f32;
        let changes = (n * 0.0014 * dt).floor() as usize
            + usize::from(self.chance() < (n * 0.0014 * dt).fract());
        for _ in 0..changes {
            let i = (self.chance() * n) as usize;
            if let Some(w) = self.window_on.get_mut(i) {
                *w = !*w;
            }
        }
    }

    fn chance(&mut self) -> f32 {
        self.seed = hash(self.seed.wrapping_add(0x9e37_79b9));
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Lumens sent up into the sky by projector `i` now, weighted as the glow takes them: light leaving a bare
    /// fixture just above the horizontal carries far, so it counts `LOW_ANGLE` times what the ground sends back.
    pub fn sky_lumens(&self, i: usize, rule: bool, albedo: f32) -> f32 {
        let p = &self.projectors[i];
        LOW_ANGLE * p.up(rule) + albedo * p.down(rule)
    }

    /// How many projectors are lit, as a share.
    pub fn lit_share(&self) -> f32 {
        let n = self.projectors.len().max(1) as f32;
        self.projectors.iter().map(|p| p.level).sum::<f32>() / n
    }
}

/// Light leaving a bare fixture just above the horizontal travels through the most air near the ground and
/// lights the sky far off (Garstang's models); here it counts three times the light the ground sends back.
/// How many of the town's squares in view still have old bare lamps when the toy opens.
const OLD_BARE: usize = 11;

pub const LOW_ANGLE: f32 = 3.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn projector(shield: bool) -> Projector {
        Projector {
            at: [0.0, 5000.0, -400.0],
            dist: 5000.0,
            az: 0.0,
            alt: -4.0,
            lumens: 1e5,
            up_share: 0.12,
            shield,
            on: true,
            level: 1.0,
            warm: 1.0,
            arc: 0.0,
            arc0: 0.0,
            seed: 0.5,
            lamps: Vec::new(),
        }
    }

    #[test]
    fn a_shield_sends_nothing_up_while_the_rule_holds() {
        let p = projector(true);
        assert_eq!(p.up(true), 0.0);
        assert!((p.up(false) - 12000.0).abs() < 1.0);
        assert!((p.down(true) - 1e5).abs() < 1.0);
    }

    #[test]
    fn the_line_draws_while_its_light_goes_up_and_unwinds_when_masked() {
        let mut t = Town {
            projectors: vec![projector(false)],
            lamps: Vec::new(),
            window_on: Vec::new(),
            seed: 1,
        };
        for _ in 0..200 {
            t.step(1.0 / 30.0, true, 0.0);
        }
        assert!((t.projectors[0].arc - 1.0).abs() < 1e-6);
        t.projectors[0].shield = true;
        for _ in 0..200 {
            t.step(1.0 / 30.0, true, 0.0);
        }
        assert_eq!(t.projectors[0].arc, 0.0);
    }
}
