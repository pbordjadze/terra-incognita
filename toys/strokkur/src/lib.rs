//! Strokkur (a working title): the geyser in the Geysir field, Haukadalur, Iceland, at a winter dusk, in Noburō
//! Ōfuji's coloured-cellophane shadow film (Kujira, 1952; Yūreisen, 1956): every shape cut from cellophane,
//! paraffin paper or black card, laid on a glass table lit from below and shot a frame at a time.
//!
//! The pipe's physics are `geyser.rs` (deep water boils hotter; collapsing bubbles heat the pipe until it can
//! hold no more, then the bulge, the burst, the fountain, the refill), the cut pieces `cut.rs`, the table and its
//! camera `table.rs`, what never moves `scene.rs`, the water `water.rs`, the steam `steam.rs`, the people at the
//! rope `people.rs`, and the soundtrack `sound.rs` with its players in `instruments.rs`.
//!
//! A finger throws soap into the pool (people once did, to set geysers off): it lets the water boil a little
//! short of its boiling point, so a pipe near ready goes at once, and one less ready goes sooner. Held, time
//! slows, and the camera takes more frames to each second of it.

pub mod cut;
pub mod geyser;
pub mod instruments;
pub mod people;
pub mod scene;
pub mod sound;
pub mod steam;
pub mod table;
pub mod water;

use cut::{Cuts, Rng};
use geyser::{Event, Geyser, Stage, RULES};
use people::People;
use scene::{backdrop, far_pool, far_springs, Camera};
use sound::{Cue, Sound};
use steam::Steam;
use table::{Shot, Table};
use toy_kit::chrome::Haptic;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use water::Water;

/// Where it is: Strokkur, Haukadalur (lon, lat).
pub const PLACE: (f64, f64) = (-20.3005, 64.3127);

/// Frames a second, as Ōfuji shot (24, each frame its own placing of the pieces).
const FPS: f64 = 24.0;
/// A finger held this long slows time.
const HOLD: f64 = 0.35;

struct Finger {
    id: u64,
    down: f64,
}

pub struct Strokkur {
    geyser: Geyser,
    water: Water,
    steam: Steam,
    people: People,
    table: Table,
    cam: Camera,
    back: Cuts,
    cuts: Cuts,
    size: [u32; 2],
    ppp: f64,
    frame: u32,
    next_frame: f64,
    dirty: bool,
    finger: Option<Finger>,
    slow: f64,
    t: f64,
    sound: Sound,
    rain: f32,
}

impl Strokkur {
    fn lay(&mut self) {
        self.cuts.clear();
        self.cuts.extend(&self.back);
        let f = self.frame;
        let mut r = Rng::new(9);
        for at in far_springs() {
            far_pool(&mut self.cuts, &self.cam, at, &mut r);
        }
        self.water
            .draw_pool(&mut self.cuts, &self.cam, &self.geyser, f);
        self.water.draw_jet(
            &mut self.cuts,
            &self.cam,
            self.steam.wind,
            f,
            self.geyser.rules,
        );
        self.steam
            .draw(&mut self.cuts, &self.cam, self.geyser.rules.condense);
        self.people.draw(&mut self.cuts, &self.cam, f);
    }

    fn events(&mut self, ctx: &mut Ctx) {
        let events: Vec<Event> = std::mem::take(&mut self.geyser.events);
        for e in events {
            self.water.event(e, &mut self.steam);
            match e {
                Event::Collapse { depth, strength } => {
                    self.sound.cue(Cue::Collapse {
                        depth: depth as f32,
                        strength: strength as f32,
                    });
                    if strength > 0.85 {
                        ctx.feel(Haptic::Soft);
                    }
                }
                Event::Knock => self.sound.cue(Cue::Knock),
                Event::Bulge => {
                    let dur = match self.geyser.stage {
                        Stage::Bulge { dur, .. } => dur as f32,
                        _ => 0.7,
                    };
                    // (in the scene's seconds: the sound keeps the scene's pace, held or not)
                    self.sound.cue(Cue::Bulge { dur });
                }
                Event::Burst { height } => {
                    self.sound.cue(Cue::Burst {
                        height: height as f32,
                    });
                    ctx.feel(Haptic::Thud);
                }
                Event::Drain => self.sound.cue(Cue::Drain),
                Event::Boil { strength } => self.sound.cue(Cue::Boil {
                    strength: strength as f32,
                }),
                Event::Soap => {}
            }
        }
    }

    fn rules_changed(&mut self) {
        self.dirty = true;
    }
}

impl Toy for Strokkur {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let cam = Camera::new(ctx.width as f32, ctx.height as f32);
        let back = backdrop(&cam, ctx.ppp as f32);
        let mut toy = Strokkur {
            geyser: Geyser::new(23),
            water: Water::new(),
            steam: Steam::new(),
            people: People::new(),
            table: Table::new(&ctx.gpu),
            cam,
            back,
            cuts: Cuts::default(),
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
            frame: 0,
            next_frame: 0.0,
            dirty: true,
            finger: None,
            slow: 1.0,
            t: 0.0,
            sound: Sound::default(),
            rain: 0.0,
        };
        // the pool has been steaming a while before we come
        for _ in 0..150 {
            toy.steam.update(1.0 / 30.0, 1.6);
        }
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.cam = Camera::new(ctx.width as f32, ctx.height as f32);
        self.back = backdrop(&self.cam, ctx.ppp as f32);
        self.dirty = true;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        down: e.t,
                    });
                }
                // soap, thrown at once from where the finger is
                let px = [(e.x * self.ppp) as f32, (e.y * self.ppp) as f32];
                self.water.throw(px);
                let across = px[0] / self.size[0].max(1) as f32;
                self.sound.cue(Cue::Pluck { across });
                self.dirty = true;
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => {
                if self.finger.as_ref().is_some_and(|f| f.id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.min(0.1);
        // a held finger slows time
        let want = match &self.finger {
            Some(f) if t - f.down > HOLD => 0.2,
            _ => 1.0,
        };
        self.slow += (want - self.slow) * (dt * 6.0).min(1.0);
        let sdt = dt * self.slow;
        let steps = (sdt / (1.0 / 120.0)).ceil().max(1.0) as usize;
        for _ in 0..steps {
            self.geyser.step(sdt / steps as f64);
        }
        for _ in 0..self.water.landed.len() {
            self.geyser.soap();
            self.sound.cue(Cue::Soap);
        }
        self.events(ctx);
        let s = sdt as f32;
        self.water
            .update(&self.geyser, self.steam.wind, s, &mut self.steam);
        if self.water.jet > 0.0 && self.water.top > 3.0 {
            self.steam.plume(self.water.top, s);
        }
        let pool_rate = match self.geyser.stage {
            Stage::Simmer => 10.0,
            Stage::Refill => 4.0,
            _ => 1.6,
        };
        self.steam.update(s, pool_rate);
        self.people.update(self.geyser.stage, s);
        // what's heard: the fountain's roar, the steam's wind, the water falling back
        let falling = self.water.drops.len() as f32 / 300.0;
        self.rain += (falling.min(1.0) - self.rain) * (dt as f32 * 4.0).min(1.0);
        let roar = if self.water.jet > 0.0 {
            (self.water.top / 30.0).min(1.0)
        } else {
            0.0
        };
        let wind = (self.steam.amount() * 0.6).min(1.0)
            * if self.geyser.rules.condense { 1.0 } else { 0.5 };
        self.sound.set(
            roar,
            wind,
            self.rain,
            (0.55 + 0.45 * self.slow) as f32,
            self.slow as f32,
        );
        // a new frame is shot 24 times a second (of the reader's time, so slowed time gets more frames)
        if t >= self.next_frame {
            self.frame = self.frame.wrapping_add(1);
            self.next_frame = if t - self.next_frame > 0.5 {
                t + 1.0 / FPS
            } else {
                self.next_frame + 1.0 / FPS
            };
            self.dirty = true;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let size = [ctx.width, ctx.height];
        if self.dirty || !self.table.ready(size) {
            self.lay();
            let mut r = Rng::new(self.frame.wrapping_mul(2654) + 1);
            let shot = Shot {
                weave: [r.s() * 0.5 * ctx.ppp as f32, r.s() * 0.7 * ctx.ppp as f32],
                flicker: r.s() * 0.025,
                frame: (self.frame % 997) as f32,
            };
            self.table.shoot(&ctx.gpu, size, ctx.ppp, &self.cuts, shot);
            self.dirty = false;
        }
        self.table.show(&ctx.gpu, target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn demo(&self, ctx: &Ctx) -> Option<info::Demo> {
        let p = ctx.points();
        let at = [p[0] * 0.5, p[1] * 0.72];
        Some(info::Demo::new(
            "Strokkur, a geyser. Tap for soap. Hold to slow time.",
            vec![info::Stroke::tap(0.6, at), info::Stroke::hold(1.8, 1.6, at)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Kujira",
            maker: "Noburō Ōfuji",
            place: "Ōfuji Atelier, Tokyo",
            year: 1952,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Strokkur's pipe is 20-odd metres of near-boiling water.",
            "Deep water is pressed harder, so it must be hotter to boil. Bubbles heat the pipe until one won't collapse: it lifts the pool into a dome, and the water above flashes to steam. The rules are above.",
            "Tap to throw in soap, as people once did. Hold to slow time.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let r = self.geyser.rules;
        toy_kit::switches::Switch::all(&RULES, &[r.pressure, r.condense, r.blue])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.geyser.set_pressure(on),
            1 => self.geyser.rules.condense = on,
            2 => self.geyser.rules.blue = on,
            _ => {}
        }
        self.rules_changed();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let p = self.cam.at([0.0, 0.0, 0.0]);
        vec![(
            "pool".into(),
            [p[0] as f64 / self.ppp, p[1] as f64 / self.ppp],
        )]
    }
}

toy_kit::ios_shell!(Strokkur);

/// The CPU's cost of a minute of the toy at 60 Hz, a fountain in it: the simulation's step and the laying
/// of the cuts (the GPU's is the table's: see SOURCES.md). Run with
/// `cargo test --release -p strokkur --lib cost -- --ignored --nocapture`.
/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Kujira and Yūreisen",
            "Noburō Ōfuji, Tokyo, 1952 and 1956",
            "Coloured cellophane, cut and layered on glass lit from below, shot a frame at a time.",
        ).at(139.69, 35.69)
        .see("See his cellophane films at the National Film Archive of Japan", "https://animation.filmarchives.jp/oofuji2_02.html"),
        Exhibit::sound(
            "The optical soundtrack",
            "Japanese films of the early 1950s",
            "Sound printed as a band of light beside the pictures and read through a slit. Narrow, hissing, mono.",
        ).at(139.69, 35.69)
        .see("Read about optical sound", "https://en.wikipedia.org/wiki/Optical_sound"),
        Exhibit::real(
            "A water bulge bursting at Strokkur",
            "Eibl, Karmacharya, Shevchenko, Walter and Hersir, Volcanica, 2024",
            "A bubble reaching the surface whole lifts the pool into a blue dome; the water above flashes to steam.",
        ).at(13.06, 52.38)
        .see("Read the study", "https://www.jvolcanica.org/ojs/index.php/volcanica/article/view/234"),
        Exhibit::place(
            "Strokkur, Haukadalur, Iceland",
            "Any day of the year, beside the road from Reykjavík",
            "It erupts every 6 to 10 minutes, usually 15 to 20 metres high. Stand upwind.",
        )
        .see("Read about Strokkur", "https://en.wikipedia.org/wiki/Strokkur"),
    ]
}

#[cfg(test)]
mod cost {
    use super::*;
    #[test]
    #[ignore]
    fn update_and_lay_cost() {
        let mut g = Geyser::new(23);
        let mut w = Water::new();
        let mut s = Steam::new();
        let mut p = People::new();
        let cam = Camera::new(1179.0, 2556.0);
        let back = backdrop(&cam, 3.0);
        let mut cuts = Cuts::default();
        let (mut worst_u, mut worst_l, mut sum_l, mut most_v) = (0.0f64, 0.0f64, 0.0, 0usize);
        let n = 60 * 60;
        for f in 0..n {
            let t0 = std::time::Instant::now();
            for _ in 0..2 {
                g.step(1.0 / 120.0);
            }
            g.events.clear();
            w.update(&g, s.wind, 1.0 / 60.0, &mut s);
            if w.jet > 0.0 && w.top > 3.0 {
                s.plume(w.top, 1.0 / 60.0);
            }
            s.update(1.0 / 60.0, 1.6);
            p.update(g.stage, 1.0 / 60.0);
            let u = t0.elapsed().as_secs_f64() * 1e3;
            let t1 = std::time::Instant::now();
            cuts.clear();
            cuts.extend(&back);
            w.draw_pool(&mut cuts, &cam, &g, f);
            w.draw_jet(&mut cuts, &cam, s.wind, f, g.rules);
            s.draw(&mut cuts, &cam, true);
            p.draw(&mut cuts, &cam, f);
            let l = t1.elapsed().as_secs_f64() * 1e3;
            worst_u = worst_u.max(u);
            worst_l = worst_l.max(l);
            sum_l += l;
            most_v = most_v.max(cuts.v.len());
        }
        println!(
            "update worst {worst_u:.3} ms; lay worst {worst_l:.3} ms, mean {:.3} ms; most vertices {most_v}",
            sum_l / n as f64
        );
    }
}
