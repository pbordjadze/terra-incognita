//! Ice Jam (a working title): the Lena's spring ice drift at Yakutsk, in May. The river flows north, so
//! its ice breaks upstream first and comes down onto a river still colder below; floes lodge at a narrows
//! between the village's bank and an island, the ice behind piles up against them, the push of it all
//! carried floe to floe along a few force chains (`ice.rs`), and the water behind the jam rises up the bank
//! toward the village (`go.rs`). Pans as big lie aground on the shallows above, holding nothing. The sappers
//! have three bundles of dynamite a spring: tap the floe the chains meet in and the jam goes in a rush; tap
//! another and the charge is spent. A touch anywhere else answers with a ring or a puff, and a sound. If the water tops the crest it
//! spreads among the houses and leaves floes in the streets, the jam gives way of itself, and the
//! next spring begins, a little harder (`river.rs`). What stands up off the map is in `town.rs`.
//!
//! Drawn as Mikhail Tsekhanovsky's Pochta (Leningrad, 1929; its sound version, 1930, coloured by hand):
//! flat marionettes, paper cut out and laid on the stand under the camera, moved between exposures
//! (`stand.rs`, `scene.rs`), shot in black and white and the positive coloured with brushed dyes
//! (`camera.rs`, `print.wgsl`).

pub mod camera;
pub mod go;
pub mod ice;
pub mod river;
pub mod scene;
pub mod sound;
pub mod stand;
pub mod town;

use camera::{Camera, Projector};
use go::{Event, Go, Phase, IRIS_S};
use sound::Sound;
use stand::Stand;
use toy_kit::chrome::Haptic;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: the Lena at Yakutsk (lon, lat).
pub const PLACE: (f64, f64) = (129.73, 62.03);

/// Drawings a second (shot on twos at 24 frames), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 4.0;
/// The physics' step and the most steps a frame.
const STEP: f32 = 1.0 / 60.0;
const MOST_STEPS: u32 = 4;

/// The rules the switches turn off.
pub const RULES: [&str; 3] = [
    "Ice grips ice",
    "The current drives the ice",
    "Water backs up behind a jam",
];

pub struct IceJam {
    go: Go,
    stand: Stand,
    camera: Camera,
    scratch: scene::Scratch,
    sound: Sound,
    view: scene::View,
    t: f64,
    run: f32,
    drawn: Option<i64>,
    shot: bool,
    motion: bool,
    size: [u32; 2],
    events: Vec<Event>,
}

/// Pixels a world unit: the screen's width on a phone, held so a wide screen keeps the river's scale.
fn unit(ctx: &Ctx) -> f32 {
    let (w, h) = (ctx.width.max(1) as f32, ctx.height.max(1) as f32);
    w.min(h / 1.9).max(1.0)
}

fn world(ctx: &Ctx) -> [f32; 2] {
    let u = unit(ctx);
    [ctx.width.max(1) as f32 / u, ctx.height.max(1) as f32 / u]
}

impl IceJam {
    fn view_of(ctx: &Ctx) -> scene::View {
        scene::View {
            u: unit(ctx),
            ppp: ctx.ppp as f32,
        }
    }

    fn at(&self, p: [f64; 2], ppp: f64) -> [f32; 2] {
        let u = self.view.u;
        [(p[0] * ppp) as f32 / u, (p[1] * ppp) as f32 / u]
    }

    fn point(&self, w: [f32; 2]) -> [f64; 2] {
        let k = self.view.u / self.view.ppp;
        [(w[0] * k) as f64, (w[1] * k) as f64]
    }

    /// The floe that holds the jam (the one the lines meet in), where it is.
    fn keystone(&self) -> Option<[f32; 2]> {
        self.go.keystone().map(|i| self.go.ice.floes[i].p)
    }

    fn iris(&self) -> f32 {
        match self.go.phase {
            Phase::Iris { t } => {
                let u = if t < IRIS_S {
                    1.0 - t / IRIS_S
                } else {
                    (t - IRIS_S) / IRIS_S
                };
                1.06 * u.clamp(0.0, 1.0)
            }
            _ => 1.06,
        }
    }
}

impl Toy for IceJam {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let go = Go::new(world(ctx), 1);
        Ok(IceJam {
            go,
            stand: Stand::new(ctx.ppp as f32),
            camera: Camera::new(&ctx.gpu, [ctx.width.max(1), ctx.height.max(1)]),
            scratch: scene::Scratch::default(),
            sound: Sound::default(),
            view: IceJam::view_of(ctx),
            t: 0.0,
            run: 0.0,
            drawn: None,
            shot: false,
            motion: !ctx.reduce_motion,
            size: [ctx.width.max(1), ctx.height.max(1)],
            events: Vec::with_capacity(16),
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.view = IceJam::view_of(ctx);
        self.stand.ppp = ctx.ppp as f32;
        self.stand.shadow = [1.3 * self.stand.ppp, 1.8 * self.stand.ppp];
        self.camera.resize(&ctx.gpu, self.size);
        self.go.resize(world(ctx));
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Touch::Down || !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = self.at([e.x, e.y], ctx.ppp);
        if self.go.tap(p) {
            ctx.haptic();
        }
        // the touch's mark laid on the stand now, not at the next drawing
        self.drawn = None;
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.run += (dt as f32).clamp(0.0, 0.25);
        let mut steps = 0;
        while self.run >= STEP && steps < MOST_STEPS {
            self.go.step(STEP);
            self.run -= STEP;
            steps += 1;
        }
        if steps == MOST_STEPS {
            self.run = self.run.min(STEP);
        }
        self.events.clear();
        self.events.append(&mut self.go.events);
        for e in &self.events {
            match e {
                Event::Blast { .. } => ctx.feel(Haptic::Firm),
                Event::Freed { .. } => ctx.feel(Haptic::Thud),
                Event::Topped => ctx.feel(Haptic::Soft),
                _ => {}
            }
        }
        self.sound.tell(
            self.go.level,
            self.held(),
            self.go.ice.grind,
            self.go.ice.groan,
            self.go.surge,
            &self.events,
        );
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (t * hz).floor() as i64;
        if self.drawn != Some(d) {
            scene::lay(
                &mut self.stand,
                &self.go,
                self.view,
                t as f32,
                &mut self.scratch,
            );
            self.drawn = Some(d);
            self.shot = false;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.shot {
            let d = self.drawn.unwrap_or(0);
            self.camera.shoot(&ctx.gpu, &mut enc, &self.stand, d);
            self.shot = true;
        }
        let frame = (self.t * 24.0).floor() as i64;
        let steady = !self.motion;
        let (weave, flicker) = Projector::gate(frame, ctx.ppp as f32, steady);
        let p = Projector {
            time: (self.t % 10_000.0) as f32,
            drawing: self.drawn.unwrap_or(0),
            frame,
            ppp: ctx.ppp as f32,
            iris: self.iris(),
            steady,
            weave,
            flicker,
        };
        self.camera.project(&ctx.gpu, &mut enc, target, p);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let g = &self.go;
        let mut out = format!(
            "{} {} {} {} {:.3} |",
            g.saved, g.flooded, g.seed, g.charges, g.level
        );
        let h = g.river.size[1];
        for f in g
            .ice
            .floes
            .iter()
            .filter(|f| !f.stranded && f.p[1] < h + 0.1 && f.p[1] > -0.5)
        {
            out.push_str(&format!(
                " {:.3},{:.3},{:.4},{:.2},{}",
                f.p[0], f.p[1], f.r, f.thick, f.grounded as u8
            ));
        }
        Some(out)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let (head, ice) = saved.split_once('|').unwrap_or((saved, ""));
        let n: Vec<f64> = head
            .split_whitespace()
            .filter_map(|s| s.parse::<f64>().ok())
            .filter(|x| x.is_finite())
            .collect();
        if n.len() < 5 {
            return;
        }
        let g = &mut self.go;
        g.saved = n[0].clamp(0.0, 1000.0) as u32;
        g.flooded = n[1].clamp(0.0, 1000.0) as u32;
        // the same spring again: its reach cut from the same seed
        let seed = n[2].clamp(0.0, u32::MAX as f64) as u32;
        g.restart(seed);
        g.charges = n[3].clamp(0.0, go::CHARGES as f64) as u32;
        g.level = n[4].clamp(0.0, 0.95) as f32;
        // each floe x,y,radius,thickness and whether it is aground (older saves have no fifth)
        let floes: Vec<[f32; 5]> = ice
            .split_whitespace()
            .filter_map(|f| {
                let v: Vec<f32> = f.split(',').filter_map(|x| x.parse().ok()).collect();
                let ok = (v.len() == 4 || v.len() == 5) && v.iter().all(|x| x.is_finite());
                ok.then(|| [v[0], v[1], v[2], v[3], v.get(4).copied().unwrap_or(0.0)])
            })
            .collect();
        if floes.is_empty() {
            g.grace = 12.0;
        } else {
            g.ice.place(&g.river, &floes);
        }
        self.drawn = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let r = &self.go.river;
        let mut a = vec![
            ("depot".into(), self.point(r.depot)),
            (
                "village".into(),
                self.point(r.houses.first().map_or([0.2, 0.5], |h| h.at)),
            ),
            ("upstream".into(), self.point([r.center(0.4), 0.4])),
        ];
        if let Some(k) = self.keystone() {
            a.push(("key".into(), self.point(k)));
        }
        // a pan aground on the shallows, as big as the one that holds: a charge spent on it frees nothing
        let aground = self.go.ice.floes.iter().find(|f| f.grounded && !f.stranded);
        if let Some(f) = aground {
            a.push(("behind".into(), self.point(f.p)));
        }
        a.push((
            "water".into(),
            self.point([r.center(r.narrows + 0.3), r.narrows + 0.3]),
        ));
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // the floe that holds the jam; with no jam yet, the pan coming down to it (never open water)
        let pan = || {
            self.go
                .ice
                .floes
                .iter()
                .filter(|f| f.pan && !f.grounded && !f.stranded)
                .max_by(|a, b| a.p[1].total_cmp(&b.p[1]))
                .map(|f| f.p)
        };
        let r = &self.go.river;
        let key = self
            .keystone()
            .or_else(pan)
            .map(|k| self.point(k))
            .unwrap_or_else(|| self.point([r.center(r.narrows), r.narrows - 0.05]));
        Some(info::Demo::new(
            "The Lena's ice jams in May. Tap the floe the dark lines meet in.",
            vec![info::Stroke::tap(0.8, key)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Pochta",
            maker: "Mikhail Tsekhanovsky",
            place: "Leningrad",
            year: 1929,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "In May the Lena's ice jams at Yakutsk; the water climbs toward town.",
            "The push runs along the dark lines.",
            "Tap the floe they meet in.",
            "Three bundles of dynamite.",
            "The rules are above: what if you switch one off?",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        let on = [
            self.go.rules.friction,
            self.go.rules.current,
            self.go.backwater,
        ];
        Switch::all(&RULES, &on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.go.rules.friction = on,
            1 => self.go.rules.current = on,
            2 => self.go.backwater = on,
            _ => {}
        }
    }
}

impl IceJam {
    fn held(&self) -> f32 {
        self.go.ice.held(&self.go.river)
    }
}

pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Pochta",
            "Mikhail Tsekhanovsky, Leningrad, 1929",
            "Cut paper, called flat marionettes then, moved under the camera. For the sound version of 1930 the print was coloured by hand.",
        ).at(30.32, 59.94)
        .see(
            "Read about Tsekhanovsky",
            "https://en.wikipedia.org/wiki/Mikhail_Tsekhanovsky",
        ),
        Exhibit::sound(
            "Rails",
            "Vladimir Deshevov, 1926",
            "Industrial music for the stage, by the composer who scored Pochta's sound version in 1930.",
        ).at(30.32, 59.94)
        .see(
            "Read about Deshevov's piano works",
            "https://compozitor.spb.ru/eng/catalog/piano/deshevov-v-sonata-allegro-meditations-etudes/",
        ),
        Exhibit::real(
            "Floods on the Lena River",
            "NASA Earth Observatory, May 2007",
            "North-flowing rivers melt upstream first. Water builds behind the ice still frozen downstream.",
        ).at(-76.85, 38.99)
        .see(
            "Read NASA's page",
            "https://science.nasa.gov/earth/earth-observatory/floods-on-the-lena-river-7736",
        ),
        Exhibit::place(
            "The Lena at Yakutsk",
            "Sakha Republic, in mid-May",
            "The city stands on the western bank. In spring the river runs with ice and floods; the boats wait for it to clear.",
        )
        .see("Read about Yakutsk", "https://en.wikipedia.org/wiki/Yakutsk"),
    ]
}

toy_kit::ios_shell!(IceJam);
