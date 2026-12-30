//! The rounds: one pan of pay dirt a round, shaken and washed down until only the black sand and the
//! gold are left in the bottom, then the gold weighed on the scale on the rock and poured into a poke,
//! the buckskin bag gold dust was carried and spent in. Each round's poke stays on the rock beside its
//! weights, up to four, so a phone passed round the fire keeps every player's; each poke is branded with
//! its own tally (one stroke to four), so players are told apart without names.
//!
//! Left alone, an old hand pans by himself (`auto`), so the toy is never still; a shake, a tip or a touch
//! takes the pan from him at once.

use crate::pan::Pan;

/// Marks kept on the rock.
pub const MARKS: usize = 4;
/// A round's longest: a Mutoscope reel's minute, less the weighing.
pub const ROUND_S: f64 = 50.0;
/// The gold's weight each brass weight stands for (the pan's units).
const UNIT: f32 = 10.0;
/// How long the gold shows in the bottom (the tail), then the weighing, then the new scoop.
pub const TAIL_S: f64 = 3.2;
pub const FILL_S: f64 = 1.3;
/// The weighing: the gold's flight to the scale, a weight onto the other pan every `WEIGHT_S`, a look at
/// the level beam, and the pour into the poke.
pub const FLY_S: f64 = 1.8;
pub const WEIGHT_S: f64 = 0.2;
pub const POUR_S: f64 = 0.9;
/// The most weights a pan's gold can take (the scale's box holds no more).
pub const MOST_WEIGHTS: u32 = 24;

/// The weighing's times for `weights` weights: when the pour into the poke begins, and when it is done.
pub fn weigh_span(weights: u32) -> (f64, f64) {
    let balanced = FLY_S + WEIGHT_S * weights.min(MOST_WEIGHTS) as f64 + 0.9;
    let pour = balanced.max(3.4);
    (pour, pour + POUR_S)
}
/// A player's pan held level and still this long, much of its dirt gone, is done.
const PUT_DOWN_S: f64 = 6.0;
/// Left alone this long with a full pan, the old hand takes it up.
const IDLE_S: f64 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Panning since `t0`: by a player (`Some(brand)`) or the old hand (None).
    Panning {
        t0: f64,
        who: Option<u8>,
    },
    /// The gold showing in the bottom, then flying to the scale and weighed, then the new scoop going in.
    Tail {
        t0: f64,
        who: Option<u8>,
    },
    Weigh {
        t0: f64,
        who: Option<u8>,
    },
    Fill {
        t0: f64,
    },
    /// A full pan, waiting for its player.
    Waiting {
        t0: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub brand: u8,
    pub gold: f32,
    pub weights: u32,
}

/// What the person does to the pan this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub tilt: [f32; 2],
    pub shake: f32,
    /// They are moving it (a tip past the dead zone, a shake, a finger down).
    pub busy: bool,
}

/// What a frame of the round did, for the sound and the haptics.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told {
    pub nugget_seen: bool,
    pub weight_dropped: bool,
    pub poured: bool,
    pub scooped: bool,
    pub started: bool,
    /// the pan washed down: the gold shows in the bottom
    pub shown: bool,
}

pub struct Round {
    pub pan: Pan,
    pub stage: Stage,
    pub marks: Vec<Mark>,
    /// Rounds played by people (the next brand is this, mod 4).
    pub played: u32,
    /// The gold being weighed now, and its weights.
    pub weighing: Mark,
    /// The scoops shovelled so far (each a new pan's seed).
    scoops: u64,
    still_s: f64,
    /// How long the pan has been down to the black sand.
    bare_s: f64,
    /// How clean the pan being weighed was (`Pan::clean`): which of its gold went to the scale.
    pub clean: f32,
    nugget_seen: bool,
    last_weights: u32,
    pub told: Told,
}

impl Round {
    pub fn new(seed: u64) -> Round {
        Round {
            pan: Pan::new(seed),
            stage: Stage::Panning { t0: 0.0, who: None },
            marks: Vec::new(),
            played: 0,
            weighing: Mark {
                brand: 0,
                gold: 0.0,
                weights: 0,
            },
            scoops: seed,
            still_s: 0.0,
            bare_s: 0.0,
            clean: 1.0,
            nugget_seen: false,
            last_weights: 0,
            told: Told::default(),
        }
    }

    /// The old hand's own panning, `tau` seconds into his pan: a long shake to settle it, then tip and
    /// wash, shake again, until it is down to the black sand. No two washes alike: he works round the
    /// pan's lip, some washes long and some short, swirling it as he goes.
    fn auto(tau: f64, left: f32) -> ([f32; 2], f32) {
        if left < 0.05 {
            // down to the black sand: he holds it still to look
            return ([0.0, 0.0], 0.0);
        }
        if tau < 3.0 {
            return ([0.0, 0.0], 1.0);
        }
        // the washes, each its own length and lean, in turn round a little of the lip
        let mut c = tau - 3.0;
        let mut k = 0u32;
        let len = |k: u32| 3.4 + 1.3 * (((k as f64) * 2.39).sin() * 0.5 + 0.5);
        while c >= len(k) {
            c -= len(k);
            k += 1;
        }
        let wash = len(k) - 1.0;
        if c < wash {
            let s = (c / wash) as f32;
            let lean = (0.74 + 0.08 * ((k as f32) * 1.7).sin())
                * (std::f32::consts::PI * s).sin().max(0.0).powf(0.4);
            // which way he tips it: the far lip, a little to one side or the other each wash, and the
            // swirl of his hands within it
            let aim = -std::f32::consts::FRAC_PI_2
                + 0.38 * ((k as f32) * 2.1).sin()
                + 0.22 * ((tau * 1.3).sin() as f32);
            ([lean * aim.cos(), lean * aim.sin()], 0.0)
        } else {
            ([0.0, 0.0], 0.85)
        }
    }

    /// Time to `t`, the person's hands as given.
    pub fn step(&mut self, t: f64, dt: f64, hands: Hands) {
        self.told = Told::default();
        match self.stage {
            Stage::Panning { t0, who } => self.panning(t, dt, t0, who, hands),
            Stage::Tail { t0, who } => {
                self.tail(t - t0, dt);
                if t - t0 > TAIL_S {
                    self.pan.tailing = 0.0;
                    // only what the panner can see is picked out: an unwashed pan's gold is still in
                    // the dirt, and goes back to the creek with it
                    self.clean = self.pan.clean();
                    let gold = self.pan.gold_kept(self.clean);
                    let weights = ((gold / UNIT).round() as u32).min(MOST_WEIGHTS);
                    self.weighing = Mark {
                        brand: who.unwrap_or(0),
                        gold,
                        weights,
                    };
                    self.last_weights = 0;
                    self.stage = Stage::Weigh { t0: t, who };
                }
            }
            Stage::Weigh { t0, who } => {
                let n = self.weights_on(t - t0);
                if n > self.last_weights {
                    self.last_weights = n;
                    self.told.weight_dropped = true;
                }
                if t - t0 > weigh_span(self.weighing.weights).1 {
                    if who.is_some() {
                        self.marks.push(self.weighing);
                        if self.marks.len() > MARKS {
                            self.marks.remove(0);
                        }
                    }
                    self.told.poured = true;
                    self.scoops = self.scoops.wrapping_add(1);
                    self.pan.fill(self.scoops);
                    self.told.scooped = true;
                    self.nugget_seen = false;
                    self.stage = Stage::Fill { t0: t };
                }
            }
            Stage::Fill { t0 } => {
                self.settle(dt);
                if t - t0 > FILL_S {
                    self.stage = Stage::Waiting { t0: t };
                }
            }
            Stage::Waiting { t0 } => {
                self.settle(dt);
                if hands.busy {
                    self.begin(t, true);
                } else if t - t0 > IDLE_S {
                    self.begin(t, false);
                }
            }
        }
    }

    /// The weights on the scale's pan `s` seconds into the weighing: one by one, until it balances.
    pub fn weights_on(&self, s: f64) -> u32 {
        let k = ((s - FLY_S) / WEIGHT_S).floor().max(0.0) as u32;
        k.min(self.weighing.weights)
    }

    fn begin(&mut self, t: f64, person: bool) {
        let who = person.then(|| self.brand_next());
        if person {
            self.played += 1;
            self.told.started = true;
        }
        self.still_s = 0.0;
        self.bare_s = 0.0;
        self.stage = Stage::Panning { t0: t, who };
    }

    /// The brand the next player's poke will carry.
    pub fn brand_next(&self) -> u8 {
        (self.played % MARKS as u32) as u8
    }

    /// The tail, `s` seconds in: the pan tipped a little to the far side and a last swirl of clear water
    /// over the concentrate, so the black sand moves ahead and the gold shows behind it in the crease.
    fn tail(&mut self, s: f64, dt: f64) {
        let k = (s / 0.6).clamp(0.0, 1.0) as f32
            * (1.0 - ((s - TAIL_S + 0.5) / 0.5).clamp(0.0, 1.0) as f32);
        let sway = 0.08 * (s * 2.4).sin() as f32;
        self.pan.tilt = [sway * k, -0.32 * k];
        self.pan.shake = 0.0;
        self.pan.tailing = k;
        self.pan.run(dt as f32);
    }

    fn settle(&mut self, dt: f64) {
        self.pan.tilt = [0.0, 0.0];
        self.pan.shake = 0.0;
        self.pan.run(dt as f32);
    }

    fn panning(&mut self, t: f64, dt: f64, t0: f64, who: Option<u8>, hands: Hands) {
        let mut who = who;
        let mut t0 = t0;
        if who.is_none() && hands.busy {
            // the person takes the pan from the old hand, as it is
            who = Some(self.brand_next());
            self.played += 1;
            self.told.started = true;
            t0 = t;
            self.stage = Stage::Panning { t0, who };
        }
        let tau = t - t0;
        let (tilt, shake) = match who {
            Some(_) => (hands.tilt, hands.shake),
            None => Self::auto(tau, self.pan.light_left),
        };
        self.pan.tilt = tilt;
        self.pan.shake = shake;
        self.pan.run(dt as f32);
        if !self.nugget_seen
            && self
                .pan
                .grains
                .iter()
                .any(|g| g.here() && g.kind == crate::pan::Kind::Nugget && g.bare > 0.55)
        {
            self.nugget_seen = true;
            self.told.nugget_seen = true;
        }
        let steep = (tilt[0] * tilt[0] + tilt[1] * tilt[1]).sqrt();
        let calm = steep < 0.35 && shake < 0.3;
        self.still_s = if calm { self.still_s + dt } else { 0.0 };
        // a player who has stopped, the pan held level and still a while, is done with it too
        let left = who.is_some() && self.still_s > PUT_DOWN_S && self.pan.light_left < 0.7;
        // and down to the black sand and the gold, the pan is done however it is still being worked
        self.bare_s = if self.pan.light_left < 0.04 {
            self.bare_s + dt
        } else {
            0.0
        };
        let done = (self.pan.light_left < 0.06 && self.still_s > 0.8) || self.bare_s > 1.5 || left;
        if done || tau > ROUND_S {
            self.told.shown = true;
            self.stage = Stage::Tail { t0: t, who };
        }
    }

    /// The marks as text, to keep while the app is away.
    pub fn save(&self) -> String {
        let mut s = format!("{}", self.played);
        for m in &self.marks {
            s.push_str(&format!(" {}:{}:{}", m.brand, m.gold, m.weights));
        }
        s
    }

    /// Takes the marks back (whatever the text is: what doesn't read is left out).
    pub fn restore(&mut self, saved: &str) {
        let mut parts = saved.split_whitespace();
        let Some(played) = parts.next().and_then(|p| p.parse::<u32>().ok()) else {
            return;
        };
        let mut marks = Vec::new();
        for p in parts.take(MARKS) {
            let f: Vec<&str> = p.split(':').collect();
            if f.len() != 3 {
                continue;
            }
            let (Ok(b), Ok(g), Ok(w)) =
                (f[0].parse::<u8>(), f[1].parse::<f32>(), f[2].parse::<u32>())
            else {
                continue;
            };
            if g.is_finite() && (0.0..1e4).contains(&g) {
                marks.push(Mark {
                    brand: b % MARKS as u8,
                    gold: g,
                    weights: w.min(MOST_WEIGHTS),
                });
            }
        }
        self.played = played % 1_000_000;
        self.marks = marks;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_hand_finishes_a_pan_and_keeps_gold() {
        let mut r = Round::new(5);
        let mut t = 0.0;
        while t < 70.0 && matches!(r.stage, Stage::Panning { .. }) {
            r.step(t, 1.0 / 60.0, Hands::default());
            t += 1.0 / 60.0;
        }
        assert!(
            t < ROUND_S + 1.0,
            "never finished: light left {}",
            r.pan.light_left
        );
        assert!(r.pan.gold() > 20.0, "gold {}", r.pan.gold());
    }

    /// A person's round played out by `hands(tau)` from its start to its poke: the gold weighed.
    fn played(seed: u64, hands: impl Fn(f64) -> Hands) -> f32 {
        let mut r = Round::new(seed);
        r.stage = Stage::Waiting { t0: 0.0 };
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        let start = Hands {
            busy: true,
            ..Hands::default()
        };
        r.step(t, dt, start);
        let t0 = t;
        while t < 90.0 && r.marks.is_empty() {
            t += dt;
            r.step(t, dt, hands(t - t0));
        }
        assert_eq!(r.marks.len(), 1, "no poke");
        r.marks[0].gold
    }

    /// Shaken, then tipped away and shaken again in turn, as a panner does (`plans/shake.json`).
    fn careful(tau: f64) -> Hands {
        let busy = true;
        if tau < 3.5 {
            return Hands {
                tilt: [0.0; 2],
                shake: 1.0,
                busy,
            };
        }
        let c = (tau - 3.5) % 4.5;
        if c < 3.0 {
            Hands {
                tilt: [0.0, -0.6],
                shake: 0.0,
                busy,
            }
        } else {
            Hands {
                tilt: [0.0; 2],
                shake: 0.9,
                busy,
            }
        }
    }

    #[test]
    fn an_untouched_pan_keeps_its_gold_in_the_dirt_and_a_panned_one_gives_it_up() {
        for seed in [1u64, 2, 3, 4] {
            let full = Pan::new(seed).gold();
            let untouched = played(seed, |_| Hands::default());
            let panned = played(seed, careful);
            let rash = played(seed, |_| Hands {
                tilt: [0.0, -1.0],
                shake: 0.0,
                busy: true,
            });
            println!("seed {seed}: full {full:.0} untouched {untouched:.0} panned {panned:.0} rash {rash:.0}");
            assert!(untouched < 0.1 * full, "untouched {untouched} of {full}");
            assert!(panned > 0.5 * full, "panned {panned} of {full}");
            assert!(panned > 1.5 * rash, "panned {panned}, rash {rash}");
        }
    }

    #[test]
    fn a_restore_of_garbage_is_harmless() {
        let mut r = Round::new(1);
        r.restore("x 1:2");
        r.restore("3 9:NaN:1 1:5:200 2:4:2 a:b:c 1:1:1 0:0:0 3:3:3");
        assert!(r.marks.len() <= MARKS);
        assert!(r
            .marks
            .iter()
            .all(|m| m.brand < 4 && m.weights <= MOST_WEIGHTS));
    }
}

#[cfg(test)]
mod probe {
    use super::*;

    #[test]
    #[ignore = "a probe for tuning: prints the old hand's pan as it goes"]
    fn old_hand() {
        let mut r = Round::new(0x1896);
        let mut t = 0.0;
        let mut next = 0.0;
        while t < 60.0 {
            r.step(t, 1.0 / 30.0, Hands::default());
            if t >= next {
                let gold = r
                    .pan
                    .grains
                    .iter()
                    .filter(|g| g.here() && g.kind.gold())
                    .count();
                println!(
                    "{t:5.1} {:?} light {:.2} gold {gold} w {:.0} tilt {:?} shake {:.2}",
                    r.stage,
                    r.pan.light_left,
                    r.pan.gold(),
                    r.pan.tilt,
                    r.pan.shake
                );
                let top: Vec<_> = r
                    .pan
                    .grains
                    .iter()
                    .filter(|g| g.here() && g.kind == crate::pan::Kind::Sand)
                    .take(3)
                    .map(|g| (g.p, g.v, g.key, g.bare))
                    .collect();
                println!("   {top:?}");
                let gp: Vec<_> = r
                    .pan
                    .grains
                    .iter()
                    .filter(|g| g.here() && g.kind.gold())
                    .take(4)
                    .map(|g| (g.p, g.key))
                    .collect();
                println!("   gold {gp:?}");
                next += 1.0;
            }
            t += 1.0 / 30.0;
        }
    }
}
