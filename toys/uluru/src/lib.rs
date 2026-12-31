//! Uluṟu (a working title): rain on the rock, seen from the sunset viewing area. A storm crosses the plain;
//! within minutes of heavy rain, water gathered on the rock's top pours off its face in falls down every
//! gully, the red rock goes dark burgundy, shining silver and black as it wets, the claypans at its foot
//! fill, and the burrowing frogs, woken when the water soaks down to them, call. When the rain stops the
//! falls stop soon after, and the rock dries back red (`rock.rs`). A finger brings a cloud over: it rains
//! where the cloud is, and the falls start and stop under it.
//!
//! Drawn as Bruce Petty drew his films (*Leisure*, Film Australia, Sydney, 1976): a quick, free pen line
//! and washes on transparencies laid on a glass plate lit from underneath, shot a frame at a time by a 16 mm
//! Bolex hanging above it (`plate.rs`, `plate.wgsl`, `camera.wgsl`). The place is kept to the public view:
//! the whole rock at a distance, no sensitive site drawn, no Aboriginal art style.

pub mod plate;
pub mod rock;
pub mod sound;

use plate::{Ink, Stroke, View};
use rock::{Rock, NX};
use sound::Sound;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// The sunset viewing area, Uluṟu-Kata Tjuṯa National Park (lon, lat), some 2.5 km west-north-west of the
/// rock.
pub const PLACE: (f64, f64) = (131.0128, -25.3368);

/// Drawings a second (shot on twos at 24 frames), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 2.0;
/// The most fingers that each lead a cloud.
const MAX_FINGERS: usize = 4;

pub struct Uluru {
    rock: Rock,
    view: View,
    field: Field,
    camera: Backdrop,
    stack: wgpu::TextureView,
    painter: Painter,
    strokes: Vec<Stroke>,
    texels: Vec<[f32; 4]>,
    sound: Sound,
    fingers: Vec<u64>,
    t: f64,
    drawn: Option<i64>,
    composed: bool,
    motion: bool,
    size: [u32; 2],
}

fn stack_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("uluru-plate"),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn view_of(ctx: &Ctx) -> View {
    View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
}

fn camera(ctx: &Ctx, stack: &wgpu::TextureView) -> Backdrop {
    Backdrop::textured(&ctx.gpu, "uluru-camera", include_str!("camera.wgsl"), stack)
}

impl Uluru {
    /// A finger's point (points) as the sky's (x, y) fractions; a touch on the rock or the plain brings the
    /// cloud over it, at a storm's height.
    fn sky_at(&self, e: &PointerEvent, ppp: f64) -> (f32, f32) {
        let (x, y) = self.view.sky([(e.x * ppp) as f32, (e.y * ppp) as f32]);
        let x = if x.is_finite() {
            x.clamp(-0.1, 1.1)
        } else {
            0.5
        };
        let y = if y.is_finite() { y } else { 0.25 };
        let top = (self.view.base / self.view.h) * 0.62;
        (x, if y > top { 0.24 } else { y.max(0.08) })
    }

    /// The new drawing: the pen's line and the washes' columns, from the rock as it is now.
    fn draw_plate(&mut self, d: i64) {
        let mut ink = Ink::new(self.view, d, &mut self.strokes);
        ink.plain();
        ink.rock();
        ink.falls(&self.rock);
        ink.pans(&self.rock);
        ink.frogs(&self.rock);
        for c in &self.rock.clouds {
            ink.rain(c);
        }
        for b in &self.rock.bolts {
            ink.bolt(b);
        }
        for c in &self.rock.clouds {
            ink.cloud(c);
        }
        plate::texels(&self.rock, &mut self.texels);
        self.drawn = Some(d);
        self.composed = false;
    }

    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        let v = self.view;
        let d = self.drawn.unwrap_or(0);
        self.field.upload(&ctx.gpu, &self.texels);
        let p = self.rock.pans;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [v.base, v.tall, v.k, (d % 997) as f32, p[0], p[1], p[2], 0.0],
        };
        self.field
            .render(&ctx.gpu, enc, &self.stack, self.size, &params, true);
        // the transparency sits a hair differently on the plate each time it is laid down
        let s = (d as u32).wrapping_mul(747_796_405);
        let jig = [
            ((s >> 8) % 7) as f32 / 6.0 - 0.5,
            ((s >> 16) % 7) as f32 / 6.0 - 0.5,
        ];
        let j = if self.motion { 0.8 * v.k } else { 0.0 };
        for st in &self.strokes {
            let a = [st.a[0] + jig[0] * j, st.a[1] + jig[1] * j];
            let b = [st.b[0] + jig[0] * j, st.b[1] + jig[1] * j];
            self.painter.line(a, b, st.r, 0.9, st.c);
        }
        self.painter
            .render(&ctx.gpu, enc, &self.stack, self.size, None);
        self.composed = true;
    }
}

impl Toy for Uluru {
    // (the field's and the camera's pipelines are made on threads of their own; `&` polls both)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready() & self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut rock = Rock::new();
        rock.open();
        let field = Field::new(
            &ctx.gpu,
            "uluru-plate",
            [NX as u32, 1],
            include_str!("plate.wgsl"),
            None,
        );
        let stack = stack_texture(ctx);
        let camera = camera(ctx, &stack);
        Ok(Uluru {
            rock,
            view: view_of(ctx),
            field,
            camera,
            stack,
            painter: Painter::new(&ctx.gpu),
            strokes: Vec::with_capacity(4096),
            texels: vec![[0.0; 4]; NX],
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            drawn: None,
            composed: false,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.view = view_of(ctx);
        self.stack = stack_texture(ctx);
        self.camera = camera(ctx, &self.stack);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.fingers.contains(&e.id) {
                    self.rock.release(e.id);
                } else if self.fingers.len() >= MAX_FINGERS {
                    return;
                } else {
                    self.fingers.push(e.id);
                }
                let (x, y) = self.sky_at(&e, ctx.ppp);
                self.rock.take(e.id, x, y);
                self.sound.thunder(x * 2.0 - 1.0);
                ctx.haptic();
            }
            Phase::Move => {
                if self.fingers.contains(&e.id) {
                    let (x, y) = self.sky_at(&e, ctx.ppp);
                    self.rock.lead(e.id, x, y);
                }
            }
            Phase::Up | Phase::Cancel => {
                self.fingers.retain(|f| *f != e.id);
                self.rock.release(e.id);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.rock.step(dt as f32);
        self.sound.hear(&self.rock.heard);
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (t * hz).floor() as i64;
        if self.drawn != Some(d) {
            self.draw_plate(d);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.drawn.is_none() {
            self.draw_plate(0);
        }
        if !self.composed {
            self.compose(ctx, &mut enc);
        }
        let m = if self.motion { 1.0 } else { 0.0 };
        // a stroke of lightning flashes the lamp up for one frame, then dies away (not with Reduce Motion;
        // never two flashes within `rock::FLASH_GAP`)
        let flash = self
            .rock
            .bolts
            .iter()
            .filter(|b| b.flash)
            .map(|b| {
                if b.age < 1.0 / 24.0 {
                    1.0
                } else {
                    (0.5 - (b.age - 1.0 / 24.0) / 0.2).max(0.0)
                }
            })
            .fold(0.0f32, f32::max)
            * m;
        let frame = (self.t * 24.0).floor() as f32 % 1009.0;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                frame * m,
                (self.drawn.unwrap_or(0) % 997) as f32,
                ctx.ppp as f32,
                m,
                flash,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.camera
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let p = self.rock.pans;
        let s = self.rock.soak;
        let sky: f32 = self.rock.clouds.iter().map(|c| c.water).sum();
        Some(format!(
            "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
            p[0], p[1], p[2], s[0], s[1], s[2], sky
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|x| x.parse::<f32>().ok())
            .filter(|x| x.is_finite())
            .collect();
        if v.len() >= 6 {
            for i in 0..3 {
                self.rock.pans[i] = v[i].clamp(0.0, 1.0);
                self.rock.soak[i] = v[i + 3].clamp(0.0, 1.0);
            }
        }
        // a clear sky saved comes back clear, the rock dry
        if v.len() == 7 && v[6] < 0.05 {
            self.rock.clear();
            self.fingers.clear();
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view;
        let k = v.k as f64;
        let pt = |x: f32, y: f32| [x as f64 / k, y as f64 / k];
        let top = v.top(0.5);
        let (pan, _) = v.pan(1, 0.5);
        vec![
            ("sky".into(), pt(v.w * 0.5, v.h * 0.22)),
            ("west".into(), pt(v.w * 0.18, v.h * 0.26)),
            ("east".into(), pt(v.w * 0.82, v.h * 0.24)),
            ("rock".into(), pt(top[0], top[1] + 0.3 * (v.base - top[1]))),
            ("pan".into(), pt(pan[0], pan[1])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 200.0])
        };
        Some(info::Demo::new(
            "Rain on Uluṟu. Drag a cloud over the rock.",
            vec![info::Stroke::drag(0.4, 2.6, at("west"), at("east"))],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Leisure",
            maker: "Bruce Petty",
            place: "Film Australia, Sydney",
            year: 1976,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Where does rain on bare rock go?",
            "Off the top in falls while it pours, gone soon after. Wet, the red turns burgundy, silver, black.",
            "Frogs buried for years wake when the water soaks down to them, and call. The rules are above.",
            "Touch the sky to bring a cloud. Drag it over the rock.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&rock::RULES, &self.rock.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.rock.on.get_mut(i) {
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
            "Leisure",
            "Bruce Petty, Film Australia, Sydney, 1976",
            "A quick pen and paint on transparencies over a lit glass plate, shot a frame at a time by a Bolex above.",
        ).at(151.21, -33.87)
        .see(
            "Read Petty on his animation machine",
            "https://artistprofile.com.au/bruce-petty/",
        ),
        Exhibit::sound(
            "Tully and the Moog",
            "Michael Carlos, Sydney, 1968–70",
            "Carlos, who scored Leisure, bought the Moog that Tully were the first Australian band to play live.",
        ).at(151.21, -33.87)
        .see(
            "Read about Tully",
            "https://en.wikipedia.org/wiki/Tully_(band)",
        ),
        Exhibit::real(
            "Rain on the rock",
            "Uluṟu-Kata Tjuṯa National Park",
            "Heavy rain pours off the bare rock in falls; it turns burgundy, silver and black, and frogs wake.",
        ).here()
        .see(
            "Read the park's page",
            "https://uluru.gov.au/discover/highlights/rain-on-rock/",
        ),
        Exhibit::place(
            "Uluṟu, from the sunset viewing area",
            "Northern Territory, Australia; Aṉangu land",
            "Aṉangu ask visitors not to film or photograph the rock's sensitive sites; the park's maps show them.",
        )
        .see(
            "Read how to respect culture there",
            "https://uluru.gov.au/things-do/activities/photography/",
        ),
    ]
}

toy_kit::ios_shell!(Uluru);
