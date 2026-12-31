//! Castells (a working title): a human tower at the Concurs de castells in Tarragona's old bullring, the
//! Tarraco Arena Plaça, for as many fingers as the table has. The colla's pinya gathers round the baixos;
//! the levels climb one by one up the outside to the toc de castells; the child at the top raises a hand
//! (carregat) and the tower must come down whole (descarregat). Every finger on the glass is a pair of
//! hands in the pinya at its own side: more of them and the colla dares a taller tower (a folre at eight,
//! manilles at ten); they brace hardest where the tower leans toward them, a finger put down pushes it
//! back from that side, and one lifted lets it lurch. Too far and it comes apart, and the pinya catches
//! everyone (`tower.rs`). Alone, the colla's own pinya holds a tower of six or seven, and it plays itself.
//!
//! The rounds and the score are in `game.rs`: each seat a colla of its own in the one pinya, a tower won by
//! the seat whose hands held it where it leaned, the enxaneta's raised hand in its dye; first to three
//! towers wins the night. It is made as Segundo de Chomón made his trick films for Pathé: jointed dolls set in a pose
//! by hand and shot one turn of the crank at a time against a painted flat, on orthochromatic film, the
//! print tinted in a dye bath (`dolls.rs`, `scene.rs`, `camera.wgsl`). The sound is the gralles and the
//! timbal and the plaza on a Pathé disc (`music.rs`, `sound.rs`).

pub mod dolls;
pub mod game;
pub mod marks;
pub mod music;
pub mod scene;
pub mod sound;
pub mod tower;

use dolls::{Doll, Pen, View};
use game::{Game, Rng};
use marks::Finger;
use music::{Part, Toc};
use sound::{Hit, Sound};
use tower::{Castell, Event, Stage};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::rounds::Event as RoundEvent;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Tarraco Arena Plaça, Tarragona (lon, lat).
pub const PLACE: (f64, f64) = (1.2453, 41.1144);

/// Exposures a second: the crank turned for each (and the frame held between them).
const EXPOSURES: f64 = 16.0;
/// Exposures a pose is held: the animator moves the dolls on every second turn of the crank.
const HOLD: f64 = 2.0;

pub struct Castells {
    tower: Castell,
    /// the tower as last posed: what the camera sees, changed only every `HOLD` exposures
    posed: Castell,
    pose: i64,
    game: Game,
    fingers: Vec<Finger>,
    /// the iris: its radius and its centre's height (px)
    iris: [f64; 2],
    toc: Toc,
    sound: Sound,
    crowd: Vec<scene::Member>,
    dolls: Vec<Doll>,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    drawn: Option<i64>,
    exposure: i64,
    stage: Stage,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the camera's pixels a metre, easing to fit each round's tower
    zoom: f64,
    /// this tower is decided (the hand went up, or it fell before): it scores once
    scored: bool,
    /// the round's pause is over but the tower is still coming down: the next pinya forms once it is down
    next: bool,
    /// a finger has come down since the toy opened: the chalk hand that shows where stops
    touched: bool,
    /// the side (−1 left, 1 right) the chalk hand shows: where the tower last leaned far enough to see
    hint: f64,
    /// `CASTELLS_TRACE` set: each step's tower and score on stderr, for `tools/toys/castells/table_plan.py`
    trace: bool,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Castells {
    /// Pixels a metre that fit this round's tower, its raised hand under the top of the screen.
    fn fit(&self) -> f64 {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let ground = h * 0.8;
        let top = scene::feet(&self.tower, self.tower.plan.levels) + 1.5;
        ((ground - 0.06 * h) / top).min(w / 4.6).max(1.0)
    }

    fn view(&self) -> View {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let ground = h * 0.8;
        let s = if self.zoom > 0.0 {
            self.zoom
        } else {
            self.fit()
        };
        View {
            s,
            origin: [w * 0.5, ground],
            ppp: self.ppp,
            size: [w, h],
        }
    }

    fn x_of(&self, e: &PointerEvent) -> f64 {
        self.view().world_x(e.x * self.ppp)
    }

    /// A place in the pinya on screen (points): `u` across from −1 (left) to 1.
    fn pinya_pt(&self, u: f64) -> [f64; 2] {
        let v = self.view();
        let q = v.px([u * self.tower.reach * 0.8, 1.2], 1.5);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let v = self.view();
        let mut dolls = std::mem::take(&mut self.dolls);
        dolls.clear();
        let c = &self.posed;
        let split = self.crowd.partition_point(|m| m.z < 0.0);
        let half = v.size[0] * 0.5 / v.s + 0.6;
        for m in self.crowd[..split].iter().filter(|m| m.x.abs() < half) {
            dolls.push(scene::member(c, m, self.t));
        }
        scene::rings(c, &mut dolls, false);
        scene::tower(c, &mut dolls);
        scene::rings(c, &mut dolls, true);
        // the folre's and the pinya's near ones stand in front of the tower's foot
        let mut near: Vec<Doll> = Vec::new();
        for m in self.crowd[split..].iter().filter(|m| m.x.abs() < half) {
            near.push(scene::member(c, m, self.t));
        }
        for j in &c.joiners {
            near.push(scene::joiner(c, j));
        }
        near.sort_by(|a, b| a.z.total_cmp(&b.z));
        dolls.extend(near);
        scene::bodies(c, &mut dolls);
        let hint_at = self.pinya_pt(0.78 * self.hint);
        let seed = if self.still { 7 } else { d as u64 };
        let mut reg = [[0.0; 2]; 6];
        let mut r = Rng::new(seed ^ 0x57E2);
        let off = if self.still { 0.0 } else { 1.6 * self.ppp };
        for o in reg.iter_mut() {
            *o = [off * r.signed(), off * r.signed()];
        }
        let mut pen = Pen {
            p: &mut self.painter,
            v,
            rng: Rng::new(seed ^ 0xC457),
            miss: if self.still { 0.0 } else { 0.012 },
            strip: v.size[1],
            reg,
            dye_alpha: 0.92,
        };
        let won = self.game.won_for();
        if let Some((w, for_s)) = won {
            // the night won: the print stencilled in the winner's dye, coming in, then going as it ends;
            // under the dolls' own dyes, so the others' colours still show, faintly
            let k = (for_s / 0.8).min(1.0) * ((game::WON - for_s) / 0.8).clamp(0.0, 1.0);
            pen.wash(w as u8, 0.8 * k, v.size);
        }
        scene::shadow(&mut pen, scene::OUTER);
        for doll in &dolls {
            pen.dye_alpha = match (won, doll.dye) {
                (Some((w, _)), Some(k)) if k as usize != w => 0.6,
                _ => 0.92,
            };
            pen.doll(doll);
        }
        pen.dye_alpha = 0.92;
        self.dolls = dolls;
        let big = v.size[0].min(v.size[1]) / self.ppp >= 700.0;
        if !self.touched && self.t < HINT {
            // the very start: a chalk hand on the side the tower leans, where a finger goes
            let o = (self.tower.over_by() / tower::SAVE).min(1.0);
            let fade = ((HINT - self.t) / 1.5).clamp(0.0, 1.0) * (self.t / 0.8).min(1.0);
            marks::hint(
                &mut pen,
                hint_at,
                self.t,
                self.ppp,
                (0.55 + 0.45 * o) * fade,
                self.still,
            );
        }
        marks::rings(&mut pen, &self.fingers, &self.game, self.t, self.ppp, big);
        marks::rows(&mut pen, &self.game, self.t, self.ppp, big);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// What the tower did this step, for the music, the crowd, the hands and the rounds.
    fn hear(&mut self, ctx: &mut Ctx, t: f64) {
        let events = std::mem::take(&mut self.tower.events);
        for e in &events {
            match *e {
                Event::Formed(_) => {
                    self.toc.set(Part::Loading, t, &self.sound);
                }
                Event::Climbed(l) if l + 1 == self.tower.plan.levels => {
                    // the enxaneta starts over the top: the call to attention
                    self.toc.set(Part::Trill, t, &self.sound);
                }
                Event::Climbed(_) | Event::Left(_) => {}
                Event::Step(v, _) => self.sound.hit(Hit::Step {
                    vel: v as f32 * 0.6,
                }),
                Event::Aleta => {
                    // the hand is up: the tower is decided, the crown's casteller struck into its row now
                    self.toc.set(Part::Aleta, t, &self.sound);
                    self.sound.hit(Hit::Voice { kind: 1, vel: 0.8 });
                    if !self.scored {
                        self.scored = true;
                        let o = game::Outcome::Carregat(self.tower.plan.levels);
                        self.game.point(o, self.tower.crown, t);
                        if self.tower.crown.is_some() {
                            self.sound.hit(Hit::Clap { secs: 4.0 });
                        }
                    }
                    if self.game.winner().is_some() {
                        // the night won: a longer roar and the clapping going on
                        self.sound.hit(Hit::Voice { kind: 1, vel: 1.0 });
                        self.sound.hit(Hit::Clap { secs: 8.0 });
                    }
                    ctx.feel(Haptic::Firm);
                }
                Event::Down => {
                    // down whole: the plaza's cheer, the clapping, the gralles' sortida
                    self.toc.set(Part::Sortida, t, &self.sound);
                    self.sound.hit(Hit::Voice { kind: 1, vel: 1.0 });
                    self.sound.hit(Hit::Clap { secs: 3.0 });
                    ctx.feel(Haptic::Firm);
                }
                Event::Fell { .. } => {
                    self.toc.set(Part::Quiet, t, &self.sound);
                    // the plaza's gasp as it goes, then the bodies landing, then a hush: no cheering
                    self.sound.hit(Hit::Voice { kind: 2, vel: 1.0 });
                    self.sound.hit(Hit::Thud { vel: 1.0 });
                    if let Some(o) = self.tower.over().filter(|_| !self.scored) {
                        self.scored = true;
                        self.game.point(o, None, t);
                    }
                    ctx.feel(Haptic::Thud);
                }
                Event::Wobble(v) => self.sound.hit(Hit::Voice {
                    kind: 0,
                    vel: v as f32 * 0.8,
                }),
                Event::Join(_) => self.sound.hit(Hit::Slap { vel: 0.9 }),
                Event::Leave(_) => self.sound.hit(Hit::Scuff { vel: 0.7 }),
            }
        }
        self.tower.events = events;
        self.tower.events.clear();
    }

    /// The match after the tower's step: the night's tableau, and the next pinya once the last tower is down.
    fn run_rounds(&mut self, t: f64) {
        self.game.update(t);
        let fete = self.game.winner().map(|w| w as u8);
        if fete.is_some() && self.tower.fete.is_none() {
            // the night won: its last tower raised again for the photograph, the winner's colours on top
            self.tower.raise(fete);
            self.posed.clone_from(&self.tower);
        }
        // the night's tableau gives way to the next night's first pinya at once
        let ended = self.tower.fete.is_some() && fete.is_none();
        self.tower.fete = fete;
        self.tower.spans = self.game.spans(self.size_pt()[0]);
        for e in self.game.take_events() {
            if e == RoundEvent::Go {
                self.next = true;
            }
        }
        // the next pinya forms as soon as the last tower is down (or its fall's iris has opened again)
        let down = match self.tower.stage {
            Stage::Done => self.tower.age > 0.5,
            Stage::Fallen => self.tower.age > AFTER_IRIS + 0.4,
            Stage::Forming | Stage::Climbing => true,
            Stage::Aleta | Stage::Descending => ended,
        };
        if self.next && down {
            self.new_round(t);
        }
    }

    /// The tower and the score this step, on stderr (`CASTELLS_TRACE`).
    fn print_trace(&self, t: f64) {
        let c = &self.tower;
        eprintln!(
            "trace {t:.4} {:?} {} {:.4} {:.3} {:?} {:?} {:?}",
            c.stage,
            c.built.floor(),
            c.lean,
            c.over_by(),
            c.claim.map(|x| (x * 1000.0).round() / 1000.0),
            c.hands.iter().map(|h| (h.id, h.seat)).collect::<Vec<_>>(),
            self.game.m.scores()
        );
    }

    fn new_round(&mut self, t: f64) {
        self.scored = false;
        self.next = false;
        self.tower.form();
        self.posed = self.tower.clone();
        self.toc.set(Part::Quiet, t, &self.sound);
    }

    fn size_pt(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp.max(0.1),
            self.size[1] as f64 / self.ppp.max(0.1),
        ]
    }

    /// The iris: open while the tower stands; closing on the pile when it falls, the end of the scene, and
    /// opening on the next pinya.
    fn run_iris(&mut self, dt: f64) {
        let v = self.view();
        let (w, h) = (v.size[0], v.size[1]);
        let open = (w * w + h * h).sqrt() * 1.3;
        let c = &self.tower;
        let target = match c.stage {
            Stage::Fallen if c.age < AFTER_IRIS => {
                let pile = v.px([0.0, 1.4], 0.0);
                [0.36 * h.max(w), pile[1]]
            }
            _ => [open, self.iris[1]],
        };
        let k = 1.0 - (-dt.clamp(0.0, 0.1) / 0.35).exp();
        if !(self.iris[0].is_finite() && self.iris[0] > 0.0) {
            self.iris = [open, h * 0.5];
        }
        self.iris[0] += (target[0] - self.iris[0]) * k;
        self.iris[1] += (target[1] - self.iris[1]) * k;
    }
}

impl Toy for Castells {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, sheet_size(size));
        let camera = Backdrop::textured(&ctx.gpu, "castells camera", CAMERA, &sheet.view);
        let mut tower = Castell::new(5);
        // it opens with the tower already going up: the pinya formed, the third level climbing (early
        // enough that hands joining now still raise it)
        tower.form();
        for _ in 0..(60 * 10) {
            tower.run(1.0 / 60.0);
            if tower.built >= 2.9 {
                break;
            }
        }
        tower.events.clear();
        let sound = Sound::default();
        let mut toc = Toc::default();
        toc.set(Part::Loading, 0.0, &sound);
        let ppp = ctx.ppp.max(0.1);
        let mut game = Game::new([size[0] as f64 / ppp, size[1] as f64 / ppp]);
        game.m.touch(0.0);
        let _ = game.take_events();
        Ok(Castells {
            stage: tower.stage,
            posed: tower.clone(),
            pose: -1,
            tower,
            game,
            fingers: Vec::with_capacity(marks::RINGS),
            iris: [0.0, 0.0],
            toc,
            sound,
            crowd: scene::pinya(11),
            dolls: Vec::with_capacity(400),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            drawn: None,
            exposure: 0,
            t: 0.0,
            size,
            ppp: ctx.ppp.max(0.1),
            still: ctx.reduce_motion,
            zoom: 0.0,
            scored: false,
            next: false,
            touched: false,
            hint: 1.0,
            trace: std::env::var_os("CASTELLS_TRACE").is_some(),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.sheet = Layer::new(&ctx.gpu, sheet_size(self.size));
        self.camera = Backdrop::textured(&ctx.gpu, "castells camera", CAMERA, &self.sheet.view);
        self.drawn = None;
        self.zoom = 0.0;
        self.iris = [0.0, 0.0];
        let pt = self.size_pt();
        self.game.resize(pt, self.t);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let x = self.x_of(&e);
        if !x.is_finite() || !e.x.is_finite() || !e.y.is_finite() {
            return;
        }
        let seat = self.game.seats.finger(&e).unwrap_or(0).min(5) as u8;
        match e.phase {
            Phase::Down => {
                self.touched = true;
                // a touch starts the next night once a won night has stood its pause (a tower's result
                // stands its own pause whatever the touch)
                self.game.touch(e.t);
                self.game.sat(seat);
                self.tower.down(e.id, x, seat);
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() < marks::RINGS {
                    self.fingers.push(Finger {
                        id: e.id,
                        at: [e.x, e.y],
                        seat,
                        since: e.t,
                    });
                }
                ctx.feel(Haptic::Soft);
            }
            Phase::Move => {
                self.tower.moved(e.id, x);
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.at = [e.x, e.y];
                }
            }
            Phase::Up | Phase::Cancel => {
                self.tower.up(e.id);
                self.fingers.retain(|f| f.id != e.id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let fit = self.fit();
        self.zoom = if self.zoom <= 0.0 || !self.zoom.is_finite() {
            fit
        } else {
            self.zoom + (fit - self.zoom) * (1.0 - (-dt.clamp(0.0, 0.1) / 1.2).exp())
        };
        let v = self.view();
        // the pinya's sides are the screen's: a finger at the edge holds from the edge
        self.tower.reach = (v.size[0] * 0.5 / v.s).clamp(1.5, tower::REACH);
        self.tower.run(dt);
        self.hear(ctx, t);
        if self.tower.stage != self.stage {
            if self.tower.stage == Stage::Descending {
                self.toc.set(Part::Unloading, t, &self.sound);
            }
            self.stage = self.tower.stage;
        }
        self.run_rounds(t);
        self.run_iris(dt);
        if self.tower.standing() && self.tower.over_by() > 0.12 {
            self.hint = self.tower.lean.signum();
        }
        if self.trace {
            self.print_trace(t);
        }
        let pace = if self.tower.on[tower::GRALLA] {
            1.0
        } else {
            self.tower.span / 3.0
        };
        if self.tower.on[tower::GRALLA] {
            self.toc.play(t, &self.sound, pace);
        } else if self.toc.part != Part::Quiet {
            self.toc.set(Part::Quiet, t, &self.sound);
        }
        let murmur = match self.tower.stage {
            Stage::Forming => 0.7,
            Stage::Done => 0.9,
            // after a fall the plaza goes quiet and stays hushed until the next pinya
            Stage::Fallen => 0.06,
            _ => 0.15 + 0.2 * self.tower.over_by() as f32,
        };
        self.sound.murmur(murmur.min(0.9));
        let danger = if self.tower.warn > 0.0 && self.tower.standing() {
            self.tower.over_by() as f32
        } else {
            0.0
        };
        self.sound.tension(danger);
        let rate = if self.still {
            EXPOSURES / 2.0
        } else {
            EXPOSURES
        };
        self.exposure = (t * rate).floor() as i64;
        let pose = (self.exposure as f64 / HOLD).floor() as i64;
        if pose != self.pose {
            self.pose = pose;
            self.posed.clone_from(&self.tower);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.exposure) {
            let d = self.exposure;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let v = self.view();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = Rng::new(self.exposure as u64 ^ 0xF11C);
        let weave = [
            r.signed() * 1.2 * self.ppp * k,
            r.signed() * 1.6 * self.ppp * k,
        ];
        let turn = r.signed() * 0.0008 * k;
        // a hand-cranked camera: each exposure a little more or less than the last
        let flicker = 1.0 + 0.05 * r.signed() * k;
        let diag = (v.size[0] * v.size[0] + v.size[1] * v.size[1]).sqrt();
        let iris = if self.iris[0] < diag * 1.1 {
            self.iris[0]
        } else {
            0.0
        };
        // the stands on the side the tower leans toward rise as it goes over
        let c = &self.posed;
        let sway = if c.standing() {
            let o = ((c.over_by() - 0.25) / 0.6).clamp(0.0, 1.0);
            c.lean.signum() * o * k
        } else {
            0.0
        };
        let params = BackdropParams {
            time: sway as f32,
            scale: v.s as f32,
            center: [v.origin[0] as f32, v.origin[1] as f32],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                turn as f32,
                (self.exposure.rem_euclid(100_000)) as f32,
                if self.still {
                    -flicker as f32
                } else {
                    flicker as f32
                },
                self.ppp as f32,
                iris as f32,
                self.iris[1] as f32,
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
        let on: String = self
            .tower
            .on
            .iter()
            .map(|&o| if o { '1' } else { '0' })
            .collect();
        Some(format!("v3 {on}"))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace();
        let v = it.next();
        if !matches!(v, Some("v1" | "v2" | "v3")) {
            return;
        }
        if let Some(on) = it.next() {
            for (i, ch) in on.chars().take(3).enumerate() {
                self.tower.on[i] = ch != '0';
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view();
        let top = v.px(
            [0.0, scene::feet(&self.tower, self.tower.plan.levels) + 0.6],
            0.0,
        );
        vec![
            ("left".into(), self.pinya_pt(-0.85)),
            ("middle-left".into(), self.pinya_pt(-0.35)),
            ("middle".into(), self.pinya_pt(0.05)),
            ("middle-right".into(), self.pinya_pt(0.4)),
            ("right".into(), self.pinya_pt(0.85)),
            ("top".into(), [top[0] / self.ppp, top[1] / self.ppp]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // one finger, put down on the side the tower leans to: the catch
        let side = if self.tower.lean < 0.0 { -0.8 } else { 0.8 };
        let strokes = vec![info::Stroke::hold(0.6, 3.0, self.pinya_pt(side))];
        Some(info::Demo::new(
            "A human tower. When it leans, catch it: a finger down on that side.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "In Tarragona's old bullring, castellers stand on each other's shoulders, up to ten high. The child on top raises a hand, then all must come down whole.",
            "The rules are above.",
            "Every finger is a pair of hands in the pinya, in your side's colour. When the tower leans your way, put a finger down there.",
            "The child on top wears the colour of the hands that caught it. Once the child's hand is up, the tower is yours. First to three towers wins the night.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Le Théâtre électrique de Bob",
            maker: "Segundo de Chomón",
            place: "Paris",
            year: 1909,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&tower::RULES, &self.tower.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.tower.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The sheet the dolls are set on: the picture, and the stencil's quarter-size sheet below it.
fn sheet_size(size: [u32; 2]) -> [u32; 2] {
    [size[0], size[1] + size[1].div_ceil(4)]
}

/// How long the chalk hand shows at the start, if no finger comes down first (s).
const HINT: f64 = 24.0;

/// How long a fall's iris stays closed on the pile (s).
const AFTER_IRIS: f64 = 1.8;

toy_kit::ios_shell!(Castells);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Le Théâtre électrique de Bob",
            "Segundo de Chomón, Pathé, 1909",
            "Dolls brought to life one frame at a time. Chomón started out in Barcelona, in a small workshop colouring films.",
        )
        .at(2.35, 48.86)
        .see(
            "Read about Chomón",
            "https://en.wikipedia.org/wiki/Segundo_de_Chom%C3%B3n",
        ),
        Exhibit::sound(
            "The toc de castells",
            "Gralla and timbal, on a Pathé disc",
            "The tune tells the people inside the tower how far it has got. Here it is cut acoustically, as Pathé's 90 rpm discs were.",
        )
        .here()
        .see(
            "Read about the toc",
            "https://ca.wikipedia.org/wiki/Toc_de_castells",
        ),
        Exhibit::real(
            "Castells",
            "UNESCO, inscribed in 2010",
            "Human towers of six to ten levels, built by amateur colles across Catalonia. Anyone is welcome in the pinya.",
        )
        .here()
        .see(
            "Read UNESCO's page",
            "https://ich.unesco.org/en/RL/castells-00364",
        ),
        Exhibit::place(
            "Tarraco Arena Plaça, Tarragona",
            "The Concurs de castells, every two years",
            "The old bullring holds the contest every two years, on the first weekend of October.",
        )
        .see("Visit the Concurs", "https://www.concursdecastells.cat/"),
    ]
}
