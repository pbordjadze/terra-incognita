//! The wolves: they come out of the birch woods at dusk (the Hustai foundation: "Mostly the wolves will
//! strike in the early morning or at dusk"; harems near the woods are attacked more), circle the harem,
//! feint at it, and look for a foal outside the ring. A foal alone is run down; a stallion's charge
//! drives a wolf off, and after a few charges the pack gives up and goes back into the trees. A finger
//! held on the ground is a wolf too.

use crate::herd::{add, dist, len, mul, norm, sub, Event, Herd, Horse, Kind, PATROL_R, RING_R, V};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WState {
    Off,
    /// trotting in from the woods
    Enter,
    /// round the herd, out of the stallion's reach
    Circle,
    /// a feint at the ring and back
    Probe,
    /// running at a foal (index)
    Rush(usize),
    /// driving a cut-out foal away (index)
    Chase(usize),
    /// run off by the stallion
    Flee,
    /// back to the woods
    Leave,
    /// under a finger
    Finger,
}

impl WState {
    /// A wolf the horses must answer.
    pub fn hunting(self) -> bool {
        matches!(
            self,
            WState::Enter
                | WState::Circle
                | WState::Probe
                | WState::Rush(_)
                | WState::Chase(_)
                | WState::Finger
        )
    }
}

#[derive(Clone, Debug)]
pub struct Wolf {
    pub p: V,
    pub v: V,
    pub head: f64,
    pub phase: f64,
    pub speed: f64,
    pub state: WState,
    /// seconds in this state
    pub t: f64,
    /// its way round the herd (+1 or -1) and how far out it circles
    pub turn: f64,
    pub orbit: f64,
    /// how many times the stallion has run it off this raid
    pub fear: u32,
    pub seed: u32,
}

impl Wolf {
    fn new(seed: u32) -> Wolf {
        Wolf {
            p: [0.0, 60.0],
            v: [0.0, 0.0],
            head: -std::f64::consts::FRAC_PI_2,
            phase: seed as f64 * 0.31,
            speed: 0.0,
            state: WState::Off,
            t: 0.0,
            turn: 1.0,
            orbit: 8.0,
            fear: 0,
            seed,
        }
    }
}

/// The woods' edge (z, m), where the wolves come from and go back to.
pub const WOODS: f64 = 30.0;
/// Across the set, where the woods are (m).
pub const WOODS_X: f64 = -9.0;
/// Wild wolves at most (the finger's is one more).
pub const WILD: usize = 4;
/// The finger's wolf.
pub const FINGER: usize = WILD;

#[derive(Clone, Debug)]
pub struct Pack {
    pub wolves: Vec<Wolf>,
    /// when the next raid comes out of the woods, and how long this one has gone on
    pub next: f64,
    pub raid: f64,
    /// where a finger holds the ground (its wolf follows it)
    pub finger: Option<V>,
}

impl Default for Pack {
    /// An empty pack (allocates nothing): what is left behind while the pack runs.
    fn default() -> Self {
        Pack {
            wolves: Vec::new(),
            next: 0.0,
            raid: 0.0,
            finger: None,
        }
    }
}

impl Pack {
    pub fn new() -> Pack {
        Pack {
            wolves: (0..=WILD).map(|i| Wolf::new(70 + i as u32)).collect(),
            next: 0.0,
            raid: 0.0,
            finger: None,
        }
    }

    pub fn nearest(&self, p: V) -> Option<(V, f64)> {
        self.wolves
            .iter()
            .filter(|w| w.state.hunting())
            .map(|w| (w.p, dist(w.p, p)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn nearest_hunter(&self, c: V) -> Option<(usize, f64)> {
        self.wolves
            .iter()
            .enumerate()
            .filter(|(_, w)| w.state.hunting())
            .map(|(i, w)| (i, dist(w.p, c)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn out(&self) -> usize {
        self.wolves
            .iter()
            .take(WILD)
            .filter(|w| w.state != WState::Off)
            .count()
    }

    /// Sends wolves out of the woods: `n` more, from about `x` along its edge.
    pub fn raid(&mut self, herd_t: f64, n: usize, x: f64, rng: &mut crate::herd::Rng) -> u8 {
        // the woods stand in a fold of the hills, left of the herd: the pack comes out of them
        let x = x.clamp(WOODS_X - 4.0, WOODS_X + 4.0);
        let mut sent = 0u8;
        for w in self.wolves.iter_mut().take(WILD) {
            if sent as usize >= n {
                break;
            }
            if w.state != WState::Off {
                continue;
            }
            w.p = [x + rng.signed() * 2.5, WOODS + rng.range(0.0, 3.0)];
            w.v = [0.0, -2.0];
            w.state = WState::Enter;
            w.t = 0.0;
            w.fear = 0;
            w.turn = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            w.orbit = rng.range(PATROL_R + 1.5, PATROL_R + 2.8);
            sent += 1;
        }
        if sent > 0 && self.raid <= 0.0 {
            self.raid = 1e-3;
        }
        let _ = herd_t;
        sent
    }

    /// One step: each wolf's mind, then its legs.
    pub fn run(&mut self, herd: &mut Herd, dt: f64) {
        self.schedule(herd, dt);
        for i in 0..self.wolves.len() {
            self.think(i, herd, dt);
        }
        for i in 0..self.wolves.len() {
            self.stride(i, herd, dt);
            self.shoulder(i, herd);
        }
    }

    /// A wolf can't walk through a horse: it is pushed out of any it is in.
    fn shoulder(&mut self, i: usize, herd: &Herd) {
        let w = &mut self.wolves[i];
        if w.state == WState::Off {
            return;
        }
        // the closed ring is a wall: no wolf gets in among the foals
        if herd.on[crate::herd::RING] && herd.alarm > 0.6 {
            let d = sub(w.p, herd.c);
            let l = len(d);
            let wall = RING_R + 1.0;
            if l < wall {
                let out = if l > 1e-6 {
                    mul(d, 1.0 / l)
                } else {
                    [0.0, -1.0]
                };
                w.p = add(herd.c, mul(out, wall));
            }
        }
        for h in herd.horses.iter().filter(|h| h.here()) {
            let room = if h.kind == Kind::Foal { 0.75 } else { 1.15 };
            let d = sub(w.p, h.p);
            let l = len(d);
            if l < room && l > 1e-6 {
                w.p = add(h.p, mul(d, room / l));
            }
        }
    }

    fn schedule(&mut self, herd: &mut Herd, dt: f64) {
        let out = self.out();
        if out == 0 {
            self.raid = 0.0;
            if herd.t >= self.next {
                let n = 2 + usize::from(herd.rng.unit() < 0.5);
                let x = WOODS_X + herd.rng.signed() * 3.0;
                let sent = self.raid(herd.t, n, x, &mut herd.rng);
                herd.events.push(Event::Howl { voices: sent });
            }
        } else {
            self.raid += dt;
            if self.raid > 0.0 && out > 0 {
                self.next = herd.t + herd.rng.range(9.0, 14.0);
            }
        }
    }

    fn think(&mut self, i: usize, herd: &mut Herd, dt: f64) {
        let c = herd.c;
        let w = &mut self.wolves[i];
        w.t += dt;
        if i == FINGER {
            return self.fingered(herd, dt);
        }
        // a long raid, or too many charges: back to the woods
        let tired = self.raid > 22.0 || w.fear >= 2;
        let (aim, speed) = match w.state {
            WState::Off | WState::Finger => return,
            WState::Enter => {
                if dist(w.p, c) < w.orbit + 2.0 {
                    w.state = WState::Circle;
                    w.t = 0.0;
                }
                (c, 3.4)
            }
            WState::Circle => {
                if tired {
                    w.state = WState::Leave;
                }
                let lone = lone_foal(herd, w.p);
                let d = sub(w.p, c);
                let a = d[1].atan2(d[0]) + w.turn * 0.35;
                // round them, but kept toward the camera's long axis (the screen is tall)
                let aim = add(c, [a.cos() * w.orbit * 0.72, a.sin() * w.orbit * 1.15]);
                if let Some(f) = lone {
                    w.state = WState::Rush(f);
                    w.t = 0.0;
                } else if w.t > 4.0 + (w.seed % 3) as f64 {
                    w.state = WState::Probe;
                    w.t = 0.0;
                    let pan = herd.pan(w.p);
                    herd.events.push(Event::Yip { pan });
                }
                (aim, 2.6)
            }
            WState::Probe => {
                // in toward the ring's edge, then out again
                if w.t > 1.6 || dist(w.p, c) < RING_R + 2.0 {
                    w.state = WState::Circle;
                    w.t = 0.0;
                }
                (c, 5.5)
            }
            WState::Rush(f) => return self.rush(i, f, herd, dt),
            WState::Chase(f) => return self.chase(i, f, herd, dt),
            WState::Flee => {
                let s = herd.horses[0].p;
                if w.t > 1.8 {
                    w.state = if tired { WState::Leave } else { WState::Circle };
                    w.orbit += 1.0;
                    w.t = 0.0;
                }
                (add(w.p, mul(norm(sub(w.p, s)), 8.0)), 8.0)
            }
            WState::Leave => {
                if w.p[1] > WOODS + 6.0 {
                    w.state = WState::Off;
                }
                ([w.p[0], WOODS + 10.0], 3.2)
            }
        };
        self.go(i, aim, speed, dt);
        self.charged(i, herd);
    }

    /// The stallion reaching a wolf runs it off.
    fn charged(&mut self, i: usize, herd: &mut Herd) {
        let s = &herd.horses[0];
        let w = &mut self.wolves[i];
        if s.here() && herd.on[crate::herd::CHARGE] && w.state.hunting() && dist(s.p, w.p) < 1.7 {
            w.state = WState::Flee;
            w.t = 0.0;
            w.fear += 1;
            let pan = herd.pan(w.p);
            herd.events.push(Event::Squeal { pan });
            herd.events.push(Event::Strike { pan });
            let s = &mut herd.horses[0];
            s.charge = None;
            s.rear = 0.0;
        }
    }

    fn rush(&mut self, i: usize, f: usize, herd: &mut Herd, dt: f64) {
        let (fp, fv, gone) = {
            let foal = &herd.horses[f];
            (foal.p, foal.v, !foal.here() || foal.chased.is_some())
        };
        let w = &mut self.wolves[i];
        if gone || w.t > 4.0 {
            w.state = WState::Circle;
            w.t = 0.0;
        } else if dist(w.p, fp) < 1.0 {
            w.state = WState::Chase(f);
            w.t = 0.0;
            herd.horses[f].chased = Some(i);
            let pan = herd.pan(fp);
            herd.events.push(Event::Whinny { pan, high: true });
        }
        let aim = add(fp, mul(fv, 0.4));
        self.go(i, aim, 8.6, dt);
        self.charged(i, herd);
    }

    fn chase(&mut self, i: usize, f: usize, herd: &mut Herd, dt: f64) {
        let foal = &herd.horses[f];
        let w = &mut self.wolves[i];
        if !foal.here() || foal.chased != Some(i) {
            w.state = WState::Leave;
            return;
        }
        if dist(foal.p, herd.c) > 26.0 {
            // out of sight, into the grass: the foal is gone
            herd.take(f);
            self.wolves[i].state = WState::Leave;
            return;
        }
        let aim = add(foal.p, mul(sub(foal.p, w.p), -0.3));
        self.go(i, aim, 6.6, dt);
    }

    fn fingered(&mut self, herd: &mut Herd, dt: f64) {
        let w = &mut self.wolves[FINGER];
        match (self.finger, w.state) {
            (Some(p), WState::Off) | (Some(p), WState::Leave) => {
                if w.state == WState::Off {
                    // it comes up out of the grass where the finger is
                    w.p = p;
                    w.v = [0.0, 0.0];
                }
                w.state = WState::Finger;
                w.t = 0.0;
                herd.events.push(Event::Growl { pan: herd.pan(p) });
            }
            (Some(p), WState::Finger) => {
                let sp = (dist(w.p, p) * 3.0).min(9.0);
                self.go(FINGER, p, sp, dt);
            }
            (None, WState::Finger) => {
                w.state = WState::Leave;
            }
            (None, WState::Leave) => {
                if w.p[1] > WOODS + 6.0 || w.t > 8.0 {
                    w.state = WState::Off;
                }
                let aim = [w.p[0], WOODS + 10.0];
                self.go(FINGER, aim, 5.0, dt);
            }
            (_, WState::Flee) => {
                if w.t > 1.2 {
                    w.state = if self.finger.is_some() {
                        WState::Finger
                    } else {
                        WState::Leave
                    };
                }
                let wp = w.p;
                let away = norm(sub(wp, herd.horses[0].p));
                self.go(FINGER, add(wp, mul(away, 6.0)), 8.0, dt);
            }
            _ => {}
        }
        self.charged(FINGER, herd);
    }

    fn go(&mut self, i: usize, aim: V, speed: f64, dt: f64) {
        let w = &mut self.wolves[i];
        let to = sub(aim, w.p);
        let want = mul(norm(to), speed.min(len(to) * 2.0));
        let dv = sub(want, w.v);
        let k = (10.0 * dt / len(dv).max(1e-9)).min(1.0);
        w.v = add(w.v, mul(dv, k));
        w.p = add(w.p, mul(w.v, dt));
        // keep it on the set
        w.p[0] = w.p[0].clamp(-30.0, 30.0);
        w.p[1] = w.p[1].clamp(-14.0, WOODS + 12.0);
        let sp = len(w.v);
        if sp > 0.3 {
            let g = w.v[1].atan2(w.v[0]);
            let mut dh = (g - w.head).rem_euclid(std::f64::consts::TAU);
            if dh > std::f64::consts::PI {
                dh -= std::f64::consts::TAU;
            }
            w.head += dh.clamp(-6.0 * dt, 6.0 * dt);
        }
    }

    fn stride(&mut self, i: usize, herd: &mut Herd, dt: f64) {
        let w = &mut self.wolves[i];
        if w.state == WState::Off {
            w.speed = 0.0;
            return;
        }
        let sp = len(w.v);
        w.speed += (sp - w.speed) * (1.0 - (-dt / 0.2).exp());
        let before = w.phase;
        if w.speed > 0.1 {
            w.phase += (0.8 + 0.22 * w.speed).min(2.6) * dt;
        }
        if (before * 2.0).floor() != (w.phase * 2.0).floor() && w.speed > 2.0 {
            let (p, v) = (w.p, (w.speed / 12.0) as f32);
            herd.events.push(Event::Hoof {
                vel: v,
                pan: herd.pan(p),
                near: herd.near(p),
                wolf: true,
            });
        }
    }
}

/// A foal the wolves can get at: outside the ring with no mare beside it.
fn lone_foal(herd: &Herd, from: V) -> Option<usize> {
    let ring = herd.on[crate::herd::RING] && herd.alarm > 0.6;
    herd.horses
        .iter()
        .enumerate()
        .filter(|(_, f)| f.kind == Kind::Foal && f.here() && f.chased.is_none())
        .filter(|(_, f)| dist(f.p, from) < 12.0)
        .filter(|(_, f)| {
            let outside = dist(f.p, herd.c) > RING_R + 0.9;
            let guarded = herd
                .horses
                .iter()
                .filter(|m: &&Horse| m.kind != Kind::Foal && m.here())
                .any(|m| dist(m.p, f.p) < 1.4);
            if ring {
                outside && !guarded
            } else {
                !guarded || outside && herd.alarm < 0.6
            }
        })
        .map(|(i, _)| i)
        .next()
}
