//! The people on the road. They come down to the water's edge on either shore, wait while the sea draws back,
//! and walk out on the ridge as it dries, each with a torch; some stop to dig for clams. When the sea turns,
//! they turn back to the shore they came from before the low middle drowns (the rule the second switch takes
//! away: then they stay out, the water comes up round them, and the fishing boats that watch the road at low
//! water come to take them off, as Jindo's boats do).
//!
//! Drawn: their pace (quicker than a walk, as the tide here is quicker than the sea's), how many, how long a
//! dig lasts. Attested: rubber boots and baskets, digging for clams at the edges (Korea JoongAng Daily, 2004),
//! torches on the road (the festival's torch walk), boats checking for stranded walkers (the same).

use crate::tide::{centre, crest, Tide, HALF_WIDTH, LENGTH, SADDLE};

/// The most people out at once, and boats.
pub const MOST: usize = 110;
const BOATS: usize = 2;
/// Walking pace on the road (m a toy second; drawn).
const PACE: f64 = 34.0;
/// How deep a walker will wade (m) before stopping at the edge, and how deep before they are stranded.
const WADE: f64 = 0.12;
const STRANDED: f64 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// at the edge, waiting for the sea to go out a little more
    Waiting,
    Walking,
    /// stopped, digging for clams: seconds left
    Digging(f64),
    /// going home to the shore they came from
    Returning,
    /// out too long: the water round their knees, waiting for a boat
    Stranded,
}

#[derive(Clone, Copy, Debug)]
pub struct Walker {
    /// metres out from Hoedong along the road, and across it from the centreline
    pub y: f64,
    pub lat: f64,
    /// 0 came from Hoedong, 1 from Modo
    pub home: u8,
    pub doing: Doing,
    /// how long they take to see the sea has turned (s), and their own pace
    pub slow: f64,
    pub pace: f64,
    /// a number of their own: the torch's flicker, their step
    pub seed: u32,
    /// seconds since the sea turned, as they've noticed it
    pub seen: f64,
}

impl Walker {
    /// Where they stand (m), on the crest.
    pub fn at(&self) -> [f64; 3] {
        let y = self.y;
        [centre(y) + self.lat, y, crest(y).max(-4.0)]
    }
    /// How deep the sea is round their boots (m).
    pub fn depth(&self, level: f64) -> f64 {
        (level - crest(self.y)).max(0.0)
    }
    /// How fast they go along the road now (m a toy second, + toward Modo).
    pub fn velocity(&self) -> f64 {
        match self.doing {
            Doing::Walking => self.out() * self.pace,
            Doing::Returning => -self.out() * self.pace * 1.2,
            _ => 0.0,
        }
    }
    /// Which way they head out: +1 toward Modo, -1 toward Hoedong.
    fn out(&self) -> f64 {
        if self.home == 0 {
            1.0
        } else {
            -1.0
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Boat {
    pub x: f64,
    pub y: f64,
    /// leaving (with whoever they took off)
    pub away: bool,
    pub heading: f64,
}

/// Something the sound hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// someone set out (the share of the picture across, for the pan)
    SetOut { near: f64, across: f64 },
    /// a boat took someone off
    Taken,
}

pub struct Walkers {
    pub w: Vec<Walker>,
    pub boats: Vec<Boat>,
    rng: u64,
    /// people still to come down to each shore (fractional)
    due: [f64; 2],
    pub heard: Vec<Heard>,
}

impl Walkers {
    pub fn new() -> Walkers {
        let mut me = Walkers {
            w: Vec::with_capacity(MOST),
            boats: Vec::with_capacity(BOATS),
            rng: 0x9E37_79B9_7F4A_7C15,
            due: [0.0; 2],
            heard: Vec::with_capacity(64),
        };
        me.opening(&Tide::default());
        me
    }

    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The road as it opens: people already out from both shores as far as the dry ridge goes, more waiting
    /// at the edges of the last water in the middle.
    fn opening(&mut self, tide: &Tide) {
        let h = tide.level();
        for i in 0..50 {
            let home = u8::from(i % 4 == 3);
            let reach = self.dry_reach(h, home);
            let r = self.rand();
            let y = if home == 0 {
                -20.0 + (reach + 20.0) * r
            } else {
                LENGTH + 20.0 - (LENGTH + 20.0 - reach) * r.sqrt()
            };
            self.add(home, y);
            if let Some(w) = self.w.last_mut() {
                if self.rng.is_multiple_of(5) {
                    w.doing = Doing::Digging(1.0 + (self.rng % 40) as f64 * 0.1);
                }
            }
        }
    }

    /// How far out the ridge is dry from a shore (m along the road from Hoedong).
    fn dry_reach(&self, level: f64, home: u8) -> f64 {
        let step = 20.0;
        if home == 0 {
            let mut y = 0.0;
            while y < LENGTH && crest(y + step) > level + WADE {
                y += step;
            }
            y
        } else {
            let mut y = LENGTH;
            while y > 0.0 && crest(y - step) > level + WADE {
                y -= step;
            }
            y
        }
    }

    /// Someone comes down to a shore.
    pub fn add(&mut self, home: u8, y: f64) {
        if self.w.len() >= MOST {
            return;
        }
        let lat = (self.rand() - 0.5) * 2.0 * HALF_WIDTH * 0.8;
        let slow = 0.3 + 4.0 * self.rand();
        let pace = PACE * (0.7 + 0.6 * self.rand());
        let seed = (self.rand() * u32::MAX as f64) as u32;
        self.w.push(Walker {
            y,
            lat,
            home,
            doing: Doing::Walking,
            slow,
            pace,
            seed,
            seen: 0.0,
        });
    }

    /// The road as it would be at this tide: whoever is out stands where the sand is dry (a toy brought back
    /// at another hour of the tide).
    pub fn reset(&mut self, tide: &Tide) {
        self.w.clear();
        self.boats.clear();
        self.heard.clear();
        if !Walkers::turning(tide) {
            self.opening(tide);
        }
    }

    /// People sent out by a finger from a shore: they set out at once.
    pub fn send(&mut self, home: u8, n: usize, view: &crate::view::View) {
        for _ in 0..n {
            let y = if home == 0 { -30.0 } else { LENGTH + 30.0 };
            self.add(home, y);
            self.heard_set_out(view);
        }
    }

    fn heard_set_out(&mut self, view: &crate::view::View) {
        if let Some(w) = self.w.last() {
            if self.heard.len() < 64 {
                let (q, z) = view.project(w.at()).unwrap_or(([0.5, 0.5], 3000.0));
                self.heard.push(Heard::SetOut {
                    near: (120.0 / z).clamp(0.0, 1.0),
                    across: q[0],
                });
            }
        }
    }

    /// Whether the sea is coming back over the road: the time to go home.
    fn turning(tide: &Tide) -> bool {
        tide.rising() && tide.level() > SADDLE - 0.1
    }

    /// One step of `dt` seconds.
    pub fn run(&mut self, tide: &Tide, dt: f64, view: &crate::view::View) {
        let dt = dt.clamp(0.0, 0.1);
        let h = tide.level();
        let turning = Walkers::turning(tide);
        // the shores fill while the sea is going out or low
        if !turning {
            self.due[0] += dt * 1.3;
            self.due[1] += dt * 0.4;
        }
        for home in 0..2u8 {
            while self.due[home as usize] >= 1.0 {
                self.due[home as usize] -= 1.0;
                let y = if home == 0 { -30.0 } else { LENGTH + 30.0 };
                self.add(home, y);
                self.heard_set_out(view);
            }
        }
        let back = tide.on[1];
        for i in 0..self.w.len() {
            let mut w = self.w[i];
            w.seen = if turning { w.seen + dt } else { 0.0 };
            step(&mut w, h, turning && back, dt);
            if !back && w.depth(h) > STRANDED && w.doing != Doing::Returning {
                w.doing = Doing::Stranded;
            }
            self.w[i] = w;
        }
        // home, across, or taken off: gone
        self.w.retain(|w| (-40.0..=LENGTH + 40.0).contains(&w.y));
        self.boats_run(dt);
    }

    /// The boats: one comes for whoever is stranded nearest it, takes them off, and goes.
    fn boats_run(&mut self, dt: f64) {
        let stranded = self.w.iter().any(|w| w.doing == Doing::Stranded);
        if stranded && self.boats.len() < BOATS && self.boats.iter().all(|b| b.away) {
            let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
            let y = 900.0 + 900.0 * self.rand();
            self.boats.push(Boat {
                x: centre(y) + side * 500.0,
                y,
                away: false,
                heading: -side,
            });
        }
        let mut taken = 0;
        for b in self.boats.iter_mut() {
            let target = if b.away {
                None
            } else {
                self.w
                    .iter()
                    .filter(|w| w.doing == Doing::Stranded)
                    .map(|w| w.at())
                    .min_by(|a, c| dist(a, b).total_cmp(&dist(c, b)))
            };
            let speed = 22.0;
            match target {
                Some(p) => {
                    let (dx, dy) = (p[0] - b.x, p[1] - b.y);
                    let d = (dx * dx + dy * dy).sqrt().max(1e-6);
                    let s = (speed * dt).min(d);
                    b.x += dx / d * s;
                    b.y += dy / d * s;
                    b.heading = dx.signum();
                    if d < 25.0 {
                        let before = self.w.len();
                        let (bx, by) = (b.x, b.y);
                        self.w.retain(|w| {
                            w.doing != Doing::Stranded || {
                                let p = w.at();
                                (p[0] - bx).hypot(p[1] - by) > 30.0
                            }
                        });
                        taken += before - self.w.len();
                    }
                }
                None => {
                    b.away = true;
                    b.x += b.heading * speed * dt;
                }
            }
        }
        if taken > 0 && self.heard.len() < 64 {
            self.heard.push(Heard::Taken);
        }
        self.boats
            .retain(|b| (b.x - centre(b.y)).abs() < 900.0 && b.x.is_finite());
    }
}

impl Default for Walkers {
    fn default() -> Walkers {
        Walkers::new()
    }
}

fn dist(a: &[f64; 3], b: &Boat) -> f64 {
    (a[0] - b.x).hypot(a[1] - b.y)
}

/// One walker's step.
fn step(w: &mut Walker, level: f64, go_home: bool, dt: f64) {
    if go_home && w.seen > w.slow && w.doing != Doing::Returning {
        w.doing = Doing::Returning;
    }
    let out = w.out();
    match w.doing {
        Doing::Returning => {
            // the deeper the water, the slower the wade
            let drag = 1.0 / (1.0 + 4.0 * w.depth(level));
            w.y -= out * w.pace * 1.2 * drag * dt;
        }
        Doing::Waiting | Doing::Walking => {
            // each stops a few steps of their own short of the water
            let ahead = w.y + out * (12.0 + (w.seed % 60) as f64);
            let wet = level - crest(ahead) > WADE;
            if wet {
                w.doing = Doing::Waiting;
            } else {
                w.doing = Doing::Walking;
                w.y += out * w.pace * dt;
                // most go only so far, to the flats they dig: a few hundred metres to a kilometre or so
                let gone = if w.home == 0 { w.y } else { LENGTH - w.y };
                if gone > reach(w) {
                    w.doing = Doing::Digging(1.5 + (w.seed % 30) as f64 * 0.1);
                    return;
                }
                // now and then, a stop to dig at the edge of the road
                let r = hash(w.seed ^ (w.y as i64 as u32).wrapping_mul(2654435761)) % 4000;
                if r < 6 {
                    w.doing = Doing::Digging(2.0 + (w.seed % 50) as f64 * 0.08);
                }
            }
        }
        Doing::Digging(left) => {
            let left = left - dt;
            w.doing = if left <= 0.0 {
                Doing::Walking
            } else {
                Doing::Digging(left)
            };
        }
        Doing::Stranded => {}
    }
}

/// How far out (m) one person goes from their shore before they stop and dig.
fn reach(w: &Walker) -> f64 {
    200.0 + (hash(w.seed.wrapping_add(77)) >> 8) as f64 % 850.0
}

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::View;

    fn run(t: &mut Tide, p: &mut Walkers, s: f64) {
        let v = View::new(0.46);
        for _ in 0..(s * 60.0) as usize {
            t.run(1.0 / 60.0);
            p.run(t, 1.0 / 60.0, &v);
        }
    }

    #[test]
    fn they_go_out_on_the_dry_road_and_come_home_as_it_drowns() {
        let mut t = Tide::default();
        let mut p = Walkers::new();
        assert!(p.w.len() > 40);
        run(&mut t, &mut p, 16.0);
        let mid =
            p.w.iter()
                .filter(|w| (500.0..2300.0).contains(&w.y))
                .count();
        assert!(mid > 5, "{mid} in the middle");
        // past the low, as the sea comes back, nobody is left in the deep water
        run(&mut t, &mut p, 60.0);
        let h = t.level();
        assert!(p.w.iter().all(|w| w.depth(h) < 1.0));
        assert!(p.boats.is_empty());
    }

    #[test]
    fn without_turning_back_the_boats_take_people_off() {
        let mut t = Tide::default();
        let mut p = Walkers::new();
        t.on[1] = false;
        run(&mut t, &mut p, 40.0);
        let mut seen_boat = false;
        for _ in 0..40 {
            run(&mut t, &mut p, 1.0);
            seen_boat |= !p.boats.is_empty();
        }
        assert!(seen_boat);
        assert!(p.w.len() <= MOST && p.boats.len() <= BOATS);
    }
}
