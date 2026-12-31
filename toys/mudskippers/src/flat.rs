//! The mudflat at low tide: two male mudskippers, neighbours, each in his own mud-walled pan with his burrow
//! at the back of it, and the wall they share between them. A male holds his patch by display: he coils his
//! body sideways and springs off his tail into the air, fins up. When both are up at once it is a stand-off,
//! and the higher leap keeps the ground: the wall goes back toward the lower one's burrow. One who springs
//! late, after his neighbour is already up, springs in a hurry and lower. A full leap with no one to answer
//! it claims a little; a hop claims nothing. A coil held too long gives out (the bent body can't be held),
//! and wastes it. A leap in the air dries him (out of the water he breathes through wet skin and gill
//! chambers), so leap after leap goes lower until he rests on the wet mud. The tide comes back in over the
//! flat and ends the round: whoever holds more of it then wins it; held even, the next ground gained wins,
//! as the water laps round them. A male whose wall is pushed back to his own burrow has lost it already.
//!
//! Places are in duel units: `s` along the line between the players, -1 at seat 0's edge and +1 at seat 1's,
//! the shared wall at `wall`; across is `x`, from seat 0's left. Heights (`z`) are how far a leap lifts the
//! fish off the mud as a share of the most it can.

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "The tide comes in",
    "Leaping tires them",
    "Higher keeps the patch",
];
pub const TIDE: usize = 0;
pub const TIRE: usize = 1;
pub const HIGHER: usize = 2;

/// Where each burrow is (|s|), and how far to the side of his patch it is dug (|x|, to its holder's left, so
/// that he displays beside it and never over it); how close the wall may come to it before he is driven home.
pub const BURROW: f64 = 0.62;
pub const BURROW_X: f64 = 0.22;
const HOME: f64 = 0.16;
/// The wall's reach either side of the middle.
pub const WALL_MAX: f64 = BURROW - HOME;
/// How far behind the wall a fish sits to display at it, and the farthest back he sits (|s|): pushed back to
/// his burrow he is still on his own patch, his tail clear of his edge.
pub const BEHIND: f64 = 0.24;
const SIT_MAX: f64 = 0.6;
/// Where a fish sits across his patch when he is out (x, to his own right of the middle).
const REST_X: f64 = 0.06;
/// A round's tide, from the last of the ebb to the flat covered (s).
pub const TIDE_S: f64 = 19.0;
/// A coil held this long gives the highest leap (s).
pub const COIL_FULL: f64 = 0.85;
/// A coil held longer than this gives out (s).
pub const COIL_GIVE: f64 = 1.5;
/// Leaps closer than this share of height are a stand-off held: no one gives ground.
const EVEN: f64 = 0.04;
/// How much of his height a late spring loses for each second his neighbour has already been up.
const LATE: f64 = 0.6;
/// The least leap that claims ground unanswered, and what a full one claims.
const LONE_MIN: f64 = 0.45;
const LONE: f64 = 0.05;
/// After the tide is in, how long the stand-off may go on before the wetter is given it (s).
pub const SUDDEN_S: f64 = 8.0;
/// The tide's height when it is in: lapping round the two of them, the flat's middle still out.
pub const TIDE_IN: f64 = 0.86;
/// The least lead that counts at the tide.
const LEAD: f64 = 0.01;

/// What a fish is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// On the mud, propped on his pectoral fins.
    Sit,
    /// Body bent sideways, ready to spring: since `for_s` seconds.
    Coil { for_s: f64 },
    /// In the air, `t` seconds into a leap of height `h` lasting `dur`.
    Air { t: f64, h: f64, dur: f64, met: bool },
    /// Down his burrow (driven home, or the tide in).
    Home,
}

#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub act: Act,
    /// How wet he is still (1 fresh; a leap dries him, rest wets him again).
    pub breath: f64,
    /// Where across the flat he sits (x), wandering a little.
    pub x: f64,
    /// How hard he was shoved back by the higher leap in a stand-off (1 the moment of it, easing off).
    pub cowed: f64,
    /// Fins held up whatever he is doing: the round's winner, displaying.
    pub proud: bool,
    /// Fins raised (0..1) and mouth agape (0..1), for the drawing and the sound.
    pub fin: f64,
    pub gape: f64,
    /// How far up the burrow he is (0 out on the mud, 1 down it).
    pub down: f64,
    /// How much he has displayed this round (the heights of his leaps, added up).
    pub shown: f64,
    /// The stand-off just won: the dalang presses his figure to the cloth, sharp (1 the moment, easing off).
    pub press: f64,
    /// A coil that gave out: he sags (1 the moment, easing off).
    pub sag: f64,
}

impl Fish {
    fn new(x: f64) -> Fish {
        Fish {
            act: Act::Sit,
            breath: 1.0,
            x,
            cowed: 0.0,
            proud: false,
            fin: 0.3,
            gape: 0.0,
            down: 0.0,
            press: 0.0,
            sag: 0.0,
            shown: 0.0,
        }
    }

    /// His lift off the mud now (0..1).
    pub fn z(&self) -> f64 {
        match self.act {
            Act::Air { t, h, dur, .. } => {
                let u = (t / dur).clamp(0.0, 1.0);
                h * 4.0 * u * (1.0 - u)
            }
            _ => 0.0,
        }
    }

    /// How far he is bent for the spring (0..1).
    pub fn coil(&self) -> f64 {
        match self.act {
            Act::Coil { for_s } => (for_s / COIL_FULL).min(1.0),
            Act::Air { t, dur, .. } => (1.0 - t / (0.25 * dur)).max(0.0) * 0.6,
            _ => 0.0,
        }
    }

    /// How far forward of his place he is (duel units, toward the wall): a leap carries him up to it.
    pub fn forward(&self) -> f64 {
        match self.act {
            Act::Air { t, h, dur, .. } => {
                let u = (t / dur).clamp(0.0, 1.0);
                (0.1 + 0.16 * h) * (std::f64::consts::PI * u).sin()
            }
            _ => 0.0,
        }
    }

    pub fn airborne(&self) -> bool {
        matches!(self.act, Act::Air { .. })
    }
}

/// What happened on the flat, for the sound and the haptics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A fish began to coil.
    Coil(usize),
    /// A fish sprang, this high.
    Leap(usize, f64),
    /// A fish came down on the mud.
    Land(usize, f64),
    /// Both up at once: the higher (none when even) and by how much.
    Clash(Option<usize>, f64),
    /// A fish went down his burrow.
    Home(usize),
    /// A fish's coil gave out, held too long.
    GaveOut(usize),
}

/// How a round came out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// This seat's neighbour was driven back to his burrow.
    Driven(usize),
    /// The tide came in: this seat held more of the flat, or won the stand-off after it (None: even to the
    /// last).
    Tide(Option<usize>),
}

#[derive(Clone, Debug)]
pub struct Flat {
    pub fish: [Fish; 2],
    /// The shared wall (s), and where it is going.
    pub wall: f64,
    wall_to: f64,
    /// The tide over the flat (0 out, 1 the flat covered).
    pub tide: f64,
    pub on: [bool; 3],
    /// Whether the round is being played (the tide comes in only then and on the practice).
    pub running: bool,
    /// Seconds since the tide came in (0 before): the stand-off goes on until one gains.
    pub sudden: f64,
    pub events: Vec<Event>,
    t: f64,
}

impl Default for Flat {
    fn default() -> Flat {
        Flat::new()
    }
}

/// A smoothstep from 0 to 1 over x in 0..1.
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The side of the wall each seat's fish is on: -1 for seat 0 (s below the wall), +1 for seat 1.
pub fn side(i: usize) -> f64 {
    if i == 0 {
        -1.0
    } else {
        1.0
    }
}

impl Flat {
    pub fn new() -> Flat {
        Flat {
            fish: [Fish::new(-0.08), Fish::new(0.08)],
            wall: 0.0,
            wall_to: 0.0,
            tide: 0.0,
            on: [true; 3],
            running: true,
            sudden: 0.0,
            events: Vec::with_capacity(16),
            t: 0.0,
        }
    }

    /// A new round: the ebb, the wall in the middle, both out on the mud.
    pub fn reset(&mut self) {
        self.wall_to = 0.0;
        self.sudden = 0.0;
        for f in &mut self.fish {
            f.act = Act::Sit;
            f.breath = 1.0;
            f.cowed = 0.0;
            f.proud = false;
            f.press = 0.0;
            f.sag = 0.0;
            f.shown = 0.0;
        }
    }

    /// Whether the tide is in and the stand-off goes on until one gains.
    pub fn sudden_death(&self) -> bool {
        self.sudden > 0.0
    }

    /// Where fish `i` sits now (s): behind the wall on his side, shoved back for a moment when he loses a
    /// stand-off.
    pub fn place(&self, i: usize) -> f64 {
        let f = &self.fish[i];
        let home = side(i) * BURROW;
        let sit = (self.wall + side(i) * BEHIND).clamp(-SIT_MAX, SIT_MAX);
        // shoved back by the higher leap: thrown at once toward his own edge, well clear of the wall, and
        // brought back
        let shove = if f.cowed > 0.0 {
            let u = 1.0 - f.cowed;
            0.28 * smooth(u / 0.12) * (1.0 - smooth((u - 0.45) / 0.55))
        } else {
            0.0
        };
        let sit = (sit + side(i) * shove).clamp(-SIT_MAX - 0.14, SIT_MAX + 0.14);
        // (down the burrow, he is at it)
        sit + (home - sit) * f.down - side(i) * f.forward()
    }

    /// A finger came down for fish `i`: he coils (only from the mud).
    pub fn coil(&mut self, i: usize) {
        let f = &mut self.fish[i.min(1)];
        if f.act == Act::Sit && f.down < 0.3 {
            f.act = Act::Coil { for_s: 0.0 };
            self.events.push(Event::Coil(i.min(1)));
        }
    }

    /// The finger lifted: he springs, as high as the coil and his wetness allow.
    pub fn spring(&mut self, i: usize) {
        let i = i.min(1);
        let tire = self.on[TIRE];
        // springing after his neighbour is already up, he springs in a hurry, and lower
        let lag = match self.fish[1 - i].act {
            Act::Air { t, met: false, .. } if self.on[HIGHER] => t,
            _ => 0.0,
        };
        let f = &mut self.fish[i];
        if let Act::Coil { for_s } = f.act {
            let c = (for_s / COIL_FULL).min(1.0);
            let wet = if tire { 0.3 + 0.7 * f.breath } else { 1.0 };
            let h = (0.22 + 0.78 * c) * wet * (1.0 - (LATE * lag).min(0.7));
            let dur = 0.42 + 0.5 * h;
            f.act = Act::Air {
                t: 0.0,
                h,
                dur,
                met: false,
            };
            if tire {
                f.breath = (f.breath - 0.14 - 0.36 * h).max(0.0);
            }
            f.shown += h;
            self.events.push(Event::Leap(i, h));
        }
    }

    /// Both down their burrows (the tide in, or the round's end).
    pub fn go_home(&mut self, i: usize) {
        let f = &mut self.fish[i.min(1)];
        if f.act != Act::Home {
            f.act = Act::Home;
            self.events.push(Event::Home(i.min(1)));
        }
    }

    /// The clock moves on `dt` seconds; a round's end, if it came.
    pub fn step(&mut self, dt: f64) -> Option<End> {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        for i in 0..2 {
            self.step_fish(i, dt);
        }
        self.clash();
        // the wall goes where the displays put it, as a mud wall is rebuilt: not at once
        self.wall += (self.wall_to - self.wall) * (1.0 - (-dt / 0.35).exp());
        if self.running && self.on[TIDE] {
            self.tide = (self.tide + dt / TIDE_S).min(1.0);
            if self.tide >= 1.0 {
                self.sudden += dt;
            }
        } else if !self.running {
            // between rounds the tide goes back out
            self.tide = (self.tide - dt / 2.5).max(0.0);
        } else {
            // with the tide held, it laps at the flat's edges and never comes over
            let lap = 0.3 + 0.07 * (self.t * 0.9).sin();
            self.tide += (lap - self.tide) * (1.0 - (-dt / 1.2).exp());
        }
        if !self.running {
            return None;
        }
        for i in 0..2 {
            if (self.wall_to - side(i) * BURROW).abs() <= HOME + 1e-9 {
                return Some(End::Driven(i));
            }
        }
        if self.on[TIDE] && self.tide >= 1.0 {
            // the tide in: whoever holds more has it; held even, the next ground gained, and at the last the
            // one who displayed more this round
            let lead = if self.wall_to > LEAD {
                Some(0)
            } else if self.wall_to < -LEAD {
                Some(1)
            } else if self.sudden < SUDDEN_S {
                return None;
            } else {
                let d = self.fish[0].shown - self.fish[1].shown;
                (d.abs() > 1e-6).then_some(if d > 0.0 { 0 } else { 1 })
            };
            return Some(End::Tide(lead));
        }
        None
    }

    fn step_fish(&mut self, i: usize, dt: f64) {
        let f = &mut self.fish[i];
        let mut landed = None;
        match &mut f.act {
            Act::Sit => {
                f.breath = (f.breath + dt * 0.32).min(1.0);
                f.down = (f.down - dt * 2.0).max(0.0);
            }
            Act::Coil { for_s } => {
                // held past the full coil, it stays full a while; held too long, it gives out
                *for_s += dt;
                if *for_s > COIL_GIVE {
                    f.act = Act::Sit;
                    f.sag = 1.0;
                    self.events.push(Event::GaveOut(i));
                }
            }
            Act::Air { t, h, dur, met } => {
                *t += dt;
                if *t >= *dur {
                    landed = Some((*h, *met));
                }
            }
            Act::Home => {
                f.down = (f.down + dt * 1.6).min(1.0);
                f.breath = (f.breath + dt * 0.5).min(1.0);
            }
        }
        if let Some((h, met)) = landed {
            f.act = Act::Sit;
            self.events.push(Event::Land(i, h));
            // a full leap no one answered claims a little as it comes down; a hop claims nothing
            // (the tide in, any leap does)
            if !met && (h >= LONE_MIN || self.sudden > 0.0) {
                self.push(i, LONE * h);
            }
        }
        let f = &mut self.fish[i];
        let up = f.sag < 0.3 && (f.proud || matches!(f.act, Act::Air { .. } | Act::Coil { .. }));
        f.fin += ((if up { 1.0 } else { 0.25 }) - f.fin) * (1.0 - (-dt / 0.12).exp());
        let gape = if f.z() > 0.25 { 1.0 } else { 0.0 };
        f.gape += (gape - f.gape) * (1.0 - (-dt / 0.08).exp());
        f.cowed = (f.cowed - dt * 1.4).max(0.0);
        f.press = (f.press - dt * 0.8).max(0.0);
        f.sag = (f.sag - dt * 1.2).max(0.0);
        // he shuffles along the wall a little on his fins, and goes across to his burrow to go down it
        let w =
            (self.t * 0.31 + i as f64 * 2.1).sin() * 0.04 + (self.t * 0.13 + i as f64).sin() * 0.03;
        let rest = -side(i) * REST_X + w;
        let to = rest + (side(i) * BURROW_X - rest) * f.down.min(1.0).sqrt();
        let tau = if f.act == Act::Home { 0.25 } else { 1.5 };
        f.x += (to - f.x) * (1.0 - (-dt / tau).exp());
    }

    /// A stand-off: the moment both are up, the higher keeps the ground. A leap that comes down unanswered
    /// claims a little.
    fn clash(&mut self) {
        let [a, b] = self.fish;
        if let (
            Act::Air {
                h: ha,
                met: ma,
                t: ta,
                dur: da,
            },
            Act::Air {
                h: hb,
                met: mb,
                t: tb,
                dur: db,
            },
        ) = (a.act, b.act)
        {
            if ma || mb {
                return;
            }
            // judged once both are plainly up (the later a little way into his leap), or as the earlier comes
            // down, so the moment shows them both in the air
            let (later, ldur, earlier, edur) = if ta < tb {
                (ta, da, tb, db)
            } else {
                (tb, db, ta, da)
            };
            if later < 0.28 * ldur && edur - earlier > 0.06 {
                return;
            }
            let diff = ha - hb;
            // (the tide in, any difference tells)
            let even = if self.sudden > 0.0 { 1e-9 } else { EVEN };
            let winner = if self.on[HIGHER] {
                if diff.abs() < even {
                    None
                } else if diff > 0.0 {
                    Some(0)
                } else {
                    Some(1)
                }
            } else if (ta - tb).abs() < 0.03 {
                None
            } else if ta > tb {
                // with height not counting, the one up first takes it
                Some(0)
            } else {
                Some(1)
            };
            for f in &mut self.fish {
                if let Act::Air { met, .. } = &mut f.act {
                    *met = true;
                }
            }
            if let Some(w) = winner {
                let step = if self.on[HIGHER] {
                    0.1 + 0.5 * diff.abs()
                } else {
                    0.12
                };
                self.push(w, step);
                // the lower is shoved back out of the air: he falls from where he was
                self.fish[w].press = 1.0;
                let l = &mut self.fish[1 - w];
                l.cowed = 1.0;
                if let Act::Air { t, dur, .. } = &mut l.act {
                    if *t < 0.5 * *dur {
                        *t = *dur - *t;
                    }
                }
            }
            self.events.push(Event::Clash(winner, diff.abs()));
        }
    }

    /// Fish `w`'s display puts the wall back toward his neighbour's burrow by `step`.
    fn push(&mut self, w: usize, step: f64) {
        self.wall_to = (self.wall_to - side(w) * step).clamp(-WALL_MAX, WALL_MAX);
    }

    /// The wall as a save keeps it (and where it is going).
    pub fn wall_to(&self) -> f64 {
        self.wall_to
    }

    pub fn set_wall(&mut self, w: f64) {
        let w = if w.is_finite() {
            w.clamp(-WALL_MAX, WALL_MAX)
        } else {
            0.0
        };
        self.wall = w;
        self.wall_to = w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(f: &mut Flat, s: f64) -> Option<End> {
        let mut out = None;
        for _ in 0..(s * 60.0) as usize {
            out = out.or(f.step(1.0 / 60.0));
        }
        out
    }

    #[test]
    fn the_higher_leap_keeps_the_ground() {
        let mut f = Flat::new();
        f.coil(0);
        run(&mut f, 0.6);
        f.coil(1);
        run(&mut f, 0.2);
        f.spring(0);
        run(&mut f, 0.1);
        f.spring(1);
        run(&mut f, 1.5);
        assert!(
            f.wall > 0.1,
            "seat 0 held the longer coil and pushed: {}",
            f.wall
        );
        assert!(f
            .events
            .iter()
            .any(|e| matches!(e, Event::Clash(Some(0), _))));
    }

    #[test]
    fn driven_home_ends_the_round() {
        let mut f = Flat::new();
        f.on[TIDE] = false;
        let mut end = None;
        for _ in 0..40 {
            f.coil(0);
            end = end.or(run(&mut f, COIL_FULL * 0.7));
            f.coil(1);
            end = end.or(run(&mut f, COIL_FULL * 0.3));
            f.spring(0);
            end = end.or(run(&mut f, 0.1));
            f.spring(1);
            end = end.or(run(&mut f, 2.6));
            if end.is_some() {
                break;
            }
        }
        assert_eq!(end, Some(End::Driven(1)));
    }

    #[test]
    fn the_tide_ends_it_with_the_holder() {
        let mut f = Flat::new();
        for _ in 0..2 {
            f.coil(0);
            run(&mut f, 0.5);
            f.spring(0);
            run(&mut f, 1.5);
        }
        let end = run(&mut f, TIDE_S);
        assert_eq!(end, Some(End::Tide(Some(0))));
    }

    #[test]
    fn leaping_tires_them() {
        let mut f = Flat::new();
        let mut hs = Vec::new();
        for _ in 0..6 {
            f.coil(0);
            run(&mut f, COIL_FULL);
            f.spring(0);
            if let Act::Air { h, .. } = f.fish[0].act {
                hs.push(h);
            }
            run(&mut f, 1.0);
        }
        assert!(hs[5] < hs[0] * 0.8, "{hs:?}");
    }

    #[test]
    fn a_coil_held_too_long_gives_out() {
        let mut f = Flat::new();
        f.coil(0);
        run(&mut f, COIL_GIVE + 0.1);
        f.spring(0);
        assert_eq!(f.fish[0].act, Act::Sit);
        assert!(f.events.iter().any(|e| matches!(e, Event::GaveOut(0))));
    }

    #[test]
    fn a_late_spring_is_lower() {
        let mut f = Flat::new();
        f.coil(0);
        f.coil(1);
        run(&mut f, COIL_FULL);
        f.spring(0);
        run(&mut f, 0.25);
        f.spring(1);
        let h = |k: usize| match f.fish[k].act {
            Act::Air { h, .. } => h,
            _ => 0.0,
        };
        assert!(h(1) < h(0) * 0.9, "{} {}", h(0), h(1));
        run(&mut f, 1.5);
        assert!(f.wall > 0.05, "the earlier, higher one gained: {}", f.wall);
    }

    #[test]
    fn held_even_at_the_tide_the_next_gain_wins() {
        let mut f = Flat::new();
        assert_eq!(
            run(&mut f, TIDE_S + 0.5),
            None,
            "even at the tide: it goes on"
        );
        assert!(f.sudden_death());
        // any leap now claims
        f.coil(1);
        run(&mut f, 0.1);
        f.spring(1);
        assert_eq!(run(&mut f, 1.0), Some(End::Tide(Some(1))));
    }
}
