//! Castells (a working title): a human tower at the Concurs de castells in Tarragona's old bullring, the
//! Tarraco Arena Plaça, for as many fingers as the table has. The colla's pinya gathers round the baixos;
//! the levels climb one by one up the outside to the toc de castells; the child at the top raises a hand
//! (carregat) and the tower must come down whole (descarregat). Every finger on the glass is a pair of
//! hands in the pinya at its own side: more of them and the colla dares a taller tower (a folre at eight,
//! manilles at ten); they brace hardest where the tower leans toward them, a finger put down pushes it
//! back from that side, and one lifted lets it lurch. Too far and it comes apart, and the pinya catches
//! everyone (`tower.rs`). Alone, the colla's own pinya holds a tower of six or seven, and it plays itself.
//!
//! The rounds and the score are in `game.rs` (one side, cooperative; the towers made are chalked on the
//! barrera). It is made as Segundo de Chomón made his trick films for Pathé: jointed dolls set in a pose
//! by hand and shot one turn of the crank at a time against a painted flat, on orthochromatic film, the
//! print tinted in a dye bath (`dolls.rs`, `scene.rs`, `camera.wgsl`). The sound is the gralles and the
//! timbal and the plaza on a Pathé disc (`music.rs`, `sound.rs`).

pub mod dolls;
pub mod game;
pub mod music;
pub mod scene;
pub mod sound;
pub mod tower;

use dolls::{Doll, Pen, View};
use game::{Match, MatchPhase, Rng};
use music::{Part, Toc};
use sound::{Hit, Sound};
use tower::{Castell, Event, Stage};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Tarraco Arena Plaça, Tarragona (lon, lat).
pub const PLACE: (f64, f64) = (1.2453, 41.1144);

/// Exposures a second: the crank turned for each (and the frame held between them).
const EXPOSURES: f64 = 16.0;
/// How long the end of a round is left to watch before the pinya forms again (s).
const REST: f64 = 6.5;

pub struct Castells {
    tower: Castell,
    game: Match,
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
        let c = &self.tower;
        let split = self.crowd.partition_point(|m| m.z < 0.0);
        let half = v.size[0] * 0.5 / v.s + 0.6;
        for m in self.crowd[..split].iter().filter(|m| m.x.abs() < half) {
            dolls.push(scene::member(c, m, self.t));
        }
        scene::rings(c, &mut dolls);
        scene::tower(c, &mut dolls);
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
        let seed = if self.still { 7 } else { d as u64 };
        let mut pen = Pen {
            p: &mut self.painter,
            v,
            rng: Rng::new(seed ^ 0xC457),
            miss: if self.still { 0.0 } else { 0.012 },
        };
        scene::tally(&mut pen, &self.game.made);
        scene::shadow(&mut pen, scene::OUTER);
        for doll in &dolls {
            pen.doll(doll);
        }
        self.dolls = dolls;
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
                    self.game.go(t);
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
                    self.toc.set(Part::Aleta, t, &self.sound);
                    self.sound.hit(Hit::Voice { kind: 1, vel: 0.7 });
                    ctx.feel(Haptic::Firm);
                }
                Event::Down => {
                    self.toc.set(Part::Sortida, t, &self.sound);
                    self.sound.hit(Hit::Voice { kind: 1, vel: 1.0 });
                    self.sound.hit(Hit::Clap { secs: 5.0 });
                    if let Some(o) = self.tower.over() {
                        self.game.point(o, t);
                    }
                    ctx.feel(Haptic::Firm);
                }
                Event::Fell { .. } => {
                    self.toc.set(Part::Quiet, t, &self.sound);
                    self.sound.hit(Hit::Thud { vel: 1.0 });
                    self.sound.hit(Hit::Voice { kind: 2, vel: 1.0 });
                    if let Some(o) = self.tower.over() {
                        self.game.point(o, t);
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

    fn new_round(&mut self, t: f64) {
        self.tower.form();
        self.game.start(t);
        self.toc.set(Part::Quiet, t, &self.sound);
    }
}

impl Toy for Castells {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "castells camera", CAMERA, &sheet.view);
        let mut tower = Castell::new(5);
        // it opens with the tower already going up: the pinya formed, the fourth level climbing
        tower.form();
        tower.plan = tower::Plan::for_hands(0, true);
        for _ in 0..(60 * 10) {
            tower.run(1.0 / 60.0);
            if tower.built >= 3.4 {
                break;
            }
        }
        tower.events.clear();
        let sound = Sound::default();
        let mut toc = Toc::default();
        toc.set(Part::Loading, 0.0, &sound);
        let mut game = Match::new();
        game.go(0.0);
        let _ = game.take_events();
        Ok(Castells {
            stage: tower.stage,
            tower,
            game,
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
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            zoom: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "castells camera", CAMERA, &self.sheet.view);
        self.drawn = None;
        self.zoom = 0.0;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let x = self.x_of(&e);
        if !x.is_finite() {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.game.phase == MatchPhase::Point && self.game.touch(e.t) {
                    self.new_round(e.t);
                }
                self.tower.down(e.id, x);
                ctx.feel(Haptic::Soft);
            }
            Phase::Move => self.tower.moved(e.id, x),
            Phase::Up | Phase::Cancel => self.tower.up(e.id),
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
        if matches!(self.tower.stage, Stage::Done | Stage::Fallen) && self.tower.age > REST {
            self.new_round(t);
        }
        let _ = self.game.take_events();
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
            Stage::Forming => 0.75,
            Stage::Done | Stage::Fallen => 0.9,
            _ => 0.15 + 0.4 * (self.tower.lean.abs() / tower::FALL) as f32,
        };
        self.sound.murmur(murmur);
        let rate = if self.still {
            EXPOSURES / 2.0
        } else {
            EXPOSURES
        };
        self.exposure = (t * rate).floor() as i64;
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
        let params = BackdropParams {
            time: self.t as f32,
            scale: v.s as f32,
            center: [v.origin[0] as f32, v.origin[1] as f32],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                turn as f32,
                (self.exposure.rem_euclid(100_000)) as f32,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                0.85,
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
        Some(format!("v1 {on} {}", self.game.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace();
        if it.next() != Some("v1") {
            return;
        }
        if let Some(on) = it.next() {
            for (i, ch) in on.chars().take(3).enumerate() {
                self.tower.on[i] = ch != '0';
            }
        }
        if let Some(made) = it.next() {
            self.game.restore(made);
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
        let strokes = vec![
            info::Stroke::hold(0.4, 4.0, self.pinya_pt(-0.8)),
            info::Stroke::hold(0.9, 3.5, self.pinya_pt(0.1)),
            info::Stroke::hold(1.4, 3.0, self.pinya_pt(0.8)),
        ];
        Some(info::Demo::new(
            "A human tower in Tarragona. Hold fingers down to brace it.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "In Tarragona's old bullring, castellers stand on each other's shoulders up to ten high. A child climbs to the top and raises a hand.",
            "Then the tower has to come down whole. At its foot is the pinya, a crowd anyone may join, holding it up.",
            "The rules are above.",
            "Each finger is a pair of hands in the pinya. More hands, a taller tower. Press down where it leans.",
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
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Le Théâtre électrique de Bob",
                "Segundo de Chomón, Pathé, 1909",
                "Dolls brought to life one frame at a time. Chomón began in Barcelona, in its first workshop for colouring films.",
            )
            .see(
                "Read about Chomón",
                "https://en.wikipedia.org/wiki/Segundo_de_Chom%C3%B3n",
            ),
            Exhibit::sound(
                "The toc de castells",
                "Gralla and timbal, on a Pathé disc",
                "The tune tells the people inside the tower how far it has got. Here it is cut acoustically, as Pathé's 90 rpm discs were.",
            )
            .see(
                "Read about the toc",
                "https://ca.wikipedia.org/wiki/Toc_de_castells",
            ),
            Exhibit::real(
                "Castells",
                "UNESCO, inscribed in 2010",
                "Human towers of six to ten levels, built by amateur colles across Catalonia. Anyone is welcome in the pinya.",
            )
            .see(
                "Read UNESCO's page",
                "https://ich.unesco.org/en/RL/castells-00364",
            ),
            Exhibit::place(
                "Tarraco Arena Plaça, Tarragona",
                "The Concurs de castells, every two years",
                "The old bullring holds the contest in early October of even years. Come early for a seat.",
            )
            .see("Visit the Concurs", "https://www.concursdecastells.cat/"),
        ]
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

toy_kit::ios_shell!(Castells);
