//! What this phone shows of the pond: the ripples each call and chuck leaves, where the females and the
//! bat are drawn (eased toward what the keeper says, so a late word never jumps), the chucks still to play
//! for a call heard from afar, and one flash's picture of all of it (`paint`).

use crate::bat;
use crate::plate::FLASH_HZ;
use crate::pond::{Call, Mode, Phase, Pond, CLASP, COMING, GAP, NIGHT, RAIN, SLOTS, WHINE};
use crate::scene::{self, Pose, View, BANK};
use std::collections::VecDeque;
use toy_kit::paint::Painter;

/// A ring spreading on the water: about whose frog (or a raindrop's own place), born when, how strong.
#[derive(Clone, Copy)]
pub struct Ripple {
    pub slot: usize,
    pub at: Option<[f64; 2]>,
    pub born: f64,
    pub amp: f64,
}

/// How fast a ripple spreads (cm/s) and how long it lasts (s).
const SPREAD: f64 = 6.0;
const LASTS: f64 = 2.6;
const MOST_RIPPLES: usize = 64;

pub struct Look {
    pub ripples: VecDeque<Ripple>,
    pub females: Vec<[f64; 2]>,
    pub bat: Option<[f64; 3]>,
    bat_from: [f64; 3],
    bat_phase: Option<Phase>,
    /// when `follow` last ran (the bat's age is the pond's then)
    followed: f64,
    /// chucks already played of each frog's call, and when the last
    pub played: [u8; SLOTS],
    pub last: [f64; SLOTS],
    pub start: [f64; SLOTS],
    /// each friend's own lamp over their frog (0 out, 1 lit), whose frogs are friends' now, and when
    /// each friend came and went
    pub lamp: [f64; SLOTS],
    pub friend: [bool; SLOTS],
    pub came: [f64; SLOTS],
    pub left: [f64; SLOTS],
}

/// How long a friend's frog takes to dive off when they go (s).
pub const SINK: f64 = 0.6;

/// The leap of a friend's frog who went, as the flashes find it: (the flash after the going, how far
/// far (cm: toward the lens and in toward the middle), how high (cm), how far the nose is
/// down (radians)).
const DIVE: [(f64, f64, f64, f64); 3] = [
    (0.0, 0.4, 0.3, -0.35),
    (2.0, 3.4, 0.9, 0.0),
    (4.0, 6.6, 0.3, 0.55),
];

impl Default for Look {
    fn default() -> Look {
        Look {
            ripples: VecDeque::with_capacity(MOST_RIPPLES),
            females: Vec::with_capacity(4),
            bat: None,
            bat_from: [0.0, 13.0, 72.0],
            bat_phase: None,
            followed: 0.0,
            played: [0; SLOTS],
            last: [-10.0; SLOTS],
            start: [-10.0; SLOTS],
            lamp: [0.0; SLOTS],
            friend: [false; SLOTS],
            came: [-10.0; SLOTS],
            left: [-10.0; SLOTS],
        }
    }
}

/// A frog's place in this phone's view: yours in front.
pub fn view_of(slot: usize, me: usize) -> usize {
    (slot + SLOTS - me % SLOTS) % SLOTS
}

/// The vocal sac at `now`: blown up for the whine, a jolt each chuck, then let down.
pub fn sac(call: Option<Call>, now: f64) -> f64 {
    let Some(c) = call else { return 0.0 };
    let a = now - c.start;
    if a < 0.0 {
        return 0.0;
    }
    if a < WHINE {
        // (it fills evenly through the whole whine, so each of its five flashes finds it a size bigger)
        return 0.12 + 0.88 * (a / WHINE).min(1.0);
    }
    let ch = a - WHINE;
    let k = (ch / GAP) as u8;
    if k < c.chucks {
        return 0.86 + 0.18 * (-(ch % GAP) / 0.02).exp();
    }
    if !c.done {
        return 0.86;
    }
    let after = a - c.end();
    0.86 * (-after / 0.12).exp()
}

/// The dawn's light (0 night, 1 grey morning), from the end of the chorus through the rain.
pub fn dawn(clock: f64) -> f64 {
    let up = ((clock - (NIGHT - 10.0)) / 11.0).clamp(0.0, 1.0);
    let down = ((NIGHT + RAIN - clock) / (RAIN - 1.0)).clamp(0.0, 1.0);
    let x = up.min(down);
    x * x * (3.0 - 2.0 * x)
}

/// The rain (0..1) between the nights.
pub fn rain(clock: f64) -> f64 {
    let u = (clock - NIGHT - 1.0) / (RAIN - 1.5);
    if (0.0..=1.0).contains(&u) {
        (u * std::f64::consts::PI).sin().powf(0.6)
    } else {
        0.0
    }
}

impl Look {
    pub fn ripple(&mut self, slot: usize, at: Option<[f64; 2]>, now: f64, amp: f64) {
        if self.ripples.len() >= MOST_RIPPLES {
            self.ripples.pop_front();
        }
        self.ripples.push_back(Ripple {
            slot,
            at,
            born: now,
            amp,
        });
    }

    /// Who are friends now (`people` but this phone's own frog): which came and which went, for the
    /// arrival and the leaving to be seen; `moved` (this phone's seat changed) only takes the new list.
    /// Returns (came, went) as bit sets of slots.
    pub fn friends(
        &mut self,
        people: &[bool; SLOTS],
        me: usize,
        now: f64,
        moved: bool,
    ) -> (u8, u8) {
        let (mut came, mut went) = (0u8, 0u8);
        for s in 0..SLOTS {
            let f = people[s] && s != me;
            if moved {
                // (the frogs traded slots: every friend's lamp comes up anew where they are now)
                self.lamp[s] = 0.0;
            } else if f != self.friend[s] {
                if f {
                    self.came[s] = now;
                    came |= 1 << s;
                } else {
                    self.left[s] = now;
                    went |= 1 << s;
                }
                self.ripple(s, None, now, if f { 1.6 } else { 0.8 });
            }
            self.friend[s] = f;
        }
        (came, went)
    }

    /// Whether a friend's frog went under lately (so its going is not the bat's).
    pub fn sinking(&self, slot: usize, now: f64) -> bool {
        slot < SLOTS && now - self.left[slot] < SINK + 4.0
    }

    /// The chucks due now of calls this phone didn't make itself (a friend's, a frog no one plays).
    pub fn due_chucks(&mut self, pond: &Pond, me: usize, now: f64) -> Vec<usize> {
        let mut out = Vec::new();
        for s in 0..SLOTS {
            let Some(c) = pond.frogs[s].call else {
                continue;
            };
            if (c.start - self.start[s]).abs() > 1e-9 {
                self.start[s] = c.start;
                self.played[s] = 0;
            }
            if s == me {
                continue;
            }
            let due = c.start + WHINE + self.played[s] as f64 * GAP;
            if self.played[s] < c.chucks && now >= due && now >= self.last[s] + GAP * 0.9 {
                self.played[s] += 1;
                self.last[s] = now;
                out.push(s);
            }
        }
        out
    }

    /// Eases the drawn females and bat toward where the pond says they are.
    pub fn follow(&mut self, pond: &Pond, v: &View, me: usize, now: f64, dt: f64) {
        self.followed = now;
        let k = 1.0 - (-dt / 0.35).exp();
        if self.females.len() != pond.females.len() {
            self.females = pond.females.iter().map(|q| female_at(q, v, me)).collect();
        }
        for (d, q) in self.females.iter_mut().zip(&pond.females) {
            let t = female_at(q, v, me);
            d[0] += (t[0] - d[0]) * k;
            d[1] += (t[1] - d[1]) * k;
        }
        let Some(b) = pond.bat else {
            self.bat = None;
            self.bat_phase = None;
            return;
        };
        let prey = v.place(view_of(b.to, me));
        if self.bat_phase != Some(b.phase) && b.phase != Phase::Circle {
            // (the stalk starts from wherever the circling bat is drawn; the getaway from the strike's
            // foot, or from wherever it was when it gave up)
            let drawn = self.bat.unwrap_or([0.0, 13.0, 72.0]);
            let foot = bat::bat_at(Phase::Stalk, crate::pond::STALK, prey, drawn);
            let struck = self.bat_phase == Some(Phase::Stalk) && drawn[1] < foot[1] + 2.0;
            self.bat_from = if struck { foot } else { drawn };
        }
        self.bat_phase = Some(b.phase);
        let t = bat::bat_at(b.phase, b.age, prey, self.bat_from);
        // (the strike and the getaway are fast: followed closely, or the flashes would find a smear)
        let kb = if b.phase == Phase::Circle {
            k
        } else {
            1.0 - (-dt / 0.02).exp()
        };
        self.bat = Some(match self.bat {
            Some(c) => [
                c[0] + (t[0] - c[0]) * kb,
                c[1] + (t[1] - c[1]) * kb,
                c[2] + (t[2] - c[2]) * kb,
            ],
            None => t,
        });
    }

    /// How much the water rocks about a frog now (his own ripples).
    fn wave(&self, slot: usize, now: f64) -> f64 {
        self.ripples
            .iter()
            .filter(|r| r.slot == slot && r.at.is_none())
            .map(|r| r.amp * (-(now - r.born).max(0.0) / 0.6).exp() * ((now - r.born) * 40.0).sin())
            .sum::<f64>()
            .clamp(-1.5, 1.5)
    }

    pub fn lamps(&mut self, dt: f64) {
        let k = (dt / 0.9).clamp(0.0, 1.0);
        for s in 0..SLOTS {
            let to = if self.friend[s] { 1.0 } else { 0.0 };
            self.lamp[s] += (to - self.lamp[s]) * k;
        }
    }

    pub fn age(&mut self, now: f64) {
        while self
            .ripples
            .front()
            .is_some_and(|r| now - r.born > LASTS || now < r.born - 1.0)
        {
            self.ripples.pop_front();
        }
    }

    /// One flash: everything as it is at `now`, far to near.
    pub fn paint(&self, p: &mut Painter, v: &View, pond: &Pond, me: usize, now: f64) {
        scene::town(p, v, now);
        scene::bank(p, v);
        scene::specks(p, v);
        for r in &self.ripples {
            let c = r.at.unwrap_or_else(|| v.place(view_of(r.slot, me)));
            let age = now - r.born;
            if age >= 0.0 {
                let lit = if r.slot < SLOTS {
                    self.lamp[r.slot]
                } else {
                    0.0
                };
                let amp = r.amp * (-age / 0.75).exp() * (1.0 + 0.9 * lit);
                scene::ring(p, v, c, 0.4 + SPREAD * age, amp);
                if r.at.is_none() {
                    scene::ring(p, v, c, 0.2 + SPREAD * 0.7 * age, amp * 0.6);
                }
            }
        }
        // the frogs, the females and the nests, the farthest first
        let mut order: Vec<(f64, u8, usize)> = Vec::with_capacity(32);
        for s in 0..SLOTS {
            let c = v.place(view_of(s, me));
            order.push((c[1], 0, s));
            for k in 0..pond.frogs[s].nests as usize {
                order.push((scene::nest_at(c, k)[1], 1, s * 16 + k));
            }
        }
        for (i, f) in self.females.iter().enumerate() {
            order.push((f[1], 2, i));
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, kind, i) in order {
            match kind {
                0 => self.frog(p, v, pond, i, me, now),
                1 => {
                    let (s, k) = (i / 16, i % 16);
                    let c = v.place(view_of(s, me));
                    scene::foam(p, v, scene::nest_at(c, k), 1.0, (s * 16 + k) as u64 + 7);
                }
                _ => scene::female(
                    p,
                    v,
                    self.females[i],
                    now * 5.0 + i as f64 * 2.0,
                    40 + i as u64,
                ),
            }
        }
        if let (Some(mut b), Some(ph)) = (self.bat, self.bat_phase) {
            let mut striking = false;
            if let Some(q) = pond.bat.filter(|q| q.phase != Phase::Circle) {
                // (the strike and the getaway where they are at this flash's instant: fast things,
                // found exactly, so their images fall evenly apart)
                let prey = v.place(view_of(q.to, me));
                let mut age = (q.age + now - self.followed).max(0.0);
                let dive = crate::pond::STALK - bat::DIVE;
                if q.phase == Phase::Stalk && age > dive {
                    // (each flash of the strike finds it a whole step lower: the steps counted in
                    // flashes from the strike's start, so none falls between two)
                    let steps = (bat::DIVE * FLASH_HZ).round();
                    let k0 = ((now - (age - dive)) * FLASH_HZ - 1e-6).ceil();
                    let k = ((now * FLASH_HZ).round() - k0).clamp(0.0, steps);
                    age = dive + bat::DIVE * k / steps;
                    striking = true;
                }
                striking |= q.phase == Phase::Leave && age < bat::HOLD;
                b = bat::bat_at(q.phase, age, prey, self.bat_from);
            }
            // (in the strike its wings are held up: the same shape each flash, lower each time)
            let flap = if striking {
                1.1
            } else {
                now * std::f64::consts::TAU * 9.0
            };
            bat::bat(p, v, b, flap, ph);
        }
        self.rain(p, v, pond.clock, now);
    }

    fn frog(&self, p: &mut Painter, v: &View, pond: &Pond, s: usize, me: usize, now: f64) {
        let f = &pond.frogs[s];
        let c = v.place(view_of(s, me));
        let age = now - f.since;
        let lit = self.lamp[s];
        let pose = Pose {
            sac: 0.0,
            seed: s as u64 + 1,
            rise: 0.0,
            wave: 0.0,
            lit,
            ..Pose::default()
        };
        if !self.friend[s] && (0.0..SINK).contains(&(now - self.left[s])) {
            // (a friend just went: the dive, whatever the keeper's word on the frog has reached here)
            return self.dive(p, v, s, c, now, pose);
        }
        if lit > 0.01 && f.mode != Mode::Gone {
            pool(p, v, c, lit, now - self.came[s]);
        }
        match f.mode {
            Mode::Calling => scene::male(
                p,
                v,
                c,
                Pose {
                    sac: sac(f.call, now),
                    wave: self.wave(s, now),
                    ..pose
                },
            ),
            Mode::Clasped => {
                // she is under him; the foam rises beside them as he whips it
                let g = ((age - 1.0) / (CLASP - 1.0)).clamp(0.0, 1.0);
                scene::foam(p, v, [c[0] + 1.6, c[1] + 0.6], g, pose.seed + 90);
                scene::female(p, v, c, now * 2.0, pose.seed + 30);
                let on = Pose {
                    rise: 0.45,
                    wave: 0.3,
                    ..pose
                };
                scene::male(p, v, [c[0], c[1] + 0.2], on);
            }
            Mode::Gone => self.dive(p, v, s, c, now, pose),
            Mode::Coming => {
                let u = (age / COMING).clamp(0.0, 1.0);
                // (swimming in, he is drawn by every third flash only: a row of him coming, the dark
                // between, not a smear; the last one, settled, by all of them)
                let k = (now * FLASH_HZ).floor() - (f.since * FLASH_HZ).floor();
                if u < 0.9 && k.rem_euclid(3.0) != 0.0 {
                    return;
                }
                let e = 1.0 - (1.0 - u) * (1.0 - u);
                let from = [c[0] + 9.0, c[1] + 12.0];
                let at = [
                    from[0] + (c[0] - from[0]) * e,
                    from[1] + (c[1] - from[1]) * e,
                ];
                let swim = Pose {
                    rise: -0.1 * (1.0 - u),
                    wave: 1.0 - u,
                    ..pose
                };
                scene::male(p, v, at, swim);
            }
        }
    }

    /// A friend who went: their frog dives off. The stroboscope finds him at three points of the leap,
    /// each pose painted by one flash only (so the plate keeps them apart, the dark between), his lamp
    /// going out with him; then the rings where he went in.
    fn dive(&self, p: &mut Painter, v: &View, s: usize, c: [f64; 2], now: f64, pose: Pose) {
        let k = (now * FLASH_HZ).floor() - (self.left[s] * FLASH_HZ).floor();
        // (in toward the middle and the lens, over the open water before the front frog, clear of the
        // others and of the picture's edge)
        let dir = if c[0] < 0.0 { 1.0 } else { -1.0 };
        let to = |fwd: f64| [c[0] + dir * fwd * 0.45, c[1] - fwd * 0.6];
        for (i, &(at, fwd, up, tilt)) in DIVE.iter().enumerate() {
            if k == at {
                let leap = Pose {
                    rise: up,
                    tilt,
                    lit: 1.4 - 0.4 * i as f64,
                    leap: true,
                    face: dir,
                    ..pose
                };
                scene::male(p, v, to(fwd), leap);
            }
        }
        let last = DIVE[DIVE.len() - 1];
        let gone = now - self.left[s] - (last.0 + 1.0) / FLASH_HZ;
        if (0.0..2.6).contains(&gone) {
            let w = to(last.1 + 1.0);
            let amp = 1.4 * (-gone / 0.75).exp();
            scene::ring(p, v, w, 0.3 + SPREAD * gone, amp);
            scene::ring(p, v, w, 0.15 + SPREAD * 0.6 * gone, amp * 0.6);
        }
    }

    fn rain(&self, p: &mut Painter, v: &View, clock: f64, now: f64) {
        let r = rain(clock);
        if r <= 0.0 {
            return;
        }
        let n = (r * 90.0) as u64;
        for i in 0..n {
            let z = 8.0 + scene::h1(i * 3 + 7000) * 48.0;
            let x = (scene::h1(i * 3 + 7001) * 2.0 - 1.0) * v.half(z);
            let fall = 30.0 + 10.0 * scene::h1(i * 3 + 7002);
            let y = 14.0 - (now * fall + scene::h1(i * 3 + 7003) * 14.0) % 14.0;
            scene::drop(p, v, [x, y, z]);
        }
    }
}

/// Where a female is in this phone's view: from her place on the far bank toward the male she chose,
/// stopping just behind him.
fn female_at(q: &crate::pond::Female, v: &View, me: usize) -> [f64; 2] {
    let start = [(q.o * 2.0 - 1.0) * 0.8 * v.half(BANK), BANK - 3.0];
    let end = if q.to < SLOTS {
        let c = v.place(view_of(q.to, me));
        [c[0] + 0.4, c[1] + 2.4]
    } else {
        [0.0, 30.0]
    };
    let u = q.p.clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    [
        start[0] + (end[0] - start[0]) * e,
        start[1] + (end[1] - start[1]) * e,
    ]
}

/// A friend's own lamp over their frog: the water round him lit, a pool the flashes build up, brighter
/// for a moment as they come.
fn pool(p: &mut Painter, v: &View, c: [f64; 2], lit: f64, since: f64) {
    let s = v.s(c[1]) as f32;
    let hello = if (0.0..1.5).contains(&since) {
        1.0 + 1.5 * (1.0 - since / 1.5)
    } else {
        1.0
    };
    let g = (0.09 * lit * hello) as f32;
    // (round and soft, centred on him: a lamp's spot, no edge to it)
    let q = v.at(c[0] - 0.05, 0.3, c[1]);
    p.glow(q, q, 0.1 * s, 1.15 * s, [1.0, 1.0, 1.0, g]);
    p.glow(q, q, 0.05 * s, 0.6 * s, [1.0, 1.0, 1.0, g * 0.8]);
}
