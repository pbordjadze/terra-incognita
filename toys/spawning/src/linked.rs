//! Playing together (`toy_kit::together`): who keeps which colony, what the room says and what this phone
//! tells it (the words themselves are `friends.rs`), and how a friend shows: their colour, their touches,
//! their swirls, a ring when they come and when they go.

use crate::friends::{self, Word};
use crate::night::{self, Night};
use crate::reef::SEATS;
use crate::{Spawning, MOST, SEND_HOLD_S, SEND_NIGHT_S};
use toy_kit::together::News;
use toy_kit::Ctx;

impl Spawning {
    /// Who keeps which colony now: the readers here by seat, the rest the reef's own.
    pub(crate) fn seat_colonies(&mut self, ctx: &Ctx) {
        let line = &ctx.together;
        self.seat = line.me().unwrap_or(0).min(MOST - 1);
        let here: Vec<u8> = if line.with_friends() {
            line.here().to_vec()
        } else {
            vec![self.seat]
        };
        for (i, c) in self.reef.iter_mut().enumerate() {
            let seat = here
                .iter()
                .copied()
                .find(|s| SEATS[*s as usize % SEATS.len()] == i && *s < MOST);
            if c.seat.is_some() && seat.is_none() {
                // a reader gone: the reef takes their colony back, keeping the reef's time, and their
                // colour fades from it
                if !c.spawned {
                    c.holding = false;
                }
                c.was = c.seat;
                c.leaving = 1.0;
            }
            if seat.is_some() {
                c.was = seat;
            }
            c.seat = seat;
        }
    }

    /// What the room says: who came and went, then each friend's words.
    pub(crate) fn hear(&mut self, ctx: &mut Ctx) {
        for news in ctx.together.take_news() {
            self.news(news);
        }
        let keeper = ctx.together.keeper();
        let me = ctx.together.me();
        for m in ctx.together.take() {
            let Some(w) = Word::read(&m.text) else {
                continue;
            };
            if m.from >= MOST || Some(m.from) == me {
                continue;
            }
            self.word(m.from, w, keeper);
        }
    }

    fn news(&mut self, news: News) {
        match news {
            News::Came(s) | News::Joined(s) => {
                let i = SEATS[s as usize % SEATS.len()];
                self.reef[i].glow = 1.0;
                self.sound.pluck(i);
                // their colour poured into the dish over their colony, and a ring from it
                let head = self.head(i);
                let pts = self.points();
                let tint = crate::draw::TINT[s as usize % 4];
                self.dye
                    .pour(head[0] / pts[0], head[1] / pts[1] - 0.06, tint, 1.0, 3.2);
                self.call(head, s, false);
            }
            News::Went(s) => {
                let i = SEATS[s as usize % SEATS.len()];
                self.reef[i].glow = 0.8;
                self.reef[i].holding = false;
                self.sound.pluck(i);
                let head = self.head(i);
                self.call(head, s, true);
            }
            News::Parted => {}
        }
    }

    /// A colony's head on screen (points).
    pub(crate) fn head(&self, i: usize) -> [f32; 2] {
        let pts = self.points();
        let c = &self.reef[i];
        let foot = c.foot(pts);
        [foot[0], foot[1] + c.top() * c.unit(pts[0]) * 0.55]
    }

    /// A ring in a seat's colour from a place (points), spreading or (`inward`) closing.
    pub(crate) fn call(&mut self, at: [f32; 2], seat: u8, inward: bool) {
        let k = self.ppp as f32;
        if self.calls.len() >= 8 {
            self.calls.remove(0);
        }
        self.calls.push(([at[0] * k, at[1] * k], 0.0, seat, inward));
    }

    /// One friend's word (checked), from their seat.
    fn word(&mut self, from: u8, w: Word, keeper: bool) {
        let i = SEATS[from as usize % SEATS.len()];
        if let Some(n) = w.night() {
            if !keeper {
                self.follow(n);
            }
        }
        if self.dawn.is_none() {
            if let Some(h) = w.h {
                let c = &mut self.reef[i];
                if !c.spawned {
                    c.holding = h > 0.0;
                    c.set = c.set.max(h);
                }
            }
            if let Some(g) = w.g {
                if !self.reef[i].spawned {
                    self.reef[i].spawn(g);
                    self.reef[i].holding = false;
                    self.sound.pluck(i);
                }
            }
        }
        if let Some(b) = w.b {
            self.water.blow(b);
        }
        // where their finger is: a ring in their colour where they touch, their swirl in the dish
        if let Some(p) = w.p {
            let k = self.ppp as f32;
            let pts = self.points();
            self.press_at([p[0] * pts[0] * k, p[1] * pts[1] * k], from);
            self.sound.0.touch.add(0.6);
        }
        if let Some(sw) = w.s {
            self.stir(sw[0], sw[1], sw[2], from);
        }
        if let (Some(l), Some(z)) = (w.l, w.z) {
            if !keeper && z == self.night.round {
                self.heard_larvae = Some((z, l));
            }
        }
    }

    /// The keeper's night, followed: another night is taken up at once, the same one's clock eased onto.
    fn follow(&mut self, n: friends::Heard) {
        if n.round != self.night.round || n.seed != self.night.seed {
            let mut night = Night::new(n.round, n.seed);
            night.t = n.t.clamp(0.0, night::LONGEST_S);
            self.begin(night);
            return;
        }
        let gap = n.t - self.night.t;
        if self.dawn.is_some() {
            return;
        }
        if gap.abs() > 1.5 {
            self.night.t = n.t;
        } else {
            self.night.t += gap * 0.2;
        }
    }

    pub(crate) fn tell(&mut self, ctx: &mut Ctx, dt: f32) {
        if !ctx.together.with_friends() {
            return;
        }
        self.since_night += dt;
        self.since_hold += dt;
        self.since_blow += dt;
        if ctx.together.keeper() && self.since_night >= SEND_NIGHT_S && self.dawn.is_none() {
            self.since_night = 0.0;
            let n = &self.night;
            let w = Word {
                n: Some([n.round as f64, n.seed as f64, n.t as f64]),
                ..Word::default()
            };
            ctx.together.send(w.text());
        }
        let mine = &self.reef[self.mine()];
        if mine.holding && !mine.spawned && self.since_hold >= SEND_HOLD_S {
            self.since_hold = 0.0;
            ctx.together.send(
                Word {
                    h: Some(mine.set.clamp(0.0, 1.0)),
                    ..Word::default()
                }
                .text(),
            );
        }
        if self.blown != 0.0 && self.since_blow >= 0.2 {
            self.since_blow = 0.0;
            ctx.together.send(
                Word {
                    b: Some(self.blown.clamp(-1.0, 1.0)),
                    ..Word::default()
                }
                .text(),
            );
            self.blown = 0.0;
        }
    }
}
