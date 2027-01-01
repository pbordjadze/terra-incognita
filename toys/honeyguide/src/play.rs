//! The hunt as this phone plays it: your figure (a hunter, or the bird when a friend has started the room
//! and you are seat 1), the friends' figures as their phones say, the keeper's hunt adopted or kept, and
//! what each touch does. What happened this frame (a call, a cut, the nest found) comes out as `Ev`s for
//! the sound and the marks.

use crate::hunt::{
    hole, perch, tree_at, wax_at, Bird, Hunter, Phase, World, CHOPS, FAR, REACH, RULES,
};
use crate::net::{BirdW, Wire};
use crate::rules::{self, Keep, Party};
use toy_kit::together::{Line, News};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Hunter,
    Bird,
}

/// Seat 1, with someone else here, is the bird; everyone else hunts.
pub fn role(seat: Option<u8>, with_friends: bool) -> Role {
    if with_friends && seat == Some(1) {
        Role::Bird
    } else {
        Role::Hunter
    }
}

/// How a figure has looked: its stride and when it last called, cut or chattered (this phone's clock).
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub stride: f64,
    last_x: f64,
    pub call_t: f64,
    pub chop_t: f64,
    pub chat_t: f64,
    /// where the hunter was last sent, and when (a peg marks it)
    pub to_x: f64,
    pub to_t: f64,
    calls: u32,
    chops: u32,
    chats: u32,
    seen: bool,
}

impl Default for Anim {
    fn default() -> Anim {
        Anim {
            stride: 0.0,
            last_x: 0.0,
            call_t: -100.0,
            chop_t: -100.0,
            chat_t: -100.0,
            to_x: 0.0,
            to_t: -100.0,
            calls: 0,
            chops: 0,
            chats: 0,
            seen: false,
        }
    }
}

impl Anim {
    /// Takes the hunter's counts in: whether it called or cut since last frame.
    fn hunter(&mut self, h: &Hunter, t: f64) -> (bool, bool) {
        if !self.seen {
            *self = Anim {
                last_x: h.x,
                to_x: h.to,
                calls: h.calls,
                chops: h.chops,
                seen: true,
                ..Anim::default()
            };
            return (false, false);
        }
        self.stride += (h.x - self.last_x).abs().min(3.0);
        self.last_x = h.x;
        if (h.to - self.to_x).abs() > 0.05 {
            self.to_x = h.to;
            self.to_t = t;
        }
        let called = h.calls != self.calls;
        let cut = h.chops != self.chops;
        self.calls = h.calls;
        self.chops = h.chops;
        if called {
            self.call_t = t;
        }
        if cut {
            self.chop_t = t;
        }
        (called, cut)
    }

    fn bird(&mut self, b: &Bird, t: f64) -> bool {
        if !self.seen {
            self.seen = true;
            self.chats = b.chats;
            return false;
        }
        let said = b.chats != self.chats;
        self.chats = b.chats;
        if said {
            self.chat_t = t;
        }
        said
    }
}

pub struct Friend {
    pub seat: u8,
    pub hunter: Option<Hunter>,
    pub bird: Option<Bird>,
    pub came: f64,
    pub went: Option<f64>,
    pub anim: Anim,
}

/// What happened this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Call { seat: u8, x: f64, mine: bool },
    Chop { seat: u8, x: f64, mine: bool },
    Chat { at: [f64; 2], friend: bool },
    Came { seat: u8, bird: bool },
    Went { seat: u8, bird: bool },
    BirdCame,
    BirdLeft,
    Found,
    Feast,
    Angry,
    Dawn,
}

/// A friend's bird that has gone: its coloured beads fall from where it was and roll away.
#[derive(Clone, Copy, Debug)]
pub struct Thread {
    pub t: f64,
    pub at: [f64; 2],
    /// whose colour it is
    pub seat: u8,
}

/// How long a gone friend's figure takes to go (seconds).
pub const GOING: f64 = 3.0;
/// A held touch is a hold after this long (seconds).
const HOLD: f64 = 0.26;

pub struct Play {
    pub world: World,
    keep: Keep,
    pub me: Hunter,
    pub my_anim: Anim,
    pub my_bird: Bird,
    pub bird_anim: Anim,
    pub role: Role,
    pub seat: u8,
    /// the seat whose colour your figure wears: your seat in a room, kept when you go on alone
    pub colour: u8,
    pub friends: Vec<Friend>,
    pub evs: Vec<Ev>,
    pub thread: Option<Thread>,
    pub t: f64,
    /// waiting for the keeper's hunt after joining a room
    joining: bool,
    sent_me: f64,
    sent_world: f64,
    dirty: bool,
    world_dirty: bool,
    down: Option<(f64, f64)>,
    holding: bool,
    next_call: f64,
    next_chat: f64,
    seen_angry: f64,
    heard_angry: f64,
    prev_phase: Phase,
    prev_here: bool,
    prev_day: f64,
    keeper: bool,
}

impl Play {
    pub fn new(seed: u32) -> Play {
        let mut world = World::new(seed);
        // it opens on a morning already under way
        world.clock = 0.14 * crate::hunt::DAY;
        let mut keep = Keep::new(seed);
        let start = crate::hunt::tree_x(seed, 0) - 3.0;
        rules::opening(&mut world, &mut keep, start);
        let mut me = Hunter::at(start);
        // a call made a moment before it opens, which the bird is answering
        me.calls = 1;
        me.to = start + 1.2;
        Play {
            world,
            keep,
            me,
            my_anim: Anim::default(),
            my_bird: Bird::default(),
            bird_anim: Anim::default(),
            role: Role::Hunter,
            seat: 0,
            colour: 0,
            friends: Vec::with_capacity(8),
            evs: Vec::with_capacity(16),
            thread: None,
            t: 0.0,
            joining: false,
            sent_me: -1.0,
            sent_world: -1.0,
            dirty: true,
            world_dirty: true,
            down: None,
            holding: false,
            next_call: 0.0,
            next_chat: 0.0,
            seen_angry: -100.0,
            heard_angry: -100.0,
            prev_phase: Phase::Guide,
            prev_here: true,
            prev_day: 0.0,
            keeper: true,
        }
    }

    /// The bird to draw: a friend's (or yours), else the reserve's.
    pub fn bird(&self) -> (Bird, Option<u8>) {
        if self.role == Role::Bird {
            return (self.my_bird, Some(self.colour));
        }
        for f in &self.friends {
            if let (Some(b), None) = (f.bird, f.went) {
                return (b, Some(f.seat));
            }
        }
        (self.world.bird, None)
    }

    /// Every hunter in the woods now (a friend going still counts until gone).
    pub fn hunters(&self, out: &mut Vec<(u8, Hunter)>) {
        out.clear();
        if self.role == Role::Hunter {
            out.push((self.seat, self.me));
        }
        for f in &self.friends {
            if let (Some(h), None) = (f.hunter, f.went) {
                out.push((f.seat, h));
            }
        }
    }

    /// Where the hunters lead: the one furthest along.
    pub fn lead(&self) -> f64 {
        let mut x = f64::NEG_INFINITY;
        if self.role == Role::Hunter {
            x = self.me.x;
        }
        for f in &self.friends {
            if let (Some(h), None) = (f.hunter, f.went) {
                x = x.max(h.x);
            }
        }
        if x.is_finite() {
            x
        } else {
            self.my_bird.to[0] - 4.0
        }
    }

    fn at_nest(&self) -> bool {
        self.world.phase == Phase::Found && (self.me.x - self.world.nest_x()).abs() < REACH + 0.4
    }

    // ---- touches

    pub fn down(&mut self, x: f64, t: f64) {
        if x.is_finite() {
            self.down = Some((x, t));
            self.holding = false;
        }
    }

    pub fn up(&mut self, x: f64) {
        if self.down.take().is_some() && !self.holding {
            self.tap(if x.is_finite() { x } else { self.me.x });
        }
        self.holding = false;
        if self.me.calling || self.me.smoking || self.my_bird.chatting {
            self.dirty = true;
        }
        self.me.calling = false;
        self.me.smoking = false;
        self.my_bird.chatting = false;
    }

    fn tap(&mut self, x: f64) {
        let x = x.clamp(-FAR, FAR);
        match self.role {
            Role::Hunter => {
                let nest = self.world.nest_x();
                if self.at_nest() && (x - nest).abs() < 3.2 {
                    self.me.chops = self.me.chops.wrapping_add(1);
                    self.me.to = self.me.x;
                } else if self.world.nest_known() && (x - nest).abs() < 1.6 {
                    // to the tree, but a step short of it, so the axe can swing
                    let side = if self.me.x < nest { -1.0 } else { 1.0 };
                    self.me.to = nest + side * 0.95;
                } else {
                    self.me.to = x;
                }
            }
            Role::Bird => {
                if self.world.phase == Phase::Feast {
                    return;
                }
                let from = self.my_bird.tree;
                let mut k = tree_at(self.world.seed, x).clamp(from - 3, from + 3);
                let (at, _) = self.my_bird.pos(self.world.clock);
                // a touch past its own tree, either way, is the next tree that way
                if k == from && (x - at[0]).abs() > 1.5 {
                    k += if x > at[0] { 1 } else { -1 };
                }
                let side = if self.lead() < x { -1.0 } else { 1.0 };
                let to = perch(self.world.seed, k, side);
                self.my_bird.fly(self.world.clock, k, to);
            }
        }
        self.dirty = true;
    }

    /// A touch held: a call (or the smoke, at the nest), or the bird's chatter, repeated while held.
    fn hold(&mut self) {
        let Some((_, t0)) = self.down else {
            return;
        };
        if !self.holding && self.t - t0 >= HOLD {
            self.holding = true;
            self.next_call = self.t;
            self.next_chat = self.t;
            self.me.to = self.me.x;
        }
        if !self.holding {
            return;
        }
        match self.role {
            Role::Hunter if self.at_nest() => self.me.smoking = true,
            Role::Hunter => {
                self.me.calling = true;
                if self.t >= self.next_call {
                    self.me.calls = self.me.calls.wrapping_add(1);
                    self.next_call = self.t + 1.6;
                    self.dirty = true;
                }
            }
            Role::Bird => {
                self.my_bird.chatting = true;
                if self.t >= self.next_chat {
                    self.my_bird.chats = self.my_bird.chats.wrapping_add(1);
                    self.next_chat = self.t + 0.7;
                    self.dirty = true;
                }
            }
        }
    }

    pub fn switch(&mut self, line: &mut Line, i: usize, on: bool) {
        if let Some(o) = self.world.on.get_mut(i) {
            *o = on;
        }
        if !line.keeper() && i < RULES.len() {
            line.send(Wire::S { i: i as u8, on }.text());
        }
        self.world_dirty = true;
    }

    // ---- each frame

    pub fn update(&mut self, line: &mut Line, t: f64, dt: f64) {
        self.t = t;
        self.evs.clear();
        self.news(line);
        self.inbox(line);
        self.recast(line);
        self.hold();
        self.mine(dt);
        for f in &mut self.friends {
            if let Some(h) = f.hunter.as_mut() {
                h.step(dt);
            }
        }
        self.keeper = line.keeper();
        if self.keeper {
            let mut hs = Vec::with_capacity(8);
            self.hunters(&mut hs);
            let (bird, owner) = self.bird();
            let friend_bird = owner.map(|_| bird);
            let party = Party {
                hunters: &hs,
                bird: friend_bird.as_ref(),
            };
            rules::step(&mut self.world, &mut self.keep, &party, dt);
        } else {
            self.world.clock += dt;
        }
        self.happened();
        self.friends
            .retain(|f| f.went.is_none_or(|w| t - w < GOING + 0.5));
        self.send(line);
    }

    /// Your own figure, moved by your touches and the hunt.
    fn mine(&mut self, dt: f64) {
        match self.role {
            Role::Hunter => {
                // the bees boil out at a cut made too soon: step back from the tree
                if self.world.angry > self.seen_angry {
                    self.seen_angry = self.world.angry;
                    if (self.me.x - self.world.nest_x()).abs() < REACH + 1.0 {
                        self.me.to = self.world.nest_x() - 3.4;
                        self.me.smoking = false;
                        self.dirty = true;
                    }
                }
                self.me.step(dt);
            }
            Role::Bird => {
                let w = &self.world;
                if w.phase == Phase::Feast && w.clock - w.since > 0.8 {
                    let at = wax_at(w.seed, w.nest);
                    if self.my_bird.to != at {
                        self.my_bird.fly(w.clock, w.nest, at);
                        self.dirty = true;
                    }
                }
            }
        }
    }

    /// Who came and went.
    fn news(&mut self, line: &mut Line) {
        for n in line.take_news() {
            match n {
                News::Joined(_) => {
                    self.joining = !line.keeper();
                    self.dirty = true;
                }
                News::Came(s) => {
                    self.gone(s);
                    self.friends.retain(|f| f.seat != s);
                    if self.friends.len() < 8 {
                        self.friends.push(Friend {
                            seat: s,
                            hunter: None,
                            bird: None,
                            came: self.t,
                            went: None,
                            anim: Anim::default(),
                        });
                    }
                    self.world_dirty = true;
                    self.dirty = true;
                }
                News::Went(s) => self.gone(s),
                News::Parted => {
                    let seats: Vec<u8> = self.friends.iter().map(|f| f.seat).collect();
                    for s in seats {
                        self.gone(s);
                    }
                    self.joining = false;
                }
            }
        }
    }

    /// A friend has gone: a hunter walks back the way they came; a bird's beads fall and the reserve's
    /// own bird flies on from where it was.
    fn gone(&mut self, seat: u8) {
        let t = self.t;
        let clock = self.world.clock;
        let mut handed = None;
        for f in self.friends.iter_mut().filter(|f| f.seat == seat) {
            if f.went.is_some() {
                continue;
            }
            f.went = Some(t);
            if let Some(h) = f.hunter.as_mut() {
                h.to = h.x - 14.0;
                h.calling = false;
                h.smoking = false;
                self.evs.push(Ev::Went { seat, bird: false });
            }
            if let Some(b) = f.bird {
                handed = Some(b);
                self.evs.push(Ev::Went { seat, bird: true });
            }
        }
        self.keep.forget(seat);
        if let Some(b) = handed {
            let (at, _) = b.pos(clock);
            self.thread = Some(Thread { t, at, seat });
            self.world.bird = b;
            self.world.bird.here = true;
            self.world.patience = 1.0;
            for f in self.friends.iter_mut().filter(|f| f.seat == seat) {
                f.bird = None;
            }
        }
    }

    /// The others' figures and the keeper's hunt.
    fn inbox(&mut self, line: &mut Line) {
        // the keeper is the lowest seat here: only its hunt is laid over ours
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            let Some(w) = Wire::read(&m.text) else {
                continue;
            };
            match w {
                Wire::H {
                    x,
                    to,
                    c,
                    cl,
                    sm,
                    ch,
                } => {
                    if let Some(f) = self.friend(m.from) {
                        f.hunter = Some(Hunter {
                            x,
                            to,
                            calls: c,
                            calling: cl,
                            smoking: sm,
                            chops: ch,
                        });
                        f.bird = None;
                    }
                }
                Wire::B { b } => {
                    if let Some(f) = self.friend(m.from) {
                        f.bird = Some(b.bird());
                        f.hunter = None;
                    }
                }
                Wire::W { c, ld, .. } => {
                    if Some(m.from) != keeper_seat || line.keeper() {
                        continue;
                    }
                    w.adopt(&mut self.world);
                    let ahead = c + 0.08;
                    if (ahead - self.world.clock).abs() > 0.3 || self.joining {
                        self.world.clock = ahead;
                    } else {
                        self.world.clock += 0.1 * (ahead - self.world.clock);
                    }
                    if self.joining {
                        self.arrive(ld);
                    }
                }
                Wire::S { i, on } => {
                    if line.keeper() {
                        self.world.on[i as usize] = on;
                        self.world_dirty = true;
                    }
                }
            }
        }
    }

    fn friend(&mut self, seat: u8) -> Option<&mut Friend> {
        if !self.friends.iter().any(|f| f.seat == seat) && self.friends.len() < 8 {
            self.friends.push(Friend {
                seat,
                hunter: None,
                bird: None,
                came: self.t,
                went: None,
                anim: Anim::default(),
            });
        }
        self.friends
            .iter_mut()
            .find(|f| f.seat == seat && f.went.is_none())
    }

    /// Joined a room: you come into its woods walking in from behind its hunters (or flying in, as the
    /// bird).
    fn arrive(&mut self, lead: f64) {
        self.joining = false;
        self.me = Hunter::at(lead - 9.0);
        self.me.to = lead - 2.0;
        self.my_anim = Anim::default();
        self.dirty = true;
    }

    /// Your part, from your seat: when it changes, your figure comes in as the new one.
    fn recast(&mut self, line: &Line) {
        let seat = line.me().unwrap_or(0);
        let r = role(line.me(), line.with_friends());
        self.seat = seat;
        if line.with_friends() {
            self.colour = seat;
        }
        if r == self.role {
            return;
        }
        let lead = self.lead();
        match r {
            Role::Bird => {
                let k = tree_at(self.world.seed, lead) + 1;
                self.my_bird = Bird {
                    from: [lead + 12.0, 15.0],
                    to: [lead + 12.0, 15.0],
                    t0: self.world.clock,
                    here: true,
                    ..Bird::default()
                };
                let to = perch(self.world.seed, k, -1.0);
                self.my_bird.fly(self.world.clock, k, to);
                self.bird_anim = Anim::default();
            }
            Role::Hunter => {
                if self.my_bird.here {
                    let (at, _) = self.my_bird.pos(self.world.clock);
                    self.thread = Some(Thread {
                        t: self.t,
                        at,
                        seat: self.colour,
                    });
                    self.world.bird = self.my_bird;
                    self.world.patience = 1.0;
                }
                self.me = Hunter::at(lead - 8.0);
                self.me.to = lead - 2.0;
                self.my_anim = Anim::default();
            }
        }
        self.role = r;
        self.dirty = true;
    }

    /// What happened this frame, from the counts and the hunt's turns.
    fn happened(&mut self) {
        let t = self.t;
        if self.role == Role::Hunter {
            let (c, x) = self.my_anim.hunter(&self.me, t);
            if c {
                self.evs.push(Ev::Call {
                    seat: self.colour,
                    x: self.me.x,
                    mine: true,
                });
            }
            if x {
                self.evs.push(Ev::Chop {
                    seat: self.seat,
                    x: self.me.x,
                    mine: true,
                });
            }
        }
        for f in &mut self.friends {
            if let Some(h) = f.hunter {
                let first = !f.anim.seen;
                let (c, x) = f.anim.hunter(&h, t);
                if first && f.went.is_none() {
                    self.evs.push(Ev::Came {
                        seat: f.seat,
                        bird: false,
                    });
                }
                if c {
                    self.evs.push(Ev::Call {
                        seat: f.seat,
                        x: h.x,
                        mine: false,
                    });
                }
                if x {
                    self.evs.push(Ev::Chop {
                        seat: f.seat,
                        x: h.x,
                        mine: false,
                    });
                }
            }
        }
        self.bird_said();
        self.turns();
    }

    fn bird_said(&mut self) {
        let (b, owner) = self.bird();
        let clock = self.world.clock;
        if self.bird_anim.bird(&b, self.t) && b.here {
            let (at, _) = b.pos(clock);
            self.evs.push(Ev::Chat {
                at,
                friend: owner.is_some(),
            });
        }
        if b.here != self.prev_here {
            self.evs
                .push(if b.here { Ev::BirdCame } else { Ev::BirdLeft });
            self.prev_here = b.here;
        }
        for f in &mut self.friends {
            if f.bird.is_some() && f.went.is_none() && !f.anim.seen {
                f.anim.seen = true;
                self.evs.push(Ev::Came {
                    seat: f.seat,
                    bird: true,
                });
            }
        }
    }

    fn turns(&mut self) {
        let w = &self.world;
        if w.phase != self.prev_phase {
            match w.phase {
                Phase::Found => self.evs.push(Ev::Found),
                Phase::Feast => self.evs.push(Ev::Feast),
                _ => {}
            }
            self.prev_phase = w.phase;
            self.world_dirty = true;
        }
        if w.angry > self.heard_angry {
            self.heard_angry = w.angry;
            if w.stinging() {
                self.evs.push(Ev::Angry);
            }
        }
        let day = (w.clock / crate::hunt::DAY).floor();
        if day > self.prev_day {
            self.prev_day = day;
            self.evs.push(Ev::Dawn);
        }
    }

    /// Your figure to the others a few times a second (at once when it acts); the hunt, if you keep it.
    fn send(&mut self, line: &mut Line) {
        if !line.with_friends() {
            return;
        }
        let t = self.t;
        if (self.dirty && t - self.sent_me > 0.06) || t - self.sent_me > 0.2 {
            let w = match self.role {
                Role::Hunter => Wire::hunter(&self.me),
                Role::Bird => Wire::B {
                    b: BirdW::of(&self.my_bird),
                },
            };
            line.send(w.text());
            self.sent_me = t;
            self.dirty = false;
        }
        let due = (self.world_dirty && t - self.sent_world > 0.08) || t - self.sent_world > 0.25;
        if line.keeper() && due {
            line.send(Wire::world(&self.world, self.lead()).text());
            self.sent_world = t;
            self.world_dirty = false;
        }
    }

    /// What the nest looks like now: (where, smoke 0..1, cuts made of `CHOPS`).
    pub fn nest(&self) -> ([f64; 2], f64, f64) {
        let w = &self.world;
        (hole(w.seed, w.nest), w.smoke, w.chops as f64 / CHOPS as f64)
    }
}
