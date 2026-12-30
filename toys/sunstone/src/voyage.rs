//! The crossing: a knarr from off Hernar, in Norway, west along 61° N to Greenland, in one day of sun.
//! The sky is overcast; the sun can't be seen. The reader is the navigator: the phone is the sunstone in
//! their hand (and where they face). Iceland spar doubles what is seen through it, and under the sky's
//! polarised light the two images are as bright as each other only when the stone lies along the line to
//! the sun (`reading`); held there a moment, that is a sighting, and from the sun's place and the hour the
//! navigator knows west. The steersman then holds that course by the angle of the swell; but the swell
//! veers, slowly, and the course with it, until the next sighting. Where the ship meets Greenland's coast
//! (or passes south of it) is the round's mark: nearest the landing at 61° N is best.
//!
//! Compressed: the three weeks are one day of sun, sunrise to sunset in under a minute (SOURCES.md).

use crate::geo::{self, wrap};

/// The rules a switch turns off.
pub const RULES: [&str; 2] = ["The sky's light is polarised", "The swell veers"];
pub const POLARISED: usize = 0;
pub const VEERS: usize = 1;

/// Players kept (a fifth slot, `PLAYERS`, is the ship no one navigated).
pub const PLAYERS: usize = 4;
/// Sunrise to sunset, seconds.
pub const DAY: f64 = 44.0;
/// The round begins this long before sunrise (the stone works in twilight).
const DAWN: f64 = 1.5;
/// It ends at the latest here, the ship wherever it is.
pub const LAST: f64 = 54.0;
/// The ship's speed, km a second of the round (Norway to Greenland in about a day).
pub const SPEED: f64 = 57.0;
/// How near the stone's line must lie to the sun's (degrees), and for how long (s), for a sighting.
pub const WINDOW: f64 = 5.0;
pub const HOLD: f64 = 0.5;
/// Degrees off the sun's line the stone must have been since the last sighting: each is a fresh search
/// for the line, never a glance along a course that happens to lie on it.
pub const SWEEP: f64 = 10.0;
/// A sighting's reach: the course drawn from it fades over this long (s), to a ghost of itself.
pub const FRESH: f64 = 11.0;
/// The swell's veering: how fast (degrees a second, typical) and how long a veer lasts (s).
const VEER: f64 = 0.2;
const VEER_TAU: f64 = 6.0;
/// After the ship comes ashore: the chart is laid (s), and the next round may begin (s), or begins by itself.
pub const CHART: f64 = 2.4;
pub const READY: f64 = 4.5;
pub const ALONE: f64 = 13.0;
/// The voyage's own step, s.
pub const TICK: f64 = 1.0 / 60.0;
/// Track points kept a round.
const TRACK: usize = 96;

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// The player (0..PLAYERS), or PLAYERS for the ship no one navigated.
    pub who: usize,
    /// Where the ship ended, km.
    pub end: [f64; 2],
    /// Its track (the last stretch is what the chart's close view shows) and its sightings.
    pub track: Vec<[f32; 2]>,
    pub sights: Vec<[f32; 2]>,
    /// The ship came ashore (rather than missing Greenland to the south or running out of day).
    pub ashore: bool,
}

impl Mark {
    /// How far from the landing, km.
    pub fn off(&self) -> f64 {
        geo::dist(self.end, geo::landing())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Sail,
    /// Come ashore (or the day out) this long ago.
    Ashore(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Began,
    /// A sighting: its error (degrees) and whether the sun was behind the stone.
    Sighted(f64, bool),
    /// A height of land first seen (its land).
    Land(u8),
    Ashore,
    /// The round's mark kept (its player).
    Marked(usize),
}

/// What the reader does this step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    /// Where the stone (and the reader) faces, degrees; None before any reading.
    pub facing: Option<f64>,
    /// How fast it turns, degrees a second.
    pub turning: f64,
    /// The reader has done something this round (a turn, a touch).
    pub played: bool,
    /// Asks for the next round.
    pub next: bool,
}

pub struct Voyage {
    pub on: [bool; 2],
    pub phase: Phase,
    /// The round's time, s.
    pub t: f64,
    pub pos: [f64; 2],
    pub heading: f64,
    /// The swell's bearing (where it comes from) and the angle to it the steersman keeps.
    pub swell: f64,
    pub keep: f64,
    veer: f64,
    /// The way the swell sets for the whole crossing (degrees a second): the same way the departure's
    /// guess was out, so a ship no one navigates drifts further off, never back by luck.
    set: f64,
    pub yaw: f64,
    /// The stone's two images (0..1) and how near a sighting the hold is (0..1).
    pub images: [f64; 2],
    pub hold: f64,
    /// The two images are alike and a sighting is building.
    pub matched: bool,
    hold_err: f64,
    cool: f64,
    pub facing: f64,
    /// The last sighting: when, where the stone faced, and whether the sun was behind it.
    pub sighted: Option<(f64, f64, bool)>,
    pub track: Vec<[f32; 2]>,
    pub sights: Vec<[f32; 2]>,
    pub played: bool,
    seen: [bool; 4],
    pub marks: [Option<Mark>; PLAYERS + 1],
    /// The mark the round just made, the player whose turn it is, rounds begun.
    pub last: Option<usize>,
    pub player: usize,
    pub rounds: u64,
    rng: u64,
    acc: f64,
    /// The stone has been SWEEP off the sun's line since the last sighting.
    swept: bool,
    pub events: Vec<Event>,
}

impl Voyage {
    pub fn new(seed: u64) -> Voyage {
        let mut v = Voyage {
            on: [true; 2],
            phase: Phase::Sail,
            t: 0.0,
            pos: [0.0; 2],
            heading: 270.0,
            swell: 0.0,
            keep: 0.0,
            veer: 0.0,
            set: 0.0,
            yaw: 0.0,
            images: [0.5; 2],
            hold: 0.0,
            matched: false,
            hold_err: 0.0,
            cool: 0.0,
            facing: 270.0,
            sighted: None,
            track: Vec::with_capacity(TRACK + 1),
            sights: Vec::with_capacity(32),
            played: false,
            seen: [false; 4],
            marks: Default::default(),
            last: None,
            player: 0,
            rounds: 0,
            rng: seed | 1,
            acc: 0.0,
            swept: false,
            events: Vec::with_capacity(8),
        };
        v.begin();
        v
    }

    fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    fn gauss(&mut self) -> f64 {
        let (a, b) = (self.rand().max(1e-12), self.rand());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }

    /// A new crossing, from off Hernar, on the course the departure guessed (a few degrees out).
    pub fn begin(&mut self) {
        self.phase = Phase::Sail;
        self.t = 0.0;
        self.pos = geo::km(geo::LAT, geo::START_LON);
        self.swell = 200.0 + 60.0 * self.rand();
        let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
        let guess = 270.0 + side * (6.0 + 8.0 * self.rand());
        self.keep = wrap(guess - self.swell);
        self.heading = guess;
        self.veer = VEER * self.gauss();
        self.set = side * (0.25 + 0.15 * self.rand());
        self.yaw = 0.0;
        self.hold = 0.0;
        self.matched = false;
        self.hold_err = 0.0;
        self.cool = 0.0;
        self.swept = false;
        self.sighted = None;
        self.track.clear();
        self.track.push([self.pos[0] as f32, self.pos[1] as f32]);
        self.sights.clear();
        self.played = false;
        self.seen = [false; 4];
        self.last = None;
        self.rounds += 1;
        self.events.push(Event::Began);
    }

    /// The hour angle of the sun now, degrees.
    pub fn hour(&self) -> f64 {
        -90.0 + 180.0 * (self.t - DAWN) / DAY
    }

    pub fn sun(&self) -> (f64, f64) {
        geo::sun(self.hour())
    }

    /// The course the steersman holds: the angle kept to the swell.
    pub fn course(&self) -> f64 {
        (self.swell + self.keep).rem_euclid(360.0)
    }

    /// How fresh the last sighting is (1 just made, 0 long gone or none).
    pub fn freshness(&self) -> f64 {
        self.sighted.map_or(0.0, |(t, _, _)| {
            (1.0 - (self.t - t) / FRESH).clamp(0.0, 1.0)
        })
    }

    /// The stone's reading facing `facing`: its two images' brightness, and the angle off the sun's line
    /// (degrees, signed; toward or away from the sun alike).
    pub fn reading(&self, facing: f64) -> ([f64; 2], f64) {
        let (az, _) = self.sun();
        let d = wrap(facing - az);
        let off = if d.abs() <= 90.0 { d } else { wrap(d - 180.0) };
        let p = if self.on[POLARISED] { 0.9 } else { 0.0 };
        let s = p * d.to_radians().sin();
        ([0.5 + 0.42 * s, 0.5 - 0.42 * s], off)
    }

    /// Runs the voyage on by `dt` in fixed steps of `TICK`, so it plays the same at any frame rate (and
    /// the plans worked out against it land their sightings in the check).
    pub fn step(&mut self, dt: f64, hands: &Hands) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        self.acc = (self.acc + dt.min(0.1)).min(0.2);
        let mut h = *hands;
        while self.acc >= TICK - 1e-9 {
            self.acc -= TICK;
            let rounds = self.rounds;
            self.tick(TICK, &h);
            h.next = false;
            if self.rounds != rounds {
                // a new crossing began: the old hands are the last navigator's, not the next one's
                h = Hands {
                    facing: None,
                    turning: 0.0,
                    played: false,
                    next: false,
                };
            }
        }
    }

    fn tick(&mut self, dt: f64, hands: &Hands) {
        self.t += dt;
        match self.phase {
            Phase::Sail => self.sail(dt, hands),
            Phase::Ashore(since) => {
                let since = since + dt;
                self.phase = Phase::Ashore(since);
                if (since > READY && hands.next) || since > ALONE {
                    self.begin();
                }
            }
        }
    }

    fn sail(&mut self, dt: f64, hands: &Hands) {
        self.played |= hands.played;
        if let Some(f) = hands.facing.filter(|f| f.is_finite()) {
            self.facing = f.rem_euclid(360.0);
        }
        self.look(dt, hands.turning);
        // the swell veers, and the course kept by it with it
        if self.on[VEERS] {
            let k = (-dt / VEER_TAU).exp();
            let g = self.gauss();
            self.veer = self.veer * k + VEER * (1.0 - k * k).sqrt() * g;
            self.swell = (self.swell + (self.veer + self.set) * dt).rem_euclid(360.0);
        }
        // the steersman: onto the course, with the sea's small yaw
        let g = self.gauss();
        self.yaw = self.yaw * (-dt / 2.0).exp() + 0.9 * dt.sqrt() * g;
        let want = self.course() + self.yaw.clamp(-3.0, 3.0);
        self.heading += wrap(want - self.heading) * (1.0 - (-dt / 1.1).exp());
        self.heading = self.heading.rem_euclid(360.0);
        let h = self.heading.to_radians();
        self.pos[0] += SPEED * dt * h.sin();
        self.pos[1] += SPEED * dt * h.cos();
        self.keep_track();
        self.lands();
        self.arrive();
    }

    /// The stone's two images and the sighting held by them.
    fn look(&mut self, dt: f64, turning: f64) {
        let (images, off) = self.reading(self.facing);
        self.images = images;
        self.cool = (self.cool - dt).max(0.0);
        let steady = turning.abs() < 25.0;
        self.swept |= off.abs() > SWEEP;
        // (a sighting is a navigator's: the stone only counts once someone has turned it this crossing,
        // and searched again since the last: a glance along the course is no sighting)
        let fresh = self.played && self.swept;
        self.matched =
            self.on[POLARISED] && fresh && off.abs() < WINDOW && steady && self.cool == 0.0;
        if self.matched {
            self.hold += dt / HOLD;
            self.hold_err += off * dt;
        } else {
            self.hold = (self.hold - 2.0 * dt / HOLD).max(0.0);
            if self.hold == 0.0 {
                self.hold_err = 0.0;
            }
        }
        if self.hold >= 1.0 {
            // the navigator takes the sun to lie along the stone: west follows, out by the stone's error
            let err = self.hold_err / (HOLD * self.hold).max(1e-6);
            let (az, _) = self.sun();
            let behind = wrap(self.facing - az).abs() > 90.0;
            self.keep = wrap(270.0 + err - self.swell);
            self.sighted = Some((self.t, self.facing, behind));
            if self.sights.len() < 32 {
                self.sights.push([self.pos[0] as f32, self.pos[1] as f32]);
            }
            self.events.push(Event::Sighted(err, behind));
            self.hold = 0.0;
            self.hold_err = 0.0;
            self.cool = 1.5;
            self.swept = false;
        }
    }

    fn keep_track(&mut self) {
        let last = self.track.last().copied().unwrap_or([0.0; 2]);
        let d = ((self.pos[0] - last[0] as f64).hypot(self.pos[1] - last[1] as f64)) as f32;
        if d > 30.0 {
            if self.track.len() >= TRACK {
                // thin the old half: every other point
                let keep: Vec<[f32; 2]> = self.track.iter().step_by(2).copied().collect();
                self.track.clear();
                self.track.extend(keep);
            }
            self.track.push([self.pos[0] as f32, self.pos[1] as f32]);
        }
    }

    fn lands(&mut self) {
        for hgt in geo::heights() {
            let l = hgt.land as usize;
            if self.seen[l] {
                continue;
            }
            let d = geo::dist(self.pos, hgt.at);
            if d > 5.0 && geo::hidden(d) < hgt.high * 0.85 {
                self.seen[l] = true;
                self.events.push(Event::Land(hgt.land));
            }
        }
    }

    fn arrive(&mut self) {
        let (lat, lon) = geo::latlon(self.pos);
        let ashore = geo::coast_lon(lat).is_some_and(|c| lon <= c);
        let south = lat < 59.77 && lon < -43.9;
        if ashore || south || self.t > LAST {
            self.track.push([self.pos[0] as f32, self.pos[1] as f32]);
            let who = if self.played { self.player } else { PLAYERS };
            self.marks[who] = Some(Mark {
                who,
                end: self.pos,
                track: self.track.clone(),
                sights: self.sights.clone(),
                ashore,
            });
            self.last = Some(who);
            if self.played {
                self.player = (self.player + 1) % PLAYERS;
            }
            self.phase = Phase::Ashore(0.0);
            self.events.push(Event::Ashore);
            self.events.push(Event::Marked(who));
        }
    }

    pub fn sane(&self) -> bool {
        self.pos.iter().all(|v| v.is_finite() && v.abs() < 1e5)
            && self.heading.is_finite()
            && self.swell.is_finite()
            && self.keep.is_finite()
            && self.t.is_finite()
    }

    /// The marks and whose turn it is, as text (the voyage itself begins afresh).
    pub fn save(&self) -> String {
        let mut s = format!("sunstone 1 {} {}", self.player, self.rounds);
        for m in &self.marks {
            match m {
                None => s.push_str(" -"),
                Some(m) => {
                    s.push_str(&format!(
                        " {} {:.1} {:.1} {} {} {}",
                        m.who,
                        m.end[0],
                        m.end[1],
                        m.ashore as u8,
                        m.track.len(),
                        m.sights.len()
                    ));
                    for p in m.track.iter().chain(&m.sights) {
                        s.push_str(&format!(" {:.0} {:.0}", p[0], p[1]));
                    }
                }
            }
        }
        s
    }

    pub fn restore(&mut self, saved: &str) {
        if let Some((player, rounds, marks)) = parse(saved) {
            self.player = player;
            self.rounds = rounds;
            self.marks = marks;
        }
    }
}

fn num(x: Option<&str>) -> Option<f64> {
    x?.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && v.abs() < 1e5)
}

fn parse(saved: &str) -> Option<(usize, u64, [Option<Mark>; PLAYERS + 1])> {
    let mut w = saved.split_whitespace();
    if w.next()? != "sunstone" || w.next()? != "1" {
        return None;
    }
    let player = w.next()?.parse::<usize>().ok()? % PLAYERS;
    let rounds = w.next()?.parse::<u64>().ok()?;
    let mut marks: [Option<Mark>; PLAYERS + 1] = Default::default();
    for slot in marks.iter_mut() {
        let first = w.next()?;
        if first != "-" {
            *slot = Some(parse_mark(first, &mut w)?);
        }
    }
    Some((player, rounds, marks))
}

/// One kept mark: who, where it ended, ashore, the counts, then the track's and sightings' points.
fn parse_mark<'a>(first: &str, w: &mut impl Iterator<Item = &'a str>) -> Option<Mark> {
    let who = first.parse::<usize>().ok()?.min(PLAYERS);
    let end = [num(w.next())?, num(w.next())?];
    let ashore = w.next()? == "1";
    let nt = w.next()?.parse::<usize>().ok()?.min(TRACK + 2);
    let ns = w.next()?.parse::<usize>().ok()?.min(32);
    let mut pts = Vec::with_capacity(nt + ns);
    for _ in 0..nt + ns {
        pts.push([num(w.next())? as f32, num(w.next())? as f32]);
    }
    let sights = pts.split_off(nt);
    Some(Mark {
        who,
        end,
        track: pts,
        sights,
        ashore,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A navigator who sights every `every` seconds within `slop` degrees, or never (`every` = 0).
    fn sail(seed: u64, every: f64, slop: f64) -> f64 {
        voyage(seed, every, slop).map_or(9e9, |m| m.off())
    }

    fn voyage(seed: u64, every: f64, slop: f64) -> Option<Mark> {
        let mut v = Voyage::new(seed);
        let dt = 1.0 / 60.0;
        let mut next = 1.0;
        let mut facing = 270.0;
        let mut aiming = false;
        while v.phase == Phase::Sail {
            let mut sweep = 0.0;
            if every > 0.0 && v.t > next && !aiming {
                // a fresh search: swung past the line first
                aiming = true;
                sweep = 20.0;
            }
            if !aiming {
                // between sightings, the eye on the course
                facing = v.course();
            } else {
                // face the sun's line, the nearer end, a little off by the navigator's slop
                let (az, _) = v.sun();
                let near = if wrap(facing - az).abs() <= 90.0 {
                    az
                } else {
                    az + 180.0
                };
                facing = near + slop + sweep;
                if v.sighted.is_some_and(|(t, _, _)| v.t - t < 0.1) {
                    aiming = false;
                    next = v.t + every;
                }
            }
            v.step(
                dt,
                &Hands {
                    facing: Some(facing),
                    turning: 0.0,
                    played: every > 0.0,
                    next: false,
                },
            );
        }
        v.marks.iter().flatten().next().cloned()
    }

    fn mean(every: f64, slop: f64) -> f64 {
        (1..=24).map(|s| sail(s * 7919, every, slop)).sum::<f64>() / 24.0
    }

    #[test]
    fn a_careful_navigator_lands_nearer_than_a_careless_one_or_none() {
        let careful = mean(5.0, 0.5);
        let careless = mean(15.0, 3.5);
        let none = mean(0.0, 0.0);
        let least = (1..=24)
            .map(|s| sail(s * 7919, 0.0, 0.0))
            .fold(9e9, f64::min);
        eprintln!("none at least {least:.0} km");
        eprintln!("careful {careful:.0} km, careless {careless:.0} km, none {none:.0} km");
        assert!(careful < 120.0, "{careful}");
        assert!(careful * 1.5 < careless, "{careful} {careless}");
        assert!(careless * 1.5 < none, "{careless} {none}");
    }

    #[test]
    fn a_ship_no_one_navigates_is_lost_and_a_careful_one_lands() {
        let lost = |every: f64, slop: f64| {
            (1..=24)
                .filter(|&s| voyage(s * 7919, every, slop).is_none_or(|m| crate::coast::lost(&m)))
                .count()
        };
        assert_eq!(lost(0.0, 0.0), 24);
        assert!(lost(5.0, 0.5) <= 2, "{}", lost(5.0, 0.5));
    }

    #[test]
    fn the_images_match_only_along_the_suns_line() {
        let v = Voyage::new(3);
        let (az, _) = v.sun();
        let (i, off) = v.reading(az);
        assert!((i[0] - i[1]).abs() < 1e-9 && off.abs() < 1e-9);
        let (i, off) = v.reading(az + 180.0);
        assert!((i[0] - i[1]).abs() < 1e-6 && off.abs() < 1e-6);
        let (i, _) = v.reading(az + 90.0);
        assert!((i[0] - i[1]).abs() > 0.5);
    }

    #[test]
    fn save_and_restore_keep_the_marks_and_refuse_garbage() {
        let mut v = Voyage::new(11);
        v.marks[1] = Some(Mark {
            who: 1,
            end: [-2290.0, 12.0],
            track: vec![[216.0, 0.0], [-2290.0, 12.0]],
            sights: vec![[0.0, 1.0]],
            ashore: true,
        });
        v.player = 2;
        let s = v.save();
        let mut w = Voyage::new(5);
        w.restore(&s);
        assert_eq!(w.player, 2);
        assert_eq!(w.marks[1], v.marks[1]);
        for junk in [
            "",
            "sunstone",
            "sunstone 1 x",
            "sunstone 1 0 0 2 nan",
            &"9 ".repeat(50),
        ] {
            let mut q = Voyage::new(9);
            q.restore(junk);
            assert!(q.sane());
        }
    }
}
