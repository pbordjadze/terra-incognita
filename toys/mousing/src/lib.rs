//! Mousing (a working title): a red fox hunting voles under the snow of a meadow in South Bohemia. It
//! hears one moving under the snow, crouches, leaps high and dives nose first; leaps aimed about 20° east
//! of magnetic north catch far more often (Červený et al., 2011). A touch turns the fox; held, it crouches
//! and the leap grows; let go, it leaps (`hunt.rs`). A quick tap is a step.
//!
//! It is laid as Hermína Týrlová made her wool films at Gottwaldov (*Sněhulák*, 1966): strands of wool
//! arranged on a sheet of glass under a camera that looks straight down, moved with tweezers and fingers
//! and shot a frame at a time. Here every mark is a strand or a tuft of yarn (`wool.rs`, `scene.rs`) laid
//! into a layer for each frame, on ones, and the camera photographs the glass over its card
//! (`glass.wgsl`). The sound is a South Bohemian dudy playing to the hunt (`sound.rs`).

pub mod hunt;
pub mod marks;
pub mod scene;
pub mod sound;
pub mod wool;

use hunt::{Event, Hunt};
use sound::{Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};
use wool::{Rng, View, Wool};

/// Where it is: the meadows of the Červený study's South Bohemian sites, near České Budějovice (lon, lat).
pub const PLACE: (f64, f64) = (14.47, 48.97);

/// Frames a second: on ones, every frame a new arrangement of the wool.
const FRAMES: f64 = 24.0;
/// The meadow's width across the glass (m).
const ACROSS: f64 = 3.8;

const GLASS: &str = include_str!("glass.wgsl");
/// The demo's ghost finger's ids (toy-kit `info.rs`: far from any a shell gives).
const GHOST: u64 = 1 << 48;

/// A touch `id` at `w` (m) to the hunt: one finger drives the fox, the first down; the demo's ghost plays
/// a round that never sets the best; a finger taken (the app sent away, Reduce Motion, a pinch) leaps
/// nowhere.
fn route(finger: &mut Option<u64>, hunt: &mut Hunt, id: u64, phase: Phase, w: [f64; 2]) {
    match phase {
        Phase::Down => {
            if finger.is_none() {
                *finger = Some(id);
                hunt.down(w, id >= GHOST);
            }
        }
        Phase::Move => {
            if *finger == Some(id) {
                hunt.moved(w);
            }
        }
        Phase::Up => {
            if *finger == Some(id) {
                *finger = None;
                hunt.up(w);
            }
        }
        Phase::Cancel => {
            if *finger == Some(id) {
                *finger = None;
                hunt.cancel();
            }
        }
    }
}

pub struct Mousing {
    hunt: Hunt,
    sound: Sound,
    painter: Painter,
    ground: Layer,
    live: Layer,
    camera: Backdrop,
    /// what the ground sheet shows: the holes laid on it and how filled each is, and the snow, once laid
    ground_key: Option<(u64, bool)>,
    drawn: Option<i64>,
    frame: i64,
    /// the catch's held frame has been laid
    held: bool,
    finger: Option<u64>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the lamp's brightening at a catch (s since)
    flash: f64,
    /// the hunt's events printed as they happen, for tuning a plan (`MOUSING_LOG=1`, off the web)
    log: bool,
}

impl Mousing {
    fn view(&self) -> View {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        View {
            s: w.min(h * 0.62) / ACROSS,
            origin: [w * 0.5, h * 0.5],
            ppp: self.ppp,
            size: [w, h],
        }
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.view().world([e.x * self.ppp, e.y * self.ppp])
    }

    fn snow(&self) -> bool {
        self.hunt.on[1]
    }

    /// The light on the table: lower as the misses mount, almost out in the night between rounds.
    fn light(&self) -> f64 {
        let mut l = 1.0 - 0.08 * self.hunt.misses.min(hunt::MISSES) as f64;
        if let Some(n) = self.hunt.night {
            let k = (n / 0.5).min(1.0) * (1.0 - ((n - 1.6) / 0.6).clamp(0.0, 1.0));
            l = l * (1.0 - k) + 0.32 * k;
        }
        let f = (1.0 - self.flash / 0.35).max(0.0);
        l + 0.14 * f
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let pan_of = |p: f64| p as f32;
        if self.log && !self.hunt.events.is_empty() {
            let d = hunt::dist(self.hunt.fox.p, self.hunt.vole.p);
            let (f, v) = (&self.hunt.fox, &self.hunt.vole);
            eprintln!(
                "mousing t={:.2} vole at {d:.2} m {:?} fox {:.2?} {:.2} want {:.2} vole {:.2?}",
                self.t, self.hunt.events, f.p, f.heading, f.want, v.p
            );
        }
        // (the fox hunting by itself buzzes no one's phone)
        let feel = !self.hunt.attract;
        let buzz = |ctx: &mut Ctx, h: Haptic| {
            if feel {
                ctx.feel(h);
            }
        };
        for i in 0..self.hunt.events.len() {
            match self.hunt.events[i] {
                Event::Crouch => buzz(ctx, Haptic::Tick),
                Event::Leap { len, .. } => {
                    let top = ((len - hunt::LMIN) / (hunt::LMAX - hunt::LMIN) * 6.0) as i8;
                    self.sound.hit(Hit::Phrase {
                        notes: [top, top + 1, top + 2, 0, 0, 0, 0, 0],
                        len: 3,
                        dur: 0.06,
                    });
                    self.sound.hit(Hit::Whoosh {
                        pan: pan_of(self.hunt.pan(self.hunt.fox.p)),
                    });
                }
                Event::Land { pan } => {
                    self.sound.hit(Hit::Thump {
                        vel: 0.6,
                        pan: pan_of(pan),
                    });
                }
                Event::Catch { knots } => {
                    self.flash = 0.0;
                    buzz(ctx, Haptic::Firm);
                    // the snap of the jaws and the vole's squeal, at once
                    let pan = pan_of(self.hunt.pan(self.hunt.fox.p));
                    self.sound.hit(Hit::Snap { pan });
                    self.sound.hit(Hit::Squeal { pan });
                    // a cadence home, longer the more knots there are
                    let run: [i8; 8] = [4, 3, 2, 1, 4, 2, 1, 0];
                    let n = (3 + knots.min(5)) as usize;
                    let mut notes = [0i8; 8];
                    notes[..n].copy_from_slice(&run[8 - n..]);
                    self.sound.hit(Hit::Phrase {
                        notes,
                        len: n as u8,
                        dur: 0.11,
                    });
                }
                Event::Best { .. } => {
                    self.sound.hit(Hit::Phrase {
                        notes: [0, 4, 7, 8, 7, 0, 0, 0],
                        len: 5,
                        dur: 0.12,
                    });
                }
                Event::Miss { pan } => {
                    buzz(ctx, Haptic::Soft);
                    self.sound.hit(Hit::Poof { pan: pan_of(pan) });
                    self.sound.hit(Hit::Groan);
                    self.sound.hit(Hit::Sneeze { pan: pan_of(pan) });
                    // and the vole, up out of the snow somewhere else, chirps at it
                    let at = pan_of(self.hunt.pan(self.hunt.vole.p));
                    self.sound.hit(Hit::Chirp { pan: at });
                }
                Event::Step { pan } => self.sound.hit(Hit::Crunch { pan: pan_of(pan) }),
                Event::Dusk => self.sound.hit(Hit::Drone { on: false }),
                Event::Dawn => self.sound.hit(Hit::Drone { on: true }),
            }
        }
        self.hunt.events.clear();
        let v = &self.hunt.vole;
        let heard = if v.taken { 0.0 } else { v.twitch };
        let near = (1.0 - hunt::dist(self.hunt.fox.p, v.p) / 6.0).clamp(0.3, 1.0);
        let crouch = self
            .hunt
            .crouch_len()
            .map(|l| ((l - hunt::LMIN) / (hunt::LMAX - hunt::LMIN) * 6.0).floor())
            .unwrap_or(-1.0);
        self.sound.set(
            (heard * near) as f32,
            self.hunt.pan(v.p) as f32,
            crouch as f32,
        );
    }

    fn lay(&mut self, ctx: &mut Ctx) {
        let view = self.view();
        let holes = self.hunt.holes.iter().fold(0u64, |k, h| {
            k.rotate_left(7) ^ h.seed.wrapping_add(h.stage())
        });
        let key = (holes, self.snow());
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.ground_key != Some(key) {
            let mut w = Wool::new(&mut self.painter, view, 0);
            scene::ground(&mut w, &self.hunt, key.1);
            self.painter.render(
                &ctx.gpu,
                &mut enc,
                &self.ground.view,
                self.ground.size,
                Some([0.0; 4]),
            );
            self.ground_key = Some(key);
        }
        self.live.clear(&mut enc);
        self.ground.composite(&mut enc, &self.live.view);
        let frame = if self.still { 0 } else { self.frame as u64 };
        let mut w = Wool::new(&mut self.painter, view, frame);
        scene::live(&mut w, &self.hunt, self.t, key.1);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.live.view, self.live.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn fox_pt(&self) -> [f64; 2] {
        scene::point(&self.view(), self.hunt.fox.p)
    }
    fn vole_pt(&self) -> [f64; 2] {
        scene::point(&self.view(), self.hunt.vole.p)
    }
}

impl Toy for Mousing {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ground = Layer::new(&ctx.gpu, size);
        let live = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "mousing glass", GLASS, &live.view);
        let mut m = Mousing {
            hunt: Hunt::new(11),
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            ground,
            live,
            camera,
            ground_key: None,
            drawn: None,
            frame: 0,
            held: false,
            finger: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            flash: 10.0,
            log: cfg!(not(target_arch = "wasm32")) && std::env::var_os("MOUSING_LOG").is_some(),
        };
        m.hunt.set_bounds(m.view().half());
        Ok(m)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.ground = Layer::new(&ctx.gpu, self.size);
        self.live = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "mousing glass", GLASS, &self.live.view);
        self.ground_key = None;
        self.drawn = None;
        self.hunt.set_bounds(self.view().half());
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        route(&mut self.finger, &mut self.hunt, e.id, e.phase, w);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.flash += dt;
        self.hunt.run(dt);
        self.hear(ctx);
        let rate = if self.still { FRAMES / 4.0 } else { FRAMES };
        if self.hunt.beat <= 0.0 {
            self.frame = (t * rate).floor() as i64;
            self.held = false;
        } else if !self.held {
            // held on the catch: the strike is laid once, and that frame stands, the wool unmoved
            self.held = true;
            self.drawn = None;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.frame) {
            self.lay(ctx);
            self.drawn = Some(self.frame);
        }
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = Rng::new(self.frame as u64 ^ 0x6A7E);
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (r.signed() * 0.8 * self.ppp * k) as f32,
                (r.signed() * 0.6 * self.ppp * k) as f32,
                (self.frame.rem_euclid(100_000)) as f32,
                self.light() as f32,
                self.ppp as f32,
                if self.snow() { 1.0 } else { 0.0 },
                k as f32 * 0.0 + if self.still { 1.0 } else { 0.0 },
                (1.0 + 0.025 * r.signed() * k) as f32,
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

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.hunt.best))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(b) = saved
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<u32>().ok())
        {
            self.hunt.best = b.min(99);
            if self.hunt.attract {
                self.hunt.mark = self.hunt.best;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("fox".into(), self.fox_pt()),
            ("vole".into(), self.vole_pt()),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = self.vole_pt();
        let len = hunt::dist(self.hunt.fox.p, self.hunt.vole.p) - 0.2;
        Some(info::Demo::new(
            "Hold where the snow stirs. Let go to leap.",
            vec![info::Stroke::hold(0.5, hunt::hold_for(len).max(0.3), v)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A red fox in a snowy South Bohemian meadow hears a vole under the snow, leaps high and dives nose first.",
            "Hold where the snow stirs: the fox turns and crouches, and the longer you hold, the further it leaps. Let go to leap.",
            "Which way should it face? Leaps aimed a little east of north, the violet line on the compass, catch most often. No one knows why for sure.",
            "Each vole caught hangs on the red yarn; the blue button sewn on it marks your best round. Three dives into empty snow drop the three balls of wool, and night comes.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Sněhulák",
            maker: "Hermína Týrlová",
            place: "Gottwaldov",
            year: 1966,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&hunt::RULES, &self.hunt.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.hunt.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Mousing);

/// The museum card: the film the toy is drawn after, and the phenomenon's sources (Terra's
/// card reads it before the toy opens).
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Sněhulák (The Snowman)",
            "Hermína Týrlová, Filmové studio Gottwaldov, 1966",
            "Strands of wool laid on glass under a camera looking straight down, moved with tweezers and fingers, a frame at a time.",
        ).at(17.67, 49.22)
        .see(
            "Read about her wool films",
            "https://animationobsessive.substack.com/p/a-legends-animated-wool",
        ),
        Exhibit::sound(
            "The dudy",
            "The bagpipe of South Bohemia, played at Strakonice",
            "Bellows-blown, a single chanter and one long drone two octaves under it, both on single reeds.",
        ).at(13.90, 49.26)
        .see("Read about the dudy", "https://en.wikipedia.org/wiki/Bock_(bagpipe)"),
        Exhibit::real(
            "Directional preference may enhance hunting accuracy in foraging foxes",
            "Červený, Begall, Koubek, Nováková and Burda, Biology Letters, 2011",
            "Of 592 leaps, those aimed a little east of north killed 73% of the time, those aimed the opposite way 60%, and those aimed any other way only 18%.",
        ).here()
        .see("Read the paper", "https://doi.org/10.1098/rsbl.2010.1145"),
        Exhibit::place(
            "South Bohemia, Czech Republic",
            "Meadows and fishponds round České Budějovice and Třeboň",
            "Walk the field edges after fresh snow, early, and keep still. Which way is the fox facing when it jumps?",
        )
        .see("Read about the region", "https://en.wikipedia.org/wiki/South_Bohemian_Region"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ghost_plays_the_demo_and_a_cancel_never_leaps() {
        let mut h = Hunt::new(5);
        let mut finger = None;
        let at = h.vole.p;
        route(&mut finger, &mut h, GHOST, Phase::Down, at);
        assert!(h.demo && !h.counts);
        h.run(0.8);
        assert!(matches!(h.fox.pose, hunt::Pose::Crouch { .. }));
        h.events.clear();
        route(&mut finger, &mut h, GHOST, Phase::Cancel, at);
        assert!(finger.is_none() && matches!(h.fox.pose, hunt::Pose::Idle));
        assert!(!h.events.iter().any(|e| matches!(e, Event::Leap { .. })));
        route(&mut finger, &mut h, 1, Phase::Down, at);
        assert!(!h.demo && h.counts && finger == Some(1));
    }
}
