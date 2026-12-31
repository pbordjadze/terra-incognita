//! Elkmont (a working title; painting-company row 217's family, made local): the synchronous
//! fireflies, Photinus carolinus, in the woods at Elkmont in the Great Smoky Mountains on a June
//! night, seen from the trail. They come out as the light goes; at first a few flash at random, and as
//! more come out their bursts fall together, until the whole wood flashes as one about every twelve
//! seconds and goes dark between (swarm.rs). The females answer from the leaf litter. A finger is a
//! small light the males read as one of their own: hold it in the dark and the wood's next burst
//! starts from it.

pub mod engraved;
pub mod forest;
pub mod sound;
pub mod swarm;

#[cfg(test)]
mod restore_tests;

use forest::{Forest, EYE};
use serde::{Deserialize, Serialize};
use swarm::Swarm;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{Ctx, Phase, PointerEvent, Toy};

/// Where the toy is: the Elkmont trailhead by the Little River (lon, lat).
pub const PLACE: (f64, f64) = (-83.582, 35.656);

/// How far along the finger's ray the light is held (m).
const LAMP_M: f32 = 5.5;
/// The light's own flash: about as long and as often as a male's in a burst.
const LAMP_EVERY_S: f64 = swarm::INTERFLASH_S;
/// Its burst: this many flashes, then dark until the finger is lifted and put down again.
const LAMP_BURST: u32 = 6;
/// The finger id a quick tap's light keeps until its one flash.
const TAPPED: u64 = u64::MAX;

pub struct Elkmont {
    /// the film the woods are engraved on, a frame at a time (`engraved`), and the frame on it
    film: Layer,
    drawn: Option<i64>,
    painter: Painter,
    swarm: Swarm,
    forest: Forest,
    t: f64,
    /// The finger's light: which finger, where (points), its next flash, the flashes given.
    lamp: Option<(u64, [f64; 2], f64, u32)>,
    lamp_last: f64,
    lamp_at: [f32; 3],
    soft: bool,
    ears: std::sync::Arc<sound::Ears>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    t: f64,
}

/// The view: the focal length (px) and the horizon's height (px from the top).
pub struct View {
    pub f: f32,
    pub cx: f32,
    pub horizon: f32,
}

impl View {
    fn of(ctx: &Ctx, sway: f32) -> View {
        let (w, h) = (ctx.width as f32, ctx.height as f32);
        // the woods fill the width; on a wide screen, not so close the flies' band is a sliver
        let f = (0.5 * w / 0.58).max(0.6 * h);
        View {
            f,
            cx: 0.5 * w + sway,
            horizon: 0.42 * h,
        }
    }
    /// A place in the woods on the screen (px), and its depth.
    pub fn project(&self, p: [f32; 3]) -> Option<([f32; 2], f32)> {
        if p[2] < 0.3 {
            return None;
        }
        Some((
            [
                self.cx + self.f * p[0] / p[2],
                self.horizon - self.f * (p[1] - EYE) / p[2],
            ],
            p[2],
        ))
    }
    /// The place `m` metres along the ray through a screen point (px).
    fn unproject(&self, px: [f32; 2], m: f32) -> [f32; 3] {
        let d = [
            (px[0] - self.cx) / self.f,
            (self.horizon - px[1]) / self.f,
            1.0,
        ];
        let n = (d[0] * d[0] + d[1] * d[1] + 1.0).sqrt();
        [d[0] / n * m, EYE + d[1] / n * m, d[2] / n * m]
    }
}

impl Elkmont {
    /// What the sound hears after the swarm ran on from `before`: the males that flashed since, and how
    /// many are out.
    fn hear(&self, before: f64) {
        let flashed = self
            .swarm
            .males
            .iter()
            .filter(|m| m.last_flash > before)
            .count();
        let e = &self.ears;
        e.flashes.add(flashed as f32);
        e.out.set(self.swarm.out as f32);
    }

    /// How much of the day's last light is left (1 at the start, 0 by night).
    fn dusk(&self) -> f32 {
        (1.0 - self.t / (swarm::EMERGE_S * 1.1)).clamp(0.0, 1.0) as f32
    }

    /// Cuts frame `d` into the film: on Reduce Motion the same cut every frame, so nothing boils.
    fn engrave(&mut self, ctx: &mut Ctx, d: i64) {
        let v = View::of(ctx, self.sway(ctx));
        let ppp = ctx.ppp as f32;
        let dusk = self.dusk();
        let burst = (self.swarm.light / 120.0).min(1.0);
        let d = if self.soft {
            0
        } else {
            d.rem_euclid(1 << 30) as u32
        };
        let mut fr = engraved::Frame {
            p: &mut self.painter,
            d,
            ppp,
            dye: 0.55 + 0.3 * engraved_h(d),
            off: 3.0 * ppp,
            depth: 1.0,
        };
        if engraved::Frame::woods(d, dusk, burst, self.soft) {
            engraved::trunks(&mut fr, &v, &self.forest);
            engraved::leaves(&mut fr, &v, &self.forest);
            engraved::ferns(&mut fr, &v, &self.forest);
        }
        engraved::flies(&mut fr, &v, &self.swarm);
        let lit = self.lamp.is_some() || self.swarm.t - self.lamp_last < 0.5;
        if lit {
            let g = Swarm::pulse(self.swarm.t - self.lamp_last);
            let g = if self.lamp.is_some() { g.max(0.3) } else { g };
            engraved::lamp(&mut fr, &v, self.lamp_at, g);
        }
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        // black leader
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.film.view,
            size,
            Some([0.006, 0.006, 0.008, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn sway(&self, ctx: &Ctx) -> f32 {
        if self.soft {
            return 0.0;
        }
        (self.t * 0.07).sin() as f32 * 0.012 * ctx.width as f32
    }
}

impl Toy for Elkmont {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let seed = std::env::var("ELKMONT_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x5eed_e1c5);
        Ok(Elkmont {
            ears: Default::default(),
            painter: Painter::new(&ctx.gpu),
            swarm: Swarm::new(seed),
            forest: Forest::new(seed ^ 0x7_4ee),
            t: 0.0,
            lamp: None,
            lamp_last: -100.0,
            lamp_at: [0.0, EYE, LAMP_M],
            soft: ctx.reduce_motion,
            film: Layer::new(&ctx.gpu, [ctx.width, ctx.height]),
            drawn: None,
        })
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.lamp.is_none_or(|l| l.0 == TAPPED) {
                    // the light flashes at once, then every interflash while held
                    self.lamp = Some((e.id, [e.x, e.y], self.swarm.t, 0));
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if let Some(l) = self.lamp.as_mut() {
                    if l.0 == e.id {
                        l.1 = [e.x, e.y];
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(l) = self.lamp.filter(|l| l.0 == e.id) {
                    if (2..LAMP_BURST).contains(&l.3) && e.phase == Phase::Up {
                        self.swarm.lamp_burst_done(self.lamp_at);
                    }
                    self.lamp = None;
                    if l.3 == 0 && e.phase == Phase::Up {
                        // a tap too quick for its flash still gives one, then lets go
                        self.lamp = Some((TAPPED, l.1, l.2, 0));
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.min(0.1);
        self.t += dt;
        let v = View::of(ctx, self.sway(ctx));
        let k = ctx.ppp as f32;
        if let Some((_, at, next, given)) = self.lamp {
            let px = [at[0] as f32 * k, at[1] as f32 * k];
            let mut m = LAMP_M;
            // held low, the light lies just above the leaf litter, nearer
            let low = v.unproject(px, 1.0);
            if low[1] < EYE {
                m = m.min((EYE - 0.35) / (EYE - low[1]));
            }
            self.lamp_at = v.unproject(px, m);
            if self.swarm.t >= next {
                self.lamp_last = self.swarm.t;
                self.swarm.lamp(self.lamp_at);
                self.ears.lamp.add(1.0);
                let given = given + 1;
                if given == LAMP_BURST {
                    self.swarm.lamp_burst_done(self.lamp_at);
                }
                if self.lamp.is_some_and(|l| l.0 == TAPPED) {
                    self.lamp = None;
                } else if let Some(l) = self.lamp.as_mut() {
                    // a burst like a male's, then dark while held
                    l.2 = if given >= LAMP_BURST {
                        f64::INFINITY
                    } else {
                        next + LAMP_EVERY_S
                    };
                    l.3 = given;
                }
            }
        }
        // fine steps, so a flash seen is answered on time
        let n = (dt / (1.0 / 60.0)).ceil().max(1.0) as usize;
        let before = self.swarm.t;
        for _ in 0..n {
            self.swarm.step(dt / n as f64);
        }
        self.hear(before);
        if std::env::var_os("ELKMONT_CENSUS").is_some() {
            let (b, r, w) = self.swarm.census();
            println!(
                "t {:.2} out {} burst {b} resting {r} ready {w} females {:.2} light {:.1}",
                self.t,
                self.swarm.out,
                (0..self.swarm.females.len())
                    .map(|i| self.swarm.female_glow(i))
                    .sum::<f32>(),
                self.swarm.light
            );
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        if self.film.size != [ctx.width, ctx.height] {
            self.film = Layer::new(&ctx.gpu, [ctx.width, ctx.height]);
            self.drawn = None;
        }
        // a new frame twenty-four times a second, cut into black leader; between, the last one shows
        let d = (self.t * engraved::FRAMES_HZ).floor() as i64;
        if self.drawn != Some(d) {
            self.engrave(ctx, d);
            self.drawn = Some(d);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.film.composite(&mut enc, out);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.soft = ctx.reduce_motion;
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn demo(&self, ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        let [w, h] = ctx.points();
        Some(toy_kit::info::Demo::new(
            "Fireflies in the Smokies. Hold your light low.",
            vec![toy_kit::info::Stroke::hold(0.5, 6.0, [0.42 * w, 0.62 * h])],
        ))
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(toy_kit::info::Style {
            name: "Blinkity Blank",
            maker: "Norman McLaren",
            place: "National Film Board of Canada, Montreal",
            year: 1955,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "June nights at Elkmont, in the Great Smoky Mountains. The fireflies flash together, in waves.",
            "Each male flashes a few times, rests until the woods go dark, then starts on the first flash he sees. The switch above is his rest.",
            "Hold your light low: a female may answer.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&swarm::RULES, &self.swarm.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.swarm.on.get_mut(i) {
            *o = on;
        }
    }

    fn save(&self) -> Option<String> {
        // (held to where `restore` holds it, so a save given back saves the same once the clock has run past)
        serde_json::to_string(&Saved {
            t: self.t.min(MOST_T),
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(s) = serde_json::from_str::<Saved>(saved) {
            if s.t >= swarm::EMERGE_S {
                // a save from far on (or a junk one) comes back at most 11 days in: past that, adding a
                // frame's time would no longer move the clock, and the picture would stop
                self.t = s.t.min(MOST_T);
                self.swarm.all_out();
            }
        }
    }
}

/// The latest a save comes back, seconds (about 11 days in).
const MOST_T: f64 = 1.0e6;

toy_kit::ios_shell!(Elkmont);

/// How much of the dye's brushful lands, frame by frame (0..1).
fn engraved_h(d: u32) -> f32 {
    ((d.wrapping_mul(2_654_435_761) >> 8) & 0xFFFF) as f32 / 65_536.0
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Blinkity Blank",
            "Norman McLaren, National Film Board of Canada, Montreal, 1955",
            "Cut by hand into black film, a frame at a time; many frames left blank.",
        ).at(-73.57, 45.50)
        .see(
            "Watch it at the NFB",
            "https://www.nfb.ca/film/blinkity-blank/",
        ),
        Exhibit::sound(
            "Dots",
            "Norman McLaren, National Film Board of Canada, 1940",
            "Pen and ink drawn straight onto the soundtrack. Light reads it as the film runs.",
        ).at(-75.70, 45.42)
        .see("Hear it at the NFB", "https://www.nfb.ca/film/dots/"),
        Exhibit::real(
            "Synchronous fireflies",
            "Photinus carolinus, Elkmont, Great Smoky Mountains",
            "Each June the males flash together in bursts, then all go dark at once.",
        ).here()
        .see(
            "See it in the park",
            "https://www.nps.gov/grsm/learn/nature/fireflies.htm",
        ),
        Exhibit::place(
            "Elkmont, Great Smoky Mountains",
            "Late May or early June, after dark",
            "In those weeks, night visits are by lottery. Use red light only, and stay on the trail.",
        )
        .see("Plan a visit at the National Park Service", "https://www.nps.gov/grsm/learn/nature/fireflies.htm"),
    ]
}
