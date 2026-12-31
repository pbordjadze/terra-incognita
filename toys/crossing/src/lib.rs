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
pub mod marks;
pub mod scene;
pub mod sound;
pub mod world;

use beasts::Look;
use brush::{Canvas, Stroke};
use herd::{Event, Herd, Rng, State, Who};
use marks::{Mark, MARK_LIFE};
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
    /// the strokes waiting begin a fresh canvas (it is cleared to its ground first)
    fresh: bool,
    /// the frame now on the canvas, and the one due
    painted: Option<i64>,
    frame: i64,
    /// last frame's animals' strokes, to paint them out
    ghosts: Vec<Stroke>,
    marks: Vec<Mark>,
    fingers: Vec<u64>,
    t: f64,
    still: bool,
    /// a row of animals posed close by, to judge their painting (`CROSSING_SITTERS=1`, a check only)
    sitters: bool,
}

impl Crossing {
    /// Lays the frame's strokes, after any not yet laid on the canvas (`draw` lays them all, in order, so the
    /// canvas comes out the same however often it is shown).
    fn paint_frame(&mut self, ctx: &mut Ctx) {
        let ppp = ctx.ppp as f32;
        let v = self.view;
        if self.canvas.strokes.len() > MOST_PENDING {
            // not shown for a while: lay what is waiting now rather than hold it all
            self.lay(ctx);
        }
        let mut strokes = std::mem::take(&mut self.canvas.strokes);
        {
            let mut pen = Pen {
                out: &mut strokes,
                rng: Rng::new(self.frame as u64 ^ 0xC0FFEE),
                ppp,
                dry: 0.25,
            };
            if !self.primed {
                pen.out.clear();
                land::prime(&mut pen, &v);
                self.ghosts.clear();
                self.fresh = true;
                self.primed = true;
            }
            land::refresh(&mut pen, &v, self.t, self.frame);
            // last frame's animals painted out with the ground behind them, not quite: a little of each
            // shows through, and where they stood a while the ground builds up their ghosts
            for g in &self.ghosts {
                let col = land::behind(&v, g.b, pen.r());
                let w = g.w * 1.25 + 0.8 * ppp;
                pen.curve([g.a, g.b, g.c], w, col, GHOST_OUT, 0.35);
            }
            self.ghosts.clear();
            self.paint_herd(&mut pen, &v);
            for m in &self.marks {
                marks::mark(&mut pen, &v, m);
            }
            self.dust(&mut pen, &v);
            land::near_grass(&mut pen, &v, 1.0);
        }
        self.canvas.strokes = strokes;
    }

    /// Lays the strokes waiting on the canvas, in order.
    fn lay(&mut self, ctx: &mut Ctx) {
        if !self.canvas.strokes.is_empty() {
            let ground = self.fresh.then_some(scene::paint::TONED);
            self.canvas.paint(&ctx.gpu, ctx.ppp as f32, ground);
            self.fresh = false;
        }
    }

    /// The herd and the crocodiles, far to near; each animal's strokes kept to paint it out next frame.
    fn paint_herd(&mut self, pen: &mut Pen, v: &View) {
        let mut order: Vec<(f64, usize)> = self
            .herd
            .b
            .iter()
            .enumerate()
            .map(|(i, a)| (a.z, i))
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut by_z: Vec<_> = self.herd.crocs.iter().collect();
        by_z.sort_by(|a, b| b.z.total_cmp(&a.z));
        let mut ci = 0;
        let mut marked = 0;
        let few = self
            .herd
            .b
            .iter()
            .filter(|a| matches!(a.who, Who::Seat(_)))
            .count()
            <= 6;
        for (z, i) in order {
            while ci < by_z.len() && by_z[ci].z > z {
                if self.herd.on[herd::CROCS] {
                    marks::croc(pen, v, by_z[ci]);
                }
                ci += 1;
            }
            let a = &self.herd.b[i];
            marks::trace(pen, v, a);
            let look = match a.who {
                Who::Me => Look::Mine,
                // a crowd is marked only so far, so it never clots into one bright mass
                Who::Seat(_) if marked < MOST_MARKED => {
                    marked += 1;
                    Look::Theirs
                }
                _ => Look::Wild,
            };
            match look {
                Look::Mine => marks::pool(pen, v, a, beasts::MARK, 0.28),
                // a few others' each a faint pool of their own; a crowd's only their light
                Look::Theirs if few => {
                    marks::pool(pen, v, a, beasts::MARK_THEIRS, 0.1 * a.rim as f32)
                }
                _ => {}
            }
            marks::wake(pen, v, a);
            let from = pen.out.len();
            beasts::beast(pen, v, a, look);
            if self.ghosts.len() < MOST_GHOSTS {
                self.ghosts.extend_from_slice(&pen.out[from..]);
            }
            if look == Look::Mine && a.hold && a.state == State::Plain {
                marks::gathering(pen, v, a, a.nerve);
            }
        }
        if self.herd.on[herd::CROCS] {
            for c in &by_z[ci..] {
                marks::croc(pen, v, c);
            }
        }
        if self.sitters {
            for a in beasts::sitters(self.t) {
                beasts::beast(pen, v, &a, Look::Wild);
            }
        }
    }

    fn dust(&self, pen: &mut Pen, v: &View) {
        let amount = (0.25 + 0.75 * self.herd.excite.min(1.0)) as f32;
        let me = self.herd.me().map(|i| self.herd.b[i]);
        let surge = self.herd.surge as f32;
        for a in self
            .herd
            .b
            .iter()
            .filter(|a| a.state == State::Plain && a.z < herd::Z_LIP + 8.0)
        {
            // pushed on, the ones pressing behind the reader's kick up more of it
            let pressed = me.is_some_and(|m| (a.x - m.x).abs() < 5.0 && a.z - m.z < 9.0);
            let some = if pressed && surge > 0.05 { 2 } else { 5 };
            if (a.seed >> 5) % some == 0 && a.speed() > 0.2 {
                let more = if pressed { 0.9 * surge } else { 0.0 };
                marks::dust(pen, v, a.x, a.z, amount + more);
            }
        }
        if let Some(m) = me.filter(|m| m.state == State::Plain && surge > 0.05) {
            marks::plume(pen, v, &m, surge.into());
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

    fn mark(&mut self, x: f64, z: f64, y: f64, kind: marks::Kind) {
        self.marks.push(Mark {
            x,
            z,
            y,
            age: 0.0,
            kind,
        });
    }

    fn take_events(&mut self) {
        let mut events = std::mem::take(&mut self.herd.events);
        for e in events.drain(..) {
            match e {
                Event::Splash { x, z, big, by } => {
                    self.mark(x, z, 0.0, marks::Kind::Splash { big });
                    self.sound.hit(sound::Hit::Splash {
                        big,
                        pan: pan(x, z),
                        by: sound::by(by),
                    });
                }
                Event::Take { x, z } => {
                    self.mark(x, z, 0.0, marks::Kind::Swirl);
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
        self.herd.events = events;
        // a hundred people jumping at once must not be a hundred splashes painted
        if self.marks.len() > 48 {
            let cut = self.marks.len() - 48;
            self.marks.drain(..cut);
        }
    }
}

/// How much of last frame's animal the ground painted over it covers.
const GHOST_OUT: f32 = 0.7;
/// The most strokes kept to paint out, and the most strangers' animals marked at once.
const MOST_GHOSTS: usize = 9_000;
const MOST_MARKED: usize = 20;
/// The most strokes kept waiting for the canvas while it isn't shown.
const MOST_PENDING: usize = 60_000;

/// Where a sound sits left and right, from where it is.
fn pan(x: f64, z: f64) -> f32 {
    (x / (z * 0.32)).clamp(-1.0, 1.0) as f32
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
            fresh: false,
            painted: None,
            frame: 0,
            ghosts: Vec::with_capacity(MOST_GHOSTS),
            marks: Vec::with_capacity(64),
            fingers: Vec::new(),
            t: 0.0,
            still: ctx.reduce_motion,
            sitters: cfg!(not(target_arch = "wasm32"))
                && std::env::var_os("CROSSING_SITTERS").is_some(),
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
        self.ghosts.clear();
        self.canvas.strokes.clear();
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
                // seen at once: a kick of dust or white water where it's pushed, painted now
                if let Some(i) = self.herd.me() {
                    let a = self.herd.b[i];
                    let y = if a.state == State::Swim { 0.0 } else { a.y };
                    self.mark(a.x, a.z, y, marks::Kind::Kick);
                }
                self.painted = None;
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
        // the canvas is painted here, on the sim's clock, not as often as it is shown: what is on it
        // depends only on what happened, however many times the screen asks to see it
        if self.painted != Some(self.frame) || !self.primed {
            self.paint_frame(ctx);
            self.painted = Some(self.frame);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.lay(ctx);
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
            "You are the wildebeest in the light. Hold to push on, and it jumps.",
            vec![info::Stroke::hold(0.4, 3.4, p)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Wildebeest mass on the high bank of the Mara and wait. Who goes first?",
            "Any one. When one jumps, the rest pour in after it, until something scares them.",
            "The rules are above.",
            // (only a build with the world open says others are in the herd too)
            if toy_kit::together::WORLD {
                "You are the one in the light; everyone with this open is one too. Hold to push on and jump."
            } else {
                "You are the one in the light. Hold to push on and jump."
            },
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

/// The museum card (Terra's card reads it before the toy opens).
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Hisab",
            "Ezra Wube, 2011",
            "A dog, a donkey and a goat share a taxi, from an Ethiopian folktale. Stop motion in acrylic, every frame painted over the last on one canvas.",
        )
        .see("See it at Stoptrik", "https://www.stoptrik.com/2021-retrospective/hisab")
        .at(-74.00, 40.71),
        Exhibit::sound(
            "At the same moment",
            "Ezra Wube, 2013",
            "He painted his commute on one canvas, and cut in the sounds he collected in the places he painted.",
        )
        .see("Read about it", "https://www.vdb.org/product/3415")
        .at(-74.00, 40.71),
        Exhibit::real(
            "Annual mass drownings of the Serengeti wildebeest migration",
            "A. Subalusky, C. Dutton, E. Rosi and D. Post, PNAS, 2017",
            "They counted the carcasses: in 13 of 15 years more than a hundred drowned at once, about 6,250 a year.",
        )
        .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC5530641")
        .here(),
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
