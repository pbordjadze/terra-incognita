//! The carousel itself: a school of herring and the orcas round it, on one shared clock.
//!
//! The rules are Similä and Ugarte's (1993) and Domenici et al.'s (2000), from Norwegian fjords: the whales
//! swim round and under the school, herding it into a tight ball close to the surface; they turn their white
//! undersides toward the fish and blow large bubbles; they slap the edge of the ball with the underside of
//! their flukes, and eat the stunned fish one by one. Here a ball's tightness (`dense`, 0 loose to 1 as tight
//! as it goes) rises while orcas are close all round it, circling, flashing and blowing, and falls through the
//! widest gap between them, where fish spill out; a tight ball rises toward the surface. A slap at a tight
//! ball stuns up to 15 herring (Wikipedia's figure for a successful slap) and loosens it a little.
//!
//! The keeper (alone, or the lowest seat in a room) runs this and sends it (`net.rs`); the others adopt it.
//! Every orca a person swims is theirs to move; the pod's own orcas (`POD`) fill the ring where no one is.

use std::f64::consts::{PI, TAU};

/// How many orcas circle at once: the friends who are here, and the pod's own for the rest.
pub const RING: usize = 4;
/// The pod's own orcas (slots `RING..RING + POD`), as many as the friends leave room for.
pub const POD: usize = 3;
/// Every orca that can be in the water: one a seat, then the pod's.
pub const ORCAS: usize = RING + POD;
/// The world's fixed step (s): every phone runs it on the same grid of the shared clock.
pub const STEP: f64 = 1.0 / 30.0;
/// A round's herding, then the rest while the school sinks away (seconds).
pub const ROUND: f64 = 75.0;
pub const REST: f64 = 9.0;
/// The school, in tin pieces (each stands for many fish).
pub const SCHOOL: f64 = 520.0;
/// A slap that lands at a tight ball stuns this many at most.
pub const MOST_STUN: u32 = 15;
/// Stunned fish are eaten one by one: the first this long after the slap, then one every `EAT_EVERY`.
pub const EAT_AFTER: f64 = 0.9;
pub const EAT_EVERY: f64 = 0.32;
/// A flash's and a slap's effect lasts this long (s).
pub const FLASH_FOR: f64 = 1.6;
pub const SLAP_FOR: f64 = 1.1;
/// The boil: the ball at its tightest, hard against the surface.
pub const BOIL_AT: f64 = 0.9;
/// It holds a little over five seconds, then sinks back over the last `BOIL_EASE`.
pub const BOIL_FOR: f64 = 9.0;
pub const BOIL_EASE: f64 = 3.0;
/// The keeper calls the boil this far ahead (s), so its word reaches every phone before the ball breaks
/// the surface and all of them see it at the same moment.
pub const BOIL_LEAD: f64 = 0.45;
/// How quickly an orca's `here` follows it coming and going (s): `look::way` times its blow and dive by it.
pub const HERE_TAU: f64 = 1.1;
/// A slap's star is drawn from this long after the tail struck (the lunge's stroke) until this long (s).
pub const STAR_FROM: f64 = 0.3;
pub const STAR_TO: f64 = 1.2;
/// Slaps remembered (their stunned fish are still drifting): a ring, so it never grows.
pub const SLAPS: usize = 12;
/// How many fish the round's gulls stand for, each.
pub const FISH_A_GULL: u32 = 12;
pub const MOST_GULLS: u32 = 40;

/// The rules, as the sheet's switches (`words::RULES` names them).
pub const CIRCLE: usize = 0;
pub const BELLY: usize = 1;
pub const BUBBLES: usize = 2;
pub const SLAP: usize = 3;

/// One orca: where it is round the ball and what it last did, in the shared clock.
#[derive(Clone, Copy, Debug)]
pub struct Orca {
    /// angle round the ball (radians, counter-clockwise seen from above), distance out from its centre and
    /// height against it (m), and angular speed (rad/s)
    pub a: f64,
    pub r: f64,
    pub y: f64,
    pub w: f64,
    /// last flash and slap (shared clock; far in the past if none)
    pub flash: f64,
    pub slap: f64,
    /// 0 gone .. 1 here: arriving and leaving fade through it
    pub here: f64,
    /// in the room or in the ring now (its `here` heads to 1), or leaving (to 0)
    pub on: bool,
}

impl Orca {
    pub fn new(a: f64) -> Orca {
        Orca {
            a,
            r: 12.0,
            y: 0.0,
            w: 0.25,
            flash: -99.0,
            slap: -99.0,
            here: 0.0,
            on: false,
        }
    }

    /// Flashing now: 0..1, rising quickly and then fading.
    pub fn flashing(&self, now: f64) -> f64 {
        pulse(now - self.flash, FLASH_FOR)
    }

    pub fn slapping(&self, now: f64) -> f64 {
        pulse(now - self.slap, SLAP_FOR)
    }
}

/// 0 before, a quick rise, then down to 0 at `span`.
pub fn pulse(age: f64, span: f64) -> f64 {
    if !(0.0..span).contains(&age) {
        return 0.0;
    }
    let up = (age / 0.12).min(1.0);
    up * (1.0 - age / span).powf(1.5)
}

/// A slap at the ball, and the stunned fish it made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Struck {
    pub id: u32,
    pub t: f64,
    /// which orca slapped (its slot)
    pub by: u8,
    /// the angle round the ball it struck at
    pub a: f64,
    /// how many it stunned
    pub n: u32,
    /// struck during the boil
    pub big: bool,
}

impl Struck {
    /// The same slap, told twice (by its own word and again in a world, its time rounded or shifted by a
    /// clock taken up).
    pub fn same(&self, o: &Struck) -> bool {
        self.id == o.id && (self.t - o.t).abs() < 1.0
    }

    /// How many of its fish are eaten by `now`.
    pub fn eaten(&self, now: f64) -> u32 {
        let k = ((now - self.t - EAT_AFTER) / EAT_EVERY).floor() + 1.0;
        (k.max(0.0) as u32).min(self.n)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Herd,
    Rest,
}

/// What a phone's finger asks of its own orca.
#[derive(Clone, Copy, Debug, Default)]
pub struct Steer {
    /// where the finger holds it: an angle round the ball and a distance out
    pub to: Option<(f64, f64)>,
}

/// The shared world: the school, the round and the pod. Everything a follower adopts from the keeper.
#[derive(Clone, Debug)]
pub struct Sea {
    pub round: u32,
    pub t0: f64,
    pub phase: Phase,
    pub ended: f64,
    /// the ball's tightness, 0..1, and how many tin herring are left in it
    pub dense: f64,
    pub school: f64,
    /// the widest gap's angle and how much leaks through it (0..1)
    pub gap: f64,
    pub leak: f64,
    /// the ball's slow turn (radians): it mills as the whales circle
    pub mill: f64,
    /// fish eaten this round, and how many gulls the last round left on the water
    pub eaten: u32,
    pub last_gulls: u32,
    /// when the boil came this round (or far past)
    pub boil: f64,
    pub on: [bool; 4],
    pub orcas: [Orca; ORCAS],
    pub slaps: [Struck; SLAPS],
    /// this phone's own slap, asked of the keeper and not yet told back (id 0 if none): its star is drawn
    /// at once from the time and angle the keeper will give it (`school::stars`)
    pub asked: Struck,
    next_slap: u32,
    /// eaten counted from slaps that have left `slaps`
    eaten_gone: u32,
    /// the next step's time on the shared clock: the world moves only on `STEP`s, so phones at any frame
    /// rate see the same thing happen at the same moment
    pub next: f64,
}

impl Sea {
    pub fn new(now: f64) -> Sea {
        let mut orcas = [Orca::new(0.0); ORCAS];
        for (i, o) in orcas.iter_mut().enumerate() {
            o.a = i as f64 * TAU / 4.0 + 0.4;
        }
        // you, and the pod's three, already circling
        for i in [0, RING, RING + 1, RING + 2] {
            orcas[i].on = true;
            orcas[i].here = 1.0;
        }
        orcas[RING].a = orcas[0].a + PI * 0.5;
        orcas[RING + 1].a = orcas[0].a + PI;
        orcas[RING + 2].a = orcas[0].a + PI * 1.5;
        let mut s = Sea {
            round: 1,
            t0: now,
            phase: Phase::Herd,
            ended: -99.0,
            dense: 0.22,
            school: SCHOOL,
            gap: 0.0,
            leak: 0.0,
            mill: 0.0,
            eaten: 0,
            last_gulls: 0,
            boil: -99.0,
            on: [true; 4],
            orcas,
            slaps: [Struck::default(); SLAPS],
            asked: Struck::default(),
            next_slap: 1,
            eaten_gone: 0,
            next: now,
        };
        let ring = s.ring_r();
        for o in &mut s.orcas {
            o.r = ring;
        }
        s
    }

    /// The ball's radius across (m): wide and loose, small and tight, smaller as it is eaten.
    pub fn radius(&self) -> f64 {
        let left = (self.school / SCHOOL).clamp(0.08, 1.0).cbrt();
        (2.8 + 6.0 * (1.0 - self.dense)) * left
    }

    /// Its half height: a loose school is a wide lens, a tight one round.
    pub fn half_height(&self) -> f64 {
        self.radius() * (0.5 + 0.45 * self.dense)
    }

    /// Its centre's depth (m, negative down): deep while loose, up against the surface when tight.
    pub fn depth(&self, now: f64) -> f64 {
        let up = smooth((self.dense - 0.12) / 0.8);
        let mut y = -14.0 + 11.5 * up;
        if self.phase == Phase::Rest {
            y -= 10.0 * smooth((now - self.ended) / (REST * 0.8));
        }
        y.min(-self.half_height() - 0.25)
    }

    /// Where the ring wants to be: a little outside the ball.
    pub fn ring_r(&self) -> f64 {
        self.radius() + 4.4
    }

    pub fn boiling(&self, now: f64) -> f64 {
        let age = now - self.boil;
        if !(0.0..BOIL_FOR).contains(&age) {
            return 0.0;
        }
        smooth(age / 0.6) * smooth((BOIL_FOR - age) / BOIL_EASE)
    }

    /// The round's gulls on the water now (a gull for every few fish eaten).
    pub fn gulls(&self) -> u32 {
        (self.eaten / FISH_A_GULL).min(MOST_GULLS)
    }

    /// How many of the people's ring places are taken, by seat.
    pub fn people(&self) -> usize {
        self.orcas[..RING].iter().filter(|o| o.on).count()
    }

    /// The slots whose orca is in the water, partly or wholly.
    pub fn in_water(&self) -> impl Iterator<Item = usize> + '_ {
        (0..ORCAS).filter(|&i| self.orcas[i].here > 0.001 || self.orcas[i].on)
    }

    /// Seats here now (alone: you as seat 0): their orcas join, the rest go, and the pod's fill the ring.
    pub fn seat(&mut self, seats: &[u8], now: f64) {
        let mut want = [false; RING];
        for &s in seats {
            if (s as usize) < RING {
                want[s as usize] = true;
            }
        }
        let ring = self.ring_r();
        for i in 0..RING {
            let o = &mut self.orcas[i];
            if want[i] && !o.on {
                // a newcomer comes up from the deep, behind the ball
                o.on = true;
                o.here = o.here.min(0.02);
                o.r = ring + 9.0;
                o.y = -14.0;
                o.a = PI * 0.5 + 0.3 * i as f64;
                o.flash = now;
            } else if !want[i] && o.on {
                o.on = false;
            }
        }
        let pod = RING.saturating_sub(self.people()).min(POD);
        for k in 0..POD {
            let o = &mut self.orcas[RING + k];
            let on = k < pod;
            if on && !o.on {
                o.on = true;
                o.r = ring + 9.0;
                o.y = -14.0;
            }
            o.on = on;
        }
    }

    /// A follower's step between the keeper's messages: the orcas come and go and the pod swims on as last
    /// told; the ball, the round and the slaps are the keeper's.
    pub fn follow(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        for (i, o) in self.orcas.iter_mut().enumerate() {
            let goal = if o.on { 1.0 } else { 0.0 };
            o.here += (goal - o.here) * (1.0 - (-dt / HERE_TAU).exp());
            if (o.here - goal).abs() < 0.002 {
                o.here = goal;
            }
            if i >= RING {
                o.a = wrap(o.a + o.w * dt);
            }
        }
        self.mill = wrap(self.mill + (0.08 + 0.22 * self.dense) * dt);
    }

    /// The next step due by `now`, if one is: its time on the grid. A phone far behind (asleep, a clock
    /// taken up) skips ahead rather than racing through what it missed.
    pub fn due(&mut self, now: f64) -> Option<f64> {
        if !now.is_finite() || self.next > now {
            return None;
        }
        if now - self.next > 0.5 {
            let k = ((now - self.next) / STEP).floor() - 2.0;
            self.next += k.max(0.0) * STEP;
        }
        let t = self.next;
        self.next += STEP;
        Some(t)
    }

    /// Every time the sea holds moved by `by` (a clock taken up or let go), so nothing jumps.
    pub fn shift(&mut self, by: f64) {
        if !by.is_finite() || by == 0.0 {
            return;
        }
        self.t0 += by;
        self.next += by;
        self.ended += by;
        self.boil += by;
        for o in &mut self.orcas {
            o.flash += by;
            o.slap += by;
        }
        for s in &mut self.slaps {
            s.t += by;
        }
        self.asked.t += by;
    }

    /// One step of the keeper's world: the pod, the ball, the round. `mine` is the slot this phone swims.
    pub fn run(&mut self, now: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        for o in &mut self.orcas {
            let goal = if o.on { 1.0 } else { 0.0 };
            o.here += (goal - o.here) * (1.0 - (-dt / HERE_TAU).exp());
            if (o.here - goal).abs() < 0.002 {
                o.here = goal;
            }
        }
        self.pod(now, dt);
        self.herd(now, dt);
        self.rounds(now);
    }

    /// How far orca `i` is from the middle of its gap in the ring (radians, + ahead): the half difference
    /// of the nearest ahead and the nearest behind, of all the others in the ring.
    pub fn off_centre(&self, i: usize) -> f64 {
        let me = self.orcas[i].a;
        let (mut ahead, mut behind) = (TAU, TAU);
        for (j, o) in self.orcas.iter().enumerate() {
            if j == i || !o.on {
                continue;
            }
            let d = wrap(o.a - me);
            if d.abs() < 1e-6 {
                continue;
            }
            if d > 0.0 {
                ahead = ahead.min(d);
            } else {
                behind = behind.min(-d);
            }
        }
        if ahead >= TAU {
            ahead = PI;
        }
        if behind >= TAU {
            behind = PI;
        }
        (ahead - behind) * 0.5
    }

    /// The pod's own orcas: each swims to the middle of the gap it is in, round the ball, close in, and
    /// flashes and slaps on its own time.
    fn pod(&mut self, now: f64, dt: f64) {
        let ring = self.ring_r();
        for k in 0..POD {
            let i = RING + k;
            if !self.orcas[i].on && self.orcas[i].here <= 0.0 {
                continue;
            }
            let centre = self.off_centre(i);
            let o = &mut self.orcas[i];
            let circling = self.on[CIRCLE] && o.on;
            let base = if circling { 3.4 / o.r.max(3.0) } else { 0.0 };
            let w_goal = base + centre * if circling { 0.9 } else { 0.0 };
            o.w += (w_goal - o.w) * (1.0 - (-dt / 0.8).exp());
            o.a = wrap(o.a + o.w * dt);
            let r_goal = if !o.on {
                ring + 16.0
            } else if circling {
                ring + 0.6 * (now * 0.7 + k as f64 * 2.1).sin()
            } else {
                ring + 8.0
            };
            o.r += (r_goal - o.r) * (1.0 - (-dt / 1.6).exp());
            let y_goal = if o.on {
                1.6 * (now * 0.45 + k as f64 * 1.7).sin()
            } else {
                -16.0
            };
            o.y += (y_goal - o.y) * (1.0 - (-dt / 1.4).exp());
            if o.on && self.phase == Phase::Herd {
                self.pod_acts(k, now, dt);
            }
        }
    }

    /// A pod orca's own time to flash and to slap: a beat that drifts, different for each.
    fn pod_acts(&mut self, k: usize, now: f64, dt: f64) {
        let i = RING + k;
        let beat = 2.6 + 0.7 * k as f64;
        let off = k as f64 * 1.13 + self.round as f64 * 0.37;
        if (now + off).rem_euclid(beat) < dt && self.dense > 0.15 && self.dense < 0.97 {
            self.orcas[i].flash = now;
        }
        let sbeat = 4.6 + 1.3 * k as f64;
        if self.dense > 0.8
            && (now + off * 1.7).rem_euclid(sbeat) < dt
            && now - self.orcas[i].slap > 2.5
        {
            self.orcas[i].slap = now;
            let a = self.orcas[i].a;
            self.strike(i as u8, a, now);
        }
    }

    /// How well each way out of the ball is guarded: the nearest orca's closeness, by angle.
    fn guard(&self, phi: f64) -> f64 {
        let r_ball = self.radius();
        let mut g: f64 = 0.0;
        for o in &self.orcas {
            if o.here <= 0.01 {
                continue;
            }
            let close = (1.0 - (o.r - r_ball - 3.8) / 7.0).clamp(0.0, 1.0);
            let moving = (o.w.abs() * o.r / 1.2).clamp(0.25, 1.0);
            let d = wrap(phi - o.a) / 1.0;
            g = g.max(close * moving * o.here * (-d * d).exp());
        }
        g
    }

    /// The ball: tighter where it is guarded all round, flashed and bubbled at; looser through its gap.
    fn herd(&mut self, now: f64, dt: f64) {
        const WAYS: usize = 24;
        let mut sum = 0.0;
        let mut least = (2.0, 0.0);
        for k in 0..WAYS {
            let phi = k as f64 * TAU / WAYS as f64;
            let g = self.guard(phi);
            sum += g;
            if g < least.0 {
                least = (g, phi);
            }
        }
        let cover = sum / WAYS as f64;
        let leak = ((0.62 - least.0) / 0.62).clamp(0.0, 1.0);
        self.gap = least.1;
        self.leak += (leak - self.leak) * (1.0 - (-dt / 0.6).exp());
        let mut flash = 0.0;
        let mut blow = 0.0;
        let mut lunge = 0.0;
        for o in &self.orcas {
            if o.here <= 0.01 {
                continue;
            }
            let near = (1.0 - (o.r - self.radius() - 2.2) / 9.0).clamp(0.0, 1.0);
            let f = o.flashing(now) * near * o.here;
            if self.on[BELLY] {
                flash += f;
            }
            if self.on[BUBBLES] {
                blow += f;
            }
            lunge += o.slapping(now) * o.here;
        }
        let herding = self.phase == Phase::Herd;
        let mut dd = if herding {
            0.045 * cover + 0.05 * flash + 0.035 * blow - 0.05 * self.leak - 0.016
        } else {
            -0.15
        };
        if !self.on[SLAP] {
            dd -= 0.05 * lunge;
        }
        let after = now - self.boil - BOIL_FOR + BOIL_EASE;
        if self.boiling(now) > 0.0 && after < 0.0 {
            dd = dd.max(0.0);
        } else if herding && (0.0..BOIL_EASE + 4.0).contains(&after) {
            // the boil spent: the ball slackens and sinks back a little, slowly, before the ring takes it up
            dd -= 0.035;
        }
        self.dense = (self.dense + dd * dt).clamp(0.0, 1.0);
        if herding {
            let spill = self.leak * self.leak * 7.0 * (1.0 - 0.6 * self.dense);
            self.school = (self.school - spill * dt).max(0.0);
        }
        // the ball mills with the whales round it
        self.mill = wrap(self.mill + (0.08 + 0.22 * self.dense) * dt);
        if herding && self.dense >= BOIL_AT && now - self.boil > BOIL_FOR + 14.0 {
            self.boil = now + BOIL_LEAD;
        }
    }

    fn rounds(&mut self, now: f64) {
        match self.phase {
            Phase::Herd => {
                if now - self.t0 > ROUND || self.school < 40.0 {
                    self.phase = Phase::Rest;
                    self.ended = now;
                }
            }
            Phase::Rest => {
                if now - self.ended > REST {
                    self.last_gulls = self.gulls();
                    self.round += 1;
                    self.t0 = now;
                    self.phase = Phase::Herd;
                    self.dense = 0.16;
                    self.school = SCHOOL;
                    self.eaten = 0;
                    self.eaten_gone = 0;
                    // far past on this clock (an absolute time would leave the friends' sanity checks)
                    self.boil = now - 99.0;
                    self.slaps = [Struck::default(); SLAPS];
                }
            }
        }
        let mut live = 0;
        for s in &self.slaps {
            if s.id != 0 {
                live += s.eaten(now);
            }
        }
        self.eaten = self.eaten_gone + live;
    }

    /// A slap at the ball by orca `by`, at angle `a`: the keeper decides what it stunned.
    pub fn strike(&mut self, by: u8, a: f64, now: f64) -> Option<Struck> {
        if (by as usize) < ORCAS {
            self.orcas[by as usize].slap = now;
        }
        if self.phase != Phase::Herd {
            return None;
        }
        let big = self.boiling(now) > 0.2;
        let n = if self.on[SLAP] {
            let k = smooth((self.dense - 0.4) / 0.5);
            let n = (MOST_STUN as f64 * k).round() as u32;
            if big {
                MOST_STUN
            } else {
                n
            }
        } else {
            0
        };
        let n = n.min(self.school as u32);
        self.school -= n as f64;
        self.dense = (self.dense - if big { 0.015 } else { 0.035 }).max(0.0);
        let s = Struck {
            id: self.next_slap,
            t: now,
            by,
            a: wrap(a),
            n,
            big,
        };
        self.next_slap = self.next_slap.wrapping_add(1).max(1);
        self.remember(s, now);
        Some(s)
    }

    /// A slap told by the keeper (or struck here): kept once, the oldest let go.
    pub fn remember(&mut self, s: Struck, now: f64) {
        if s.id == 0 || self.slaps.iter().any(|k| k.same(&s)) {
            return;
        }
        let i = (0..SLAPS)
            .min_by(|&a, &b| self.slaps[a].t.total_cmp(&self.slaps[b].t))
            .unwrap_or(0);
        let old = self.slaps[i];
        if old.id != 0 {
            self.eaten_gone += old.eaten(now);
        }
        self.slaps[i] = s;
        if (s.by as usize) < ORCAS {
            self.orcas[s.by as usize].slap = self.orcas[s.by as usize].slap.max(s.t);
        }
    }

    /// This phone's slap, asked of the keeper by orca `by` at angle `a` at `now`.
    pub fn ask(&mut self, by: u8, a: f64, now: f64) {
        self.asked = Struck {
            id: u32::MAX,
            t: now,
            by,
            a: wrap(a),
            n: 0,
            big: false,
        };
    }

    /// The fish still stunned at `now`: (slap, how many eaten so far).
    pub fn stunned(&self, now: f64) -> impl Iterator<Item = (&Struck, u32)> + '_ {
        self.slaps
            .iter()
            .filter(move |s| s.id != 0 && s.eaten(now) < s.n)
            .map(move |s| (s, s.eaten(now)))
    }

    /// Steer the orca this phone swims: toward the finger if it holds one, else round the ring.
    pub fn swim(&mut self, i: usize, steer: Steer, dt: f64, now: f64) {
        let ring = self.ring_r();
        if i >= ORCAS {
            return;
        }
        // left to itself it keeps to the middle of its gap, so no two orcas swim one on the other
        let centre = self.off_centre(i);
        let o = &mut self.orcas[i];
        let dt = dt.clamp(0.0, 0.25);
        let (w_goal, r_goal) = match steer.to {
            Some((a, r)) => {
                let e = wrap(a - o.a);
                let most = 5.0 / o.r.max(3.0);
                (
                    (e * 2.4).clamp(-most, most),
                    r.clamp(ring - 2.0, ring + 14.0),
                )
            }
            None => (3.4 / o.r.max(3.0) + (0.6 * centre).clamp(-0.25, 0.35), ring),
        };
        o.w += (w_goal - o.w) * (1.0 - (-dt / 0.45).exp());
        o.a = wrap(o.a + o.w * dt);
        o.r += (r_goal - o.r) * (1.0 - (-dt / 0.9).exp());
        let y_goal = 1.2 * (now * 0.5 + i as f64).sin();
        o.y += (y_goal - o.y) * (1.0 - (-dt / 1.2).exp());
    }
}

/// An angle brought into -π..π.
pub fn wrap(a: f64) -> f64 {
    if !a.is_finite() {
        return 0.0;
    }
    (a + PI).rem_euclid(TAU) - PI
}

pub fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alone, the pod and an orca left circling bring the ball tight within the round.
    #[test]
    fn the_pod_tightens_the_ball() {
        let mut s = Sea::new(0.0);
        s.seat(&[0], 0.0);
        let mut t = 0.0;
        let mut most: f64 = 0.0;
        while t < 40.0 {
            s.swim(0, Steer::default(), 1.0 / 30.0, t);
            s.run(t, 1.0 / 30.0);
            most = most.max(s.dense);
            t += 1.0 / 30.0;
        }
        assert!(most > 0.6, "the ball only reached {most}");
        assert!(s.eaten > 0);
    }

    /// With no one circling, the ball comes apart.
    #[test]
    fn without_the_ring_it_loosens() {
        let mut s = Sea::new(0.0);
        s.on[CIRCLE] = false;
        s.on[BELLY] = false;
        s.on[BUBBLES] = false;
        let mut t = 0.0;
        while t < 30.0 {
            s.swim(
                0,
                Steer {
                    to: Some((0.0, 30.0)),
                },
                1.0 / 30.0,
                t,
            );
            s.run(t, 1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        assert!(s.dense < 0.1, "still {}", s.dense);
    }
}

#[cfg(test)]
mod steps {
    use super::*;

    /// What a run did: the ball's tightness, the fish eaten, each slap (id, time, who), each flash.
    type Played = (f64, u32, Vec<(u32, f64, u8)>, [f64; ORCAS]);

    /// The world run by frames of `fps`, stepped on the shared grid: what it did by `secs`.
    fn played(fps: f64, secs: f64) -> Played {
        let mut s = Sea::new(0.0);
        s.seat(&[0], 0.0);
        let mut frame = 0u32;
        loop {
            let now = frame as f64 / fps;
            if now > secs {
                break;
            }
            while let Some(t) = s.due(now) {
                s.swim(0, Steer::default(), STEP, t);
                s.run(t, STEP);
            }
            frame += 1;
        }
        let slaps = s.slaps.iter().map(|k| (k.id, k.t, k.by)).collect();
        let flashes = std::array::from_fn(|i| s.orcas[i].flash);
        (s.dense, s.eaten, slaps, flashes)
    }

    /// Phones at 24, 30, 60 and 120 frames a second see the same slaps and flashes at the same moments.
    #[test]
    fn every_frame_rate_agrees() {
        let a = played(30.0, 45.0);
        assert!(a.1 > 0, "nothing was eaten");
        for fps in [24.0, 60.0, 120.0, 97.0] {
            let b = played(fps, 45.0);
            assert_eq!(a.0, b.0, "tightness at {fps}");
            assert_eq!(a.1, b.1, "eaten at {fps}");
            assert_eq!(a.2, b.2, "slaps at {fps}");
            assert_eq!(a.3, b.3, "flashes at {fps}");
        }
    }
}
