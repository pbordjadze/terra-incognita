//! The night at the lake, kept by the device that shows it (the big screen, or a phone alone): the pack on
//! the ridge across the water (the room's wolves, and the place's own while the room has fewer than three),
//! the naturalist on the road who calls, and the pack beyond the far hills that may answer. Its rounds go as
//! the park's public howls went: a call, the chorus, a wait, and an answer (a pack, a lone wolf, or nothing).

use crate::singer::Singer;
use crate::voice::{self, Voice, UNISON};

/// The room's wolves at most (the screen and fifteen phones; this device's own touch is one more).
pub const PLAYERS: usize = 15;
/// The place's own wolves while the room is small: they fill the pack up to this many.
pub const PACK: usize = 3;
/// The pack across: at most this many voices.
pub const FAR: usize = 7;

/// The rules, as the switches name them.
pub const RULES: [&str; 3] = [
    "Each wolf keeps its own note",
    "Each howl bends",
    "The pack across answers",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// one of the place's own wolves
    Place,
    /// this device's own touch
    Here,
    /// a phone in the room, by its seat
    Pad(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    None,
    Lone,
    Pack,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// quiet; the naturalist calls at `next`
    Night { next: f64 },
    /// the naturalist howling, from `at`
    Call { at: f64 },
    /// the pack howling, from `at`; `size` how big it has sounded
    Chorus { at: f64, size: f32 },
    /// everyone waiting for an answer, until `until`
    Wait { until: f64, answer: Answer },
    /// the answer, from `at`
    Heard { at: f64, answer: Answer },
}

pub struct Wolf {
    pub who: Who,
    /// 1..=15 for the room's wolves (its pigment too), 0 for the place's
    pub number: u8,
    pub voice: Voice,
    pub singer: Option<Singer>,
    /// where it stands along the ridge (0..1) and where it is going
    pub spot: f32,
    pub goal: f32,
    /// 0..1 walking in from the trees; 1..0 walking out
    pub here: f32,
    pub leaving: bool,
    /// when its phone was last heard from, and when its line went (it may come back)
    pub heard: f64,
    pub went: Option<f64>,
}

pub struct Night {
    pub wolves: Vec<Wolf>,
    pub far: Vec<(Voice, Singer)>,
    pub naturalist: Voice,
    pub phase: Phase,
    pub on: [bool; 3],
    pub rounds: u32,
    /// the last answer, and how far the crowd's heads are turned toward it (0..1)
    pub last: Answer,
    pub turn: f32,
    /// how many of the pack across have come out onto the far shore to listen (0..FAR): more as the
    /// chorus sounds bigger, so the room sees what it is doing together
    pub listening: f32,
    /// the opening chorus (the place's pack alone, before anyone plays) and whether one of the players'
    /// wolves has howled in this chorus, and when one last sounded
    pub opening: bool,
    pub joined: bool,
    /// a loon's wail wanted (taken by the sound)
    pub loon_due: bool,
    led_at: f64,
    pub t: f64,
    seed: u32,
}

/// How long a phone's howl lasts without word from it (s): a held finger sends every half second.
const HELD_FOR: f64 = 1.6;
/// How long a phone whose line went may come back as the same wolf (s).
const RETURN: f64 = 10.0;

impl Night {
    pub fn new(seed: u32) -> Night {
        let mut n = Night {
            wolves: Vec::new(),
            far: Vec::new(),
            naturalist: Voice::new(0.25),
            phase: Phase::Night { next: 2.0 },
            on: [true; 3],
            rounds: 0,
            last: Answer::None,
            turn: 0.0,
            listening: 0.0,
            opening: true,
            joined: false,
            loon_due: false,
            led_at: -99.0,
            t: 0.0,
            seed: mix(seed),
        };
        n.fill();
        // the opening: the place's pack already howling, under the moon
        for (i, w) in n.wolves.iter_mut().enumerate() {
            w.here = 1.0;
            if let Some(s) = w.singer.as_mut() {
                s.begin(0.15 + 0.5 * i as f64);
            }
        }
        n.phase = Phase::Chorus { at: 0.0, size: 0.0 };
        n.sort_spots(true);
        n
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn players(&self) -> usize {
        self.wolves
            .iter()
            .filter(|w| matches!(w.who, Who::Pad(_)) && !w.leaving)
            .count()
    }

    /// The place's wolves, as many as the room needs: three less one for each phone's wolf (a device's own
    /// touch plays beside them, as one of a pack of four).
    fn fill(&mut self) {
        let want = PACK.saturating_sub(self.players());
        let mut have = self
            .wolves
            .iter()
            .filter(|w| w.who == Who::Place && !w.leaving)
            .count();
        while have < want {
            let p = 0.2 + 0.6 * self.rand();
            let seed = (self.rand() * 1e6) as u32;
            self.wolves
                .push(Wolf::new(Who::Place, 0, p, Some(Singer::new(seed, p))));
            have += 1;
        }
        for w in self.wolves.iter_mut().rev() {
            if have <= want {
                break;
            }
            if w.who == Who::Place && !w.leaving {
                w.leaving = true;
                w.voice.release();
                have -= 1;
            }
        }
    }

    fn free_number(&self) -> Option<u8> {
        // (this device's own wolf gives up its number as it walks off, so the first phone is the first wolf)
        let held = |w: &Wolf, n: u8| w.number == n && !(w.who == Who::Here && w.leaving);
        (1..=PLAYERS as u8).find(|n| !self.wolves.iter().any(|w| held(w, *n)))
    }

    /// A wolf for a phone or this device's touch: a new one walks in (or one whose line went comes back).
    pub fn arrive(&mut self, who: Who) -> Option<usize> {
        if let Some(i) = self.wolves.iter().position(|w| w.who == who) {
            let w = &mut self.wolves[i];
            w.went = None;
            w.leaving = false;
            w.heard = self.t;
            return Some(i);
        }
        let number = self.free_number()?;
        let p = 0.3 + 0.4 * self.rand();
        let mut w = Wolf::new(who, number, p, None);
        w.heard = self.t;
        self.wolves.push(w);
        self.fill();
        self.sort_spots(false);
        Some(self.wolves.len() - 1)
    }

    /// Everyone stood where they are going at once (the opening).
    pub fn settle(&mut self) {
        self.sort_spots(true);
        for w in &mut self.wolves {
            w.here = 1.0;
        }
    }

    /// A phone's line went: its wolf waits a while, then walks back into the trees.
    pub fn went(&mut self, seat: u8) {
        let t = self.t;
        if let Some(w) = self.wolves.iter_mut().find(|w| w.who == Who::Pad(seat)) {
            w.went.get_or_insert(t);
            w.voice.release();
        }
    }

    /// This device's own wolf walks off (the device became the big screen, or a phone in the room).
    pub fn leave_here(&mut self) {
        if let Some(w) = self.wolf(Who::Here) {
            w.leaving = true;
            w.voice.release();
        }
    }

    pub fn wolf(&mut self, who: Who) -> Option<&mut Wolf> {
        self.wolves.iter_mut().find(|w| w.who == who && !w.leaving)
    }

    /// A phone's word: howling at `p`, or not.
    pub fn heard(&mut self, seat: u8, howl: Option<f32>) {
        let t = self.t;
        if let Some(w) = self.wolf(Who::Pad(seat)) {
            w.heard = t;
            w.went = None;
            match howl {
                Some(p) => w.voice.hold(p),
                None => w.voice.release(),
            }
        }
    }

    /// Stands the pack along the ridge: the room's wolves in their numbers' order, the place's after.
    fn sort_spots(&mut self, now: bool) {
        let mut order: Vec<usize> = (0..self.wolves.len())
            .filter(|&i| !self.wolves[i].leaving)
            .collect();
        order.sort_by_key(|&i| {
            let w = &self.wolves[i];
            (w.number == 0, w.number)
        });
        let n = order.len().max(1) as f32;
        for (k, &i) in order.iter().enumerate() {
            let g = if n <= 1.0 { 0.5 } else { k as f32 / (n - 1.0) };
            let w = &mut self.wolves[i];
            w.goal = g;
            if now {
                w.spot = g;
            }
        }
    }

    pub fn step(&mut self, t: f64, dt: f32) {
        self.t = t;
        self.lines(t);
        self.walk(dt);
        if self
            .wolves
            .iter()
            .any(|w| w.who != Who::Place && w.voice.sounding())
        {
            self.led_at = t;
            if matches!(self.phase, Phase::Chorus { .. }) {
                self.joined = true;
            }
        }
        self.sing(t, dt);
        self.round(t, dt);
        self.listen(dt);
        let toward = if matches!(self.phase, Phase::Heard { answer, .. } if answer != Answer::None)
        {
            1.0
        } else {
            0.0
        };
        self.turn += (toward - self.turn) * (1.0 - (-dt / 1.2).exp());
    }

    /// Whether anyone plays: a phone's wolf, or this device's own touch.
    pub fn players_here(&self) -> bool {
        self.wolves
            .iter()
            .any(|w| w.who != Who::Place && !w.leaving)
    }

    /// The pack across coming out onto the far shore as the chorus grows, and slipping back when it ends
    /// without drawing them (with the third rule off they never come).
    fn listen(&mut self, dt: f32) {
        let out = match self.phase {
            Phase::Chorus { size, .. } if self.joined || self.opening => (size - 0.6) / 0.9,
            Phase::Wait { answer, .. } | Phase::Heard { answer, .. } => match answer {
                Answer::Pack => self.far.len().max(4) as f32,
                Answer::Lone => 1.0,
                Answer::None => 0.0,
            },
            _ => 0.0,
        };
        let out = if self.on[2] {
            out.clamp(0.0, FAR as f32)
        } else {
            0.0
        };
        let rate = if out > self.listening { 1.4 } else { 3.0 };
        self.listening += (out - self.listening) * (1.0 - (-dt / rate).exp());
    }

    /// Phones gone quiet: a howl with no word for a while ends; a wolf whose line went long ago leaves.
    fn lines(&mut self, t: f64) {
        let mut changed = false;
        for w in &mut self.wolves {
            if let Who::Pad(_) = w.who {
                if w.voice.on && t - w.heard > HELD_FOR {
                    w.voice.release();
                }
                if w.went.is_some_and(|at| t - at > RETURN || t < at) && !w.leaving {
                    w.leaving = true;
                    changed = true;
                }
            }
        }
        if changed {
            self.fill();
            self.sort_spots(false);
        }
    }

    fn walk(&mut self, dt: f32) {
        for w in &mut self.wolves {
            let k = 1.0 - (-dt / 1.6).exp();
            w.spot += (w.goal - w.spot) * k;
            if w.leaving {
                w.here -= dt / 2.5;
            } else {
                w.here = (w.here + dt / 2.5).min(1.0);
            }
        }
        let before = self.wolves.len();
        self.wolves.retain(|w| w.here > 0.0 || !w.leaving);
        if self.wolves.len() != before {
            self.sort_spots(false);
        }
    }

    /// Every voice a step: the place's wolves and the pack across sing by their singers, keeping off each
    /// other's notes (or not, with that rule off).
    fn sing(&mut self, t: f64, dt: f32) {
        // (the place's wolves howl with the players, never for them: once anyone plays, they sing only
        // while a player's wolf has sounded within the last moment, so a chorus is as big as the room makes it)
        let led = self.opening || !self.players_here() || t - self.led_at < 1.5;
        let chorus = matches!(self.phase, Phase::Chorus { .. }) && led;
        let lead = self.lead();
        let notes: Vec<f32> = self
            .wolves
            .iter()
            .filter(|w| w.voice.sounding())
            .map(|w| w.voice.pitch)
            .collect();
        let [own, bends, _] = self.on;
        for w in &mut self.wolves {
            if let Some(s) = w.singer.as_mut() {
                s.sing(&mut w.voice, t, chorus && !w.leaving && w.here > 0.6, bends);
                let before = w.voice.aim;
                keep_off(&mut w.voice, &notes, own, lead, dt);
                s.nudge(w.voice.aim - before);
            }
            w.voice.step(dt);
        }
        for w in &mut self.wolves {
            w.voice.near = w.voice.sounding()
                && notes
                    .iter()
                    .filter(|p| voice::cents(**p, w.voice.pitch) < UNISON)
                    .count()
                    > 1;
        }
        // (with the third rule off an answer under way stops at once; while the room waits, the pack
        // across that will answer is already stirring)
        let answering = self.on[2]
            && matches!(
                self.phase,
                Phase::Heard {
                    answer: Answer::Pack | Answer::Lone,
                    ..
                } | Phase::Wait {
                    answer: Answer::Pack | Answer::Lone,
                    ..
                }
            );
        let far_notes: Vec<f32> = self
            .far
            .iter()
            .filter(|(v, _)| v.sounding())
            .map(|(v, _)| v.pitch)
            .collect();
        let far_lead = far_notes.first().copied();
        for (v, s) in &mut self.far {
            s.sing(v, t, answering, bends);
            let before = v.aim;
            keep_off(v, &far_notes, own, far_lead, dt);
            s.nudge(v.aim - before);
            v.step(dt);
        }
        self.far.retain(|(v, _)| v.trail() || answering);
        self.naturalist.step(dt);
    }

    /// The first note sounding in the pack (the one all sing with the first rule off).
    /// (a player's note first, so with the rule off the place's wolves come onto yours)
    fn lead(&self) -> Option<f32> {
        self.wolves
            .iter()
            .filter(|w| w.voice.sounding())
            .max_by(|a, b| {
                (a.who != Who::Place, a.voice.since)
                    .partial_cmp(&(b.who != Who::Place, b.voice.since))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|w| w.voice.pitch)
    }

    /// How many wolves the pack sounds like now, as the pack across hears it. Once anyone plays, what the
    /// players' own wolves add counts in full and the place's (who only sing along) at half, so it is the
    /// players' howling, held and bent, that draws an answer, never a token touch with the place doing the rest.
    pub fn size(&self) -> f32 {
        let of = |players: bool| {
            let v: Vec<(f32, f32, f32)> = self
                .wolves
                .iter()
                .filter(|w| !players || w.who != Who::Place)
                .map(|w| (w.voice.pitch, w.voice.level, w.voice.bend))
                .collect();
            voice::sounds_like(&v)
        };
        let all = of(false);
        if !self.players_here() {
            return all;
        }
        let own = of(true);
        own + 0.5 * (all - own).max(0.0)
    }

    fn any_howling(&self) -> bool {
        self.wolves.iter().any(|w| w.voice.on)
    }

    fn round(&mut self, t: f64, dt: f32) {
        match self.phase {
            Phase::Night { next } => {
                if self.any_howling() {
                    self.phase = Phase::Chorus { at: t, size: 0.0 };
                } else if t >= next || t + 60.0 < next {
                    self.phase = Phase::Call { at: t };
                }
            }
            Phase::Call { at } => self.call(t, at),
            Phase::Chorus { at, size } => self.chorus(t, dt, at, size),
            Phase::Wait { until, answer } => {
                if self.any_howling() {
                    self.phase = Phase::Chorus { at: t, size: 0.0 };
                } else if t >= until || t + 30.0 < until {
                    self.answer(t, answer);
                }
            }
            Phase::Heard { at, answer } => {
                let long = match answer {
                    Answer::Pack => 16.0,
                    Answer::Lone => 9.0,
                    Answer::None => 3.0,
                };
                let quiet = self.far.iter().all(|(v, _)| !v.sounding());
                if (t - at > long && quiet) || t < at || t - at > 40.0 {
                    let wait = 9.0 + 6.0 * self.rand() as f64;
                    self.phase = Phase::Night { next: t + wait };
                }
            }
        }
    }

    /// The naturalist's howl: two long rising howls, as a person cups their hands and calls.
    fn call(&mut self, t: f64, at: f64) {
        let s = (t - at) as f32;
        let howling = (0.2..3.2).contains(&s) || (4.0..6.6).contains(&s);
        if howling {
            let k = if s < 4.0 {
                (s - 0.2) / 3.0
            } else {
                (s - 4.0) / 2.6
            };
            // up to the note and over it, then down: a human imitation of a wolf howl
            let p = 0.10 + 0.16 * (k * std::f32::consts::PI).sin().max(0.0) + 0.04 * k;
            self.naturalist.hold(p);
        } else {
            self.naturalist.release();
        }
        if self.any_howling() && s > 1.0 {
            self.naturalist.release();
            self.phase = Phase::Chorus { at: t, size: 0.0 };
        } else if s > 7.5 {
            self.phase = Phase::Chorus { at: t, size: 0.0 };
        }
    }

    fn chorus(&mut self, t: f64, dt: f32, at: f64, size: f32) {
        let now = self.size();
        // how big it has sounded: its loudest few seconds, not a moment
        let size = if now > size {
            size + (now - size) * (1.0 - (-dt / 0.8).exp())
        } else {
            size
        };
        let quiet = self.wolves.iter().all(|w| !w.voice.sounding());
        let s = t - at;
        let ended =
            (quiet && s > 4.0 && self.wolves.iter().all(|w| w.voice.quiet > 1.2)) || s > 45.0;
        if (quiet && s > 12.0) || ended {
            self.rounds += 1;
            let answer = self.decide(size);
            self.opening = false;
            self.joined = false;
            let wait = 1.4 + 1.2 * self.rand() as f64;
            self.phase = Phase::Wait {
                until: t + wait,
                answer,
            };
            self.stir(t, answer);
            for w in &mut self.wolves {
                if let Some(s) = w.singer.as_mut() {
                    s.rest();
                }
            }
        } else {
            self.phase = Phase::Chorus { at, size };
        }
    }

    /// Whether the pack across answers, from how big this one sounded: packs answer what sounds like a
    /// rival pack; a small or single voice draws a lone wolf, or nothing.
    fn decide(&mut self, size: f32) -> Answer {
        if !self.on[2] {
            return Answer::None;
        }
        let r = self.rand();
        // (the place's pack alone, before anyone plays: a lone wolf answers it, to show what can happen;
        // a round no player howled in draws nothing, so doing nothing never beats trying)
        if self.opening && !self.joined {
            return Answer::Lone;
        }
        if !self.joined {
            return Answer::None;
        }
        if size >= 3.6 {
            if r < 0.85 {
                Answer::Pack
            } else {
                Answer::Lone
            }
        } else if size >= 1.8 {
            match r {
                r if r < 0.2 => Answer::Pack,
                r if r < 0.75 => Answer::Lone,
                _ => Answer::None,
            }
        } else if size >= 0.9 && r < 0.3 {
            Answer::Lone
        } else {
            Answer::None
        }
    }

    /// The wait before an answer, never dead air: the pack across that will answer stirs (a wolf's yips
    /// and whines on the far shore), and one that won't leaves the lake to a loon (`loon_due`).
    fn stir(&mut self, t: f64, answer: Answer) {
        self.far.clear();
        if answer == Answer::None {
            self.loon_due = true;
            return;
        }
        let p = self.rand();
        let seed = (self.rand() * 1e6) as u32;
        let mut s = Singer::new(seed, p);
        s.yips();
        s.begin(t + 0.2);
        self.far.push((Voice::new(p), s));
    }

    fn answer(&mut self, t: f64, answer: Answer) {
        self.last = answer;
        self.phase = Phase::Heard { at: t, answer };
        let n = match answer {
            Answer::Pack => 3 + (self.rand() * 4.0) as usize,
            Answer::Lone => 1,
            Answer::None => 0,
        };
        self.far.clear();
        for i in 0..n.min(FAR) {
            let p = 0.15 + 0.7 * self.rand();
            let seed = (self.rand() * 1e6) as u32;
            let mut s = Singer::new(seed, p);
            s.begin(t + 0.3 + 0.9 * i as f64 + 0.6 * self.rand() as f64);
            if answer == Answer::Lone {
                s.lone();
            }
            self.far.push((Voice::new(p), s));
        }
    }
}

/// A seed spread over all its bits (small seeds start xorshift poorly).
pub fn mix(s: u32) -> u32 {
    let mut z = (s as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) as u32) | 1
}

/// A voice of the place keeps its note off the others' (each wolf its own note), or, with that rule off,
/// sings the lead's.
fn keep_off(v: &mut Voice, notes: &[f32], own: bool, lead: Option<f32>, dt: f32) {
    if !v.on {
        return;
    }
    if !own {
        if let Some(l) = lead {
            v.aim += (l - v.aim) * (1.0 - (-dt / 0.3).exp());
        }
        return;
    }
    for &p in notes {
        let c = voice::cents(p, v.aim);
        if c > 0.5 && c < UNISON * 2.5 {
            let away = if v.aim >= p { 1.0 } else { -1.0 };
            v.aim = (v.aim + away * dt * 0.12).clamp(0.05, 0.95);
        }
    }
}

impl Wolf {
    fn new(who: Who, number: u8, p: f32, singer: Option<Singer>) -> Wolf {
        Wolf {
            who,
            number,
            voice: Voice::new(p),
            singer,
            spot: -0.1,
            goal: 0.5,
            here: 0.0,
            leaving: false,
            heard: 0.0,
            went: None,
        }
    }
}

#[cfg(test)]
#[path = "pack_tests.rs"]
mod tests;
