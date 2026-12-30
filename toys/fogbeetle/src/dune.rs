//! The dune and its beetle, in the beetle's own lengths and in seconds, the night pressed into a round
//! (SOURCES.md). Before dawn at Gobabeb the fog blows in off the sea, and the fog-basking beetle stands on
//! the crest with its back to the wind, head down, at about 23° (Nørgaard and Dacke, 2010). The fog's drops
//! are carried on the wind (`Mote`); those that meet its back stay there as beads (`Bead`), and a bead runs
//! down the back to its mouth once the back is steep enough to move it against the wind's drag, a big bead
//! sooner than a small one. A back held level has its beads blown off its tail, or dried by the sun. Too steep, and a gust (which makes the hold
//! harder) tips it over and it tumbles down the slip face, its beads thrown off, and climbs back. The sun
//! rises and the fog lifts: the round is that one morning. Left alone, the beetle plays its own mornings.

/// Players whose beetles are kept.
pub const PLAYERS: usize = 4;
/// Beads its back can hold at once, and fog drops in the air at once.
pub const BEADS: usize = 28;
pub const MOTES: usize = 220;
/// The body (lengths): half its length and the back's height over its middle.
pub const HALF: f64 = 0.5;
pub const BACK: f64 = 0.26;
/// How high its middle stands over the sand (lengths) when level.
pub const STANCE: f64 = 0.17;
/// The fog-laden wind's span across the picture (lengths either side of the beetle).
pub const SPAN: f64 = 2.6;
/// The air the drops cross, above and below the beetle's middle (lengths).
pub const ABOVE: f64 = 2.2;
pub const BELOW: f64 = 1.6;
/// The angle it stands at in the studies (degrees, head down).
pub const STUDIED: f64 = 23.0;
/// The steepest it holds in still air (degrees), and how much a full gust takes off that.
const HOLD: f64 = 36.0;
const GUST_HOLD: f64 = 14.0;
/// The morning (s): climbing up, the fog's hours, and the round's payoff.
pub const CLIMB: f64 = 1.6;
pub const MORNING: f64 = 42.0;
pub const SHOW: f64 = 6.0;
/// A tumble down the slip face and back up (s).
pub const TUMBLE: f64 = 3.4;
/// The wind (lengths a second) and the fog's drops a second at its thickest.
const WIND: f64 = 1.5;
const FOG_RATE: f64 = 95.0;
/// A bead of `v` drops is this big across (lengths) at one drop.
pub const BEAD: f64 = 0.03;
/// How much of its weight one drop is (percent): calibrated so a morning played well drinks about a third
/// of its weight, as the best in the field did (SOURCES.md).
pub const PERCENT_A_DROP: f64 = 0.22;
/// The most it drinks that the belly is drawn for (percent of its weight).
pub const FULL: f64 = 30.0;
/// Drops a second its back catches stood well in thick fog (for `catching`).
const CATCH_WELL: f64 = 9.0;
/// How much the wind's drag on a bead counts against the back's slope (degrees, in the steady wind).
const WIND_PUSH: f64 = 9.0;
/// How long (s) a gust is seen coming in the fog before it reaches the beetle, and its front's speed
/// across the picture (lengths a second): faster than the fog it drives.
pub const GUST_LEAD: f64 = 2.5;
pub const FRONT_SPEED: f64 = 0.75;
/// How long (s) a drop takes from the front of its back over its shield and head to its mouth: slow
/// enough to follow on a phone.
pub const GULP: f64 = 2.4;
/// How often (s) the beetle left alone bows its head for a moment.
const PILOT_EVERY: f64 = 11.0;

pub const RULES: [&str; 3] = [
    "Drops run downhill",
    "The wind gusts",
    "Too steep, it tumbles",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Walking up the slip face to the crest (since when, round s).
    Climb,
    /// On the crest in the fog.
    Bask,
    /// The fog gone: the payoff, from this round time.
    Show(f64),
}

/// A bead of fog water on its back: where (0 at its head .. 1 at its tail, along the back), how many
/// drops it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bead {
    pub u: f64,
    pub v: f64,
    /// How fast it is running down the back now (backs a second), for the wet trail it leaves.
    pub run: f64,
}

/// A drop of fog in the wind, in lengths from the beetle's middle (x right, y up), and its life.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mote {
    pub x: f64,
    pub y: f64,
    pub alive: bool,
}

/// A player's beetle, kept: how much it drank (percent of its weight).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub player: usize,
    pub drank: f64,
}

pub struct Rng(pub u64);

impl Rng {
    pub fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub struct Dune {
    rng: Rng,
    /// The round's time (s), and its count.
    pub t: f64,
    pub round: u32,
    pub phase: Phase,
    /// Its angle (degrees, head down positive) and where it is asked to go.
    pub angle: f64,
    pub beads: [Bead; BEADS],
    pub motes: [Mote; MOTES],
    spawn: f64,
    /// How near it is to losing its hold, 0..1, and the tumble under way (since when, round s).
    pub slip: f64,
    pub tumble: Option<f64>,
    /// The gust now (0..1) and the next one's start, length and strength.
    pub gust: f64,
    gust_at: f64,
    gust_len: f64,
    gust_peak: f64,
    /// How far the wind has carried the fog (lengths), for the gauze to move by.
    pub blown: f64,
    /// What it has drunk this morning (percent of its weight).
    pub drank: f64,
    /// Whose beetle this is, the next player's, and the kept beetles.
    pub player: Option<usize>,
    pub next: usize,
    pub marks: [Option<Mark>; PLAYERS],
    pub on: [bool; 3],
    /// Counters the sound and the haptics read: drops caught, gulps, tumbles.
    pub caught: u32,
    pub gulps: u32,
    pub tumbles: u32,
    /// How thickly the fog is settling on its back now (0..1), and the last gulp: how long ago (s) and
    /// how many drops it was.
    pub catching: f64,
    pub sip: f64,
    pub sip_drops: f64,
    /// Drops pooled at the front of its back waiting for the one on its way to the mouth to go down.
    pub pool: f64,
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The back's height over the body's axis at `x` along it (lengths, from the middle, + toward the tail).
pub fn back_at(x: f64) -> f64 {
    let s = (x / HALF).clamp(-1.0, 1.0);
    BACK * (1.0 - s * s).max(0.0).sqrt()
}

/// The back's own slope there (rise toward the tail), kept finite at the ends.
fn back_slope(x: f64) -> f64 {
    let s = (x / HALF).clamp(-0.93, 0.93);
    -(BACK / HALF) * s / (1.0 - s * s).sqrt()
}

/// Along the back (0 head .. 1 tail) to the body's axis (lengths from the middle, + toward the tail).
pub fn along(u: f64) -> f64 {
    (u * 2.0 - 1.0) * HALF * 0.92
}

impl Dune {
    pub fn new(seed: u64) -> Dune {
        let mut d = Dune {
            rng: Rng(seed | 1),
            t: 0.0,
            round: 0,
            phase: Phase::Climb,
            angle: 0.0,
            beads: [Bead::default(); BEADS],
            motes: [Mote::default(); MOTES],
            spawn: 0.0,
            slip: 0.0,
            tumble: None,
            gust: 0.0,
            gust_at: 3.0,
            gust_len: 1.8,
            gust_peak: 0.8,
            blown: 0.0,
            drank: 0.0,
            player: None,
            next: 0,
            marks: [None; PLAYERS],
            on: [true; 3],
            caught: 0,
            gulps: 0,
            tumbles: 0,
            catching: 0.0,
            sip: 9.0,
            sip_drops: 0.0,
            pool: 0.0,
        };
        // the air already full of fog
        for k in 0..MOTES / 2 {
            let x = -SPAN + d.rng.uniform() * 2.0 * SPAN;
            let y = -BELOW + d.rng.uniform() * (ABOVE + BELOW);
            d.motes[k] = Mote { x, y, alive: true };
        }
        d
    }

    /// The next morning: a new beetle (the next player's, once someone moves it) climbs the dune.
    pub fn begin(&mut self) {
        self.t = 0.0;
        self.round = self.round.wrapping_add(1);
        self.phase = Phase::Climb;
        self.angle = 0.0;
        self.beads = [Bead::default(); BEADS];
        self.slip = 0.0;
        self.tumble = None;
        self.drank = 0.0;
        self.player = None;
        self.catching = 0.0;
        self.sip = 9.0;
        self.pool = 0.0;
        self.gust_at = 2.5 + self.rng.uniform() * 3.0;
    }

    /// A reader moved it: the beetle is theirs this morning.
    pub fn claim(&mut self) {
        if self.player.is_none() && !matches!(self.phase, Phase::Show(_)) {
            self.player = Some(self.next);
        }
    }

    pub fn clear_marks(&mut self) {
        self.marks = [None; PLAYERS];
        self.next = 0;
    }

    /// The sun's height (degrees): just under the horizon as the beetle climbs, about 20° as the fog goes.
    pub fn sun(&self) -> f64 {
        let m = match self.phase {
            Phase::Climb => 0.0,
            _ => (self.t - CLIMB) / MORNING,
        };
        -4.0 + 26.0 * m.clamp(0.0, 1.3)
    }

    /// The fog's thickness, 1 at dawn .. 0 when the sun has burned it off.
    pub fn fog(&self) -> f64 {
        let m = match self.phase {
            Phase::Climb => 0.0,
            _ => (self.t - CLIMB) / MORNING,
        };
        1.0 - smooth(0.5, 1.0, m)
    }

    /// The wind now (lengths a second).
    pub fn wind(&self) -> f64 {
        WIND * (0.45 + 0.55 * self.fog().sqrt()) * (1.0 + 1.3 * self.gust)
    }

    /// The steepest it can hold now (degrees).
    pub fn hold(&self) -> f64 {
        HOLD - GUST_HOLD * self.gust
    }

    /// Whether it stands on the crest, answering its angle (not climbing, tumbling or shown).
    pub fn standing(&self) -> bool {
        self.phase == Phase::Bask && self.tumble.is_none()
    }

    /// The next gust as it comes over the dunes: how long (s) before its front reaches the beetle (as it
    /// rises; less than 0 once it has passed on) and how strong it will be. None with none on the way.
    pub fn gust_front(&self) -> Option<(f64, f64)> {
        if !self.on[1] || self.fog() <= 0.0 || self.phase != Phase::Bask {
            return None;
        }
        let until = self.gust_at + self.gust_len * 0.2 - self.t;
        (until > -1.5 && until < GUST_LEAD).then_some((until, self.gust_peak))
    }

    fn gusts(&mut self, dt: f64) {
        if !self.on[1] {
            self.gust = 0.0;
            return;
        }
        let k = (self.t - self.gust_at) / self.gust_len;
        self.gust = if (0.0..1.0).contains(&k) {
            self.gust_peak * (std::f64::consts::PI * k).sin().powi(2)
        } else {
            0.0
        };
        if k >= 1.0 {
            self.gust_at = self.t + 2.8 + self.rng.uniform() * 4.0;
            self.gust_len = 1.4 + self.rng.uniform() * 1.2;
            self.gust_peak = 0.6 + self.rng.uniform() * 0.4;
        }
        let _ = dt;
    }

    /// Steps the morning by `dt` (s) with the angle asked for (degrees, head down positive).
    pub fn step(&mut self, dt: f64, asked: f64) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let dt = dt.min(0.1);
        self.t += dt;
        self.sip += dt;
        if self.sip >= GULP && self.pool > 0.0 {
            self.swallow();
        }
        self.gusts(dt);
        self.blown = (self.blown + self.wind() * dt) % 10_000.0;
        match self.phase {
            Phase::Climb => {
                if self.t >= CLIMB {
                    self.phase = Phase::Bask;
                }
                // it climbs with its head up the slope
                self.ease(dt, -18.0);
            }
            Phase::Bask => {
                let asked = if asked.is_finite() { asked } else { 0.0 };
                if self.tumble.is_none() {
                    self.ease(dt, asked.clamp(-60.0, 75.0));
                }
                self.hold_on(dt);
                if self.fog() <= 0.0 && self.tumble.is_none() {
                    self.show();
                }
            }
            Phase::Show(_) => self.ease(dt, 0.0),
        }
        self.air(dt);
        self.run(dt);
    }

    /// A puppet's quickness: the angle follows what is asked within about a fifth of a second.
    fn ease(&mut self, dt: f64, to: f64) {
        self.angle += (to - self.angle) * (1.0 - (-dt / 0.18).exp());
    }

    fn hold_on(&mut self, dt: f64) {
        if let Some(at) = self.tumble {
            if self.t - at > TUMBLE {
                self.tumble = None;
                self.slip = 0.0;
            }
            return;
        }
        let over = self.angle.abs() - self.hold();
        if over > 0.0 {
            self.slip += (0.35 + over / 8.0) * dt * 1.6;
        } else {
            self.slip = (self.slip - dt * 0.7).max(0.0);
        }
        if self.slip >= 1.0 {
            if self.on[2] {
                self.tumble = Some(self.t);
                self.tumbles = self.tumbles.wrapping_add(1);
                self.beads = [Bead::default(); BEADS];
                self.pool = 0.0;
                self.angle = 0.0;
            }
            self.slip = if self.on[2] { 0.0 } else { 1.0 };
        }
    }

    fn show(&mut self) {
        self.phase = Phase::Show(self.t);
        // what is left on its back drains as it walks down
        for b in self.beads.iter_mut() {
            b.v = 0.0;
        }
        if let Some(p) = self.player {
            self.marks[p] = Some(Mark {
                player: p,
                drank: self.drank,
            });
            self.next = (p + 1) % PLAYERS;
        }
    }

    /// The wind carries the fog's drops across; those that meet its back stay on it.
    fn air(&mut self, dt: f64) {
        let fog = self
            .fog()
            .max(if self.phase == Phase::Climb { 1.0 } else { 0.0 });
        let w = self.wind();
        self.spawn += FOG_RATE * fog * (0.6 + 0.4 * w / WIND) * dt;
        let standing = self.standing();
        let (s, c) = self.angle.to_radians().sin_cos();
        let lift = self.lift();
        let before = self.caught;
        for k in 0..MOTES {
            let m = self.motes[k];
            if !m.alive {
                if self.spawn >= 1.0 {
                    self.spawn -= 1.0;
                    let y = -BELOW + self.rng.uniform() * (ABOVE + BELOW);
                    self.motes[k] = Mote {
                        x: -SPAN - self.rng.uniform() * 0.2,
                        y,
                        alive: true,
                    };
                }
                continue;
            }
            let x1 = m.x + w * dt * (0.85 + 0.3 * self.rng.uniform());
            let y1 = m.y + (self.rng.uniform() - 0.5) * 0.25 * dt;
            self.motes[k] = Mote {
                x: x1,
                y: y1,
                alive: x1 < SPAN,
            };
            if !standing {
                continue;
            }
            // into the beetle's own frame (x toward its tail, y up through its back)
            if let Some((u, up)) = met(x1, y1 - lift, s, c) {
                self.motes[k].alive = false;
                if self.rng.uniform() < 0.85 * smooth(0.5, 0.88, up) {
                    self.catch(u);
                }
            }
        }
        self.spawn = self.spawn.min(4.0);
        // drops caught a second, as a part of what a back turned well into thick fog catches
        let rate = f64::from(self.caught.wrapping_sub(before)) / dt / CATCH_WELL;
        self.catching += (rate.min(1.5) - self.catching) * (1.0 - (-dt / 0.5).exp());
    }

    /// How high its middle stands (lengths): its hind legs straighten as it tips.
    pub fn lift(&self) -> f64 {
        STANCE + 0.12 * self.angle.to_radians().sin().max(0.0) + 0.22 * self.belly()
    }

    /// How full its belly is (0 empty .. 1 full, a little past at the most).
    pub fn belly(&self) -> f64 {
        (self.drank / FULL).clamp(0.0, 1.25)
    }

    fn catch(&mut self, u: f64) {
        self.caught = self.caught.wrapping_add(1);
        // into the bead it lands on, or a new one
        let near = self
            .beads
            .iter_mut()
            .filter(|b| b.v > 0.0 && (b.u - u).abs() < BEAD * (1.0 + b.v.cbrt()))
            .max_by(|a, b| a.v.total_cmp(&b.v));
        if let Some(b) = near {
            b.v += 1.0;
            return;
        }
        if let Some(b) = self.beads.iter_mut().find(|b| b.v <= 0.0) {
            *b = Bead {
                u,
                v: 1.0,
                run: 0.0,
            };
        } else if let Some(b) = self.beads.iter_mut().min_by(|a, b| a.v.total_cmp(&b.v)) {
            b.v += 1.0;
        }
    }

    /// Beads that ran off the front of its back: drunk now, and pooled there as one drop that goes down to
    /// its mouth as soon as the last one has (one at a time, so a reader can follow each).
    fn drink(&mut self, drops: f64) {
        self.drank += drops * PERCENT_A_DROP;
        self.pool += drops;
        if self.sip >= GULP {
            self.swallow();
        }
    }

    fn swallow(&mut self) {
        self.sip = 0.0;
        self.sip_drops = self.pool;
        self.pool = 0.0;
        self.gulps = self.gulps.wrapping_add(1);
    }

    /// The beads run down its back to its mouth where the back is steep enough to move them; the sun dries
    /// those that stay.
    fn run(&mut self, dt: f64) {
        let dry = dt * (0.004 + 0.05 * smooth(2.0, 18.0, self.sun()));
        let running = self.on[0];
        let angle = self.angle;
        // the wind drags each bead toward its tail, as if the back were tipped that much the other way
        let push = WIND_PUSH * self.wind() / WIND;
        let mut drunk = 0.0;
        for b in self.beads.iter_mut() {
            if b.v <= 0.0 {
                continue;
            }
            b.v -= dry * b.v.max(1.0);
            if b.v < 0.3 {
                b.v = 0.0;
                continue;
            }
            if !running {
                continue;
            }
            // the incline toward its head here: its tilt, and the back's own curve
            let x = along(b.u);
            let incline = angle + 0.25 * back_slope(x).atan().to_degrees() - push;
            // a bead holds until the slope beats its grip, sooner the bigger it is
            let grip = 17.0 - 9.0 * ((b.v - 1.0) / 8.0).clamp(0.0, 1.0);
            let over = incline.abs() - grip;
            if over > 0.0 {
                let speed = 0.9 * (incline.abs().to_radians().sin() - grip.to_radians().sin());
                b.u -= incline.signum() * speed * dt;
                b.run = speed;
            } else {
                b.run *= (-dt / 0.15).exp();
            }
            if b.u <= 0.0 {
                drunk += b.v;
                b.v = 0.0;
            } else if b.u >= 1.0 {
                // off its tail into the sand
                b.v = 0.0;
            }
        }
        if drunk > 0.0 {
            self.drink(drunk);
        }
        self.merge();
    }

    /// Beads that run into each other become one.
    fn merge(&mut self) {
        for i in 0..BEADS {
            for j in i + 1..BEADS {
                let (a, b) = (self.beads[i], self.beads[j]);
                if a.v <= 0.0 || b.v <= 0.0 {
                    continue;
                }
                if (a.u - b.u).abs() < BEAD * 0.5 * (a.v.cbrt() + b.v.cbrt()) {
                    let v = a.v + b.v;
                    self.beads[i] = Bead {
                        u: (a.u * a.v + b.u * b.v) / v,
                        v,
                        run: a.run.max(b.run),
                    };
                    self.beads[j] = Bead::default();
                }
            }
        }
    }

    /// The beetle left alone: a half-hearted stance, its head only a little down, so its beads mostly sit;
    /// now and then it stands near the studied angle for a moment and a few run to its mouth. A reader
    /// who holds it there drinks several times more.
    pub fn pilot(&self) -> f64 {
        let k = (self.t / PILOT_EVERY).fract();
        let bow = smooth(0.62, 0.67, k) * (1.0 - smooth(0.75, 0.8, k));
        let timid = (self.t * 0.7).sin() * 1.5;
        timid + (STUDIED - 6.0 - 6.0 * self.gust - timid) * bow
    }
}

/// Where a drop arriving at `x`, `y` (lengths from its middle) has met the beetle's back, tilted by the
/// angle whose sine and cosine are `s`, `c`: along its back (0 head .. 1 tail), and how much the back
/// faces up there (a drop on a face turned to the wind more than to the sky runs off it into the sand).
/// None if it passes.
fn met(x: f64, y: f64, s: f64, c: f64) -> Option<(f64, f64)> {
    // the head is to the left (into the wind); a positive angle turns the body anticlockwise (y up),
    // putting the head down: into its own frame, x toward its tail, y up through its back
    let bx = x * c + y * s;
    let by = -x * s + y * c;
    if bx.abs() > HALF || by < 0.0 || by > back_at(bx) {
        // past its ends, under it among the legs, or clear of it
        return None;
    }
    let (nx, ny) = (bx / (HALF * HALF), by.max(1e-3) / (BACK * BACK));
    let n = (nx * nx + ny * ny).sqrt().max(1e-9);
    let up = (nx * s + ny * c) / n;
    let u = ((bx / (HALF * 0.92)) + 1.0).clamp(0.0, 2.0) * 0.5;
    Some((u.min(1.0), up))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A whole morning with the angle asked for by `ask` (the dune's time to degrees).
    fn morning(seed: u64, ask: impl Fn(&Dune) -> f64) -> (f64, u32) {
        let mut d = Dune::new(seed);
        d.begin();
        d.claim();
        let mut n = 0;
        while !matches!(d.phase, Phase::Show(_)) && n < 30 * 120 {
            let a = ask(&d);
            d.step(1.0 / 30.0, a);
            n += 1;
        }
        (d.drank, d.tumbles)
    }

    #[test]
    fn drops_go_down_to_its_mouth_one_at_a_time() {
        let mut d = Dune::new(3);
        d.begin();
        d.claim();
        let mut last = d.gulps;
        let mut since = f64::INFINITY;
        let mut shortest = f64::INFINITY;
        for _ in 0..30 * 40 {
            d.step(1.0 / 30.0, STUDIED);
            since += 1.0 / 30.0;
            if d.gulps != last {
                shortest = shortest.min(since);
                since = 0.0;
                last = d.gulps;
            }
        }
        assert!(d.gulps > 3, "it drank {} times", d.gulps);
        assert!(
            shortest >= GULP - 0.05,
            "a drop restarted after {shortest} s"
        );
    }

    #[test]
    fn standing_well_drinks_far_more_than_standing_level() {
        for seed in 1..6 {
            let level = morning(seed, |_| 0.0).0;
            let good = morning(seed, |d| STUDIED + 4.0 - 14.0 * d.gust).0;
            let held = morning(seed, |_| 25.0).0;
            let alone = morning(seed, |d| d.pilot()).0;
            let steep = morning(seed, |_| 55.0);
            eprintln!("level {level:.1} alone {alone:.1} held {held:.1} good {good:.1}");
            assert!(alone < good * 0.35, "left alone {alone} good {good}");
            assert!(good > 20.0 && good < 45.0, "good {good}");
            assert!(level < good * 0.2, "level {level} good {good}");
            assert!(steep.1 > 2, "a beetle stood too steep tumbles");
            assert!(steep.0 < good * 0.6, "steep {} good {good}", steep.0);
        }
    }

    #[test]
    fn the_fog_lifts_and_the_round_ends() {
        let mut d = Dune::new(9);
        d.begin();
        for _ in 0..(30.0 * (CLIMB + MORNING + 1.0)) as usize {
            let a = d.pilot();
            d.step(1.0 / 30.0, a);
        }
        assert!(matches!(d.phase, Phase::Show(_)));
        assert!(d.fog() <= 0.0);
    }

    #[test]
    fn a_kept_beetle_is_its_players() {
        let mut d = Dune::new(1);
        d.begin();
        d.claim();
        for _ in 0..30 * 50 {
            d.step(1.0 / 30.0, 24.0);
        }
        assert!(d.marks[0].is_some());
        assert_eq!(d.next, 1);
    }

    #[test]
    fn garbage_steps_leave_it_finite() {
        let mut d = Dune::new(2);
        for dt in [f64::NAN, -1.0, 0.0, 1e9, f64::INFINITY] {
            d.step(dt, f64::NAN);
        }
        d.step(0.03, f64::INFINITY);
        assert!(d.angle.is_finite() && d.drank.is_finite());
    }
}
