//! Victoria (a working title): the giant water lily of the Amazon, Victoria amazonica, on Lago Janauari by
//! the Rio Negro near Manaus. A flower opens at dusk, white, warm and smelling of pineapple; scarab beetles
//! fly in from the flowers of the night before, and it closes on them at dawn. The next dusk it opens again,
//! pink, and lets them go, dusted with its pollen, to that evening's white flowers (life.rs).
//!
//! Drawn as Disney's Ink and Paint department made Flowers and Trees (1932): the animators' drawings traced
//! in ink onto cels and painted on the back, flat and opaque, from the paint lab's numbered paints; the cels
//! laid over a watercolour background and photographed, a new drawing twelve times a second; dusk, night and
//! dawn each its own colour model and background, the day changing by the camera's dissolve. In Paint by
//! Moonlight's palette: each petal is inked first, bare, then flooded with its paint from where it springs,
//! two gold sparkles at its edge and the next note of a pentatonic tune; the second night repaints it pink.
//! A tap on a flower moves it on to what comes next. painting-company: batch seven.

pub mod cel;
pub mod drawing;
pub mod flower;
pub mod later;
pub mod life;
pub mod scene;
pub mod sound;
mod wash;

use cel::{Cels, Sheet};
use drawing::{Ripple, Scene, Sparkle, RIPPLE_S, SPARKLE_S};
use life::{Coat, Event, Life, Stage, DAY};
use scene::{Cam, Pad};
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};
use wash::Paintings;

/// Lago Janauari, across the Rio Negro from Manaus (lon, lat; approximate).
pub const PLACE: (f64, f64) = (-60.05, -3.2);
pub const SEED: u64 = 0x1932_0730;
/// Drawings a second: the studio's animation on twos, under a 24-frame camera.
const DRAWINGS: f64 = 12.0;
/// A tap: quicker than this, and moving less than this many points.
const TAP_S: f64 = 0.5;
const TAP_PT: f64 = 16.0;
/// Run ahead this far before the first frame, so a flower is already opening.
const AHEAD_S: f32 = 3.2;

/// The weights of the dusk, night and dawn backgrounds at a time of day (the camera's dissolves).
pub fn light(clock: f32) -> [f32; 3] {
    let ramp = |a: f32, b: f32| ((clock - a) / (b - a)).clamp(0.0, 1.0);
    if clock < 26.0 {
        [1.0, 0.0, 0.0]
    } else if clock < 32.0 {
        let k = ramp(26.0, 32.0);
        [1.0 - k, k, 0.0]
    } else if clock < 54.0 {
        [0.0, 1.0, 0.0]
    } else if clock < 60.0 {
        let k = ramp(54.0, 60.0);
        [0.0, 1.0 - k, k]
    } else if clock < 70.0 {
        [0.0, 0.0, 1.0]
    } else {
        let k = ramp(70.0, DAY);
        [k, 0.0, 1.0 - k]
    }
}

struct Finger {
    id: u64,
    down: [f64; 2],
    t: f64,
    moved: f64,
}

pub struct Victoria {
    life: Life,
    pads: Vec<Pad>,
    cam: Cam,
    paintings: Paintings,
    cels: Cels,
    sheet: Sheet,
    ripples: Vec<Ripple>,
    sparkles: Vec<Sparkle>,
    sound: sound::Sound,
    finger: Option<Finger>,
    drawn: Option<i64>,
    t: f64,
    ppp: f64,
    ahead: f32,
    drops: i32,
}

impl Victoria {
    /// The flower nearest a point on the screen (pixels), if the point is on it or close.
    fn flower_at(&self, q: [f32; 2]) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, f) in self.life.flowers.iter().enumerate() {
            if !f.shown() || matches!(f.stage, Stage::Rising | Stage::Gone) {
                continue;
            }
            let c = self.life.centre(i);
            let Some(p) = self.cam.project([c[0], c[1] + 0.06, c[2]]) else {
                continue;
            };
            let reach = (0.22 * self.cam.scale(c[2])).max(26.0 * self.ppp as f32);
            let d = (q[0] - p[0]).hypot((q[1] - p[1]) * 1.3);
            if d < reach && best.is_none_or(|(_, b)| d < b) {
                best = Some((i, d));
            }
        }
        best.map(|b| b.0)
    }

    fn tap(&mut self, ctx: &mut Ctx, q: [f32; 2]) {
        if let Some(i) = self.flower_at(q) {
            if self.life.nudge(i) {
                ctx.haptic();
                return;
            }
        }
        // the water: a drop, and its ring
        if let Some(w) = self.cam.water(q) {
            self.ripples.push(Ripple {
                x: w[0],
                z: w[1],
                age: 0.0,
                size: 0.1,
            });
            self.drops += 1;
            self.sound.cue(sound::Cue::Drop(
                [0, 2, 4, 2, 1, 3][self.drops as usize % 6],
            ));
        }
    }

    /// What the day's events ask of the sound and the picture.
    fn events(&mut self) {
        let events = std::mem::take(&mut self.life.events);
        let mut sparkled: Vec<(usize, usize)> = Vec::new();
        for e in events {
            match e {
                Event::Filled(i, k, coat) => {
                    if k < life::RINGS[0] {
                        continue;
                    }
                    let pan = {
                        let c = self.life.centre(i);
                        ((c[0] / c[2]) * 2.0).clamp(-1.0, 1.0)
                    };
                    self.sound.cue(match coat {
                        Coat::Pink => sound::Cue::Pink(k as i32, pan),
                        _ => sound::Cue::White(k as i32, pan),
                    });
                    // the sparkles come once a whole whorl is painted: two, at its last petal's tip
                    let ring = life::ring_of(k).0;
                    let whorl_done = (0..life::PETALS)
                        .filter(|&q| life::ring_of(q).0 == ring)
                        .all(|q| self.life.flowers[i].petals[q].flood >= 1.0);
                    if !whorl_done || sparkled.contains(&(i, ring)) {
                        continue;
                    }
                    sparkled.push((i, ring));
                    let f = &self.life.flowers[i];
                    let c = self.life.centre(i);
                    let pose = flower::pose(f);
                    let p = flower::petal(c, &pose, f.seed, k, 4);
                    let z = c[2];
                    if let Some(tip) = self.cam.project(p.tip) {
                        let s = (0.05 * self.cam.scale(z)).clamp(5.0, 22.0) * self.ppp as f32 / 3.0;
                        // two sparkles at the paint's edge, as a fill finishes in the app
                        for (d, k2) in [(-0.6f32, 1.0f32), (0.8, 0.7)] {
                            self.sparkles.push(Sparkle {
                                at: [tip[0] + d * s, tip[1] - k2 * s * 0.6],
                                age: -0.08 * k2,
                                size: s * k2,
                            });
                        }
                    }
                }
                Event::TakeOff(_) => self.sound.cue(sound::Cue::TakeOff),
                Event::Lands(_) => self.sound.cue(sound::Cue::Land),
                Event::Closes(_) => self.sound.cue(sound::Cue::Close),
                Event::Sinks(i) | Event::Rises(i) => {
                    let c = self.life.centre(i);
                    self.ripples.push(Ripple {
                        x: c[0],
                        z: c[2],
                        age: 0.0,
                        size: 0.4,
                    });
                    self.sound.cue(if matches!(e, Event::Sinks(_)) {
                        sound::Cue::Sink
                    } else {
                        sound::Cue::Rise
                    });
                }
                Event::Opens(..) => {}
            }
        }
        if self.sparkles.len() > 64 {
            self.sparkles.drain(..self.sparkles.len() - 64);
        }
        if self.ripples.len() > 24 {
            self.ripples.drain(..self.ripples.len() - 24);
        }
    }

    fn step(&mut self, dt: f32) {
        self.life.step(dt);
        self.events();
        for r in self.ripples.iter_mut() {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age < RIPPLE_S);
        for s in self.sparkles.iter_mut() {
            s.age += dt;
        }
        self.sparkles.retain(|s| s.age < SPARKLE_S);
    }
}

impl Toy for Victoria {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let cam = Cam::new(ctx.width as f32, ctx.height as f32);
        Ok(Victoria {
            life: Life::new(SEED),
            pads: scene::pads(SEED ^ 0x9ad5),
            cam,
            paintings: Paintings::new(&ctx.gpu, ctx.width, ctx.height),
            cels: Cels::new(&ctx.gpu),
            sheet: Sheet::default(),
            ripples: Vec::new(),
            sparkles: Vec::new(),
            sound: sound::Sound::default(),
            finger: None,
            drawn: None,
            t: 0.0,
            ppp: ctx.ppp,
            ahead: 0.0,
            drops: 0,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        // the evening run ahead a third of a second at a time, then the three backgrounds painted, a strip
        // a slice, once their pipelines (compiled on a thread of their own from the start) are ready
        if self.ahead < AHEAD_S {
            let mut n = 0;
            while self.ahead < AHEAD_S && n < 5 {
                self.step(1.0 / 30.0);
                self.ahead += 1.0 / 30.0;
                n += 1;
            }
            return false;
        }
        if !self.paintings.ready() {
            // the pipelines are still compiling: give their thread the core
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::sleep(std::time::Duration::from_millis(1));
            return false;
        }
        let done = self
            .paintings
            .step(&ctx.gpu, &self.cam, &self.pads, wash::WARM_MS);
        if !done && self.paintings.busy() {
            // a strip still painting: give the driver's threads the core rather than spin
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        done
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.cam = Cam::new(ctx.width as f32, ctx.height as f32);
        self.ppp = ctx.ppp;
        self.paintings.resize(&ctx.gpu, ctx.width, ctx.height);
        self.drawn = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        down: [e.x, e.y],
                        t: e.t,
                        moved: 0.0,
                    });
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.moved = f.moved.max((e.x - f.down[0]).hypot(e.y - f.down[1]));
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(f) = self.finger.take_if(|f| f.id == e.id) else {
                    return;
                };
                if e.phase == Phase::Up && e.t - f.t < TAP_S && f.moved < TAP_PT {
                    let k = ctx.ppp as f32;
                    self.tap(ctx, [f.down[0] as f32 * k, f.down[1] as f32 * k]);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1) as f32;
        self.t += dt as f64;
        if ctx.width as f32 != self.cam.w || ctx.height as f32 != self.cam.h {
            self.resize(ctx);
        }
        self.step(dt);
        let flying = self
            .life
            .beetles
            .iter()
            .filter(|b| matches!(b.doing, life::Doing::Flying(_)))
            .count();
        self.sound.set(flying, light(self.life.clock));
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.paintings.done() {
            // a resized screen's paintings, made again a strip at a time while the old ones stretch to fit
            self.paintings
                .step(&ctx.gpu, &self.cam, &self.pads, wash::FRAME_MS);
        }
        let w = light(self.life.clock);
        let n = (self.t * DRAWINGS).floor() as i64;
        if self.drawn != Some(n) {
            Scene {
                cam: self.cam,
                life: &self.life,
                light: w,
                n,
                ppp: ctx.ppp as f32,
                ripples: &self.ripples,
                sparkles: &self.sparkles,
                pads: &self.pads,
            }
            .draw(&mut self.sheet);
            self.cels.upload(&ctx.gpu, &self.sheet.v);
            self.drawn = Some(n);
        }
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.paintings.render(&ctx.gpu, &mut enc, target, size, w);
        self.cels.render(&ctx.gpu, &mut enc, target, size);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.life.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(c) = saved_clock(saved) {
            self.life.clock = c;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        let mut out = Vec::new();
        if k <= 0.0 {
            return out;
        }
        // the flower a tap would move on, nearest the eye (the demo's)
        if let Some(i) = (0..self.life.flowers.len())
            .filter(|&i| {
                let f = &self.life.flowers[i];
                f.p >= 1.0
                    && matches!(
                        f.stage,
                        Stage::Bud | Stage::White | Stage::Closed | Stage::Pink
                    )
            })
            .min_by(|&a, &b| self.life.centre(a)[2].total_cmp(&self.life.centre(b)[2]))
        {
            let c = self.life.centre(i);
            if let Some(p) = self.cam.project([c[0], c[1] + 0.06, c[2]]) {
                out.push(("next".to_string(), [p[0] as f64 / k, p[1] as f64 / k]));
            }
        }
        let names = [
            (Stage::Bud, "bud"),
            (Stage::White, "white"),
            (Stage::Closed, "closed"),
            (Stage::Pink, "pink"),
        ];
        for (stage, name) in names {
            // the nearest flower in that stage
            if let Some(i) = (0..self.life.flowers.len())
                .filter(|&i| self.life.flowers[i].stage == stage)
                .min_by(|&a, &b| self.life.centre(a)[2].total_cmp(&self.life.centre(b)[2]))
            {
                let c = self.life.centre(i);
                if let Some(p) = self.cam.project([c[0], c[1] + 0.06, c[2]]) {
                    out.push((name.to_string(), [p[0] as f64 / k, p[1] as f64 / k]));
                }
            }
        }
        out
    }

    fn demo(&self, ctx: &Ctx) -> Option<Demo> {
        let [w, h] = ctx.points();
        let at = self
            .anchors()
            .into_iter()
            .find(|(n, _)| n == "next")
            .map(|a| a.1)
            .unwrap_or([0.5 * w, 0.62 * h]);
        Some(Demo::new(
            "Giant water lilies open at dusk. Tap a bud.",
            vec![Stroke::tap(0.6, at)],
        ))
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Near Manaus, a giant water lily opens at dusk: white, warm, smelling of pineapple. Beetles fly in; at dawn it closes on them.",
            "The next dusk it opens pink and lets them go, dusted with pollen, to the new white flowers. The rules are above.",
            "Tap a flower to move it on.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Flowers and Trees",
            maker: "the Ink and Paint department, Walt Disney Productions",
            place: "Hollywood",
            year: 1932,
        })
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&life::RULES, &self.life.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.life.set(i, on);
        self.events();
        self.drawn = None;
    }
}

toy_kit::ios_shell!(Victoria);

/// The day's clock in a save (seconds into the day), or None: the remainder taken before narrowing to an
/// f32, so a clock of 1e39 (past f32's range) is a time of day, never infinity and then NaN.
fn saved_clock(saved: &str) -> Option<f32> {
    serde_json::from_str::<serde_json::Value>(saved)
        .ok()
        .and_then(|v| v.get("clock").and_then(|c| c.as_f64()))
        .filter(|c| c.is_finite())
        .map(|c| c.rem_euclid(DAY as f64) as f32)
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Flowers and Trees",
            "Walt Disney Productions, Hollywood, 1932",
            "Ink traced on clear cels, flat paint on their backs, laid over a painted background: the first cartoon in full Technicolor.",
        ).at(-118.27, 34.08)
        .see("Read about it at the Walt Disney Family Museum", "https://www.waltdisney.org/flowers-and-trees-first-color-movie"),
        Exhibit::sound(
            "The Silly Symphonies' sound",
            "Bert Lewis and Frank Churchill, Walt Disney Productions, 1932",
            "A small studio orchestra catching every move, on a variable-density optical track printed beside the picture.",
        ).at(-118.27, 34.08)
        .see("Read about the composers at the Walt Disney Family Museum", "https://www.waltdisney.org/blog/composing-walt-disneys-silly-symphonies-historian-ross-care-musical-interlude-features"),
        Exhibit::real(
            "The giant water lily's two nights",
            "Seymour and Matthews, Guyana, 2006",
            "The flower opens white and some ten degrees warmer than the air, shuts its beetles in, and opens pink the next night.",
        ).here()
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC2803590/"),
        Exhibit::place(
            "Museu Paraense Emílio Goeldi, Belém",
            "At sunset, when a flower opens",
            "The giant water lily grows in the lake of the museum's Parque Zoobotânico, among other Amazon water plants.",
        )
        .see("Read about it at the Museu Goeldi", "https://www.gov.br/museugoeldi/pt-br/arquivos/noticias/ha-mais-de-um-seculo-no-goeldi-a-vitoria-regia-e-uma-bela-joia-vegetal"),
    ]
}

#[cfg(test)]
mod restore_tests {
    use super::*;

    /// A saved clock of 1e39 became infinity as an f32, and the day NaN (steam press: regression).
    #[test]
    fn any_saved_clock_is_a_time_of_day() {
        for saved in [
            r#"{"clock": 1e39}"#,
            r#"{"clock": -1e39}"#,
            r#"{"clock": 1.7976931348623157e308}"#,
            r#"{"clock": -0.5}"#,
            r#"{"clock": 12.5}"#,
        ] {
            let c = saved_clock(saved).expect(saved);
            assert!(c.is_finite() && (0.0..=DAY).contains(&c), "{saved}: {c}");
        }
        for saved in [
            "",
            "x",
            r#"{"clock": null}"#,
            r#"{"clock": "noon"}"#,
            "[1e39]",
        ] {
            assert_eq!(saved_clock(saved), None, "{saved}");
        }
    }
}
