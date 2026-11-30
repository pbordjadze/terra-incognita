//! One trap and how it counts. Each lobe carries three trigger hairs; a touch that bends one fires an
//! action potential across the trap, and the calcium it leaves in the cells fades over about half a minute
//! (Suda et al. 2020). A second touch while enough is left crosses the threshold and the trap snaps shut in
//! a tenth to a third of a second (Forterre et al. 2005; Davis et al. 2019 measured 0.28 s for a first
//! closing, slower each time after). Shut loosely, its marginal teeth crossed, it keeps counting: a small
//! insect can slip out between the teeth (Darwin 1875); one that stays and struggles touches the hairs again,
//! and at about five touches in all the trap seals tight into a stomach and digests (Böhm et al. 2016). An
//! empty trap reopens after two or three days (Davis et al. 2019), a fed one after a week or more; a trap
//! that has closed a few times dies, and a new leaf grows from the rosette's heart.
//!
//! Days are compressed to seconds, as Smith's time-lapse compressed a flower's night into a minute; the
//! snap and the insects run at their own speed.

use crate::scene::{self, Frame, Leaf, V3};

/// Calcium a touch leaves (one unit) and the threshold two touches must cross: one touch never shuts the
/// trap; two within `WINDOW_S` do.
pub const THRESHOLD: f32 = 1.5;
/// About thirty seconds between the two touches (Böhm et al. 2016: "within about 30 s").
pub const WINDOW_S: f32 = 30.0;
/// The calcium's time constant: one unit decays to `THRESHOLD - 1` in `WINDOW_S`.
pub fn tau() -> f32 {
    WINDOW_S / (1.0 / (THRESHOLD - 1.0)).ln()
}
/// The touches in all that seal the trap to digest.
pub const SEAL_AT: u32 = 5;
/// Snap time by closing (Davis et al. 2019: 283, 383, 528, 772 ms).
pub const SNAP_S: [f32; 4] = [0.28, 0.38, 0.53, 0.77];
/// A trap dies after this many closings.
pub const LIFE: u32 = 4;
/// The open gape, each lobe's angle from the trap's midplane (radians).
pub const OPEN: f32 = 0.88;
/// Shut loosely (teeth crossed, a gap a small insect can pass).
pub const LOOSE: f32 = 0.10;

/// Seconds the compressed plant time takes: shut empty before it begins to reopen, the reopening, the
/// digestion, the sealing, a dead trap's withering and a new leaf's growth.
pub const EMPTY_WAIT_S: f32 = 7.0;
pub const REOPEN_S: f32 = 13.0;
pub const DIGEST_S: f32 = 38.0;
pub const SEAL_S: f32 = 2.5;
pub const WITHER_S: f32 = 9.0;
pub const GROW_S: f32 = 16.0;
/// How long a loosely shut trap waits for a struggle before it gives up on the catch.
pub const LOOSE_S: f32 = 5.0;

/// The trigger hairs on a lobe, as (s, ρ): along the midrib (−1..1) and out from it (0..1).
pub const HAIRS: [[f32; 2]; 3] = [[-0.36, 0.42], [0.34, 0.46], [0.0, 0.22]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Open,
    /// Snapping since `t0`.
    Snap {
        t0: f32,
    },
    /// Shut loosely since `t0`, the teeth crossed.
    Shut {
        t0: f32,
    },
    /// Sealing tight since `t0`, then digesting until `until`.
    Seal {
        t0: f32,
    },
    Digest {
        until: f32,
    },
    /// Reopening since `t0`, from the gape `from`.
    Reopen {
        t0: f32,
        from: f32,
    },
    /// Spent: withering since `t0`, then the new leaf growing since `t0 + WITHER_S`.
    Spent {
        t0: f32,
    },
}

/// What happened to a trap in a step, for the sound and the insects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A hair was touched: the touches now counted, and whether it was the trap's first since opening.
    Touch { count: u32 },
    /// The trap began to snap.
    Snap,
    /// Sealed to digest.
    Seal,
    /// Began to reopen (fed: a husk left).
    Reopen { fed: bool },
    /// Withered and began to grow anew.
    Spent,
}

pub struct Trap {
    pub leaf: Leaf,
    pub state: State,
    /// Calcium in the trap's cells (units of one touch).
    pub ca: f32,
    /// The hair last touched (lobe 0 or 1, hair 0..3), when, and the wave's reach (0..1.5) from it.
    pub hit: (usize, usize),
    pub hit_t: f32,
    /// Touches since the trap last opened.
    pub count: u32,
    /// Closings in its life.
    pub closings: u32,
    /// Each hair's bend (0 rest, 1 bent over), springing back.
    pub bend: [[f32; 3]; 2],
    /// The insect inside, if any (an index into the bugs), and whether the trap has fed this closing.
    pub prey: Option<usize>,
    pub fed: bool,
    /// The gape now (radians from the midplane), the lobes' cupping (−1 cupped shut … 1 open), the teeth's
    /// stand (0 crossed … 1 upright, sealed), how dead (0 green … 1 black), how grown (0 bud … 1 full).
    pub gape: f32,
    pub cup: f32,
    pub upright: f32,
    pub dead: f32,
    pub grown: f32,
}

impl Trap {
    pub fn new(leaf: Leaf) -> Trap {
        Trap {
            leaf,
            state: State::Open,
            ca: 0.0,
            hit: (0, 0),
            hit_t: -100.0,
            count: 0,
            closings: 0,
            bend: [[0.0; 3]; 2],
            prey: None,
            fed: false,
            gape: OPEN,
            cup: 1.0,
            upright: 0.0,
            dead: 0.0,
            grown: 1.0,
        }
    }

    pub fn frame(&self) -> Frame {
        self.leaf.frame()
    }

    pub fn is_open(&self) -> bool {
        matches!(self.state, State::Open)
    }

    /// Whether the trap is shut loosely enough that its prey can still struggle or slip out.
    pub fn is_loose(&self) -> bool {
        matches!(self.state, State::Shut { .. })
    }

    /// A hair is touched at `t`. `count_two`: the trap needs two touches (the rule's switch); `seal`: it
    /// seals at five. Returns what follows.
    pub fn touch(
        &mut self,
        lobe: usize,
        hair: usize,
        t: f32,
        count_two: bool,
        seal: bool,
    ) -> Vec<Event> {
        let mut ev = Vec::new();
        let bend = &mut self.bend[lobe.min(1)][hair.min(2)];
        match self.state {
            State::Open => {
                *bend = 1.0;
                self.ca += 1.0;
                self.count += 1;
                self.hit = (lobe, hair);
                self.hit_t = t;
                ev.push(Event::Touch { count: self.count });
                if self.ca >= THRESHOLD || !count_two {
                    self.state = State::Snap { t0: t };
                    self.closings += 1;
                    ev.push(Event::Snap);
                }
            }
            State::Snap { .. } | State::Shut { .. } => {
                // the prey (or a probe through the teeth) still bends the hairs inside
                *bend = 1.0;
                self.ca += 1.0;
                self.count += 1;
                self.hit = (lobe, hair);
                self.hit_t = t;
                ev.push(Event::Touch { count: self.count });
                if seal && self.count >= SEAL_AT && matches!(self.state, State::Shut { .. }) {
                    self.state = State::Seal { t0: t };
                    self.fed = self.prey.is_some();
                    ev.push(Event::Seal);
                }
            }
            _ => {}
        }
        ev
    }

    /// Time moves to `t` by `dt`. `has_prey`: an insect is still inside.
    pub fn step(&mut self, t: f32, dt: f32, seal: bool) -> Vec<Event> {
        let mut ev = Vec::new();
        self.ca *= (-dt / tau()).exp();
        for lobe in &mut self.bend {
            for b in lobe.iter_mut() {
                *b = (*b - dt / 0.35).max(0.0);
            }
        }
        match self.state {
            State::Open => {
                self.gape += (OPEN - self.gape) * (dt * 3.0).min(1.0);
                self.cup += (1.0 - self.cup) * (dt * 3.0).min(1.0);
                self.upright *= 1.0 - (dt * 2.0).min(1.0);
                if self.ca < 0.02 {
                    self.count = 0;
                }
            }
            State::Snap { t0 } => {
                let d = SNAP_S[(self.closings.max(1) as usize - 1).min(3)];
                let u = ((t - t0) / d).clamp(0.0, 1.0);
                let p = snap_curve(u);
                self.gape = OPEN + (LOOSE - OPEN) * p;
                self.cup = 1.0 - 2.0 * p;
                if u >= 1.0 {
                    self.state = State::Shut { t0: t };
                }
            }
            State::Shut { t0 } => self.step_shut(t, t0, seal, &mut ev),
            State::Seal { t0 } => {
                let u = ((t - t0) / SEAL_S).clamp(0.0, 1.0);
                self.gape = LOOSE * (1.0 - u);
                self.cup = -1.0 + 0.55 * u;
                self.upright = u;
                if u >= 1.0 {
                    self.state = State::Digest {
                        until: t + DIGEST_S,
                    };
                }
            }
            State::Digest { until } => {
                if t >= until {
                    if self.closings >= LIFE {
                        self.state = State::Spent { t0: t };
                        ev.push(Event::Spent);
                    } else {
                        self.state = State::Reopen {
                            t0: t,
                            from: self.gape,
                        };
                        ev.push(Event::Reopen { fed: true });
                    }
                }
            }
            State::Reopen { t0, from } => self.step_reopen(t, dt, t0, from, &mut ev),
            State::Spent { t0 } => self.step_spent(t, dt, t0),
        }
        ev
    }

    /// Shut loose: seal on enough touches with prey inside, or give up and reopen.
    fn step_shut(&mut self, t: f32, t0: f32, seal: bool, ev: &mut Vec<Event>) {
        self.gape = LOOSE;
        self.cup = -1.0;
        // the touches already enough (a probe tapping fast, or the rule's switch off)
        if seal && self.count >= SEAL_AT && self.prey.is_some() {
            self.state = State::Seal { t0: t };
            self.fed = true;
            ev.push(Event::Seal);
        } else if t - t0 > LOOSE_S + EMPTY_WAIT_S && self.prey.is_none() {
            self.state = State::Reopen {
                t0: t,
                from: self.gape,
            };
            ev.push(Event::Reopen { fed: false });
        } else if !seal && t - t0 > LOOSE_S + EMPTY_WAIT_S {
            // never sealing, the trap gives up its catch and opens again
            self.state = State::Reopen {
                t0: t,
                from: self.gape,
            };
            ev.push(Event::Reopen { fed: false });
        }
    }

    /// Reopening, which is growth.
    fn step_reopen(&mut self, t: f32, dt: f32, t0: f32, from: f32, ev: &mut Vec<Event>) {
        let u = ((t - t0) / REOPEN_S).clamp(0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        // reopening is growth, slow and even, the lobes flattening back before they part
        self.gape = from + (OPEN - from) * e;
        self.cup = -1.0 + 2.0 * e;
        self.upright *= 1.0 - (dt * 0.5).min(1.0);
        if u >= 1.0 {
            if self.closings >= LIFE {
                self.state = State::Spent { t0: t };
                ev.push(Event::Spent);
            } else {
                self.state = State::Open;
                self.count = 0;
                self.ca = 0.0;
                self.fed = false;
            }
        }
    }

    /// Spent: withering, then a new leaf from the heart.
    fn step_spent(&mut self, t: f32, dt: f32, t0: f32) {
        let a = t - t0;
        if a < WITHER_S {
            self.dead = (a / WITHER_S).min(1.0);
            self.gape *= 1.0 - (dt * 0.3).min(1.0);
        } else {
            // the new leaf: green from the bud, unfolding
            let g = ((a - WITHER_S) / GROW_S).clamp(0.0, 1.0);
            self.dead = 0.0;
            self.grown = g;
            self.gape = OPEN * g * g;
            self.cup = 1.0;
            self.upright = 0.0;
            if g >= 1.0 {
                self.state = State::Open;
                self.closings = 0;
                self.count = 0;
                self.ca = 0.0;
                self.fed = false;
                self.prey = None;
            }
        }
    }

    /// The count's wave over the lobes (in lobe widths from the touched hair; 0 none). Each touch sends it
    /// running out from the hair at about a lobe a second. Open, it covers as much as the calcium left
    /// (one touch, then fading over the half minute); at the snap it floods the trap; shut, it stands a step
    /// wider for every touch counted, and at the seal floods again, fading as the trap digests.
    pub fn wave(&self, t: f32) -> f32 {
        let run = ((t - self.hit_t) * 1.8).clamp(0.0, 3.0);
        let since = t - self.hit_t;
        let reach = match self.state {
            State::Open => 0.75 * self.ca,
            State::Snap { .. } => 3.0,
            State::Shut { t0 } if t - t0 < 0.8 => 3.0,
            State::Shut { .. } => 0.36 * self.count as f32,
            State::Seal { .. } => 3.0,
            State::Digest { until } => {
                let left = (until - t) / DIGEST_S;
                3.0 * ((left - 0.6) / 0.4).clamp(0.0, 1.0)
            }
            _ => 0.0,
        };
        if reach < 0.03 || since < 0.0 {
            return 0.0;
        }
        run.min(reach)
    }

    /// A point on lobe `lobe` (0: side −S, 1: +S) at (s, ρ), and its inner normal.
    pub fn lobe_point(&self, fr: &Frame, lobe: usize, s: f32, rho: f32) -> (V3, V3) {
        let sigma = if lobe == 0 { -1.0 } else { 1.0 };
        let l = self.leaf.length * (0.25 + 0.75 * self.grown);
        let w = self.leaf.width * (0.25 + 0.75 * self.grown);
        let th = self.gape;
        let d = scene::add(
            scene::mul(fr.u, th.cos()),
            scene::mul(fr.s, sigma * th.sin()),
        );
        let n_in = scene::sub(
            scene::mul(fr.u, th.sin()),
            scene::mul(fr.s, sigma * th.cos()),
        );
        let rmax = lobe_rim(s);
        let r = rho * rmax;
        let mid = scene::madd(fr.base, fr.x, 0.5 * l);
        let mut p = scene::madd(mid, fr.x, 0.5 * l * s);
        p = scene::madd(p, d, r * w);
        // cupping: open, the inner face bulges a little toward the other lobe and the rim flares out;
        // shut, it hollows into a cavity (the snap-buckling flips it)
        let bump = 4.0 * (1.0 - s * s) * rho * (1.0 - rho);
        let cup = self.cup;
        let bulge = if cup >= 0.0 { 0.10 * cup } else { 0.42 * cup };
        p = scene::madd(p, n_in, bulge * w * bump);
        let flare = 0.18 * cup.max(0.0) * rho.powi(4) * w;
        p = scene::madd(p, n_in, -flare);
        (p, n_in)
    }
}

/// The outline of a lobe: its half-width at s (−1..1), a fuller shape than an ellipse.
pub fn lobe_rim(s: f32) -> f32 {
    (1.0 - s.abs().powf(2.4)).max(0.0).powf(1.0 / 2.4)
}

/// Snap-buckling: the lobes hardly move while the strain builds, then flip through all at once.
pub fn snap_curve(u: f32) -> f32 {
    if u < 0.55 {
        0.12 * (u / 0.55).powi(2)
    } else {
        let v = (u - 0.55) / 0.45;
        0.12 + 0.88 * (v * v * (3.0 - 2.0 * v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trap() -> Trap {
        Trap::new(scene::leaves()[0])
    }

    #[test]
    fn one_touch_never_shuts_it() {
        let mut tr = trap();
        let ev = tr.touch(0, 0, 0.0, true, true);
        assert_eq!(ev, vec![Event::Touch { count: 1 }]);
        for i in 0..600 {
            tr.step(i as f32 * 0.1, 0.1, true);
        }
        assert!(tr.is_open());
    }

    #[test]
    fn two_touches_within_the_window_snap_it_and_later_ones_do_not() {
        let mut tr = trap();
        tr.touch(0, 0, 0.0, true, true);
        let mut t = 0.0;
        while t < WINDOW_S - 1.0 {
            t += 0.1;
            tr.step(t, 0.1, true);
        }
        let ev = tr.touch(1, 2, t, true, true);
        assert!(ev.contains(&Event::Snap), "{ev:?}");

        let mut late = trap();
        late.touch(0, 0, 0.0, true, true);
        let mut t = 0.0;
        while t < WINDOW_S + 2.0 {
            t += 0.1;
            late.step(t, 0.1, true);
        }
        let ev = late.touch(1, 2, t, true, true);
        assert!(!ev.contains(&Event::Snap), "{ev:?}");
    }

    #[test]
    fn it_snaps_in_a_third_of_a_second_and_seals_at_five() {
        let mut tr = trap();
        tr.touch(0, 0, 0.0, true, true);
        tr.touch(0, 1, 1.0, true, true);
        tr.prey = Some(0);
        let mut t = 1.0;
        for _ in 0..4 {
            t += 0.1;
            tr.step(t, 0.1, true);
        }
        assert!(tr.is_loose(), "{:?}", tr.state);
        tr.touch(0, 2, t, true, true);
        tr.touch(1, 0, t + 1.0, true, true);
        let ev = tr.touch(1, 1, t + 2.0, true, true);
        assert!(ev.contains(&Event::Seal), "{ev:?}");
    }

    #[test]
    fn an_empty_trap_reopens() {
        let mut tr = trap();
        tr.touch(0, 0, 0.0, true, true);
        tr.touch(0, 1, 1.0, true, true);
        let mut t = 1.0;
        while t < 1.0 + LOOSE_S + EMPTY_WAIT_S + REOPEN_S + 2.0 {
            t += 0.1;
            tr.step(t, 0.1, true);
        }
        assert!(tr.is_open(), "{:?}", tr.state);
        assert_eq!(tr.closings, 1);
    }
}
