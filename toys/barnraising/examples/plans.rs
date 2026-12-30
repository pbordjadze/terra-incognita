//! Writes the toy's played plans (`toys/barnraising/plans/*.json`): the game is run here without pictures, as
//! the keeper's phone runs it, to learn when each call comes and each stage starts, and the plans' fingers
//! then tap on the calls and on the pegs as a player would.
//!
//!     cd toys && cargo run --release -p barnraising --example plans
//!
//! Run it again whenever the game's timing changes; then play the plans.

use barnraising::game::{Game, Rules, Stage, CALL, OPEN_CLOCK, PEGS, STEP};
use serde_json::{json, Value};

const FPS: f64 = 24.0;

/// The game as the keeper runs it, on the plan's clock.
#[derive(Clone)]
struct Sim {
    g: Game,
    t: f64,
    crews: Vec<u8>,
    rules: Rules,
    acc: f64,
}

/// What a player does: heave on each call (`late` seconds after it; None skips), peg every `peg_gap`.
struct Player {
    seat: u8,
    late: f64,
    anchor: &'static str,
    skip: Vec<(f64, f64)>,
    from: f64,
    to: f64,
}

impl Sim {
    fn new() -> Sim {
        Sim {
            g: Game::new(),
            t: 0.0,
            crews: vec![0],
            rules: Rules::default(),
            acc: 0.0,
        }
    }

    /// Runs the plan's span, the players heaving and pegging; returns each player's taps.
    fn run(&mut self, players: &[Player], until: f64, joins: &[(f64, Vec<u8>)]) -> Vec<Vec<Value>> {
        let mut taps: Vec<Vec<Value>> = players.iter().map(|_| Vec::new()).collect();
        let mut next_peg = vec![0.0f64; players.len()];
        let dt = 1.0 / FPS;
        let mut seen = (self.g.stage, self.g.bent);
        while self.t < until {
            if (self.g.stage, self.g.bent) != seen {
                seen = (self.g.stage, self.g.bent);
                eprintln!(
                    "  {:.2}: {:?} bent {} slips {}",
                    self.t, seen.0, seen.1, self.g.slips
                );
            }
            for (at, crews) in joins {
                if (self.t - at).abs() < dt * 0.5 {
                    self.crews = crews.clone();
                }
            }
            for (k, p) in players.iter().enumerate() {
                if self.t < p.from
                    || self.t > p.to
                    || p.skip.iter().any(|s| (s.0..s.1).contains(&self.t))
                {
                    continue;
                }
                let (c, off) = Game::call_near(self.g.clock);
                let want = p.late as f32;
                if self.g.stage == Stage::Raise
                    && (off - want).abs() < (dt * 0.5) as f32
                    && self.g.can_heave(p.seat, c)
                {
                    // a friend's heave begins as their phone times it (`play::AHEAD`)
                    let at = self.g.total
                        + if p.seat == 0 {
                            barnraising::game::DELAY
                        } else {
                            barnraising::play::AHEAD
                        };
                    self.g.heave_at(p.seat, c, off, &self.crews, self.rules, at);
                    taps[k].push(json!({"t": r3(self.t), "tap": "heave"}));
                }
                if self.g.stage == Stage::Peg && self.t >= next_peg[k] && self.g.since > 0.3 {
                    // the inner pegs (the ends can fall past a small screen's edges: `Barn::anchors`)
                    let open: Vec<usize> = self
                        .g
                        .open_pegs()
                        .filter(|&i| (1..PEGS - 1).contains(&i))
                        .collect();
                    let pick = if p.anchor == "peg" {
                        open.first()
                    } else {
                        open.last()
                    };
                    if let Some(&i) = pick {
                        self.g.peg(p.seat, i);
                        taps[k].push(json!({"t": r3(self.t), "tap": p.anchor}));
                        next_peg[k] = self.t + 0.45;
                    }
                }
            }
            self.acc += dt;
            while self.acc >= STEP {
                self.acc -= STEP;
                self.g.tick(&self.crews, self.rules);
            }
            self.g.events.clear();
            self.t += dt;
        }
        taps
    }

    fn report(&self) -> String {
        format!(
            "t {:.1} stage {:?} bent {} since {:.1}",
            self.t, self.g.stage, self.g.bent, self.g.since
        )
    }
}

fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn write(name: &str, v: &Value) {
    let path = format!("barnraising/plans/{name}.json");
    std::fs::write(&path, serde_json::to_string(v).unwrap_or_default() + "\n").ok();
    println!("wrote {path}");
}

/// Alone: two bents raised on the call (one let slip by missing calls), the pegs pinned, the frame done,
/// the picture and the bell.
fn start() {
    let mut sim = Sim::new();
    let me = Player {
        seat: 0,
        late: 0.06,
        anchor: "peg",
        skip: vec![(2.5, 6.0)],
        from: 0.4,
        to: 999.0,
    };
    let taps = sim.run(&[me], 80.0, &[]);
    println!("start: {}", sim.report());
    let end = 70.0;
    write(
        "start",
        &json!({
            "_": "Alone: the second bent going up on the call (a few calls missed, so it racks and slips), the next bents pinned and raised, the plates and rafters, everyone on the frame for the picture, the bell. Written by examples/plans.rs.",
            "seconds": end, "fps": FPS, "audio": true,
            "events": taps[0].iter().filter(|e| e["t"].as_f64().unwrap_or(0.0) < end).collect::<Vec<_>>(),
            "shots": [0.5, 5.0, 9.0, 15.0, 17.5, 24.0, 52.0, 57.0, 62.5, 66.0],
            "film": {"from": 0.0, "to": end, "every": 1.0 / FPS, "fingers": true}
        }),
    );
}

/// Two phones by link: one starts, the other joins and comes up the lane; both lift and pin, a side each;
/// the rafters and the picture on both phones at once; then the friend leaves at dinner.
fn together() {
    let mut sim = Sim::new();
    let join = 1.0;
    let leave = 49.0;
    let me = Player {
        seat: 0,
        late: 0.05,
        anchor: "peg",
        skip: vec![],
        from: 0.4,
        to: 999.0,
    };
    let friend = Player {
        seat: 1,
        late: 0.12,
        anchor: "pegr",
        skip: vec![],
        from: join + 1.5,
        to: leave - 0.3,
    };
    let taps = sim.run(
        &[me, friend],
        80.0,
        &[(join + 0.1, vec![0, 1]), (leave, vec![0])],
    );
    println!("together: {}", sim.report());
    let end = 58.0;
    let cut = |v: &Vec<Value>| {
        v.iter()
            .filter(|e| e["t"].as_f64().unwrap_or(0.0) < end)
            .cloned()
            .collect::<Vec<_>>()
    };
    let mut mine = vec![json!({"t": 0.3, "together": "start"})];
    mine.extend(cut(&taps[0]));
    let mut theirs = vec![json!({"t": join, "together": "join"})];
    theirs.extend(cut(&taps[1]));
    theirs.push(json!({"t": leave, "together": "leave"}));
    let film = json!({"from": 0.0, "to": end, "every": 1.0 / FPS, "fingers": true});
    write(
        "together",
        &json!({
            "_": "Two phones by link: one starts a room and the other joins, its crew coming up in a buggy; each lifts a side on the call and pins pegs from its own end, in its own dye; the rafters, the picture and the bell on both phones at once; then the friend leaves at dinner. Written by examples/plans.rs.",
            "seconds": end, "fps": FPS, "audio": true, "lag": 0.1,
            "events": mine,
            "shots": [2.0, 5.0, 8.0, 12.6, 20.0, 30.0, 40.0, 45.0, 51.0, 56.0],
            "film": film,
            "friend": {"events": theirs, "shots": [2.0, 5.0, 8.0, 12.6, 20.0, 30.0, 40.0, 45.0], "film": film}
        }),
    );
}

/// The braces switched off: the bent racks out of square at once as one side leads.
fn switches() {
    let mut sim = Sim::new();
    let me = Player {
        seat: 0,
        late: 0.4,
        anchor: "peg",
        skip: vec![],
        from: 3.0,
        to: 999.0,
    };
    sim.rules.braces = false;
    let taps = sim.run(&[me], 14.0, &[]);
    let mut ev = vec![
        json!({"t": 0.6, "tap": "switches"}),
        json!({"t": 1.0, "switch": [1, false]}),
        json!({"t": 1.6, "tap": [196, 120], "inert": true}),
    ];
    ev.extend(taps[0].iter().cloned());
    write(
        "switches",
        &json!({
            "_": "The braces switched off: the bent sheds them and racks as soon as one side leads; heaves off the call. Written by examples/plans.rs.",
            "seconds": 14.0, "fps": FPS, "audio": true, "events": ev, "shots": [0.4, 1.4, 3.0, 7.0, 12.0]
        }),
    );
}

/// The keeper leaves: two phones raise a bent together, then the one who started the room goes; the
/// friend's phone takes the frame on alone, the neighbours at the other side, and both phones see the
/// other's crew go back up the deck to their buggy.
fn leaving() {
    let mut sim = Sim::new();
    let join = 1.0;
    let leave = 21.0;
    let player = |seat: u8, late: f64, anchor: &'static str, from: f64| Player {
        seat,
        late,
        anchor,
        skip: vec![],
        from,
        to: 999.0,
    };
    let both = sim.run(
        &[
            player(0, 0.05, "peg", 0.4),
            player(1, 0.12, "pegr", join + 1.5),
        ],
        leave,
        &[(join + 0.1, vec![0, 1])],
    );
    let end = 44.0;
    // after: each phone alone, each its own frame from where they were
    let mut host = sim.clone();
    host.crews = vec![0];
    let host_taps = host.run(&[player(0, 0.05, "peg", 0.0)], end, &[]);
    let mut friend = sim;
    friend.crews = vec![1];
    let friend_taps = friend.run(&[player(1, 0.12, "pegr", 0.0)], end, &[]);
    println!("leaving: {}", friend.report());
    let mut mine = vec![json!({"t": 0.3, "together": "start"})];
    mine.extend(both[0].iter().cloned());
    mine.push(json!({"t": leave, "together": "leave"}));
    mine.extend(host_taps[0].iter().cloned());
    let mut theirs = vec![json!({"t": join, "together": "join"})];
    theirs.extend(both[1].iter().cloned());
    theirs.extend(friend_taps[0].iter().cloned());
    let film = json!({"from": 0.0, "to": end, "every": 1.0 / FPS, "fingers": true});
    write(
        "leaving",
        &json!({
            "_": "The keeper leaves: two phones raise a bent together, then the phone that started the room leaves; the friend's phone keeps the frame alone (the neighbours take the other side) and each sees the other's crew go back up the deck to its buggy and away. Written by examples/plans.rs.",
            "seconds": end, "fps": FPS, "audio": true, "lag": 0.15,
            "events": mine,
            "shots": [8.0, 21.0, 24.0, 27.0, 30.0, 40.0],
            "film": film,
            "friend": {"events": theirs, "shots": [8.0, 21.0, 24.0, 27.0, 30.0, 40.0], "film": film}
        }),
    );
}

fn main() {
    let _ = (CALL, OPEN_CLOCK);
    start();
    together();
    leaving();
    switches();
    write(
        "rules",
        &json!({"_": "The one mark (toy-kit info.rs): tapped, the sheet shows over the live scene; a tap anywhere closes it.", "seconds": 6.0, "fps": 20, "events": [{"t": 2.0, "tap": "rules"}, {"t": 4.6, "tap": [196, 120], "inert": true}], "shots": [{"t": 1.9, "name": "marks"}, {"t": 2.6, "name": "rules"}, {"t": 5.4, "name": "closed"}]}),
    );
    write(
        "info",
        &json!({"_": "The demo (toy-kit info.rs): its ghost finger taps on the calls, then a peg; a tap closes it.", "seconds": 7.0, "fps": 20, "audio": true, "events": [{"t": 1.2, "show": "demo"}, {"t": 6.0, "tap": [196, 120], "inert": true}], "shots": [{"t": 1.1, "name": "mark"}, {"t": 2.2, "name": "ghost"}, {"t": 4.0, "name": "lift"}, {"t": 6.6, "name": "closed"}]}),
    );
}
