//! Reindeer (a working title): each spring Sámi herders swim their reindeer across
//! Kvalsundet, the sound between Finnmark's mainland and Kvaløya, to calve and summer on the island. One
//! lead animal is roped behind a boat; the rest follow it in, one after another, and the tide carries
//! them. A finger drags the boat: lead the herd in together and across, up into the current, so the last
//! of them still land on the beach and not far down the coast; lead too fast and the herd waits at the
//! edge and turns back. A tap rings the boat's bell. Each go is a new herd, a little harder.
//!
//! It is drawn as Sverre Halvorsen drew what he called Norway's first animated film, *Roald Amundsen på
//! sydpolen* (Fram Film, Kristiania, 1913): a lightning sketch in chalk on a blackboard, the camera
//! cranked as the drawing grew. Each go is chalked in stroke by stroke (`scene.rs`); what moves is wiped
//! with a cloth and drawn again twelve times a second, each wiping leaving its ghost (`chalk.rs`); the
//! camera photographs the board (`camera.wgsl`). The sound is a 1913 field phonograph's (`sound.rs`).

pub mod camera;
pub mod chalk;
pub mod clock;
pub mod draw;
pub mod flourish;
pub mod herd;
pub mod museum;
pub mod scene;
pub mod sim;
pub mod sound;
pub mod view;
pub mod water;

use chalk::Mark;
use herd::At;
use sim::{Phase, Sim};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: Kvalsundet, Hammerfest, Finnmark (lon, lat).
pub const PLACE: (f64, f64) = (23.927, 70.508);

/// Drawings a second, and the camera's frames (a silent camera cranked at about sixteen).
pub const DRAWINGS: f64 = 12.0;
pub const FRAMES: f64 = 16.0;

pub const RULES: [&str; 4] = [
    "Follow the one ahead",
    "Keep together",
    "Wait at the water's edge",
    "The tide carries them",
];

/// A finger down: where and when, and whether it has become a drag of the boat.
struct Finger {
    id: u64,
    at: f64,
    from: [f64; 2],
    /// where it is now (points)
    now: [f64; 2],
    steering: bool,
}

pub struct Reindeer {
    pub sim: Sim,
    view: View,
    painter: Painter,
    board: Layer,
    smear: Layer,
    camera: camera::Camera,
    /// what moves, as drawn now and as drawn last (for the cloth)
    live: Vec<Mark>,
    last: Vec<Mark>,
    /// this go's scenery, and how much of it is chalked
    scenery: Vec<Mark>,
    shown: usize,
    /// the scenery's go; how long the hand has been chalking this go in (s), and that go
    sketched: Option<u32>,
    build: f64,
    build_go: Option<u32>,
    /// each animal's track this go (`draw::TRACK` places), the next place's slot and the go's clock then
    tracks: Vec<[[f64; 2]; draw::TRACK]>,
    track_n: usize,
    track_at: f64,
    track_go: Option<u32>,
    /// the last go's ending already heard
    ended: Option<u32>,
    /// the board must be chalked again whole (new, resized, restored)
    whole: bool,
    /// how far the cloth has gone this wipe (0..1)
    wiped: f64,
    dashes: Vec<[f64; 2]>,
    drawing: i64,
    drawn: Option<i64>,
    finger: Option<Finger>,
    /// the last touch: when (the toy's clock) and where (px), for the chalk's answer
    touch: Option<(f64, [f64; 2])>,
    /// how much of the ending's space the cloth has cleared (0..1)
    cleared: f64,
    sound: sound::Sound,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Reindeer {
    fn chalk_r(&self) -> f32 {
        (1.15 * self.ppp) as f32
    }

    fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let q = self.view.px(w);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.view.world([e.x * self.ppp, e.y * self.ppp])
    }

    /// A point in mid-channel up-current of the landing: where a good lead heads.
    fn up_current(&self) -> [f64; 2] {
        let w = &self.sim.water;
        let up = -w.tide.signum() * (40.0 + 3.0 * w.tide.abs());
        [w.beach + up, water::SOUND * 0.55]
    }

    /// Where the board is centred this go: between the gathering and the landing, and a little down
    /// the tide, so those it carries past the landing are still seen coming ashore on the rocks.
    fn aim(&mut self) {
        let s = &self.sim;
        let w = &s.water;
        let mid =
            0.5 * (s.gate[0] + w.beach) + w.tide.signum() * f64::from(u8::from(w.runs)) * 80.0;
        let mid = mid.clamp(s.gate[0] - 110.0, s.gate[0] + 110.0);
        if (mid - self.view.mid).abs() > 1e-9 {
            self.view.mid = mid;
            draw::seed_dashes(&mut self.dashes, &self.sim, &self.view);
            self.sketched = None;
            self.whole = true;
            self.last.clear();
        }
    }

    fn feed_ears(&self) {
        let e = &self.sound.0;
        let s = &self.sim;
        let moving = s
            .herd
            .iter()
            .filter(|d| d.at != At::Water && d.speed > 1.5)
            .count() as f32;
        let milling = if s.turned {
            s.count(At::Land) as f32
        } else {
            0.0
        };
        e.walking.set(moving - milling.min(moving));
        e.milling.set(milling);
        e.swimming.set(s.count(At::Water) as f32);
        e.tide.set(
            (s.water.tide_now().abs() / water::TIDE_MAX) as f32 * f32::from(u8::from(s.water.runs)),
        );
        let b = &s.boat;
        e.boat
            .set((b.v[0].hypot(b.v[1]) / water::BOAT).min(1.0) as f32);
        e.afloat
            .set(if matches!(s.phase, Phase::Play | Phase::Over(..)) {
                1.0
            } else {
                0.0
            });
        e.chalk
            .set(if self.build < draw::BUILD { 1.0 } else { 0.0 });
        e.cloth.set(match s.phase {
            Phase::Wipe(_) => 1.0,
            _ => 0.0,
        });
        e.splash.add(s.heard.splashes as f32);
        e.landed.add(s.heard.landings as f32);
        e.startled.add(s.heard.startled as f32);
    }

    fn layers(&mut self, ctx: &Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        self.view = View::new([self.size[0] as f64, self.size[1] as f64], self.ppp);
        self.aim();
        self.board = Layer::new(&ctx.gpu, self.size);
        self.smear = Layer::new(&ctx.gpu, self.size);
        self.camera
            .rebind(&ctx.gpu, &self.board.view, &self.smear.view);
        self.whole = true;
        self.sketched = None;
        self.last.clear();
        self.drawn = None;
    }
}

impl Toy for Reindeer {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = if ctx.ppp.is_finite() && ctx.ppp > 0.0 {
            ctx.ppp
        } else {
            1.0
        };
        let board = Layer::new(&ctx.gpu, size);
        let smear = Layer::new(&ctx.gpu, size);
        let camera = camera::Camera::new(&ctx.gpu, &board.view, &smear.view);
        let mut sim = Sim::new(0x5EED_2026);
        // it opens with the go under way: the lead in the water, the first of the herd going in after it
        sim.run(0.5);
        for _ in 0..10 {
            sim.run(0.3);
        }
        let view = View::new([size[0] as f64, size[1] as f64], ppp);
        let mut r = Reindeer {
            sim,
            view,
            painter: Painter::new(&ctx.gpu),
            board,
            smear,
            camera,
            live: Vec::with_capacity(4096),
            last: Vec::with_capacity(4096),
            scenery: Vec::new(),
            shown: 0,
            sketched: None,
            build: 0.0,
            build_go: None,
            tracks: Vec::with_capacity(64),
            track_n: 0,
            track_at: 0.0,
            track_go: None,
            ended: None,
            whole: true,
            wiped: 0.0,
            dashes: Vec::with_capacity(draw::DASHES),
            drawing: 0,
            drawn: None,
            finger: None,
            touch: None,
            cleared: 0.0,
            sound: sound::Sound::default(),
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
        };
        draw::seed_dashes(&mut r.dashes, &r.sim, &r.view);
        r.aim();
        Ok(r)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.layers(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let w = self.world_of(&e);
        match e.phase {
            toy_kit::Phase::Down => {
                // the chalk answers every touch at once, wherever it lands: ripples and a tap
                self.touch = Some((self.t, [e.x * self.ppp, e.y * self.ppp]));
                self.drawn = None;
                self.sound.0.touch.add(1.0);
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        at: e.t,
                        from: [e.x, e.y],
                        now: [e.x, e.y],
                        steering: false,
                    });
                }
            }
            toy_kit::Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.now = [e.x, e.y];
                    let moved = (e.x - f.from[0]).hypot(e.y - f.from[1]);
                    if moved > 8.0 || e.t - f.at > 0.18 {
                        f.steering = true;
                    }
                    if f.steering && self.sim.playing() {
                        self.sim.steer(w, true);
                    }
                }
            }
            toy_kit::Phase::Up | toy_kit::Phase::Cancel => {
                let Some(f) = self.finger.take() else { return };
                if f.id != e.id {
                    self.finger = Some(f);
                    return;
                }
                if f.steering && self.sim.playing() {
                    self.sim.steer(w, false);
                } else if e.phase == toy_kit::Phase::Up && !f.steering {
                    // a tap rings the bell in the boat
                    if self.sim.bell >= 0.8 {
                        self.sim.ring();
                        self.sound.0.bell.add(1.0);
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = if t.is_finite() { t } else { self.t };
        // a finger held still on the water leads the boat there too
        if let Some(f) = self.finger.as_mut() {
            if !f.steering && self.t - f.at > 0.18 {
                f.steering = true;
            }
            if f.steering && self.sim.playing() {
                let w = self.view.world([f.now[0] * self.ppp, f.now[1] * self.ppp]);
                self.sim.steer(w, true);
            }
        }
        let hurry = self.sim.hurry();
        self.sim.run(dt * hurry);
        if self.build_go != Some(self.sim.go) {
            self.build_go = Some(self.sim.go);
            self.build = 0.0;
            self.aim();
        }
        self.build += dt;
        self.keep_tracks();
        if let Phase::Over(end, _) = self.sim.phase {
            if self.ended != Some(self.sim.go) {
                self.ended = Some(self.sim.go);
                let ear = if end == sim::End::Across {
                    &self.sound.0.won
                } else {
                    &self.sound.0.lost
                };
                ear.add(1.0);
            }
        }
        self.feed_ears();
        draw::move_dashes(&mut self.dashes, &self.sim, &self.view, dt);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (self.t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            self.draw_board(ctx);
            self.drawn = Some(self.drawing);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = sim::Rng::new(e as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let p = [
            (r.signed() * 1.1 * self.ppp * k) as f32,
            (r.signed() * 0.9 * self.ppp * k) as f32,
            (e % 100_000.0) as f32,
            (1.0 + 0.04 * r.signed() * k) as f32,
            self.ppp as f32,
            if self.still { 1.0 } else { 0.0 },
            0.0,
            0.0,
        ];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera.render(
            &ctx.gpu,
            &mut enc,
            target,
            [ctx.width.max(1), ctx.height.max(1)],
            p,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.sim.go, self.sim.wins))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [go, wins] = v[..] {
            let (go, wins) = (go.min(100_000), wins.min(go.min(100_000)));
            self.sim.begin(go, wins);
            self.sim.phase = Phase::Play;
            self.whole = true;
            self.sketched = None;
            self.build_go = None;
            self.track_go = None;
            self.ended = None;
            self.last.clear();
            self.drawn = None;
            draw::seed_dashes(&mut self.dashes, &self.sim, &self.view);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = &self.sim;
        let w = &s.water;
        vec![
            ("boat".into(), self.pt(s.boat.p)),
            ("lead".into(), self.pt(s.herd[0].p)),
            ("beach".into(), self.pt([w.beach, w.far(w.beach) - 30.0])),
            ("upcurrent".into(), self.pt(self.up_current())),
            ("shore".into(), self.pt([s.boat.p[0], 30.0])),
            ("land".into(), self.pt([s.boat.p[0], -120.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let from = self.pt(self.sim.boat.p);
        let mid = self.pt(self.up_current());
        let to = self.pt([mid[0], water::SOUND * 0.8]);
        let to = [
            to[0].min(self.view.size[0] / self.ppp - 30.0).max(30.0),
            to[1],
        ];
        Some(info::Demo::new(
            "Reindeer swimming the sound. Drag the boat across.",
            vec![info::Stroke {
                start: 0.5,
                seconds: 3.2,
                path: vec![from, mid, to],
            }],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Each spring Sámi herders swim reindeer to Kvaløya, one doe roped behind a boat.",
            "Drag the boat. Tap to ring its bell.",
            "The rest follow; the tide carries them. The rules are above: what if you switch one off?",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Roald Amundsen på sydpolen",
            maker: "Sverre Halvorsen",
            place: "Kristiania",
            year: 1913,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let r = &self.sim.rules;
        toy_kit::switches::Switch::all(&RULES, &[r.follow, r.together, r.balk, self.sim.tide_on])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let r = &mut self.sim.rules;
        match i {
            0 => r.follow = on,
            1 => r.together = on,
            2 => r.balk = on,
            3 => self.sim.tide_on = on,
            _ => {}
        }
    }
}

toy_kit::ios_shell!(Reindeer);
