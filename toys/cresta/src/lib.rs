//! The Cresta Run (a working title): head first down St Moritz's natural ice run, on a skeleton toboggan,
//! seen from just behind the rider. Rolling the phone leans the rider, and steers; pulling its top back
//! drags the rakes on the boots, and slows a little. Each bend's bank carries the rider up its side as
//! high as the speed needs; too fast into Shuttlecock and the rider flies over its lip into the hay
//! (`run.rs`). A round is one run, from Top to the finish, under a minute for a good one; pass the phone
//! and the next round is the next player's, each told by the colour of their toboggan's sand, and each
//! round's time stays on the board at the finish (`game.rs`, `board.rs`). Left alone, a rider who knows
//! the run rides it.
//!
//! It is drawn as Gisèle and Nag Ansorge made their sand films near Lausanne: black quartz sand on a lit
//! sheet of glass, moved with a brush between exposures, tinted sand for colour. Each frame is a new
//! drawing (`scene.rs`, `figure.rs`) laid as the light through the sand, then shot through it grain by
//! grain (`camera.wgsl`), twenty-four exposures a second. The sound is a radio's sound illustration of
//! the run, on tape (`sound.rs`).

pub mod board;
pub mod eye;
pub mod figure;
pub mod game;
pub mod run;
pub mod scene;
pub mod sound;
mod words;

use game::{Game, Input, Stage, TINTS};
use run::{Course, RUNUP};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is: the Cresta Run, from St Moritz down to Cresta (lon, lat).
pub const PLACE: (f64, f64) = (9.8505, 46.5004);

/// Exposures a second: the film shot on ones.
const EXPOSURES: f64 = 24.0;
/// The drawing's sheet against the screen (the sand's grain is the camera's, at the screen's own size).
const SHEET: f64 = 0.5;
/// The pilot's toboggan: plain dark sand.
const PLAIN: [f32; 3] = [0.42, 0.4, 0.38];

pub struct Cresta {
    course: Course,
    scenery: scene::Scenery,
    game: Game,
    spray: figure::Spray,
    painter: Painter,
    sheet: Layer,
    print: Layer,
    camera: Backdrop,
    ears: Arc<sound::Ears>,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    /// the exposure drawn last
    drawn: Option<i64>,
    still: bool,
    /// a finger: its id, where it came down and where it is (points)
    finger: Option<(u64, [f64; 2], [f64; 2])>,
    touched: bool,
    /// the camera as the rider flew out (it stays there)
    out_eye: Option<eye::Eye>,
    /// the figures of the newest mark written so far, and the run-up's footsteps
    written: usize,
    steps: i64,
    /// the round just begun came from the board (its first moments sweep the board away)
    from_board: bool,
    last_stage: Stage,
    /// the frame's step, for the spray thrown as the rider is drawn
    dt: f64,
}

impl Cresta {
    fn sheet_size(&self) -> [f64; 2] {
        [
            (self.size[0] as f64 * SHEET).max(1.0),
            (self.size[1] as f64 * SHEET).max(1.0),
        ]
    }

    fn tint(&self) -> [f32; 3] {
        self.game
            .player
            .map_or(PLAIN, |p| TINTS[p as usize % TINTS.len()])
    }

    /// The other rounds' lines to show scored in the ice (the last three), with their tints.
    fn lines(game: &Game) -> Vec<(&[f32], [f32; 3])> {
        game.marks
            .iter()
            .rev()
            .take(3)
            .map(|m| (m.line.as_slice(), TINTS[m.player as usize % TINTS.len()]))
            .collect()
    }

    /// Paints the ride (or the flight out) onto the sheet; the eye it drew from.
    fn paint_ride(&mut self) -> eye::Eye {
        let size = self.sheet_size();
        let r = &self.game.ride;
        let eye = match (r.out, self.out_eye) {
            (Some(_), Some(e)) => e,
            _ => scene::ride_eye(&self.course, r, size),
        };
        let lines = Self::lines(&self.game);
        let from = scene::from(r);
        let sz = [size[0] as f32, size[1] as f32];
        self.scenery
            .draw(&mut self.painter, &self.course, &eye, from, &lines, sz);
        let tint = self.tint();
        let r = &self.game.ride;
        match r.out {
            Some(o) => figure::flown(
                &mut self.painter,
                &eye,
                &self.course,
                o,
                tint,
                &mut self.spray,
            ),
            None => figure::rider(
                &mut self.painter,
                &eye,
                &self.course,
                r,
                tint,
                self.t,
                &mut self.spray,
                self.dt,
            ),
        }
        self.spray.draw(&mut self.painter, &eye);
        eye
    }

    /// The exposure: the drawing laid on the sheet, then the camera's shot of it through the sand.
    fn expose(&mut self, ctx: &mut Ctx, e: i64) {
        let size = self.sheet_size();
        let sz = [size[0] as f32, size[1] as f32];
        let mut vp = [sz[0] * 0.5, -sz[1]];
        let mut horizon = sz[1] * 4.0;
        let board = match self.game.stage {
            Stage::Board(b) => Some(b),
            _ => None,
        };
        if board.is_none_or(|b| b < 0.6) {
            let eye = self.paint_ride();
            vp = eye.vanishing();
            horizon = vp[1];
            if let Some(b) = board {
                board::sweep(&mut self.painter, sz, (b / 0.6) as f32);
            } else if self.from_board && self.game.ride.age < 0.5 {
                board::sweep(
                    &mut self.painter,
                    sz,
                    1.0 - (self.game.ride.age / 0.5) as f32,
                );
            }
        } else if let Some(b) = board {
            let rows = self
                .game
                .board()
                .map(|(runs, best, out)| board::Row { runs, best, out });
            let fresh = self
                .game
                .fresh
                .and_then(|i| self.game.marks.get(i))
                .map(|m| m.player as usize);
            board::draw(
                &mut self.painter,
                sz,
                &rows,
                fresh,
                self.game.next as usize,
                b,
            );
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([1.0, 1.0, 1.0, 1.0]),
        );
        let k = (1.0 / SHEET) as f32;
        let flicker = if self.still {
            1.0
        } else {
            1.0 + 0.03 * ((e as f32 * 12.9898).sin() * 43758.547).fract() - 0.015
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                vp[0] * k,
                vp[1] * k,
                (e % 9973) as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                horizon * k,
                flicker,
                // CRESTA_RAW=1: the drawing as laid on the table, before the camera (to check the drawing alone)
                if std::env::var("CRESTA_RAW").is_ok() {
                    1.0
                } else {
                    0.0
                },
            ],
        };
        self.camera
            .render(&ctx.gpu, &mut enc, &self.print.view, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The sound's ears and the phone's haptics, from this frame's ride.
    fn hear(&mut self, ctx: &mut Ctx, ev: run::Events) {
        let r = &self.game.ride;
        let e = &self.ears;
        let riding = matches!(self.game.stage, Stage::Ride | Stage::After(_)) && r.out.is_none();
        e.speed.set(if riding && r.age > RUNUP {
            r.v as f32
        } else {
            0.0
        });
        e.rake.set(r.hands.rake as f32);
        e.wall.set(r.tilt.abs() as f32);
        e.air.set(if r.air > 0.0 { 1.0 } else { 0.0 });
        e.lean.set(r.hands.lean as f32);
        if ev.bang > 0.0 {
            e.bang.add(ev.bang as f32);
            ctx.feel(if ev.bang > 1.5 {
                Haptic::Firm
            } else {
                Haptic::Tick
            });
        }
        if ev.landed {
            e.landed.add(1.0);
            ctx.feel(Haptic::Soft);
        }
        if ev.out {
            e.out.add(1.0);
            self.out_eye = Some(scene::out_eye(&self.course, r.s, self.sheet_size()));
        }
        if ev.finished {
            ctx.feel(Haptic::Firm);
        }
        if let Some(o) = r.out {
            if o.0 >= 0.8 && o.0 - self.dt < 0.8 {
                e.hay.add(1.0);
                ctx.feel(Haptic::Thud);
            }
        }
        // the run-up: footsteps, then the dive
        if matches!(self.game.stage, Stage::Ride) && r.age < RUNUP + 0.1 {
            let step = (r.age * 5.5) as i64;
            if r.age < RUNUP - 0.3 && step != self.steps {
                e.step.add(1.0);
            }
            if r.age >= RUNUP - 0.15 && self.steps < 1000 {
                e.dive.add(1.0);
                self.steps = 1000;
            } else if self.steps < 1000 {
                self.steps = step;
            }
        }
        self.write_sounds();
    }

    /// The board's brush: a glass struck for each figure as it's written, a knock for a shuttlecock.
    fn write_sounds(&mut self) {
        let Stage::Board(b) = self.game.stage else {
            self.ears.brush.set(0.0);
            self.written = 0;
            return;
        };
        let Some(m) = self.game.fresh.and_then(|i| self.game.marks.get(i)) else {
            self.ears.brush.set(0.0);
            return;
        };
        let text = m.time.map(|t| format!("{t:.2}")).unwrap_or_default();
        let done = ((b - 0.6) / 1.4).clamp(0.0, 1.0);
        let n = text.chars().count();
        let shown = (done * n as f64).ceil() as usize;
        self.ears
            .brush
            .set(if done > 0.0 && done < 1.0 { 1.0 } else { 0.0 });
        while self.written < shown.min(n) {
            if let Some(d) = text.chars().nth(self.written).and_then(|c| c.to_digit(10)) {
                self.ears.figure.add(d as f32 + 1.0);
            }
            self.written += 1;
        }
        if m.time.is_none() && b > 0.7 && self.written == 0 {
            self.ears.knock.add(1.0);
            self.written = 1;
        }
    }
}

impl Toy for Cresta {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(
            &ctx.gpu,
            [
                ((size[0] as f64 * SHEET) as u32).max(1),
                ((size[1] as f64 * SHEET) as u32).max(1),
            ],
        );
        let print = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(
            &ctx.gpu,
            "cresta camera",
            include_str!("camera.wgsl"),
            &sheet.view,
        );
        Ok(Cresta {
            course: Course::new(),
            scenery: scene::Scenery::new(),
            game: Game::new(),
            spray: figure::Spray::new(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            print,
            camera,
            ears: Arc::new(sound::Ears::default()),
            size,
            ppp: ctx.ppp,
            t: 0.0,
            drawn: None,
            still: ctx.reduce_motion,
            finger: None,
            touched: false,
            out_eye: None,
            written: 0,
            steps: -1,
            from_board: false,
            last_stage: Stage::Ride,
            dt: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn senses(&self) -> toy_kit::Senses {
        // the phone's tilt leans the rider and pulls the rakes; a shake is the kit's own
        toy_kit::Senses {
            shake: true,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        if size == self.size {
            return;
        }
        self.size = size;
        self.sheet = Layer::new(
            &ctx.gpu,
            [
                ((size[0] as f64 * SHEET) as u32).max(1),
                ((size[1] as f64 * SHEET) as u32).max(1),
            ],
        );
        self.print = Layer::new(&ctx.gpu, size);
        self.camera = Backdrop::textured(
            &ctx.gpu,
            "cresta camera",
            include_str!("camera.wgsl"),
            &self.sheet.view,
        );
        self.out_eye = None;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some((e.id, p, p));
                    self.touched = true;
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.0 == e.id) {
                    f.2 = p;
                }
            }
            _ => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.dt = dt.clamp(0.0, 0.1);
        let input = Input {
            gravity: ctx
                .sensors
                .gravity
                .filter(|g| g.iter().all(|v| v.is_finite())),
            drag: self.finger.map(|f| [f.2[0] - f.1[0], f.2[1] - f.1[1]]),
            touched: std::mem::take(&mut self.touched),
        };
        let was = self.game.stage;
        let ev = self.game.update(&self.course, &input, self.dt);
        let now = self.game.stage;
        if matches!(now, Stage::Ride) && !matches!(was, Stage::Ride) {
            self.from_board = matches!(was, Stage::Board(_));
            self.out_eye = None;
            self.spray.clear();
            self.steps = -1;
        }
        if matches!(now, Stage::Ride) && self.game.ride.age < self.dt * 1.5 {
            // a round begun over the toy's own (a lean in the attract ride)
            self.out_eye = None;
            self.steps = -1;
        }
        self.last_stage = now;
        self.spray.step(self.dt);
        self.hear(ctx, ev);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let e = (self.t * EXPOSURES).floor() as i64;
        if self.drawn != Some(e) {
            self.expose(ctx, e);
            self.drawn = Some(e);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.print.composite(&mut enc, target);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(self.game.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.game.restore(saved);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ];
        let c = [s[0] * 0.5, s[1] * 0.62];
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::drag(0.3, 1.1, c, [c[0] - 70.0, c[1]]),
                info::Stroke::drag(1.8, 1.1, c, [c[0], c[1] + 70.0]),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(&words::RULES, ""))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::STYLE)
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&run::RULES, &self.course.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.course.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Cresta);
