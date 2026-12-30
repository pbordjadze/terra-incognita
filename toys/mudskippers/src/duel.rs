//! The duel itself, with no GPU and no sound device: the flat, the two sides, the match, the seats and who
//! is playing which. The toy (`lib.rs`) draws it and plays its sound; the bots' test (`tests/bots.rs`)
//! plays whole matches on it.
//!
//! Who plays a seat: before a match both sides play themselves ([`Level::Show`]). Once a finger has played a
//! seat in a match, that seat is the finger's until the match ends (its fish sits still while the finger
//! is off): a thumb lifted doesn't hand its seat to the toy. A seat no finger has played in the match is the
//! toy's own, a weaker neighbour ([`Level::Weak`]), so one person alone can beat it.

use crate::ai::{Ai, Level};
use crate::flat::{self, Act, End, Event as FlatEvent, Flat};
use crate::sound::Hit;
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// The tree of life's place and how far it is drawn toward the lamp (0 at the cloth), how much of it shows,
/// and how it rocks.
#[derive(Clone, Copy, Default)]
pub struct Beringin {
    pub lift: f64,
    pub shown: f64,
    lift_to: f64,
    shown_to: f64,
}

/// Where fish `i`'s figure is drawn: along (s) and across (x), its lift toward the lamp, and how hard the
/// dalang presses it to the cloth (0 soft as its lift says, 1 sharp).
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub s: f64,
    pub x: f64,
    pub z: f64,
    pub press: f64,
}

pub struct Duel {
    pub flat: Flat,
    ai: [Ai; 2],
    pub m: Match,
    pub seats: Seats,
    pub t: f64,
    /// the finger coiling each seat's fish
    finger: [Option<u64>; 2],
    /// whether a finger has played each seat in this match
    played: [bool; 2],
    pub tree: Beringin,
    /// Ready: when the practice round between the two sides ended
    rested: Option<f64>,
    /// the round's winner while it stands (Point, Won), who keeps displaying
    pub winner: Option<usize>,
    /// when each seat last won a round (its newest mark is pressed onto the cloth from the lamp)
    pub scored_at: [f64; 2],
    /// the coil cue under each untouched fish before a round (0..1), and the match winner's parade
    pub cue: [f64; 2],
    pub parade: f64,
    parade_done: bool,
    /// The stand-off just decided (1 the instant, easing off) and who won it: the higher is pressed sharp
    /// and stands clear of the lower, knocked back off the wall.
    pub standoff: f64,
    pub standoff_w: usize,
    /// when a finger last came down anywhere: after a long pause the cue rings come back
    last_touch: f64,
    /// what the sound should play and how many taps the hand should feel, since they were last taken
    pub hits: Vec<Hit>,
    pub haptics: u32,
}

impl Duel {
    pub fn new(size: [f64; 2]) -> Duel {
        let mut flat = Flat::new();
        let mut ai = [Ai::new(3), Ai::new(11)];
        // it opens a few seconds into the two sides' stand-off: already at it
        // (and caught with one of them already coiled to spring)
        for k in 0..900 {
            for (i, a) in ai.iter_mut().enumerate() {
                a.step(&mut flat, i, 1.0 / 60.0, Level::Show);
            }
            flat.step(1.0 / 60.0);
            let coiled = flat
                .fish
                .iter()
                .any(|f| f.coil() > 0.3 && matches!(f.act, Act::Coil { .. }));
            if k > 180 && coiled {
                break;
            }
        }
        flat.events.clear();
        Duel {
            flat,
            ai,
            m: Match::new(Rules::duel()),
            seats: Seats::facing(2, size),
            t: 0.0,
            finger: [None; 2],
            played: [false; 2],
            tree: Beringin::default(),
            rested: None,
            winner: None,
            scored_at: [f64::NEG_INFINITY; 2],
            cue: [1.0; 2],
            parade: 0.0,
            parade_done: false,
            standoff: 0.0,
            standoff_w: 0,
            last_touch: 0.0,
            hits: Vec::with_capacity(32),
            haptics: 0,
        }
    }

    pub fn resize(&mut self, size: [f64; 2]) {
        self.seats.resize(size);
    }

    /// Whether a finger plays seat `i` now (down, or played in this match).
    pub fn human(&self, i: usize) -> bool {
        self.finger[i].is_some() || self.played[i]
    }

    fn hit(&mut self, h: Hit) {
        if self.hits.len() < 64 {
            self.hits.push(h);
        }
    }

    pub fn pointer(&mut self, e: PointerEvent) {
        let seat = self.seats.finger(&e).filter(|&i| i < 2);
        match e.phase {
            Phase::Down => {
                self.last_touch = self.t;
                let before = self.m.stage();
                let took = self.m.touch(e.t);
                // a finger that starts a match sits at its seat for it; one in a match plays it
                let started = !matches!(self.m.stage(), Stage::Ready | Stage::Won { .. })
                    && matches!(before, Stage::Ready | Stage::Won { .. });
                if started {
                    self.played = [false; 2];
                }
                if let Some(i) = seat {
                    if !matches!(self.m.stage(), Stage::Ready | Stage::Won { .. }) {
                        self.played[i] = true;
                    }
                }
                if took {
                    return;
                }
                if let Some(i) = seat {
                    if self.finger[i].is_none() {
                        self.finger[i] = Some(e.id);
                        self.flat.coil(i);
                    }
                }
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => {
                for i in 0..2 {
                    if self.finger[i] == Some(e.id) {
                        self.finger[i] = None;
                        if self.m.playing() && e.phase == Phase::Up {
                            self.flat.spring(i);
                        } else if let Act::Coil { .. } = self.flat.fish[i].act {
                            self.flat.fish[i].act = Act::Sit;
                        }
                    }
                }
            }
        }
    }

    pub fn paused(&mut self) {
        self.seats.lift_all();
        self.finger = [None; 2];
    }

    /// The match's events: the count-in, the start, a round's end.
    fn match_events(&mut self) {
        for ev in self.m.take_events() {
            match ev {
                Event::Started(_) => {
                    self.flat.reset();
                    self.flat.running = false;
                    self.winner = None;
                    self.rested = None;
                    self.parade_done = false;
                    self.tree.shown_to = 1.0;
                    self.tree.lift_to = 0.0;
                }
                Event::Beat(n) => {
                    self.hit(Hit::Beat);
                    // drawn back toward the lamp a beat at a time
                    self.tree.lift_to = 0.12 * (4.0 - n as f64);
                }
                Event::Go => {
                    self.flat.running = true;
                    self.hit(Hit::Clap(1.0));
                    self.hit(Hit::Gong {
                        ibu: false,
                        vel: 1.0,
                    });
                    self.tree.lift_to = 0.9;
                    self.tree.shown_to = 0.0;
                }
                Event::Point(o) => {
                    self.hit(Hit::Clap(1.2));
                    self.hit(Hit::Gong {
                        ibu: true,
                        vel: 0.9,
                    });
                    self.winner = seat_of(o);
                    if let Some(w) = self.winner {
                        self.scored_at[w] = self.t;
                        self.flat.fish[w].proud = true;
                    }
                    self.haptics += 1;
                }
                Event::Won(o) => {
                    self.winner = seat_of(o);
                    self.hit(Hit::Cadence);
                }
                _ => {}
            }
        }
    }

    /// A round on the flat came out so.
    fn ended(&mut self, end: End) {
        self.flat.running = false;
        let outcome = match end {
            End::Driven(i) => {
                self.flat.go_home(i);
                Outcome::Seat(1 - i)
            }
            End::Tide(lead) => {
                // the one who held more stays out on the flat, fins up; the other goes down
                for i in 0..2 {
                    if lead != Some(i) {
                        self.flat.go_home(i);
                    }
                }
                lead.map_or(Outcome::Draw, Outcome::Seat)
            }
        };
        if matches!(self.m.stage(), Stage::Ready) {
            self.rested = Some(self.t);
        } else {
            self.m.point(outcome);
        }
    }

    /// The flat's events, for the sound.
    fn flat_events(&mut self) {
        for k in 0..self.flat.events.len() {
            let e = self.flat.events[k];
            match e {
                FlatEvent::Leap(i, h) => self.hit(Hit::Leap(i, h as f32)),
                FlatEvent::Land(_, h) => self.hit(Hit::Land(h as f32)),
                FlatEvent::Clash(w, d) => {
                    self.hit(Hit::Clap(0.6 + d.min(1.0) as f32));
                    if let Some(w) = w {
                        self.hit(Hit::Pop(w));
                        // a gong for the higher: the stand-off is his
                        self.hit(Hit::Gong {
                            ibu: false,
                            vel: 0.45 + 0.3 * d.min(1.0) as f32,
                        });
                        self.standoff = 1.0;
                        self.standoff_w = w;
                    }
                    if self.m.playing() {
                        self.haptics += 1;
                    }
                }
                FlatEvent::GaveOut(_) => self.hit(Hit::Land(0.15)),
                FlatEvent::Coil(_) | FlatEvent::Home(_) => {}
            }
        }
        self.flat.events.clear();
    }

    /// Who plays which side this step.
    fn play_sides(&mut self, dt: f64) {
        let stage = self.m.stage();
        for i in 0..2 {
            let level = match stage {
                Stage::Ready if self.rested.is_none() => Some(Level::Show),
                Stage::Playing { .. } if !self.human(i) => Some(Level::Weak),
                Stage::Point { .. } if self.winner == Some(i) => Some(Level::Show),
                // (the match's winner is held up to the lamp instead)
                _ => None,
            };
            if let Some(level) = level {
                if self.flat.fish[i].act != Act::Home {
                    let mut a = self.ai[i];
                    a.step(&mut self.flat, i, dt, level);
                    self.ai[i] = a;
                }
            }
        }
    }

    /// Before a round, a coil pulses under each fish no finger is on (your side: hold here), and again under
    /// each one no finger is on after a long pause; the match's winner is lifted to the lamp.
    fn ease_cues(&mut self, dt: f64) {
        let before = matches!(self.m.stage(), Stage::Ready | Stage::Countdown { .. });
        if self.t < self.last_touch {
            self.last_touch = self.t;
        }
        let won = matches!(self.m.stage(), Stage::Won { .. });
        let idle = !won && self.t - self.last_touch > PAUSE_S;
        for i in 0..2 {
            let out = self.flat.fish[i].down < 0.3;
            let free = self.finger[i].is_none();
            let to = if out && ((before && !self.human(i)) || (idle && free)) {
                1.0
            } else {
                0.0
            };
            ease(&mut self.cue[i], to, dt, 0.3);
        }
        let to = if won && self.winner.is_some() && !self.parade_done {
            1.0
        } else {
            0.0
        };
        ease(&mut self.parade, to, dt, 0.6);
    }

    pub fn update(&mut self, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.m.update(t);
        self.match_events();
        // Ready: the two sides' practice rounds go on by themselves
        if let (Stage::Ready, Some(at)) = (self.m.stage(), self.rested) {
            if t - at > 3.5 || t < at {
                self.flat.reset();
                self.flat.running = true;
                self.rested = None;
            }
        }
        if matches!(self.m.stage(), Stage::Ready) && self.rested.is_none() {
            self.flat.running = true;
        }
        self.play_sides(dt);
        if let Some(end) = self.flat.step(dt) {
            self.ended(end);
        }
        self.flat_events();
        self.standoff = (self.standoff - dt / 0.9).max(0.0);
        self.ease_cues(dt);
        // the match won: its winner is held up to the lamp, then the tree of life closes the play
        if let Stage::Won { for_s, .. } = self.m.stage() {
            if for_s > PARADE_S {
                self.tree.shown_to = 1.0;
                self.tree.lift_to = 0.08;
                self.parade_done = true;
            }
        }
        let b = &mut self.tree;
        ease(&mut b.lift, b.lift_to, dt, 0.18);
        let tau = if b.shown_to > b.shown { 0.35 } else { 0.25 };
        ease(&mut b.shown, b.shown_to, dt, tau);
    }

    /// Where fish `i`'s figure is drawn. A leap carries the figure up off the cloth toward the lamp and
    /// forward toward the wall, as high as he is, and off to his own right, so two up at once stand apart
    /// (one to each side of the middle), while his sharp piece stays on the mud beneath, tied to the figure
    /// by his rod. The stand-off's winner is pressed sharp to the cloth; the match's winner is held up to the
    /// lamp at the middle of the cloth, pressed sharp, where the dalang makes him dance (`kelir.wgsl`).
    pub fn figure(&self, i: usize) -> Figure {
        let f = &self.flat.fish[i];
        let side = flat::side(i);
        let z = f.z();
        let s = self.flat.place(i) - side * 0.18 * z;
        // his shadow, swollen about the lamp's foot, reaches to the wall but never past it into the other's
        // half however far the wall has gone
        let k = 1.0 - 0.3 * z.clamp(0.0, 1.0);
        let reach = self.flat.wall + side * 0.06;
        let shadow = if side < 0.0 {
            (s / k).min(reach)
        } else {
            (s / k).max(reach)
        };
        let s = shadow * k;
        // to his own right as he rises (seat 0's right is +x, seat 1's is -x)
        // (to a set place either side of the middle, whatever his wander on the mud: apart, never off the cloth)
        let x = f.x + (-side * 0.17 - f.x) * (z / 0.6).min(1.0);
        let p = if self.winner == Some(i) {
            self.parade
        } else {
            0.0
        };
        let hold = 0.5 + 0.05 * (self.t * 1.3).sin();
        Figure {
            s: s + (side * 0.04 - s) * p,
            x: x * (1.0 - p),
            z: z + (hold - z) * p,
            press: f.press.max(p),
        }
    }

    /// The save: the wall and the match.
    pub fn save(&self) -> String {
        format!("{}\n{}", self.flat.wall_to(), self.m.save())
    }

    pub fn restore(&mut self, saved: &str) {
        let (wall, m) = saved.split_once('\n').unwrap_or((saved, ""));
        if let Ok(w) = wall.trim().parse::<f64>() {
            self.flat.set_wall(w);
        }
        if let Some(m) = Match::restored(m).filter(|m| m.players() == 2) {
            self.m = m;
            // (a round restored mid-play plays on; one between rounds counts in again)
            self.flat.running = self.m.playing();
        }
    }
}

/// How long no finger has come down before the cue rings come back (s).
const PAUSE_S: f64 = 7.0;

/// How long the match's winner holds the middle of the cloth before the tree of life closes the play (s).
pub const PARADE_S: f64 = 4.2;

fn seat_of(o: Outcome) -> Option<usize> {
    match o {
        Outcome::Seat(i) => Some(i),
        _ => None,
    }
}

pub fn ease(x: &mut f64, to: f64, dt: f64, tau: f64) {
    *x += (to - *x) * (1.0 - (-dt / tau).exp());
}
