//! Sheepdogs (a working title): a duel for two on one phone at Garth Coch, a mile from Bala in Gwynedd,
//! where the first recorded sheepdog trial in Britain was run in 1873. One flock in the middle of the field,
//! two pens, one at each end; each player is a handler at their pen and their finger is their collie. The
//! sheep run from a dog and keep together (Strömbom et al. 2014, `flock.rs`): get behind them and they go
//! where you push. First to pen more than half the flock wins the round; first to three rounds the match
//! (`game.rs`, on the kit's seats and rounds).
//!
//! It is drawn as Sid Griffiths and Bert Bilby made *Jerry the Troublesome Tyke* (Cardiff, 1925–27), the
//! first animated series made in Wales: a cartoon dog in pen and ink on paper, every drawing a new sheet
//! (`ink.rs`, `scene.rs`) twelve times a second, each held two frames, shot on 35 mm black-and-white and
//! printed (`print.wgsl`). The sound is the cinema's organ (`sound.rs`): the projectionists worked at the
//! Capitol in Cardiff, whose organ was built by S. Dalladay of Hastings.

pub mod field;
pub mod flock;
pub mod game;
pub mod ink;
pub mod marks;
pub mod scene;
pub mod sound;
pub mod stone;

use flock::{Rng, RULES};
use game::{Cue, Game};
use ink::{Pen, Sheet};
use scene::{DogPose, SheepPose};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::rounds::{Event, Match, Outcome, Stage};
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: Garth Coch, by Bala, Gwynedd (lon, lat).
pub const PLACE: (f64, f64) = (-3.615, 52.905);

/// Drawings a second (on twos: each photographed for two frames of 24).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

const PRINT: &str = include_str!("print.wgsl");

/// What one drawing shows: the field's things as they were when it was drawn.
#[derive(Clone, Default)]
struct Pose {
    sheep: Vec<SheepPose>,
    dogs: [DogPose; 2],
    /// the count-in's rings still to come, round the flock's middle
    beats: u32,
    middle: ([f64; 2], f64),
    /// a pen's gate shut (its round won)
    shut: [bool; 2],
    /// how high each handler has thrown his cap
    cheer: [f64; 2],
    scores: [u32; 2],
    /// seconds since each seat's last point (its newest rosette being pinned)
    pinned: [f64; 2],
    /// the match's winner, standing
    champion: Option<usize>,
    /// before a match or counting in: the drawn hands point each player to their half
    cue: bool,
    /// each pen's sheep, and seconds since its newest came in (its tally's notch being cut)
    penned: [usize; 2],
    fresh: [f64; 2],
    /// each pen's gate held open by its handler
    open: [bool; 2],
    /// where each player's finger holds their dog (m)
    paws: [Option<[f64; 2]>; 2],
    t: f64,
}

pub struct Sheepdogs {
    game: Game,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    /// the still field traced on three sheets, which come round in turn (`stone.rs`)
    ground: [Vec<toy_kit::paint::Shape>; 3],
    /// each seat's score as last seen, and when it last went up
    seen: [u32; 2],
    pinned_at: [f64; 2],
    /// each pen's count as last seen, and when it last went up
    counted: [usize; 2],
    counted_at: [f64; 2],
    pose: Pose,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Sheepdogs {
    /// The field on the sheet (pixels).
    fn sheet_map(&self) -> Sheet {
        let pl = &self.game.place;
        let o = pl.pt([0.0, 0.0]);
        let x = pl.pt([1.0, 0.0]);
        let y = pl.pt([0.0, 1.0]);
        let k = self.ppp;
        Sheet {
            origin: [o[0] * k, o[1] * k],
            ax: [(x[0] - o[0]) * k, (x[1] - o[1]) * k],
            ay: [(y[0] - o[0]) * k, (y[1] - o[1]) * k],
            ppp: k,
            s: pl.s * k,
        }
    }

    fn pose_now(&self) -> Pose {
        let g = &self.game;
        let f = &g.flock;
        let sheep = f
            .sheep
            .iter()
            .map(|s| SheepPose {
                p: s.p,
                dir: s.dir,
                speed: s.speed,
                stride: s.stride,
                black: s.black,
            })
            .collect();
        let winner = g.winner();
        let lost = matches!(g.m.stage(), Stage::Won { .. });
        let dogs = [0, 1].map(|k| {
            let d = &f.dogs[k];
            let joy = match winner {
                Some(w) if w == k => (self.t * 6.0).sin().abs(),
                Some(_) if lost => -1.0,
                _ => 0.0,
            };
            DogPose {
                p: d.p,
                face: d.face,
                speed: flock::len_of(d.v),
                stride: d.stride,
                down: d.down,
                joy,
            }
        });
        let beats = match g.m.stage() {
            Stage::Countdown { left } => left.max(0.0).ceil() as u32,
            // level past the whistle: one ring round the flock, the judge watching for the next sheep
            _ if g.sudden() => 1,
            _ => 0,
        };
        let sc = g.m.scores();
        Pose {
            sheep,
            dogs,
            beats,
            middle: f.middle().unwrap_or(([0.0, 0.0], 3.0)),
            shut: [0, 1].map(|k| winner == Some(k)),
            cheer: [0, 1].map(|k| match winner {
                Some(w) if w == k && lost => 1.6 * (self.t * 3.0).sin().abs(),
                Some(w) if w == k => 0.9 * (self.t * 4.0).sin().abs(),
                _ => 0.0,
            }),
            scores: [
                sc.first().copied().unwrap_or(0),
                sc.get(1).copied().unwrap_or(0),
            ],
            pinned: [0, 1].map(|k| self.t - self.pinned_at[k]),
            champion: if lost { winner } else { None },
            cue: matches!(g.m.stage(), Stage::Ready | Stage::Countdown { .. }),
            penned: [f.penned(0), f.penned(1)],
            fresh: [0, 1].map(|k| self.t - self.counted_at[k]),
            open: [g.open(0), g.open(1)],
            paws: [0, 1].map(|k| g.finger[k].filter(|_| g.m.playing()).map(|(_, p)| p)),
            t: self.t,
        }
    }

    /// Traces the still field on its three sheets (on a new screen).
    fn trace_ground(&mut self) {
        let map = self.sheet_map();
        let field = self.game.place.field();
        for (v, g) in self.ground.iter_mut().enumerate() {
            let mut pen = Pen::new(&mut self.painter, map, 31 + v as u64);
            stone::ground(&mut pen, field);
            *g = std::mem::take(&mut self.painter.shapes_over);
        }
    }

    /// Draws drawing number `d` on the sheet: the field's tracing for this sheet, then every figure drawn
    /// anew in pen and ink.
    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let map = self.sheet_map();
        let seed = if self.still { 7 } else { d as u64 };
        let traced = if self.still {
            0
        } else {
            d.rem_euclid(3) as usize
        };
        self.painter
            .shapes_over
            .extend_from_slice(&self.ground[traced]);
        let field = self.game.place.field();
        let pose = &self.pose;
        let first = self.game.m.rules().first_to;
        let pl = self.game.place;
        let mut pen = Pen::new(&mut self.painter, map, seed);
        for k in 0..2 {
            stone::pen_gate(&mut pen, field, k, pose.shut[k] || !pose.open[k]);
            marks::handler(&mut pen, field, k, pose.cheer[k]);
            marks::tally(
                &mut pen,
                field,
                k,
                pose.penned[k],
                flock::MAJORITY,
                pose.fresh[k],
            );
        }
        if pose.cue {
            // a drawn hand in each half, pointing up the field from the player's own gate
            for k in 0..2 {
                let (front, face) = field.front(k);
                let bob = 0.35 * (pose.t * 4.0).sin();
                let c = [0.0, front + face * (4.6 + bob)];
                marks::hand(&mut pen, c, marks::up(k));
            }
        }
        if pose.beats > 0 {
            scene::rings(&mut pen, pose.middle.0, pose.middle.1, pose.beats);
        }
        for s in &pose.sheep {
            scene::sheep(&mut pen, s);
        }
        for k in 0..2 {
            if let Some(p) = pose.paws[k] {
                let (hw, hl) = (field.hw - 0.6, field.hl - 0.6);
                marks::paw(
                    &mut pen,
                    k,
                    [p[0].clamp(-hw, hw), p[1].clamp(-hl, hl)],
                    marks::up(k),
                );
            }
        }
        for k in 0..2 {
            scene::dog(&mut pen, k, &pose.dogs[k]);
        }
        if let Some(k) = pose.champion {
            // the match: strokes bursting out of the winner's shut gate, two rings of them
            let c = field.front(k);
            let c = [0.0, c.0];
            marks::burst(&mut pen, c, 2.4, 5.2, 22, pose.t);
            marks::burst(&mut pen, c, 6.0, 8.4, 15, pose.t + 0.5);
        }
        // the score: a rosette for each round to win, pinned up beyond each player's right-hand wing
        for k in 0..2 {
            let seat = self.game.seats.seat(k);
            let o = seat.to_screen([0.0, 0.0]);
            let i = seat.to_screen([0.0, 1.0]);
            let l = (o[0] - i[0]).hypot(o[1] - i[1]).max(1e-6);
            let down = [(o[0] - i[0]) / l, (o[1] - i[1]) / l];
            for i in 0..first {
                let at = pen.sheet.px(marks::rosette_at(field, k, i));
                let won = i < pose.scores[k];
                let age = if i + 1 == pose.scores[k] {
                    pose.pinned[k]
                } else {
                    9.0
                };
                marks::rosette(&mut pen, k, at, 0.55 * pl.s * self.ppp, down, won, age);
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
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        // (the list handed back emptied, so its room is kept)
        let mut cues = std::mem::take(&mut self.game.cues);
        for c in &cues {
            match c {
                Cue::Match(Event::Point(Outcome::Seat(_))) | Cue::Match(Event::Won(_)) => {
                    ctx.feel(Haptic::Thud)
                }
                Cue::Match(Event::Go) => ctx.feel(Haptic::Firm),
                Cue::Match(Event::Beat(_)) => ctx.feel(Haptic::Tick),
                Cue::Flock(flock::Event::Penned { .. }) => ctx.feel(Haptic::Soft),
                _ => {}
            }
            self.sound.hear(c);
        }
        cues.clear();
        self.game.cues = cues;
        let f = &self.game.flock;
        let run = [0, 1].map(|k| flock::len_of(f.dogs[k].v) as f32);
        let flank = [0, 1].map(|k| f.dogs[k].flank as f32);
        let fright = f.sheep.iter().map(|s| s.fright).fold(0.0, f64::max) as f32;
        let mine = [self.game.mine(0), self.game.mine(1)];
        self.sound
            .set(run, flank, fright, mine, self.game.m.playing());
    }

    /// A dog's place on the screen (points), for the plans.
    fn dog_pt(&self, k: usize) -> [f64; 2] {
        self.game.place.pt(self.game.flock.dogs[k].p)
    }
}

impl Toy for Sheepdogs {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "sheepdogs print", PRINT, &sheet.view);
        let mut game = Game::new(ctx.points());
        // it opens a few seconds into the dogs' own work: already running out round the flock
        for _ in 0..150 {
            game.update(game.t + 1.0 / 60.0, 1.0 / 60.0);
        }
        game.cues.clear();
        game.t = 0.0;
        game.m = Match::new(game::rules());
        let mut toy = Sheepdogs {
            game,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            drawn: None,
            drawing: 0,
            ground: Default::default(),
            seen: [0, 0],
            pinned_at: [f64::NEG_INFINITY; 2],
            counted: [0, 0],
            counted_at: [f64::NEG_INFINITY; 2],
            pose: Pose::default(),
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        };
        toy.trace_ground();
        Ok(toy)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.game.resize(ctx.points());
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "sheepdogs print", PRINT, &self.sheet.view);
        self.drawn = None;
        self.trace_ground();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn paused(&mut self) {
        self.game.lift_all();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.game.pointer(&e);
        self.hear(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.game.update(t, dt);
        self.hear(ctx);
        let sc = self.game.m.scores();
        for k in 0..2 {
            let now = sc.get(k).copied().unwrap_or(0);
            if now > self.seen[k] {
                self.pinned_at[k] = t;
            }
            self.seen[k] = now;
            let n = self.game.flock.penned(k);
            if n > self.counted[k] {
                self.counted_at[k] = t;
            }
            self.counted[k] = n;
        }
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.pose = self.pose_now();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = Rng::new(self.drawing as u64 ^ 0xA11CE);
        let k = if self.still { 0.0 } else { 1.0 };
        let reg = [
            r.signed() * 0.8 * self.ppp * k,
            r.signed() * 0.6 * self.ppp * k,
        ];
        let turn = r.signed() * 0.0007 * k;
        let mut f = Rng::new(e as u64 ^ 0xF11C);
        let flicker = 1.0 + 0.025 * f.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                reg[0] as f32,
                reg[1] as f32,
                turn as f32,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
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

    fn save(&self) -> Option<String> {
        Some(self.game.m.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(m) = Match::restored(saved) {
            if m.players() == 2 {
                self.game.m = m;
                self.game.flock.gather();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = &self.game;
        let mut out = vec![
            ("dog0".to_string(), self.dog_pt(0)),
            ("dog1".to_string(), self.dog_pt(1)),
            ("pen0".to_string(), g.place.pt(g.flock.field.gate(0))),
            ("pen1".to_string(), g.place.pt(g.flock.field.gate(1))),
        ];
        if let Some((m, r)) = g.flock.middle() {
            out.push(("flock".to_string(), g.place.pt(m)));
            // behind the flock as each pen sees it: where a dog fetches from
            let behind = |k: usize| {
                let gate = g.flock.field.gate(k);
                let d = [m[0] - gate[0], m[1] - gate[1]];
                let l = d[0].hypot(d[1]).max(1e-6);
                g.place
                    .pt([m[0] + d[0] / l * (r + 3.5), m[1] + d[1] / l * (r + 3.5)])
            };
            out.push(("behind0".to_string(), behind(0)));
            out.push(("behind1".to_string(), behind(1)));
        }
        // where a trial dog would go now, for each seat (the plans' fingers follow it)
        let (hw, hl) = (g.flock.field.hw - 0.8, g.flock.field.hl - 0.8);
        for k in 0..2 {
            let a = g.flock.plan(k);
            out.push((
                format!("aim{k}"),
                g.place.pt([a[0].clamp(-hw, hw), a[1].clamp(-hl, hl)]),
            ));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // two ghost fingers at once, one in each half: each runs its dog out round the flock and fetches
        let g = &self.game;
        let path = |k: usize| -> Vec<[f64; 2]> {
            let s = if k == 0 { -1.0 } else { 1.0 };
            let side = if k == 0 { 1.0 } else { -1.0 };
            [
                [5.0 * side, s * 14.0],
                [9.0 * side, s * 4.0],
                [7.0 * side, -s * 6.0],
                [1.0 * side, -s * 8.5],
                [0.5 * side, -s * 6.0],
                [0.0, -s * 2.0],
                [0.0, s * 4.0],
            ]
            .iter()
            .map(|&p| g.place.pt(p))
            .collect()
        };
        let strokes = (0..2)
            .map(|k| info::Stroke {
                start: 0.3,
                seconds: 8.5,
                path: path(k),
            })
            .collect();
        Some(info::Demo::new(
            "Two of you. Your finger is a collie: pen more of the flock.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The first recorded sheepdog trial in Britain was run here, near Bala, in 1873. Why do the sheep go where the dog sends them?",
            "Each runs from a dog and keeps to its nearest few. Get behind them and the flock moves as one. The rules are above.",
            "One of you at each end. Your finger is your dog; lift it and it lies down and your gate shuts. Pen more than half the flock, six notches on your stick, to win the round; three rounds the match.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Jerry the Troublesome Tyke",
            maker: "Sid Griffiths and Bert Bilby",
            place: "Cardiff",
            year: 1925,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.game.flock.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.game.flock.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Sheepdogs);

/// The museum card (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Jerry the Troublesome Tyke",
            "Sid Griffiths and Bert Bilby, Cardiff, 1925–27",
            "The first animated series made in Wales: a cartoon dog in ink, about forty short films for Pathé Pictorial.",
        ).at(-3.18, 51.48)
        .see("Read about it", "https://en.wikipedia.org/wiki/Jerry_the_Tyke"),
        Exhibit::sound(
            "The Capitol's organ",
            "S. Dalladay of Hastings, the Capitol, Cardiff, 1921",
            "Griffiths and Bilby were projectionists at the Capitol. Here, its organ plays the flock, a cinema organist following the cartoon.",
        ).at(-3.18, 51.48)
        .see("Read about the Capitol", "https://www.cinematreasures.org/theaters/17594"),
        Exhibit::real(
            "Solving the shepherding problem",
            "Strömbom and others, J. R. Soc. Interface, 2014",
            "A dog with two moves, gather the strays or drive from behind, herds a flock that only flees and keeps together.",
        ).here()
        .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4191104"),
        Exhibit::place(
            "Bala, Gwynedd, Wales",
            "Garth Coch, about a mile from the town, 1873",
            "Ten dogs ran, each on three Welsh mountain sheep. A Scot, Jamie Thomson, won with Tweed, a small black and tan dog.",
        )
        .see("Read about trials", "https://en.wikipedia.org/wiki/Sheepdog_trial"),
    ]
}
