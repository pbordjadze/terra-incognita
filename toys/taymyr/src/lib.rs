//! Taymyr (a working title): wild reindeer of the Taymyr herd crossing the Kheta near Katyryk in autumn,
//! going south. Groups come over the far ridge, mill at the water until a cow steps in, and swim across in
//! a line, each following the one in front, the current bending the line downstream; they climb out under
//! the camera, shake, and trot on (`herd.rs`). A finger takes the nearest leader and the line follows her;
//! a touch on the far bank brings a new group down to it.
//!
//! Drawn as The Samoyed Boy was (Sovkino, Moscow, 1928): white figures with black contours on a black
//! ground cut with white lines, after Nenets drawings and engraving on bone; each pose drawn once and laid
//! again (`cel.rs`), the board drawn once and the water's lines redrawn for every drawing (`board.rs`),
//! twelve drawings a second shot on twos onto black-and-white film (`camera.wgsl`).

pub mod board;
pub mod cel;
pub mod herd;
mod museum;
pub mod pose;
pub mod sound;
pub mod view;

use herd::{Herd, State};
use sound::Sound;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::{View, FAR_EDGE, NEAR_EDGE, RIDGE};

/// The crossing on the Kheta near Katyryk, Taymyr (lon, lat): the village's place; the crossing is
/// some 8 km from it.
pub const PLACE: (f64, f64) = (99.39, 71.27);

/// Drawings a second (on twos at 24 frames), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 3.0;
/// How near a leader a touch takes her (points), and the opening's run (simulated seconds).
const REACH_PT: f32 = 150.0;
const RUN_IN: f32 = 6.0;

struct Finger {
    id: u64,
    group: Option<usize>,
}

pub struct Taymyr {
    herd: Herd,
    view: View,
    board: wgpu::Texture,
    stack: wgpu::Texture,
    stack_view: wgpu::TextureView,
    painter: Painter,
    camera: Backdrop,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    /// how far the river has carried its water's lines (simulated seconds of current)
    flowed: f32,
    drawn: Option<i64>,
    composed: bool,
    board_drawn: bool,
    motion: bool,
    size: [u32; 2],
}

fn texture(ctx: &Ctx, label: &str, usage: wgpu::TextureUsages) -> wgpu::Texture {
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
        usage,
        view_formats: &[],
    })
}

fn textures(ctx: &Ctx) -> (wgpu::Texture, wgpu::Texture) {
    use wgpu::TextureUsages as U;
    (
        texture(ctx, "taymyr-board", U::RENDER_ATTACHMENT | U::COPY_SRC),
        texture(
            ctx,
            "taymyr-stack",
            U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_DST,
        ),
    )
}

fn view_of(ctx: &Ctx) -> View {
    View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
}

fn camera(ctx: &Ctx, stack: &wgpu::TextureView) -> Backdrop {
    Backdrop::textured(
        &ctx.gpu,
        "taymyr-camera",
        include_str!("camera.wgsl"),
        stack,
    )
}

impl Taymyr {
    /// A finger's point on the ground, where a leader may be sent: on the water or the far slope.
    fn aim(&self, g: usize, p: [f32; 2]) -> (f32, f32) {
        let (x, z) = self.view.ground(p);
        let leader = self.herd.deer[self.herd.groups[g].leader as usize];
        let top = if leader.state == State::Swim {
            FAR_EDGE - 3.0
        } else {
            RIDGE - 12.0
        };
        let hw = self.view.half_width(z) * 1.1;
        (x.clamp(-hw, hw), z.clamp(NEAR_EDGE - 6.0, top))
    }

    fn touch(&mut self, id: u64, p: [f32; 2]) {
        let k = self.view.ppp;
        let (gx, gz) = self.view.ground(p);
        let on_slope = gz > FAR_EDGE + 3.0;
        let reach = if on_slope { 40.0 } else { REACH_PT };
        let mut g = self.herd.nearest_group(p, reach * k);
        if g.is_none() && on_slope {
            // the far bank: a new group comes over the ridge there
            let n = 18 + (self.herd.rand() * 24.0) as usize;
            g = self.herd.spawn(gx, n, 0.0);
        }
        if g.is_none() {
            g = self.herd.nearest_group(p, f32::MAX);
        }
        if let Some(g) = g {
            let at = self.aim(g, p);
            self.herd.lead_to(g, Some(at));
            let leader = self.herd.deer[self.herd.groups[g].leader as usize];
            let close = (60.0 / leader.z.max(30.0)).min(1.0);
            self.sound.grunt(0, 0.8 + 0.2 * close);
        }
        self.fingers.push(Finger { id, group: g });
    }

    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder) {
        let board_view = self.board.create_view(&Default::default());
        if !self.board_drawn {
            board::board(&mut self.painter, &self.view);
            self.painter.render(
                &ctx.gpu,
                enc,
                &board_view,
                self.size,
                Some([0.0, 0.0, 0.0, 1.0]),
            );
            self.board_drawn = true;
        }
        enc.copy_texture_to_texture(
            self.board.as_image_copy(),
            self.stack.as_image_copy(),
            wgpu::Extent3d {
                width: self.size[0].max(1),
                height: self.size[1].max(1),
                depth_or_array_layers: 1,
            },
        );
        let flowed = self.flowed;
        board::water(
            &mut self.painter,
            &self.view,
            self.drawn.unwrap_or(0),
            |z| Herd::flow(z) * flowed,
        );
        let hair = self.herd.on[herd::HAIR];
        for &i in self.herd.order() {
            let d = &self.herd.deer[i as usize];
            if d.state != State::Gone && d.z < RIDGE + 1.0 {
                cel::deer(&mut self.painter, &self.view, d, hair);
            }
        }
        self.painter
            .render(&ctx.gpu, enc, &self.stack_view, self.size, None);
        self.composed = true;
    }

    fn hear(&mut self) {
        let h = self.herd.listen();
        let live = self.herd.live() as f32;
        let lap = (h.swimming / 40.0).min(1.0).sqrt();
        self.sound.set(
            h.walking_far * 4.0,
            h.walking_near * 6.0,
            lap,
            h.pan,
            (live / 80.0).min(1.5) * 0.7,
        );
        if h.climbed > 0 {
            self.sound.splash(0.75);
        } else if h.entered > 0 {
            self.sound.splash(0.3);
        }
    }

    fn anchor_points(&self) -> Vec<(String, [f64; 2])> {
        let k = self.view.ppp as f64;
        let pt = |p: [f32; 2]| [p[0] as f64 / k, p[1] as f64 / k];
        let mut v = vec![
            ("water".into(), pt(self.view.px(0.0, 60.0, 0.0))),
            (
                "far".into(),
                pt(self
                    .view
                    .px(-25.0, FAR_EDGE + 30.0, view::elevation(FAR_EDGE + 30.0))),
            ),
            (
                "landing".into(),
                pt(self.view.px(0.0, NEAR_EDGE + 4.0, 0.0)),
            ),
            ("left".into(), pt(self.view.px(-9.0, 45.0, 0.0))),
            ("right".into(), pt(self.view.px(9.0, 45.0, 0.0))),
        ];
        // the swimming leader nearest the middle of the river, if any
        let mut best: Option<(f32, [f32; 2])> = None;
        for g in self.herd.groups.iter().filter(|g| g.live) {
            let d = &self.herd.deer[g.leader as usize];
            if d.state == State::Swim {
                let score = (d.z - 60.0).abs();
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, self.view.px(d.x, d.z, 0.0)));
                }
            }
        }
        let leader = best.map(|b| b.1).unwrap_or(self.view.px(0.0, 60.0, 0.0));
        v.push(("leader".into(), pt(leader)));
        v
    }
}

impl Toy for Taymyr {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::exhibits()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = view_of(ctx);
        let mut herd = Herd::new(view, 0x7A1_4D33);
        herd.opening(RUN_IN);
        let (board, stack) = textures(ctx);
        let stack_view = stack.create_view(&Default::default());
        let camera = camera(ctx, &stack_view);
        Ok(Taymyr {
            herd,
            view,
            board,
            stack,
            stack_view,
            painter: Painter::new(&ctx.gpu),
            camera,
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            flowed: 0.0,
            drawn: None,
            composed: false,
            board_drawn: false,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.view = view_of(ctx);
        self.herd.set_view(self.view);
        let (board, stack) = textures(ctx);
        self.board = board;
        self.stack = stack;
        self.stack_view = self.stack.create_view(&Default::default());
        self.camera = camera(ctx, &self.stack_view);
        self.board_drawn = false;
        self.drawn = None;
        self.fingers.clear();
        for g in 0..self.herd.groups.len() {
            self.herd.lead_to(g, None);
        }
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let k = self.view.ppp as f64;
        let p = [(e.x * k) as f32, (e.y * k) as f32];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if let Some(f) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(f);
                    if let Some(g) = f.group {
                        self.herd.lead_to(g, None);
                    }
                }
                if self.fingers.len() >= 5 {
                    return;
                }
                self.touch(e.id, p);
                ctx.haptic();
            }
            Phase::Move => {
                let g = self
                    .fingers
                    .iter()
                    .find(|f| f.id == e.id)
                    .and_then(|f| f.group);
                if let Some(g) = g {
                    if self.herd.groups[g].live {
                        let at = self.aim(g, p);
                        self.herd.lead_to(g, Some(at));
                    }
                }
            }
            _ => {
                if let Some(f) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(f);
                    if let Some(g) = f.group {
                        self.herd.lead_to(g, None);
                    }
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            (dt as f32).clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        let sim = dt * herd::SPEED;
        let steps = (sim / 0.12).ceil().max(1.0) as usize;
        for _ in 0..steps {
            self.herd.step(sim / steps as f32);
        }
        if self.herd.on[herd::RIVER] {
            self.flowed += sim;
        }
        self.hear();
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (t * hz).floor() as i64;
        if self.drawn != Some(d) {
            self.drawn = Some(d);
            self.composed = false;
        }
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
        Some(self.herd.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.herd.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.anchor_points()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchor_points();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 400.0])
        };
        let l = at("leader");
        Some(info::Demo::new(
            "Reindeer swimming a river. Drag one to lead them.",
            vec![info::Stroke::drag(0.4, 2.6, l, [l[0] - 110.0, l[1] + 60.0])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Samoyed Boy",
            maker: "Nikolai and Olga Khodataev, Valentina and Zinaida Brumberg",
            place: "Sovkino, Moscow",
            year: 1928,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Wild reindeer of the Taymyr herd swim the Kheta, going south for the winter.",
            "Who chooses where they cross? The cow in front. Once she starts, each follows the one ahead. The rules are above.",
            "Drag a leader to steer them. Tap the far bank to bring more.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&herd::RULES, &self.herd.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.herd.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Taymyr);
