//! The chorus: snowy tree crickets on an August night, each chirping at the rate the temperature sets and
//! falling onto one beat with its neighbours.
//!
//! - **The rate is the temperature's** (Dolbear, "The Cricket as a Thermometer", 1897): 80 chirps a minute at
//!   60 °F, 120 at 70 °F, four more a minute for each degree, and no fewer than 40 below 50 °F; so
//!   T = 50 + (N − 40) / 4, which is the chirps in 15 seconds plus 40. Each cricket keeps its own rate a few
//!   per cent off the field's, so without listening they drift apart.
//! - **The beat is the neighbours'** (Walker, Science, 1969): a cricket that hears a neighbour chirp before
//!   its own is due shortens its interval (a phase advance of up to 160°); one that hears a neighbour just
//!   after its own lengthens it (a retard of up to 200°). Here each chirp a cricket hears moves its own a
//!   share of the way toward it, more the further off it is.
//! - **Rests** (Dolbear): a cricket now and then rests, keeps listening, and comes back "not only at the same
//!   rate but the same beat as the rest".
//!
//! Players are crickets whose chirps come from a finger (`chirp_player`); the field hears them as it hears
//! each other, a little less surely. Times are the keeper's clock (seconds).

/// Dolbear's rate at `f` °F, chirps a minute (never under 40).
pub fn dolbear_rate(f: f32) -> f32 {
    (40.0 + 4.0 * (f - 50.0)).max(40.0)
}

/// Dolbear's temperature for `n` chirps a minute, °F.
pub fn dolbear_temp(n: f32) -> f32 {
    50.0 + (n - 40.0) / 4.0
}

/// The night's warmth at dusk and how far it cools by the small hours, °F (an August night in Medford).
pub const DUSK_F: f32 = 76.0;
pub const LATE_F: f32 = 56.0;
/// The night, dusk to the small hours, and the dawn and day passing before the next dusk (seconds): a
/// night is a round, cooling a few degrees in every twenty seconds at first, so the beat a room keeps is
/// always slipping away from it.
pub const NIGHT_S: f64 = 150.0;
pub const DAY_S: f64 = 24.0;
/// The day's share of a night's length (for the lamps' light wheels).
pub const DAY_SHARE: f32 = (DAY_S / NIGHT_S) as f32;
/// The most crickets in the field (visible), and players.
pub const FIELD: usize = 14;
pub const PLAYERS: usize = 15;
/// How strongly a cricket answers the chirps it hears, and how surely it hears a player's.
const ANSWER: f32 = 0.3;
const HEARS_PLAYER: f32 = 0.7;
/// A player's chirp is close and loud (a phone in the room): it moves a cricket this much more.
const PLAYER_PULL: f32 = 5.0;
/// A chirp a player made counts as in time within this share of a cycle of the beat.
pub const IN_TIME: f32 = 0.14;
/// How long a player's cricket waits after its last chirp before it rests (s), and lingers once its phone
/// has gone (s).
const IDLE_S: f64 = 8.0;
const GONE_S: f64 = 25.0;
/// The rules (`Toy::switches`): crickets answer each other's chirps; the temperature sets their rate.
pub const RULES: [&str; 2] = ["Answer each other", "Chirp faster when warm"];

/// A small deterministic random stream.
#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// Uniform in 0..1.
    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// One cricket in the field.
#[derive(Clone, Debug)]
pub struct Cricket {
    /// where it is in its cycle (0 just chirped, 1 due)
    pub phase: f32,
    /// its own rate against the field's (a few per cent off), and its own rate with the temperature's
    /// rule switched off (anything from slow to fast)
    pub own: f32,
    pub wild: f32,
    /// when it last chirped (keeper's clock)
    pub last: f64,
    /// resting until then (keeper's clock)
    pub rest_until: f64,
    /// how many pulses its chirps have (5 or 8)
    pub pulses: u8,
}

/// A player's cricket, as the keeper knows it.
#[derive(Clone, Debug)]
pub struct Player {
    /// the seat its phone has now (None: gone), its phone's own number (so a phone that comes back after a
    /// lost line gets its cricket back), its leaf
    pub seat: Option<u8>,
    pub id: u32,
    pub slot: usize,
    pub last: f64,
    /// when it went (keeper's clock), while gone
    pub gone_at: Option<f64>,
    /// its last chirps' places in the beat (−0.5..0.5 of a cycle), newest last, and the lag it seems to
    /// keep (a phone's sound and the screen's are each a little late: a steady lag is still in time)
    pub offsets: [f32; 8],
    pub n: usize,
    pub lag: f32,
    /// chirps in time running, and the last chirp's verdict
    pub streak: u32,
    pub in_time: bool,
    /// intervals between its chirps (s), for the rate the room keeps
    pub intervals: [f32; 6],
    pub ni: usize,
}

impl Player {
    fn new(seat: u8, id: u32, slot: usize, t: f64) -> Player {
        Player {
            seat: Some(seat),
            id,
            slot,
            last: t - 100.0,
            gone_at: None,
            offsets: [0.0; 8],
            n: 0,
            lag: 0.0,
            streak: 0,
            in_time: false,
            intervals: [0.0; 6],
            ni: 0,
        }
    }

    /// Whether it is singing now: chirped lately, or gone and kept on by the field a while.
    pub fn singing(&self, t: f64) -> bool {
        t - self.last < IDLE_S
    }

    /// Whether it is keeping the beat now: here, its last two chirps in time, the last within a few beats
    /// (and the line's lag: a chirp is told late, and stamped with the screen's time as the phone reckons
    /// it, a lag earlier). A cricket that stops is no longer keeping it, so only trying counts.
    pub fn keeping(&self, t: f64, period: f32) -> bool {
        self.gone_at.is_none()
            && self.in_time
            && self.streak >= 2
            && t - self.last < 2.5 * period as f64 + 0.8
    }
}

/// A chirp that happened: who (a field cricket's index, or a player's slot) and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Who {
    Field(usize),
    Player(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Chirp {
    pub who: Who,
    pub t: f64,
    pub pulses: u8,
}

pub struct Chorus {
    pub field: Vec<Cricket>,
    pub players: Vec<Player>,
    /// the keeper's clock, and when this night began
    pub t: f64,
    pub night_from: f64,
    /// the warmth a finger added (alone, or a screen with a touch), °F
    pub nudge: f32,
    /// the rules: answer each other, the temperature sets the rate
    pub on: [bool; 2],
    /// the chirps since the last `take_chirps`
    chirps: Vec<Chirp>,
    /// the field's beat: its phase (0..1), how together (0..1), its cycle (s)
    pub beat: f32,
    pub together: f32,
    pub period: f32,
    /// the temperature the chorus says (Dolbear's, from the rate it keeps) and the air's, °F
    pub says: f32,
    pub air: f32,
    /// the room's unison (0..1): the field's togetherness and the players' chirps in time
    pub unison: f32,
    rng: Rng,
}

impl Chorus {
    pub fn new(seed: u64, t: f64) -> Chorus {
        let mut rng = Rng(seed | 1);
        let field = (0..FIELD)
            .map(|_| Cricket {
                phase: rng.f(),
                own: 1.0 + (rng.f() - 0.5) * 0.08,
                wild: 0.55 + rng.f() * 1.1,
                last: t - 10.0,
                rest_until: 0.0,
                pulses: if rng.f() < 0.6 { 8 } else { 5 },
            })
            .collect();
        let mut c = Chorus {
            field,
            players: Vec::new(),
            t,
            night_from: t,
            nudge: 0.0,
            on: [true, true],
            chirps: Vec::new(),
            beat: 0.0,
            together: 0.0,
            period: 0.5,
            says: DUSK_F,
            air: DUSK_F,
            unison: 0.0,
            rng,
        };
        c.air = c.air_now();
        c.says = c.air;
        c
    }

    /// How far through the night (0 dusk .. 1 the small hours; past 1 the dawn and day before the next).
    pub fn night(&self) -> f64 {
        let s = (self.t - self.night_from).max(0.0);
        s / NIGHT_S
    }

    /// Whether it is day (between the night's end and the next dusk): the crickets are quiet.
    pub fn day(&self) -> bool {
        self.night() >= 1.0
    }

    fn air_now(&self) -> f32 {
        let n = self.night().min(1.0) as f32;
        let cool = LATE_F + (DUSK_F - LATE_F) * (-2.6 * n).exp();
        (cool + self.nudge).clamp(45.0, 95.0)
    }

    /// The field's cycle at the air's temperature (s).
    pub fn period_at(f: f32) -> f32 {
        60.0 / dolbear_rate(f)
    }

    fn period_of(&self, c: &Cricket) -> f32 {
        if self.on[1] {
            Chorus::period_at(self.air) * c.own
        } else {
            Chorus::period_at(65.0) * c.wild
        }
    }

    /// One step of `dt` seconds to the keeper's time `t`.
    pub fn step(&mut self, t: f64, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t = t;
        if self.night() * NIGHT_S >= NIGHT_S + DAY_S {
            self.night_from = t;
        }
        self.air = self.air_now();
        let day = self.day();
        let mut fired = Vec::new();
        for i in 0..self.field.len() {
            let p = self.period_of(&self.field[i]);
            let c = &mut self.field[i];
            c.phase += dt / p;
            if c.phase >= 1.0 {
                c.phase -= 1.0;
                c.phase = c.phase.min(0.5);
                if !day && t >= c.rest_until {
                    c.last = t;
                    fired.push(Chirp {
                        who: Who::Field(i),
                        t,
                        pulses: c.pulses,
                    });
                }
                // now and then a rest of a few seconds
                if self.rng.f() < 0.012 {
                    c.rest_until = t + 2.0 + self.rng.f() as f64 * 5.0;
                }
            }
        }
        for ch in &fired {
            self.hear(*ch, false);
        }
        self.chirps.extend(fired);
        self.measure(dt);
        // a phone gone: its cricket lingers a while, then gives up its leaf
        self.players
            .retain(|p| p.gone_at.is_none_or(|g| t - g < GONE_S));
    }

    /// The field hears a chirp made at `ch.t` (now or a moment ago): each cricket answers the first it hears
    /// in its cycle (Walker's two responses), a player's less surely.
    fn hear(&mut self, ch: Chirp, player: bool) {
        if !self.on[0] {
            return;
        }
        let ago = (self.t - ch.t).max(0.0) as f32;
        let k =
            ANSWER * 6.0 / (self.field.len() as f32 + 2.0) * if player { PLAYER_PULL } else { 1.0 };
        for i in 0..self.field.len() {
            if ch.who == Who::Field(i) {
                continue;
            }
            if player && self.rng.f() > HEARS_PLAYER {
                continue;
            }
            let p = self.period_of(&self.field[i]);
            let c = &mut self.field[i];
            // where it was in its cycle when the chirp was made
            let mut at = c.phase - ago / p;
            if at < 0.0 {
                if !player || ago > p * 1.5 {
                    // before its own last chirp: too late to answer
                    continue;
                }
                // a phone's chirp is told a moment late, stamped with when it was made: answered as if
                // heard then (the room hears it at once; only the screen hears it late)
                at = at.rem_euclid(1.0);
            }
            // the neighbour followed its own (at < 0.5): lengthen, a retard; the neighbour came first: shorten,
            // an advance. Each chirp heard moves it a share of the way, so a whole field's answers add up to
            // about Walker's single answer.
            c.phase -= k * (at * std::f32::consts::TAU).sin() / std::f32::consts::TAU;
        }
    }

    /// The field's beat and togetherness, the rate the chorus keeps and the temperature that rate says.
    fn measure(&mut self, dt: f32) {
        let (mut sx, mut sy, mut sp, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for c in &self.field {
            let a = c.phase * std::f32::consts::TAU;
            sx += a.cos();
            sy += a.sin();
            sp += self.period_of(c);
            n += 1.0;
        }
        if n > 0.0 {
            let beat = (sy.atan2(sx) / std::f32::consts::TAU).rem_euclid(1.0);
            self.together = (sx.hypot(sy) / n).clamp(0.0, 1.0);
            // the cycle the chorus really keeps: listening to each other they run a little off their own
            // rates, so it is read from how fast the beat goes round, held near their mean
            let own = sp / n;
            let mut d = beat - self.beat;
            d -= d.round();
            let kept = if dt > 0.0 && d > 0.0 && self.together > 0.5 {
                (dt / d).clamp(own * 0.85, own * 1.15)
            } else {
                own
            };
            let k = (dt * 0.4).min(1.0);
            self.period += (kept - self.period) * k;
            if !self.period.is_finite() || self.period <= 0.05 {
                self.period = own;
            }
            self.beat = beat;
        }
        // the rate kept: the field's cycle, and each singing player's own intervals
        let mut rate = 60.0 / self.period.max(0.05);
        let mut w = 1.0;
        for p in &self.players {
            if p.ni >= 3 && p.singing(self.t) && p.gone_at.is_none() {
                let k = p.ni.min(p.intervals.len());
                let mean: f32 = p.intervals[..k].iter().sum::<f32>() / k as f32;
                if mean > 0.15 {
                    rate += 60.0 / mean;
                    w += 1.0;
                }
            }
        }
        let says = dolbear_temp(rate / w);
        self.says += (says - self.says) * 0.05;
        if !self.says.is_finite() {
            self.says = self.air;
        }
        let mut sing = 0.0;
        let mut good = 0.0;
        for p in &self.players {
            // (a player counts once it has chirped a few times: one stray tap doesn't stop the band)
            if p.gone_at.is_none() && p.singing(self.t) && p.n >= 3 {
                sing += 1.0;
                good += p.offsets[..p.n.min(8)]
                    .iter()
                    .filter(|o| (**o - p.lag).abs() < IN_TIME)
                    .count() as f32
                    / p.n.clamp(1, 8) as f32;
            }
        }
        let u = if sing > 0.0 {
            self.together * (0.45 + 0.55 * good / sing)
        } else {
            self.together
        };
        self.unison += (u - self.unison) * 0.04;
    }

    /// The room: how many players are here, and how many of them are keeping the beat.
    pub fn room(&self, t: f64) -> (usize, usize) {
        let here = self.players.iter().filter(|p| p.gone_at.is_none()).count();
        let keeping = self
            .players
            .iter()
            .filter(|p| p.keeping(t, self.period))
            .count();
        (here, keeping)
    }

    /// When the field's beat next falls (keeper's clock).
    pub fn next_beat(&self) -> f64 {
        self.t + ((1.0 - self.beat) * self.period) as f64
    }

    /// Where a moment `t` falls in the beat: −0.5..0.5 of a cycle (0 on it).
    pub fn offset_at(&self, t: f64) -> f32 {
        let ph = self.beat + ((t - self.t) as f32) / self.period.max(0.05);
        let o = ph.rem_euclid(1.0);
        if o > 0.5 {
            o - 1.0
        } else {
            o
        }
    }

    /// A phone joined (seat, its own number): its cricket, on its old leaf if it had one.
    pub fn arrive(&mut self, seat: u8, id: u32) -> usize {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == id && id != 0) {
            p.seat = Some(seat);
            p.gone_at = None;
            return p.slot;
        }
        if let Some(p) = self.players.iter_mut().find(|p| p.seat == Some(seat)) {
            p.id = id;
            return p.slot;
        }
        let used: Vec<usize> = self.players.iter().map(|p| p.slot).collect();
        let slot = SLOT_ORDER.iter().copied().find(|s| !used.contains(s));
        let slot = match slot {
            Some(s) => s,
            None => {
                // full: the longest gone gives up its leaf
                let Some(i) = self
                    .players
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.gone_at.is_some())
                    .min_by(|a, b| {
                        a.1.gone_at
                            .partial_cmp(&b.1.gone_at)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|(i, _)| i)
                else {
                    return usize::MAX;
                };
                self.players.remove(i).slot
            }
        };
        self.players.push(Player::new(seat, id, slot, self.t));
        slot
    }

    /// A phone left (or its line dropped): its cricket stays a while, then goes back into the grass.
    pub fn depart(&mut self, seat: u8) {
        let t = self.t;
        for p in &mut self.players {
            if p.seat == Some(seat) {
                p.seat = None;
                p.gone_at = Some(t);
            }
        }
    }

    /// A player's chirp made at `t` (keeper's clock): judged against the beat, heard by the field. Returns
    /// whether it was in time.
    pub fn chirp_player(&mut self, seat: u8, t: f64, pulses: u8) -> Option<bool> {
        let off = self.offset_at(t);
        let i = self.players.iter().position(|p| p.seat == Some(seat))?;
        let p = &mut self.players[i];
        let gap = (t - p.last) as f32;
        if gap < 0.12 {
            // a second chirp on top of the last: one chirp
            return Some(p.in_time);
        }
        if gap < 3.0 {
            p.intervals[p.ni % 6] = gap;
            p.ni += 1;
        }
        p.last = t;
        p.offsets[p.n % 8] = off;
        p.n += 1;
        // a steady lag (the phones' and the screen's sound each a little late) is learned, up to a fifth of
        // a cycle late or a twentieth early
        if off.abs() < 0.35 {
            p.lag = (p.lag + (off - p.lag) * 0.2).clamp(-0.05, 0.2);
        }
        p.in_time = (off - p.lag).abs() < IN_TIME;
        p.streak = if p.in_time { p.streak + 1 } else { 0 };
        let slot = p.slot;
        let ok = p.in_time;
        let ch = Chirp {
            who: Who::Player(slot),
            t,
            pulses,
        };
        self.hear(ch, true);
        self.chirps.push(ch);
        Some(ok)
    }

    /// The chirps since last asked (for the picture and the sound).
    pub fn take_chirps(&mut self) -> Vec<Chirp> {
        std::mem::take(&mut self.chirps)
    }

    /// Scatters the field's beat (a rule switched off and on, so the change shows at once).
    pub fn scatter(&mut self) {
        for c in &mut self.field {
            c.phase = self.rng.f();
        }
    }

    pub fn player(&self, seat: u8) -> Option<&Player> {
        self.players.iter().find(|p| p.seat == Some(seat))
    }
}

/// The order leaves are given out in: the middle, then a leaf well out either side on the near vine, then
/// between, so the first few players stand well apart along the vines; each colour comes once before any comes twice
/// (`cel::coat`).
pub const SLOT_ORDER: [usize; PLAYERS] = [7, 2, 12, 4, 10, 1, 13, 5, 9, 3, 11, 6, 8, 0, 14];

#[cfg(test)]
mod tests {
    use super::*;

    fn run(c: &mut Chorus, from: f64, secs: f64) -> f64 {
        let mut t = from;
        while t < from + secs {
            t += 1.0 / 60.0;
            c.step(t, 1.0 / 60.0);
            c.take_chirps();
        }
        t
    }

    #[test]
    fn dolbear_both_ways() {
        assert_eq!(dolbear_rate(60.0), 80.0);
        assert_eq!(dolbear_rate(70.0), 120.0);
        assert_eq!(dolbear_rate(40.0), 40.0);
        // his own example: 100 a minute is 65 °F
        assert_eq!(dolbear_temp(100.0), 65.0);
    }

    #[test]
    fn the_field_falls_into_step_and_without_answering_does_not() {
        let mut c = Chorus::new(7, 0.0);
        let t = run(&mut c, 0.0, 12.0);
        assert!(c.together > 0.9, "together {}", c.together);
        c.on[0] = false;
        c.scatter();
        run(&mut c, t, 12.0);
        assert!(c.together < 0.6, "apart {}", c.together);
    }

    #[test]
    fn the_chorus_says_the_air() {
        let mut c = Chorus::new(3, 0.0);
        run(&mut c, 0.0, 30.0);
        assert!(
            (c.says - c.air).abs() < 2.5,
            "says {} air {}",
            c.says,
            c.air
        );
    }

    #[test]
    fn the_night_cools_and_slows() {
        let mut c = Chorus::new(5, 0.0);
        run(&mut c, 0.0, 2.0);
        let early = c.period;
        run(&mut c, 2.0, 110.0);
        assert!(c.period > early * 1.6, "{early} then {}", c.period);
    }

    #[test]
    fn a_player_in_time_is_judged_so_and_comes_back_to_its_leaf() {
        let mut c = Chorus::new(9, 0.0);
        let mut t = run(&mut c, 0.0, 10.0);
        let slot = c.arrive(4, 77);
        for _ in 0..6 {
            let b = c.next_beat();
            t = run(&mut c, t, b - t);
            assert_eq!(c.chirp_player(4, t, 8), Some(true));
        }
        c.depart(4);
        run(&mut c, t, 2.0);
        assert_eq!(c.arrive(9, 77), slot);
        assert!(c.chirp_player(4, t, 8).is_none());
    }

    #[test]
    fn leaves_are_never_given_twice() {
        let mut c = Chorus::new(1, 0.0);
        let mut seen = Vec::new();
        for s in 1..=15u8 {
            let slot = c.arrive(s, s as u32 * 10);
            assert!(!seen.contains(&slot));
            seen.push(slot);
        }
        assert_eq!(c.arrive(30, 999), usize::MAX);
        c.depart(3);
        assert!(c.arrive(31, 1000) < PLAYERS);
    }
}
