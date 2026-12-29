//! The run and a ride down it. The Cresta Run is 1,212 m of natural ice from Top, under the leaning tower
//! of St Moritz, to the finish at Cresta, falling 157 m at between 1 in 2.8 and 1 in 8.7 (the SMTC). Its ten
//! named corners come in the order riders give them (Church Leap, Curzon, Brabazon, Junction, Rise,
//! Battledore, Shuttlecock, Stream, Bledisloe Straight, Bulpetts, Scylla, Charybdis, the two bridges,
//! Cresta Leap, the finish uphill); where each lies, how far it turns and how high its bank stands are
//! drawn to fit (SOURCES.md), the totals real.
//!
//! The rider lies head first on a skeleton toboggan. A lean steers (a rider steers by the body's
//! alignment); the rakes on the boots drag on the ice, a weak brake. In a bend the rider is carried up the
//! outside bank until the bank's slope holds the turn (tan of its angle = v²/(gR)); the banks are low and
//! saucer-like, so a rider too fast for one bangs its lip. Shuttlecock, the long left-hand bank, has no wall
//! beyond its lip: whoever is too fast there flies out into the snow and hay, its safety valve.

/// The run's length from Top to the finish line (m), and the uphill past it where riders stop.
pub const LENGTH: f64 = 1212.0;
pub const END: f64 = LENGTH + 90.0;
/// Samples a metre along the run.
const PER_M: f64 = 2.0;
/// Half the ice floor's width between the banks (m).
pub const FLOOR: f64 = 0.42;
/// The banks on a straight (m).
const LOW_BANK: f64 = 0.5;
const G: f64 = 9.81;
/// Steel on ice (the runners' knives), and the air: a prone rider and toboggan, 30 + 80 kg.
const MU: f64 = 0.0075;
const DRAG: f64 = 1.0e-3;
/// How hard a full lean pushes the toboggan across the run, and how quickly the knives kill a slide
/// across it (m/s², 1/s).
const STEER: f64 = 8.5;
const BITE: f64 = 5.5;
/// The rakes dragged at full (m/s²), at and above `RAKE_V` (m/s): they "wouldn't stop me". Slower, their
/// spikes bite less, so a rider raking hard on the gentlest slope still slides on at about 9 m/s.
const RAKE: f64 = 2.6;
const RAKE_V: f64 = 22.0;

/// The corners in order (`at` and `len` in m from Top, `turn` in degrees, + left): drawn to the real order
/// and the real totals (SOURCES.md says which is which).
pub const CORNERS: [(&str, f64, f64, f64, f64); 9] = [
    ("Curzon", 228.0, 38.0, -38.0, 0.95),
    ("Brabazon", 300.0, 40.0, 44.0, 1.0),
    ("Rise", 468.0, 40.0, -52.0, 1.3),
    ("Battledore", 540.0, 36.0, -64.0, 1.4),
    ("Shuttlecock", 604.0, 58.0, 165.0, 1.8),
    ("Stream", 720.0, 40.0, -66.0, 1.2),
    ("Bulpetts", 838.0, 30.0, 82.0, 1.45),
    ("Scylla", 968.0, 32.0, -40.0, 1.0),
    ("Charybdis", 1012.0, 30.0, 46.0, 1.0),
];
/// How many of `CORNERS` are bends.
pub const BENDS: usize = 9;
/// The bend riders fly out of, and about the fastest it holds on a good line, 40 m before it (m/s,
/// `examples/tune.rs cock`: 18 holds, 19 flies out). Off Junction a rider who doesn't rake comes in at
/// about 19.5.
pub const SHUTTLECOCK: usize = 4;
pub const SHUTTLECOCK_HOLDS: f64 = 18.5;
/// The leaps: where the ice drops away steeply (m from Top, length).
pub const LEAPS: [(f64, f64); 2] = [(138.0, 22.0), (1128.0, 26.0)];
/// The two bridges over the run near the bottom, and Junction, the lower start (m from Top).
pub const BRIDGES: [f64; 2] = [1062.0, 1092.0];
pub const JUNCTION: f64 = 400.0;
/// Where a ride starts: Junction, as every rider's first rides do (only experienced riders qualify for Top).
pub const START: f64 = JUNCTION;

/// The run sampled every half metre: its line on the ground, its height, its bends and banks.
pub struct Course {
    /// the centre line: east, north, up (m), its heading (radians, anticlockwise from north) and curvature
    /// (1/m, + turning left)
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub heading: Vec<f64>,
    pub kappa: Vec<f64>,
    /// the banks' heights, left and right (m)
    pub bank: Vec<[f64; 2]>,
    /// the slope's sine, + downhill
    pub fall: Vec<f64>,
    /// the rules, as the switches leave them (`RULES`)
    pub on: [bool; 3],
}

/// The rules the run keeps, as the sheet's switches name them.
pub const RULES: [&str; 3] = [
    "Banks hold the turn",
    "The air holds you back",
    "Shuttlecock throws the fast out",
];

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The gradient (drop per metre along) at `s`: 1 in 8.7 at its gentlest, 1 in 2.8 at the leaps, steeper
/// off the start and down the long straight to Scylla, so that it falls 157 m in all; uphill past the finish.
pub fn gradient(s: f64) -> f64 {
    if s > LENGTH {
        return -0.22 * smooth(LENGTH, LENGTH + 20.0, s);
    }
    let mut g = 1.0 / 8.7;
    // pushing off from Top
    g += (0.2 - 1.0 / 8.7) * (1.0 - smooth(15.0, 35.0, s));
    for (at, len) in LEAPS {
        g += (1.0 / 2.8 - 1.0 / 8.7)
            * smooth(at - 4.0, at, s)
            * (1.0 - smooth(at + len, at + len + 4.0, s));
    }
    // Junction Straight, steep off the lower start
    g += (1.0 / 5.0 - 1.0 / 8.7) * smooth(404.0, 412.0, s) * (1.0 - smooth(462.0, 472.0, s));
    g
}

impl Course {
    pub fn new() -> Course {
        let n = (END * PER_M) as usize + 2;
        let ds = 1.0 / PER_M;
        let mut c = Course {
            x: Vec::with_capacity(n),
            y: Vec::with_capacity(n),
            z: Vec::with_capacity(n),
            heading: Vec::with_capacity(n),
            kappa: Vec::with_capacity(n),
            bank: Vec::with_capacity(n),
            fall: Vec::with_capacity(n),
            on: [true; 3],
        };
        // north-east down the valley toward Cresta and Celerina
        let (mut x, mut y, mut z, mut h) = (0.0, 0.0, 0.0, -0.75f64);
        for i in 0..n {
            let s = i as f64 * ds;
            let mut k = 0.0;
            let mut bank = [LOW_BANK, LOW_BANK];
            for &(_, at, len, turn, high) in CORNERS.iter().take(BENDS) {
                let u = (s - at) / len;
                if (0.0..1.0).contains(&u) {
                    // into the bend and out of it over a fifth of its length each, steady between
                    let w = smooth(0.0, 0.2, u) * (1.0 - smooth(0.8, 1.0, u));
                    k += turn.to_radians() / len / 0.8 * w;
                }
                // the outside bank rises before the bend and stays up through it
                let up = smooth(at - 16.0, at + 4.0, s)
                    * (1.0 - smooth(at + len - 2.0, at + len + 14.0, s));
                let outside = usize::from(turn > 0.0);
                bank[outside] = bank[outside].max(LOW_BANK + (high - LOW_BANK) * up);
                bank[1 - outside] = bank[1 - outside].max(LOW_BANK + 0.12 * up);
            }
            let g = gradient(s);
            let fall = g / (1.0 + g * g).sqrt();
            c.x.push(x);
            c.y.push(y);
            c.z.push(z);
            c.heading.push(h);
            c.kappa.push(k);
            c.bank.push(bank);
            c.fall.push(fall);
            let run = ds * (1.0 - fall * fall).sqrt();
            x += -h.sin() * run;
            y += h.cos() * run;
            z -= ds * fall;
            h += k * ds;
        }
        c
    }

    /// The sample at `s` (m from Top), clamped to the run.
    fn at(&self, s: f64) -> (usize, f64) {
        let f = (s * PER_M).clamp(0.0, (self.x.len() - 2) as f64);
        let i = f.floor() as usize;
        (i, f - i as f64)
    }

    fn lerp(v: &[f64], i: usize, f: f64) -> f64 {
        v[i] + (v[i + 1] - v[i]) * f
    }

    /// The centre line at `s`: [east, north, up] and heading.
    pub fn centre(&self, s: f64) -> ([f64; 3], f64) {
        if s < 0.0 {
            // above Top, on the line it starts on (the run-up)
            let h = self.heading[0];
            let g = gradient(0.0);
            return ([h.sin() * -s, -h.cos() * -s, -s * g], h);
        }
        let (i, f) = self.at(s);
        (
            [
                Self::lerp(&self.x, i, f),
                Self::lerp(&self.y, i, f),
                Self::lerp(&self.z, i, f),
            ],
            Self::lerp(&self.heading, i, f),
        )
    }

    pub fn kappa(&self, s: f64) -> f64 {
        let (i, f) = self.at(s);
        Self::lerp(&self.kappa, i, f)
    }

    pub fn fall(&self, s: f64) -> f64 {
        let (i, f) = self.at(s);
        Self::lerp(&self.fall, i, f)
    }

    /// The banks' heights at `s` (left, right).
    pub fn banks(&self, s: f64) -> [f64; 2] {
        if !self.on[0] {
            return [LOW_BANK, LOW_BANK];
        }
        let (i, f) = self.at(s);
        let (a, b) = (self.bank[i], self.bank[i + 1]);
        [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
    }

    /// The ice's height above the floor at `u` m across (+ right), and its slope's angle there: flat
    /// between the banks, each bank a quarter circle as high as it is wide, vertical at its lip.
    pub fn section(&self, s: f64, u: f64) -> (f64, f64) {
        let b = self.banks(s);
        let side = usize::from(u > 0.0);
        let d = u.abs() - FLOOR;
        if d <= 0.0 {
            return (0.0, 0.0);
        }
        let r = b[side];
        let d = d.min(r);
        let h = r - (r * r - d * d).max(0.0).sqrt();
        (h, (d / r).clamp(0.0, 1.0).asin())
    }

    /// The bend whose outside bank `s` is on, if any (its index in `CORNERS`).
    pub fn bend(s: f64) -> Option<usize> {
        CORNERS
            .iter()
            .take(BENDS)
            .position(|c| s > c.1 - 10.0 && s < c.1 + c.2 + 6.0)
    }
}

impl Default for Course {
    fn default() -> Self {
        Course::new()
    }
}

/// What happened on a step, for the sound and the haptics.
#[derive(Clone, Copy, Debug, Default)]
pub struct Events {
    /// a bank's lip struck, how hard (m/s across)
    pub bang: f64,
    /// the toboggan landed after a leap
    pub landed: bool,
    /// flew out over Shuttlecock's lip
    pub out: bool,
    pub finished: bool,
}

/// A rider's controls this moment: the lean (-1 left .. 1 right) and the rakes (0 .. 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub lean: f64,
    pub rake: f64,
}

/// One ride down the run.
#[derive(Clone, Debug)]
pub struct Ride {
    /// m from Top, m/s along, m across (+ right) and m/s across
    pub s: f64,
    pub v: f64,
    pub u: f64,
    pub du: f64,
    /// seconds since the start line (the clock), and since the ride began (the run-up before it)
    pub clock: f64,
    pub age: f64,
    /// height in the air over a leap (m) and its upward speed
    pub air: f64,
    pub dair: f64,
    /// the finish time, once over the line, and seconds since
    pub time: Option<f64>,
    pub after: f64,
    /// out at Shuttlecock: seconds since, and where (m from Top, m/s along and across as it left)
    pub out: Option<(f64, f64, f64, f64)>,
    /// the controls as last given, eased
    pub hands: Hands,
    /// the bank's slope under the toboggan (radians)
    pub tilt: f64,
}

/// The run-up: the rider runs pushing the toboggan, then dives onto it (s).
pub const RUNUP: f64 = 1.6;

impl Ride {
    pub fn new() -> Ride {
        Ride {
            s: START - 7.0,
            v: 0.0,
            u: 0.0,
            du: 0.0,
            clock: 0.0,
            age: 0.0,
            air: 0.0,
            dair: 0.0,
            time: None,
            after: 0.0,
            out: None,
            hands: Hands::default(),
            tilt: 0.0,
        }
    }

    /// Whether the rider is still riding (not out, not three seconds past the finish).
    pub fn going(&self) -> bool {
        self.out.is_none() && !(self.time.is_some() && (self.v < 0.6 || self.after > 3.0))
    }

    /// One step of `dt` seconds with these hands.
    pub fn step(&mut self, c: &Course, dt: f64, hands: Hands) -> Events {
        let mut ev = Events::default();
        self.age += dt;
        if let Some(o) = self.out.as_mut() {
            o.0 += dt;
            return ev;
        }
        // the run-up: running behind the toboggan, then the dive
        if self.age < RUNUP {
            self.v = 1.0 + 4.5 * self.age / RUNUP;
            self.s += self.v * dt;
            return ev;
        }
        let k = 1.0 - (-dt / 0.12).exp();
        self.hands.lean += (hands.lean.clamp(-1.0, 1.0) - self.hands.lean) * k;
        self.hands.rake += (hands.rake.clamp(0.0, 1.0) - self.hands.rake) * k;
        if self.s >= START && self.time.is_none() {
            self.clock += dt;
        }
        if self.time.is_some() {
            self.after += dt;
        }
        let fall = c.fall(self.s);
        let kappa = c.kappa(self.s);
        let (_, alpha) = c.section(self.s, self.u);
        self.tilt = alpha * self.u.signum();
        // across: carried outward by the bend, held by the bank's slope and the lean; the knives bite
        let flying = self.air > 0.0;
        let a_c = -(self.v * self.v * kappa); // a left bend (kappa > 0) carries the rider right (+u)
        let (ca, sa) = (alpha.cos(), alpha.sin());
        let steer = if flying { 0.0 } else { STEER * self.hands.lean };
        let a_u = (-a_c + steer) * ca * ca - G * sa * ca * self.u.signum() - BITE * self.du;
        self.du += a_u * dt;
        self.u += self.du * dt;
        self.lip(c, &mut ev);
        if self.out.is_some() {
            return ev;
        }
        // along: the slope, the steel and the air, the rakes, and the bank pressing harder in a bend
        let press = G * (1.0 - fall * fall).sqrt() + a_c.abs() * ca;
        let rake = if flying || self.s < START {
            0.0
        } else {
            RAKE * self.hands.rake * (self.v / RAKE_V).min(1.0)
        };
        let past = if self.time.is_some() { 3.0 } else { 0.0 };
        let drag = if c.on[1] { DRAG } else { 0.0 };
        let a = G * fall - MU * press - drag * self.v * self.v - rake - past;
        self.v = (self.v + a * dt).max(0.0);
        self.s += self.v * dt;
        self.leap(c, dt, &mut ev);
        if self.time.is_none() && self.s >= LENGTH {
            self.time = Some(self.clock);
            ev.finished = true;
        }
        if self.s >= END - 1.0 {
            self.v = 0.0;
        }
        ev
    }

    /// Over a bank's lip: out at Shuttlecock, struck and thrown back anywhere else.
    fn lip(&mut self, c: &Course, ev: &mut Events) {
        let b = c.banks(self.s);
        let side = usize::from(self.u > 0.0);
        let top = FLOOR + b[side];
        if self.u.abs() < top {
            return;
        }
        let outward = self.du * self.u.signum();
        let at_cock = c.on[2] && Course::bend(self.s) == Some(SHUTTLECOCK) && side == 1;
        if at_cock && self.time.is_none() {
            self.out = Some((0.0, self.s, self.v, self.du.abs().max(2.0)));
            ev.out = true;
            return;
        }
        self.u = top * self.u.signum() * 0.995;
        if outward > 0.0 {
            ev.bang = outward;
            self.du *= -0.35;
            self.v *= 1.0 - (0.02 * outward).min(0.08);
        }
    }

    /// The leaps: the ice falls away faster than the toboggan does, so it flies a moment.
    fn leap(&mut self, c: &Course, dt: f64, ev: &mut Events) {
        let fall = c.fall(self.s);
        let ahead = c.fall(self.s + self.v * dt * 4.0);
        if self.air <= 0.0 && ahead - fall > 0.04 && self.v > 12.0 {
            // the lip of a leap: the toboggan leaves the ice
            self.dair = (self.v * (ahead - fall) * 0.55).min(2.4);
            self.air = 1e-3;
        }
        if self.air > 0.0 {
            self.dair -= G * dt;
            self.air += self.dair * dt;
            if self.air <= 0.0 {
                self.air = 0.0;
                self.dair = 0.0;
                ev.landed = true;
            }
        }
    }
}

impl Default for Ride {
    fn default() -> Self {
        Ride::new()
    }
}

/// A rider who knows the run: off the banks on the straights, inside early into a bend, raking down to a
/// speed Shuttlecock will hold. What rides when no one does (the toy left alone).
pub fn pilot(c: &Course, r: &Ride) -> Hands {
    let ahead = r.s + r.v * 1.1;
    let k = c.kappa(ahead) * 0.6 + c.kappa(r.s) * 0.4;
    // the line: a little inside the bend's outside, so the bank holds the turn
    let want = (-k * r.v * r.v * 0.012).clamp(-0.5, 0.5);
    let lean = ((want - r.u) * 2.6 - r.du * 0.9 - k * r.v * r.v / STEER * 0.6).clamp(-1.0, 1.0);
    let cock = CORNERS[SHUTTLECOCK];
    let before = cock.1 - r.s;
    let safe = SHUTTLECOCK_HOLDS - 1.0;
    let rake = if (-5.0..90.0).contains(&before) && r.v > safe {
        ((r.v - safe) / 1.5).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Hands { lean, rake }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ride(pilot_on: bool) -> Ride {
        let c = Course::new();
        let mut r = Ride::new();
        for _ in 0..(120 * 120) {
            let h = if pilot_on {
                pilot(&c, &r)
            } else {
                Hands::default()
            };
            r.step(&c, 1.0 / 120.0, h);
            if !r.going() {
                break;
            }
        }
        r
    }

    #[test]
    fn the_run_falls_157_m() {
        let c = Course::new();
        let (p, _) = c.centre(LENGTH);
        assert!((p[2] + 157.0).abs() < 4.0, "drop {}", -p[2]);
    }

    #[test]
    fn a_rider_who_knows_it_finishes_from_junction_in_about_forty_seconds() {
        let r = ride(true);
        let t = r.time.expect("finished");
        assert!((35.0..44.0).contains(&t), "time {t}");
    }

    #[test]
    fn hands_off_flies_out_at_shuttlecock() {
        let r = ride(false);
        let o = r.out.expect("out");
        assert!((CORNERS[SHUTTLECOCK].1 - 10.0..CORNERS[SHUTTLECOCK].1 + 70.0).contains(&o.1));
    }
}
