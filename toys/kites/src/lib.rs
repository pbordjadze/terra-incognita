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
pub mod game;
pub mod line;
pub mod pen;
pub mod pilot;
pub mod sky;
pub mod sound;
pub mod words;

use cel::{Drawing, Flier, KitePose};
use fill::Fill;
use game::{Game, Happened};
use pen::{Frame, Pen, Rng};
use sky::World;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::rounds::{self, Match, Outcome, Stage};
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: the old city of Ahmedabad (lon, lat).
pub const PLACE: (f64, f64) = (72.5880, 23.0258);

const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
const CAMERA: &str = include_str!("camera.wgsl");

pub struct Kites {
    g: Game,
    tug: [f64; 2],
    cheer: [f64; 2],
    lengths: [f64; 2],
    spool: [f64; 2],
    calm: f64,
    /// the last cut: where, when, whose
    puff: Option<([f64; 2], f64, usize)>,
    /// when each seat last won a round (s)
    joy: [f64; 2],
    /// when each seat last lost a round (s)
    sad: [f64; 2],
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

impl Kites {
    fn world(&self) -> World {
        self.g.world()
    }

    /// The world on the cel's pixels.
    fn frame(&self) -> Frame {
        let s = self.g.seats.seat(0);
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
        self.g.seats.seat(0).to_screen(w)
    }

    fn rebuild(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        let pts = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        self.g.resize(pts);
        self.board = Layer::new(&ctx.gpu, self.size);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "kites camera", CAMERA, &self.sheet.view);
        self.painted = false;
        self.drawn = None;
    }

    /// What the game did this step, in the pictures and the sound.
    fn on_game(&mut self, ctx: &mut Ctx, t: f64) {
        for h in std::mem::take(&mut self.g.happened) {
            match h {
                Happened::Match(rounds::Event::Started(_)) => self.cheer = [0.0; 2],
                Happened::Match(rounds::Event::Beat(_)) => {
                    self.tug = [1.0; 2];
                    self.sound.hit(sound::Hit::Beat { go: false });
                }
                Happened::Match(rounds::Event::Go) => {
                    self.tug = [1.0; 2];
                    self.sound.hit(sound::Hit::Beat { go: true });
                }
                Happened::Match(rounds::Event::Point(Outcome::Seat(s))) => {
                    let s = s.min(1);
                    self.cheer[s] = 1.0;
                    self.cheer[1 - s] = -1.0;
                    self.joy[s] = t;
                    self.sad[1 - s] = t;
                }
                Happened::Match(rounds::Event::Won(_)) => self.sound.hit(sound::Hit::Won),
                Happened::Match(_) => {}
                Happened::Cross => self.sound.hit(sound::Hit::Cross),
                Happened::Cut(i) => {
                    if let Some(at) = self.g.sky.last_cut {
                        self.puff = Some((at, t, i));
                    }
                    self.sound.hit(sound::Hit::Snap);
                    self.sound.hit(sound::Hit::Shout {
                        near: if self.g.m.playing() { 1.0 } else { 0.4 },
                    });
                    ctx.haptic();
                }
            }
        }
    }

    fn listen(&mut self, dt: f64) {
        let ears = &self.sound.ears;
        for i in 0..2 {
            let l = self.g.sky.k[i].line.length();
            let feed = if self.g.sky.k[i].free.is_some() {
                0.0
            } else {
                (l - self.lengths[i]) / dt.max(1e-3)
            };
            self.lengths[i] = l;
            self.spool[i] =
                (self.spool[i] + feed.clamp(-2000.0, 2000.0) * dt / 9.0) % std::f64::consts::TAU;
            ears.feed[i].set(feed.clamp(-2000.0, 2000.0) as f32);
        }
        let crossed = self.g.sky.crossed();
        let rub = if crossed {
            self.g.sky.k[0].line.slip + self.g.sky.k[1].line.slip
        } else {
            0.0
        };
        ears.rub.set(rub as f32);
        let worn = self.g.sky.k[0].line.here().max(self.g.sky.k[1].line.here());
        ears.worn.set(if crossed { worn } else { 0.0 });
        ears.wind.set(self.g.sky.wind as f32);
        ears.heat.set(if self.g.m.playing() { 1.0 } else { 0.4 });
    }

    /// What the next drawing shows.
    fn pose_now(&self) -> Drawing {
        let w = self.world();
        let mut d = Drawing {
            t: self.t,
            crossing: self.g.sky.crossing,
            calm: self.calm,
            ..Default::default()
        };
        for i in 0..2 {
            let k = &self.g.sky.k[i];
            d.kites[i] = KitePose {
                p: k.p,
                nose: k.nose,
                free: k.free.is_some(),
                age: k.free.unwrap_or(0.0),
            };
            d.lines[i] = k.line.pts;
            d.dropped[i] = k.dropped;
            d.worn[i] = k.line.here();
            let champion = matches!(
                self.g.m.stage(),
                Stage::Won { outcome: Outcome::Seat(s), .. } if s == i
            );
            let beaten = matches!(
                self.g.m.stage(),
                Stage::Won { outcome: Outcome::Seat(s), .. } if s != i
            );
            let gloom =
                (beaten || self.cheer[i] < 0.0).then(|| (self.t - self.sad[i]).clamp(0.0, 600.0));
            let joy = match self.g.m.stage() {
                Stage::Won { for_s, .. } if champion => for_s,
                _ => (self.t - self.joy[i]).min(600.0),
            };
            d.fliers[i] = Flier {
                hand: w.hand(i),
                tug: self.tug[i],
                cheer: self.cheer[i],
                held: self.g.fingers[i].is_some(),
                spool: self.spool[i],
                joy,
                champion,
                gloom,
            };
            d.filled[i] = (self.t - self.joy[i]).min(9.0);
            d.grips[i] = self.g.fingers[i].map(|f| self.g.seats.seat(0).to_local(f.at));
            d.cue[i] = self.cue[i];
            let seat = self.g.seats.seat(i);
            let marks = rounds::tally(
                seat,
                self.g.m.scores().get(i).copied().unwrap_or(0),
                self.g.m.rules().first_to,
                w.deep * 0.072,
                cel::TALLY,
            );
            // along the parapet to the player's left, clear of the flier, the spool and both corners
            let shift = if i == 0 { -0.235 } else { 0.235 } * w.across;
            let s0 = self.g.seats.seat(0);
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
        } = self.g.m.stage()
        {
            d.party = Some((s.min(1), for_s));
        }
        d
    }

    /// Each half asks to be held while no thumb is on it (and not while a result stands).
    fn ask(&mut self, t: f64, dt: f64) {
        let standing = matches!(self.g.m.stage(), Stage::Point { .. } | Stage::Won { .. });
        for i in 0..2 {
            let want = self.g.fingers[i].is_none() && t - self.g.touched[i] > 1.0 && !standing;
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
        // it opens with the two kites already at it
        let g = Game::new([size[0] as f64 / ppp, size[1] as f64 / ppp]);
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "kites camera", CAMERA, &sheet.view);
        Ok(Kites {
            g,
            tug: [0.0; 2],
            cheer: [0.0; 2],
            lengths: [0.0; 2],
            spool: [0.0; 2],
            calm: 0.0,
            puff: None,
            joy: [f64::NEG_INFINITY; 2],
            sad: [f64::NEG_INFINITY; 2],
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
        self.g.pointer(e);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.g.update(t, dt);
        self.on_game(ctx, t);
        self.listen(dt);
        self.ask(t, dt);
        for i in 0..2 {
            self.tug[i] = (self.tug[i] - dt * 4.0).max(0.0);
        }
        let still = if self.g.sky.on[2] { -1.0 } else { 1.0 };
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
        Some(self.g.m.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(m) = Match::restored(saved) {
            if m.players() == 2 {
                self.g.m = m;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for i in 0..2 {
            out.push((format!("kite{i}"), self.screen(self.g.sky.k[i].p)));
            out.push((format!("half{i}"), self.g.seats.seat(i).middle()));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let mut strokes = Vec::new();
        for i in 0..2 {
            let s = self.g.seats.seat(i);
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
        toy_kit::switches::Switch::all(&sky::RULES, &self.g.sky.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.g.sky.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Kites);
