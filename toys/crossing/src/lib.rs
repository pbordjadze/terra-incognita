//! The Crossing (a working title): the Mara River at the Lookout crossings, Maasai Mara, Kenya. Wildebeest
//! and a few zebras mass on the high far bank and hesitate at the edge until one jumps; then the herd pours
//! in after it, swims the brown current to the trampled ramp on the near side and climbs out, until something
//! spooks them and they wait again (`herd.rs`). Crocodiles lie downstream of the lane. The reader is one
//! wildebeest in the front rank, its back catching the light: a held finger pushes it on to the edge, and
//! held there it jumps; in the water it swims hard while held and drifts while not.
//!
//! Everyone who has the toy open is in the same herd (`world.rs`): each person one wildebeest, marked as the
//! reader's is but softer; one brave jumper anywhere starts the crossing for all, and enough of them pushing
//! together start it too. With no one else, it is the herd's own animals, as it always is.
//!
//! It is painted as Ezra Wube paints his stop-action films: acrylic on one canvas, each frame painted over the
//! one before and photographed (`brush.rs`, `land.rs`, `beasts.rs`, `camera.wgsl`), twelve frames a second.
//! What moved is painted out with the ground behind it, so the frames before show through. The sound is the
//! place's, as his films carry the sounds of the places he painted (`sound.rs`).

pub mod beasts;
pub mod brush;
pub mod crowd;
pub mod herd;
pub mod land;
pub mod scene;
pub mod sound;
pub mod world;

use beasts::{Mark, MARK_LIFE};
use brush::Canvas;
use herd::{Event, Herd, Rng, State};
use scene::{Pen, View};
use std::sync::atomic::{AtomicU32, Ordering};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use world::Link;

/// Where it is: the Lookout crossings on the Mara, Maasai Mara (lon, lat; approximate).
pub const PLACE: (f64, f64) = (35.03, -1.42);

/// Frames painted a second.
const FRAMES: f64 = 12.0;

/// How many strangers a crowd harness puts in the world (0 on a phone: `bin/crowd.rs` sets it).
pub static CROWD: AtomicU32 = AtomicU32::new(0);

const CAMERA: &str = include_str!("camera.wgsl");

pub struct Crossing {
    herd: Herd,
    link: Link,
    sound: sound::Sound,
    canvas: Canvas,
    camera: Backdrop,
    view: View,
    primed: bool,
    /// the frame now on the canvas, and the one due
    painted: Option<i64>,
    frame: i64,
    /// where each animal was painted last frame, to paint it out
    last: Vec<[f32; 4]>,
    /// where moved animals are still being painted out, and for how many more frames
    fading: Vec<([f32; 4], u8)>,
    marks: Vec<Mark>,
    fingers: Vec<u64>,
    t: f64,
    still: bool,
}

impl Crossing {
    fn paint_frame(&mut self, ctx: &mut Ctx) {
        let ppp = ctx.ppp as f32;
        let v = self.view;
        let mut strokes = std::mem::take(&mut self.canvas.strokes);
        {
            let mut pen = Pen {
                out: &mut strokes,
                rng: Rng::new(self.frame as u64 ^ 0xC0FFEE),
                ppp,
                dry: 0.25,
            };
            if !self.primed {
                land::prime(&mut pen, &v);
            }
            land::refresh(&mut pen, &v, self.t);
            // what moved off the parts painted again anyway: painted out with the ground behind it
            let edge = scene::rows(&v);
            let back = v.px(0.0, 120.0, herd::H_FAR)[1];
            for r in &self.last {
                let on_plain = r[1] > back && r[3] < edge[0];
                let in_river = r[1] > edge[1] && r[3] < edge[2];
                if r[2] > r[0] && !on_plain && !in_river && self.fading.len() < 600 {
                    self.fading.push((*r, 3));
                }
            }
            // painted out over three frames, so it fades as the paint over it thickens
            for (r, n) in &mut self.fading {
                paint_out(&mut pen, &v, *r);
                *n -= 1;
            }
            self.fading.retain(|(_, n)| *n > 0);
            self.last.clear();
            let mut order: Vec<(f64, usize)> = self
                .herd
                .b
                .iter()
                .enumerate()
                .map(|(i, a)| (a.z, i))
                .collect();
            order.sort_by(|a, b| b.0.total_cmp(&a.0));
            self.last.resize(self.herd.b.len(), [0.0; 4]);
            let crocs = self.herd.crocs;
            let mut ci = 0;
            let mut by_z: Vec<_> = crocs.iter().collect();
            by_z.sort_by(|a, b| b.z.total_cmp(&a.z));
            for (z, i) in order {
                while ci < by_z.len() && by_z[ci].z > z {
                    if self.herd.on[herd::CROCS] {
                        beasts::croc(&mut pen, &v, by_z[ci]);
                    }
                    ci += 1;
                }
                let a = &self.herd.b[i];
                beasts::wake(&mut pen, &v, a);
                if let Some(r) = beasts::beast(&mut pen, &v, a) {
                    self.last[i] = r;
                }
            }
            for m in &self.marks {
                beasts::mark(&mut pen, &v, m);
            }
            self.dust(&mut pen, &v);
            land::near_grass(&mut pen, &v, 1.0);
        }
        self.canvas.strokes = strokes;
        let ground = (!self.primed).then_some(scene::paint::TONED);
        self.canvas.paint(&ctx.gpu, ppp, ground);
        self.primed = true;
    }

    fn dust(&self, pen: &mut Pen, v: &View) {
        let amount = (0.25 + 0.75 * self.herd.excite.min(1.0)) as f32;
        for a in self
            .herd
            .b
            .iter()
            .filter(|a| a.state == State::Plain && a.z < herd::Z_LIP + 8.0)
        {
            if (a.seed >> 5) % 5 == 0 && a.speed() > 0.2 {
                beasts::dust(pen, v, a.x, a.z, amount);
            }
        }
    }

    fn me_pt(&self) -> [f64; 2] {
        let Some(i) = self.herd.me() else {
            return [self.view.w * 0.5, self.view.h * 0.5];
        };
        let a = &self.herd.b[i];
        let p = self.view.px(a.x, a.z, a.y + 1.0);
        [p[0] as f64 / self.view.ppp, p[1] as f64 / self.view.ppp]
    }

    fn take_events(&mut self) {
        for e in self.herd.events.drain(..) {
            match e {
                Event::Splash { x, z, big } => {
                    self.marks.push(Mark {
                        x,
                        z,
                        age: 0.0,
                        big,
                        swirl: false,
                    });
                    self.sound.hit(sound::Hit::Splash {
                        big,
                        pan: pan(x, z),
                    });
                }
                Event::Take { x, z } => {
                    self.marks.push(Mark {
                        x,
                        z,
                        age: 0.0,
                        big: true,
                        swirl: true,
                    });
                    self.sound.hit(sound::Hit::Under { pan: pan(x, z) });
                }
                Event::Grunt { x, z, near } => self.sound.hit(sound::Hit::Grunt {
                    pan: pan(x, z),
                    near,
                }),
                Event::Bark { x, z } => self.sound.hit(sound::Hit::Bark { pan: pan(x, z) }),
                Event::Jump { .. } | Event::Spook => {}
            }
        }
        // a hundred people jumping at once must not be a hundred splashes painted
        if self.marks.len() > 48 {
            let cut = self.marks.len() - 48;
            self.marks.drain(..cut);
        }
    }
}

/// Where a sound sits left and right, from where it is.
fn pan(x: f64, z: f64) -> f32 {
    (x / (z * 0.32)).clamp(-1.0, 1.0) as f32
}

fn paint_out(pen: &mut Pen, v: &View, r: [f32; 4]) {
    let mut y = r[1];
    let step = ((r[3] - r[1]) / 4.0).max(3.0);
    while y < r[3] {
        let mut x = r[0];
        let sx = ((r[2] - r[0]) / 4.0).max(3.0);
        while x < r[2] {
            let p = [x + sx * 0.5, y + step * 0.5];
            let col = land::behind(v, p, pen.r());
            pen.dab(p, 0.0, sx * 1.5, step * 0.6, col, 0.85);
            x += sx;
        }
        y += step;
    }
}

impl Toy for Crossing {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let canvas = Canvas::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "crossing camera", CAMERA, &canvas.layer.view);
        let strangers = CROWD.load(Ordering::Relaxed);
        let net: Box<dyn world::Net> = if strangers > 0 {
            Box::new(crowd::Crowd::new(strangers as usize))
        } else {
            // (the kit's world line: alone, as `world::Alone` is, until the line opens)
            Box::new(toy_kit::together::Mailbox::new())
        };
        Ok(Crossing {
            herd: Herd::new(1),
            link: Link::new(net),
            sound: sound::Sound::default(),
            canvas,
            camera,
            view: View::new(size, ctx.ppp),
            primed: false,
            painted: None,
            frame: 0,
            last: Vec::new(),
            fading: Vec::with_capacity(600),
            marks: Vec::with_capacity(64),
            fingers: Vec::new(),
            t: 0.0,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        self.canvas.resize(&ctx.gpu, size);
        self.camera =
            Backdrop::textured(&ctx.gpu, "crossing camera", CAMERA, &self.canvas.layer.view);
        self.view = View::new(size, ctx.ppp);
        self.primed = false;
        self.painted = None;
        self.last.clear();
        self.fading.clear();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if !self.fingers.contains(&e.id) && self.fingers.len() < 10 {
                    self.fingers.push(e.id);
                }
                self.herd.hold(true);
                ctx.haptic();
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => {
                self.fingers.retain(|&f| f != e.id);
                if self.fingers.is_empty() {
                    self.herd.hold(false);
                }
            }
        }
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::world(
            "crossing",
            world::MOST_PEERS as u8,
        ))
    }

    fn stranger(&self, seat: u8, keeper: bool, roll: u64) -> Option<String> {
        world::stranger(&self.herd, self.t, seat as u32, keeper, roll)
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.link.net.sync(&mut ctx.together);
        self.t = t;
        self.herd.run(dt);
        self.link.step(&mut self.herd, t, dt);
        self.take_events();
        for m in &mut self.marks {
            m.age += dt;
        }
        self.marks.retain(|m| m.age < MARK_LIFE);
        let mine = self.herd.me().map(|i| self.herd.b[i]);
        self.sound.listen(&self.herd, mine.as_ref());
        let rate = if self.still { FRAMES / 3.0 } else { FRAMES };
        self.frame = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.painted != Some(self.frame) || !self.primed {
            self.paint_frame(ctx);
            self.painted = Some(self.frame);
        }
        let expo = (Rng::new(self.frame as u64 ^ 0xE7).s() * 0.018) as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                expo,
                ctx.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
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

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![("me".to_string(), self.me_pt())]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let p = self.me_pt();
        Some(info::Demo::new(
            "One wildebeest at the Mara. Hold to push on and jump.",
            vec![info::Stroke::hold(0.4, 2.6, p)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Wildebeest mass on the high bank of the Mara and wait. Who goes first?",
            "Any one. When one jumps, the rest pour in after it, until something scares them.",
            "The rules are above.",
            "You are one, and so is everyone with this open. Hold to push on and jump.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Hisab",
            maker: "Ezra Wube",
            place: "Addis Ababa and New York",
            year: 2011,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&herd::RULES, &self.herd.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.herd.on.get_mut(i) {
            *o = on;
        }
    }
}

fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Hisab",
            "Ezra Wube, 2011",
            "A dog, a donkey and a goat share a taxi, from an Ethiopian folktale. Stop motion in acrylic, every frame painted over the last on one canvas.",
        )
        .see("See it at Stoptrik", "https://www.stoptrik.com/2021-retrospective/hisab"),
        Exhibit::sound(
            "At the same moment",
            "Ezra Wube, 2013",
            "He painted his commute on one canvas, and cut in the sounds he collected in the places he painted.",
        )
        .see("Read about it", "https://www.vdb.org/product/3415"),
        Exhibit::real(
            "Annual mass drownings of the Serengeti wildebeest migration",
            "A. Subalusky, C. Dutton, E. Rosi and D. Post, PNAS, 2017",
            "They counted the carcasses: in 13 of 15 years more than a hundred drowned at once, about 6,250 a year.",
        )
        .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC5530641"),
        Exhibit::place(
            "The Mara River, Maasai Mara, Kenya",
            "The Mara Triangle, July to October",
            "Crossings are hard to predict. Stay in the vehicle, keep quiet and keep back, so you don't block their way.",
        )
        .see("Visit the Mara Triangle", "https://maratriangle.org/maratriangle/wildebeest-migration"),
    ]
}

toy_kit::ios_shell!(Crossing);

#[cfg(test)]
mod tests {
    #[test]
    fn the_people_are_counted_right() {
        let h = super::Herd::new(1);
        assert_eq!(
            h.b.iter().filter(|a| a.who == super::herd::Who::Me).count(),
            1
        );
    }
}
