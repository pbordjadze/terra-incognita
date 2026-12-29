//! Sifakas (a working title): Verreaux's sifakas in the gallery forest at Berenty, in the Mandrare valley
//! of southern Madagascar, in the late afternoon. The trees there stand apart, and a sifaka's legs are far
//! longer than its arms, so to cross the open red sand between them it hops on its hind legs, sideways,
//! its arms held up for balance, and leaps back onto a trunk on the far side (`troop.rs`). A tap starts a
//! crossing; a finger held on the sand is danger there, and they give their alarm call and climb.
//!
//! Shown as Ottomar Anschütz showed his series photographs in the Schnellseher (Berlin, 1887): each picture
//! an instantaneous exposure by one of a row of electrically released cameras on a blue-sensitive dry
//! plate, printed as a positive on glass, set on a turning disc of 24 and lit for an instant by the spark of
//! a spiral Geissler tube behind milk glass (`plate.wgsl`). The scene the cameras see is drawn in its
//! natural colours (`view.rs`, `figure.rs`, `scene.wgsl`).

pub mod figure;
pub mod fur;
pub mod sound;
pub mod troop;
pub mod view;

use sound::Sound;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use troop::{lane_trunk, Troop, LANES, N};
use view::View;

/// Berenty Reserve, Mandrare valley, Madagascar (lon, lat).
pub const PLACE: (f64, f64) = (46.3022, -25.0092);

/// Pictures a second as the disc turns (the 1887 wheel ran near 30; half that keeps the phone cool), and
/// with Reduce Motion.
const PICTURES_HZ: f64 = 15.0;
const STILL_HZ: f64 = 2.0;
/// A touch held this long on the sand is danger there.
const HOLD: f64 = 0.3;

struct Finger {
    id: u64,
    down: f64,
    at: [f32; 2],
    held: bool,
}

pub struct Madagascar {
    troop: Troop,
    view: View,
    still: wgpu::Texture,
    scene: wgpu::Texture,
    scene_view: wgpu::TextureView,
    ground: Backdrop,
    plate: Backdrop,
    painter: Painter,
    still_drawn: bool,
    sound: Sound,
    fingers: Vec<Finger>,
    order: Vec<(f32, usize)>,
    t: f64,
    picture: Option<i64>,
    spark: f64,
    composed: bool,
    motion: bool,
    size: [u32; 2],
}

fn target(ctx: &Ctx, label: &str) -> wgpu::Texture {
    ctx.gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: ctx.width.max(1),
            height: ctx.height.max(1),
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

fn view_of(ctx: &Ctx) -> View {
    View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
}

impl Madagascar {
    fn picture_hz(&self) -> f64 {
        if self.motion {
            PICTURES_HZ
        } else {
            STILL_HZ
        }
    }

    /// The still part, once a size: the ground, the far forest, the standing trees and the shadows.
    fn draw_still(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        let v = self.view;
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [v.hor, v.f, view::EYE, v.cx, v.k, 0.0, 0.0, 0.0],
        };
        let sv = self.still.create_view(&Default::default());
        self.ground.render(&ctx.gpu, enc, &sv, self.size, &params);
        view::still(&mut self.painter, &v);
        self.painter.render(&ctx.gpu, enc, &sv, self.size, None);
        self.still_drawn = true;
    }

    /// This picture: the still part, and over it the troop and the trunks it lives on, far to near.
    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        if !self.still_drawn {
            self.draw_still(ctx, enc);
        }
        enc.copy_texture_to_texture(
            self.still.as_image_copy(),
            self.scene.as_image_copy(),
            wgpu::Extent3d {
                width: self.size[0].max(1),
                height: self.size[1].max(1),
                depth_or_array_layers: 1,
            },
        );
        let v = self.view;
        let arms = self.troop.on[troop::ARMS];
        let pic = self.picture.unwrap_or(0) as u32;
        let mut bones = [figure::Bones::default(); N];
        for (b, s) in bones.iter_mut().zip(self.troop.s.iter()) {
            *b = figure::pose(s, arms);
        }
        // their footprints in the sand, fading as the sand settles
        for pr in &self.troop.prints {
            let age = self.troop.clock - pr[2];
            if !(0.0..40.0).contains(&age) {
                continue;
            }
            let a = 0.25 * (1.0 - age / 40.0);
            let sc = v.scale(pr[1]);
            for side in [-1.0f32, 1.0] {
                let q = v.project([pr[0] + side * 0.07, 0.0, pr[1]]);
                self.painter.line(
                    [q[0] - 0.012 * sc, q[1]],
                    [q[0] + 0.012 * sc, q[1]],
                    0.014 * sc,
                    0.01 * sc + v.k,
                    [0.30, 0.17, 0.12, a],
                );
            }
        }
        for (s, b) in self.troop.s.iter().zip(bones.iter()) {
            figure::shadow(&mut self.painter, &v, s, b);
        }
        self.order.clear();
        for lane in 0..N {
            for side in 0..2 {
                self.order
                    .push((lane_trunk(lane, side).z, 100 + lane * 2 + side));
            }
        }
        for (k, s) in self.troop.s.iter().enumerate() {
            self.order.push((s.pos[2], k));
        }
        self.order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(_, i) in &self.order {
            if i >= 100 {
                let j = i - 100;
                let t = lane_trunk(j / 2, j % 2);
                view::trunk(&mut self.painter, &v, &t, j as u32);
                let top = [t.x + t.lean * 4.0, 3.9 + 0.3 * (j % 3) as f32, t.z];
                view::crown(
                    &mut self.painter,
                    &v,
                    top,
                    2.2 + 0.2 * (j % 4) as f32,
                    j as u32 + 60,
                );
            } else {
                fur::body(&mut self.painter, &v, &self.troop.s[i], &bones[i], pic);
            }
        }
        view::framing(&mut self.painter, &v);
        self.painter
            .render(&ctx.gpu, enc, &self.scene_view, self.size, None);
        self.composed = true;
    }

    fn tap(&mut self, at: [f32; 2]) {
        let lane = self.view.lane_near(at);
        self.troop.tap(lane);
    }
}

impl Toy for Madagascar {
    // (the two backdrops' pipelines are made on threads of their own; `&` polls both)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.ground.ready() & self.plate.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut troop = Troop::new();
        troop.open();
        let still = target(ctx, "madagascar-still");
        let scene = target(ctx, "madagascar-scene");
        let scene_view = scene.create_view(&Default::default());
        let ground = Backdrop::new(&ctx.gpu, "madagascar-ground", include_str!("scene.wgsl"));
        let plate = Backdrop::textured(
            &ctx.gpu,
            "madagascar-plate",
            include_str!("plate.wgsl"),
            &scene_view,
        );
        Ok(Madagascar {
            troop,
            view: view_of(ctx),
            still,
            scene,
            scene_view,
            ground,
            plate,
            painter: Painter::new(&ctx.gpu),
            still_drawn: false,
            sound: Sound::default(),
            fingers: Vec::new(),
            order: Vec::with_capacity(2 * N + N),
            t: 0.0,
            picture: None,
            spark: 0.0,
            composed: false,
            motion: !ctx.reduce_motion,
            size: [ctx.width.max(1), ctx.height.max(1)],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.view = view_of(ctx);
        self.still = target(ctx, "madagascar-still");
        self.scene = target(ctx, "madagascar-scene");
        self.scene_view = self.scene.create_view(&Default::default());
        self.plate = Backdrop::textured(
            &ctx.gpu,
            "madagascar-plate",
            include_str!("plate.wgsl"),
            &self.scene_view,
        );
        self.still_drawn = false;
        self.composed = false;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let k = ctx.ppp as f32;
        let at = [e.x as f32 * k, e.y as f32 * k];
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= 4 || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    down: self.t,
                    at,
                    held: false,
                });
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.at = at;
                    if f.held {
                        if let Some(g) = self.view.ground(at) {
                            self.troop.danger = Some(g);
                        }
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    if f.held {
                        if !self.fingers.iter().any(|f| f.held) {
                            self.troop.release();
                        }
                    } else if e.phase == Phase::Up {
                        self.tap(f.at);
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held on the sand becomes danger there
        for f in self.fingers.iter_mut() {
            if !f.held && t - f.down >= HOLD {
                if let Some(g) = self.view.ground(f.at) {
                    f.held = true;
                    self.troop.alarm(g);
                    ctx.haptic();
                }
            }
        }
        self.troop.step(dt as f32);
        let heard = self.troop.take_heard();
        let hz = self.picture_hz();
        self.sound.hear(&heard, hz as f32);
        let n = (t * hz).floor() as i64;
        if self.picture != Some(n) {
            self.picture = Some(n);
            self.spark = t;
            self.composed = false;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.composed {
            self.compose(ctx, &mut enc);
        }
        let m = if self.motion { 1.0 } else { 0.0 };
        let n = self.picture.unwrap_or(0).rem_euclid(24 * 997) as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                n,
                ((self.t - self.spark) as f32).clamp(0.0, 10.0),
                ctx.ppp as f32,
                m,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.plate
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.troop.majority()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(side) = saved.trim().parse::<usize>() {
            if side <= 1 {
                self.troop.settle(side);
                self.fingers.clear();
                self.composed = false;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view;
        let k = v.k as f64;
        let pt = |p: [f32; 2]| [p[0] as f64 / k, p[1] as f64 / k];
        let l = lane_trunk(1, 0);
        let r = lane_trunk(1, 1);
        vec![
            ("tree-left".into(), pt(v.project([l.x, 1.6, l.z]))),
            ("tree-right".into(), pt(v.project([r.x, 1.6, r.z]))),
            ("sand".into(), pt(v.project([0.2, 0.0, LANES[1] - 0.6]))),
            ("sky".into(), pt([v.w * 0.5, v.h * 0.1])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 400.0])
        };
        Some(info::Demo::new(
            "Sifakas crossing open sand. Tap and they cross.",
            vec![info::Stroke::tap(0.6, at("sand"))],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Schnellseher",
            maker: "Ottomar Anschütz",
            place: "Berlin",
            year: 1887,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Why cross the sand sideways?",
            "Their legs are far longer than their arms, so on all fours sifakas can barely walk. They hop on two feet, arms up for balance. The rules are above.",
            "Tap and they cross. Hold a finger on the sand: danger there. They call and climb.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&troop::RULES, &self.troop.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.troop.on.get_mut(i) {
            *r = on;
        }
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }
}

fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Schnellseher",
            "Ottomar Anschütz, Berlin, 1887",
            "Photographs from a row of cameras, printed on glass, set round a turning disc, each lit by a spark.",
        )
        .see(
            "Read about Anschütz",
            "https://www.victorian-cinema.net/anschutz",
        ),
        Exhibit::sound(
            "The Symphonion",
            "Symphonion Musikwerke, Leipzig, from 1885",
            "A disc musical box: a turning disc plucks a tuned steel comb. Here each landing plucks a tooth.",
        )
        .see(
            "See one at the V&A",
            "https://collections.vam.ac.uk/item/O297193",
        ),
        Exhibit::real(
            "Verreaux's sifaka",
            "Southern and western Madagascar",
            "Legs far longer than arms: across open ground they hop sideways on two feet, arms up.",
        )
        .see(
            "Read about sifakas",
            "https://en.wikipedia.org/wiki/Sifaka",
        ),
        Exhibit::place(
            "Berenty",
            "Mandrare valley, near Amboasary Sud, Madagascar",
            "Gallery forest of old tamarinds. In the late afternoon they cross the track over the red sand; ask a guide where.",
        )
        .see(
            "Read a visit to Berenty",
            "https://www.wildmadagascar.org/conservation/parks/journal/berenty_01.html",
        ),
    ]
}

toy_kit::ios_shell!(Madagascar);
