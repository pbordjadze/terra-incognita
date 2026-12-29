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
pub mod net;
pub mod players;
pub mod river;
mod scenery;
pub mod sound;

use bank::{Bank, PARALLAX};
use cel::{Drawing, Me, View};
use net::Net;
use river::{River, Rng, MOST_TREES, PERIOD};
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

pub struct Pteroptyx {
    river: River,
    bank: Bank,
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

/// The next night's seed (kept under 2^32: it crosses the line as a JSON number).
/// The river the toy opens on: the first night, already flashing (run ahead in `warm`'s slices).
pub fn opening() -> River {
    let mut river = River::new(0, 0x5e1a_0001);
    while run_ahead(&mut river) {}
    river
}

/// A slice of the opening's run ahead (a quarter of a second of night): whether there is more to run.
fn run_ahead(river: &mut River) -> bool {
    for _ in 0..15 {
        if river.age >= AHEAD_S {
            return false;
        }
        river.step(1.0 / 60.0);
    }
    river.age < AHEAD_S
}

fn next_seed(seed: u64) -> u64 {
    Rng(seed).bits() & 0xffff_ffff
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
        self.river.pulse(p, 0.0);
        let tree = self
            .river
            .tree_near(p)
            .unwrap_or_else(|| self.nearest_tree(p));
        self.ears.tap[tree.min(MOST_TREES - 1)].add(1.0);
        self.net.tap(&mut ctx.together, p, self.t);
        ctx.haptic();
    }

    fn nearest_tree(&self, p: [f32; 2]) -> usize {
        self.river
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
        let r = &self.river;
        for t in 0..r.trees.len().min(MOST_TREES) {
            self.burst[t] = self.burst[t] * fall + r.tree_flashes[t] as f32;
            let count = r.tree_flies[t].max(1) as f32;
            if self.burst[t] > count * 0.3 && self.t - self.sounded[t] > PERIOD as f64 * 0.6 {
                self.sounded[t] = self.t;
                self.ears.group[t].add(1.0);
            }
            let x = (r.trees[t].crown[0] * 2.0 - 1.0) * 0.75;
            self.ears.pans[t].set(x);
        }
        self.all = self.all * fall + r.flashes as f32;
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
        let lit = (self.all / self.river.flies.len().max(1) as f32).min(1.0) * self.river.light();
        let sheen = self.sheen();
        let m = if self.motion { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (d % 997) as f32,
                self.river.dawn(),
                v.ppp,
                v.water(),
                lit,
                self.river.travel() * PARALLAX * v.s,
                m,
                sheen,
            ],
        };
        self.board
            .render(&ctx.gpu, enc, &self.stack, self.size, &params);
        Drawing {
            river: &self.river,
            bank: &self.bank,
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
    /// How much a won river's light the water catches (0 until it is one, up over a second and a half).
    fn sheen(&self) -> f32 {
        self.river
            .won_for()
            .map_or(0.0, |w| (w / 1.5).clamp(0.0, 1.0))
            * self.river.light()
    }
}

impl Toy for Pteroptyx {
    // (both pipelines made on threads of their own; `&`, not `&&`, so both are polled)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let ahead = self.river.age < AHEAD_S && run_ahead(&mut self.river);
        !ahead & self.board.ready() & self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let river = River::new(0, 0x5e1a_0001);
        let stack = stack_texture(ctx);
        let ears = Arc::new(Ears::default());
        Ok(Pteroptyx {
            river,
            bank: Bank::default(),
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
        self.river.step(dt);
        let heard = self.net.tick(&mut ctx.together, &mut self.river, t, dt);
        for (p, _) in &heard.taps {
            let tree = self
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
        if self.river.day_over() {
            let (night, seed) = (self.river.night + 1, next_seed(self.river.seed));
            let stars = self.river.stars;
            let on = self.river.on;
            self.river.lay_out(night, seed);
            self.river.stars = stars;
            self.river.on = on;
            // the boat has moved on: your firefly flies from it again
            self.me.out = false;
        }
        if std::mem::take(&mut self.river.just_won) {
            self.ears.won.add(1.0);
            ctx.haptic();
        }
        if let Some(s) = ctx.together.me() {
            self.seat = s;
        }
        self.bank.step(dt, &self.river);
        self.view.pan = self.river.pan();
        self.me.lit += dt;
        self.me.flew += dt;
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
            self.river.night, self.river.seed, self.river.stars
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
                && night != self.river.night as u64
            {
                self.river.lay_out(night as u32, seed);
                self.river.age = AHEAD_S;
            }
            if stars < 100_000 {
                self.river.stars = stars as u32;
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
            .river
            .trees
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("tree{i}"), pt(t.crown)))
            .collect();
        let n = self.river.trees.len();
        if n > 0 {
            a.push(("left".into(), pt(self.river.trees[0].crown)));
            a.push(("middle".into(), pt(self.river.trees[n / 2].crown)));
            a.push(("right".into(), pt(self.river.trees[n - 1].crown)));
        }
        a.push(("water".into(), pt([0.5, 0.8])));
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let n = self.river.trees.len();
        let tree = self.river.trees.get(n / 2)?;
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
            "Fireflies on the berembang trees of the Selangor River, at Kampung Kuantan. The rules are above.",
            "How does a whole tree flash at once? Each firefly nudges its own clock toward the flashes it sees. Trees too far apart keep rhythms of their own.",
            "Tap a tree to fly there and flash. Tap one tree on another's beat and it comes round. Make the river one before dawn.",
            "Play together, and each of you is a firefly on the same river.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&river::RULES, &self.river.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.river.on.get_mut(i) {
            *r = on;
        }
    }
}

fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Amazing Incidents",
            "Payut Ngaokrachang, Bangkok, 1955",
            "A silent 16 mm short of a Bangkok street, drawn by hand, 24 cels a second. For cels, Payut tried discarded hospital X-ray film.",
        )
        .see(
            "Read about Payut Ngaokrachang",
            "https://artsandculture.google.com/story/sAXhQtVXnGgZWQ",
        ),
        Exhibit::sound(
            "The piphat ensemble",
            "Thailand",
            "Xylophones and gongs led by the ranat ek, its time kept by the small ching cymbals.",
        )
        .see("Read about the piphat", "https://en.wikipedia.org/wiki/Piphat"),
        Exhibit::real(
            "Fireflies that flash as one",
            "Pteroptyx, the Selangor River",
            "Males gather on the trees and flash up to four times a second. They can fall into step within two or three flashes.",
        )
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
