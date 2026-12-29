//! Silbo (a working title): Spanish whistled across a barranco of La Gomera. On the island the whistle
//! keeps the language but not its voice: one pitch, high for i and e and low for a, o and u, the consonants
//! bending it or breaking it between (`words.rs`). Across the ravine a shepherd whistles you a word and you
//! pick it from three cards; then it is your turn, and a held finger whistles the word on your card for him
//! to guess (he listens by lining your whistle up against the three: `words::unlike`). Every message
//! understood brings a goat up onto your ledge, and at dusk they are counted (`game.rs`).
//!
//! Friends play it from their own phones (`toy_kit::together`): each stands on the far side of everyone
//! else's ravine, the turns go round the shepherd and them, and everyone not whistling picks a card
//! (`play.rs`, `net.rs`). A friend who goes leaves the shepherd to carry on.
//!
//! It is painted as Arturo Moreno and José María Blay's studio painted *Garbancito de la Mancha*
//! (Barcelona, 1945), Europe's first cel-animated feature: a background painted once on board
//! (`land.wgsl`), the figures, goats, cards and the whistle's line inked and painted flat on cels over it,
//! twelve drawings a second (`scene.rs`, `view.rs`), and the whole photographed on Dufay's colour film, whose
//! colour is made through a fine mosaic of red, green and blue filters (`camera.wgsl`). The sound is the
//! period's optical track (`sound.rs`).

pub mod cels;
pub mod crowd;
pub mod game;
pub mod ink;
pub mod letters;
pub mod net;
pub mod play;
pub mod scene;
pub mod sound;
pub mod view;
pub mod words;

use crowd::Crowd;
use game::Phase;
use play::Play;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};
use view::{Goat, Lay};

/// Where it is: the barranco of Hermigua, on La Gomera's north side (lon, lat).
pub const PLACE: (f64, f64) = (-17.19, 28.17);

const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
const LAND: &str = include_str!("land.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Vowels as pitch",
    "Consonants bend and break",
    "Whistled, not spoken",
];

pub struct Silbo {
    play: Play,
    crowd: Crowd,
    goats: Vec<Goat>,
    on: [bool; 3],
    /// a finger whistling: its id and whether it's for the turn (else for the fun of it)
    finger: Option<(u64, bool)>,
    /// what the finger came down on: a card
    press: Option<(u64, u8)>,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    board: Layer,
    land: Backdrop,
    camera: Backdrop,
    hour: f32,
    painted: Option<f32>,
    drawn: Option<i64>,
    drawing: i64,
    /// the last turn and phase seen (for what to strike), and how many goats rang at dusk
    seen: Option<(u32, Phase)>,
    rung: usize,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Silbo {
    fn lay(&self) -> Lay {
        Lay {
            w: self.size[0] as f32,
            h: self.size[1] as f32,
            ppp: self.ppp as f32,
        }
    }

    fn px(&self, e: &PointerEvent) -> [f32; 2] {
        [(e.x * self.ppp) as f32, (e.y * self.ppp) as f32]
    }

    fn rules(&self) -> words::Rules {
        words::Rules {
            vowels: self.on[0],
            consonants: self.on[1],
        }
    }

    /// The hour the background is painted at: the day's messages take it from morning to dusk.
    fn hour_now(&self) -> f32 {
        let g = &self.play.game;
        let into = match g.phase {
            Phase::Listen => (g.clock / 16.0).min(0.8),
            Phase::Reveal => 0.8 + 0.2 * (g.clock / game::REVEAL).min(1.0),
            Phase::Dusk => return 0.86 + 0.14 * (g.clock / game::DUSK).min(1.0) as f32,
        } as f32;
        (f32::from(g.of_day) + into) / f32::from(game::TURNS) * 0.86
    }

    /// The goats on the ledge: one up for each message understood, home again at a new day.
    fn keep_goats(&mut self) {
        let want = usize::from(self.play.game.goats);
        let live = self.goats.iter().filter(|g| g.going.is_none()).count();
        if want < live {
            for g in &mut self.goats {
                g.going.get_or_insert(self.t);
            }
        }
        while self.goats.iter().filter(|g| g.going.is_none()).count() < want {
            let slot = (0..6)
                .find(|k| !self.goats.iter().any(|g| g.going.is_none() && g.slot == *k))
                .unwrap_or(0);
            self.goats.push(Goat {
                slot,
                came: self.t,
                going: None,
            });
            let x = self.lay().goat(slot).0[0] / self.lay().w;
            self.sound.hit(sound::Hit::Bell {
                pan: x * 2.0 - 1.0,
                vel: 0.9,
            });
        }
        let t = self.t;
        self.goats.retain(|g| g.going.is_none_or(|s| t - s < 2.2));
    }

    /// What the game's turn brings to the ear: the strum when an answer is told, the goats' bells at dusk.
    fn strike(&mut self) {
        let g = &self.play.game;
        let now = (g.turn, g.phase);
        if self.seen != Some(now) {
            if g.phase == Phase::Reveal {
                self.sound.hit(sound::Hit::Strum {
                    got: g.got == Some(true),
                });
            }
            self.rung = 0;
            self.seen = Some(now);
        }
        if g.phase == Phase::Dusk {
            let goats: Vec<f32> = self
                .goats
                .iter()
                .filter(|g| g.going.is_none())
                .map(|g| self.lay().goat(g.slot).0[0] / self.lay().w)
                .collect();
            while self.rung < goats.len() && g.clock > 1.0 + 0.7 * self.rung as f64 {
                self.sound.hit(sound::Hit::Bell {
                    pan: goats[self.rung] * 2.0 - 1.0,
                    vel: 1.0,
                });
                self.rung += 1;
            }
        }
    }

    /// The two whistles' heights for the sound, and the near figure's pose.
    fn voice(&mut self) {
        let s = &self.sound.0;
        let near = self.finger.and(self.play.finger).unwrap_or(-1.0);
        s.near.pitch.set(near);
        s.near.gain.set(1.0);
        let far = self
            .play
            .hearing()
            .filter(|_| self.play.game.phase == Phase::Listen)
            .and_then(|(tr, i)| tr.get(i).copied())
            .unwrap_or(-1.0);
        s.far.pitch.set(far);
        s.far.gain.set(1.0);
        let x = self
            .crowd
            .whistler(&self.play)
            .map(|f| f.stand(&Lay::unit(), self.t).feet[0])
            .unwrap_or(view::SLOTS[0]);
        s.far.pan.set(x * 1.2 - 0.5);
        s.whistled.set(if self.on[2] { 1.0 } else { 0.0 });
        s.wind.set(if self.on[2] { 0.1 } else { 0.45 });
    }

    fn paint_board(&mut self, ctx: &mut Ctx) {
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [self.hour, self.ppp as f32, 3.7, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.land
            .render(&ctx.gpu, &mut enc, &self.board.view, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
        self.painted = Some(self.hour);
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let lay = self.lay();
        let frame = view::Frame {
            lay,
            play: &self.play,
            crowd: &self.crowd,
            goats: &self.goats,
            t: self.drawing as f64 / DRAWINGS,
            spoken: !self.on[2],
        };
        view::cels(&mut self.painter, &frame);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.sheet.clear(&mut enc);
        self.board.composite(&mut enc, &self.sheet.view);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// Points (for plans and the demo): a card's centre, a place in the sky.
    fn pt(&self, q: [f32; 2]) -> [f64; 2] {
        [f64::from(q[0]) / self.ppp, f64::from(q[1]) / self.ppp]
    }
}

impl Toy for Silbo {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let board = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "silbo camera", CAMERA, &sheet.view);
        let land = Backdrop::new(&ctx.gpu, "silbo land", LAND);
        let mut play = Play::new(play::SEED);
        // it opens with the shepherd already whistling across
        play.game.clock = game::SHEP_AT + 0.35;
        Ok(Silbo {
            play,
            crowd: Crowd::default(),
            goats: Vec::new(),
            on: [true; 3],
            finger: None,
            press: None,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            board,
            land,
            camera,
            hour: 0.0,
            painted: None,
            drawn: None,
            drawing: 0,
            seen: None,
            rung: 0,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready() && self.land.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.board = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "silbo camera", CAMERA, &self.sheet.view);
        self.painted = None;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let q = self.px(&e);
        let lay = self.lay();
        match e.phase {
            Touch::Down => {
                if self.finger.is_some() || self.press.is_some() {
                    return;
                }
                if self.play.picking() {
                    if let Some(c) = lay.card_at(q) {
                        self.press = Some((e.id, c));
                        return;
                    }
                }
                // anywhere else, a finger whistles: the turn's word when it's yours, else just to hear it
                self.finger = Some((e.id, self.play.my_turn()));
                self.play.set_finger(Some(lay.pitch(q[1])));
            }
            Touch::Move => {
                if self.finger.is_some_and(|(id, _)| id == e.id) {
                    self.play.set_finger(Some(lay.pitch(q[1])));
                }
            }
            Touch::Up | Touch::Cancel => {
                if self.finger.is_some_and(|(id, _)| id == e.id) {
                    self.finger = None;
                    self.play.set_finger(None);
                }
                if let Some((id, c)) = self.press {
                    if id == e.id {
                        self.press = None;
                        if e.phase == Touch::Up
                            && lay.card_at(q) == Some(c)
                            && self.play.pick(&mut ctx.together, c)
                        {
                            let x = lay.card(usize::from(c)).0[0] / lay.w;
                            self.sound.hit(sound::Hit::Tap { pan: x * 2.0 - 1.0 });
                            self.crowd.picked(self.t);
                            ctx.haptic();
                        }
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.play.rules = self.rules();
        let ev = self.play.update(&mut ctx.together, t, dt);
        self.crowd.news(&ev, &self.play, t, &self.sound);
        self.crowd.update(&self.play, t, dt as f32, &self.sound);
        self.keep_goats();
        self.strike();
        self.voice();
        let target = self.hour_now();
        let k = if target < self.hour { 0.6 } else { 0.25 } * dt as f32;
        self.hour += (target - self.hour).clamp(-k.max(0.0), k.max(0.0));
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.painted.is_none_or(|h| (h - self.hour).abs() > 0.004) {
            self.paint_board(ctx);
            self.drawn = None;
        }
        if self.drawn != Some(self.drawing) {
            self.draw_sheet(ctx);
            self.drawn = Some(self.drawing);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = words::Rng::new(e as u64 ^ 0xD0FA);
        let k = if self.still { 0.0 } else { 1.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                r.signed() * 0.8 * self.ppp as f32 * k,
                r.signed() * 0.6 * self.ppp as f32 * k,
                (e % 1000.0) as f32,
                1.0 + 0.025 * r.signed() * k,
                self.ppp as f32,
                0.16,
                if self.still { 1.0 } else { 0.0 },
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

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::new("silbo", 4))
    }

    fn save(&self) -> Option<String> {
        let g = &self.play.game;
        Some(format!("{} {} {}", g.day, g.best, g.turn))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [day, best, turn] = v[..] {
            let best = best.min(u32::from(game::TURNS)) as u8;
            self.play
                .game
                .resume(day, best, turn.min(1 << 30), play::SEED);
            self.play.game.clock = game::SHEP_AT + 0.35;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let lay = self.lay();
        let mut out: Vec<(String, [f64; 2])> = (0..3)
            .map(|k| (format!("card{k}"), self.pt(lay.card(k).0)))
            .collect();
        let g = &self.play.game;
        let answer = lay.card(usize::from(g.at)).0;
        out.push(("answer".into(), self.pt(answer)));
        out.push((
            "wrong".into(),
            self.pt(lay.card((usize::from(g.at) + 1) % 3).0),
        ));
        out.push(("high".into(), self.pt([lay.w * 0.5, lay.h * 0.18])));
        out.push(("low".into(), self.pt([lay.w * 0.5, lay.h * 0.7])));
        out.push(("sky".into(), self.pt([lay.w * 0.5, lay.h * 0.235])));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let lay = self.lay();
        let x = f64::from(lay.w * 0.55) / self.ppp;
        let y = |p: f32| f64::from(lay.h * (0.84 - p * 0.74)) / self.ppp;
        // a held finger whistling "cabra": low, a dip, low, a bend up, low
        let path = vec![
            [x, y(0.42)],
            [x, y(0.42)],
            [x, y(0.1)],
            [x, y(0.42)],
            [x, y(0.85)],
            [x, y(0.42)],
            [x, y(0.42)],
        ];
        Some(info::Demo::new(
            "Hold and slide to whistle. Tap what you hear.",
            vec![info::Stroke {
                start: 0.4,
                seconds: 2.2,
                path,
            }],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On La Gomera, Spanish is whistled across the ravines.",
            "High for i and e, low for a, o and u; consonants bend or break the line.",
            "Hold and slide to whistle. Tap the word you hear.",
            "The rules are above: switched off, speech is lost in the wind.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Garbancito de la Mancha",
            maker: "Arturo Moreno and José María Blay",
            place: "Barcelona",
            year: 1945,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use info::Exhibit;
        vec![
            Exhibit::look(
                "Garbancito de la Mancha",
                "Arturo Moreno and José María Blay, Balet y Blay, Barcelona, 1945",
                "Europe's first cel-animated feature, and the first animated film in colour shot outside the United States, on Dufay's colour film.",
            )
            .see("Read about it", "https://es.wikipedia.org/wiki/Garbancito_de_la_Mancha"),
            Exhibit::sound(
                "Jacinto Guerrero",
                "Composer of zarzuelas, Ajofrín 1895 to Madrid 1951",
                "He scored Garbancito. Here a guitar, goats' bells and the whistles come off a 1940s optical sound track instead.",
            )
            .see("Read about him", "https://es.wikipedia.org/wiki/Jacinto_Guerrero"),
            Exhibit::real(
                "Neural processing of a whistled language",
                "M. Carreiras and others, Nature, 2005",
                "Five whistlers lay in a scanner and heard Silbo. Their brains took it in where they take in speech.",
            )
            .see(
                "Read about the study",
                "https://www.washington.edu/news/2005/01/05/shepherds-whistle-while-they-work-and-brains-process-sounds-as-language/",
            ),
            Exhibit::place(
                "Silbo Gomero, La Gomera, Canary Islands",
                "On UNESCO's list since 2009",
                "Taught in the island's schools since 1999. Listen for it at a fiesta.",
            )
            .see(
                "Read UNESCO's page",
                "https://ich.unesco.org/en/RL/whistled-language-of-the-island-of-la-gomera-canary-islands-the-silbo-gomero-00172",
            ),
        ]
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Silbo);
