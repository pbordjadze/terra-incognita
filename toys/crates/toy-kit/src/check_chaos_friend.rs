//! The monkey's friend, for a toy that can be played together (`Toy::together`): a second phone in the same
//! room through the relay in memory (`together::relay`), which says back what it hears (now and then
//! mangled), while the monkey starts rooms, leaves them, drops the friend's line and hands the toy junk from
//! the relay. On a stream of its own, so a toy alone plays as it always did.
//!
//! A world toy (`together::Together::world`) gets strangers instead (check_world.rs): a seeded few to forty,
//! coming and going, saying what the toy says a stranger might, replaying and mangling what they hear, while
//! the monkey drops the phone's line, kills its socket quietly and hands it junk from the relay.

use super::monkey::{Monkey, Rng};
use crate::check::world::Strangers;
use crate::chrome::{In, Out};
use crate::together::{relay::Relay, Ask, Line, State, Together};
use crate::Toy;

/// What the relay might say that no relay should.
const FRIENDS_JUNK: [&str; 6] = [
    r#"{"you":250,"here":[0,1,1e9]}"#,
    r#"{"from":1,"m":""}"#,
    r#"{"from":7,"m":"{\"x\":1e308}"}"#,
    r#"{"from":1,"m":"null"}"#,
    r#"{"here":[]}"#,
    "][",
];
/// What the relay might say that no relay should.
const WORLD_JUNK: [&str; 6] = [
    r#"{"you":250,"here":[0,1,1e9]}"#,
    r#"{"here":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,199,200,255]}"#,
    r#"{"from":199,"m":"{\"k\":\"x\"}"}"#,
    r#"{"from":3,"m":"null"}"#,
    r#"{"here":[]}"#,
    "][",
];

pub(super) struct Friend {
    rng: Rng,
    relay: Relay,
    line: Line,
    /// A world toy's strangers, made on its first frame.
    strangers: Option<Strangers>,
    seed: u64,
}

impl Friend {
    pub(super) fn new(seed: u64) -> Friend {
        let mut rng = Rng(seed.wrapping_mul(0xA24B_AED4_963E_E407) ^ 0xF12E);
        let lag = [0.0, 0.03, 0.12, 0.4][rng.below(4)];
        Friend {
            rng,
            relay: Relay::new(lag),
            line: Line::default(),
            strangers: None,
            seed,
        }
    }

    /// One frame: the toy's events (as the frame took them) to the relay, what the relay says back to
    /// each phone, the friend's echo, and now and then a turn of the monkey's.
    pub(super) fn step<T: Toy>(&mut self, k: &mut Monkey<T>, events: Vec<Out>, dt: f64) {
        let t = k.t;
        let game = k.host.toy.together();
        for e in events {
            if let Out::Together { together } = e {
                self.relay.op(0, together, t);
            }
        }
        let Some(g) = game else {
            self.line.tick(t, None);
            return;
        };
        if g.world {
            self.world(k, &g, dt);
        } else {
            self.friends(k, &g, dt);
        }
    }

    /// A friends' toy's frame: rooms started and left, the friend joining and dropping, junk, the echo.
    fn friends<T: Toy>(&mut self, k: &mut Monkey<T>, g: &Together, dt: f64) {
        let t = k.t;
        let r = &mut self.rng;
        let ours = k.host.ctx.together.state();
        if ours == State::Alone && r.every(0.5, dt) {
            k.act("together: play together".into());
            k.host.send(In::Together(Ask::Start));
        } else if ours != State::Alone && r.every(0.04, dt) {
            k.act("together: leave".into());
            k.host.send(In::Together(Ask::Leave));
        }
        let code = k.host.ctx.together.code().map(str::to_string);
        if let (Some(code), State::Alone) = (code, self.line.state()) {
            if r.every(1.0, dt) {
                k.act(format!("together: a friend joins {code}"));
                self.line.ask(Ask::Join(code), Some(g));
            }
        }
        if self.line.state() == State::Open && r.every(0.05, dt) {
            if r.every(0.5, 1.0) {
                k.act("together: the friend's line drops".into());
                self.relay.drop_phone(1, t);
            } else {
                k.act("together: the friend's socket dies without a close".into());
                self.relay.vanish(1, t);
            }
        }
        lie(k, r, dt, &FRIENDS_JUNK);
        self.line.tick(t, Some(g));
        for op in self.line.take_ops() {
            self.relay.op(1, op, t);
        }
        for (p, a) in self.relay.due(t) {
            if p == 0 {
                k.host.send(In::Together(a));
            } else {
                self.line.ask(a, Some(g));
            }
        }
        for m in self.line.take() {
            let text = match self.rng.below(10) {
                0 => m.text.chars().rev().collect(),
                1 => m.text.replace(|c: char| c.is_ascii_digit(), "9"),
                2 => m.text.chars().take(m.text.len() / 2).collect(),
                _ => m.text,
            };
            self.line.send(text);
        }
        let _ = self.line.take_news();
    }
}

impl Friend {
    /// A world toy's frame: strangers in its room, the phone's line dropped and lied to now and then.
    fn world<T: Toy>(&mut self, k: &mut Monkey<T>, g: &Together, dt: f64) {
        let t = k.t;
        k.host.ctx.together.allow_world();
        let seed = self.seed;
        let r = &mut self.rng;
        let strangers = self.strangers.get_or_insert_with(|| {
            let n = [0, 40, 12, 3, 1][(seed % 5) as usize];
            k.act(format!("together: a world with {n} strangers"));
            Strangers::new(n, seed, 2, true)
        });
        if r.every(0.03, dt) {
            k.act("together: the phone's line drops".into());
            self.relay.drop_phone(0, t);
        } else if r.every(0.015, dt) {
            k.act("together: the phone's socket dies without a close".into());
            self.relay.vanish(0, t);
        }
        lie(k, r, dt, &WORLD_JUNK);
        for (p, a) in self.relay.due(t) {
            if p == 0 {
                k.host.send(In::Together(a));
            } else {
                strangers.deliver(p, a, g);
            }
        }
        strangers.step(&k.host.toy, g, &mut self.relay, t);
        for said in strangers.take_said() {
            k.act(format!("together: {said}"));
        }
    }
}

/// Now and then, junk from the relay to the phone.
fn lie<T: Toy>(k: &mut Monkey<T>, r: &mut Rng, dt: f64, junk: &[&str]) {
    if r.every(0.08, dt) {
        let j = junk[r.below(junk.len())];
        k.act(format!("together: the relay says {j}"));
        k.host.send(In::Together(Ask::Got(j.into())));
    }
}
