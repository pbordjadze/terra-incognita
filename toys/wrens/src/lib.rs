//! The Wrens (a working title): plain-tailed wrens in the Chusquea bamboo at Yanayacu, in the cloud forest
//! of Napo, Ecuador, singing in pairs. She sings two phrases of each cycle and he the two between, each
//! cued by the other, so close together that it sounds like one bird (Fortune et al. 2011; Mann, Dingess
//! and Slater 2005). A tap sings your part; the bird sings the other, or a friend does on their own phone.
//! The song ends when he stops coming in; each whole song, the next is longer and faster.
//!
//! It is drawn as Viking Eggeling and Erna Niemeyer made *Symphonie Diagonale* (Berlin, 1924): black paper
//! with shapes cut out of it and tin-foil cut-outs, photographed a frame at a time, white forms growing
//! along the frame's diagonal. Here the bamboo and the wrens are the foil, and the song is cut along the
//! diagonal as it is sung (`sheet.rs`), photographed and projected by `camera.wgsl`. The sound is two
//! theremins (`sound.rs`).

pub mod duet;
pub mod net;
pub mod sheet;
pub mod song;
pub mod sound;

use duet::Duet;
use sheet::{Perch, Pose, View, Window};
use song::{contour, Part, Who, REST};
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

/// One of the four places a wren can sit (hers, hers behind, his, his behind): who is on it and how far
/// it has been laid in.
#[derive(Clone, Copy, Debug, Default)]
struct Place {
    /// who sits there: None empty, Some(None) the bird (or the reader alone), Some(Some(seat)) a friend
    who: Option<Option<u8>>,
    here: f64,
    mine: bool,
}

pub struct Wrens {
    duet: Duet,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    view: View,
    places: [Place; 4],
    /// when each part last began a phrase (local s), and how long it was
    voiced: [(f64, f64); 2],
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

    /// Who sits where: the first of each part nearest the middle, the bird where no one sings.
    fn seat_wrens(&mut self, dt: f64) {
        let d = &self.duet;
        let mut want: [(Option<Option<u8>>, bool); 4] = [(None, false); 4];
        for p in 0..2 {
            let part = if p == 0 { Part::She } else { Part::He };
            let mut seats = d.here.iter().copied().filter(|s| Part::of_seat(*s) == part);
            let first = seats.next();
            let second = seats.next();
            let mine_alone = d.here.is_empty() && d.cast.me == Some(part);
            want[p * 2] = (
                Some(first.filter(|_| !d.here.is_empty())),
                mine_alone || (first.is_some() && first == d.me),
            );
            want[p * 2 + 1] = (second.map(Some), second.is_some() && second == d.me);
        }
        for (place, (who, mine)) in self.places.iter_mut().zip(want) {
            if place.who != who {
                place.who = who;
                place.here = 0.0;
            }
            place.mine = mine;
            let goal = if place.who.is_some() { 1.0 } else { 0.0 };
            place.here += (goal - place.here) * (1.0 - (-dt / 0.35).exp());
            if (goal - place.here).abs() < 0.002 {
                place.here = goal;
            }
        }
    }

    /// The phrases due this frame, sounded.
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
            self.voiced[s.part.i()] = (self.t, s.dur);
        }
    }

    fn pose(&self, part: usize, mine: bool, here: f64) -> Pose {
        let (at, dur) = self.voiced[part];
        let since = self.t - at;
        let sing = if since >= 0.0 && since < dur + 0.04 {
            (since / 0.03).min(1.0) * ((dur + 0.04 - since) / 0.04).min(1.0)
        } else {
            0.0
        };
        Pose {
            sing,
            tail: (-since.max(0.0) / 0.12).exp() * (since * 40.0).sin().abs(),
            mine,
            here,
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let frame = (self.t * FRAMES).floor() / FRAMES;
        let win = self.window();
        let now = self.duet.now(self.t);
        let p = &mut self.painter;
        sheet::bamboo(p, &self.view, frame, self.still);
        let double = [
            self.places[1].who.is_some_and(|w| w.is_some()),
            self.places[3].who.is_some_and(|w| w.is_some()),
        ];
        let mine = self.duet.cast.me.map(Part::i);
        if let Some(prev) = &self.duet.prev {
            sheet::song(p, &self.view, &win, prev, now, 0.0, double, mine);
        }
        let s = &self.duet.song;
        let flare = match s.over_at() {
            Some(over) if s.whole() => {
                let since = now - s.plan.t0 - over;
                if since > 0.0 {
                    (-since / 1.6).exp()
                } else {
                    0.0
                }
            }
            _ => 0.0,
        };
        sheet::song(p, &self.view, &win, s, now, flare, double, mine);
        sheet::diagonal(p, &self.view, self.view.u(&win, now));
        for (i, place) in self.places.iter().enumerate() {
            let q: Perch = self.view.perch(i / 2, i % 2);
            let pose = self.pose(i / 2, place.mine, place.here);
            sheet::wren(&mut self.painter, &q, &pose);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn arrivals(&mut self, ctx: &mut Ctx) {
        for n in std::mem::take(&mut self.duet.news) {
            match n {
                News::Came(_) => ctx.feel(toy_kit::Haptic::Soft),
                News::Joined(_) | News::Went(_) | News::Parted => {}
            }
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
            sheet,
            camera,
            view: View::new(size[0] as f64, size[1] as f64, ctx.ppp),
            places: [Place::default(); 4],
            voiced: [(-10.0, 0.0); 2],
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
            self.seat_wrens(0.0);
            for p in &mut self.places {
                p.here = if p.who.is_some() { 1.0 } else { 0.0 };
            }
        }
        self.t = t;
        self.duet.run(t, dt, &mut ctx.together);
        self.voice();
        self.arrivals(ctx);
        self.seat_wrens(dt);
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
            "Alone you sing hers: tap as the light reaches your line. Play together and a friend sings his. Each whole song, the next is longer.",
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
