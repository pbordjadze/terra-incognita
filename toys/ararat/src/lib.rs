//! Ararat (a working title): Masis and Sis seen from the Cascade in Yerevan, across the Ararat plain, with
//! a west wind crossing them. The wind lifts over the mountain and, the air being stable, bounces on behind
//! it in standing waves; where it rises past its dew point a lenticular cloud forms and stands still while
//! the wind blows straight through it, made at its upwind edge and evaporated at its downwind one, and the
//! moist layers of the air stack the crests into plates and Ararat's cap (`air.rs`). A finger drags the wind
//! (the wavelength stretches, the plates slide downstream and restack) or holds to add moisture
//! (plates thicken, a stack forms).
//!
//! Drawn as Robert Sahakyants drew at Armenfilm (Yerevan, 1970s–80s): cel animation, every drawing made new
//! so that one shape flows into the next (`cel.rs`): the board painted once in flat gouache, the cloud cel
//! redrawn twelve times a second, inked on its front and painted on its back, under a rostrum camera on 35 mm
//! (`camera.wgsl`).

pub mod air;
pub mod cel;
pub mod sound;

use air::Air;
use cel::{Cel, Puff, Stroke, View, NX, NZ};
use sound::Sound;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is seen from: the Cascade, Yerevan (lon, lat); Ararat stands 65 km south.
pub const PLACE: (f64, f64) = (44.5152, 40.1913);

/// Drawings a second (shot on twos at 24 frames), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 3.0;
/// A touch that moves less than this (points) is a breath, more a drag of the wind.
const STILL_PT: f64 = 10.0;
/// The wind a point of drag gives (m/s): downwind (left) blows harder.
const WIND_PER_PT: f32 = 0.085;

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    moved: bool,
    held: f32,
    puff: f32,
}

pub struct Ararat {
    air: Air,
    cel: Cel,
    field: Field,
    camera: Backdrop,
    stack: wgpu::TextureView,
    painter: Painter,
    strokes: Vec<Stroke>,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    /// the drawing on the cel (None: draw one), whether the stack needs shooting again
    drawn: Option<i64>,
    composed: bool,
    /// whether the opening's first note has sounded
    opened: bool,
    plates: usize,
    motion: bool,
    size: [u32; 2],
}

fn stack_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("ararat-stack"),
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

/// The most plates stacked in any one column of the sky.
fn plates(texels: &[[f32; 4]]) -> usize {
    let mut most = 0;
    for i in 0..NX {
        let mut runs = 0;
        let mut inside = false;
        for j in 0..NZ {
            let c = texels[j * NX + i][0] > cel::EDGE;
            if c && !inside {
                runs += 1;
            }
            inside = c;
        }
        most = most.max(runs);
    }
    most
}

impl Ararat {
    fn finger_air(&self, p: [f64; 2], ppp: f64) -> (f32, f32) {
        self.cel
            .view
            .air([(p[0] * ppp) as f32, (p[1] * ppp) as f32])
    }

    /// The new drawing: the air followed, the cel's back painted and its front inked.
    fn draw_cel(&mut self, ctx: &Ctx, d: i64) {
        self.cel.follow(&self.air);
        self.cel.ink(&self.air, d, &mut self.strokes);
        self.field.upload(&ctx.gpu, &self.cel.texels);
        let p = plates(&self.cel.texels);
        if !self.opened {
            // the opening: the duduk's first note over the dam, as the cap is already forming (once: a
            // resize draws afresh too, without it)
            self.opened = true;
            self.sound.strike(4);
        } else if self.drawn.is_some() && p > self.plates {
            self.sound.strike(p.min(7) as u32);
        }
        self.plates = p;
        self.drawn = Some(d);
        self.composed = false;
    }

    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        let v = self.cel.view;
        let d = self.drawn.unwrap_or(0) as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [v.x_m, v.spx, v.vex, v.y_plain, d % 997.0, v.ppp, 0.0, 0.0],
        };
        self.field
            .render(&ctx.gpu, enc, &self.stack, self.size, &params, true);
        for s in &self.strokes {
            self.painter.line(s.a, s.b, s.r, 0.8, s.c);
        }
        self.painter
            .render(&ctx.gpu, enc, &self.stack, self.size, None);
        self.composed = true;
    }
}

impl Toy for Ararat {
    // (its field's and its camera's pipelines are made on threads of their own: toy_kit::field,
    // toy_kit::backdrop; `&`, not `&&`, so both are polled, which in a browser makes both)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready() & self.camera.ready()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = view_of(ctx);
        let mut cel = Cel::new(view);
        let air = Air::new();
        cel.follow(&air);
        let field = Field::new(
            &ctx.gpu,
            "ararat-paint",
            [NX as u32, NZ as u32],
            include_str!("paint.wgsl"),
            None,
        );
        let stack = stack_texture(ctx);
        let camera = Backdrop::textured(
            &ctx.gpu,
            "ararat-camera",
            include_str!("camera.wgsl"),
            &stack,
        );
        Ok(Ararat {
            air,
            cel,
            field,
            camera,
            stack,
            painter: Painter::new(&ctx.gpu),
            strokes: Vec::new(),
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            drawn: None,
            composed: false,
            opened: false,
            plates: 0,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.cel.resize(view_of(ctx));
        self.stack = stack_texture(ctx);
        self.camera = Backdrop::textured(
            &ctx.gpu,
            "ararat-camera",
            include_str!("camera.wgsl"),
            &self.stack,
        );
        self.fingers.clear();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    start: p,
                    at: p,
                    moved: false,
                    held: 0.0,
                    puff: 0.0,
                });
                let (s, z) = self.finger_air(p, ctx.ppp);
                self.cel.puffs.push(Puff {
                    s,
                    z0: z - self.air.lift(s, z) * air::DRAW_LIFT,
                    age: 0.0,
                    strength: 0.4,
                });
                let high = ((z - 3.5) / 7.0).clamp(0.0, 0.99);
                self.sound.strike((high * 8.0) as u32);
                ctx.haptic();
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let dx = p[0] - f.at[0];
                    f.at = p;
                    let far = (p[0] - f.start[0]).hypot(p[1] - f.start[1]);
                    if far > STILL_PT {
                        f.moved = true;
                    }
                    if f.moved && dx.is_finite() {
                        self.air.u_aim -= dx as f32 * WIND_PER_PT;
                        self.air.u_aim = self.air.u_aim.clamp(air::U_MIN, air::U_MAX);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        self.air.step(dt);
        let mut breath: f32 = 0.0;
        let mut height = 0.0;
        let ppp = ctx.ppp;
        let mut puffs = Vec::new();
        for f in &mut self.fingers {
            if f.moved {
                continue;
            }
            f.held += dt;
            f.puff += dt;
            let (s, z) = self
                .cel
                .view
                .air([(f.at[0] * ppp) as f32, (f.at[1] * ppp) as f32]);
            let z0 = z - self.air.lift(s, z) * air::DRAW_LIFT;
            self.air.breathe(z0, dt);
            breath = breath.max((f.held / 0.4).min(1.0));
            height = ((z - 3.5) / 7.0).clamp(0.0, 0.99);
            if f.puff > 0.35 {
                f.puff = 0.0;
                puffs.push(Puff {
                    s,
                    z0,
                    age: 0.0,
                    strength: (f.held / 2.0).min(1.0),
                });
            }
        }
        self.cel.puffs.extend(puffs);
        self.cel.blow(self.air.u, dt);
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (t * hz).floor() as i64;
        if self.drawn != Some(d) {
            self.draw_cel(ctx, d);
        }
        let wind = (self.air.u - air::U_MIN) / (air::U_MAX - air::U_MIN);
        let forming = (self.cel.forming / 30.0).min(1.0);
        let drying = (self.cel.drying / 30.0).min(1.0);
        self.sound.set(wind, forming, drying, breath, height);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.composed {
            self.compose(ctx, &mut enc);
        }
        let frame = (self.t * 24.0).floor() as f32 % 1009.0;
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                frame * m,
                self.drawn.unwrap_or(0) as f32 % 997.0,
                ctx.ppp as f32,
                m,
                0.0,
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
        Some(format!("{:.2}", self.air.u_aim))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(u) = saved.trim().parse::<f32>() {
            if u.is_finite() {
                self.air.u_aim = u.clamp(air::U_MIN, air::U_MAX);
                self.air.u = self.air.u_aim;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.cel.view;
        let k = v.ppp as f64;
        let pt = |s: f32, z: f32| {
            let p = v.px(s, z);
            [p[0] as f64 / k, p[1] as f64 / k]
        };
        vec![
            ("masis".into(), pt(0.0, 5.137)),
            ("cap".into(), pt(0.0, 5.7)),
            ("lee".into(), pt(9.0, 6.6)),
            ("high".into(), pt(6.0, 8.7)),
            ("sky".into(), pt(4.0, 7.8)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 300.0])
        };
        let lee = at("lee");
        Some(info::Demo::new(
            "Clouds that stand still in the wind. Drag, or hold.",
            vec![
                info::Stroke::drag(0.4, 1.4, [lee[0] + 120.0, lee[1]], [lee[0] - 60.0, lee[1]]),
                info::Stroke::hold(2.4, 1.6, at("high")),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Wow, a Talking Fish!",
            maker: "Robert Sahakyants",
            place: "Armenfilm, Yerevan",
            year: 1983,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Wind over Ararat ripples behind it in waves that stay in place. The rules are above.",
            "Why does a cloud stay put while the wind blows through it? Air a ripple lifts cools into cloud, and clears as it sinks.",
            "Moist layers stack the clouds like plates.",
            "Drag left for more wind, right for less. Hold in the sky to add moisture.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&air::RULES, &self.air.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.air.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Ararat);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Wow, a Talking Fish!",
            "Robert Sahakyants, Armenfilm, Yerevan, 1983",
            "Every cel drawn new, so one shape keeps turning into the next.",
        ).at(44.51, 40.18)
        .see(
            "Read about Sahakyants",
            "https://animationobsessive.substack.com/p/in-flux-with-robert-sahakyants",
        ),
        Exhibit::sound(
            "The duduk and its dam",
            "Armenia; UNESCO Intangible Heritage, 2008",
            "An apricot-wood double reed over a drone held with circular breathing.",
        ).at(44.51, 40.18)
        .see(
            "Read about the duduk at UNESCO",
            "https://ich.unesco.org/en/RL/duduk-and-its-music-00092",
        ),
        Exhibit::real(
            "Lee waves and lenticular clouds",
            "Ararat, seen from Yerevan, Armenia",
            "Stable air bounces behind a peak in waves that stay in place. Clouds stand at the crests while the wind blows through.",
        ).at(44.51, 40.18)
        .see(
            "Read Stull's chapter on mountain waves",
            "https://geo.libretexts.org/Bookshelves/Meteorology_and_Climate_Science/Practical_Meteorology_(Stull)/17%3A_Regional_Winds/17.7%3A_Mountain_Waves",
        ),
        Exhibit::place(
            "The Cascade, Yerevan, Armenia",
            "A clear day, when Ararat shows",
            "Climb its 572 steps on a clear day. Ararat stands 65 km south, across the border in Türkiye.",
        )
        .see(
            "Read about the Cascade",
            "https://inyourpocket.com/armenia/yerevan/venues/cascade",
        ),
    ]
}
