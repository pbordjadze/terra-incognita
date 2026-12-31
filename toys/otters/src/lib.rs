//! Otters (a working title): a duel for two people on one phone. Two sea otters float on their backs in
//! Elkhorn Slough, at Moss Landing, California, each with a stone on its chest and a shell in its paws:
//! each player taps to knock their otter's shell on its stone (in time: a blow is as hard as the paws are
//! high, and they take half a second to come up) and, once it opens, to eat it; a swipe toward the middle
//! reaches across for the other's opened shell. A round is one tide: when the current slackens and turns,
//! the otter that has eaten more has it; first to three rounds (`game.rs`, `toy_kit::rounds`). Alone, the
//! other otter plays itself until a finger lands in its half.
//!
//! Drawn as Ub Iwerks' ComiColor cartoons were (Beverly Hills, 1933–36): inked and painted cels over a
//! painted background, shot through Cinecolor's bipack and printed in its two dyes (`otter.rs`,
//! `scene.rs`, `camera.rs`); scored as Carl Stalling scored them (`sound.rs`).

#[cfg(test)]
mod bots;
pub mod camera;
pub mod cel;
pub mod cue;
pub mod duel;
pub mod game;
pub mod otter;
pub mod scene;
pub mod sound;
mod toy;
pub use toy::museum;

use camera::Camera;
use cel::Cels;
use duel::Duel;
use game::{Ev, Mode};
use scene::{Layout, Shot};
use sound::Cue;
use toy_kit::chrome::Haptic;
use toy_kit::rounds::{Event, Outcome, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Ctx, Phase, PointerEvent};

/// Elkhorn Slough at Moss Landing (lon, lat).
pub const PLACE: (f64, f64) = (-121.7808, 36.8128);
pub const SEED: u32 = 0x0e1c_4012;

/// A swipe: this far toward the middle (points) within this long of coming down.
const SWIPE_PT: f64 = 26.0;
const SWIPE_S: f64 = 0.6;
const FINGERS: usize = 12;
/// The demo's ghost fingers come with ids from here (toy-kit info.rs's own, which it keeps private): they
/// play the otters without starting a match or taking a half from the otter playing itself.
const GHOST_ID: u64 = 1 << 48;

struct Finger {
    id: u64,
    seat: usize,
    down: [f64; 2],
    t: f64,
    swiped: bool,
}

pub struct Otters {
    d: Duel,
    /// The match's events this frame.
    happened: Vec<Event>,
    seats: Seats,
    at: Layout,
    camera: Camera,
    cels: Cels,
    sound: sound::Sound,
    cues: Vec<Cue>,
    fingers: Vec<Finger>,
    ppp: f64,
    t: f64,
    steady: bool,
    /// The exposure the last drawing was laid for, and a drawing wanted at once (a blow answered).
    laid: Option<i64>,
    now: bool,
    /// Seconds since the count-in's last beat.
    bell: f32,
}

impl Otters {
    fn lay_out(&mut self, ctx: &Ctx) {
        let (w, h) = (ctx.width as f64 / ctx.ppp, ctx.height as f64 / ctx.ppp);
        self.seats.resize([w, h]);
        self.at = Layout::of(&self.seats, w, h, ctx.ppp);
        self.ppp = ctx.ppp;
        self.camera.set_bank((self.at.bank * ctx.ppp) as f32);
    }

    fn mode(&self) -> Mode {
        self.d.mode()
    }

    fn match_events(&mut self) {
        for e in std::mem::take(&mut self.happened) {
            match e {
                Event::Beat(n) => {
                    self.bell = 0.0;
                    self.now = true;
                    self.cues.push(Cue::Beat(n));
                }
                Event::Go => {
                    // the go is drawn at once, before anyone has moved
                    self.bell = 0.0;
                    self.now = true;
                    self.cues.push(Cue::Go);
                }
                Event::Point(o) => {
                    self.now = true;
                    self.cues.push(Cue::Point(seat_of(o)));
                }
                Event::Won(o) => self.cues.push(Cue::Won(seat_of(o))),
                _ => {}
            }
        }
    }

    fn game_events(&mut self, ctx: &mut Ctx) {
        let mut strongest: Option<Haptic> = None;
        for e in self.d.game.events.drain(..) {
            let (cue, h) = match e {
                Ev::Blow { who, hard } => (
                    Cue::Blow { who, hard },
                    (hard > 0.8).then_some(Haptic::Tick),
                ),
                Ev::Crack { who, .. } => (Cue::Crack { who }, Some(Haptic::Firm)),
                Ev::Bite { who } => (Cue::Bite { who }, None),
                Ev::Ate { who } => (Cue::Bite { who }, Some(Haptic::Soft)),
                Ev::Reach { who } => (Cue::Reach { who }, None),
                Ev::Stole { who } => (Cue::Stole { who }, Some(Haptic::Thud)),
                Ev::Empty { who } => (Cue::Empty { who }, None),
                Ev::Dive { who } => (Cue::Dive { who }, None),
                Ev::Surface { .. } => continue,
            };
            self.now = true;
            if self.cues.len() < 32 {
                self.cues.push(cue);
            }
            if let Some(h) = h {
                if strongest.is_none_or(|s| h as u8 > s as u8) {
                    strongest = Some(h);
                }
            }
        }
        // only a player's own otter is felt: the phone is shared, so feel the hard things alone
        if let Some(h) = strongest {
            if self.mode() == Mode::Play {
                ctx.feel(h);
            }
        }
    }

    fn step(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let mut happened = std::mem::take(&mut self.happened);
        self.d.step(t, dt, &mut happened);
        self.happened = happened;
        self.match_events();
        self.game_events(ctx);
        let flow = self.d.game.flow();
        let band = !matches!(self.d.m.stage(), Stage::Countdown { .. });
        self.sound.tell(&mut self.cues, flow, band);
    }

    fn pointer_at(&mut self, e: PointerEvent) {
        let seat = self.seats.finger(&e);
        match e.phase {
            Phase::Down => {
                let Some(s) = seat.filter(|&s| s < 2) else {
                    return;
                };
                let ghost = e.id >= GHOST_ID;
                let took = self.d.down(s, e.t, ghost);
                if self.fingers.len() < FINGERS && !self.fingers.iter().any(|f| f.id == e.id) {
                    let local = self.seats.seat(s).to_local([e.x, e.y]);
                    self.fingers.push(Finger {
                        id: e.id,
                        seat: s,
                        down: local,
                        t: e.t,
                        swiped: took,
                    });
                }
            }
            Phase::Move => {
                let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
                    return;
                };
                let local = self.seats.seat(f.seat).to_local([e.x, e.y]);
                let toward = local[1] - f.down[1];
                if !f.swiped && toward > SWIPE_PT && e.t - f.t < SWIPE_S {
                    f.swiped = true;
                    let s = f.seat;
                    self.d.swipe(s, e.t);
                }
            }
            Phase::Up | Phase::Cancel => self.fingers.retain(|f| f.id != e.id),
        }
    }
}

fn seat_of(o: Outcome) -> Option<usize> {
    match o {
        Outcome::Seat(i) => Some(i),
        _ => None,
    }
}

impl Otters {
    pub fn create(ctx: &mut Ctx) -> Otters {
        let (w, h) = (ctx.width as f64 / ctx.ppp, ctx.height as f64 / ctx.ppp);
        let seats = Seats::facing(2, [w, h]);
        let at = Layout::of(&seats, w, h, ctx.ppp);
        let mut d = Duel::new(SEED);
        // a few seconds of the two already at it before the first frame
        for _ in 0..150 {
            d.game.step(1.0 / 60.0);
        }
        d.game.events.clear();
        let mut camera = Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        camera.set_bank((at.bank * ctx.ppp) as f32);
        Otters {
            d,
            happened: Vec::with_capacity(32),
            seats,
            at,
            camera,
            cels: Cels::new(ctx.ppp as f32),
            sound: sound::Sound::default(),
            cues: Vec::with_capacity(32),
            fingers: Vec::with_capacity(FINGERS),
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
            now: true,
            bell: 9.0,
        }
    }

    fn frame(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * camera::HZ).floor() as i64;
        // the drawings change on twos (twelve a second), and at once for a blow, a bite or a theft
        let due = self.laid.is_none_or(|l| d / 2 != l / 2) || self.now;
        if due {
            let drawing_t = (d / 2) as f32 / 12.0;
            let shot = Shot {
                game: &self.d.game,
                seats: &self.seats,
                at: self.at,
                m: &self.d.m,
                played: self.d.played,
                reached: self.d.reached,
                quiet: self.d.quiet,
                t: drawing_t,
                bell: self.bell,
            };
            self.cels.ppp = self.ppp as f32;
            shot.lay(&mut self.cels);
            self.camera.load(&ctx.gpu, &self.cels);
            self.laid = Some(d);
            self.now = false;
        }
        self.camera.expose(&ctx.gpu, target, d, self.steady);
    }

    /// Points of interest for the check's plans: each half's otter, its shell, the buoys.
    pub fn places(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp as f32;
        if k <= 0.0 {
            return Vec::new();
        }
        let pt = |q: [f32; 2]| [(q[0] / k) as f64, (q[1] / k) as f64];
        let mut v = Vec::new();
        for (i, name) in ["near", "far"].iter().enumerate() {
            let pen = self.at.pen(&self.seats, i);
            v.push((format!("{name} otter"), pt(pen.p(0.0, 1.2))));
            v.push((format!("{name} shell"), pt(pen.p(0.0, 2.0))));
            v.push((format!("{name} water"), pt(pen.p(0.9, 0.5))));
        }
        v.push(("buoy".into(), pt(self.at.buoys()[0])));
        v
    }
}

toy_kit::ios_shell!(Otters);
