//! Batumi (a working title): the raptor bottleneck at Batumi, Adjara, Georgia, seen from the count's
//! hilltop above Sakhalvasho. Each autumn more than a million birds of prey, nearly half of them honey
//! buzzards, are squeezed between the Black Sea and the Lesser Caucasus: they circle up in thermals in
//! great turning kettles, peel off the top and glide south to the next. A finger held on the land warms it
//! and a thermal rises there, which the birds find; a cloud dragged over a thermal shades its ground and the
//! kettle breaks. Drawn as Georgia's first animated film, *Argonauts* (Vladimir Mudzhiri with Lado
//! Gudiashvili, Tbilisi, 1935–36), was made: inked and painted cels in grey over an airbrushed board, shot on
//! twos in black and white; and heard as a three-voice Gurian song on its optical track.

pub mod airbrush;
pub mod birds;
pub mod camera;
pub mod drawings;
pub mod museum;
pub mod raster;
pub mod scene;
pub mod sky;
pub mod sound;
pub mod view;

use airbrush::Board;
use birds::{Flock, State};
use camera::{Camera, Cel, Mipped, Pipes};
use raster::Sheet;
use sky::Sky;
use sound::Sound;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::{View, SPEED};

/// The count's hilltop at Sakhalvasho (lon, lat).
pub const PLACE: (f64, f64) = (41.70, 41.71);

const RULES: [&str; 3] = [
    "Warm air rises",
    "Birds join kettles",
    "Shade stops thermals",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grab {
    Cloud(u32),
    Warm(u32),
    Sea,
}

/// Opening's work left (`Toy::warm`): the drawings, the board, the sky run ahead.
enum Stage {
    Drawings(usize),
    /// the model sheet as bytes, a band of rows a slice, then its mip levels, a band a slice
    Atlas(Box<Mipped>),
    Mips(Box<Mipped>),
    /// the cloud cels painted, the camera's shader read, then its pipelines with them
    Cels(Box<(Mipped, Sheet, usize)>),
    Shader(Box<[Mipped; 2]>),
    Camera(Box<(Pipes, [Mipped; 2])>),
    Board,
    Ahead(usize),
    Done,
}

pub struct Batumi {
    view: View,
    ppp: f64,
    px: [u32; 2],
    sky: Sky,
    flock: Flock,
    stage: Stage,
    drawings: Sheet,
    board: Option<Board>,
    camera: Option<Camera>,
    fingers: Vec<(u64, Grab, [f64; 2])>,
    fizzles: Vec<([f64; 2], f64)>,
    broken: Vec<u32>,
    sound: Sound,
    on: [bool; 3],
    t: f64,
    exposed: i64,
    dragged: f64,
    cels: Vec<Cel>,
    /// birds up in a cloud's base, photographed before the clouds
    behind: Vec<Cel>,
    clouds: Vec<Cel>,
    shadows: Vec<[f32; 5]>,
    still: bool,
}

/// A board painted again after a resize: at most this many rows a frame, in bands of `REPAINT_BAND`,
/// stopping once a frame has spent `REPAINT_S` seconds on it.
const REPAINT_ROWS: usize = 16;
const REPAINT_BAND: usize = 4;
const REPAINT_S: f64 = 0.002;

/// The atlas's rows made a warming slice (half as many of a mip's: each reads four).
const ATLAS_ROWS: usize = 384;

impl Batumi {
    /// The camera's warming stages, from the drawings' atlas to the camera made.
    fn make_camera(&mut self, ctx: &mut Ctx) {
        match self.stage {
            // each band a few milliseconds: the warming is shared with a browser's one thread
            Stage::Atlas(ref mut atlas) => {
                if atlas.first_rows(&self.drawings, ATLAS_ROWS) {
                    self.drawings = Sheet::new(1, 1);
                    self.stage = Stage::Mips(self.take_atlas());
                }
            }
            Stage::Mips(ref mut atlas) => {
                if atlas.mip_rows(ATLAS_ROWS / 2) && atlas.levels() >= 4 {
                    let atlas = *self.take_atlas();
                    self.stage = Stage::Cels(Box::new((atlas, airbrush::cels_sheet(), 0)));
                }
            }
            Stage::Cels(ref mut making) if making.2 < airbrush::CEL_STEPS => {
                airbrush::cels_step(&mut making.1, making.2);
                making.2 += 1;
            }
            Stage::Cels(_) => {
                let Stage::Cels(making) = std::mem::replace(&mut self.stage, Stage::Done) else {
                    unreachable!("the stage is the cels'")
                };
                let (atlas, sheet, _) = *making;
                self.stage = Stage::Shader(Box::new([atlas, Mipped::of(&sheet, 3)]));
            }
            Stage::Shader(_) => {
                let Stage::Shader(sheets) = std::mem::replace(&mut self.stage, Stage::Done) else {
                    unreachable!("the stage is the shader's")
                };
                self.stage = Stage::Camera(Box::new((Pipes::new(&ctx.gpu), *sheets)));
            }
            Stage::Camera(ref mut making) => {
                if making.0.step(&ctx.gpu) {
                    let Stage::Camera(making) = std::mem::replace(&mut self.stage, Stage::Board)
                    else {
                        unreachable!("the stage is the camera's")
                    };
                    let (pipes, [atlas, cels]) = *making;
                    self.camera = Some(Camera::new(&ctx.gpu, self.px, pipes, &atlas, &cels));
                }
            }
            _ => {}
        }
    }

    /// The drawings' atlas, taken from the stage that holds it.
    fn take_atlas(&mut self) -> Box<Mipped> {
        match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Atlas(m) | Stage::Mips(m) => m,
            _ => unreachable!("the stage holds the atlas"),
        }
    }

    fn finish_board(&mut self, ctx: &mut Ctx) {
        if let (Some(b), Some(cam)) = (&self.board, &mut self.camera) {
            if b.done {
                cam.set_board(&ctx.gpu, b.w, b.h, &b.texels());
                self.board = None;
                self.exposed = -1;
            }
        }
    }

    /// A board being painted again for a new screen: a few bands of rows a frame, as many as fit in
    /// `REPAINT_S` (all `REPAINT_ROWS` in the headless check, which has no work clock); the pen work in a
    /// frame of its own.
    fn repaint(&mut self, ctx: &mut Ctx) {
        let Some(b) = &mut self.board else { return };
        let start = toy_kit::work_clock();
        let mut rows = 0;
        while rows < REPAINT_ROWS {
            if b.slice(REPAINT_BAND) {
                self.finish_board(ctx);
                return;
            }
            rows += REPAINT_BAND;
            if b.sprayed() {
                return;
            }
            if let (Some(a), Some(now)) = (start, toy_kit::work_clock()) {
                if now - a >= REPAINT_S {
                    return;
                }
            }
        }
    }

    /// One step of the sky and the birds: `real` seconds of ours.
    fn run(&mut self, real: f64) {
        let mut left = real * SPEED;
        while left > 1e-6 {
            let dt = left.min(0.4);
            left -= dt;
            self.sky.run(dt, &self.view);
            self.flock.run(
                &self.sky,
                &self.view,
                dt,
                real * dt / (real * SPEED).max(1e-9),
            );
        }
    }

    /// A kettle whose thermal has given out under the birds: the song falls.
    fn breaks(&mut self) {
        for t in &self.sky.thermals {
            if t.w < 1.0
                && !self.broken.contains(&t.id)
                && self.flock.kettle(&self.sky, t.id).0 >= 6
            {
                self.broken.push(t.id);
                self.sound.broke();
            }
        }
        let ids: Vec<u32> = self.sky.thermals.iter().map(|t| t.id).collect();
        self.broken.retain(|id| ids.contains(id));
    }

    fn voice(&mut self) {
        let mut circling = 0;
        let mut lead = (0usize, 0.0f64, 0.0f64);
        for t in &self.sky.thermals {
            let (n, h) = self.flock.kettle(&self.sky, t.id);
            circling += n;
            if n > lead.0 {
                lead = (n, h, t.x / t.z);
            }
        }
        let warm = self
            .sky
            .thermals
            .iter()
            .filter(|t| t.finger.is_some())
            .map(|t| (0.35 + t.held / 12.0).min(1.0))
            .fold(0.0, f64::max);
        self.sound.set(
            (circling as f32 / 70.0).min(1.0),
            lead.1 as f32,
            (lead.2 / self.view.half_a()) as f32,
            warm as f32,
            self.dragged.min(1.0) as f32,
            0.3,
        );
        for p in std::mem::take(&mut self.flock.peeled) {
            self.sound.peel(p);
        }
    }

    fn cloud_at(&self, s: [f64; 2]) -> Option<u32> {
        let mut best: Option<(f64, u32)> = None;
        for c in &self.sky.clouds {
            let Some(p) = self.view.project([c.x, c.y + 0.12 * c.size, c.z]) else {
                continue;
            };
            let half = 0.6 * c.size * (0.35 + 0.65 * c.grown) * self.view.f / c.z;
            let d = ((s[0] - p[0]) / half.max(30.0)).hypot((s[1] - p[1]) / (0.6 * half).max(30.0));
            if d < 1.2 && best.is_none_or(|b| d < b.0) {
                best = Some((d, c.id));
            }
        }
        best.map(|b| b.1)
    }

    fn down(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let s = [e.x, e.y];
        if let Some(id) = self.cloud_at(s) {
            if let Some(c) = self.sky.clouds.iter_mut().find(|c| c.id == id) {
                c.finger = Some(e.id);
            }
            self.fingers.push((e.id, Grab::Cloud(id), s));
            return;
        }
        match self.view.ground(s) {
            Some(g) => {
                // warm ground already rising nearby: the finger warms it more
                let near = self.sky.thermals.iter().position(|t| {
                    ((t.x - g[0]).powi(2) + (t.z - g[2]).powi(2)).sqrt() < 0.12 * g[2]
                });
                let id = match near {
                    Some(i) => self.sky.thermals[i].id,
                    None => self.sky.add_thermal(g[0], g[2], g[1], 1.2),
                };
                if let Some(t) = self.sky.thermals.iter_mut().find(|t| t.id == id) {
                    t.finger = Some(e.id);
                    t.w = t.w.max(1.0);
                    t.life = t.life.max(t.age + 150.0);
                }
                ctx.haptic();
                self.fingers.push((e.id, Grab::Warm(id), s));
            }
            None => {
                // the sea and the sky don't warm: a shimmer that comes to nothing
                self.fizzles.push((s, self.t));
                if self.fizzles.len() > 6 {
                    self.fizzles.remove(0);
                }
                self.fingers.push((e.id, Grab::Sea, s));
            }
        }
    }

    fn moved(&mut self, e: &PointerEvent) {
        let Some(k) = self.fingers.iter().position(|f| f.0 == e.id) else {
            return;
        };
        let (_, grab, last) = self.fingers[k];
        self.fingers[k].2 = [e.x, e.y];
        if let Grab::Cloud(id) = grab {
            let (a, b) = self.view.ab([e.x, e.y]);
            if let Some(c) = self.sky.clouds.iter_mut().find(|c| c.id == id) {
                // the cloud keeps its height: the finger moves it about on that level
                let z = if b < -0.03 {
                    (c.y + 0.12 * c.size - view::EYE) / -b
                } else {
                    c.z
                };
                c.z = z.clamp(900.0, 6000.0);
                c.x = a * c.z;
            }
            let d = ((e.x - last[0]).powi(2) + (e.y - last[1]).powi(2)).sqrt();
            self.dragged = (self.dragged + d / 60.0).min(1.5);
        }
    }

    fn lifted(&mut self, e: &PointerEvent) {
        let Some(k) = self.fingers.iter().position(|f| f.0 == e.id) else {
            return;
        };
        let (_, grab, _) = self.fingers.remove(k);
        // another finger still on the same cloud or warm ground keeps holding it
        let still = self.fingers.iter().find(|f| f.1 == grab).map(|f| f.0);
        match grab {
            Grab::Cloud(id) => {
                if let Some(c) = self.sky.clouds.iter_mut().find(|c| c.id == id) {
                    c.finger = still;
                }
            }
            Grab::Warm(id) => {
                if let Some(t) = self.sky.thermals.iter_mut().find(|t| t.id == id) {
                    t.finger = still;
                    if still.is_none() {
                        t.life = t.age + 120.0 + 25.0 * t.held;
                    }
                }
            }
            Grab::Sea => {}
        }
    }

    /// A point on the plain ahead (for the demo and the plans).
    fn plain(&self) -> [f64; 2] {
        let a = 0.75 * self.view.half_a();
        let b = view::shore(a) + 0.5 * (view::fore(a) - view::shore(a));
        self.view.at(a, b)
    }
}

impl Toy for Batumi {
    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum::labels()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let pts = ctx.points();
        let view = View::of(pts[0], pts[1]);
        let [aw, ah] = drawings::atlas_size();
        let mut toy = Batumi {
            view,
            ppp: ctx.ppp,
            px: [ctx.width, ctx.height],
            sky: Sky::new(),
            flock: Flock::new(),
            stage: Stage::Drawings(0),
            drawings: Sheet::new(aw, ah),
            board: Some(Board::new([ctx.width, ctx.height], ctx.ppp)),
            camera: None,
            fingers: Vec::new(),
            fizzles: Vec::new(),
            broken: Vec::new(),
            sound: Sound::default(),
            on: [true; 3],
            t: 0.0,
            exposed: -1,
            dragged: 0.0,
            cels: Vec::with_capacity(camera::MAX_CELS),
            behind: Vec::new(),
            clouds: Vec::new(),
            shadows: Vec::new(),
            still: ctx.reduce_motion,
        };
        scene::open(&mut toy.sky, &mut toy.flock, &view);
        Ok(toy)
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        let per = drawings::KINDS * drawings::POSES * drawings::HEADINGS;
        let total = drawings::ELEVS.len() * per;
        match self.stage {
            Stage::Drawings(i) => {
                let end = (i + 24).min(total);
                for c in i..end {
                    let e = c / per;
                    let k = c % per / (drawings::POSES * drawings::HEADINGS);
                    let p = c / drawings::HEADINGS % drawings::POSES;
                    let j = c % drawings::HEADINGS;
                    drawings::draw(&mut self.drawings, e, k, p, j);
                }
                self.stage = if end >= total {
                    Stage::Atlas(Box::new(Mipped::begin(&self.drawings)))
                } else {
                    Stage::Drawings(end)
                };
            }
            Stage::Atlas(_)
            | Stage::Mips(_)
            | Stage::Cels(_)
            | Stage::Shader(_)
            | Stage::Camera(_) => self.make_camera(ctx),
            Stage::Board => {
                let done = self.board.as_mut().is_none_or(|b| b.slice(20));
                if done {
                    self.finish_board(ctx);
                    self.stage = Stage::Ahead(0);
                }
            }
            Stage::Ahead(i) => {
                // the kettle has been turning a while when we arrive
                self.run(0.25);
                self.flock.peeled.clear();
                self.stage = if i >= 16 {
                    Stage::Done
                } else {
                    Stage::Ahead(i + 1)
                };
            }
            Stage::Done => {}
        }
        matches!(self.stage, Stage::Done)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let pts = ctx.points();
        self.view = View::of(pts[0], pts[1]);
        self.ppp = ctx.ppp;
        if self.px != [ctx.width, ctx.height] {
            self.px = [ctx.width, ctx.height];
            if let Some(cam) = &mut self.camera {
                cam.resize(&ctx.gpu, self.px);
            }
            self.board = Some(Board::new(self.px, ctx.ppp));
            self.exposed = -1;
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                // a second Down for a finger already held: let the first go before taking it again
                self.lifted(&e);
                if self.fingers.len() < 5 {
                    self.down(ctx, &e);
                }
            }
            Phase::Move => self.moved(&e),
            Phase::Up | Phase::Cancel => self.lifted(&e),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.still = ctx.reduce_motion;
        let dt = dt.clamp(0.0, 0.1);
        if !matches!(self.stage, Stage::Drawings(_)) {
            self.repaint(ctx);
        }
        if !matches!(self.stage, Stage::Done) {
            return;
        }
        self.run(dt);
        self.breaks();
        self.dragged = (self.dragged - dt * 2.0).max(0.0);
        self.fizzles.retain(|f| t - f.1 < 1.0);
        self.voice();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(cam) = &self.camera else {
            clear(ctx, target);
            return;
        };
        if !cam.has_board() {
            clear(ctx, target);
            return;
        }
        // a new drawing twelve times a second: the film shot on twos
        let drawing = (self.t * 12.0).floor() as i64;
        if drawing != self.exposed {
            self.exposed = drawing;
            self.cels.clear();
            self.clouds.clear();
            self.shadows.clear();
            scene::airbrushed(
                &self.sky,
                &self.view,
                self.ppp,
                &self.fizzles,
                self.t,
                &mut self.clouds,
                &mut self.shadows,
            );
            self.behind.clear();
            self.flock
                .cels(&self.view, self.ppp, &mut self.behind, &mut self.cels);
            cam.expose(
                &ctx.gpu,
                &self.shadows,
                &self.behind,
                &self.clouds,
                &self.cels,
            );
        }
        let frame = (self.t * 24.0).floor().max(0.0) as u64;
        cam.project(&ctx.gpu, target, self.t, frame, self.still);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut a = vec![("plain".to_string(), self.plain())];
        let sea = self.view.at(
            0.6 * self.view.half_a(),
            0.5 * (view::HORIZON + view::shore(0.1)),
        );
        a.push(("sea".into(), sea));
        let mut clouds: Vec<&sky::Cloud> = self.sky.clouds.iter().collect();
        clouds.sort_by(|p, q| p.z.partial_cmp(&q.z).unwrap_or(std::cmp::Ordering::Equal));
        // the nearest cloud in view
        let caps: Vec<u32> = self.sky.thermals.iter().filter_map(|t| t.cloud).collect();
        let seen = clouds
            .iter()
            .filter(|c| !caps.contains(&c.id))
            .find_map(|c| {
                self.view
                    .project([c.x, c.y + 0.12 * c.size, c.z])
                    .filter(|p| p[1] > 20.0 && p[0] > 10.0 && p[0] < self.view.w - 10.0)
            });
        if let Some(p) = seen {
            a.push(("cloud".into(), [p[0], p[1]]));
        }
        if let Some(t) = self
            .sky
            .thermals
            .iter()
            .max_by(|p, q| p.w.partial_cmp(&q.w).unwrap_or(std::cmp::Ordering::Equal))
        {
            if let Some(p) = self.view.project([t.x, t.ground, t.z]) {
                a.push(("kettle".into(), [p[0], p[1]]));
            }
            // where a cloud's shadow falls on the kettle's ground
            let y = sky::CLOUD_BASE + 60.0;
            if let Some(p) = self
                .view
                .project([t.x - 0.08 * y, y + 60.0, t.z + sky::SUN * y])
            {
                a.push(("above kettle".into(), [p[0], p[1].max(0.06 * self.view.h)]));
            }
        }
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(
            "Raptors ride thermals south. Hold the land to warm it.",
            vec![info::Stroke::hold(0.4, 2.6, self.plain())],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Each autumn a million birds of prey pass Batumi, squeezed between the Black Sea and the mountains.",
            "They soar, not flap: they circle up in a thermal, rising warm air, then glide south, to the left, to the next.",
            "Hold the land to warm a thermal. Drag a cloud over one to shade it out.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Argonauts",
            maker: "Vladimir Mudzhiri and Lado Gudiashvili",
            place: "Georgian State Film, Tbilisi",
            year: 1936,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        self.sky.rises = self.on[0];
        self.flock.follow = self.on[1];
        self.sky.shade = self.on[2];
    }
}

fn clear(ctx: &mut Ctx, target: &wgpu::TextureView) {
    let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
    {
        let _pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("batumi clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.55,
                        g: 0.55,
                        b: 0.54,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    }
    ctx.gpu.queue.submit([enc.finish()]);
}

/// How many birds are circling (for checks).
pub fn circling(t: &Batumi) -> usize {
    t.flock
        .birds
        .iter()
        .filter(|b| b.state == State::Circle)
        .count()
}

toy_kit::ios_shell!(Batumi);
