//! The toy's own player. It looks for the stroke a carrom player looks for, then plays every one it is
//! considering out on a copy of the board before choosing: the same physics, the same laws.
//!
//! The candidates are the "cut" a player sees (after the ghost-ball method of cue sports: to send a coin to a
//! pocket, the striker must arrive where it touches the coin on the line from the pocket through the coin),
//! for each of its own carrommen (and the queen, when it may go for her) into each pocket from several places
//! on its base line, at the speed that should carry the coin there and harder. At the break, straight at the
//! pack. Each candidate is simulated to rest and the result judged by the laws (`game.rs`): its own pocketed,
//! the queen covered, the turn kept, a due or the opponent's coins pocketed against it, the board won or
//! lost. Its strength is how many it tries and how steady its hand is: the chosen shot is played with a
//! little noise in its angle and power, more at the weak end.
//!
//! It thinks in slices: `think` plays candidates until its share of a frame's work is spent, and picks up
//! where it left off next frame (no threads, so the same on the web).

use crate::board::{self, Board, COIN_R, POCKETS, STRIKER_M, STRIKER_R, STRIKER_U_MAX, STRIKER_V};
use crate::game::{Colour, Game, Queen, Verdict};
use crate::shot::{turn, unturn, Shot, VMAX};

/// A frame's share of the computer's work, in disc-substeps (`Board::work`): about 2.3 ms on the build machine
/// (`examples/selfplay.rs` times it), less on a recent phone.
pub const WORK_PER_FRAME: u64 = 45_000;

/// The most candidates kept, by strength.
const TRIES: [usize; 3] = [12, 36, 90];
/// The hand's unsteadiness by strength: angle (degrees) and power (fraction), one standard deviation.
const SHAKE: [(f64, f64); 3] = [(1.6, 0.10), (0.6, 0.05), (0.2, 0.02)];

/// A small seeded random source (xorshift), so the toy's own games play the same every time.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    /// About normal, mean 0, deviation 1 (the sum of four).
    pub fn gauss(&mut self) -> f64 {
        (self.unit() + self.unit() + self.unit() + self.unit() - 2.0) * 1.732
    }
}

/// A candidate being played out on a copy of the board, a slice at a time.
#[derive(Debug)]
struct Trial {
    board: Board,
    game: Game,
    shot: Shot,
    before: Before,
}

/// What stood before a trial's stroke, to judge it by.
#[derive(Clone, Copy, Debug)]
struct Before {
    team: usize,
    mine: Colour,
    own: u8,
    opp: u8,
    queen: Queen,
}

impl Before {
    fn of(g: &Game) -> Before {
        let team = g.team(g.turn);
        let mine = g.colour(team);
        Before {
            team,
            mine,
            own: g.on(mine),
            opp: g.on(mine.other()),
            queen: g.queen,
        }
    }
}

/// The longest a stroke is foreseen (s of the board's time).
const FORESEE: f64 = 25.0;

#[derive(Debug, Default)]
pub struct Ai {
    cands: Vec<(f64, Shot)>,
    next: usize,
    trial: Option<Box<Trial>>,
    best: Option<(f64, Shot)>,
    base: Option<(Board, Game)>,
    seat: usize,
    turns: usize,
    strength: usize,
    seed: u64,
}

impl Ai {
    /// Whether it is thinking about a position.
    pub fn busy(&self) -> bool {
        self.base.is_some()
    }

    pub fn stop(&mut self) {
        self.base = None;
        self.trial = None;
        self.cands.clear();
        self.best = None;
    }

    /// Starts thinking for the seat at turn (`turns` quarter turns from seat 0), at strength 0..=2.
    pub fn begin(&mut self, board: &Board, game: &Game, turns: usize, strength: usize, seed: u64) {
        self.stop();
        let mut b = board.clone();
        b.hearing = false;
        b.stop();
        self.seat = game.turn;
        self.turns = turns;
        self.strength = strength.min(2);
        self.seed = seed;
        self.candidates(&b, game);
        self.next = 0;
        self.base = Some((b, game.clone()));
    }

    /// Plays candidates out until `work` (disc-substeps) is spent, stopping mid-stroke if need be and
    /// going on from there next time; the shot once it has chosen.
    pub fn think(&mut self, work: u64) -> Option<Shot> {
        let (base, game) = self.base.as_ref()?;
        let mut spent = 0u64;
        while spent < work {
            if self.trial.is_none() {
                let Some(&(_, shot)) = self.cands.get(self.next) else {
                    break;
                };
                self.next += 1;
                let mut board = base.clone();
                let (p, v) = shot.launch(self.turns);
                board.strike(p, v);
                self.trial = Some(Box::new(Trial {
                    board,
                    game: game.clone(),
                    shot,
                    before: Before::of(game),
                }));
            }
            let Some(t) = self.trial.as_mut() else {
                break;
            };
            let w0 = t.board.work;
            let done = t
                .board
                .settle_within(FORESEE, w0.saturating_add(work - spent));
            spent += (t.board.work - w0).max(1);
            if !done {
                break;
            }
            let Some(t) = self.trial.take() else {
                break;
            };
            let Trial {
                board,
                mut game,
                shot,
                before,
            } = *t;
            let score = judged(&board, &mut game, before);
            if self.best.is_none_or(|(s, _)| score > s) {
                self.best = Some((score, shot));
            }
        }
        if self.trial.is_some() || self.next < self.cands.len() {
            return None;
        }
        let shot = self
            .best
            .map(|(_, s)| s)
            .unwrap_or(Shot::new(0.0, 0.0, 0.6));
        let played = self.shaken(shot);
        self.stop();
        Some(played)
    }

    /// The chosen shot as an unsteady hand plays it.
    fn shaken(&self, s: Shot) -> Shot {
        let mut r = Rng::new(self.seed ^ 0xC0FFEE);
        let (da, dp) = SHAKE[self.strength];
        let a = s.angle_rad() + (r.gauss() * da).to_radians();
        let p = s.power_f() * (1.0 + r.gauss() * dp);
        Shot::new(s.u_m(), a, p.clamp(0.05, 1.0))
    }

    fn candidates(&mut self, b: &Board, g: &Game) {
        self.cands.clear();
        let team = g.team(g.turn);
        let mine = g.colour(team);
        let places: Vec<f64> = (-4..=4)
            .map(|k| k as f64 * STRIKER_U_MAX / 4.0)
            .filter(|&u| b.clear_at(turn(self.turns, [u, STRIKER_V]), STRIKER_R, board::STRIKER))
            .collect();
        if g.breaking {
            for &u in places.iter().filter(|u| u.abs() < 0.12) {
                for aim in [-0.012, 0.0, 0.012] {
                    for p in [0.85, 1.0] {
                        let s = aim_at(self.turns, u, [aim, 0.0]);
                        self.cands.push((1.0, Shot::new(u, s, p)));
                    }
                }
            }
            // as many as its strength tries, spread over the places
            let most = TRIES[self.strength];
            if self.cands.len() > most {
                let n = self.cands.len();
                let all = std::mem::take(&mut self.cands);
                self.cands = (0..most).map(|k| all[k * n / most]).collect();
            }
            return;
        }
        let mut targets: Vec<usize> = (1..board::N)
            .filter(|&i| b.d[i].on && board::kind(i) == kind_of(mine))
            .collect();
        if (g.may_take_queen() || !g.laws.cover) && b.d[board::QUEEN].on {
            targets.push(board::QUEEN);
        }
        let mu_g = if b.powder { 1.03 } else { 2.9 };
        let hard: &[f64] = match self.strength {
            0 => &[1.15],
            1 => &[1.0, 1.4],
            _ => &[1.0, 1.35, 1.8],
        };
        for &i in &targets {
            let c = b.d[i].p;
            for pk in POCKETS {
                let to = sub(pk, c);
                let dcp = len(to);
                let n = scale(to, 1.0 / dcp);
                let ghost = sub(c, scale(n, COIN_R + STRIKER_R));
                for &u in &places {
                    let sp = turn(self.turns, [u, STRIKER_V]);
                    let path = sub(ghost, sp);
                    let dsg = len(path);
                    let dir = scale(path, 1.0 / dsg);
                    let cut = dir[0] * n[0] + dir[1] * n[1];
                    if cut < 0.35 {
                        continue;
                    }
                    // the speed that carries the coin to the pocket, given the striker's share of it
                    let v_coin = (2.0 * mu_g * dcp).sqrt() + 0.3;
                    let share = 1.8 * STRIKER_M / (STRIKER_M + board::COIN_M) * cut;
                    let v_hit = v_coin / share;
                    let v = (v_hit * v_hit + 2.0 * mu_g * dsg).sqrt();
                    let local = unturn(self.turns, dir);
                    let angle = local[0].atan2(local[1]);
                    let prior = cut * 2.0 - (dsg + dcp) + if i == board::QUEEN { 0.6 } else { 0.0 };
                    for &h in hard {
                        let p = (v * h / VMAX).clamp(0.06, 1.0);
                        self.cands.push((prior, Shot::new(u, angle, p)));
                    }
                }
            }
        }
        // the most promising first, as many as its strength tries
        self.cands.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.cands.truncate(TRIES[self.strength]);
        if self.cands.is_empty() {
            // nothing to cut: straight at the nearest of its own, firmly
            let u = places.first().copied().unwrap_or(0.0);
            let near = targets.first().map(|&i| b.d[i].p).unwrap_or([0.0, 0.0]);
            let s = aim_at(self.turns, u, near);
            self.cands.push((0.0, Shot::new(u, s, 0.55)));
        }
    }
}

fn kind_of(c: Colour) -> board::Kind {
    match c {
        Colour::White => board::Kind::White,
        Colour::Black => board::Kind::Black,
    }
}

/// The angle (as a shot's) from the striker at `u` on the seat's line toward board point `at`.
fn aim_at(turns: usize, u: f64, at: [f64; 2]) -> f64 {
    let sp = turn(turns, [u, STRIKER_V]);
    let d = unturn(turns, sub(at, sp));
    d[0].atan2(d[1])
}

/// Plays a shot out on a copy and judges what came of it for the side that played it.
pub fn play_out(b: &mut Board, g: &mut Game, shot: Shot, turns: usize) -> f64 {
    let before = Before::of(g);
    let (p, v) = shot.launch(turns);
    b.strike(p, v);
    b.settle(FORESEE);
    judged(b, g, before)
}

/// The laws applied to a stroke come to rest, and what came of it for the side that played it.
fn judged(b: &Board, g: &mut Game, w: Before) -> f64 {
    let v = g.stroke(stroke_of(b));
    judge(g, w.team, w.mine, w.own, w.opp, w.queen, &v)
}

/// What fell, as the laws count it.
pub fn stroke_of(b: &Board) -> crate::game::Stroke {
    let mut s = crate::game::Stroke {
        touched: b.touched,
        ..Default::default()
    };
    for &i in &b.fell[..b.fell_n] {
        match board::kind(i as usize) {
            board::Kind::Striker => s.striker = true,
            board::Kind::Queen => s.queen = true,
            board::Kind::White => s.whites += 1,
            board::Kind::Black => s.blacks += 1,
        }
    }
    s
}

fn judge(g: &Game, team: usize, mine: Colour, own0: u8, opp0: u8, q0: Queen, v: &Verdict) -> f64 {
    if let Some((t, pts)) = v.won {
        let k = 200.0 + 5.0 * pts as f64;
        return if t == team { k } else { -k };
    }
    let own = own0 as f64 - g.on(mine) as f64;
    let opp = opp0 as f64 - g.on(mine.other()) as f64;
    let mut s = 10.0 * own - 7.0 * opp;
    if g.queen == Queen::Covered(team) && q0 != Queen::Covered(team) {
        s += 30.0;
    } else if g.queen == Queen::Pending(team) {
        s += 9.0;
    }
    if v.due {
        s -= 14.0;
    }
    if v.again {
        s += 6.0;
    }
    s
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}
fn len(a: [f64; 2]) -> f64 {
    (a[0] * a[0] + a[1] * a[1]).sqrt().max(1e-9)
}

#[cfg(test)]
#[path = "ai_tests.rs"]
mod tests;
