//! The toy's hands: for each side the toy plays, a puppet's hand on its rod, as the troupes work a figure's
//! hands by rods tied at the wrist. It waits at its player's edge, its fingers drumming while the toy
//! thinks; then it reaches for the disc, grips it, lifts it off the cloth, carries it and slaps it down,
//! lets go and goes back.

use crate::game::{Move, Side};
use crate::layout::Layout;

/// How long each part of a move takes (seconds).
const REACH: f64 = 0.5;
const GRIP: f64 = 0.16;
const CARRY: f64 = 0.55;
const SLAP: f64 = 0.07;
const LET_GO: f64 = 0.18;
const BACK: f64 = 0.55;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Reach,
    Grip,
    Carry,
    Slap,
    LetGo,
    Back,
}

/// What a hand did this step, for the board and the sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Did {
    /// It took hold of the disc on the move's first point.
    Gripped(Move),
    /// It set the disc down on the move's second point: the move is made.
    Slapped(Move),
}

#[derive(Clone, Copy, Debug)]
pub struct Job {
    pub mv: Move,
    pub stage: Stage,
    /// seconds into the stage
    pub t: f64,
    /// where the stage began (points)
    pub from: [f64; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub side: Side,
    /// where its grip is (points): the middle of a disc it holds
    pub pos: [f64; 2],
    /// 0 open, 1 closed round a disc
    pub closed: f64,
    pub job: Option<Job>,
    /// drumming while the toy thinks
    pub drum: f64,
    /// its side to move: it waits raised toward the board, else drawn back to its edge
    pub ready: bool,
    /// how quickly it moves (1 as a person would watch it; less is quicker)
    pub pace: f64,
    /// its side has won: it is lifted off the cloth toward the lamp, open, over the board (0 to 1, eased)
    pub cheer: f64,
    /// whether it should be (set by the table each frame)
    pub won: bool,
}

fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn lerp(a: [f64; 2], b: [f64; 2], u: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

impl Hand {
    pub fn new(side: Side, lay: &Layout) -> Hand {
        Hand {
            side,
            pos: Hand::rest(side, lay),
            closed: 0.0,
            job: None,
            drum: 0.0,
            ready: false,
            pace: 1.0,
            cheer: 0.0,
            won: false,
        }
    }

    /// Where it waits: at its player's left, in their strip, raised near the board when it is to move and
    /// drawn back almost off the screen when it isn't.
    pub fn rest(side: Side, lay: &Layout) -> [f64; 2] {
        lay.strip(side, 0.27, lay.strip_depth() * 0.36)
    }

    fn waiting(&self, lay: &Layout) -> [f64; 2] {
        let depth = lay.strip_depth();
        let y = if self.ready {
            depth * 0.78
        } else {
            depth * 0.04
        };
        // a winner's hand rises over its own end of the board, held up to the light
        let up = self.cheer * (depth * 0.32 + 1.6 * lay.g);
        lay.strip(self.side, 0.27 - 0.08 * self.cheer, y + up)
    }

    /// Where its rod goes off the screen: beyond its player's edge, about under the hand.
    pub fn anchor(&self, lay: &Layout) -> [f64; 2] {
        let s = lay.seats.seat(self.side.index());
        let local = s.to_local(self.pos);
        let across = s.size()[0];
        s.to_screen([
            across * 0.5 + 0.55 * (local[0] - across * 0.5),
            -3.0 * lay.g,
        ])
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn start(&mut self, mv: Move) {
        self.job = Some(Job {
            mv,
            stage: Stage::Reach,
            t: 0.0,
            from: self.pos,
        });
    }

    /// The hand moves on by `dt` (a thinking toy's hand drums). What it did.
    pub fn run(&mut self, lay: &Layout, dt: f64, thinking: bool) -> Option<Did> {
        let dt = dt.clamp(0.0, 0.1);
        let goal = if self.won { 1.0 } else { 0.0 };
        self.cheer += (goal - self.cheer) * (dt * 3.2).min(1.0);
        if self.cheer < 1e-4 {
            self.cheer = 0.0;
        }
        self.drum = if thinking {
            (self.drum + dt).rem_euclid(1000.0)
        } else {
            0.0
        };
        let Some(mut j) = self.job else {
            let rest = self.waiting(lay);
            let k = if self.won { 2.6 } else { 5.0 };
            self.pos = lerp(self.pos, rest, (dt * k).min(1.0));
            self.closed = (self.closed - dt * 4.0).max(0.0);
            return None;
        };
        j.t += dt / self.pace.clamp(0.3, 2.0);
        let (a, b) = (lay.point(j.mv.from as usize), lay.point(j.mv.to as usize));
        let (len, next) = match j.stage {
            Stage::Reach => (REACH, Some(Stage::Grip)),
            Stage::Grip => (GRIP, Some(Stage::Carry)),
            Stage::Carry => (CARRY, Some(Stage::Slap)),
            Stage::Slap => (SLAP, Some(Stage::LetGo)),
            Stage::LetGo => (LET_GO, Some(Stage::Back)),
            Stage::Back => (BACK, None),
        };
        let u = j.t / len;
        match j.stage {
            Stage::Reach => self.pos = lerp(j.from, a, ease(u)),
            Stage::Grip => self.closed = ease(u),
            Stage::Carry => {
                // up off the cloth and over, a little arc toward the lamp
                self.pos = lerp(a, b, ease(u));
            }
            Stage::Slap => self.pos = b,
            Stage::LetGo => self.closed = 1.0 - ease(u),
            Stage::Back => self.pos = lerp(j.from, self.waiting(lay), ease(u)),
        }
        let mut did = None;
        if u >= 1.0 {
            match next {
                Some(s) => {
                    did = match s {
                        Stage::Carry => Some(Did::Gripped(j.mv)),
                        Stage::LetGo => Some(Did::Slapped(j.mv)),
                        _ => None,
                    };
                    j = Job {
                        stage: s,
                        t: 0.0,
                        from: self.pos,
                        ..j
                    };
                    self.job = Some(j);
                }
                None => self.job = None,
            }
        } else {
            self.job = Some(j);
        }
        did
    }

    /// How far the disc it carries is off the cloth (during the carry), else None.
    pub fn carry_lift(&self) -> Option<f64> {
        let j = self.job?;
        match j.stage {
            Stage::Carry => Some((j.t / CARRY * std::f64::consts::PI).sin() * 0.6 + 0.35),
            Stage::Slap => Some(0.35 * (1.0 - j.t / SLAP).max(0.0)),
            _ => None,
        }
    }
}
