//! One phone's side of the haul: its own pulls (judged here, by this phone's song clock), the friends'
//! pulls as they arrive, and the line to them (`toy_kit::together::Line`). The keeper (alone, or the lowest
//! seat here) runs the haul (game.rs) and sends it; the others take its word, their song clock running on
//! between its messages and eased back onto the keeper's when one comes.

use crate::game::{self, Game, Phase, Pull, Pulls, Rules};
use crate::net::Msg;
use toy_kit::together::{Line, News};

/// How often the keeper sends the haul (s).
const STATE_EVERY: f64 = 0.25;
/// What a follower adds to the keeper's clock for the time its message took (s, a guess at the line's lag).
const LAG: f64 = 0.08;
/// How quickly the wings, sag and fish shown follow the haul's (s).
const EASE: f32 = 0.45;

/// What happened this update, for the pictures and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// someone came into the room, or went (a seat)
    Came(u8),
    Went(u8),
    /// we are in a room now, or alone again
    Joined,
    Alone,
    /// a pull: whose, what it was worth (None: hauled when there was nothing to haul) and whether it was ours
    Pull {
        seat: u8,
        pull: Option<Pull>,
        mine: bool,
    },
    /// the haul moved on to this phase
    Phase(Phase),
}

/// The haul as it is shown: the game's wings, sag and fish eased, so a beat counted is a pull you see.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub p: [f32; 2],
    pub g: [f32; 2],
    pub f: f32,
}

pub struct Play {
    pub game: Game,
    pub look: Look,
    pub rules: Rules,
    pulls: Pulls,
    /// my seat (0 alone) and the seats hauling (mine too)
    pub me: u8,
    pub here: Vec<u8>,
    /// the beat I last pulled for (a second in one beat is slack)
    my_beat: Option<(u32, i32)>,
    state_sent: f64,
    pub evs: Vec<Ev>,
    pub t: f64,
}

impl Default for Play {
    fn default() -> Play {
        Play::new()
    }
}

impl Play {
    pub fn new() -> Play {
        let game = Game::opening();
        Play {
            look: Look {
                p: game.p,
                g: game.g,
                f: game.f,
            },
            game,
            rules: Rules::default(),
            pulls: Pulls::default(),
            me: 0,
            here: vec![0],
            my_beat: None,
            state_sent: -10.0,
            evs: Vec::with_capacity(16),
            t: 0.0,
        }
    }

    /// A finger hauls: my pull, judged by my clock, counted here (keeper) or sent to the keeper.
    pub fn pull(&mut self, line: &mut Line) -> Option<Pull> {
        let g = &self.game;
        let pull = (g.ph == Phase::Haul).then(|| {
            let (k, off) = game::nearest(g.c);
            let again = self.my_beat == Some((g.n, k));
            self.my_beat = Some((g.n, k));
            let p = if again { Pull::Slack } else { game::judge(off) };
            (k, p)
        });
        if let Some((k, p)) = pull {
            if line.keeper() {
                self.pulls.add(k, self.me, p.worth());
            }
            if line.with_friends() {
                line.send(
                    Msg::Pull {
                        n: self.game.n,
                        b: k,
                        q: p.code(),
                    }
                    .text(),
                );
            }
        }
        let pull = pull.map(|(_, p)| p);
        self.evs.push(Ev::Pull {
            seat: self.me,
            pull,
            mine: true,
        });
        pull
    }

    /// A switch turned on this phone: the room's rules, kept by the keeper.
    pub fn set_rules(&mut self, line: &mut Line, r: Rules) {
        self.rules = r;
        self.game.rt = r.in_time;
        self.game.re = r.even;
        if line.with_friends() && !line.keeper() {
            line.send(
                Msg::Rules {
                    t: r.in_time,
                    e: r.even,
                }
                .text(),
            );
        }
    }

    /// The seats hauling, from the line (alone: just mine).
    fn seats(&mut self, line: &Line) {
        self.me = line.me().unwrap_or(self.me).min(game::SEATS as u8 - 1);
        self.here.clear();
        self.here.extend(
            line.here()
                .iter()
                .copied()
                .filter(|s| usize::from(*s) < game::SEATS),
        );
        if self.here.is_empty() || !line.with_friends() {
            self.here.clear();
            self.here.push(self.me);
        }
    }

    fn news(&mut self, line: &mut Line) {
        for n in line.take_news() {
            match n {
                News::Joined(_) => self.evs.push(Ev::Joined),
                News::Came(s) => self.evs.push(Ev::Came(s)),
                News::Went(s) => self.evs.push(Ev::Went(s)),
                News::Parted => self.evs.push(Ev::Alone),
            }
        }
    }

    fn inbox(&mut self, line: &mut Line) {
        let keeper_seat = line.here().first().copied();
        for m in line.take() {
            let Some(msg) = Msg::read(&m.text) else {
                continue;
            };
            match msg {
                Msg::State { g } => {
                    if Some(m.from) == keeper_seat && m.from != self.me && !line.keeper() {
                        self.adopt(g);
                    }
                }
                Msg::Rules { t, e } => {
                    if line.keeper() {
                        self.rules = Rules {
                            in_time: t,
                            even: e,
                        };
                    }
                }
                Msg::Pull { n, b, q } => {
                    if usize::from(m.from) >= game::SEATS || m.from == self.me {
                        continue;
                    }
                    let pull = Pull::of(q);
                    if let Some(p) = pull.filter(|_| n == self.game.n) {
                        if line.keeper() && b > self.game.b && self.game.ph == Phase::Haul {
                            self.pulls.add(b, m.from, p.worth());
                        }
                    }
                    self.evs.push(Ev::Pull {
                        seat: m.from,
                        pull: pull.filter(|_| n == self.game.n),
                        mine: false,
                    });
                }
            }
        }
    }

    /// The keeper's haul taken: a new net or phase at once, the clock eased onto its.
    fn adopt(&mut self, g: Game) {
        let mine = self.game.c;
        let snap = g.n != self.game.n || g.ph != self.game.ph;
        if g.ph != self.game.ph {
            self.evs.push(Ev::Phase(g.ph));
        }
        self.rules = Rules {
            in_time: g.rt,
            even: g.re,
        };
        let mut g = g;
        g.c += LAG;
        if !snap && (g.c - mine).abs() < 0.6 {
            g.c = mine + (g.c - mine) * 0.25;
        }
        if g.n != self.game.n {
            self.look = Look {
                p: g.p,
                g: g.g,
                f: g.f,
            };
        }
        self.game = g;
    }

    pub fn update(&mut self, line: &mut Line, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.25);
        self.news(line);
        self.seats(line);
        self.inbox(line);
        if line.keeper() {
            if let Some(ph) = self.game.step(dt, &mut self.pulls, &self.here, self.rules) {
                self.evs.push(Ev::Phase(ph));
                self.state_sent = -10.0;
            }
            if line.with_friends() && t - self.state_sent >= STATE_EVERY {
                line.send(
                    Msg::State {
                        g: self.game.clone(),
                    }
                    .text(),
                );
                self.state_sent = t;
            }
        } else {
            // a follower's clock runs on between the keeper's words
            self.game.c = (self.game.c + dt).min(3600.0);
        }
        self.ease(dt as f32);
    }

    fn ease(&mut self, dt: f32) {
        let k = 1.0 - (-dt / EASE).exp();
        let g = &self.game;
        let (p, sag, f) = match g.ph {
            Phase::Set => ([0.0; 2], [0.0; 2], 1.0),
            Phase::Haul => (g.p, g.g, g.f),
            _ => ([1.0; 2], [0.0; 2], g.f),
        };
        let l = &mut self.look;
        if g.ph == Phase::Set {
            *l = Look { p, g: sag, f };
            return;
        }
        for i in 0..2 {
            l.p[i] += (p[i] - l.p[i]) * k;
            l.g[i] += (sag[i] - l.g[i]) * k;
        }
        l.f += (f - l.f) * k;
    }

    /// What happened since the last call.
    pub fn take(&mut self) -> std::vec::Drain<'_, Ev> {
        self.evs.drain(..)
    }
}
