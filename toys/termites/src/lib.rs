//! Termites (a working title): a *Macrotermes michaelseni* mound near Otjiwarongo, Namibia, cut away, its
//! fungus garden underground. The mound breathes with the day: its thin skin warms in the sun faster than its
//! thick core, so by day air rises up the outer channels and sinks down the chimney, and at night the loop
//! turns over (`mound.rs`, after King, Ocko and Mahadevan). The game is a day of it in about a minute, from
//! cold dawn through the hot noon and the windy afternoon to the cold night: tap a tunnel and the workers
//! plug it with wet soil or dig it open, to keep the garden warm, fresh and damp until the next dawn.
//!
//! It is shown as a vacuum fluorescent tabletop game was made in Tokyo around 1982 (Bandai's FL series): a
//! panel of fixed phosphor segments, each lit or dark (`panel.rs`, `show.rs`), seen through the tube's
//! grid mesh and filament wires and the printed front glass (`glass.wgsl`), the sound a one-bit speaker pin
//! (`sound.rs`).

pub mod mound;
pub mod panel;
pub mod print;
pub mod show;
pub mod sound;

use mound::{Event, Mound, Phase};
use panel::Panel;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: near Otjiwarongo, Namibia (lon, lat).
pub const PLACE: (f64, f64) = (17.07, -20.42);

const GLASS: &str = include_str!("glass.wgsl");

/// The tunnels' names, for the plans.
pub const NAMES: [&str; mound::DOORS] = [
    "apex",
    "flank-left",
    "flank-right",
    "base-left",
    "foot",
    "base-right",
];

/// A finger down.
struct Down {
    id: u64,
    /// it knocked (away from any tunnel): held, the soldiers keep drumming
    knock: bool,
}

pub struct Termites {
    mound: Mound,
    panel: Panel,
    counters: show::Counters,
    lit: Vec<bool>,
    shown: Vec<bool>,
    painter: Painter,
    sheet: Layer,
    glass: Backdrop,
    dirty: bool,
    sound: sound::Sound,
    down: Option<Down>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the front glass under the finger: where it last touched (px), seconds since, and whether it is down
    glint: [f32; 2],
    glint_t: f64,
    pressed: bool,
}

impl Termites {
    /// The panel on the screen: pixels a panel unit, and where its top left sits.
    fn layout(&self) -> (f32, [f32; 2]) {
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        let s = (w / (panel::W + 6.0)).min(h / (panel::H + 8.0)).max(0.01);
        (s, [(w - panel::W * s) * 0.5, (h - panel::H * s) * 0.5])
    }

    fn to_panel(&self, e: &PointerEvent) -> [f32; 2] {
        let (s, o) = self.layout();
        let px = [(e.x * self.ppp) as f32, (e.y * self.ppp) as f32];
        [(px[0] - o[0]) / s, (px[1] - o[1]) / s]
    }

    /// A panel point on the screen, in points.
    fn to_points(&self, p: [f32; 2]) -> [f64; 2] {
        let (s, o) = self.layout();
        [
            (o[0] + p[0] * s) as f64 / self.ppp,
            (o[1] + p[1] * s) as f64 / self.ppp,
        ]
    }

    /// The tunnel a touch at `p` means: the nearest, if near enough.
    fn door_at(&self, p: [f32; 2]) -> Option<usize> {
        let mut best = (f32::MAX, None);
        for (i, d) in panel::DOOR_AT.iter().enumerate() {
            let dist = ((p[0] - d[0]).powi(2) + (p[1] - d[1]).powi(2)).sqrt();
            if dist < best.0 {
                best = (dist, Some(i));
            }
        }
        best.1.filter(|_| best.0 < 12.0)
    }

    /// Paints the panel into the sheet: the printed glass, every anode's ghost, the lit ones glowing.
    fn paint(&mut self, ctx: &mut Ctx) {
        let (s, o) = self.layout();
        let at = |p: [f32; 2]| [o[0] + p[0] * s, o[1] + p[1] * s];
        print::glass(&mut self.painter, s, o);
        // every anode's ghost first, then the lit ones over them (segments overlap: the air's four chevrons
        // at each step share their place)
        for pass in [false, true] {
            for (k, seg) in self.panel.segs.iter().enumerate() {
                if self.lit[k] != pass {
                    continue;
                }
                let c = seg.ink.rgb();
                let g = seg.gain;
                let ghost = [0.042 * seg.ghost, 0.048 * seg.ghost, 0.046 * seg.ghost, 1.0];
                for cap in &self.panel.caps[seg.from..seg.to] {
                    let (a, b, r) = (at(cap.a), at(cap.b), cap.r * s);
                    if !pass {
                        // an unlit anode: its phosphor a pale grey film, seen faintly through the dark glass
                        if cap.ring > 0.0 {
                            self.painter.ring(a, r, cap.ring * s, 0.8, ghost);
                        } else {
                            self.painter.line(a, b, r, 0.8, ghost);
                        }
                        continue;
                    }
                    let core = [c[0] * g, c[1] * g, c[2] * g, 1.0];
                    let halo = [c[0], c[1], c[2], 0.11 * g];
                    if cap.ring > 0.0 {
                        self.painter.ring(a, r, cap.ring * s, 0.8, core);
                        self.painter
                            .glow_ring(a, r, cap.ring * s * 2.2, 0.9 * s, halo);
                    } else {
                        self.painter.line(a, b, r, 0.8, core);
                        self.painter.glow(a, b, r * 1.6, 0.9 * s, halo);
                    }
                }
            }
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let ears = &self.sound.0;
        for e in self.mound.events.drain(..) {
            match e {
                Event::Won => ears.won.add(1.0),
                Event::Lost(_) => {
                    ears.lost.add(1.0);
                    ctx.feel(toy_kit::chrome::Haptic::Thud);
                }
                Event::Gust(_) => ears.gust.add(1.0),
                Event::Done(..) => ctx.haptic(),
                Event::Work(..) | Event::Alarm | Event::Dawn => {}
            }
        }
        let m = &self.mound;
        // a lost garden's held moment is quiet but for its slide
        let still = show::held(m).is_some();
        ears.flow.set(if still { 0.0 } else { m.q as f32 });
        ears.wind.set(m.wind as f32);
        ears.alarm.set(
            m.alarm()
                .max(if self.counters.knock > 0.0 { 0.6 } else { 0.0 }) as f32,
        );
        ears.hour.set(m.clock() as f32);
        let work = m.doors.iter().filter(|d| d.work > 0.0).count();
        ears.work.set(work as f32);
    }
}

impl Toy for Termites {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let glass = Backdrop::textured(&ctx.gpu, "termites glass", GLASS, &sheet.view);
        let panel = Panel::new();
        let n = panel.segs.len();
        let mut mound = Mound::new(1);
        // it opens a little before dawn, the night's loop still running
        mound.run(0.2);
        mound.events.clear();
        Ok(Termites {
            mound,
            panel,
            counters: show::Counters::default(),
            lit: vec![false; n],
            shown: vec![false; n],
            painter: Painter::new(&ctx.gpu),
            sheet,
            glass,
            dirty: true,
            sound: sound::Sound::default(),
            down: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            glint: [0.0, 0.0],
            glint_t: 99.0,
            pressed: false,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.glass.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.glass = Backdrop::textured(&ctx.gpu, "termites glass", GLASS, &self.sheet.view);
        self.dirty = true;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.to_panel(&e);
        let px = [(e.x * self.ppp) as f32, (e.y * self.ppp) as f32];
        match e.phase {
            Touch::Down => {
                if self.down.is_some() {
                    return;
                }
                // the front glass answers every touch at once, where the finger is
                self.glint = px;
                self.glint_t = 0.0;
                self.pressed = true;
                let knock = match self.door_at(p) {
                    Some(i) if self.mound.phase == Phase::Play => {
                        self.mound.toggle(i);
                        self.sound.0.taps.add(1.0);
                        ctx.haptic();
                        false
                    }
                    // a knock anywhere else is a disturbance: the soldiers drum the alarm a moment
                    _ => {
                        self.counters.knock = 1.2;
                        self.sound.0.knocks.add(1.0);
                        ctx.feel(toy_kit::chrome::Haptic::Soft);
                        true
                    }
                };
                self.down = Some(Down { id: e.id, knock });
            }
            Touch::Move => {
                if self.down.as_ref().is_some_and(|d| d.id == e.id) {
                    self.glint = px;
                }
            }
            Touch::Up | Touch::Cancel => {
                if self.down.as_ref().is_some_and(|d| d.id == e.id) {
                    self.down = None;
                    self.pressed = false;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.mound.run(dt);
        self.counters.run(&self.mound, dt);
        self.glint_t = (self.glint_t + dt).min(99.0);
        if self.down.as_ref().is_some_and(|d| d.knock) {
            // a finger held on the glass away from the tunnels keeps the soldiers drumming
            self.counters.knock = self.counters.knock.max(0.3);
        }
        self.hear(ctx);
        // the program shows a new picture at its own pace (the display is rewritten ~30 times a second)
        show::lit(&self.mound, &self.counters, t, &self.panel, &mut self.lit);
        if self.lit != self.shown {
            self.shown.clone_from(&self.lit);
            self.dirty = true;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.dirty {
            self.paint(ctx);
            self.dirty = false;
        }
        let (s, o) = self.layout();
        let still = if self.still { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: (self.t % 10_000.0) as f32,
            scale: 1.0,
            // (the shader's world point is unused: the centre carries the finger's place on the glass)
            center: self.glint,
            p: [
                o[0],
                o[1],
                s,
                ((self.t * 60.0) % 100_000.0) as f32,
                self.ppp as f32,
                still,
                self.glint_t as f32,
                if self.pressed { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.glass
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.mound.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.mound.restore(saved);
        self.dirty = true;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        NAMES
            .iter()
            .zip(panel::DOOR_AT)
            .map(|(n, p)| (n.to_string(), self.to_points(p)))
            .chain(std::iter::once((
                "nest".to_string(),
                self.to_points(panel::NEST),
            )))
            .collect()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let side = self.to_points(panel::DOOR_AT[mound::BASE_L]);
        let top = self.to_points(panel::DOOR_AT[mound::APEX]);
        Some(info::Demo::new(
            "Tap a hole: the workers plug it or dig it open.",
            vec![info::Stroke::tap(0.6, side), info::Stroke::tap(2.4, top)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Near Otjiwarongo, Namibia, termites farm fungus underground. The sun moves their air.",
            "Tap holes to plug or open them. Till dawn, keep heat, cold, drought and stale air off the combs.",
            "The rules are above: what if one is off?",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "FL Crazy Climbing",
            maker: "Bandai",
            place: "Tokyo",
            year: 1982,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&mound::RULES, &self.mound.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.mound.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The museum card's labels.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "FL Crazy Climbing",
            "Bandai, Tokyo, 1982",
            "A tabletop game on a vacuum fluorescent tube, sold abroad as Crazy Climber: fixed segments of cyan, red and green phosphor, lit by a four-bit chip.",
        ).at(139.69, 35.69)
        .see("Read about Bandai's FL games", "https://handheldmuseum.com/Bandai/index.html"),
        Exhibit::sound(
            "One-bit sound",
            "NEC uCOM-43 microcontrollers, 1979–84",
            "These games had one pin to a small speaker. Every tone, click and hiss here is that pin switched on and off.",
        ).at(139.75, 35.65)
        .see(
            "Read MAME's notes on these games",
            "https://github.com/mamedev/mame/blob/master/src/mame/handheld/hh_ucom4.cpp",
        ),
        Exhibit::real(
            "Solar-powered ventilation",
            "H. King, S. Ocko and L. Mahadevan, Macrotermes mounds, southern Africa",
            "First measured in mounds in India, then in these: the sun warms the outer channels, air rises in them, and at night it runs back.",
        ).at(-71.12, 42.37)
        .see(
            "Read the abstract",
            "https://sicb.org/abstracts/solar-powered-ventilation-in-african-termite-mounds/",
        ),
        Exhibit::place(
            "Otjiwarongo, Namibia",
            "Cheetah View field station, Cheetah Conservation Fund",
            "Scientists studying these mounds worked from here. The tall spires stand in the bush all around the town.",
        )
        .see("Visit the Cheetah Conservation Fund", "https://cheetah.org/"),
    ]
}

toy_kit::ios_shell!(Termites);
