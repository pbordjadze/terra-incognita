//! The Wrens (a working title): plain-tailed wrens in the Chusquea bamboo at Yanayacu, in the cloud forest
//! of Napo, Ecuador, singing in pairs. She sings two phrases of each cycle and he the two between, each
//! cued by the other, so close together that it sounds like one bird (Fortune et al. 2011; Mann, Dingess
//! and Slater 2005). A tap sings your part; the bird sings the other, or a friend does on their own phone.
//! The song ends when he stops coming in; each whole song, the next is longer and faster.
//!
//! It is drawn as Viking Eggeling and Erna Niemeyer made *Symphonie Diagonale* (Berlin, 1924): black paper
//! with shapes cut out of it and tin-foil cut-outs, photographed a frame at a time, white forms growing
//! along the frame's diagonal. Here the bamboo is the foil, the wrens are cut from the paper (`wren.rs`,
//! `cut.rs`), and the song is cut along the diagonal as it is sung (`sheet.rs`), photographed and
//! projected by `camera.wgsl`. Who sits where, and every coming and going, is `stage.rs`. The sound is two
//! theremins (`sound.rs`).

pub mod cut;
pub mod duet;
pub mod net;
pub mod sheet;
pub mod song;
pub mod sound;
pub mod stage;
pub mod wren;

use cut::{CutPass, Pieces};
use duet::Duet;
use sheet::{Perch, Show, View, Window};
use song::{contour, Part, Who, REST};
use stage::{Occ, Stage};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::together::{News, Together};
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Yanayacu Biological Station, just west of Cosanga (lon, lat).
pub const PLACE: (f64, f64) = (-77.88, -0.6);

/// Frames a second, as the film was shot.
const FRAMES: f64 = 24.0;
/// The most who sing together: two of each sex (groups sing in unison, sex by sex: Mann et al.).
const MOST: u8 = 4;

pub struct Wrens {
    duet: Duet,
    sound: sound::Sound,
    painter: Painter,
    cuts: CutPass,
    pieces: Pieces,
    /// room for one wren's pieces, reused
    work: Vec<Vec<[f64; 2]>>,
    sheet: Layer,
    camera: Backdrop,
    view: View,
    stage: Stage,
    /// the song whose end has sounded, the cycles it sang as one bird, and how many of them are counted out
    closed: u32,
    count: u32,
    ticked: u32,
    t: f64,
    started: bool,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Wrens {
    /// What the diagonal shows now: a few cycles round now, or, after a song, the whole song.
    fn window(&self) -> Window {
        let s = &self.duet.song;
        let now = self.duet.now(self.t);
        let span = 3.2 * s.plan.period();
        let track = Window {
            mid: now + 0.1 * span,
            span,
        };
        let Some(over) = s.over_at() else {
            return track;
        };
        let st = now - s.plan.t0;
        let z = smooth((st - over - 0.25) / 0.9) * (1.0 - smooth((st - over - REST + 1.0) / 0.9));
        let whole = Window {
            mid: s.plan.t0 + over * 0.5,
            span: (over * 1.12).max(span),
        };
        Window {
            mid: track.mid + (whole.mid - track.mid) * z,
            span: track.span + (whole.span - track.span) * z,
        }
    }

    /// The phrases due this frame, sounded, and the wrens that sing them posed.
    fn voice(&mut self) {
        for s in &self.duet.sings {
            let pitch = contour(s.k, s.plan.kind(s.k));
            let (pan, part) = match s.part {
                Part::She => (-0.45, 0u8),
                Part::He => (0.45, 1u8),
            };
            let vel = match s.who {
                Who::Me => 0.95,
                Who::Friend => 0.9,
                Who::Bird => 0.8,
            };
            self.sound.hit(sound::Hit::Phrase {
                part,
                pitch,
                dur: s.dur as f32,
                vel,
                pan,
            });
            self.stage.voiced(s, self.t);
        }
    }

    /// A song's end, felt: a whole song closes on both parts at once, rising; one he stopped on, on his
    /// part falling away. Then its cycles sung as one bird are counted out, a cut and a note each.
    fn ending(&mut self) {
        let s = &self.duet.song;
        let Some(over) = s.over_at() else {
            return;
        };
        let st = self.duet.now(self.t) - s.plan.t0;
        if st < over || st > over + REST {
            return;
        }
        if self.closed != s.plan.id {
            self.closed = s.plan.id;
            self.ticked = 0;
            self.count = s.one_bird();
            let whole = s.whole();
            let calls: &[(u8, [f32; 4], f32, f32)] = if whole {
                &[
                    (0, [1180.0, 1320.0, 1480.0, 1570.0], 0.9, -0.45),
                    (1, [790.0, 880.0, 990.0, 1050.0], 0.9, 0.45),
                ]
            } else {
                &[(1, [820.0, 760.0, 640.0, 520.0], 0.75, 0.45)]
            };
            for (part, pitch, dur, pan) in calls {
                self.sound.hit(sound::Hit::Phrase {
                    part: *part,
                    pitch: *pitch,
                    dur: *dur,
                    vel: 0.8,
                    pan: *pan,
                });
            }
        }
        let due = (((st - over - 0.9) / 0.09).floor() + 1.0).clamp(0.0, self.count as f64) as u32;
        while self.ticked < due {
            let f = 990.0 * 2f32.powf(self.ticked as f32 / 12.0);
            self.sound.hit(sound::Hit::Phrase {
                part: 0,
                pitch: [f, f, f, f],
                dur: 0.035,
                vel: 0.5,
                pan: -0.6 + 0.05 * self.ticked as f32,
            });
            self.ticked += 1;
        }
    }

    fn flare(&self) -> f64 {
        let s = &self.duet.song;
        let now = self.duet.now(self.t);
        match s.over_at() {
            Some(over) => {
                let since = now - s.plan.t0 - over;
                let (k, tau) = if s.whole() { (1.0, 2.2) } else { (0.35, 1.2) };
                if since > 0.0 {
                    k * (-since / tau).exp()
                } else {
                    0.0
                }
            }
            None => 0.0,
        }
    }

    /// The count's brightness: after a song, until the next.
    fn tally_light(&self) -> f64 {
        let s = &self.duet.song;
        let Some(over) = s.over_at() else {
            return 0.0;
        };
        if self.closed != s.plan.id {
            return 0.0;
        }
        let since = self.duet.now(self.t) - s.plan.t0 - over;
        smooth((since - 0.5) / 0.3) * (1.0 - smooth((since - REST + 0.5) / 0.4)) * 0.9
    }

    /// Friends' phrases as they come in: a ring opening on the diagonal where they sang.
    fn marks(&mut self, win: &Window) {
        let songs = [Some(&self.duet.song), self.duet.prev.as_ref()];
        for m in &self.duet.marks {
            let age = self.t - m.t;
            if !(0.0..0.8).contains(&age) {
                continue;
            }
            let Some(s) = songs.iter().flatten().find(|s| s.plan.id == m.n) else {
                continue;
            };
            let u = self.view.u(win, s.plan.t0 + m.a);
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let side = if m.part == Part::She { 1.0 } else { -1.0 };
            let c = self.view.at(u, side * self.view.rise * 0.12);
            let r = self.ppp * (5.0 + 34.0 * age);
            let fade = (1.0 - age / 0.8).powi(2);
            let at = [c[0] as f32, c[1] as f32];
            self.painter.glow_ring(
                at,
                r as f32,
                (1.8 * self.ppp) as f32,
                1.0,
                [1.0, 0.0, 0.0, fade as f32],
            );
            // the moment it came: a spark where they sang
            let spark = (1.0 - age / 0.25).max(0.0);
            if spark > 0.0 {
                self.painter.glow(
                    at,
                    at,
                    (6.0 * self.ppp) as f32,
                    (3.0 * self.ppp) as f32,
                    [1.0, 0.0, 0.0, spark as f32],
                );
            }
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let frame = (self.t * FRAMES).floor() / FRAMES;
        let win = self.window();
        let now = self.duet.now(self.t);
        self.pieces.clear();
        sheet::bamboo(&mut self.painter, &self.view, frame, self.still);
        let pl = &self.stage.places;
        let double = [
            matches!(pl[1].who, Some(Occ::Person(_))),
            matches!(pl[3].who, Some(Occ::Person(_))),
        ];
        let mut show = Show {
            flare: 0.0,
            double,
            mine: self.duet.cast.me.map(Part::i),
            fade: 0.45,
        };
        if let Some(prev) = &self.duet.prev {
            sheet::song(
                &mut self.painter,
                &mut self.pieces,
                &self.view,
                &win,
                prev,
                now,
                &show,
            );
        }
        show.flare = self.flare();
        show.fade = 0.0;
        let s = &self.duet.song;
        sheet::song(
            &mut self.painter,
            &mut self.pieces,
            &self.view,
            &win,
            s,
            now,
            &show,
        );
        sheet::diagonal(&mut self.painter, &self.view, self.view.u(&win, now));
        self.marks(&win);
        let light = self.tally_light();
        sheet::tally(
            &mut self.painter,
            &self.view,
            self.ticked,
            self.duet.best,
            light,
        );
        for i in 0..4 {
            let q: Perch = self.view.perch(i / 2, i % 2);
            let place = self.stage.places[i];
            if let Some(old) = place.old {
                let pose = self
                    .stage
                    .pose(i / 2, old, place.old_mine, place.out, self.t);
                wren::wren(&mut self.pieces, &mut self.work, &q, &pose);
            }
            if let Some(who) = place.who {
                let pose = self.stage.pose(i / 2, who, place.mine, place.here, self.t);
                wren::wren(&mut self.pieces, &mut self.work, &q, &pose);
            }
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        self.cuts.draw(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            &self.pieces,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// Someone came or went: felt, and heard as a call on their part, rising as they come, falling as
    /// they go.
    fn arrivals(&mut self, ctx: &mut Ctx) {
        for n in std::mem::take(&mut self.duet.news) {
            let (seat, rise) = match n {
                News::Came(s) => {
                    ctx.feel(toy_kit::Haptic::Soft);
                    (s, true)
                }
                News::Went(s) => (s, false),
                News::Joined(_) | News::Parted => continue,
            };
            let part = Part::of_seat(seat);
            let (base, pan, p) = match part {
                Part::She => (1180.0f32, -0.45, 0u8),
                Part::He => (820.0, 0.45, 1u8),
            };
            let k: [f32; 4] = if rise {
                [0.84, 0.94, 1.12, 1.26]
            } else {
                [1.12, 1.0, 0.84, 0.7]
            };
            self.sound.hit(sound::Hit::Phrase {
                part: p,
                pitch: k.map(|x| base * x),
                dur: 0.32,
                vel: 0.75,
                pan,
            });
        }
    }
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Toy for Wrens {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "wrens camera", CAMERA, &sheet.view);
        Ok(Wrens {
            duet: Duet::new(0.0),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            cuts: CutPass::new(&ctx.gpu),
            pieces: Pieces::with_capacity(4096),
            work: Vec::with_capacity(16),
            sheet,
            camera,
            view: View::new(size[0] as f64, size[1] as f64, ctx.ppp),
            stage: Stage::default(),
            closed: 0,
            count: 0,
            ticked: 0,
            t: 0.0,
            started: false,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "wrens camera", CAMERA, &self.sheet.view);
        self.view = View::new(self.size[0] as f64, self.size[1] as f64, self.ppp);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase == Phase::Down {
            let t = if e.t.is_finite() {
                e.t.max(self.t)
            } else {
                self.t
            };
            self.duet.tap(t, &mut ctx.together);
            self.voice();
            self.duet.sings.clear();
            ctx.haptic();
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let t = if t.is_finite() { t } else { self.t };
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.5)
        } else {
            0.0
        };
        if !self.started {
            self.started = true;
            let keep = (self.duet.on, self.duet.best, self.duet.song.plan.level);
            self.duet = Duet::new(t);
            (self.duet.on, self.duet.best) = (keep.0, keep.1);
            self.duet.song.plan.level = keep.2;
            // the pair are already on their perches when it opens
            self.stage.settle(&self.duet);
        }
        self.t = t;
        self.duet.run(t, dt, &mut ctx.together);
        self.voice();
        self.ending();
        self.arrivals(ctx);
        self.stage.seat(&self.duet, dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.draw_sheet(ctx);
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let flicker = 1.0 + 0.04 * k * (song::signed(song::mix(e as u32 ^ 0xF11C)));
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (e % 100_000.0) as f32,
                flicker as f32,
                (0.6 + 0.35 * (self.t * 0.21).sin()) as f32,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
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

    fn together(&self) -> Option<Together> {
        Some(Together::new("wrens", MOST))
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.duet.song.plan.level, self.duet.best))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [level, best] = v[..] {
            self.duet.song.plan.level = level.min(12);
            self.duet.best = best.min(song::MOST_CYCLES);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![(
            "sheet".to_string(),
            [
                self.size[0] as f64 * 0.5 / self.ppp,
                self.size[1] as f64 * 0.55 / self.ppp,
            ],
        )]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = [
            self.size[0] as f64 * 0.5 / self.ppp,
            self.size[1] as f64 * 0.55 / self.ppp,
        ];
        let d = &self.duet;
        let plan = d.song.plan;
        let part = d.my_part();
        let st = d.now(self.t) - plan.t0;
        let taps = (0..plan.slots())
            .filter(|&i| song::Plan::part(i) == part && plan.at(i) > st + 0.6)
            .take(4)
            .map(|i| info::Stroke::tap(plan.at(i) - st, at))
            .collect();
        Some(info::Demo::new(
            "Two wrens, one song. Tap in your partner's gaps.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Plain-tailed wrens in the bamboo at Yanayacu, in Ecuador's cloud forest, sing in pairs. Which one is singing?",
            "Both. She sings two phrases of each cycle and he the two between, so close it sounds like one bird. The song ends when he stops.",
            "The rules are above.",
            "Alone you sing hers, the solid shapes above the slanting line: tap as the bright mark sliding along it meets each one. A friend sings his, the striped ones.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Symphonie Diagonale",
            maker: "Viking Eggeling",
            place: "Berlin",
            year: 1924,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Symphonie Diagonale",
                "Viking Eggeling with Erna Niemeyer, Berlin, 1924",
                "Paper cut-outs and tin foil figures, photographed a frame at a time: white shapes on black. Silent.",
            )
            .see(
                "See it at the Museo Reina Sofía",
                "https://www.museoreinasofia.es/en/collection/artwork/symphonie-diagonale-diagonal-symphony",
            ),
            Exhibit::sound(
                "The theremin",
                "Lev Termen, Petrograd, 1920",
                "Played without a touch: one hand near an antenna sets the pitch, the other the loudness. Here two of them sing the wrens.",
            )
            .see("Read about it", "https://en.wikipedia.org/wiki/Theremin"),
            Exhibit::real(
                "Antiphonal four-part synchronized chorusing in a Neotropical wren",
                "Mann, Dingess and Slater, Biology Letters, 2006",
                "He sings A and C, she B and D, with no overlap, again and again for up to two minutes.",
            )
            .see(
                "Read the paper",
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC1617190",
            ),
            Exhibit::place(
                "Yanayacu Biological Station, Napo, Ecuador",
                "Just west of Cosanga, 2,163 m up the Andes' eastern slope",
                "Cloud forest, with bamboo where the wrens live. Listen there for one song from two birds.",
            )
            .see(
                "Read about the station",
                "https://www.uoguelph.ca/nadsfly/Tach/WorldTachs/TachPhylo/PhyloexpeditionEcuador2012.html",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&duet::RULES, &self.duet.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.duet.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Wrens);
