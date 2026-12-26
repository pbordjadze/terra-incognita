//! Above the snow: snowy owls, which come to the plateau in lemming years, sit on a rock and drop on what
//! they hear moving under them; and in a lemming summer the long-tailed skuas that come to breed.

use crate::encode::W;
use crate::life::{Flight, Hole, Life, Owl, Skua, ROCK, STOREY};

/// Where an owl sits on its rock (blocks above the snow).
const PERCH: f32 = 2.0;
/// How high an owl hunts from.
const CRUISE: f32 = 16.0;

impl Life {
    /// A finger in the sky: the nearest owl drops there (on the lemming it hears nearest), or one comes in
    /// from the side to do it.
    pub fn call_owl(&mut self, x: f32) {
        let x = x.clamp(2.0, W as f32 - 3.0);
        // it hunts by ear: a lemming running near where the finger is, it goes for
        let heard = self
            .lemmings
            .iter()
            .map(|l| l.x)
            .filter(|lx| (lx - x).abs() < 24.0)
            .min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()));
        let x = heard.unwrap_or(x);
        let idle = self
            .owls
            .iter_mut()
            .filter(|o| matches!(o.state, Flight::Perched | Flight::Flying))
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()));
        if let Some(o) = idle {
            o.state = Flight::Flying;
            o.aim = x;
            o.timer = 0.0;
            return;
        }
        if self.owls.len() < 4 {
            let from = if x < W as f32 / 2.0 {
                W as f32 + 3.0
            } else {
                -3.0
            };
            self.owls.push(Owl {
                x: from,
                h: CRUISE,
                state: Flight::Flying,
                aim: x,
                timer: 0.0,
                called: true,
                wing: 0.0,
                carrying: false,
            });
        }
    }

    /// Keeps `n` owls on the plateau: the lemming years bring them, the lean years take them away.
    pub fn owls_for(&mut self, n: usize) {
        let resident = self.owls.iter().filter(|o| !o.called).count();
        if resident < n && self.rng.f() < 0.02 {
            self.owls.push(Owl {
                x: if self.rng.f() < 0.5 {
                    -3.0
                } else {
                    W as f32 + 3.0
                },
                h: CRUISE,
                state: Flight::Flying,
                aim: ROCK + 4.0 * resident as f32,
                timer: 0.0,
                called: false,
                wing: 0.0,
                carrying: false,
            });
        } else if resident > n {
            if let Some(o) = self.owls.iter_mut().find(|o| !o.called) {
                o.called = true;
                o.aim = -6.0;
                o.state = Flight::Flying;
            }
        }
    }

    /// How deep the lemming nearest below `x` is, in blocks under the snow's surface (`depth` the snow's).
    fn heard_below(&self, x: f32, depth: f32) -> Option<(usize, f32)> {
        self.lemmings
            .iter()
            .enumerate()
            .map(|(i, l)| (i, (l.x - x).abs(), depth - l.d * STOREY))
            .filter(|&(_, dx, _)| dx < 8.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _, under)| (i, under))
    }

    /// The owls this step; `depth` is the snow's (blocks).
    pub fn step_owls(&mut self, dt: f32, depth: f32) {
        for i in 0..self.owls.len() {
            let mut o = self.owls[i];
            o.timer += dt;
            o.wing += dt * if o.state == Flight::Perched { 0.0 } else { 3.2 };
            match o.state {
                Flight::Perched => {
                    o.h = PERCH;
                    // what it brought back is eaten on the rock
                    o.carrying &= o.timer < 3.0;
                    // a lemming running near the surface, heard
                    if o.timer > 6.0 && self.rng.f() < dt * 0.12 && !self.lemmings.is_empty() {
                        let k = (self.rng.f() * self.lemmings.len() as f32) as usize;
                        o.aim = self.lemmings[k.min(self.lemmings.len() - 1)].x;
                        o.state = Flight::Flying;
                        o.timer = 0.0;
                        self.heard.hoots += 1;
                    }
                }
                Flight::Flying => self.fly(&mut o, dt),
                Flight::Dropping => {
                    // a row at a time on the page: fast, but each step seen
                    o.h -= 12.0 * dt;
                    if o.h <= 0.0 {
                        o.h = -2.0f32.min(depth);
                        o.state = Flight::Down;
                        o.timer = 0.0;
                        self.heard.plunges += 1;
                        // where it went in, the snow keeps the mark
                        if self.holes.len() >= 8 {
                            self.holes.remove(0);
                        }
                        self.holes.push(Hole {
                            x: o.x,
                            depth: 3.0,
                            aim: 3.0,
                            age: 0.0,
                            held: false,
                        });
                        if let Some((k, under)) = self.heard_below(o.x, depth) {
                            if under < 12.0 || self.rng.f() < 0.6 {
                                self.lemmings.swap_remove(k);
                                self.heard.catches += 1;
                                self.taken += 1;
                                o.carrying = true;
                            }
                        }
                    }
                }
                Flight::Down => {
                    if o.timer > 1.8 {
                        // out of the hollow at once, so it is never lost in the white
                        o.state = Flight::Rising;
                        o.h = 3.0;
                    }
                }
                Flight::Rising => {
                    o.h += 9.0 * dt;
                    if o.h >= CRUISE {
                        o.state = Flight::Flying;
                        // with its catch it leaves the page; empty, a resident goes back to its rock
                        o.called |= o.carrying;
                        o.aim = if o.called { -6.0 } else { ROCK };
                        o.timer = 0.0;
                    }
                }
            }
            self.owls[i] = o;
        }
        self.owls.retain(|o| o.x > -5.0 && o.x < W as f32 + 5.0);
    }

    fn fly(&mut self, o: &mut Owl, dt: f32) {
        let dx = o.aim - o.x;
        o.x += dx.clamp(-16.0 * dt, 16.0 * dt);
        let home = !o.called && (o.aim - ROCK).abs() < 0.5;
        let want_h = if home && dx.abs() < 3.0 {
            PERCH
        } else {
            CRUISE
        };
        o.h += (want_h - o.h).clamp(-8.0 * dt, 8.0 * dt);
        if dx.abs() < 0.3 {
            if home {
                if (o.h - PERCH).abs() < 0.3 {
                    o.state = Flight::Perched;
                    o.timer = 0.0;
                }
            } else if o.aim > 0.0 && o.aim < W as f32 {
                o.state = Flight::Dropping;
            } else {
                o.x = -9.0;
            }
        }
    }

    /// The skuas: over the summer tundra in a lemming year, `n` of them, calling.
    pub fn step_skuas(&mut self, dt: f32, n: usize) {
        if self.skuas.len() < n && self.rng.f() < dt * 0.6 {
            let left = self.rng.f() < 0.5;
            self.skuas.push(Skua {
                x: if left { -3.0 } else { W as f32 + 3.0 },
                h: self.rng.range(8.0, 18.0),
                vx: if left { 9.0 } else { -9.0 },
                phase: self.rng.f() * 6.0,
            });
            self.heard.calls += 1;
        }
        let leaving = self.skuas.len() > n;
        for s in &mut self.skuas {
            s.phase += dt;
            s.x += s.vx * dt;
            s.h += (s.phase * 1.7).sin() * 3.0 * dt;
            if !leaving && (s.x < 4.0 && s.vx < 0.0 || s.x > W as f32 - 4.0 && s.vx > 0.0) {
                s.vx = -s.vx;
            }
        }
        if self.rng.f() < dt * 0.25 * self.skuas.len() as f32 {
            self.heard.calls += 1;
        }
        self.skuas.retain(|s| s.x > -6.0 && s.x < W as f32 + 6.0);
    }
}
