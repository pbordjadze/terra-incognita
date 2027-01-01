//! Writes the toy's played plans (`toys/silbo/plans/start.json`, `together.json`, `switches.json`): the game
//! is run here without pictures, as the keeper's phone runs it, to learn when each turn starts and which
//! word it deals, and the plans' fingers then pick the right cards and whistle each word by tracing its line
//! as the book has it (a finger's height is the whistle's: view.rs › `Lay::pitch`).
//!
//!     cd toys && cargo run --release -p silbo --example plans
//!
//! Run it again whenever the game's timing, the words or the deal change; then play the plans.

use serde_json::{json, Value};
use silbo::game::{Game, Phase, SHEPHERD};
use silbo::play::SEED;
use silbo::words::{self, Rules, RATE, WORDS};

/// The plans' phone, in points (1179 x 2556 at 3 pixels a point).
const W: f64 = 393.0;
const H: f64 = 852.0;
const DT: f64 = 1.0 / 60.0;

fn y_of(p: f32) -> f64 {
    // (view.rs: the finger's height from 0.84 of the screen down to 0.1)
    H * (0.84 - f64::from(p) * 0.74)
}

/// The game as the keeper runs it, with a clock.
struct Sim {
    g: Game,
    t: f64,
    here: Vec<u8>,
}

impl Sim {
    fn new(here: &[u8]) -> Sim {
        let mut g = Game::new(SEED);
        g.clock = silbo::game::SHEP_AT + 0.35;
        Sim {
            g,
            t: 0.0,
            here: here.to_vec(),
        }
    }
    fn step(&mut self) {
        self.g.step(DT, &self.here, SEED, Rules::default());
        self.t += DT;
    }
    fn until(&mut self, mut f: impl FnMut(&Game) -> bool) -> f64 {
        while !f(&self.g) && self.t < 600.0 {
            self.step();
        }
        self.t
    }
    fn wait(&mut self, s: f64) {
        let end = self.t + s;
        while self.t < end {
            self.step();
        }
    }
    /// Runs to the next turn's start.
    fn next_turn(&mut self) -> f64 {
        let n = self.g.turn;
        self.until(|g| g.turn != n && g.phase == Phase::Listen)
    }
    fn word(&self) -> &'static str {
        WORDS[usize::from(self.g.word)].es
    }
}

/// A finger tracing a word's line from `t0`, lifted where the whistle breaks; returns its events and its end.
fn whistle(word: &str, t0: f64, x: f64, id0: u64) -> (Vec<Value>, f64) {
    let line = words::line(word, Rules::default());
    let mut ev = Vec::new();
    let mut id = id0;
    let mut down = false;
    let mut last = [x, y_of(0.5)];
    for (k, p) in line.iter().enumerate() {
        let t = t0 + k as f64 / f64::from(RATE);
        let t = (t * 1000.0).round() / 1000.0;
        let at = [x, (y_of(p.max(0.0)) * 10.0).round() / 10.0];
        if *p >= 0.0 {
            if !down {
                id += 1;
                ev.push(json!({"t": t, "down": at, "id": id}));
                down = true;
            } else if k % 2 == 0 {
                ev.push(json!({"t": t, "move": at, "id": id}));
            }
            last = at;
        } else if down {
            ev.push(json!({"t": t, "up": last, "id": id}));
            down = false;
        }
    }
    let end = t0 + line.len() as f64 / f64::from(RATE);
    if down {
        ev.push(json!({"t": (end * 1000.0).round() / 1000.0, "up": last, "id": id}));
    }
    (ev, end)
}

fn r(t: f64) -> f64 {
    (t * 100.0).round() / 100.0
}

/// The plan alone: the shepherd whistles and you pick it; you whistle and he picks; again, once missed.
fn start() -> Value {
    let mut s = Sim::new(&[0]);
    let mut ev: Vec<Value> = Vec::new();
    let mut shots = vec![json!(0.3), json!(1.0)];
    let mut said = Vec::new();
    for round in 0..2 {
        // the shepherd's turn: listen, pick (the second time, the wrong card)
        let done = s.until(|g| g.done);
        let at = done + 0.8;
        s.wait(at - s.t);
        let card = if round == 0 { "answer" } else { "wrong" };
        ev.push(json!({"t": r(at), "tap": card}));
        said.push(format!("{} ({})", s.word(), card));
        let c = if round == 0 { s.g.at } else { (s.g.at + 1) % 3 };
        s.g.guess(0, c);
        shots.push(json!(r(at + 0.6)));
        let t1 = s.next_turn();
        // your turn: the word's line traced, a moment after it starts
        let word = s.word();
        said.push(word.to_string());
        let begin = t1 + 1.2;
        s.wait(begin - s.t);
        s.g.begin();
        let (fe, _) = whistle(word, r(begin), W * 0.55, 10 + round * 20);
        ev.extend(fe);
        let span =
            (words::seconds(&words::line(word, Rules::default())) as f64 + 0.7).clamp(1.6, 8.0);
        shots.push(json!(r(begin + span * 0.6)));
        s.wait(span);
        s.g.finish(span);
        s.wait(s.g.len + 1.0);
        let at = s.g.at;
        s.g.guess(SHEPHERD, at);
        shots.push(json!(r(s.t + 1.5)));
        s.next_turn();
    }
    let end = s.t + 3.0;
    eprintln!("start: {} ({:.1} s)", said.join(", "), end);
    json!({
        "_": format!("Alone on the ledge: the shepherd whistles a word across and the finger picks its card; then the finger whistles the word on its own card by tracing its line, and the shepherd picks it; a goat comes up for each; the second time the shepherd's word is missed. The words: {}. Written by examples/plans.rs.", said.join(", ")),
        "size": [1179, 2556], "ppp": 3, "seconds": r(end), "fps": 24,
        "events": ev,
        "film": {"from": 0.0, "to": r(end), "every": 0.041666667, "fingers": true},
        "shots": shots, "audio": true
    })
}

/// Two phones: one starts a room, the other joins; the shepherd whistles to both, then each whistles to
/// the other; at the end the friend leaves and the shepherd carries on.
fn together() -> Value {
    let mut s = Sim::new(&[0, 1]);
    let mut a: Vec<Value> = vec![json!({"t": 0.3, "together": "start"})];
    let mut b: Vec<Value> = vec![json!({"t": 0.9, "together": "join"})];
    let mut shots_a = vec![json!(0.5), json!(1.6)];
    let mut shots_b = vec![json!(1.6)];
    let mut said = Vec::new();
    // the shepherd's turn: both pick right
    let done = s.until(|g| g.done);
    a.push(json!({"t": r(done + 0.9), "tap": "answer"}));
    b.push(json!({"t": r(done + 1.5), "tap": "answer"}));
    said.push(s.word().to_string());
    s.wait(done + 1.6 - s.t);
    let at = s.g.at;
    s.g.guess(0, at);
    s.g.guess(1, at);
    shots_a.push(json!(r(s.t + 0.6)));
    shots_b.push(json!(r(s.t + 0.6)));
    // each phone's turn: one whistles, the other picks
    for (whistler, id) in [(0u8, 10u64), (1, 40)] {
        let t1 = s.next_turn();
        assert_eq!(
            s.g.who, whistler,
            "the turns go round the shepherd and the seats"
        );
        let word = s.word();
        said.push(word.to_string());
        let begin = t1 + 1.3;
        s.wait(begin - s.t);
        s.g.begin();
        let (fe, _) = whistle(word, r(begin), W * 0.55, id);
        let span =
            (words::seconds(&words::line(word, Rules::default())) as f64 + 0.7).clamp(1.6, 8.0);
        let (mine, theirs, my_shots, their_shots) = if whistler == 0 {
            (&mut a, &mut b, &mut shots_a, &mut shots_b)
        } else {
            (&mut b, &mut a, &mut shots_b, &mut shots_a)
        };
        mine.extend(fe);
        my_shots.push(json!(r(begin + span * 0.6)));
        their_shots.push(json!(r(begin + span * 0.8 + 0.5)));
        let pick = begin + span + 1.2;
        theirs.push(json!({"t": r(pick), "tap": "answer"}));
        s.wait(pick + 0.3 - s.t);
        s.g.finish(span);
        let at = s.g.at;
        s.g.guess(1 - whistler, at);
        my_shots.push(json!(r(s.t + 0.8)));
        their_shots.push(json!(r(s.t + 0.8)));
    }
    // the friend goes; the shepherd whistles on to the one left
    let t3 = s.next_turn();
    said.push(s.word().to_string());
    b.push(json!({"t": r(t3 + 0.5), "together": "leave"}));
    shots_a.push(json!(r(t3 + 2.6)));
    s.here = vec![0];
    let done = s.until(|g| g.done);
    a.push(json!({"t": r(done + 0.8), "tap": "answer"}));
    let end = done + 4.5;
    shots_a.push(json!(r(done + 1.6)));
    eprintln!("together: {} ({:.1} s)", said.join(", "), end);
    json!({
        "_": format!("Two phones by link: one starts a room and the other joins; the shepherd whistles to both and both pick; each phone whistles its word to the other, who picks it; the friend leaves and the shepherd carries on. The words: {}. Written by examples/plans.rs.", said.join(", ")),
        "size": [1179, 2556], "ppp": 3, "seconds": r(end), "fps": 24, "lag": 0.1,
        "events": a,
        "film": {"from": 0.0, "to": r(end), "every": 0.041666667, "fingers": true},
        "shots": shots_a, "audio": true,
        "friend": {
            "events": b,
            "shots": shots_b,
            "film": {"from": 0.0, "to": r(end), "every": 0.041666667, "fingers": true}
        }
    })
}

/// The switches: vowels all at one height (the shepherd's line goes flat), then the consonants gone too
/// (the word on your card is one smooth glide).
fn switches() -> Value {
    let mut s = Sim::new(&[0]);
    let mut ev = vec![
        json!({"t": 0.5, "tap": "switches"}),
        json!({"t": 0.8, "switch": [0, false]}),
        json!({"t": 1.3, "tap": [196, 120], "inert": true}),
    ];
    let done = s.until(|g| g.done).max(1.5);
    ev.push(json!({"t": r(done + 0.6), "tap": "answer"}));
    s.wait(done + 0.6 - s.t);
    let at = s.g.at;
    s.g.guess(0, at);
    let t1 = s.next_turn();
    eprintln!("switches: your word {}", s.word());
    ev.push(json!({"t": r(t1 + 1.5), "tap": "switches"}));
    ev.push(json!({"t": r(t1 + 1.8), "switch": [1, false]}));
    ev.push(json!({"t": r(t1 + 2.3), "tap": [196, 120], "inert": true}));
    let end = t1 + 4.5;
    json!({
        "_": "The rules' switches: with vowels no longer heights, the shepherd's word is a flat line at one height; on your turn, with consonants no longer bending or breaking it, the word on your card is one smooth glide. Written by examples/plans.rs.",
        "size": [1179, 2556], "ppp": 3, "seconds": r(end), "fps": 20,
        "events": ev,
        "shots": [{"t": 0.4, "name": "on"}, {"t": 1.0, "name": "open"}, {"t": r(done + 1.2), "name": "flat"}, {"t": r(t1 + 1.2), "name": "word"}, {"t": r(t1 + 3.2), "name": "glide"}],
        "audio": true
    })
}

fn main() -> anyhow::Result<()> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plans");
    std::fs::create_dir_all(&dir)?;
    for (name, plan) in [
        ("start", start()),
        ("together", together()),
        ("switches", switches()),
    ] {
        std::fs::write(
            dir.join(format!("{name}.json")),
            serde_json::to_string(&plan)? + "\n",
        )?;
    }
    Ok(())
}
