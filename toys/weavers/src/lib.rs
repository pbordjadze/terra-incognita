//! Weavers (a working title): sociable weavers building one nest on a camelthorn in the Kgalagadi
//! Transfrontier Park, Northern Cape: one haystack of dry grass with a chamber for each pair, warm at night
//! and cool at noon as deep as its thatch. Everyone who has the toy open is one weaver at the same nest:
//! each straw anyone brings goes into the one nest everyone sees, for as long as anyone is there
//! (`world.rs`). The colony's own birds build it too, and it is always big; nothing is kept.
//!
//! It is drawn as Alpha Film Studio's drawtoons were made in South Africa from 1947 (SOURCES.md): the scene
//! inked a section at a time under the camera, which shoots between, so the drawing draws itself
//! (`ink.rs`), and the moving things animated on cellophane over it, a new cel twelve times a second
//! (`cel.rs`), photographed on 35 mm colour stock (`camera.wgsl`). The sound is penny whistle jive, which
//! the weavers play as they build (`sound.rs`).

pub mod birds;
pub mod cel;
pub mod crowd;
pub use crowd::museum;
pub mod day;
pub mod falcon;
pub mod hub;
pub mod ink;
pub mod nest;
pub mod play;
pub mod scene;
pub mod sky;
pub mod sound;
pub mod world;

use ink::{Pen, Sheet};
use play::Play;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Kgalagadi Transfrontier Park, near Twee Rivieren (lon, lat).
pub const PLACE: (f64, f64) = (20.61, -26.47);

/// Drawings a second (on twos), and the projector's frames.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

const CAMERA: &str = include_str!("camera.wgsl");

/// A finger: where it came down, when, and whether it's carrying the bird.
struct Finger {
    id: u64,
    from: [f64; 2],
    at: [f64; 2],
    t: f64,
    carrying: bool,
}

pub struct Weavers {
    pub play: Play,
    pen: Pen,
    paper_ink: Painter,
    cel_paint: Painter,
    cel_sky: Painter,
    /// a drawing's cels painted, not yet shot
    posed: bool,
    paper: Layer,
    frame: Layer,
    camera: Backdrop,
    sheet: Sheet,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    drawing: i64,
    drawn: Option<i64>,
    clear_paper: bool,
    first: bool,
    still: bool,
    finger: Option<Finger>,
}

fn layout(size: [u32; 2], ppp: f64) -> Sheet {
    let (w, h) = (size[0] as f64, size[1] as f64);
    let s = (w / 5.9).min(h / 9.0);
    Sheet {
        s,
        origin: [w * 0.5 - 0.05 * s, h * 0.5 + 3.5 * s],
        ppp,
        size: [w, h],
    }
}

impl Weavers {
    /// The toy on a line of its own choosing (the crowd's harness gives it forty strangers).
    pub fn with_net(ctx: &mut Ctx, net: Box<dyn world::Net>) -> anyhow::Result<Weavers> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let paper = Layer::new(&ctx.gpu, size);
        let frame = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "weavers camera", CAMERA, &frame.view);
        let sheet = layout(size, ctx.ppp);
        let mut play = Play::new(net, sound::Sound::default());
        play.bottom = sheet.bottom();
        play.top = sheet.top();
        Ok(Weavers {
            play,
            pen: Pen::new(),
            paper_ink: Painter::new(&ctx.gpu),
            cel_paint: Painter::new(&ctx.gpu),
            cel_sky: Painter::new(&ctx.gpu),
            posed: false,
            paper,
            frame,
            camera,
            sheet,
            size,
            ppp: ctx.ppp,
            t: 0.0,
            drawing: 0,
            drawn: None,
            clear_paper: true,
            first: true,
            still: ctx.reduce_motion,
            finger: None,
        })
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.sheet.world([e.x * self.ppp, e.y * self.ppp])
    }

    fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let p = self.sheet.px(w);
        [p[0] / self.ppp, p[1] / self.ppp]
    }

    /// A new sheet: the paper cleared and everything inked again, in a few seconds (at once when opening
    /// or for a new screen, but for the grass and the colony's last gaps).
    fn new_sheet(&mut self, at_once: bool) {
        self.pen.clear();
        self.paper_ink.shapes_over.clear();
        self.paper_ink.shapes_add.clear();
        self.clear_paper = true;
        self.drawn = None;
        let strokes = self.play.sheet();
        let n = strokes.len();
        for s in strokes {
            self.pen.add(s);
        }
        if at_once {
            let keep = if self.first { (n / 9).min(260) } else { 0 };
            self.pen.flush(&mut self.paper_ink, &self.sheet, keep);
        }
        self.first = false;
    }
}

impl Toy for Weavers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // (the kit's world line: alone, as `world::Alone` is, until the line opens)
        Weavers::with_net(ctx, Box::new(toy_kit::together::Mailbox::new()))
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::world("weavers", 64))
    }

    fn stranger(&self, seat: u8, keeper: bool, roll: u64) -> Option<String> {
        play::stranger(&self.play, seat as u32, keeper, roll)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.paper = Layer::new(&ctx.gpu, self.size);
        self.frame = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "weavers camera", CAMERA, &self.frame.view);
        self.sheet = layout(self.size, ctx.ppp);
        self.play.bottom = self.sheet.bottom();
        self.play.top = self.sheet.top();
        self.play.new_sheet = false;
        self.new_sheet(true);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.play.touch(w);
                    self.finger = Some(Finger {
                        id: e.id,
                        from: [e.x, e.y],
                        at: w,
                        t: e.t,
                        carrying: false,
                    });
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.at = w;
                    if !f.carrying
                        && ((e.x - f.from[0]).powi(2) + (e.y - f.from[1]).powi(2)).sqrt() > 14.0
                        && !self.play.night()
                    {
                        f.carrying = true;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(f) = self.finger.take() else {
                    return;
                };
                if f.id != e.id {
                    self.finger = Some(f);
                    return;
                }
                if f.carrying {
                    self.play.drop_at(w);
                } else if e.phase == Phase::Up && e.t - f.t < 0.8 {
                    self.play.tap(w);
                    ctx.haptic();
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.play.net.sync(&mut ctx.together);
        self.t = t;
        if let Some(f) = self.finger.as_ref().filter(|f| f.carrying) {
            let at = f.at;
            self.play.carry(at, dt);
        }
        self.play.update(t, dt);
        if self.play.new_sheet {
            // always whole: only the first sheet draws itself (from a part already inked), so the tree never
            // leaves the screen once it's there
            self.new_sheet(true);
        }
        for s in self.play.orders.drain(..) {
            self.pen.add(s);
        }
        for s in self.play.pencil.drain(..) {
            ink::ink(&mut self.paper_ink, &self.sheet, &s, 0.0, 1.0);
        }
        self.pen
            .run(&mut self.paper_ink, &self.sheet, dt, self.still);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
        if self.drawn != Some(self.drawing) {
            self.drawn = Some(self.drawing);
            self.pose();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            // a new screen since the last update: this drawing posed now
            self.drawn = Some(self.drawing);
            self.pose();
        }
        if self.posed {
            self.shoot(ctx);
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = ink::Rng::new(self.drawing as u64 ^ 0xA1FA);
        let reg = [
            r.signed() * 0.8 * self.ppp * k,
            r.signed() * 0.6 * self.ppp * k,
        ];
        let mut fl = ink::Rng::new(e as u64 ^ 0xF11C);
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                day::light(self.play.day.hour) as f32,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                (1.0 + 0.025 * fl.signed() * k) as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.play.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.play.day.hour))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(h) = saved.trim().parse::<f64>() {
            if h.is_finite() && (0.0..24.0).contains(&h) {
                self.play.day.hour = h;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let home = self.play.me.home;
        let mut out = vec![
            ("mine".to_string(), self.pt(self.play.me.pos)),
            ("nest".to_string(), self.pt([home[0], home[1] + 0.12])),
            ("nest-top".to_string(), self.pt([0.6, 5.0])),
            ("nest-left".to_string(), self.pt([-2.3, 3.9])),
            ("ground".to_string(), self.pt([1.2, -0.6])),
            ("sky".to_string(), self.pt([-1.5, 8.0])),
        ];
        let tuft = birds::Bird::tuft_near([home[0], 0.0]);
        out.push(("grass".to_string(), self.pt([tuft[0], tuft[1] + 0.05])));
        out.push((
            "beside".to_string(),
            self.pt([home[0] + 0.28, home[1] + 0.05]),
        ));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // the gesture: a straw dragged up from the grass into the nest by your chamber, then a tap on the
        // grass, which sends your bird down for more
        let home = self.play.me.home;
        let tuft = birds::Bird::tuft_near([home[0], 0.0]);
        let from = [tuft[0], tuft[1] + 0.05];
        let to = [home[0] + 0.05 * home[0].signum(), home[1] + 0.12];
        let path = (0..=10)
            .map(|i| {
                let u = i as f64 / 10.0;
                let e = u * u * (3.0 - 2.0 * u);
                self.pt([
                    from[0] + (to[0] - from[0]) * e
                        - 0.5 * (std::f64::consts::PI * u).sin() * home[0].signum(),
                    from[1] + (to[1] - from[1]) * e,
                ])
            })
            .collect();
        let other = scene::tufts()[2];
        Some(info::Demo::new(
            "Weavers at one nest. Drag a straw from the grass up into it.",
            vec![
                info::Stroke {
                    start: 0.5,
                    seconds: 1.6,
                    path,
                },
                info::Stroke::tap(3.6, self.pt([other[0], other[1] + 0.1])),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Sociable weavers in the Kalahari build one nest, a chamber for each pair.",
            // (only a build with the world open says others weave too: alone, the nest is yours and the colony's)
            if toy_kit::together::WORLD {
                "Which bird is yours? The red one. Everyone with this open weaves into the same nest, and what they bring stays while anyone is here."
            } else {
                "Which bird is yours? The red one, at its own chamber in the colony's nest."
            },
            "The rules are above.",
            "Drag a straw from the grass up into the nest, or tap the grass. Deep thatch keeps you warm by night, cool by noon.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the drawtoon",
            maker: "Denis Purchase, Alpha Film Studio",
            place: "South Africa",
            year: 1947,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crowd::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&play::RULES, &self.play.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.play.on.get_mut(i) {
            *o = on;
        }
    }
}

impl Weavers {
    /// One exposure: the pen's new ink onto the paper, then a new cel over it.
    /// A drawing begins: its cels painted from the scene now (only the shapes; `shoot` puts them on film),
    /// so what each drawing shows never hangs on how often the screen is drawn.
    fn pose(&mut self) {
        self.cel_sky.shapes_over.clear();
        self.cel_paint.shapes_over.clear();
        self.posed = true;
        // the sun or moon on a cel under the drawing
        let mut cel = cel::Cel {
            p: &mut self.cel_sky,
            sheet: self.sheet,
            drawing: self.drawing,
            still: self.still,
        };
        let hour = self.play.day.hour;
        if let Some(u) = day::sun(hour) {
            cel.sky_disc(sky::sun(u, self.play.top), 0.34, [0.98, 0.86, 0.55, 1.0]);
        } else {
            let (m, r) = sky::moon(self.play.top);
            cel.sky_disc(m, r, [0.96, 0.95, 0.86, 1.0]);
        }
        let mut cel = cel::Cel {
            p: &mut self.cel_paint,
            sheet: self.sheet,
            drawing: self.drawing,
            still: self.still,
        };
        let play = &self.play;
        for b in &play.colony.birds {
            if !b.inside || b.feel != birds::Feel::Snug {
                cel.weaver(b);
            }
        }
        for b in &play.others {
            if !b.inside || b.feel != birds::Feel::Snug {
                cel.weaver(b);
            }
        }
        if play.on[1] {
            cel.lizard(&play.lizard);
            cel.falcon(&play.falcon);
        }
        cel.weaver(&play.me);
    }

    /// One exposure: the pen's new ink onto the paper, the sky's cel, the paper, the birds' cel.
    fn shoot(&mut self, ctx: &mut Ctx) {
        self.posed = false;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let clear = std::mem::take(&mut self.clear_paper).then_some([0.0, 0.0, 0.0, 0.0]);
        if clear.is_some() || !self.paper_ink.is_empty() {
            self.paper_ink
                .render(&ctx.gpu, &mut enc, &self.paper.view, self.paper.size, clear);
        }
        self.cel_sky.render(
            &ctx.gpu,
            &mut enc,
            &self.frame.view,
            self.frame.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        self.paper.composite(&mut enc, &self.frame.view);
        self.cel_paint
            .render(&ctx.gpu, &mut enc, &self.frame.view, self.frame.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

toy_kit::ios_shell!(Weavers);
