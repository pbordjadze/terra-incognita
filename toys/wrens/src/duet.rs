//! The duet as it runs on one phone: the song now (and the last, still on the sheet), who sings which part,
//! the bird taking whatever part no one here sings, and the line to friends (`net.rs`). The keeper (alone,
//! or the lowest seat) decides where a song ends and starts the next; the others follow its word, and
//! until it comes they run the same rules, so a song never waits for a message.

use crate::net::{Clock, Msg};
use crate::song::{mix, signed, Cast, Part, Plan, Slot, Song, Who, REST};
use toy_kit::together::{Line, News};

/// The rules that can be switched off (the sheet's switches, in order).
pub const RULES: [&str; 3] = [
    "Take turns",
    "The bird follows your timing",
    "The song ends when the male stops",
];

/// A phrase to sound (and a wren to sing it) this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sing {
    pub part: Part,
    /// its place in the cycle (0..4: D, A, B, C), for its phrase type
    pub k: usize,
    pub plan: Plan,
    pub dur: f64,
    pub who: Who,
}

/// A friend's phrase waiting to be heard a cycle after it was sung (shared clock).
#[derive(Clone, Copy, Debug)]
struct Echo {
    when: f64,
    sing: Sing,
}

/// A friend's phrase as it arrives: marked on the sheet at once, where they sang it.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    /// when it arrived (local s)
    pub t: f64,
    /// the song and the song time it was sung at
    pub n: u32,
    pub a: f64,
    pub part: Part,
}

const MARKS: usize = 16;
const ECHOES: usize = 24;
const SINGS: usize = 16;
/// How often the keeper says the song, and others ask its clock (s).
const WORLD_EVERY: f64 = 0.3;
const PING_EVERY: f64 = 1.5;
/// The most messages read in one frame.
const MOST_READ: usize = 64;

pub struct Duet {
    pub song: Song,
    pub prev: Option<Song>,
    pub clock: Clock,
    pub on: [bool; 3],
    /// Alone: whether the reader has started to sing (until then the two wild birds sing both parts).
    pub joined: bool,
    /// The longest run of cycles sung as one bird, in any song.
    pub best: u32,
    pub cast: Cast,
    /// The seats here, theirs and ours (empty alone).
    pub here: Vec<u8>,
    pub me: Option<u8>,
    echoes: Vec<Echo>,
    /// when each seat was last heard singing (local s): a friend sings their part while they keep at it
    heard_at: [f64; 8],
    /// what sounds this frame
    pub sings: Vec<Sing>,
    /// the reader's last phrase's distance from its time (s): the bird's cue
    cue: f64,
    bird_next: usize,
    solo_next: usize,
    next_world: f64,
    next_ping: f64,
    was_keeper: bool,
    /// someone came in or left (for the wrens to be laid on or lifted off)
    pub news: Vec<News>,
    /// friends' phrases as they came in, the last second's
    pub marks: Vec<Mark>,
}

impl Duet {
    pub fn new(t: f64) -> Duet {
        // it opens mid-song: the two wild wrens already singing
        let plan = Plan {
            id: 1,
            level: 0,
            t0: t - 1.4,
        };
        let mut d = Duet {
            song: Song::new(plan),
            prev: None,
            clock: Clock::default(),
            on: [true; 3],
            joined: false,
            best: 0,
            cast: Cast {
                me: None,
                friends: [false; 2],
            },
            here: Vec::with_capacity(8),
            me: None,
            echoes: Vec::with_capacity(ECHOES),
            heard_at: [f64::NEG_INFINITY; 8],
            sings: Vec::with_capacity(SINGS),
            cue: 0.0,
            bird_next: 0,
            solo_next: 0,
            next_world: 0.0,
            next_ping: 0.0,
            was_keeper: true,
            news: Vec::with_capacity(8),
            marks: Vec::with_capacity(MARKS),
        };
        d.skip_to(t);
        d
    }

    /// The shared clock now.
    pub fn now(&self, t: f64) -> f64 {
        t + self.clock.off
    }

    /// The reader's part now.
    pub fn my_part(&self) -> Part {
        self.me.map(Part::of_seat).unwrap_or(Part::She)
    }

    /// The birds sing nothing already past (a song taken up mid-way).
    fn skip_to(&mut self, t: f64) {
        let st = self.now(t) - self.song.plan.t0;
        let first = (0..self.song.slots.len())
            .find(|&i| self.song.plan.at(i) >= st - 0.01)
            .unwrap_or(self.song.slots.len());
        self.bird_next = first;
        self.solo_next = first;
        for i in 0..first {
            if self.song.slots[i] == Slot::Open {
                self.song.slots[i] = Slot::Sung(0.0, Who::Bird);
            }
        }
    }

    fn push(&mut self, s: Sing) {
        if self.sings.len() < SINGS {
            self.sings.push(s);
        }
    }

    /// The reader sings, at local time `t`.
    pub fn tap(&mut self, t: f64, line: &mut Line) {
        if !self.joined {
            self.joined = true;
            self.cast.me = Some(self.my_part());
        }
        let part = self.my_part();
        let now = self.now(t);
        // a phrase sung just before the next song is due starts it
        self.turn(now, t, self.song.plan.window());
        let a = now - self.song.plan.t0;
        let plan = self.song.plan;
        let k = match self.song.sing(part, a, Who::Me) {
            Some((i, e)) => {
                self.cue = e as f64;
                i % 4
            }
            None => nearest_k(&plan, part, a),
        };
        let dur = plan.dur(k) * if self.on[0] { 1.0 } else { 0.8 };
        self.push(Sing {
            part,
            k,
            plan,
            dur,
            who: Who::Me,
        });
        line.send(Msg::Tap { n: plan.id, a }.text());
        // with friends, the tap flashes here as it does on their phones, so both see the same mark
        if line.with_friends() {
            self.mark(t, plan.id, a, part);
        }
    }

    /// A phrase's flash, kept to the newest few.
    fn mark(&mut self, t: f64, n: u32, a: f64, part: Part) {
        self.marks.retain(|k| t - k.t < 1.0 && k.t <= t);
        if self.marks.len() >= MARKS {
            self.marks.remove(0);
        }
        self.marks.push(Mark { t, n, a, part });
    }

    /// One frame at local time `t`.
    pub fn run(&mut self, t: f64, dt: f64, line: &mut Line) {
        self.sings.clear();
        self.clock.age(dt);
        self.roster(t, line);
        self.read(t, line);
        let now = self.now(t);
        self.birds(now);
        self.echo(now);
        let wait = self.song.plan.period() + 0.45;
        let st = now - self.song.plan.t0;
        self.song.close(st, &self.cast, wait);
        if line.keeper() && self.song.end.is_none() {
            self.song.end = self.song.ended(self.on[2]);
        } else if self.song.end.is_none() {
            let whole = self.song.slots.len();
            if self.song.ended(false) == Some(whole) {
                self.song.end = Some(whole);
            }
        }
        self.turn(now, t, 0.0);
        self.speak(t, line);
    }

    /// Who is here, and who sings what.
    fn roster(&mut self, t: f64, line: &mut Line) {
        for n in line.take_news() {
            if self.news.len() < 8 {
                self.news.push(n);
            }
            if n == News::Parted && !self.was_keeper {
                self.rebase();
            }
        }
        self.here.clear();
        self.here.extend(line.here().iter().copied().take(8));
        self.me = line.me();
        let keeper = line.keeper();
        if keeper && !self.was_keeper {
            self.rebase();
        } else if !keeper && self.was_keeper {
            self.clock.reset();
            self.next_ping = t;
        }
        self.was_keeper = keeper;
        let mut friends = [false; 2];
        let keep = 2.0 * REST + 2.0 * self.song.plan.period();
        for s in line.friends() {
            let at = self
                .heard_at
                .get(s as usize)
                .copied()
                .unwrap_or(f64::NEG_INFINITY);
            if t - at < keep || t < at {
                friends[Part::of_seat(s).i()] = true;
            }
        }
        let me = if self.joined {
            Some(self.my_part())
        } else {
            None
        };
        self.cast = Cast { me, friends };
    }

    /// This phone keeps the song now: its times move from the old keeper's clock onto its own.
    fn rebase(&mut self) {
        let off = self.clock.off;
        self.song.plan.t0 += off;
        if let Some(p) = self.prev.as_mut() {
            p.plan.t0 += off;
        }
        for e in &mut self.echoes {
            e.when += off;
            e.sing.plan.t0 += off;
        }
        self.clock.reset();
    }

    /// What the others said.
    fn read(&mut self, t: f64, line: &mut Line) {
        let lowest = self.here.first().copied();
        for m in line.take().into_iter().take(MOST_READ) {
            if Some(m.from) == self.me || !self.here.contains(&m.from) {
                continue;
            }
            let Some(msg) = Msg::read(&m.text) else {
                continue;
            };
            match msg {
                Msg::Tap { n, a } => {
                    if let Some(h) = self.heard_at.get_mut(m.from as usize) {
                        *h = t;
                    }
                    self.heard(m.from, n, a);
                    self.mark(t, n, a, Part::of_seat(m.from));
                }
                Msg::World { .. } if Some(m.from) == lowest && !line.keeper() => {
                    self.world(msg, t);
                }
                Msg::Ping { c } if line.keeper() => {
                    line.send(
                        Msg::Pong {
                            c,
                            k: t,
                            to: m.from,
                        }
                        .text(),
                    );
                }
                Msg::Pong { c, k, to } if Some(to) == self.me && Some(m.from) == lowest => {
                    self.clock.answer(c, k, t);
                }
                _ => {}
            }
        }
    }

    /// A friend's phrase: judged as here, and heard a cycle on.
    fn heard(&mut self, from: u8, n: u32, a: f64) {
        let part = Part::of_seat(from);
        let song = if n == self.song.plan.id {
            &mut self.song
        } else {
            match self.prev.as_mut() {
                Some(p) if p.plan.id == n => p,
                _ => return,
            }
        };
        let plan = song.plan;
        let k = match song.sing(part, a, Who::Friend) {
            Some((i, _)) => i % 4,
            None => nearest_k(&plan, part, a),
        };
        if self.echoes.len() >= ECHOES {
            self.echoes.remove(0);
        }
        self.echoes.push(Echo {
            when: plan.t0 + a + plan.period(),
            sing: Sing {
                part,
                k,
                plan,
                dur: plan.dur(k),
                who: Who::Friend,
            },
        });
    }

    /// The keeper's word of the song.
    fn world(&mut self, m: Msg, t: f64) {
        let Msg::World {
            n,
            lv,
            t0,
            kt,
            end,
            best,
        } = m
        else {
            return;
        };
        self.clock.told(kt, t);
        self.best = self.best.max(best);
        if n != self.song.plan.id || lv != self.song.plan.level {
            let old = std::mem::replace(
                &mut self.song,
                Song::new(Plan {
                    id: n,
                    level: lv,
                    t0,
                }),
            );
            self.prev = Some(old);
            self.skip_to(t);
        } else {
            self.song.plan.t0 = t0;
        }
        if end >= 0 && self.song.end.is_none() {
            self.song.end = Some((end as usize).min(self.song.slots.len()));
        }
    }

    /// The bird's phrases that are due: its own part, and with turns off the whole song alone.
    fn birds(&mut self, now: f64) {
        let plan = self.song.plan;
        let st = now - plan.t0;
        let last = self.song.end.unwrap_or(self.song.slots.len());
        let follow = if self.on[1] && self.cast.me.is_some() {
            self.cue.clamp(-plan.window(), plan.window()) * 0.7
        } else {
            0.0
        };
        while self.bird_next < last {
            let i = self.bird_next;
            let jit = signed(mix(plan.id.wrapping_mul(131).wrapping_add(i as u32))) * 0.01;
            if plan.at(i) + jit + follow > st {
                break;
            }
            self.bird_next += 1;
            let part = Plan::part(i);
            let quiet = part == Part::He && self.on[2] && self.song.cue_lost(i);
            if self.cast.bird(part) && !quiet && self.song.slots[i] == Slot::Open {
                self.song.slots[i] = Slot::Sung((jit + follow) as f32, Who::Bird);
                self.push(Sing {
                    part,
                    k: i % 4,
                    plan,
                    dur: plan.dur(i),
                    who: Who::Bird,
                });
            }
        }
        if !self.on[0] {
            self.solo(st, last);
        } else {
            self.solo_next = self.bird_next;
        }
    }

    /// With turns off, the bird sings every phrase of the cycle itself, as a bird singing alone does, its
    /// gaps less even (Coleman, Day and Fortune 2022).
    fn solo(&mut self, st: f64, last: usize) {
        let plan = self.song.plan;
        let bird = if self.cast.bird(Part::He) {
            Part::He
        } else if self.cast.bird(Part::She) {
            Part::She
        } else {
            return;
        };
        while self.solo_next < last {
            let i = self.solo_next;
            let jit = signed(mix(plan.id.wrapping_mul(71).wrapping_add(i as u32))) * 0.045;
            if plan.at(i) + jit > st {
                break;
            }
            self.solo_next += 1;
            if Plan::part(i) != bird {
                let at = plan.at(i) + jit;
                let _ = self.song.sing(bird, at, Who::Bird);
                self.push(Sing {
                    part: bird,
                    k: i % 4,
                    plan,
                    dur: plan.dur(i),
                    who: Who::Bird,
                });
            }
        }
    }

    /// Friends' phrases heard now, a cycle after they sang them.
    fn echo(&mut self, now: f64) {
        let mut i = 0;
        while i < self.echoes.len() {
            let e = self.echoes[i];
            if e.when <= now {
                self.echoes.swap_remove(i);
                if now - e.when < 0.15 {
                    self.push(e.sing);
                }
            } else {
                i += 1;
            }
        }
    }

    /// A song over and its rest gone by (to within `early`): the next begins.
    fn turn(&mut self, now: f64, t: f64, early: f64) {
        let Some(over) = self.song.over_at() else {
            return;
        };
        let st = now - self.song.plan.t0;
        if st < over + REST - early {
            return;
        }
        let sung = self.song.sang || self.cast.friends.iter().any(|f| *f);
        if sung {
            self.best = self.best.max(self.song.one_bird());
        }
        if !self.song.sang {
            // silent a whole song: the wild bird takes the part again
            self.joined = false;
        }
        let next = self.song.plan.next(over, self.song.whole() && sung);
        let old = std::mem::replace(&mut self.song, Song::new(next));
        self.prev = Some(old);
        self.skip_to(t);
        self.cue = 0.0;
    }

    /// What this phone says: the keeper its song, the others their asks of its clock.
    fn speak(&mut self, t: f64, line: &mut Line) {
        if !line.with_friends() {
            return;
        }
        if line.keeper() {
            if t >= self.next_world || t < self.next_world - 10.0 {
                self.next_world = t + WORLD_EVERY;
                let s = &self.song;
                let end = s.end.map(|e| e as i32).unwrap_or(-1);
                line.send(
                    Msg::World {
                        n: s.plan.id,
                        lv: s.plan.level,
                        t0: s.plan.t0,
                        kt: t,
                        end,
                        best: self.best,
                    }
                    .text(),
                );
            }
        } else if t >= self.next_ping || t < self.next_ping - 10.0 {
            let soon = if self.clock.heard { PING_EVERY } else { 0.4 };
            self.next_ping = t + soon;
            line.send(Msg::Ping { c: t }.text());
        }
    }
}

/// The phrase of `part` nearest song time `a` (a stray still sounds like that part's phrase).
/// The cycle position (0..4) of `part`'s slot nearest song time `a`.
pub fn nearest_k(plan: &Plan, part: Part, a: f64) -> usize {
    let c = (a / plan.period()).floor().max(0.0) as usize * 4;
    let ks: [usize; 2] = if part == Part::She { [0, 2] } else { [1, 3] };
    ks.into_iter()
        .min_by(|&x, &y| {
            let dx = (plan.at(c + x) - a).abs();
            let dy = (plan.at(c + y) - a).abs();
            dx.total_cmp(&dy)
        })
        .unwrap_or(ks[0])
}
