//! Kites (a working title): Uttarayan over Ahmedabad's old city, two fighting kites, a duel for two people
//! on one screen. Each player has a half and a roof at its edge; their thumb flies their kite in the sky the
//! two halves share (`sky.rs`). Where the lines cross they saw at each other, and the line held still is
//! the one that parts. A half no one holds flies itself (`pilot.rs`), so the fight is already on when the
//! toy opens, and one person can play alone.
//!
//! It is drawn as the Films Division's cartoon unit in Bombay made its films (Bhimsain, *Ek Anek Aur Ekta*,
//! 1974): characters inked and painted flat on cels (`pen.rs`, `fill.rs`, `cel.rs`) over a background
//! painted once in poster colour (`board.rs`), the cels laid in levels on the board and photographed a frame
//! at a time, twelve drawings a second each held for two frames, then printed (`camera.wgsl`). The sound is
//! the roof's (`sound.rs`).

pub mod beat;
pub mod board;
pub mod cel;
pub mod fill;
pub mod pen;
pub mod pilot;
pub mod sky;
pub mod sound;
pub mod words;

use cel::{Drawing, Flier, KitePose};
use fill::Fill;
use pen::{Frame, Pen, Rng};
use pilot::Pilot;
use sky::{Event, Sky, World};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::rounds::{self, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the old city of Ahmedabad (lon, lat).
pub const PLACE: (f64, f64) = (72.5880, 23.0258);

const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// A half left alone this long flies itself again (s).
const LEFT_ALONE: f64 = 2.5;
/// How far ahead of the thumb its kite flies (a share of the whole depth).
pub const LEAD: f64 = 0.16;

const CAMERA: &str = include_str!("camera.wgsl");

/// A finger on a half: its id and where it is (points).
#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    at: [f64; 2],
    /// the demo's ghost thumb: it flies the kite without starting a match
    ghost: bool,
}

/// The kit's demo plays its ghost fingers as touches with ids from here up (toy-kit info.rs).
const GHOST: u64 = 1 << 48;

pub struct Kites {
    sky: Sky,
    pilots: [Pilot; 2],
    m: Match,
    seats: Seats,
    fingers: [Option<Finger>; 2],
    /// when someone last touched each half (s; none yet: -inf)
    touched: [f64; 2],
    /// a kite cut outside a match goes up again then
    again: [Option<f64>; 2],
    tug: [f64; 2],
    cheer: [f64; 2],
    lengths: [f64; 2],
    spool: [f64; 2],
    calm: f64,
    /// the last cut: where, when, whose
    puff: Option<([f64; 2], f64, usize)>,
    /// when each seat last won a round (s)
    joy: [f64; 2],
    /// how plainly each half asks to be held (0..1)
    cue: [f64; 2],
    sound: sound::Sound,
    painter: Painter,
    fill: Fill,
    board: Layer,
    sheet: Layer,
    camera: Backdrop,
    painted: bool,
    drawn: Option<i64>,
    drawing: i64,
    pose: Drawing,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

fn world_of(seats: &Seats) -> World {
    let s = seats.seat(0).size();
    World {
        across: s[0].max(1.0),
        deep: (s[1] * 2.0).max(1.0),
    }
}

impl Kites {
    fn world(&self) -> World {
        self.sky.w
    }

    /// The world on the cel's pixels.
    fn frame(&self) -> Frame {
        let s = self.seats.seat(0);
        let o = s.to_screen([0.0, 0.0]);
        let x = s.to_screen([1.0, 0.0]);
        let y = s.to_screen([0.0, 1.0]);
        let k = self.ppp;
        Frame {
            o: [o[0] * k, o[1] * k],
            ex: [(x[0] - o[0]) * k, (x[1] - o[1]) * k],
            ey: [(y[0] - o[0]) * k, (y[1] - o[1]) * k],
            ppp: k,
        }
    }

    /// A world place on the screen (points).
    fn screen(&self, w: [f64; 2]) -> [f64; 2] {
        self.seats.seat(0).to_screen(w)
    }

    /// Where a finger in seat `i` at screen point `p` sends that seat's kite: straight ahead of the thumb,
    /// a short way out from it toward the other roof (`LEAD`), so the kite flies just beyond the thumb.
    fn aim_of(&self, i: usize, p: [f64; 2]) -> [f64; 2] {
        let seat = self.seats.seat(i);
        let q = seat.to_local(p);
        let across = seat.size()[0];
        let w = self.world();
        let y = (q[1] / w.deep + LEAD).clamp(0.24, 0.76);
        let x = q[0].clamp(0.0, across);
        w.of_seat(i, [x, w.deep * y])
    }

    fn rebuild(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        let pts = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        self.seats.resize(pts);
        self.sky.resize(world_of(&self.seats));
        self.board = Layer::new(&ctx.gpu, self.size);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "kites camera", CAMERA, &self.sheet.view);
        self.painted = false;
        self.drawn = None;
    }

    fn on_match(&mut self, t: f64) {
        for e in self.m.take_events() {
            match e {
                rounds::Event::Started(_) => {
                    self.sky.relaunch(true);
                    self.again = [None; 2];
                    self.cheer = [0.0; 2];
                }
                rounds::Event::Beat(_) => {
                    self.tug = [1.0; 2];
                    self.sound.hit(sound::Hit::Beat { go: false });
                }
                rounds::Event::Go => {
                    self.tug = [1.0; 2];
                    self.sound.hit(sound::Hit::Beat { go: true });
                }
                rounds::Event::Point(Outcome::Seat(s)) => {
                    self.cheer[s.min(1)] = 1.0;
                    self.cheer[1 - s.min(1)] = -1.0;
                    self.joy[s.min(1)] = t;
                }
                rounds::Event::Won(_) => self.sound.hit(sound::Hit::Won),
                _ => {}
            }
        }
    }

    /// Who flies each kite now: a finger, the pilot, or no one (a slack line).
    fn steer(&mut self, t: f64) {
        let stage = self.m.stage();
        let counting = matches!(stage, Stage::Countdown { .. });
        for i in 0..2 {
            let want = if counting {
                None
            } else if let Some(f) = self.fingers[i].filter(|f| f.ghost || self.m.playing()) {
                Some(self.aim_of(i, f.at))
            } else if t - self.touched[i] > LEFT_ALONE || !self.m.playing() {
                self.pilots[i].aim(&self.sky, i, t)
            } else {
                None
            };
            if self.sky.k[i].free.is_none() {
                self.sky.k[i].want = want;
            }
        }
    }

    fn on_sky(&mut self, ctx: &mut Ctx, t: f64) {
        let mut cut = [false; 2];
        for e in std::mem::take(&mut self.sky.events) {
            match e {
                Event::Cross => self.sound.hit(sound::Hit::Cross),
                Event::Cut(i) => {
                    cut[i] = true;
                    if let Some(at) = self.sky.last_cut {
                        self.puff = Some((at, t, i));
                    }
                    self.sound.hit(sound::Hit::Snap);
                    self.sound.hit(sound::Hit::Shout {
                        near: if self.m.playing() { 1.0 } else { 0.4 },
                    });
                    ctx.haptic();
                }
            }
        }
        if self.m.playing() {
            match cut {
                [true, true] => self.m.point(Outcome::Draw),
                [true, false] => self.m.point(Outcome::Seat(1)),
                [false, true] => self.m.point(Outcome::Seat(0)),
                _ if self.m.round_time() > sky::ROUND_MAX => self.m.point(Outcome::Draw),
                _ => {}
            }
        } else {
            for i in 0..2 {
                if cut[i] {
                    self.again[i] = Some(t + 2.6);
                }
                if self.again[i].is_some_and(|at| t >= at) && self.m.stage() == Stage::Ready {
                    self.again[i] = None;
                    self.sky.relaunch_one(i);
                }
            }
        }
    }

    fn listen(&mut self, dt: f64) {
        let ears = &self.sound.ears;
        for i in 0..2 {
            let l = self.sky.k[i].line.length();
            let feed = if self.sky.k[i].free.is_some() {
                0.0
            } else {
                (l - self.lengths[i]) / dt.max(1e-3)
            };
            self.lengths[i] = l;
            self.spool[i] =
                (self.spool[i] + feed.clamp(-2000.0, 2000.0) * dt / 9.0) % std::f64::consts::TAU;
            ears.feed[i].set(feed.clamp(-2000.0, 2000.0) as f32);
        }
        let crossed = self.sky.crossed();
        let rub = if crossed {
            self.sky.k[0].line.slip + self.sky.k[1].line.slip
        } else {
            0.0
        };
        ears.rub.set(rub as f32);
        let worn = self.sky.k[0].line.here().max(self.sky.k[1].line.here());
        ears.worn.set(if crossed { worn } else { 0.0 });
        ears.wind.set(self.sky.wind as f32);
        ears.heat.set(if self.m.playing() { 1.0 } else { 0.4 });
    }

    /// What the next drawing shows.
    fn pose_now(&self) -> Drawing {
        let w = self.world();
        let mut d = Drawing {
            t: self.t,
            crossing: self.sky.crossing,
            calm: self.calm,
            ..Default::default()
        };
        for i in 0..2 {
            let k = &self.sky.k[i];
            d.kites[i] = KitePose {
                p: k.p,
                nose: k.nose,
                free: k.free.is_some(),
            };
            d.lines[i] = k.line.pts;
            d.dropped[i] = k.dropped;
            d.worn[i] = k.line.here();
            let champion = matches!(
                self.m.stage(),
                Stage::Won { outcome: Outcome::Seat(s), .. } if s == i
            );
            let joy = match self.m.stage() {
                Stage::Won { for_s, .. } if champion => for_s,
                _ => (self.t - self.joy[i]).min(600.0),
            };
            d.fliers[i] = Flier {
                hand: w.hand(i),
                tug: self.tug[i],
                cheer: self.cheer[i],
                held: self.fingers[i].is_some(),
                spool: self.spool[i],
                joy,
                champion,
            };
            d.filled[i] = (self.t - self.joy[i]).min(9.0);
            d.grips[i] = self.fingers[i].map(|f| self.seats.seat(0).to_local(f.at));
            d.cue[i] = self.cue[i];
            let seat = self.seats.seat(i);
            let marks = rounds::tally(
                seat,
                self.m.scores().get(i).copied().unwrap_or(0),
                self.m.rules().first_to,
                w.deep * 0.072,
                cel::TALLY,
            );
            // along the parapet to the player's left, clear of the flier, the spool and both corners
            let shift = if i == 0 { -0.235 } else { 0.235 } * w.across;
            let s0 = self.seats.seat(0);
            for (j, mk) in marks.iter().take(3).enumerate() {
                let at = s0.to_local(mk.at);
                d.tally[i][j] = ([at[0] + shift, at[1]], mk.won);
            }
        }
        d.puff = self.puff.map(|(at, t0, seat)| cel::Puff {
            at,
            age: self.t - t0,
            seat,
        });
        if let Stage::Won {
            outcome: Outcome::Seat(s),
            for_s,
        } = self.m.stage()
        {
            d.party = Some((s.min(1), for_s));
        }
        d
    }

    /// Each half asks to be held while no thumb is on it (and not while a result stands).
    fn ask(&mut self, t: f64, dt: f64) {
        let standing = matches!(self.m.stage(), Stage::Point { .. } | Stage::Won { .. });
        for i in 0..2 {
            let want = self.fingers[i].is_none() && t - self.touched[i] > 1.0 && !standing;
            let to = if want { 1.0 } else { 0.0 };
            let step = dt * if want { 1.5 } else { 6.0 };
            self.cue[i] += (to - self.cue[i]).clamp(-step, step);
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let w = self.world();
        let f = self.frame();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.painted {
            let mut p = Pen {
                f,
                fill: &mut self.fill,
                ink: &mut self.painter,
                rng: Rng::new(3),
                boil: 0.0,
                ink_c: cel::INK,
            };
            board::paint(&mut p, &w);
            self.fill.render(
                &ctx.gpu,
                &mut enc,
                &self.board.view,
                self.size,
                Some([0.0; 4]),
            );
            self.painter
                .render(&ctx.gpu, &mut enc, &self.board.view, self.size, None);
            self.painted = true;
        }
        self.sheet.clear(&mut enc);
        self.board.composite(&mut enc, &self.sheet.view);
        let seed = if self.still { 5 } else { self.drawing as u64 };
        for level in 0..4 {
            let mut p = Pen {
                f,
                fill: &mut self.fill,
                ink: &mut self.painter,
                rng: Rng::new(seed * 3 + level),
                boil: 0.3,
                ink_c: cel::INK,
            };
            match level {
                0 => {
                    cel::far(&mut p, &w, &self.pose);
                    cel::far_party(&mut p, &w, &self.pose);
                }
                1 => cel::fliers(&mut p, &w, &self.pose),
                2 => cel::fight(&mut p, &w, &self.pose),
                // the puff on a level of its own, over the kites' ink
                _ => {
                    if let Some(u) = &self.pose.puff {
                        beat::puff(&mut p, u);
                    }
                }
            }
            self.fill
                .render(&ctx.gpu, &mut enc, &self.sheet.view, self.size, None);
            self.painter
                .render(&ctx.gpu, &mut enc, &self.sheet.view, self.size, None);
        }
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

impl Toy for Kites {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let seats = Seats::facing(2, [size[0] as f64 / ppp, size[1] as f64 / ppp]);
        let mut sky = Sky::new(world_of(&seats));
        let mut pilots = [Pilot::new(1), Pilot::new(2)];
        // it opens with the two kites already at it: run the fight a few seconds ahead
        for n in 0..260 {
            for i in 0..2 {
                sky.k[i].want = pilots[i].aim(&sky, i, n as f64 * 0.02);
            }
            sky.run(0.02, n > 150);
        }
        sky.events.clear();
        for k in &mut sky.k {
            k.line.wear = [0.0; 192];
        }
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "kites camera", CAMERA, &sheet.view);
        Ok(Kites {
            sky,
            pilots,
            m: Match::new(Rules::duel()),
            seats,
            fingers: [None; 2],
            touched: [f64::NEG_INFINITY; 2],
            again: [None; 2],
            tug: [0.0; 2],
            cheer: [0.0; 2],
            lengths: [0.0; 2],
            spool: [0.0; 2],
            calm: 0.0,
            puff: None,
            joy: [f64::NEG_INFINITY; 2],
            cue: [1.0; 2],
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            fill: Fill::new(&ctx.gpu),
            board: Layer::new(&ctx.gpu, size),
            sheet,
            camera,
            painted: false,
            drawn: None,
            drawing: 0,
            pose: Drawing::default(),
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.rebuild(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let seat = self.seats.finger(&e).map(|s| s.min(1));
        match e.phase {
            Phase::Down => {
                let ghost = e.id >= GHOST;
                if !ghost {
                    self.m.touch(e.t);
                }
                if let Some(s) = seat {
                    self.touched[s] = e.t;
                    if self.fingers[s].is_none() {
                        self.fingers[s] = Some(Finger {
                            id: e.id,
                            at: [e.x, e.y],
                            ghost,
                        });
                    }
                }
            }
            Phase::Move => {
                for (s, f) in self.fingers.iter_mut().enumerate() {
                    if let Some(f) = f.as_mut().filter(|f| f.id == e.id) {
                        f.at = [e.x, e.y];
                        self.touched[s] = e.t;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                for (s, f) in self.fingers.iter_mut().enumerate() {
                    if f.is_some_and(|f| f.id == e.id) {
                        *f = None;
                        self.touched[s] = e.t;
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.m.update(t);
        self.on_match(t);
        self.steer(t);
        let fight = self.m.playing() || self.m.stage() == Stage::Ready;
        self.sky.run(dt, fight);
        self.sky.trail(dt);
        self.on_sky(ctx, t);
        self.listen(dt);
        self.ask(t, dt);
        for i in 0..2 {
            self.tug[i] = (self.tug[i] - dt * 4.0).max(0.0);
        }
        let still = if self.sky.on[2] { -1.0 } else { 1.0 };
        self.calm = (self.calm + still * dt / 3.0).clamp(0.0, 1.0);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.pose = self.pose_now();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) || !self.painted {
            self.draw_sheet(ctx);
            self.drawn = Some(self.drawing);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = Rng::new(e as u64 ^ 0x5EED);
        let k = if self.still { 0.0 } else { 1.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (r.signed() * 0.5 * self.ppp * k) as f32,
                (r.signed() * 0.8 * self.ppp * k) as f32,
                (1.0 + 0.012 * r.signed() * k) as f32,
                (e % 10_000.0) as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                0.0,
                0.0,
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

    fn save(&self) -> Option<String> {
        Some(self.m.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(m) = Match::restored(saved) {
            if m.players() == 2 {
                self.m = m;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for i in 0..2 {
            out.push((format!("kite{i}"), self.screen(self.sky.k[i].p)));
            out.push((format!("half{i}"), self.seats.seat(i).middle()));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let mut strokes = Vec::new();
        for i in 0..2 {
            let s = self.seats.seat(i);
            let [a, d] = s.size();
            for k in 0..3 {
                let t0 = 0.4 + k as f64 * 1.0;
                strokes.push(info::Stroke::drag(
                    t0,
                    0.8,
                    s.to_screen([a * 0.45, d * 0.35]),
                    s.to_screen([a * 0.55, d * 0.8]),
                ));
            }
        }
        Some(info::Demo::new(words::DEMO, strokes))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sky::RULES, &self.sky.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.sky.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Kites);
