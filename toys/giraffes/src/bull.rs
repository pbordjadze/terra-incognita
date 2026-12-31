//! One bull: its neck's state, its stagger and its walk, and how it fights when no person steers it
//! (`Mind`). The fight between two (`duel.rs`) moves them and decides the blows.

use crate::duel::{Geom, BACK, ENOUGH, FORE, HEAD_BACK, HEAD_FORE, MARGIN, MEANT};

/// A swing still this fast (radians a second) at the end of its reach met nothing: the neck is carried
/// over for `OVER_S` seconds, open and unbraced.
const MISS_OM: f64 = 1.2;
const OVER_S: f64 = 0.7;
/// A weak bull (the seat no one has played): seconds it watches between swings (least, and up to this much
/// more), how readily it sees a swing coming, how far back it winds up (of the most).
const WEAK_WATCH: (f64, f64) = (1.2, 1.6);
const WEAK_SEES: f64 = 0.05;
const WEAK_DEPTH: f64 = 0.4;
/// and how far over it swings (a short swing, a slower arc)
const WEAK_SWING: f64 = 0.39;
/// A neck held out over the middle tires: seconds it can hold there before it is spent and sags back, and
/// how far it tires down again before it can reach out again.
const HOLD_S: f64 = 1.6;
const RESTED_S: f64 = 0.6;
/// Held out: past this angle toward (radians).
const OUT: f64 = 0.18;

/// Who steers a bull: a person's finger, the bull itself fighting well (before the first touch, when the
/// two show how it goes), or the bull itself fighting as a beginner would (a seat no one has played this
/// match: one person alone can beat it with effort).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mind {
    Person,
    Strong,
    Weak,
}

/// What a bull does when no one holds its half.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    /// leaning away to wind up (or to dodge)
    Lean,
    /// the swing
    Swing,
    /// back to upright, watching
    Watch,
}

#[derive(Clone, Debug)]
pub struct Bull {
    /// the neck's angle and its speed (radians, radians a second; + toward the other bull)
    pub th: f64,
    pub om: f64,
    /// where it aims its neck
    pub aim: f64,
    /// the stagger a blow gives it, across its frame (points) and its speed
    pub sway: f64,
    pub(crate) sway_v: f64,
    /// blows taken this round (a good blow is one)
    pub hurt: f64,
    /// walking: how far it has walked off (units of its drawing; 0 home, < 0 walked away), where it is going,
    /// and its stride's phase
    pub walk: f64,
    pub walk_to: f64,
    pub stride: f64,
    /// a blow's or a clash's seconds of grace before its head can land again
    pub(crate) cool: f64,
    /// the head knocked askew by a blow taken (radians, springing back) and its speed; seconds left dazed
    /// (its eye shut)
    pub jolt: f64,
    pub(crate) jolt_v: f64,
    pub daze: f64,
    /// the round won: it stands tall, its neck upright
    pub tall: bool,
    /// how long its neck has been held out (seconds, resting down when it isn't), and whether it is spent
    /// (sagging back until rested)
    pub tired: f64,
    pub spent: bool,
    /// seconds left carried over by a swing that missed (open, unbraced)
    pub over: f64,
    /// a weak bull's swing this time is a wild one
    pub(crate) wild: bool,
    /// seconds it has been leaning away (meaning to): a fresh lean dodges, one held is a wind-up, open
    pub leant: f64,
    /// seconds this round its head has pushed on the other's neck (necking's "clinging, pushing")
    pub pushed: f64,
    /// the finger steering it
    pub finger: Option<u64>,
    plan: Plan,
    plan_left: f64,
    /// how many steps of its guitar's run it has swung through (the sound's), and its last step
    pub step: i32,
    seed: u32,
}

impl Bull {
    /// How long it has leant away, and how tired its neck is from being held out over the middle: once
    /// spent it sags back upright until it has rested.
    pub(crate) fn tire(&mut self, dt: f64) {
        if self.aim < -0.1 {
            self.leant = (self.leant + dt).min(60.0);
        } else {
            self.leant = 0.0;
        }
        if self.th > OUT && !self.gone() {
            self.tired += dt;
        } else {
            self.tired = (self.tired - 0.8 * dt).max(0.0);
        }
        if self.tired > HOLD_S {
            self.spent = true;
        } else if self.tired < RESTED_S {
            self.spent = false;
        }
    }

    /// The head's whole drawing kept on the board, however the bull staggers or leans; a swing still fast
    /// at the end of its reach met nothing, and carries the neck over, open.
    pub(crate) fn keep_on_board(&mut self, g: &Geom) {
        let wx = g.px + self.sway + self.walk * g.unit;
        let lo = ((MARGIN + HEAD_BACK * g.unit - wx) / g.neck)
            .clamp(-1.0, 1.0)
            .asin();
        let hi = ((g.across - MARGIN - HEAD_FORE * g.unit - wx) / g.neck)
            .clamp(-1.0, 1.0)
            .asin()
            .max(lo);
        if self.th < lo {
            self.th = lo;
            self.om = self.om.max(0.0);
        } else if self.th > hi {
            if self.om > MISS_OM && self.aim >= MEANT {
                self.over = OVER_S;
            }
            self.th = hi;
            self.om = self.om.min(0.0);
        }
    }

    pub(crate) fn new(seed: u32) -> Bull {
        Bull {
            th: 0.0,
            om: 0.0,
            aim: 0.0,
            sway: 0.0,
            sway_v: 0.0,
            hurt: 0.0,
            walk: 0.0,
            walk_to: 0.0,
            stride: 0.0,
            cool: 0.0,
            jolt: 0.0,
            jolt_v: 0.0,
            daze: 0.0,
            tall: false,
            tired: 0.0,
            spent: false,
            pushed: 0.0,
            leant: 0.0,
            over: 0.0,
            wild: false,
            finger: None,
            plan: Plan::Watch,
            plan_left: 0.5 + (seed % 7) as f64 * 0.1,
            step: 0,
            seed,
        }
    }

    /// A bull as the toy opens, already fighting: one leaning back to wind up, the other's swing coming in.
    pub(crate) fn opening(seed: u32, swinging: bool) -> Bull {
        let mut b = Bull::new(seed);
        if swinging {
            (b.th, b.om, b.plan, b.plan_left) = (-0.2, 2.5, Plan::Swing, 0.3);
        } else {
            (b.th, b.plan, b.plan_left) = (-0.3, Plan::Lean, 0.5);
        }
        b
    }

    pub(crate) fn rand(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f64 / u32::MAX as f64
    }

    /// The withers in its own frame (points), staggered and walked.
    pub fn withers(&self, g: &Geom) -> [f64; 2] {
        let sag = (self.hurt / ENOUGH).clamp(0.0, 1.0) * 0.025 * g.unit;
        [g.px + self.sway + self.walk * g.unit, g.py - sag]
    }

    /// The head (the ossicones' end of the neck) in its own frame.
    pub fn head(&self, g: &Geom) -> [f64; 2] {
        let w = self.withers(g);
        [w[0] + g.neck * self.th.sin(), w[1] + g.neck * self.th.cos()]
    }

    /// Whether it is out of the fight (walking off, or away).
    pub fn gone(&self) -> bool {
        self.walk_to < -0.01 || self.walk < -0.05
    }

    /// Pressed against the other's neck: when it next thinks, it leans away to part.
    pub(crate) fn part(&mut self) {
        if self.plan != Plan::Lean {
            self.plan = Plan::Lean;
            self.plan_left = 0.3 + self.rand() * 0.35;
        }
    }

    /// Its own aim when no one holds its half: lean away and wind up, swing, watch; and dodge a swing it
    /// sees coming (`threat`: the other bull's head moving at it, 0..1).
    /// A weak bull watches longer between swings, winds up less and seldom sees a swing coming.
    /// `open`: the other bull's neck is spent, sagging back: a chance to swing.
    pub(crate) fn think(&mut self, dt: f64, (threat, open): (f64, bool), dodge: bool, weak: bool) {
        let (watch, see, depth) = if weak {
            ([WEAK_WATCH.0, WEAK_WATCH.1], WEAK_SEES, WEAK_DEPTH)
        } else {
            ([0.35, 0.9], 0.5, 0.9)
        };
        self.plan_left -= dt;
        if open && self.plan == Plan::Watch {
            self.plan_left = self.plan_left.min(0.25);
        }
        if dodge && threat > 0.55 && self.plan != Plan::Lean && self.rand() < see * dt * 10.0 {
            self.plan = Plan::Lean;
            self.plan_left = 0.35 + self.rand() * 0.4;
        }
        if self.plan_left <= 0.0 {
            let r = self.rand();
            (self.plan, self.plan_left) = match self.plan {
                Plan::Watch => (Plan::Lean, 0.45 + r * 0.7),
                Plan::Lean => {
                    // a weak bull swings wild half the time, over the other's neck, and is left open
                    self.wild = weak && r < 0.0;
                    (Plan::Swing, 0.38)
                }
                Plan::Swing => (Plan::Watch, watch[0] + r * watch[1]),
            };
        }
        self.aim = match self.plan {
            Plan::Lean => {
                if dodge {
                    BACK * depth
                } else {
                    0.0
                }
            }
            Plan::Swing => {
                if weak && !self.wild {
                    WEAK_SWING
                } else {
                    FORE
                }
            }
            Plan::Watch => 0.06,
        };
    }
}
