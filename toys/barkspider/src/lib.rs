//! Bark Spider (a working title): Darwin's bark spider, Caerostris darwini, on a river in
//! Andasibe-Mantadia National Park, Madagascar. She spins the largest orb webs known, hung over rivers and
//! lakes from bridge lines up to 25 m long, which she casts on the wind: from a perch she lets out silk,
//! the breeze carries it over the water until it catches on the far bank, and she reels it tight. A game of
//! perch and timing: drag her up or down her tree and let go when the wind is right; then drag her along
//! the bridge and let go over something standing out of the water to hang the web there, where the mayflies
//! dance. Until dusk it catches what flies through it. A line on the water drifts off; a slack web a
//! dragonfly tears. Then the page turns to the next river.
//!
//! Drawn as Bastien Dubois drew *Madagascar, carnet de voyage* (Sacrebleu, 2009): a travel sketchbook's
//! pages, ink over loose watercolour (`ink.rs`, `scene.rs`, `wash.rs`), mapped onto a camera that moves
//! over the page in a 3-D framework (`page.wgsl`); each go a new page. Heard on a valiha (`sound.rs`).

pub mod bugs;
pub mod camera;
pub mod go;
pub mod hand;
pub mod ink;
pub mod insects;
mod keep;
pub mod museum;
pub mod play;
pub mod scene;
pub mod silk;
pub mod sound;
pub mod wash;
pub mod web;

use go::{Go, Kind, NEAR_TALL};
use ink::{Cam, Page, Pen, Rng};
use play::{Ev, Phase, Play, RULES, TURN_S};
use silk::State;
use sound::{on_row, Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};
use wash::Painting;
use web::Sort;

/// A river in Andasibe-Mantadia (lon, lat).
pub const PLACE: (f64, f64) = (48.43, -18.94);

const PAGE: &str = include_str!("page.wgsl");
/// Drawings a second: the ink is drawn anew this often.
const DRAWINGS: f64 = 12.0;
/// Seconds the new page takes to be painted in.
const PAINT_S: f64 = 1.3;

/// What a finger is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    /// holding her (on the tree or the bridge)
    Spider,
    /// touched something else: a thread plucked, or nothing
    Else,
}

pub struct BarkSpider {
    play: Play,
    painter: Painter,
    brush: Painter,
    wash: Layer,
    camera: Backdrop,
    painting: Painting,
    /// dabs laid so far, and when this page's painting began
    laid: usize,
    painted_from: f64,
    fresh: bool,
    page: Page,
    cam: Cam,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    sound: Sound,
    finger: Option<(u64, Grip)>,
    /// a thread plucked: when, for its shiver
    plucked: f64,
    /// the last touch, answered wherever it lands: where (screen pixels), when, and whether still held
    touched: ([f64; 2], f64, bool),
    rain: Rng,
    blooms: f64,
    /// the events of a frame, heard (kept to be filled again)
    heard: Vec<Ev>,
    /// when each of the evening's sketches across the top was inked (a catch)
    inked: [f64; 9],
}

impl BarkSpider {
    fn make_page(size: [u32; 2], ppp: f64, go: &Go) -> Page {
        Page::new([size[0] as f64, size[1] as f64], ppp, go.w)
    }

    /// A new page for the current go: its painting begins (cleared at the next draw).
    fn new_page(&mut self) {
        self.page = BarkSpider::make_page(self.size, self.ppp, &self.play.go);
        self.painting = Painting::new(&self.play.go, self.page);
        self.laid = 0;
        self.fresh = true;
        self.painted_from = self.t;
    }

    fn screen(&self, w: [f64; 2]) -> [f64; 2] {
        let s = self.cam.sc(self.page.px(w));
        [s[0] / self.ppp, s[1] / self.ppp]
    }

    fn world(&self, e: &PointerEvent) -> [f64; 2] {
        self.page
            .world(self.cam.page([e.x * self.ppp, e.y * self.ppp]))
    }

    fn ease_camera(&mut self, dt: f64) {
        let size = [self.size[0] as f64, self.size[1] as f64];
        let want = camera::aim(&self.play, &self.page, size);
        camera::ease(&mut self.cam, want, dt, self.still, self.t);
    }

    /// The game's events heard and felt.
    fn hear(&mut self, ctx: &mut Ctx) {
        let mut events = std::mem::take(&mut self.heard);
        events.clear();
        events.append(&mut self.play.events);
        let sp = self.play.spider();
        let pan = ((self.screen(sp)[0] * self.ppp / self.size[0].max(1) as f64) * 2.0 - 1.0) as f32;
        for &e in &events {
            if let Some(h) = self.hit_for(ctx, e, pan) {
                self.sound.hit(h);
            }
        }
        self.heard = events;
    }

    /// Something caught: its sketch across the top inked now, and the radius it hit plucked.
    fn caught(&mut self, s: Sort, l: f64, pan: f32) -> Hit {
        if let Some(k) = self.inked.get_mut(self.play.got.len().saturating_sub(1)) {
            if *k < 0.0 {
                *k = self.t;
            }
        }
        let v = match s {
            Sort::Mayfly => 0.5,
            Sort::Damselfly => 0.65,
            Sort::Dragonfly => 1.0,
        };
        pluck(330.0 * 0.94 / l.max(0.2), v, pan, 0.7)
    }

    /// What one of the game's events sounds as (and whether it is felt).
    fn hit_for(&mut self, ctx: &mut Ctx, e: Ev, pan: f32) -> Option<Hit> {
        match e {
            Ev::Cast => Some(Hit::Cast { pan }),
            Ev::Water => {
                for f in [1175.0, 880.0, 1318.0] {
                    self.sound.hit(Hit::Pluck {
                        freq: on_row(f),
                        vel: 0.25,
                        pan,
                        bright: 0.8,
                    });
                }
                None
            }
            Ev::Tangled => Some(pluck(110.0, 0.4, pan, 0.2)),
            Ev::Slipped => Some(pluck(660.0, 0.35, 0.6, 0.5)),
            Ev::Snagged(k) => {
                ctx.haptic();
                let f = match k {
                    Kind::Branch => 294.0,
                    Kind::Leafy => 587.0,
                    Kind::Reed => 196.0,
                };
                Some(pluck(f, 0.6, 0.6, 0.5))
            }
            Ev::Tight(t) => {
                ctx.haptic();
                Some(pluck(98.0 + 120.0 * t, 0.9, 0.0, 0.4))
            }
            Ev::Dropped => Some(pluck(392.0, 0.3, pan, 0.3)),
            Ev::Anchored => {
                ctx.haptic();
                Some(pluck(147.0, 0.7, pan, 0.4))
            }
            Ev::Radius(l) => Some(pluck(220.0 * 0.94 / l.max(0.2), 0.45, pan, 0.5)),
            Ev::Caught(s, l) => Some(self.caught(s, l, pan)),
            Ev::Tear => {
                ctx.haptic();
                self.sound.hit(Hit::Phrase { up: false, pan });
                Some(Hit::Snap { pan })
            }
            Ev::Turn => Some(Hit::Rustle),
            Ev::Won => {
                ctx.haptic();
                Some(Hit::Phrase { up: true, pan })
            }
            Ev::Dusk => Some(Hit::Phrase { up: false, pan }),
            Ev::NewGo => None,
        }
    }

    /// The continuous sound: the wind, the bridge's hum, the rain, a dragonfly near.
    fn ears(&mut self) {
        let p = &self.play;
        let ears = &self.sound.ears;
        let w = p.wind(p.spinneret());
        ears.wind.set(w[0].hypot(w[1]) as f32);
        let (hum, f, mid) = match &p.line {
            Some(l) if l.state == State::Flying => {
                (0.55, 120.0 + 60.0 * w[0].abs(), Play::along(l, 0.5))
            }
            Some(l) if matches!(l.state, State::Reeling(_) | State::Taut(_)) => {
                let t = l.tension();
                (0.9, 90.0 + 520.0 * t.powi(6), Play::along(l, 0.5))
            }
            _ => (0.0, 150.0, p.spinneret()),
        };
        ears.hum.set(hum as f32);
        ears.hum_f.set(f as f32);
        let x = self.screen(mid)[0] * self.ppp / self.size[0].max(1) as f64;
        ears.hum_pan.set((x * 2.0 - 1.0) as f32);
        ears.rain.set(if p.raining() { 1.0 } else { 0.0 });
        let focus = self.page.world(self.cam.focus);
        let near = p
            .bugs
            .b
            .iter()
            .filter(|b| b.sort == Sort::Dragonfly)
            .map(|b| (b.p[0] - focus[0]).hypot(b.p[1] - focus[1]))
            .fold(99.0, f64::min);
        ears.buzz.set(((2.5 - near) / 2.5).clamp(0.0, 1.0) as f32);
        ears.light.set(p.light as f32);
    }

    /// One dab laid and waited for while opening: some drivers finish a shader's compile only when
    /// it is first used, which otherwise lands in a warming slice. The first wash clears it away.
    fn first_wash(&mut self, ctx: &mut Ctx) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.brush.glow([1.0, 1.0], [1.0, 1.0], 1.0, 1.0, [0.0; 4]);
        let sz = self.wash.size;
        self.brush
            .render(&ctx.gpu, &mut enc, &self.wash.view, sz, None);
        ctx.gpu.queue.submit([enc.finish()]);
        let _ = ctx.gpu.device.poll(wgpu::PollType::wait_indefinitely());
        self.fresh = true;
    }

    fn lay_washes(&mut self, ctx: &mut Ctx, upto: usize) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.fresh {
            self.wash.clear(&mut enc);
            self.fresh = false;
        }
        let end = upto.min(self.painting.dabs.len());
        if end > self.laid {
            wash::lay(&mut self.brush, &self.painting.dabs[self.laid..end]);
            self.laid = end;
        }
        // rain landing on the page
        if self.play.raining() && self.t - self.blooms > 0.25 {
            self.blooms = self.t;
            let d = self.painting.drop(&mut self.rain);
            wash::bloom(&mut self.brush, &d);
        }
        if !self.brush.is_empty() {
            let sz = self.wash.size;
            self.brush
                .render(&ctx.gpu, &mut enc, &self.wash.view, sz, None);
        }
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn ink(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let boil = if self.still {
            7
        } else {
            (self.t * DRAWINGS) as u64
        };
        let p = &self.play;
        let mut pen = Pen::new(&mut self.painter, self.page, self.cam, p.seed ^ p.n as u64);
        let painted = ((self.t - self.painted_from) / PAINT_S).clamp(0.0, 1.0);
        if let Phase::Turn(s) = p.phase {
            let turn = (s / TURN_S).min(1.0);
            pen.clip = self.size[0] as f64 * (1.0 - turn * 1.15);
        }
        pen.touch = painted;
        if !self.still {
            pen.sway = (self.t * DRAWINGS).floor() / DRAWINGS + 1.0;
        }
        // the setting is the same strokes every drawing (its leaves stirred by the breeze); what moves boils
        hand::underdrawing(&mut pen, &p.go);
        scene::setting(&mut pen, &p.go);
        hand::notes(&mut pen, p.seed ^ p.n as u64);
        pen.rng = Rng::new(boil);
        pen.touch = painted;
        scene::wind_marks(&mut pen, p, boil);
        for l in &p.lost {
            scene::line(&mut pen, l, self.t, p.light);
        }
        if let Some(l) = &p.line {
            scene::line(&mut pen, l, self.t, p.light);
        }
        if p.held && p.phase == Phase::Perch {
            scene::tuft(&mut pen, p.spinneret(), p.wind(p.spinneret()), self.t);
        }
        if let (Phase::Drop(len), Some(l)) = (p.phase, p.bridge()) {
            let top = Play::along(l, p.u);
            pen.thread(top, [top[0], top[1] - len], 0.45, 0.8);
        }
        if let Some(w) = &p.web {
            let shiver = (1.0 - (self.t - self.plucked) / 0.6).max(0.0);
            scene::web(&mut pen, w, self.t + shiver * 3.0);
            if let Phase::Won(s) = p.phase {
                scene::lit(&mut pen, w, s);
            }
        }
        scene::bugs(&mut pen, &p.bugs.b, self.t);
        scene::spider(&mut pen, p.spider(), !scene::hanging(p.phase), self.t);
        scene::snag(&mut pen, p, self.t);
        let screen = [self.size[0] as f64, self.size[1] as f64];
        scene::tally(&mut pen, p, &self.inked, self.t, screen);
        let (at, t0, held) = self.touched;
        hand::touch(&mut pen, at, self.t - t0, held);
        if p.raining() {
            let size = [self.size[0] as f64, self.size[1] as f64];
            scene::rain(&mut pen, p.wind([p.go.w * 0.5, 5.0])[0], self.t, size);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// A tap that isn't on her: a thread near it is plucked.
    fn tap(&mut self, w: [f64; 2]) {
        let p = &self.play;
        let mut best: Option<(f64, f64)> = None;
        if let Some(l) = p.bridge() {
            for q in &l.p {
                let d = (q[0] - w[0]).hypot(q[1] - w[1]);
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, 98.0 + 120.0 * l.tension()));
                }
            }
        }
        if let Some(web) = &p.web {
            let d = (web.hub[0] - w[0]).hypot(web.hub[1] - w[1]);
            if d < web.r * 1.3 && best.is_none_or(|b| d < b.0) {
                best = Some((
                    0.0,
                    220.0 * 0.94 / web.spoke_len([w[0] - web.hub[0], w[1] - web.hub[1]]),
                ));
            }
        }
        let reach = 45.0 / (self.page.s / self.ppp * self.cam.zoom).max(1e-3);
        if let Some((d, f)) = best.filter(|b| b.0 < reach) {
            let _ = d;
            self.plucked = self.t;
            self.sound.hit(pluck(f, 0.6, 0.0, 0.5));
        } else {
            // not there: a soft high harmonic off the valiha, and the pencil's ripple where it landed
            let pan = ((self.touched.0[0] / self.size[0].max(1) as f64) * 2.0 - 1.0) as f32;
            self.sound.hit(pluck(1318.0, 0.22, pan, 0.9));
        }
    }

    fn grabs(&self, e: &PointerEvent, w: [f64; 2]) -> bool {
        let s = self.screen(self.play.spider());
        let near = (s[0] - e.x).hypot(s[1] - e.y) < 64.0;
        match self.play.phase {
            Phase::Perch => {
                near || (w[0] - Go::trunk(w[1])[0]).abs() < 1.6 && w[1] > -1.0 && w[1] < NEAR_TALL
            }
            Phase::Across => {
                near || self.play.bridge().is_some_and(|l| {
                    l.p.iter().any(|q| {
                        let s = self.screen(*q);
                        (s[0] - e.x).hypot(s[1] - e.y) < 48.0
                    })
                })
            }
            _ => false,
        }
    }
}

fn pluck(f: f64, vel: f32, pan: f32, bright: f32) -> Hit {
    Hit::Pluck {
        freq: on_row(f as f32),
        vel,
        pan,
        bright,
    }
}

impl Toy for BarkSpider {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let play = Play::new(0, 0xDA_2010, Vec::new(), [true; 3]);
        let page = BarkSpider::make_page(size, ctx.ppp, &play.go);
        let wsize = wash_size(size);
        let wash = Layer::new(&ctx.gpu, wsize);
        let camera = Backdrop::textured(&ctx.gpu, "barkspider page", PAGE, &wash.view);
        let painting = Painting::new(&play.go, page);
        let mut me = BarkSpider {
            play,
            painter: Painter::new(&ctx.gpu),
            brush: Painter::new(&ctx.gpu),
            wash,
            camera,
            painting,
            laid: 0,
            painted_from: -10.0,
            fresh: true,
            page,
            cam: {
                let mut c = Cam::whole([size[0] as f64, size[1] as f64]);
                c.zoom = camera::WHOLE;
                c
            },
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            sound: Sound::default(),
            finger: None,
            plucked: -10.0,
            touched: ([0.0; 2], -10.0, false),
            rain: Rng::new(0x4A1),
            blooms: 0.0,
            heard: Vec::with_capacity(16),
            inked: [-10.0; 9],
        };
        me.first_wash(ctx);
        Ok(me)
    }

    /// The first page is painted before the first frame, in one or two slices of a few hundred brushfuls.
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if self.laid < self.painting.dabs.len() {
            let upto = self.laid + 400;
            self.lay_washes(ctx, upto);
            return false;
        }
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.wash = Layer::new(&ctx.gpu, wash_size(self.size));
        self.camera = Backdrop::textured(&ctx.gpu, "barkspider page", PAGE, &self.wash.view);
        self.new_page();
        self.painted_from = -10.0;
        let mut c = Cam::whole([self.size[0] as f64, self.size[1] as f64]);
        c.zoom = camera::WHOLE;
        self.cam = c;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world(&e);
        match e.phase {
            Touch::Down => {
                if self.finger.is_some() {
                    return;
                }
                self.touched = ([e.x * self.ppp, e.y * self.ppp], self.t, true);
                if self.grabs(&e, w) && self.play.grab() {
                    self.finger = Some((e.id, Grip::Spider));
                    self.play.hold_at(w);
                } else {
                    self.finger = Some((e.id, Grip::Else));
                    self.tap(w);
                }
            }
            Touch::Move => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.touched.0 = [e.x * self.ppp, e.y * self.ppp];
                }
                if self.finger == Some((e.id, Grip::Spider)) {
                    self.play.hold_at(w);
                }
            }
            Touch::Up | Touch::Cancel => {
                if let Some((id, g)) = self.finger {
                    if id != e.id {
                        return;
                    }
                    self.finger = None;
                    self.touched.2 = false;
                    if g == Grip::Spider {
                        if e.phase == Touch::Up {
                            self.play.release();
                        } else {
                            self.play.let_go();
                        }
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = t;
        let mut left = dt;
        while left > 1e-6 {
            let step = left.min(1.0 / 30.0);
            self.play.run(step);
            left -= step;
        }
        if self.play.turned() {
            self.play = self.play.next();
            self.new_page();
            self.finger = None;
            self.inked = [-10.0; 9];
        }
        self.hear(ctx);
        self.ears();
        self.ease_camera(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let n = self.painting.dabs.len();
        let upto = if self.painted_from < 0.0 {
            // after a resize: the page painted again quickly, a few hundred brushfuls a frame
            self.laid + 700
        } else {
            (n as f64 * ((self.t - self.painted_from) / PAINT_S).clamp(0.0, 1.0)).ceil() as usize
        };
        if self.fresh || self.laid < n || self.play.raining() {
            self.lay_washes(ctx, upto.max(self.laid));
        }
        let turn = match self.play.phase {
            Phase::Turn(s) => (s / TURN_S).min(1.0),
            _ => 0.0,
        };
        // the sun, lifted out of the sky's wash: where it is on the page and how big
        let sun = self.page.px(scene::sun(&self.play.go, self.play.light));
        let params = BackdropParams {
            time: if self.still {
                0.0
            } else {
                ((self.t * DRAWINGS).floor() / DRAWINGS) as f32
            },
            scale: (scene::SUN_R * self.page.s) as f32,
            center: [sun[0] as f32, sun[1] as f32],
            p: [
                self.cam.focus[0] as f32,
                self.cam.focus[1] as f32,
                self.cam.zoom as f32,
                self.cam.tilt as f32,
                self.play.light as f32,
                turn as f32,
                (self.play.n % 97) as f32 * 0.731,
                self.ppp as f32,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
        self.ink(ctx, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(keep::save(&self.play))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(p) = keep::restore(saved, self.play.on) {
            self.play = p;
            self.new_page();
            self.finger = None;
            self.inked = [-10.0; 9];
            for (k, i) in self.inked.iter_mut().enumerate().take(self.play.got.len()) {
                *i = -5.0 - k as f64;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let p = &self.play;
        let mut out = vec![
            ("spider".to_string(), self.screen(p.spider())),
            ("high".to_string(), self.screen(Go::trunk(10.5))),
            ("low".to_string(), self.screen(Go::trunk(3.0))),
        ];
        if let Some(l) = p.bridge() {
            let x = keep::mark(p);
            let (a, b) = (l.p[0], l.end());
            let u = ((x - a[0]) / (b[0] - a[0]).abs().max(0.5)).clamp(0.04, 0.96);
            out.push(("mark".to_string(), self.screen(Play::along(l, u))));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let p = &self.play;
        let from = self.screen(p.spider());
        if p.phase == Phase::Across {
            if let Some(l) = p.bridge() {
                let x = keep::mark(p);
                let (a, b) = (l.p[0], l.end());
                let u = ((x - a[0]) / (b[0] - a[0]).abs().max(0.5)).clamp(0.04, 0.96);
                let to = self.screen(Play::along(l, u));
                return Some(info::Demo::new(
                    "Drag her out over the mayflies, then let go.",
                    vec![info::Stroke::drag(0.4, 1.6, from, to)],
                ));
            }
        }
        let to = self.screen(Go::trunk(10.5));
        Some(info::Demo::new(
            "Drag the spider up her tree, then let go.",
            vec![info::Stroke::drag(0.4, 1.4, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        let n = ["five", "six", "seven", "eight", "nine"][self.play.want.clamp(5, 9) - 5];
        let play = format!(
            "Drag her up her tree, let go; drag her over the mayflies, let go. Catch {n} before sunset."
        );
        Some(info::Rules::lines(&[
            "Darwin's bark spider crosses Madagascar's rivers on silk the wind carries.",
            &play,
            "What if you switch one off? The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Madagascar, carnet de voyage",
            maker: "Bastien Dubois",
            place: "Sacrebleu, Paris",
            year: 2009,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.play.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.play.on.get_mut(i) {
            *o = on;
        }
    }
}

fn wash_size(size: [u32; 2]) -> [u32; 2] {
    [
        ((size[0] as f64 * wash::SCALE).ceil() as u32).max(1),
        ((size[1] as f64 * wash::SCALE).ceil() as u32).max(1),
    ]
}

toy_kit::ios_shell!(BarkSpider);

/// What a go keeps, for the tests (`keep.rs`).
pub fn keep_save(p: &Play) -> String {
    keep::save(p)
}

/// A kept go restored, every switch on (`keep.rs`).
pub fn keep_restore(s: &str) -> Option<Play> {
    keep::restore(s, [true; 3])
}
