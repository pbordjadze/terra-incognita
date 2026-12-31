//! Morning Glory (a working title): the Morning Glory over Burketown, Queensland, on the Gulf of
//! Carpentaria, at dawn in the spring. The sea breezes of Cape York's two coasts meet overnight and send a
//! wave southwest along the shallow cool layer by the ground: a train of rolls of cloud, each a kilometre
//! deep and hundreds long, marching at about 12 m/s while the air rises through their fronts and sinks
//! behind (`wave.rs`). A glider soars the rising air on the leading face; a finger flies it.
//!
//! Drawn as Geoffrey Gardner drew clouds at Grumman Aerospace (1984, 1985): ellipsoids whose shading and
//! translucence his texturing function, a sum of sines, modulates, over flat-shaded ground under a sky
//! plane, on a 480-line raster (`cloud.rs`, `scene.rs`, `gardner.wgsl`). The sound is the glider's audio
//! variometer and the air (`sound.rs`).

pub mod cloud;
pub mod scene;
pub mod sound;
pub mod wave;

use cloud::{Rolls, Shape};
use scene::{Camera, Light, Scene};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};
use wave::{Glider, Stick, C, RULES, TRAIN};

/// Where it is (lon, lat): Burketown, on the Albert River near the Gulf of Carpentaria.
pub const PLACE: (f64, f64) = (139.547, -17.741);

/// The sun at dawn in early October at Burketown: its bearing (degrees east of north) and height.
const SUN_AZ: f64 = 84.0;
const SUN_EL: f64 = 4.0;
/// The stick: points of drag for a full bank, and for full pitch.
const BANK_PT: f64 = 90.0;
const PITCH_PT: f64 = 120.0;
/// After a finger lets go, the pilot's own hands take back the stick after this long (s).
const IDLE_S: f64 = 5.0;
/// A tap banks the glider toward its side for this long (s).
const TAP_S: f64 = 1.1;
/// The moist layer and the train fade in or out in about this long (s, a time constant).
const FADE_S: f64 = 0.55;
/// The chase camera: behind the glider along its path, out on the side away from the roll and a
/// little above it (m), close enough that the glider is a third of the frame; it looks past the glider
/// at the roll far along its way, pitched down so the horizon sits about 3/8 from the top. It never
/// goes nearer the roll's middle than `CAM_OFF_ROLL_M`, so it stays out of the cloud.
const CAM_BACK_M: f64 = 46.0;
const CAM_OUT_M: f64 = 8.0;
const CAM_UP_M: f64 = 13.0;
const CAM_OFF_ROLL_M: f64 = 1020.0;
/// Where it looks past the glider: this far along the roll (m), and the share of the glider in the aim.
const LOOK_ALONG_M: f64 = 4000.0;
const AIM_GLIDER: f64 = 0.5;
const LENS: f64 = 0.64;

struct Finger {
    id: u64,
    at: [f64; 2],
    now: [f64; 2],
    since: f64,
}

pub struct RollCloud {
    scene: Scene,
    sound: sound::Sound,
    glider: Glider,
    finger: Option<Finger>,
    /// A tap's bank: which way and until when.
    tap: Option<(f64, f64)>,
    /// The last time a finger was on the stick.
    touched: f64,
    shapes: Vec<Shape>,
    on: [bool; 3],
    moist: f32,
    train: f32,
    spin: f64,
    /// The camera's heading (rad, in the ground plane, from +y toward -x) and its roll.
    cam_heading: f64,
    cam_roll: f64,
    t: f64,
    size_pt: [f64; 2],
    in_cloud: bool,
}

fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Toward the sun, in the render frame (x northeast, y northwest, z up).
fn norm_len(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn sun() -> [f32; 3] {
    let (az, el) = (SUN_AZ.to_radians(), SUN_EL.to_radians());
    let (e, n) = (az.sin() * el.cos(), az.cos() * el.cos());
    let k = std::f64::consts::FRAC_1_SQRT_2;
    [((e + n) * k) as f32, ((n - e) * k) as f32, el.sin() as f32]
}

/// How far the chase camera leans with the glider's bank (rad): a share of it, or none under Reduce Motion,
/// where the horizon stays level as the glider banks.
fn lean(bank: f64, reduce_motion: bool) -> f64 {
    if reduce_motion {
        0.0
    } else {
        bank * 0.35
    }
}

/// Hermite step from 0 at `a` to 1 at `b`.
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl RollCloud {
    /// The glider in the render frame.
    fn glider_at(&self) -> [f64; 3] {
        [-self.glider.u, self.glider.v, self.glider.z]
    }

    /// The heading of the glider's path through the wave's frame (rad, from +y toward -x).
    fn path_heading(&self) -> f64 {
        let g = &self.glider;
        let du = g.speed * g.psi.sin() - C;
        let dv = g.speed * g.psi.cos();
        du.atan2(dv)
    }

    fn camera(&self) -> Camera {
        let g = self.glider_at();
        // which way along the roll the glider is going (+1 northwest, -1 southeast), smoothed through
        // the camera's own heading so that a turn swings the eye round behind it
        let way = (self.cam_heading.cos() * 2.0).clamp(-1.0, 1.0);
        let roll_x = -(wave::crest(0) + 150.0);
        // behind the glider along its smoothed path
        let (hs, hc) = self.cam_heading.sin_cos();
        let pos = [
            (g[0] + hs * CAM_BACK_M - CAM_OUT_M).min(roll_x - CAM_OFF_ROLL_M),
            g[1] - hc * CAM_BACK_M,
            g[2] + CAM_UP_M,
        ];
        let target = [roll_x, g[1] + way * LOOK_ALONG_M, g[2]];
        let to_roll = norm([target[0] - pos[0], target[1] - pos[1], 0.0]);
        let to_glider = norm([g[0] - pos[0], g[1] - pos[1], 0.0]);
        let aim = norm([
            to_roll[0] * (1.0 - AIM_GLIDER) + to_glider[0] * AIM_GLIDER,
            to_roll[1] * (1.0 - AIM_GLIDER) + to_glider[1] * AIM_GLIDER,
            0.0,
        ]);
        let tan = self.lens();
        // pitched down so the horizon sits 3/8 of the way down the frame
        let pitch = (0.25 * tan[1]).atan();
        let fwd = [aim[0] * pitch.cos(), aim[1] * pitch.cos(), -pitch.sin()];
        let right0 = norm(cross(fwd, [0.0, 0.0, 1.0]));
        let up0 = cross(right0, fwd);
        let (s, c) = self.cam_roll.sin_cos();
        let right = [
            right0[0] * c - up0[0] * s,
            right0[1] * c - up0[1] * s,
            right0[2] * c - up0[2] * s,
        ];
        let up = cross(right, fwd);
        Camera {
            pos,
            right,
            up,
            fwd,
            tan,
        }
    }

    /// The lens: tan of the half angles across and down.
    fn lens(&self) -> [f64; 2] {
        let [w, hh] = self.size_pt;
        let aspect = (w / hh.max(1.0)).clamp(0.2, 5.0);
        let tan = if aspect < 1.0 {
            [LENS, LENS / aspect]
        } else {
            [LENS * aspect, LENS]
        };
        [tan[0], tan[1].min(1.6)]
    }

    /// The stick now: a finger's drag, else a tap's bank, else (after a while) the pilot's hands.
    fn stick(&self) -> Stick {
        if let Some(f) = &self.finger {
            return Stick {
                bank: ((f.now[0] - f.at[0]) / BANK_PT).clamp(-1.0, 1.0),
                pitch: ((f.now[1] - f.at[1]) / PITCH_PT).clamp(-1.0, 1.0),
            };
        }
        if let Some((side, until)) = self.tap {
            if self.t < until {
                return Stick {
                    bank: side,
                    pitch: 0.0,
                };
            }
        }
        // in cloud the pilot takes the stick back sooner
        let idle = if self.in_cloud { IDLE_S * 0.3 } else { IDLE_S };
        if self.t - self.touched < idle {
            return Stick::default();
        }
        self.glider.pilot(self.on[1])
    }

    /// How deep the glider is in the leading roll (0 out .. 1 in its heart), when the cloud is there.
    fn cloud_depth(&self) -> f64 {
        let g = &self.glider;
        cloud::inside(g.u, g.z) * self.moist as f64
    }

    /// How deep the eye is in the leading roll, for the whiteout.
    fn eye_depth(&self, cam: &Camera) -> f64 {
        cloud::inside(-cam.pos[0], cam.pos[2]) * self.moist as f64
    }
}

impl Toy for RollCloud {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut toy = RollCloud {
            scene: Scene::new(&ctx.gpu, ctx.width, ctx.height),
            sound: sound::Sound::default(),
            glider: Glider::start(),
            finger: None,
            tap: None,
            touched: -1e9,
            shapes: Vec::with_capacity(512),
            on: [true; 3],
            moist: 1.0,
            train: 1.0,
            spin: 0.0,
            cam_heading: 0.0,
            cam_roll: 0.0,
            t: 0.0,
            size_pt: ctx.points(),
            in_cloud: false,
        };
        let path = toy.path_heading();
        toy.cam_heading = path + 0.5 * wave::wrap_angle(toy.glider.psi - path);
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.scene.resize(&ctx.gpu, ctx.width, ctx.height);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_some() {
                    return;
                }
                self.finger = Some(Finger {
                    id: e.id,
                    at: p,
                    now: p,
                    since: self.t,
                });
                self.touched = self.t;
                self.tap = None;
                self.sound.ears.knocks.add(1.0);
                ctx.haptic();
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.now = p;
                    self.touched = self.t;
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(f) = self.finger.take_if(|f| f.id == e.id) else {
                    return;
                };
                self.touched = self.t;
                let moved = (f.now[0] - f.at[0]).hypot(f.now[1] - f.at[1]);
                if e.phase == Phase::Up && moved < 10.0 && self.t - f.since < 0.4 {
                    let side = if p[0] < self.size_pt[0] * 0.5 {
                        -1.0
                    } else {
                        1.0
                    };
                    self.tap = Some((side, self.t + TAP_S));
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = if t.is_finite() { t } else { self.t + dt };
        let stick = self.stick();
        // the physics in steps of at most a sixtieth
        let n = ((dt * 60.0).ceil() as usize).clamp(1, 6);
        for _ in 0..n {
            self.glider.step(stick, self.on[1], dt / n as f64);
        }
        let k = (1.0 - (-dt / FADE_S).exp()) as f32;
        self.moist += (self.on[0] as u8 as f32 - self.moist) * k;
        self.train += (self.on[1] as u8 as f32 - self.train) * k;
        if self.on[2] {
            self.spin = (self.spin + wave::spin_rate() * dt) % std::f64::consts::TAU;
        }
        // the camera swings round after the glider's path, and leans with its bank (not under Reduce
        // Motion: a horizon that tilts is the motion it asks to spare)
        // between the glider's path through the wave and where its nose points
        let nose = self.glider.psi;
        let want = self.path_heading() + 0.5 * wave::wrap_angle(nose - self.path_heading());
        let turn = wave::wrap_angle(want - self.cam_heading);
        self.cam_heading = wave::wrap_angle(self.cam_heading + turn * (1.0 - (-dt / 0.9).exp()));
        self.cam_roll +=
            (lean(self.glider.bank, ctx.reduce_motion) - self.cam_roll) * (1.0 - (-dt / 0.4).exp());
        let depth = self.cloud_depth();
        if (depth > 0.05) != self.in_cloud {
            self.in_cloud = depth > 0.05;
            ctx.feel(Haptic::Soft);
        }
        let ears = &self.sound.ears;
        ears.climb.set(self.glider.vario as f32);
        ears.speed.set(self.glider.speed as f32);
        ears.cloud.set(depth as f32);
        ears.motor.set(self.glider.motor as u8 as f32);
        ears.bank.set((self.glider.bank / wave::MAX_BANK) as f32);
        ears.idle.set((self.t - self.touched).min(1e6) as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let cam = self.camera();
        self.shapes.clear();
        let mut fade = [self.moist; 4];
        for f in fade.iter_mut().skip(1) {
            *f *= self.train;
        }
        let look = if cam.fwd[1] >= 0.0 { 1.0 } else { -1.0 };
        cloud::rolls(
            &mut self.shapes,
            &Rolls {
                fade,
                spin: self.spin,
                cam_v: cam.pos[1],
                look,
            },
        );
        let gp = self.glider_at();
        let dist = norm_len([gp[0] - cam.pos[0], gp[1] - cam.pos[1], gp[2] - cam.pos[2]]);
        // a stroke at least two raster pixels thick (the raster is 480 across the shorter side)
        let min_r = (dist * LENS / 480.0 * 2.2) as f32;
        cloud::glider(&mut self.shapes, &self.glider, -self.glider.u, min_r);
        let light = Light {
            sun: sun(),
            // the ground's own frame: the wave has come this far southwest since the toy opened
            ground: [cam.pos[0] - C * self.t, cam.pos[1]],
            time: self.t,
            fog: (0.7 * smooth(0.12, 0.4, self.eye_depth(&cam))) as f32,
        };
        self.scene.prepare(&ctx.gpu, &self.shapes, &cam, &light);
        self.scene.draw(&ctx.gpu, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("middle".into(), [s[0] * 0.5, s[1] * 0.6]),
            ("left".into(), [s[0] * 0.22, s[1] * 0.6]),
            ("right".into(), [s[0] * 0.78, s[1] * 0.6]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "The Morning Glory cloud. Drag to fly the glider.",
            vec![info::Stroke::drag(
                0.4,
                2.2,
                [s[0] * 0.5, s[1] * 0.62],
                [s[0] * 0.24, s[1] * 0.64],
            )],
        ))
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "textured quadric clouds",
            maker: "Geoffrey Y. Gardner",
            place: "Grumman Aerospace, New York",
            year: 1985,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On spring nights Cape York's two sea breezes collide. By dawn the wave they set off reaches Burketown, riding cool, damp air near the ground.",
            "Which way does the roll seem to turn? Backward: air lifts into cloud at its front and sinks clear behind.",
            "The rules are above. Drag to fly the glider in the rising air at the front.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        // a switch thrown in the cockpit: a knock, and the vario's volume back up
        self.sound.ears.knocks.add(1.0);
        self.touched = self.t;
    }
}

const _: () = assert!(TRAIN.len() == 4);

toy_kit::ios_shell!(RollCloud);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Visual simulation of clouds",
            "Geoffrey Y. Gardner, Grumman Aerospace, SIGGRAPH 1985",
            "Clouds for flight simulators: ellipsoids whose shading and edges are thinned by a sum of sine waves.",
        ).at(-73.48, 40.75)
        .see("Read Grumman's Computer and Image (Computer History Museum)", "https://tcm.computerhistory.org/CHMfiles/Grumman%20Aerospace,%20Computer%20and%20Image,%201984.pdf"),
        Exhibit::sound(
            "The audio variometer",
            "A glider's climb rate, as a tone",
            "The faster the glider climbs, the higher and quicker the beeps, so the pilot keeps their eyes outside.",
        ).here()
        .see("Read about variometers", "https://en.wikipedia.org/wiki/Variometer"),
        Exhibit::real(
            "The Morning Glory",
            "R. K. Smith, Burketown expeditions from 1979",
            "Sea breezes from both coasts of Cape York meet overnight. The bore they set off rolls up cloud by dawn.",
        ).here()
        .see("Read Smith's project page", "https://www.meteo.physik.uni-muenchen.de/~roger/AustralianProjects/TheMorningGlory/TheMorningGlory.html"),
        Exhibit::place(
            "Burketown, Queensland",
            "Late September to mid-October, before dawn",
            "Glider pilots gather here each spring to soar the roll cloud's lift.",
        )
        .see("Read Gliding Australia's account", "https://www.magazine.glidingaustralia.org/features/riding-the-morning-glory"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_horizon_stays_level_under_reduce_motion() {
        for bank in [-wave::MAX_BANK, -0.3, 0.0, 0.3, wave::MAX_BANK] {
            assert_eq!(lean(bank, true), 0.0);
            assert!((lean(bank, false) - bank * 0.35).abs() < 1e-12);
        }
    }
}
