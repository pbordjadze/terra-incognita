//! The Cresta Run (a working title): head first down St Moritz's natural ice run, on a skeleton toboggan,
//! seen from just behind the rider. Rolling the phone leans the rider, and steers; pulling its top back
//! drags the rakes on the boots, and slows a little. Each bend's bank carries the rider up its side as
//! high as the speed needs; too fast into Shuttlecock and the rider flies over its lip into the hay
//! (`run.rs`). A round is one run, from Junction to the finish, about forty seconds for a good one;
//! pass the phone and the next round is the next player's, each told by the colour of their toboggan's
//! sand, and each round's time stays on the board at the finish (`game.rs`, `board.rs`). Left alone, a
//! rider who knows the run rides it.
//!
//! It is drawn as Gisèle and Nag Ansorge made their sand films near Lausanne: black quartz sand on a lit
//! sheet of glass, moved with a brush between exposures, tinted sand for colour. Each frame is a new
//! drawing (`scene.rs`, `figure.rs`) laid as the light through the sand, then shot through it grain by
//! grain (`camera.wgsl`), twenty-four exposures a second. The sound is a radio's sound illustration of
//! the run, on tape (`sound.rs`).

pub mod board;
mod crowd;
pub mod eye;
pub mod figure;
pub mod game;
pub mod places;
pub mod run;
pub mod scene;
pub mod sound;
mod words;

use game::{Finger, Game, Input, Stage, TINTS};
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
const PLAIN: [f32; 3] = [0.62, 0.52, 0.42];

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
    /// a finger came down since the last update: where (points)
    touched: Option<[f64; 2]>,
    /// the camera as the rider flew out, and where it turns to (it stays there)
    out_from: Option<eye::Eye>,
    out_eye: Option<eye::Eye>,
    /// the eye of the exposure before (the brush's trails), and the pole passed last
    was: Option<eye::Eye>,
    poles: i64,
    /// the figures of the newest mark written so far, and the run-up's footsteps
    written: usize,
    steps: i64,
    /// the round just begun came from the board (its first moments sweep the board away)
    from_board: bool,
    last_stage: Stage,
    /// the frame's step, for the spray thrown as the rider is drawn
    dt: f64,
    /// the watchers' waving felt once; the board's best chord struck once
    warned: bool,
    chorded: bool,
}

impl Cresta {
    fn sheet_size(&self) -> [f64; 2] {
        [
            (self.size[0] as f64 * SHEET).max(1.0),
            (self.size[1] as f64 * SHEET).max(1.0),
        ]
    }

    /// A point's side of the screen: -1 its left edge, 1 its right (x in points).
    fn side(&self, x: f64) -> f64 {
        let half = (self.size[0] as f64 / self.ppp * 0.5).max(1.0);
        ((x - half) / half).clamp(-1.0, 1.0)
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

    /// How the watchers stand and what the finish's board shows, from this frame's ride.
    fn mood(&self) -> places::Mood {
        let r = &self.game.ride;
        let cock = r.out.map_or(0.0, |o| {
            ((figure::slowed(o.0) - 2.4) / 0.4).clamp(0.0, 1.0) as f32
        });
        places::Mood {
            warn: self.game.warn,
            cock,
            finish: if r.time.is_some() {
                (r.after / 0.4).clamp(0.0, 1.0) as f32
            } else {
                0.0
            },
            rider: r.s,
            t: self.t,
            time: r
                .time
                .map(|t| (t, ((r.after - 0.3) / 1.4).clamp(0.0, 1.0) as f32)),
        }
    }

    /// Paints the ride (or the flight out) onto the sheet; the eye it drew from.
    fn paint_ride(&mut self) -> eye::Eye {
        let size = self.sheet_size();
        let r = &self.game.ride;
        let eye = match (r.out, self.out_from, self.out_eye) {
            (Some(o), Some(a), Some(b)) => {
                // the camera turns from the run to the hay as the rider flies
                let k = (o.0 / 1.4).clamp(0.0, 1.0);
                eye::Eye::between(&a, &b, k * k * (3.0 - 2.0 * k))
            }
            _ => scene::ride_eye(&self.course, r, size),
        };
        let lines = Self::lines(&self.game);
        let from = scene::from(r);
        let sz = [size[0] as f32, size[1] as f32];
        let was = self.was.take();
        let view = places::View {
            eye: &eye,
            was: was.as_ref(),
            mood: self.mood(),
        };
        self.scenery
            .draw(&mut self.painter, &self.course, &view, from, &lines, sz);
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
        self.was = Some(eye);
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
            let head = self.fresh_mark();
            let waiting = board::Waiting {
                player: self.game.next as usize,
                hands: self.game.hands,
            };
            board::draw(&mut self.painter, sz, &rows, head, waiting, b);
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
        // CRESTA_RAW=1: the drawing as laid on the table, before the camera (to check the drawing alone)
        let raw = if std::env::var("CRESTA_RAW").is_ok() {
            2.0
        } else {
            0.0
        };
        let r = &self.game.ride;
        let speed = if board.is_none() && r.out.is_none() {
            (r.v / 32.0).clamp(0.0, 1.0) as f32
        } else {
            0.0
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
                if self.still { 1.0 } else { 0.0 } + raw,
                horizon * k,
                flicker,
                speed,
            ],
        };
        self.camera
            .render(&ctx.gpu, &mut enc, &self.print.view, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The round just kept, for the board's head: its time (None: out at Shuttlecock) and whether it is
    /// the best on the board.
    fn fresh_mark(&self) -> Option<board::Fresh> {
        let m = self.game.fresh.and_then(|i| self.game.marks.get(i))?;
        let best = m.time.is_some_and(|t| {
            self.game
                .marks
                .iter()
                .filter_map(|o| o.time)
                .all(|o| t <= o)
        });
        Some(board::Fresh {
            player: m.player as usize,
            time: m.time,
            best: best && self.game.marks.len() > 1,
        })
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
        self.hear_watchers(ctx, riding);
        let r = &self.game.ride;
        let e = &self.ears;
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
            let size = self.sheet_size();
            self.out_from = Some(scene::ride_eye(&self.course, r, size));
            self.out_eye = Some(scene::out_eye(&self.course, r.s, size));
        }
        if ev.finished {
            ctx.feel(Haptic::Firm);
        }
        if let Some(o) = r.out {
            if o.0 >= figure::LANDS && o.0 - self.dt < figure::LANDS {
                e.hay.add(1.0);
                ctx.feel(Haptic::Thud);
            }
        }
        self.hear_runup();
        self.write_sounds();
    }

    /// The watchers: near a crowd, the run's watchers murmur; waving the rider down, they call out (and
    /// the phone ticks once); cheering, they clap. And each pole passed close by, the air it cuts.
    fn hear_watchers(&mut self, ctx: &mut Ctx, riding: bool) {
        let r = &self.game.ride;
        let e = &self.ears;
        let crowd = [
            run::JUNCTION,
            run::CORNERS[run::SHUTTLECOCK].1 + 40.0,
            run::CORNERS[6].1,
            run::LENGTH + 4.0,
        ]
        .iter()
        .map(|c| 1.0 - ((r.s - c).abs() / 90.0).min(1.0))
        .fold(0.0f64, f64::max);
        let mood = self.mood();
        e.crowd
            .set(if riding || r.out.is_some() || r.time.is_some() {
                crowd as f32
            } else {
                0.0
            });
        e.warn.set(mood.warn);
        e.cheer
            .set(mood.cock.max(mood.finish) * (1.0 - (r.after as f32 - 4.0).max(0.0)));
        if mood.warn > 0.5 && !self.warned {
            self.warned = true;
            ctx.feel(Haptic::Tick);
        } else if mood.warn < 0.1 {
            self.warned = false;
        }
        // a pole passed, close by on either side: the air it cuts
        let pole = (r.s / places::POLES).floor() as i64;
        if riding && pole != self.poles && r.v > 6.0 && r.age > RUNUP {
            e.pass.add((r.v / 30.0) as f32);
        }
        self.poles = pole;
    }

    /// The run-up: footsteps, then the dive.
    fn hear_runup(&mut self) {
        let r = &self.game.ride;
        let e = &self.ears;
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
    }

    /// The board's brush: a glass struck for each figure as it's written, a knock for a shuttlecock.
    fn write_sounds(&mut self) {
        let Stage::Board(b) = self.game.stage else {
            self.ears.brush.set(0.0);
            self.written = 0;
            self.chorded = false;
            return;
        };
        if !self.chorded && b >= 2.1 && self.fresh_mark().is_some_and(|f| f.best) {
            self.chorded = true;
            self.ears.chord.add(1.0);
        }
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
            touched: None,
            out_from: None,
            out_eye: None,
            was: None,
            poles: 0,
            written: 0,
            steps: -1,
            from_board: false,
            last_stage: Stage::Ride,
            dt: 0.0,
            warned: false,
            chorded: false,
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
        self.out_from = None;
        self.was = None;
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
                    self.touched = Some(p);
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
            finger: self.finger.map(|f| Finger {
                side: self.side(f.2[0]),
                pull: f.2[1] - f.1[1],
            }),
            touched: self.touched.take().map(|p| self.side(p[0])),
        };
        if let Some(side) = input.touched {
            // a touch answers at once: the knives carve toward the side touched (a tick in the hand)
            self.ears.carve.add(side.abs().max(0.3) as f32);
            self.ears.carve_side.set(game::side_lean(side) as f32);
            ctx.feel(Haptic::Tick);
        }
        let was = self.game.stage;
        let ev = self.game.update(&self.course, &input, self.dt);
        let now = self.game.stage;
        if matches!(now, Stage::Ride) && !matches!(was, Stage::Ride) {
            self.from_board = matches!(was, Stage::Board(_));
            self.out_eye = None;
            self.out_from = None;
            self.was = None;
            self.spray.clear();
            self.steps = -1;
        }
        if matches!(now, Stage::Ride) && self.game.ride.age < self.dt * 1.5 {
            // a round begun over the toy's own (a lean in the attract ride)
            self.out_eye = None;
            self.out_from = None;
            self.was = None;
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
                info::Stroke::hold(0.3, 1.0, [s[0] * 0.18, c[1]]),
                info::Stroke::hold(1.6, 1.0, [s[0] * 0.82, c[1]]),
                info::Stroke::hold(2.9, 1.0, c),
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
