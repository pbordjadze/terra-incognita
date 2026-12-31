//! Battir (a working title): the terraced valley below the village of Battir, south-west of Jerusalem,
//! Palestine. Its springs run day and night into a stone pool, the "Roman pool"; each morning the pool is
//! let down the channels to one family's terraces, and the eight families take the days in turn, so a week
//! in Battir lasts eight days, a stick in the pool measuring each share (`valley.rs`). It opens at a
//! sunrise with the pool just let down, the water already on its way down the channel; the plots green
//! and wilt in turn over the eight days, the light dissolving from day to night and back.
//!
//! Shown as Khalil Raad's lantern slides were shown: photographs printed on glass at his studio on Jaffa
//! Road, Jerusalem, toned sepia and coloured by hand, in a lantern (`slide.wgsl`, `projector.wgsl`), the
//! day and night plates dissolving one into the other, and what moves on slipping glasses slid over them
//! (`glass.rs`). A touch anywhere answers (`life.rs`): the pool opens or shuts, a plot takes the water, a
//! tree drops its olives and its sparrows, a house opens its door, the ground flushes its partridges.

pub mod glass;
pub mod life;
pub mod scene;
pub mod sound;
pub mod valley;

use glass::Pen;
use life::Life;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use valley::{Event, Valley, PLOTS};

/// Battir's spring and pool, the old village (lon, lat).
pub const PLACE: (f64, f64) = (35.1376, 31.7303);

/// The slides are made at half the screen's pixels: a lantern's projection is soft.
const SLIDE: f32 = 0.5;
/// How often the photograph itself is printed again (the pool's level, the soil), a second.
const PRINTS: f64 = 6.0;

/// The lantern's opening on the screen, px.
#[derive(Clone, Copy)]
struct View {
    r: [f32; 4],
    slide: [u32; 2],
}

impl View {
    fn of(w: u32, h: u32, ppp: f32) -> View {
        let (w, h) = (w as f32, h as f32);
        let side = (0.035 * w).max(6.0 * ppp);
        let r = [side, 0.085 * h, w - side, h - 0.045 * h];
        let slide = [
            (((r[2] - r[0]) * SLIDE) as u32).max(16),
            (((r[3] - r[1]) * SLIDE) as u32).max(16),
        ];
        View { r, slide }
    }

    /// A point on screen (px) as the slide's (u, v).
    fn q(&self, px: [f32; 2]) -> [f32; 2] {
        [
            (px[0] - self.r[0]) / (self.r[2] - self.r[0]),
            (px[1] - self.r[1]) / (self.r[3] - self.r[1]),
        ]
    }

    /// The slide's (u, v) on screen, points.
    fn pt(&self, q: [f32; 2], ppp: f64) -> [f64; 2] {
        [
            (self.r[0] + q[0] * (self.r[2] - self.r[0])) as f64 / ppp,
            (self.r[1] + q[1] * (self.r[3] - self.r[1])) as f64 / ppp,
        ]
    }

    fn aspect(&self) -> f32 {
        (self.r[3] - self.r[1]) / (self.r[2] - self.r[0])
    }
}

pub struct Battir {
    valley: Valley,
    life: Life,
    view: View,
    plate: wgpu::Texture,
    plate_view: wgpu::TextureView,
    scene: wgpu::Texture,
    scene_view: wgpu::TextureView,
    print: Field,
    lantern: Backdrop,
    painter: Painter,
    plants: Vec<(usize, [f32; 2])>,
    cells: Vec<[f32; 4]>,
    sound: sound::Sound,
    t: f64,
    printed: Option<i64>,
    motion: bool,
    size: [u32; 2],
    ppp: f64,
}

fn slide_texture(ctx: &Ctx, v: &View, label: &str) -> wgpu::Texture {
    ctx.gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: v.slide[0],
            height: 2 * v.slide[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: ctx.gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn print_field(ctx: &Ctx) -> Field {
    let body = format!("{}\n{}", scene::wgsl(), include_str!("slide.wgsl"));
    Field::new(&ctx.gpu, "battir-slide", [16, 1], &body, None)
}

/// What a touch lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Stick,
    Pool,
    Tower,
    Plot(usize),
    House(usize),
    Olive(usize),
    Goat,
    Rail,
    Sky,
    Ground,
}

impl Battir {
    fn hit(&self, q: [f32; 2]) -> Hit {
        if let Some(h) = self.hit_works(q) {
            return h;
        }
        let a = self.view.aspect();
        if let Some(h) = self.life.house_at(q) {
            return Hit::House(h);
        }
        if let Some(o) = self.life.olive_at(q, a) {
            return Hit::Olive(o);
        }
        if self
            .life
            .goats
            .iter()
            .any(|g| (g.p[0] - q[0]).hypot((g.p[1] - q[1]) * a) < 0.04)
        {
            return Hit::Goat;
        }
        if q[1] > scene::RAIL - 0.04 {
            return Hit::Rail;
        }
        if q[1] < scene::HILLS + 0.02 {
            return Hit::Sky;
        }
        Hit::Ground
    }

    /// The water's works under q, first: the stick, the pool, the tower, a plot.
    fn hit_works(&self, q: [f32; 2]) -> Option<Hit> {
        let p = scene::POOL;
        if (q[0] - scene::STICK).abs() < 0.02 && q[1] > p[1] - 0.02 && q[1] < p[3] {
            return Some(Hit::Stick);
        }
        if q[0] > p[0] - 0.02 && q[0] < p[2] + 0.02 && q[1] > p[1] - 0.01 && q[1] < p[3] + 0.012 {
            return Some(Hit::Pool);
        }
        let tb = scene::tower_base();
        if (q[0] - scene::TOWER.0).abs() < 0.045 && q[1] > tb - 0.075 && q[1] < tb + 0.01 {
            return Some(Hit::Tower);
        }
        for plot in 0..PLOTS {
            let (u0, u1) = scene::plot_span(plot);
            let (top, bottom) = scene::plot_rows(plot, q[0]);
            if q[0] > u0 - 0.01 && q[0] < u1 + 0.01 && q[1] > top - 0.012 && q[1] < bottom {
                return Some(Hit::Plot(plot));
            }
        }
        None
    }

    fn touch(&mut self, ctx: &mut Ctx, q: [f32; 2]) {
        let night = self.valley.light() < 0.5;
        let a = self.view.aspect();
        match self.hit(q) {
            Hit::Stick => {
                self.life.read_stick();
                ctx.feel(Haptic::Tick);
            }
            Hit::Pool => {
                self.valley.toggle();
                self.life.ring(q);
                ctx.feel(Haptic::Firm);
            }
            Hit::Tower => {
                self.life.tower(night);
                ctx.feel(Haptic::Tick);
            }
            Hit::Plot(p) => {
                self.valley.divert(p);
                ctx.feel(Haptic::Soft);
            }
            Hit::House(h) => {
                self.life.house(h, night);
                ctx.feel(Haptic::Tick);
            }
            Hit::Olive(o) => {
                self.life.shake_olive(o);
                ctx.feel(Haptic::Soft);
            }
            Hit::Goat => {
                self.life.goat_at(q, a);
                ctx.feel(Haptic::Tick);
            }
            Hit::Rail => {
                self.life.call_train();
                ctx.feel(Haptic::Soft);
            }
            Hit::Sky => {
                self.life.swifts(q);
                ctx.feel(Haptic::Tick);
            }
            Hit::Ground => {
                self.life.flush(q);
                ctx.feel(Haptic::Soft);
            }
        }
    }

    fn feel_events(&mut self, ctx: &mut Ctx) {
        // (nothing buzzes before a finger has had a moment to touch)
        if self.t < 1.5 {
            return;
        }
        let mut strongest: Option<Haptic> = None;
        for e in &self.valley.events {
            let h = match e {
                Event::Outlet(true) => Some(Haptic::Soft),
                Event::Drinks(_) => Some(Haptic::Tick),
                _ => None,
            };
            if let Some(h) = h {
                if strongest.is_none_or(|s| (h as u8) > (s as u8)) {
                    strongest = Some(h);
                }
            }
        }
        if let Some(h) = strongest {
            ctx.feel(h);
        }
    }

    /// The photograph's numbers for its shader: each plot's soil, the water down the spine.
    fn print_cells(&mut self) {
        let v = &self.valley;
        for p in 0..PLOTS {
            self.cells[p] = [v.moist[p], v.turgor[p], v.slump[p], v.runoff[p]];
        }
        for j in 0..valley::TERRACES {
            self.cells[8 + j] = [v.spine[j], 0.0, 0.0, 0.0];
        }
    }

    fn print(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        self.print_cells();
        self.print.upload(&ctx.gpu, &self.cells);
        let k = self.view.slide[0] as f32 / 400.0;
        let walls = if self.valley.on[valley::WALLS] {
            1.0
        } else {
            0.0
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.valley.pool,
                self.valley.out,
                k,
                walls,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        let size = [self.view.slide[0], 2 * self.view.slide[1]];
        self.print
            .render(&ctx.gpu, enc, &self.plate_view, size, &params, true);
    }

    /// The slipping glasses over both plates.
    fn glasses(&mut self) {
        let t = self.t as f32;
        let light = self.valley.light();
        for night in [false, true] {
            // a plate the lanterns show none of needs no glass laid on it
            if (night && light > 0.999) || (!night && light < 0.001) {
                continue;
            }
            let mut pen = Pen {
                zoom: 1.0,
                painter: &mut self.painter,
                w: self.view.slide[0] as f32,
                h: self.view.slide[1] as f32,
                night,
                t,
            };
            glass::night(&mut pen, &self.life, &self.valley);
            glass::pool(&mut pen, &self.valley, &self.life);
            glass::water(&mut pen, &self.valley);
            glass::plants(&mut pen, &self.valley, &self.plants);
            glass::olives(&mut pen, &self.life);
            glass::keeper(&mut pen, &self.valley);
            glass::tower(&mut pen, &self.life);
            glass::train(&mut pen, &self.life);
            glass::creatures(&mut pen, &self.life);
        }
    }

    fn rebuild(&mut self, ctx: &Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.view = View::of(ctx.width, ctx.height, ctx.ppp as f32);
        self.plate = slide_texture(ctx, &self.view, "battir-plate");
        self.plate_view = self.plate.create_view(&Default::default());
        self.scene = slide_texture(ctx, &self.view, "battir-glass");
        self.scene_view = self.scene.create_view(&Default::default());
        self.lantern = Backdrop::textured(
            &ctx.gpu,
            "battir-lantern",
            include_str!("projector.wgsl"),
            &self.scene_view,
        );
        self.printed = None;
    }
}

impl Toy for Battir {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.print.ready() & self.lantern.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = View::of(ctx.width, ctx.height, ctx.ppp as f32);
        let plate = slide_texture(ctx, &view, "battir-plate");
        let plate_view = plate.create_view(&Default::default());
        let scene = slide_texture(ctx, &view, "battir-glass");
        let scene_view = scene.create_view(&Default::default());
        let lantern = Backdrop::textured(
            &ctx.gpu,
            "battir-lantern",
            include_str!("projector.wgsl"),
            &scene_view,
        );
        let valley = Valley::opening();
        let sound = sound::Sound::default();
        Ok(Battir {
            valley,
            life: Life::new(),
            view,
            plate,
            plate_view,
            scene,
            scene_view,
            print: print_field(ctx),
            lantern,
            painter: Painter::new(&ctx.gpu),
            plants: scene::plants(),
            cells: vec![[0.0; 4]; 16],
            sound,
            t: 0.0,
            printed: None,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.rebuild(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Phase::Down {
            return;
        }
        let px = [(e.x * ctx.ppp) as f32, (e.y * ctx.ppp) as f32];
        let q = self.view.q(px);
        if !(q[0].is_finite() && q[1].is_finite())
            || q[0] < -0.05
            || q[0] > 1.05
            || q[1] < -0.05
            || q[1] > 1.05
        {
            return;
        }
        self.touch(ctx, [q[0].clamp(0.0, 1.0), q[1].clamp(0.0, 1.0)]);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        // the valley opens on the day's family's phrase on the reed, a breath after the slide comes up
        if self.t < 0.5 && t >= 0.5 {
            self.sound.dawn(self.valley.family());
        }
        self.t = t;
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.valley.step(dt);
        self.life.step(dt, 0.4);
        self.feel_events(ctx);
        self.sound.hear(&self.valley.events, &self.life.sounds);
        self.valley.events.clear();
        self.life.sounds.clear();
        let flow: f32 =
            self.valley.spine.iter().sum::<f32>() + self.valley.branch.iter().sum::<f32>();
        let train = self
            .life
            .train
            .as_ref()
            .map(|tr| (tr.x * 2.0 - 1.0).clamp(-1.0, 1.0));
        self.sound
            .levels(flow, self.valley.out, 1.0 - self.valley.light(), train);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let n = (self.t * PRINTS).floor() as i64;
        if self.printed != Some(n) {
            self.print(ctx, &mut enc);
            self.printed = Some(n);
        }
        let extent = wgpu::Extent3d {
            width: self.view.slide[0],
            height: 2 * self.view.slide[1],
            depth_or_array_layers: 1,
        };
        enc.copy_texture_to_texture(
            self.plate.as_image_copy(),
            self.scene.as_image_copy(),
            extent,
        );
        self.glasses();
        let size = [self.view.slide[0], 2 * self.view.slide[1]];
        self.painter
            .render(&ctx.gpu, &mut enc, &self.scene_view, size, None);
        let r = self.view.r;
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                r[0],
                r[1],
                r[2],
                r[3],
                self.valley.light(),
                self.t as f32 % 1000.0,
                ctx.ppp as f32,
                m,
            ],
        };
        self.lantern
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.valley.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.valley.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = &self.view;
        let ppp = self.ppp;
        let p = scene::POOL;
        let mut out = vec![
            (
                "pool".to_string(),
                v.pt([(p[0] + p[2]) * 0.45, (p[1] + p[3]) * 0.5 + 0.004], ppp),
            ),
            (
                "stick".into(),
                v.pt([scene::STICK, (p[1] + p[3]) * 0.5], ppp),
            ),
            (
                "tower".into(),
                v.pt(
                    [
                        scene::TOWER.0,
                        scene::riser(scene::TOWER.1 as f32, scene::TOWER.0) + 0.02,
                    ],
                    ppp,
                ),
            ),
            ("rail".into(), v.pt([0.3, scene::RAIL + 0.01], ppp)),
            ("sky".into(), v.pt([0.3, 0.07], ppp)),
            ("ground".into(), v.pt([0.25, scene::RAIL - 0.06], ppp)),
        ];
        for plot in 0..PLOTS {
            let (u0, u1) = scene::plot_span(plot);
            let u = (u0 + u1) * 0.5;
            let (a, b) = scene::plot_rows(plot, u);
            out.push((format!("plot{plot}"), v.pt([u, (a + b) * 0.5], ppp)));
        }
        if let Some(h) = self.life.houses().first() {
            let h = h.r;
            out.push((
                "house".into(),
                v.pt([(h[0] + h[2]) * 0.5, (h[1] + h[3]) * 0.5], ppp),
            ));
        }
        if let Some(o) = self
            .life
            .olives()
            .iter()
            .find(|o| o.at[1] > 0.7 && o.at[0] > 0.3)
        {
            out.push(("olive".into(), v.pt([o.at[0], o.at[1] - 0.02], ppp)));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 300.0])
        };
        Some(info::Demo::new(
            "Battir's spring, shared in turn. Tap a plot to send it water.",
            vec![info::Stroke::tap(0.6, at("plot6"))],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Lantern slides of Palestine",
            maker: "Khalil Raad",
            place: "Jaffa Road, Jerusalem",
            year: 1930,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Battir's springs fill a stone pool all night. Each morning it goes down the channels to one family's terraces.",
            "Why keep it overnight? So it goes down with force enough to reach the lowest terrace.",
            "Eight families take the days in turn, so a week here lasts eight days. The rules are above.",
            "Tap the pool to open or shut it, a plot to send it the water. Tap anything else too.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&valley::RULES, &self.valley.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.valley.on.get_mut(i) {
            *r = on;
        }
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Lantern slides of Palestine",
            "Khalil Raad, Jaffa Road, Jerusalem, 1930",
            "Photographs printed on glass to be shown by lantern. His studio sold its views in black, colour and sepia.",
        )
        .at(35.2229, 31.7806)
        .see("Read about Khalil Raad", "https://www.jerusalemstory.com/en/bio/khalil-raad"),
        Exhibit::sound(
            "The mijwiz",
            "the Levant: Palestine, Syria, Lebanon, Jordan",
            "Two short cane pipes with reeds, played together on one unbroken breath.",
        )
        .here()
        .see("Read about the mijwiz", "https://en.wikipedia.org/wiki/Mijwiz"),
        Exhibit::real(
            "A week of eight days",
            "Battir, Palestine",
            "The springs fill the Roman pool. Eight families share it in turn, every eight days, a stick measuring its depth.",
        )
        .here()
        .see("Read UNESCO's page", "https://whc.unesco.org/en/list/1492"),
        Exhibit::place(
            "Battir",
            "south-west of Jerusalem, Palestine",
            "Its irrigated terraces are worked mostly by women. Ask for a Battiri aubergine.",
        )
        .see("Read about Battir", "https://en.wikipedia.org/wiki/Battir"),
    ]
}

toy_kit::ios_shell!(Battir);
