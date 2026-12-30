//! The toy: fingers to seats and orders, the rounds, the drawings and the camera.

use crate::colony::{dist, Colony, Event, MELT, ROUND};
use crate::game::{self, Match, MatchEvent, Seats, Stage, SEATS};
use crate::scene::{self, Cast, Flag, Rows, Show, FLAG_LAY};
use crate::set::{Set, Solid};
use crate::sound::{Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Drawings a second, each photographed for two frames of 24 (on twos).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The lamp over the table (toward it, from the table).
const LAMP: [f32; 3] = [-0.5, -0.62, 0.45];
/// The camera's lean off the vertical: how far up the picture a height shows (of the height).
const TILT: f32 = 0.55;
/// Seconds without a touch before a seat goes back to the colony.
const IDLE: f64 = 35.0;
/// How long the colony's own round's result stands, with nobody playing (s).
const REST: f64 = 4.5;
/// How long a match's winner stands before the next match begins by itself (s).
const WON_HOLD: f64 = 7.0;

const CAMERA: &str = include_str!("camera.wgsl");
const PRINT: &str = include_str!("print.wgsl");

/// A finger down: its id, its seat, whether it is holding the seat's nest, and where it last sent the bird.
struct Finger {
    id: u64,
    seat: usize,
    on_nest: bool,
    sent: [f64; 2],
}

pub struct Pebbles {
    seats: Seats,
    colony: Colony,
    game: Match,
    cast: Cast,
    set: Set,
    /// the print of the drawing (the lamp's shadows, the water), made once a drawing, and the camera
    plate: Layer,
    print: Backdrop,
    camera: Backdrop,
    solids: Vec<Solid>,
    fingers: Vec<Finger>,
    flags: Vec<Flag>,
    sound: Sound,
    drawn: Option<i64>,
    drawing: i64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the colony's own round ended (nobody playing): when it ended
    rested: Option<(Option<usize>, f64)>,
    /// the colony's own rounds won, nobody playing: its own match, to the same three, shown in the rows
    own: [u32; SEATS],
    /// the iris over the dry nest: where (pt) and how far closed (0 open .. 1)
    iris: ([f64; 2], f64),
    /// the wash creeping in from the edges before the melt (pt)
    wash: f64,
    /// the music box: where the cylinder is (notes) and how wound its spring is (0..1)
    cylinder: f64,
    spring: f64,
}

impl Pebbles {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    /// Whether the birds take orders: in a round, and while its stones are dealt.
    fn orders(&self) -> bool {
        matches!(
            self.game.stage(),
            Stage::Playing { .. } | Stage::Countdown { .. }
        )
    }

    fn any_human(&self) -> bool {
        self.colony.hands.iter().any(|h| h.human)
    }

    /// The guard on a seat: any of its fingers held on its nest.
    fn reguard(&mut self, seat: usize) {
        let on = self.fingers.iter().any(|f| f.seat == seat && f.on_nest);
        self.colony.guard(seat, on);
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent, seat: usize) {
        let p = [e.x, e.y];
        let u = self.colony.u;
        // a new match (from Ready, or once the winner has stood): the stones dealt out at once, so this
        // touch already sends its bird
        self.game.touch(self.t);
        self.match_events();
        let h = &mut self.colony.hands[seat];
        h.human = true;
        h.last = self.t;
        let on_nest = dist(p, self.colony.centre[seat]) < 4.2 * u;
        self.fingers.retain(|f| f.id != e.id);
        if self.fingers.len() >= 20 {
            return;
        }
        self.fingers.push(Finger {
            id: e.id,
            seat,
            on_nest,
            sent: p,
        });
        // its seat's mark laid where it came down
        self.flags.retain(|f| f.id != e.id);
        if self.flags.len() < 24 {
            self.flags.push(Flag {
                id: e.id,
                seat,
                at: p,
                born: self.t,
                gone: None,
            });
        }
        if on_nest {
            self.reguard(seat);
        } else if self.orders() {
            self.colony.send(seat, p);
        }
        ctx.haptic();
    }

    fn moved(&mut self, e: &PointerEvent) {
        let p = [e.x, e.y];
        let u = self.colony.u;
        let playing = self.orders();
        let Some(k) = self.fingers.iter().position(|f| f.id == e.id) else {
            return;
        };
        let seat = self.fingers[k].seat;
        self.colony.hands[seat].last = self.t;
        let f = &mut self.fingers[k];
        if f.on_nest && dist(p, self.colony.centre[seat]) > 4.6 * u {
            f.on_nest = false;
            self.reguard(seat);
        }
        let f = &mut self.fingers[k];
        if !f.on_nest && dist(p, f.sent) > 1.2 * u && playing {
            f.sent = p;
            self.colony.send(seat, p);
        }
        // the mark follows the finger: taken up and laid again where it has gone
        let t = self.t;
        if let Some(fl) = self
            .flags
            .iter_mut()
            .find(|f| f.id == e.id && f.gone.is_none())
        {
            if dist(fl.at, p) > 2.5 * u {
                fl.at = p;
                fl.born = t - FLAG_LAY * 0.5;
            }
        }
    }

    fn up(&mut self, e: &PointerEvent) {
        if let Some(k) = self.fingers.iter().position(|f| f.id == e.id) {
            let f = self.fingers.swap_remove(k);
            if !f.on_nest && self.orders() && e.phase == Phase::Up {
                self.colony.send(f.seat, [e.x, e.y]);
            }
            self.reguard(f.seat);
        }
        let t = self.t;
        for fl in self.flags.iter_mut().filter(|f| f.id == e.id) {
            fl.gone.get_or_insert(t.max(fl.born + FLAG_LAY));
        }
    }

    /// The match's moments: a new round deals the stones back out, and the spring is wound.
    fn match_events(&mut self) {
        for ev in self.game.take_events() {
            if let MatchEvent::Started(_) = ev {
                self.colony.deal(false);
                self.spring = 1.0;
                for k in 0..6 {
                    self.sound.hit(Hit::Click {
                        vel: 0.5 + 0.05 * k as f32,
                        pan: 0.0,
                    });
                }
            }
        }
    }

    /// The colony's sounds and the round's end.
    fn colony_events(&mut self) {
        let pan_of = |s: usize| -> f32 {
            match s % 4 {
                1 => 0.8,
                3 => -0.8,
                _ => 0.0,
            }
        };
        // stones laid on one nest at once (three from one bill) strike one bar, not three on top of each other
        let mut laid = [false; 8];
        let mut picked = [false; 8];
        for ev in std::mem::take(&mut self.colony.events) {
            match ev {
                Event::Laid { seat, tier } => {
                    let again = laid.get(seat).copied().unwrap_or(false);
                    if let Some(l) = laid.get_mut(seat) {
                        *l = true;
                    }
                    // a pentatonic step a tier, from C5
                    let steps = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0, 21.0];
                    let f = 523.25 * 2f32.powf(steps[tier.min(9)] / 12.0);
                    self.sound.hit(Hit::Bar {
                        freq: f,
                        vel: if again { 0.25 } else { 0.8 },
                        pan: pan_of(seat),
                    });
                }
                Event::Picked { seat } => {
                    // (a bill closing on three stones clicks once, with the others' small knocks)
                    let k = seat.min(7);
                    let again = picked[k];
                    picked[k] = true;
                    self.sound.hit(Hit::Click {
                        vel: if again { 0.2 } else { 0.7 },
                        pan: pan_of(seat),
                    })
                }
                Event::Stolen { from, by } => {
                    self.sound.hit(Hit::Knock {
                        freq: 196.0,
                        vel: 0.8,
                        pan: pan_of(from),
                    });
                    self.sound.hit(Hit::Click {
                        vel: 0.6,
                        pan: pan_of(by),
                    });
                }
                Event::Struck { seat } => {
                    self.sound.hit(Hit::Blows {
                        vel: 0.8,
                        pan: pan_of(seat),
                    });
                    self.sound.hit(Hit::Call {
                        freq: 190.0 + 25.0 * seat as f32,
                        long: 0.5,
                        pan: pan_of(seat),
                    });
                }
                Event::Step { seat } => self.sound.hit(Hit::Pat {
                    vel: 0.35,
                    pan: pan_of(seat),
                }),
                Event::Flooded { seat } => {
                    self.sound.hit(Hit::Knock {
                        freq: 110.0,
                        vel: 0.6,
                        pan: pan_of(seat),
                    });
                    self.sound.hit(Hit::Call {
                        freq: 160.0,
                        long: 0.4,
                        pan: pan_of(seat),
                    });
                }
            }
        }
    }

    /// The music box: the cylinder turns as fast as the spring lets it; a note on each pin.
    fn music_box(&mut self, dt: f64) {
        const TUNE: [i8; 24] = [
            0, 4, 7, 12, 7, 4, 5, 9, 12, 14, 12, 9, 7, 11, 14, 19, 14, 11, 12, 7, 4, 0, -5, 0,
        ];
        if self.spring <= 0.02 {
            return;
        }
        let rate = 3.2 * self.spring.sqrt();
        let before = self.cylinder.floor();
        self.cylinder += rate * dt;
        if self.cylinder.floor() != before {
            let i = (self.cylinder.floor() as i64).rem_euclid(TUNE.len() as i64) as usize;
            let f = 392.0 * 2f32.powf(TUNE[i] as f32 / 12.0);
            self.sound.hit(Hit::Tine { freq: f, vel: 0.45 });
            if i.is_multiple_of(3) {
                self.sound.hit(Hit::Tine {
                    freq: f * 0.5,
                    vel: 0.3,
                });
            }
        }
    }

    /// The melt's bubbles.
    fn bubbles(&mut self, dt: f64) {
        let u = self.colony.u;
        if self.colony.water < -1.5 * u {
            return;
        }
        if self.colony.rng.unit() < dt * 9.0 {
            let f = 600.0 + 1200.0 * self.colony.rng.unit() as f32;
            self.sound.hit(Hit::Bubble { freq: f, vel: 0.5 });
        }
    }

    /// The round's clock and its end.
    fn rounds(&mut self, dt: f64) {
        let t = self.t;
        self.game.update(t);
        self.match_events();
        if self.game.stage() != Stage::Ready {
            self.own = [0; SEATS];
        }
        match self.game.stage() {
            Stage::Ready => self.own_round(dt),
            Stage::Playing { .. } => {
                self.rested = None;
                self.colony.step(dt, true);
                if self.colony.over() {
                    let who = self.finish();
                    self.game.point(game::outcome(who));
                    self.match_events();
                }
            }
            Stage::Countdown { .. } => {
                self.colony.drain(dt);
                self.colony.step(dt, false);
            }
            Stage::Point { .. } => self.colony.step(dt, false),
            Stage::Won { for_s, .. } => {
                self.colony.step(dt, false);
                // the winner stands a while, then (with the players still there) the next match begins
                if for_s > WON_HOLD && self.fingers.is_empty() {
                    self.game.restart();
                    self.game.touch(t);
                    self.match_events();
                }
            }
        }
        let resting = self.rested.is_some() || game::standing(&self.game).is_some();
        if matches!(self.game.stage(), Stage::Ready | Stage::Playing { .. }) && !resting {
            let k = (self.colony.clock / ROUND).clamp(0.0, 1.0);
            self.spring = (1.0 - k * k * 0.8).min(self.spring);
        } else if resting {
            self.spring = (self.spring - dt * 0.12).max(0.0);
        }
        self.close_iris(dt);
        self.creep(dt);
    }

    /// The coming melt: from 14 s before it a wash creeps in at the table's edges, and goes on creeping
    /// as the water rises; dried off again (a little at a time) when the next round is dealt.
    fn creep(&mut self, dt: f64) {
        let (u, t) = (self.colony.u, self.colony.clock);
        let k = ((t - (MELT - 14.0)) / 14.0).clamp(0.0, 1.0);
        let want = (k * k * (3.0 - 2.0 * k) * 3.6 + ((t - MELT) / 15.0).clamp(0.0, 1.0) * 2.0) * u;
        self.wash += (want - self.wash) * (dt * 1.5).min(1.0);
        if !self.wash.is_finite() {
            self.wash = 0.0;
        }
    }

    /// Nobody playing: the colony plays its own rounds, its result standing a while at the end of each.
    fn own_round(&mut self, dt: f64) {
        let t = self.t;
        if let Some((_, end)) = self.rested {
            self.colony.step(dt, false);
            if t - end > REST * 0.6 {
                self.colony.drain(dt * 0.5);
            }
            if t - end > REST {
                self.rested = None;
                // the colony's own match won: its rows cleared for the next
                if self.own.iter().any(|&w| w >= self.game.rules().first_to) {
                    self.own = [0; SEATS];
                }
                self.colony.deal(false);
                self.spring = 1.0;
            }
        } else {
            self.colony.step(dt, true);
            if self.colony.over() {
                let who = self.finish();
                if let Some(w) = who.filter(|&w| w < SEATS) {
                    self.own[w] += 1;
                }
                self.rested = Some((who, t));
            }
        }
    }

    /// The iris: as a round's result stands the lamp closes in on the dry nest and the rest of the table
    /// goes dark, then opens again for the next round.
    fn close_iris(&mut self, dt: f64) {
        let t = self.t;
        let (who, age, hold) = match (game::standing(&self.game), self.rested) {
            (Some((w, age)), _) => {
                let hold = match self.game.stage() {
                    Stage::Won { .. } => WON_HOLD + 60.0,
                    _ => self.game.rules().point_pause,
                };
                (w, age, hold)
            }
            (None, Some((w, end))) => (w, t - end, REST),
            _ => (None, 0.0, 0.0),
        };
        let want = match who {
            // closing for 0.8 s, held, opening over the last 0.9 s
            Some(_) if age < hold - 0.9 => (age / 0.8).clamp(0.0, 1.0),
            Some(_) => ((hold - age) / 0.9).clamp(0.0, 1.0),
            None => 0.0,
        };
        if let Some(w) = who {
            // over the nest and its row of rounds won at the edge
            let (c, up, u) = (self.nest(w), self.colony.up(w), self.colony.u);
            self.iris.0 = [c[0] - up[0] * 2.6 * u, c[1] - up[1] * 2.6 * u];
        }
        // a drawing's step at a time, as an iris turned by hand between exposures
        let k = (dt * 6.0).min(1.0);
        self.iris.1 += (want - self.iris.1) * k;
        if !self.iris.1.is_finite() {
            self.iris.1 = 0.0;
        }
    }

    fn finish(&mut self) -> Option<usize> {
        let who = self.colony.finish();
        if who.is_some() {
            self.sound.hit(Hit::Call {
                freq: 230.0,
                long: 1.6,
                pan: 0.0,
            });
            let f = 523.25 * 2.0;
            for k in 0..3 {
                self.sound.hit(Hit::Bar {
                    freq: f * [1.0, 1.25, 1.5][k],
                    vel: 0.7,
                    pan: 0.0,
                });
            }
        }
        who
    }

    /// Seats nobody has touched for a while go back to the colony; flags taken up are forgotten.
    fn idle(&mut self) {
        let t = self.t;
        for (s, h) in self.colony.hands.iter_mut().enumerate() {
            let held = self.fingers.iter().any(|f| f.seat == s);
            if h.human && !held && t - h.last > IDLE {
                h.human = false;
                h.guard = false;
            }
        }
        if !self.any_human() && self.game.stage() != Stage::Ready {
            self.game.restart();
            self.rested = None;
        }
        self.flags
            .retain(|f| f.gone.is_none_or(|g| t - g < FLAG_LAY + 0.2) && f.born <= t + 1.0);
    }

    /// The rows of rounds won as they stand: the match's, or with nobody playing the colony's own.
    fn rows(&self) -> Rows {
        let first_to = self.game.rules().first_to;
        let by = |w: Option<(Option<usize>, f64)>| w.and_then(|(s, age)| s.map(|s| (s, age)));
        if self.game.stage() == Stage::Ready {
            let laying = by(self.rested.map(|(s, end)| (s, self.t - end)));
            return Rows {
                score: self.own,
                first_to,
                laying,
            };
        }
        let mut score = [0; SEATS];
        for (k, w) in self.game.scores().iter().take(SEATS).enumerate() {
            score[k] = *w;
        }
        Rows {
            score,
            first_to,
            laying: by(game::standing(&self.game)),
        }
    }

    fn draw_set(&mut self, ctx: &mut Ctx, d: i64) {
        let hand = if self.still { 0.0 } else { 1.0 };
        let show = Show {
            seats: &self.seats,
            rows: self.rows(),
            flags: &self.flags,
            d,
            t: self.t,
            ppp: self.ppp,
            hand,
        };
        scene::lay(&self.colony, &mut self.cast, &show, &mut self.solids);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let lens = 1.1 * self.size[0].max(self.size[1]) as f32;
        let un = (self.colony.u * self.ppp) as f32;
        let lamp = [LAMP[0], LAMP[1], LAMP[2], TILT];
        self.set
            .render(&ctx.gpu, &mut enc, &self.solids, lamp, lens, un);
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.colony.water * self.ppp) as f32,
                un,
                (d.rem_euclid(10_000)) as f32,
                (self.iris.0[0] * self.ppp) as f32,
                (self.iris.0[1] * self.ppp) as f32,
                (11.0 * self.colony.u * self.ppp) as f32,
                self.iris.1 as f32,
                (self.wash * self.ppp) as f32,
            ],
        };
        self.print
            .render(&ctx.gpu, &mut enc, &self.plate.view, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn make(ctx: &mut Ctx) -> Pebbles {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.5);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        let seats = Seats::facing(SEATS, pts);
        let mut colony = Colony::new(&seats, pts, 7);
        // it opens some way into the colony's own round: nests going up, birds out on the moraine
        for _ in 0..(16.0 * 30.0) as usize {
            colony.step(1.0 / 30.0, true);
        }
        colony.events.clear();
        let set = Set::new(&ctx.gpu, size);
        let plate = Layer::new(&ctx.gpu, size);
        let print = Backdrop::textured(&ctx.gpu, "pebbles print", PRINT, &set.view);
        let camera = Backdrop::textured(&ctx.gpu, "pebbles camera", CAMERA, &plate.view);
        Pebbles {
            seats,
            colony,
            game: Match::new(game::rules()),
            cast: Cast::new(SEATS),
            set,
            plate,
            print,
            camera,
            solids: Vec::with_capacity(1024),
            fingers: Vec::new(),
            flags: Vec::new(),
            sound: Sound::default(),
            drawn: None,
            drawing: 0,
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
            rested: None,
            own: [0; SEATS],
            iris: ([0.0, 0.0], 0.0),
            wash: 0.0,
            cylinder: 0.0,
            spring: 0.8,
        }
    }

    /// A nest's centre on screen (pt), for the plans and the demo.
    pub fn nest(&self, s: usize) -> [f64; 2] {
        self.colony.centre[s.min(self.colony.centre.len() - 1)]
    }
}

impl Toy for Pebbles {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Pebbles::make(ctx))
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.set.ready() & self.print.ready() & self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.5);
        let pts = self.points();
        self.seats.resize(pts);
        self.colony.resize(&self.seats, pts);
        self.set = Set::new(&ctx.gpu, self.size);
        self.plate = Layer::new(&ctx.gpu, self.size);
        self.print = Backdrop::textured(&ctx.gpu, "pebbles print", PRINT, &self.set.view);
        self.camera = Backdrop::textured(&ctx.gpu, "pebbles camera", CAMERA, &self.plate.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let Some(seat) = self.seats.finger(&e) else {
            return;
        };
        match e.phase {
            Phase::Down => self.down(ctx, &e, seat),
            Phase::Move => self.moved(&e),
            Phase::Up | Phase::Cancel => self.up(&e),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.rounds(dt);
        self.idle();
        self.colony_events();
        self.music_box(dt);
        self.bubbles(dt);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_set(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = crate::rng::Rng::new(e as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let flicker = 1.0 + 0.04 * r.signed() * k;
        let mut w = crate::rng::Rng::new(self.drawing as u64 ^ 0xA11CE);
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                0.0,
                0.0,
                (e % 10_000.0) as f32,
                flicker as f32,
                (w.signed() * 0.8 * self.ppp) as f32,
                (w.signed() * 0.8 * self.ppp) as f32,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.fingers.clear();
        self.flags.clear();
        self.seats.lift_all();
        for s in 0..self.colony.hands.len() {
            self.colony.guard(s, false);
        }
    }

    fn save(&self) -> Option<String> {
        Some(self.game.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        // a match given back whole and of this table's shape; the round in play starts again from its deal
        if let Some(m) = Match::restored(saved).filter(|m| m.rules() == &game::rules()) {
            self.game = m;
            if !matches!(self.game.stage(), Stage::Ready | Stage::Won { .. }) {
                self.colony.deal(true);
            }
            if self.game.stage() != Stage::Ready {
                // the table is taken to be back at its seats (else idle hands the match back at once);
                // seats left untouched still go back to the colony after IDLE
                for h in &mut self.colony.hands {
                    h.human = true;
                    h.last = self.t;
                }
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for s in 0..self.colony.centre.len() {
            out.push((format!("nest-{s}"), self.nest(s)));
        }
        let c = self.nest(0);
        if let Some(i) = self.colony.nearest_loose(c, 1e9) {
            let d = self.colony.stones[i].drawn;
            out.push(("stone".to_string(), [d[0], d[1]]));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let c = self.nest(0);
        let [w, h] = self.points();
        let to = [w * 0.5 + 0.12 * w, h * 0.58];
        Some(info::Demo::new(
            "Penguins building nests. Drag to a stone; hold your nest to guard.",
            vec![
                info::Stroke::drag(0.4, 0.9, c, to),
                info::Stroke::hold(4.2, 2.0, c),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Adélies at Cape Royds build nests of stones, one at a time. Where do they get them?",
            "From each other. A nest left alone gives up a stone; a watching bird fights back. The rules are above.",
            "Take an edge each; your mark is round your nest and on your bird. Drag to a stone or a nest; hold yours to guard it.",
            "When the snow melts, the highest nest stays dry. First to three dry rounds wins.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "A Game with Stones",
                "Jan Švankmajer, Studio A, Linz, 1965",
                "Real stones moved by hand a frame at a time, black and white ones, laid into patterns, figures and faces.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/A_Game_with_Stones"),
            Exhibit::sound(
                "A xylophone and a music box",
                "The film's score",
                "A pinned cylinder plucks a steel comb as the spring runs down. Here each stone laid on a nest strikes a bar.",
            )
            .see("Read about the music box", "https://en.wikipedia.org/wiki/Music_box"),
            Exhibit::real(
                "Maintenance of nest quality in Adélie penguins",
                "Morandini, Dugger, Lescroël, Schmidt and Ballard, Polar Biology, 2021",
                "They watched thieves at Cape Royds and Cape Crozier. With no bird on a nest, nothing stops a thief. An owner at home drives thieves off with threats, pecks and flipper blows, but nests at the colony's edge are raided most and lose most.",
            )
            .see("Read the paper", "https://par.nsf.gov/servlets/purl/10278376"),
            Exhibit::place(
                "Cape Royds, Ross Island, Antarctica",
                "The southernmost Adélie colony known",
                "About 3,000 pairs nest beside the hut Shackleton's party wintered in, in 1908. The cape is a protected area.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Cape_Royds"),
        ]
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "A Game with Stones",
            maker: "Jan Švankmajer",
            place: "Linz",
            year: 1965,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&crate::colony::RULES, &self.colony.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.colony.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Pebbles);

#[cfg(test)]
#[path = "restore_tests.rs"]
mod restore_tests;
