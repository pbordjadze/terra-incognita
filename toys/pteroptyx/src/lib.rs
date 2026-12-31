//! Pteroptyx (a working title): the synchronous fireflies of the Selangor River at Kampung Kuantan,
//! Kuala Selangor, Malaysia, seen at night from a boat. The males perch on the berembang trees along the
//! bank and flash about three times a second; each nudges its own clock toward the flashes it sees, so a
//! tree falls into one rhythm, while trees apart keep their own (`river.rs`). You are a firefly too: a tap
//! flies you there and flashes, and the fireflies that see you are nudged. Tap one tree on another's beat
//! and it comes round; make the whole river one before dawn and the night is won, a star for it. Friends
//! on their own phones are fireflies on the same river (`net.rs`): what you can't cover alone, together.
//!
//! Drawn as Payut Ngaokrachang, the father of Thai animation, drew *Amazing Incidents* (Bangkok, 1955):
//! by hand, every drawing new, 24 a second, on discarded hospital X-ray film for cels, shot on 16 mm
//! (`cel.rs`, `board.wgsl`, `camera.wgsl`); sounded as a piphat ensemble (`sound.rs`).

pub mod bank;
pub mod cel;
pub mod det;
pub mod net;
pub mod players;
pub mod river;
mod scenery;
pub mod sim;
pub mod snap;
pub mod sound;

use bank::PARALLAX;
use cel::{Drawing, Me, View};
use net::Net;
use river::{River, MOST_TREES, PERIOD};
use sim::World;
use sound::{Ears, Sound};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Kampung Kuantan on the Selangor River (lon, lat).
pub const PLACE: (f64, f64) = (101.29, 3.36);
/// Drawings a second, as the film was drawn.
const DRAWINGS_HZ: f64 = 24.0;
/// How many may play at once.
const MOST: u8 = 4;
/// The seconds of night run before the toy opens, so it opens already flashing.
const AHEAD_S: f32 = 8.0;
/// How long a won river's light takes to grow to its whole (s): a dozen beats and more.
const GLORY_S: f32 = 5.0;

pub struct Pteroptyx {
    world: World,
    net: Net,
    me: Me,
    view: View,
    board: Backdrop,
    camera: Backdrop,
    stack: wgpu::TextureView,
    painter: Painter,
    ears: Arc<Ears>,
    sound: Option<Sound>,
    t: f64,
    drawn: Option<i64>,
    motion: bool,
    size: [u32; 2],
    /// Each tree's recent flashes (a soft count), and when its group last sounded; the river's, for the ching.
    burst: [f32; MOST_TREES],
    sounded: [f64; MOST_TREES],
    all: f32,
    beat_at: f64,
    /// The river's mean clock last frame (its beat is where it comes round).
    last_mean: f32,
    /// Your seat in the last room (your firefly's colour: kept when you leave).
    seat: u8,
    /// The night last drawn, and the last night whose winning was heard.
    night_seen: u32,
    won_heard: Option<u32>,
    /// The most stars this phone has seen its sky hold (what it saves).
    best_stars: u32,
}

fn stack_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("pteroptyx-stack"),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn view_of(ctx: &Ctx) -> View {
    View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
}

/// The river the toy opens on: the first night, already flashing (run ahead in `warm`'s slices).
pub fn opening() -> River {
    opening_world().river
}

/// The opening river with its far bank, as the toy opens on it.
pub fn opening_world() -> World {
    let mut world = World::new(River::new(0, 0x5e1a_0001));
    while run_ahead(&mut world) {}
    world
}

/// A slice of the opening's run ahead (a quarter of a second of night): whether there is more to run.
fn run_ahead(world: &mut World) -> bool {
    for _ in 0..30 {
        if world.river.age >= AHEAD_S {
            return false;
        }
        world.run(1);
    }
    world.river.age < AHEAD_S
}

impl Pteroptyx {
    fn tap(&mut self, ctx: &mut Ctx, px: [f32; 2]) {
        let p = self.view.world(px);
        if !p[0].is_finite() || !p[1].is_finite() {
            return;
        }
        let p = [p[0].clamp(-0.05, 1.05), p[1].clamp(0.0, 0.95)];
        self.me.from = if self.me.out {
            self.me.p
        } else {
            self.view.bow()
        };
        self.me.p = p;
        self.me.lit = 0.0;
        self.me.flew = 0.0;
        self.me.out = true;
        self.me.coming = None;
        self.net.tap(&mut ctx.together, &mut self.world, p, self.t);
        let tree = self
            .world
            .river
            .tree_near(p)
            .unwrap_or_else(|| self.nearest_tree(p));
        self.ears.tap[tree.min(MOST_TREES - 1)].add(1.0);
        ctx.haptic();
    }

    fn nearest_tree(&self, p: [f32; 2]) -> usize {
        self.world
            .river
            .trees
            .iter()
            .enumerate()
            .min_by(|a, b| {
                (a.1.crown[0] - p[0])
                    .abs()
                    .total_cmp(&(b.1.crown[0] - p[0]).abs())
            })
            .map_or(0, |(i, _)| i)
    }

    /// The sound's ears: each tree flashing together a note, the river on one beat the ching.
    fn listen(&mut self, dt: f32) {
        let fall = (-dt / 0.05).exp();
        let r = &self.world.river;
        let fresh = self.world.fresh;
        for t in 0..r.trees.len().min(MOST_TREES) {
            self.burst[t] = self.burst[t] * fall + fresh.tree_flashes[t] as f32;
            let count = r.tree_flies[t].max(1) as f32;
            if self.burst[t] > count * 0.3 && self.t - self.sounded[t] > PERIOD as f64 * 0.6 {
                self.sounded[t] = self.t;
                self.ears.group[t].add(1.0);
            }
            let x = (r.trees[t].crown[0] * 2.0 - 1.0) * 0.75;
            self.ears.pans[t].set(x);
        }
        self.all = self.all * fall + fresh.flashes as f32;
        // the ching on the beat itself: the moment the river's mean clock comes round, its fireflies
        // flashing together; louder once the river is one
        let round = self.last_mean > 0.7 && r.mean < 0.3;
        self.last_mean = r.mean;
        if round && r.order > 0.75 && self.t - self.beat_at > PERIOD as f64 * 0.6 && r.light() > 0.3
        {
            self.beat_at = self.t;
            self.ears
                .ching
                .add(if r.won_at.is_some() { 2.0 } else { 1.0 });
        }
        self.ears.light.set(r.light());
    }

    fn compose(&mut self, ctx: &Ctx, enc: &mut wgpu::CommandEncoder, d: i64) {
        let v = self.view;
        let lit = (self.all / self.world.river.flies.len().max(1) as f32).min(1.0)
            * self.world.river.light();
        let sheen = self.sheen();
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (d % 997) as f32,
                self.world.river.dawn(),
                v.ppp,
                v.water(),
                lit,
                self.world.river.travel() * PARALLAX * v.s,
                m,
                sheen,
            ],
        };
        self.board
            .render(&ctx.gpu, enc, &self.stack, self.size, &params);
        Drawing {
            river: &self.world.river,
            bank: &self.world.bank,
            view: v,
            d,
            boil: self.motion,
            me: &self.me,
            my_seat: self.seat,
            friends: &self.net.friends,
            flashing: lit,
            sheen,
        }
        .paint(&mut self.painter);
        self.painter
            .render(&ctx.gpu, enc, &self.stack, self.size, None);
    }
}

impl Pteroptyx {
    /// How much a won river's light the water, the air and the far bank catch: 0 until it is one, then
    /// growing beat by beat over `GLORY_S`, and held until dawn takes the light.
    fn sheen(&self) -> f32 {
        self.world.river.won_for().map_or(0.0, |w| {
            let u = (w / GLORY_S).clamp(0.0, 1.0);
            u * (2.0 - u)
        }) * self.world.river.light()
    }
}

impl Toy for Pteroptyx {
    // (both pipelines made on threads of their own; `&`, not `&&`, so both are polled)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let ahead = self.world.river.age < AHEAD_S && run_ahead(&mut self.world);
        !ahead & self.board.ready() & self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let world = World::new(River::new(0, 0x5e1a_0001));
        let stack = stack_texture(ctx);
        let ears = Arc::new(Ears::default());
        Ok(Pteroptyx {
            world,
            net: Net::default(),
            me: Me::default(),
            view: view_of(ctx),
            board: Backdrop::new(&ctx.gpu, "pteroptyx-board", include_str!("board.wgsl")),
            camera: Backdrop::textured(
                &ctx.gpu,
                "pteroptyx-camera",
                include_str!("camera.wgsl"),
                &stack,
            ),
            stack,
            painter: Painter::new(&ctx.gpu),
            sound: Some(Sound::new(ears.clone())),
            ears,
            t: 0.0,
            drawn: None,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            burst: [0.0; MOST_TREES],
            sounded: [0.0; MOST_TREES],
            all: 0.0,
            beat_at: 0.0,
            last_mean: 0.0,
            seat: 0,
            night_seen: 0,
            won_heard: None,
            best_stars: 0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.view = view_of(ctx);
        self.stack = stack_texture(ctx);
        self.camera = Backdrop::textured(
            &ctx.gpu,
            "pteroptyx-camera",
            include_str!("camera.wgsl"),
            &self.stack,
        );
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase == Phase::Down {
            let k = ctx.ppp as f32;
            self.tap(ctx, [e.x as f32 * k, e.y as f32 * k]);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        let heard = self.net.tick(&mut ctx.together, &mut self.world, t, dt);
        self.world.advance(self.net.target(t));
        self.net.after(&self.world);
        for (p, _) in &heard.taps {
            let tree = self
                .world
                .river
                .tree_near(*p)
                .unwrap_or_else(|| self.nearest_tree(*p));
            self.ears.friend[tree.min(MOST_TREES - 1)].add(1.0);
        }
        if heard.came {
            self.ears.came.add(1.0);
            ctx.haptic();
        }
        if heard.went {
            self.ears.went.add(1.0);
        }
        if let Some(seat) = heard.joined {
            // in a room: your firefly flies in to the middle tree, as your friends see it come
            self.me.from = net::edge(seat);
            self.me.p = net::HOME;
            self.me.out = true;
            self.me.coming = Some((net::edge(seat), 0.0));
        }
        let r = &self.world.river;
        if r.night != self.night_seen {
            // the boat has moved on: your firefly flies from it again
            self.night_seen = r.night;
            self.me.out = false;
        }
        if r.won_at.is_some() && r.on.iter().all(|o| *o) && self.won_heard != Some(r.night) {
            self.won_heard = Some(r.night);
            self.ears.won.add(1.0);
            ctx.haptic();
        }
        self.best_stars = self.best_stars.max(r.stars);
        if !ctx.together.with_friends() && r.stars < self.best_stars {
            // alone again: your own sky's stars, if a friend's held fewer
            self.world.river.stars = self.best_stars;
        }
        if let Some(s) = ctx.together.me() {
            self.seat = s;
        }
        self.view.pan = self.world.river.pan();
        self.me.lit += dt;
        self.me.flew += dt;
        if let Some((_, here)) = self.me.coming.as_mut() {
            *here += dt;
        }
        self.listen(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let d = (self.t * DRAWINGS_HZ).floor() as i64;
        if self.drawn != Some(d) {
            self.compose(ctx, &mut enc, d);
            self.drawn = Some(d);
        }
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (d % 1009) as f32 * m,
                1.0,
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
        self.sound.take().map(|s| Box::new(s) as Box<dyn Synth>)
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {} {}",
            self.world.river.night, self.world.river.seed, self.world.river.stars
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [night, seed, stars] = v[..] {
            if night < 100_000
                && seed <= 0xffff_ffff
                && stars < 100_000
                && night != self.world.river.night as u64
            {
                self.world.river.lay_out(night as u32, seed);
                self.world.river.age = AHEAD_S;
            }
            if stars < 100_000 {
                self.world.river.stars = stars as u32;
                self.best_stars = stars as u32;
            }
        }
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("pteroptyx", MOST))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.view.ppp as f64;
        let pt = |p: [f32; 2]| {
            let q = self.view.px(p);
            [q[0] as f64 / k, q[1] as f64 / k]
        };
        let mut a: Vec<(String, [f64; 2])> = self
            .world
            .river
            .trees
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("tree{i}"), pt(t.crown)))
            .collect();
        let n = self.world.river.trees.len();
        if n > 0 {
            a.push(("left".into(), pt(self.world.river.trees[0].crown)));
            a.push(("middle".into(), pt(self.world.river.trees[n / 2].crown)));
            a.push(("right".into(), pt(self.world.river.trees[n - 1].crown)));
        }
        a.push(("water".into(), pt([0.5, 0.8])));
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let n = self.world.river.trees.len();
        let tree = self.world.river.trees.get(n / 2)?;
        let k = self.view.ppp as f64;
        let q = self.view.px(tree.crown);
        let at = [q[0] as f64 / k, q[1] as f64 / k];
        let beat = PERIOD as f64 * 2.0;
        Some(info::Demo::new(
            "Fireflies keeping time. Tap one tree on another's beat.",
            (0..6)
                .map(|i| {
                    info::Stroke::tap(
                        0.5 + i as f64 * beat,
                        [at[0] + (i % 3) as f64 * 8.0 - 8.0, at[1]],
                    )
                })
                .collect(),
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Amazing Incidents",
            maker: "Payut Ngaokrachang",
            place: "Bangkok",
            year: 1955,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Fireflies on the berembang trees of the Selangor River. How does a whole tree flash at once?",
            "Each firefly nudges its clock toward the flashes it sees. The rules are above.",
            "Tap one tree on another's beat. Make the river one before dawn, alone or together.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&river::RULES, &self.world.river.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        if i < self.world.river.on.len() && self.world.river.on[i] != on {
            self.net
                .switch(&mut ctx.together, &mut self.world, i as u8, on, self.t);
        }
    }
}

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Amazing Incidents",
            "Payut Ngaokrachang, Bangkok, 1955",
            "A silent 16 mm short of a Bangkok street, drawn by hand, 24 cels a second. For cels, Payut tried discarded hospital X-ray film.",
        ).at(100.50, 13.75)
        .see(
            "Read about Payut Ngaokrachang",
            "https://artsandculture.google.com/story/sAXhQtVXnGgZWQ",
        ),
        Exhibit::sound(
            "The piphat ensemble",
            "Thailand",
            "Xylophones and gongs led by the ranat ek, its time kept by the small ching cymbals.",
        ).at(100.50, 13.75)
        .see("Read about the piphat", "https://en.wikipedia.org/wiki/Piphat"),
        Exhibit::real(
            "Fireflies that flash as one",
            "Pteroptyx, the Selangor River",
            "Males gather on the trees and flash up to four times a second. They can fall into step within two or three flashes.",
        ).here()
        .see(
            "Read a firefly cameraman's account",
            "https://www.sma.org.sg/sma_news/3104/news/3104n12.html",
        ),
        Exhibit::place(
            "Kampung Kuantan, Kuala Selangor, Malaysia",
            "The Selangor River, after dark",
            "Boats take people along the berembang trees at night. Over 57,000 came in 2018.",
        )
        .see("Read about Pteroptyx", "https://en.wikipedia.org/wiki/Pteroptyx"),
    ]
}

toy_kit::ios_shell!(Pteroptyx);
