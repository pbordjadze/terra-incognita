//! The Honeyguide (a working title): Yao honey-hunters in the miombo of the Niassa Special Reserve, northern
//! Mozambique, call "brrr-hm" for the greater honeyguide, which answers, leads them tree to tree to a
//! bees' nest and waits while they smoke it and cut it open; they take the honey and leave it the wax
//! (Spottiswoode, Begg and Begg, Science 2016). Alone you hunt and the reserve's own bird leads; played
//! together, the friend who joins (seat 1) is the bird, every other friend a hunter.
//!
//! It is modelled and shot as Klaybow Films made its clay series in Cape Town (Bimbo's Books, 1985–87):
//! the sets and the figures all plasticine over wire armatures, every figure moved by hand between
//! frames and its fingerprints left in it, the camera on a rig moved a notch by hand, twelve frames a
//! second and twenty-four for action. `hunt.rs` and `rules.rs` are the hunt, `play.rs` this phone's part
//! in it, `net.rs` what the phones say; `scene.rs`, `figures.rs` and `nest.rs` build each frame's pieces,
//! `pieces.rs` and `set.wgsl` lay them under the lamps, `camera.wgsl` takes the frame; `sound.rs` is the
//! sound.

pub mod figures;
pub mod hunt;
pub mod marks;
pub mod nest;
pub mod net;
pub mod pieces;
pub mod play;
pub mod rules;
pub mod scene;
pub mod sound;
mod stage;
pub mod view;
mod waxsound;

use pieces::{Lamp, PiecePass, Pieces};
use play::Play;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};
use view::{Cam, View};

/// Where it is: the Niassa Special Reserve, near Mecula (lon, lat).
pub const PLACE: (f64, f64) = (37.6, -12.08);
/// The most who play at once: the bird and three hunters.
const MOST: u8 = 4;
/// The trail's seed: the same woods each time it opens.
const SEED: u32 = 0x00A5_5A11;

pub struct Honeyguide {
    play: Play,
    cam: Cam,
    sound: sound::Sound,
    pass: PiecePass,
    pieces: Pieces,
    layer: Layer,
    camera: Backdrop,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the last frame the camera took (its number at 24 a second)
    taken: i64,
    lamp: Lamp,
    t: f64,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Honeyguide {
    fn aspect(&self) -> f64 {
        self.size[1] as f64 / self.size[0].max(1) as f64
    }

    fn view(&self) -> View {
        View::new(
            [self.size[0] as f64, self.size[1] as f64],
            self.ppp,
            &self.cam,
        )
    }
}

impl Toy for Honeyguide {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let layer = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "honeyguide camera", CAMERA, &layer.view);
        let mut me = Honeyguide {
            play: Play::new(SEED),
            cam: Cam::default(),
            sound: sound::Sound::default(),
            pass: PiecePass::new(&ctx.gpu),
            pieces: Pieces::with_capacity(pieces::MOST),
            layer,
            camera,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            taken: i64::MIN,
            lamp: Lamp::default(),
            t: 0.0,
        };
        let aspect = me.aspect();
        stage::frame_camera(&mut me.cam, &me.play, aspect, 0.0);
        Ok(me)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let set = self.pass.ready();
        self.camera.ready() && set
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.layer = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "honeyguide camera", CAMERA, &self.layer.view);
        self.taken = i64::MIN;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let x = self.view().x_of(e.x * self.ppp);
        let t = if e.t.is_finite() {
            e.t.max(self.t)
        } else {
            self.t
        };
        match e.phase {
            Touch::Down => {
                self.play.down(x, t);
                ctx.haptic();
            }
            Touch::Up => self.play.up(x),
            Touch::Cancel => self.play.up(f64::NAN),
            Touch::Move => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let t = if t.is_finite() { t } else { self.t };
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = t;
        self.play.update(&mut ctx.together, t, dt);
        let aspect = self.aspect();
        stage::frame_camera(&mut self.cam, &self.play, aspect, dt);
        let v = self.view();
        stage::voice(&self.play, &self.sound, &v, &self.cam);
        if self.play.evs.iter().any(|e| matches!(e, play::Ev::Feast)) {
            ctx.feel(toy_kit::Haptic::Soft);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        // the camera takes a frame twelve times a second, twenty-four while something moves fast
        let n = (self.t * 24.0).floor() as i64;
        let fast = stage::action(&self.play);
        let due = n != self.taken && (fast || n % 2 == 0 || n - self.taken > 1);
        if due && self.pass.ready() {
            self.taken = n;
            let mut v = self.view();
            if !self.still {
                // the rig is moved a notch by hand for each frame, never quite the same notch
                let e = hunt::mix(n as u32 ^ 0x3a5c) as f64 / u32::MAX as f64 - 0.5;
                v.cx += e * 1.1 * self.ppp / v.s;
            }
            self.lamp = stage::lamp(&self.play, &v);
            self.pieces.clear();
            stage::build(&mut self.pieces, &self.play, &v, n as u32, self.still);
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            self.pass.draw(
                &ctx.gpu,
                &mut enc,
                &self.layer.view,
                &self.lamp,
                &self.pieces,
            );
            ctx.gpu.queue.submit([enc.finish()]);
        }
        let v = self.view();
        let w = &self.play.world;
        let hour = (w.hour() / hunt::DAY) as f32;
        let exposure = if self.still {
            1.0
        } else {
            1.0 + 0.025 * ((hunt::mix(self.taken as u32) & 0xff) as f32 / 255.0 - 0.5)
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.taken.rem_euclid(100_000)) as f32,
                exposure,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
                stage::night(w) as f32,
                hour,
                (v.horizon + (v.ground - v.horizon) * 0.16) as f32 / self.size[1] as f32,
                v.horizon as f32 / self.size[1] as f32,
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

    fn together(&self) -> Option<Together> {
        Some(Together::new("honeyguide", MOST))
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{}",
            self.play.world.best.max(self.play.world.combs)
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(b) = saved.trim().parse::<u8>() {
            self.play.world.best = b.min(99);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        stage::anchors(&self.play, &self.view())
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = self.view();
        let at = [v.size[0] * 0.5 / self.ppp, v.ground * 0.97 / self.ppp];
        let ahead = [v.size[0] * 0.82 / self.ppp, v.ground * 0.97 / self.ppp];
        Some(info::Demo::new(
            "Hunters and a bird. Hold to call it, tap to follow.",
            vec![
                info::Stroke::hold(0.3, 1.4, at),
                info::Stroke::tap(2.6, ahead),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Honey-hunters in Niassa, Mozambique, call \u{201c}brrr-hm\u{201d}, and a honeyguide leads them to bees, for the wax.",
            "The rules are above. Switch off the smoke: what do the bees do then?",
            "Hold to call, tap to follow. At the nest, hold to smoke, tap to cut.",
            "A friend who joins is the bird: hold to chatter, tap ahead to fly.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Bimbo's Books",
            maker: "Ted Berenson, Klaybow Films",
            place: "Cape Town",
            year: 1985,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        stage::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&hunt::RULES, &self.play.world.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.play.switch(&mut ctx.together, i, on);
    }
}

toy_kit::ios_shell!(Honeyguide);

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<info::Exhibit> {
    stage::museum()
}
