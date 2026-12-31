//! The Echowand (a working title): on the Königssee in Bavaria the electric boat stops abreast of a rock
//! wall on the west shore, and the boatman plays his flugelhorn to it; a moment later the wall plays it
//! back. A canon with your own echo: a finger is the horn (high on the screen a high partial, low a low
//! one, held a long note, slid a slur), and the wall answers 1.71 s later, the time sound takes to cross
//! 294 m of water and come back (`lake.rs`, from the shore's own map). Play in the gaps. Left alone, the
//! boatman blows his own call and waits for the wall.
//!
//! Made as the Diehl brothers made *Die sieben Raben* (Gräfelfing, 1937): puppets carved and sewn on
//! ball-jointed metal skeletons, on a built set, posed again for every exposure and shot a frame at a time
//! on black-and-white 35 mm. The set's flats are built once (`flats.wgsl`); each exposure poses the
//! boatman and the lake anew (`set.wgsl`), twelve a second on twos; the camera and the print
//! (`camera.wgsl`). The horn is modelled (`horn.rs`), the echo is the shore (`sound.rs`).

pub mod horn;
pub mod lake;
pub mod pass;
pub mod play;
pub mod sound;

use pass::Pass;
use play::{Play, MAX_NOTES};
use sound::Sound;
use std::sync::atomic::Ordering;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the boat's stop abreast of the Echowand (lon, lat), `lake::BOAT` turned round, written as two
/// numbers because Terra's tools read a toy's place from this line (coverage_check.py, ci_plan.py, register.py);
/// a test holds it to lake.rs.
pub const PLACE: (f64, f64) = (12.990564, 47.575712);

/// Exposures a second (each shown for two frames of 24).
const EXPOSURES: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The picture's perspective (as `set.wgsl`): eye level, focal length (s units), and the camera's height over
/// the water (m): up on the set's gantry, looking down across the lake, so the sound's way over it opens out.
const YH: f64 = 0.34;
const FOC: f64 = 2.0;
const HC: f64 = 12.0;

/// The rules, switchable.
pub const RULES: [&str; 3] = ["The wall answers", "Sound takes time", "The air softens it"];

const FLATS: &str = include_str!("flats.wgsl");
const SET: &str = include_str!("set.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

/// The boatman's pose, eased toward what he is doing.
#[derive(Clone, Copy, Default)]
struct Pose {
    raise: f64,
    blow: f64,
    tilt: f64,
}

/// What one exposure shows.
#[derive(Clone, Copy, Default)]
struct Exposure {
    pose: Pose,
    roll: f64,
    notes: [[f32; 4]; MAX_NOTES],
}

pub struct Echowand {
    play: Play,
    sound: Sound,
    on: [bool; 3],
    flats: Layer,
    flats_pass: Pass,
    flats_built: bool,
    photo: Layer,
    set_pass: Pass,
    camera: Backdrop,
    pose: Pose,
    shown: Exposure,
    exposure: i64,
    photographed: Option<i64>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

/// The waterline's height on screen (s units).
fn waterline() -> f64 {
    YH - FOC * HC / play::ECHO_M
}

fn build_passes(ctx: &Ctx, size: [u32; 2]) -> (Layer, Pass, Layer, Pass, Backdrop) {
    let flats = Layer::new(&ctx.gpu, [(size[0] / 2).max(1), (size[1] / 2).max(1)]);
    let flats_pass = Pass::new(&ctx.gpu, "echowand flats", FLATS, 4, None);
    let photo = Layer::new(&ctx.gpu, size);
    let set_pass = Pass::new(
        &ctx.gpu,
        "echowand set",
        SET,
        16 + 4 * MAX_NOTES,
        Some(&flats.view),
    );
    let camera = Backdrop::textured(&ctx.gpu, "echowand camera", CAMERA, &photo.view);
    (flats, flats_pass, photo, set_pass, camera)
}

impl Echowand {
    /// A height on screen as 0 (top) .. 1 (bottom).
    fn y01(&self, e: &PointerEvent) -> f64 {
        let h = self.size[1] as f64 / self.ppp;
        (e.y / h.max(1.0)).clamp(0.0, 1.0)
    }

    fn expose(&self) -> Exposure {
        let mut x = Exposure {
            pose: self.pose,
            roll: (self.t * 0.7).sin() * 0.6 + (self.t * 0.31).sin() * 0.4,
            ..Default::default()
        };
        for (i, n) in self.play.notes.iter().rev().take(MAX_NOTES).enumerate() {
            let (front, back) = self.play.reach(n);
            x.notes[i] = [front as f32, back as f32, n.vel, n.k as f32];
        }
        x
    }

    fn photograph(&mut self, ctx: &mut Ctx) {
        let e = self.shown;
        let mut data = [0.0f32; 16 + 4 * MAX_NOTES];
        data[0] = self.size[0] as f32;
        data[1] = self.size[1] as f32;
        data[4] = waterline() as f32;
        data[5] = play::ECHO_M as f32;
        data[6] = (self.exposure.rem_euclid(9973)) as f32 * 0.731;
        data[7] = (self.t % 10_000.0) as f32;
        data[8] = e.pose.raise as f32;
        data[9] = e.pose.blow as f32;
        data[10] = e.pose.tilt as f32;
        data[11] = e.roll as f32;
        data[12] = f32::from(u8::from(self.on[0]));
        data[13] = f32::from(u8::from(self.on[2]));
        data[14] = f32::from(u8::from(self.still));
        for (i, n) in e.notes.iter().enumerate() {
            data[16 + 4 * i..20 + 4 * i].copy_from_slice(n);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.flats_built {
            let fs = self.flats.size;
            let fd = [fs[0] as f32, fs[1] as f32, waterline() as f32, 3.7];
            self.flats_pass
                .render(&ctx.gpu, &mut enc, &self.flats.view, &fd);
            self.flats_built = true;
        }
        self.set_pass
            .render(&ctx.gpu, &mut enc, &self.photo.view, &data);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// A point (in points) at height `y01` across the middle of the screen.
    fn at(&self, x01: f64, y01: f64) -> [f64; 2] {
        let (w, h) = (
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        );
        [w * x01, h * y01]
    }
}

impl Toy for Echowand {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let (flats, flats_pass, photo, set_pass, camera) = build_passes(ctx, size);
        Ok(Echowand {
            play: Play::new(),
            sound: Sound::default(),
            on: [true; 3],
            flats,
            flats_pass,
            flats_built: false,
            photo,
            set_pass,
            camera,
            pose: Pose {
                raise: 1.0,
                ..Default::default()
            },
            shown: Exposure::default(),
            exposure: 0,
            photographed: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        // (one pipeline asked at a time: each ask that finds it still making gives its thread the core,
        // and a slice should give it once, not three times; all three are made side by side meanwhile)
        self.flats_pass.ready() && self.set_pass.ready() && self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        let (flats, flats_pass, photo, set_pass, camera) = build_passes(ctx, self.size);
        self.flats = flats;
        self.flats_pass = flats_pass;
        self.photo = photo;
        self.set_pass = set_pass;
        self.camera = camera;
        self.flats_built = false;
        self.photographed = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let y = self.y01(&e);
        // (the touch's own time, but never ahead of the frame's)
        let t = e.t.min(self.t.max(e.t - 0.1)).max(0.0);
        match e.phase {
            Phase::Down => {
                self.play.down(&self.sound, e.id, y, t);
                ctx.haptic();
                // the animator poses him for a touch at once, in an exposure of its own: the horn most of
                // the way up to his lips in it, and the note's first sound leaving the bell
                self.pose.raise += (1.0 - self.pose.raise) * 0.75;
                self.photographed = None;
            }
            Phase::Move => self.play.moved(&self.sound, e.id, y, t),
            Phase::Up | Phase::Cancel => self.play.up(&self.sound, e.id, t),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.sound.clock(t);
        self.play.update(&self.sound, t);
        // he raises the horn to play and keeps it up through a short rest; lowers it to listen
        let sounding = self.play.sounding();
        let recent = self
            .play
            .notes
            .last()
            .is_some_and(|n| n.off.is_none_or(|o| t - o < 0.9));
        let k = 1.0 - (-dt.clamp(0.0, 0.5) / 0.12).exp();
        let kb = 1.0 - (-dt.clamp(0.0, 0.5) / 0.05).exp();
        let raise = if recent { 1.0 } else { 0.0 };
        // (up quickly to play, down slowly to listen)
        let kr = if sounding { kb } else { k * 0.7 };
        self.pose.raise += (raise - self.pose.raise) * kr;
        self.pose.blow += (f64::from(u8::from(sounding)) - self.pose.blow) * kb;
        let tilt = self
            .play
            .notes
            .last()
            .map_or(0.0, |n| (f64::from(n.k) - 4.5) / 3.5);
        // (the horn follows the lips at once: it is the cue to which way a finger moves the note)
        self.pose.tilt += (tilt - self.pose.tilt) * kb;
        let rate = if self.still {
            EXPOSURES / 2.0
        } else {
            EXPOSURES
        };
        let d = (t * rate).floor() as i64;
        if d != self.exposure || self.photographed.is_none() {
            self.exposure = d;
            self.shown = self.expose();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.photographed != Some(self.exposure) {
            self.photograph(ctx);
            self.photographed = Some(self.exposure);
        }
        let frame = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let flick = 1.0 + 0.03 * k * ((self.exposure as f64 * 12.9898).sin() * 43_758.545).fract();
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (frame % 100_000.0) as f32,
                0.0,
                0.0,
                0.0,
                0.0,
                flick as f32,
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
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.play.release_all(&self.sound, self.t);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("high".to_string(), self.at(0.35, 0.1)),
            ("middle".to_string(), self.at(0.35, 0.5)),
            ("low".to_string(), self.at(0.35, 0.92)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let strokes = vec![
            info::Stroke::tap(0.3, self.at(0.3, 0.75)),
            info::Stroke::tap(0.65, self.at(0.3, 0.58)),
            info::Stroke::hold(1.0, 0.8, self.at(0.3, 0.42)),
        ];
        Some(info::Demo::new(
            "The boatman's horn. Touch high or low; the wall answers.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On the Königssee the boat stops by a rock wall, and the boatman plays his horn to it. Who answers?",
            "The wall. Sound crosses 294 metres of water and back in 1.7 seconds, and the air softens it.",
            "Touch high or low for a note. Hold it, slide it, and play in the gaps.",
            "The rules are above.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Die sieben Raben",
            maker: "the Diehl brothers",
            place: "Gräfelfing",
            year: 1937,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        let r = &self.sound.rules;
        r.wall.store(self.on[0], Ordering::Relaxed);
        r.speed.store(self.on[1], Ordering::Relaxed);
        r.air.store(self.on[2], Ordering::Relaxed);
        self.play.speed_on = self.on[1];
        self.photographed = None;
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Die sieben Raben",
            "the Diehl brothers, Gräfelfing, 1937",
            "Puppets on ball-jointed metal skeletons, carved and sewn, posed again for every frame and shot one at a time.",
        ).at(11.43, 48.12)
        .see(
            "Read about them at filmportal.de",
            "https://www.filmportal.de/en/node/265421",
        ),
        Exhibit::sound(
            "The flugelhorn",
            "a B-flat horn with a bugle's wide conical bore",
            "Softer than a trumpet. Here its lips buzz on a modelled bore, heard as a 1937 film's optical track carried sound.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Flugelhorn"),
        Exhibit::real(
            "The echo",
            "the Echowand, Königssee",
            "Its bare rock is 294 m from the boat's line. The horn's echo is usually single, rarely double; a cannon once drew seven.",
        ).here()
        .see("Read about it", "https://de.wikipedia.org/wiki/K%C3%B6nigssee"),
        Exhibit::place(
            "The Königssee, Bavaria",
            "Schönau am Königssee, Berchtesgaden National Park",
            "Take the electric boat toward St. Bartholomä. Partway it stops by the wall, and the boatman blows his horn.",
        )
        .see(
            "Visit the lake's boats",
            "https://www.seenschifffahrt.de/de/koenigssee/",
        ),
    ]
}

toy_kit::ios_shell!(Echowand);

#[cfg(test)]
mod place {
    #[test]
    fn the_place_is_the_boats_stop() {
        assert_eq!(super::PLACE, (super::lake::BOAT.1, super::lake::BOAT.0));
    }
}
