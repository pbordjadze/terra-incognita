//! The monkey's friend, for a toy that can be played together (`Toy::together`): a second phone in the same
//! room through the relay in memory (`together::relay`), which says back what it hears (now and then
//! mangled), while the monkey starts rooms, leaves them, drops the friend's line and hands the toy junk from
//! the relay. On a stream of its own, so a toy alone plays as it always did.

use super::monkey::{Monkey, Rng};
use crate::chrome::{In, Out};
use crate::together::{relay::Relay, Ask, Line, State};
use crate::Toy;

pub(super) struct Friend {
    rng: Rng,
    relay: Relay,
    line: Line,
}

impl Friend {
    pub(super) fn new(seed: u64) -> Friend {
        let mut rng = Rng(seed.wrapping_mul(0xA24B_AED4_963E_E407) ^ 0xF12E);
        let lag = [0.0, 0.03, 0.12, 0.4][rng.below(4)];
        Friend {
            rng,
            relay: Relay::new(lag),
            line: Line::default(),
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
                self.line.ask(Ask::Join(code), Some(&g));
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
        if r.every(0.08, dt) {
            let junk = [
                r#"{"you":250,"here":[0,1,1e9]}"#,
                r#"{"from":1,"m":""}"#,
                r#"{"from":7,"m":"{\"x\":1e308}"}"#,
                r#"{"from":1,"m":"null"}"#,
                r#"{"here":[]}"#,
                "][",
            ];
            let j = junk[r.below(junk.len())];
            k.act(format!("together: the relay says {j}"));
            k.host.send(In::Together(Ask::Got(j.into())));
        }
        self.line.tick(t, Some(&g));
        for op in self.line.take_ops() {
            self.relay.op(1, op, t);
        }
        for (p, a) in self.relay.due(t) {
            if p == 0 {
                k.host.send(In::Together(a));
            } else {
                self.line.ask(a, Some(&g));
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
