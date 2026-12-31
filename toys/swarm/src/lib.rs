//! Swarm (a working title): a honeybee swarm on Appledore Island, Maine, choosing its new home as Thomas
//! Seeley's swarms chose between his nest boxes there (`hive.rs`). A party game for up to four round one
//! phone or tablet: each player's box is at their edge of the table, and each finger is one of its scouts.
//! A tap on your side of the swarm dances a waggle run for your box, sending scouts there; a tap on a rival's
//! dancer head-butts her (the stop signal). When 15 scouts are at one box at once the swarm warms up, lifts
//! off and pours into that box, filling a comb beside it; three combs win. Left alone, the bees choose by
//! themselves, as they do.
//!
//! It is drawn as John and Faith Hubley made Moonbird (New York, 1959): every picture painted on paper,
//! paraffin rubbed where it should stay light and watercolour inks washed over it, the wax resisting the ink
//! (`brush.rs`, `ground.rs`, `figures.rs`, `ground.wgsl`); the figures painted the same way on sheets of
//! their own, twelve a second, and double-exposed over the background painting at less than full strength
//! (`compose.wgsl`). The sound is the swarm itself on a 1959 tape (`sound.rs`).

pub mod brush;
pub mod figures;
pub mod game;
pub mod ground;
pub mod hive;
pub mod layout;
pub mod print;
pub mod sound;

use figures::{Butt, Shown, View};
use game::{Match, Outcome, Rules, Seats, Stage};
use hive::{Event, Hive, Swarm as Flight, SITES};
use layout::Layout;
use print::Print;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// A comb filling (its box, which of the three, how far) and the winner standing big (seat, how grown).
type Moments = (Option<(usize, usize, f64)>, Option<(usize, f64)>);

/// How much of the swarm hangs on the mount, its flight (to which box, how long), and a new one arriving.
type Shape = (f64, Option<(Option<usize>, f64)>, Option<f64>);

/// Where it is: Appledore Island, the Isles of Shoals, off Maine (lon, lat).
pub const PLACE: (f64, f64) = (-70.6145, 42.9875);

/// Drawings a second (on twos at 24 frames).
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// Seconds from liftoff to the next swarm choosing: the flight, the pour, a new swarm settling.
const POINT_PAUSE: f64 = 9.5;
/// A comb fills beside the box from these seconds after liftoff (the last of the swarm going in) to these.
const FILL: (f64, f64) = (4.6, 7.4);
/// The match's winner stands big from these seconds after the last liftoff; a touch may start another match
/// after the second, and one starts by itself after the third.
const WON: (f64, f64, f64) = (6.6, 10.0, 13.5);
/// Two taps on one side closer than this are one touch reported twice; every other finger counts.
const TAP_GAP: f64 = 0.04;
/// Seconds after a finger last danced for a seat that it still counts as playing.
const IDLE: f64 = 40.0;
/// How near a finger must come to a rival dancer to butt her (points; at least a bee and a third).
const REACH: f64 = 30.0;

pub struct Swarm {
    hive: Hive,
    seats: Seats,
    layout: Layout,
    game: Match,
    sound: sound::Sound,
    wax: Painter,
    ink: Painter,
    sheets: [Layer; 4],
    bg: Layer,
    ground_print: Print,
    compose: Print,
    ground_dirty: bool,
    dances: Vec<Shown>,
    butts: Vec<Butt>,
    last_tap: [f64; SITES],
    /// when a finger last danced for each seat (a butt alone doesn't make a seat a player)
    played: [f64; SITES],
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    drawing: i64,
    drawn: Option<i64>,
    round: u64,
    next_gull: f64,
    /// the combs the ground shows (each box's score once its comb has filled), and the winner it shows
    shown: [u32; SITES],
    shown_winner: Option<usize>,
    /// the seats the ground shows faint: nobody has touched there lately while someone else has
    shown_idle: [bool; SITES],
}

const GROUND: &str = include_str!("ground.wgsl");
const COMPOSE: &str = include_str!("compose.wgsl");

fn sheets(ctx: &Ctx, size: [u32; 2]) -> [Layer; 4] {
    let half = [
        ((size[0] as f64 * brush::SHEET) as u32).max(1),
        ((size[1] as f64 * brush::SHEET) as u32).max(1),
    ];
    std::array::from_fn(|_| Layer::new(&ctx.gpu, half))
}

impl Swarm {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp.max(0.1),
            self.size[1] as f64 / self.ppp.max(0.1),
        ]
    }

    fn bind(&mut self, ctx: &Ctx) {
        self.ground_print
            .bind(&ctx.gpu, &[&self.sheets[0].view, &self.sheets[1].view]);
        self.compose.bind(
            &ctx.gpu,
            &[&self.bg.view, &self.sheets[2].view, &self.sheets[3].view],
        );
    }

    /// A fresh swarm, some seconds into its choosing (so it opens with scouts already dancing).
    fn new_swarm(&mut self, ahead: f64) {
        for k in 0..4 {
            self.round = self.round.wrapping_add(1);
            self.hive.fresh(self.round * 7919 + k);
            let mut t = 0.0;
            while t < ahead && self.hive.swarm == Flight::Choosing {
                self.hive.run(0.05);
                t += 0.05;
            }
            self.hive.events.clear();
            if self.hive.swarm == Flight::Choosing {
                return;
            }
        }
    }

    /// Where a finger on `seat`'s side at `p` dances: on the swarm's face, toward that player.
    fn dance_at(&self, p: [f64; 2]) -> [f64; 2] {
        let l = &self.layout;
        let d = [p[0] - l.c[0], p[1] - l.c[1]];
        let len = d[0].hypot(d[1]);
        if len < l.r * 0.85 {
            return p;
        }
        let k = l.r * 0.72 / len.max(1e-6);
        [l.c[0] + d[0] * k, l.c[1] + d[1] * k]
    }

    /// A finger came down on `seat`'s side at `p`.
    fn act(&mut self, ctx: &mut Ctx, seat: usize, p: [f64; 2], t: f64) {
        // (from a won match's end, a touch starts the next; while a round is played it is the swarm's)
        self.game.touch(t);
        let seat = seat % SITES;
        if t - self.last_tap[seat] < TAP_GAP {
            return;
        }
        self.last_tap[seat] = t;
        if matches!(self.hive.swarm, Flight::Flying { .. }) {
            self.sound.hit(sound::Hit::Waggle {
                site: seat,
                player: true,
            });
            // her scout rises with the rest, where the finger came down
            push(
                &mut self.dances,
                Shown {
                    site: seat,
                    at: p,
                    t0: t,
                },
            );
            ctx.haptic();
            return;
        }
        // a rival's dancer within reach: butt her
        if self.hive.on[hive::STOPS] {
            let l = &self.layout;
            let reach = REACH.max(l.bee * 1.3);
            let near = self
                .hive
                .dancers()
                .filter(|d| d.1 != seat)
                .map(|d| {
                    let q = l.on_swarm(d.2);
                    (d.0, (q[0] - p[0]).hypot(q[1] - p[1]))
                })
                .filter(|d| d.1 < reach)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _)) = near {
                if self.hive.stop(i, seat) {
                    ctx.feel(toy_kit::Haptic::Thud);
                    return;
                }
            }
        }
        let at = self.dance_at(p);
        self.hive.finger_dance(seat);
        self.played[seat] = t;
        push(
            &mut self.dances,
            Shown {
                site: seat,
                at,
                t0: t,
            },
        );
        ctx.haptic();
    }

    fn take_events(&mut self, t: f64) {
        let mut busy = 0.0;
        for e in std::mem::take(&mut self.hive.events) {
            match e {
                Event::Waggle { site, player } => {
                    self.sound.hit(sound::Hit::Waggle { site, player });
                    busy += 1.0;
                }
                Event::Stop {
                    site,
                    by,
                    scout,
                    finger,
                } => {
                    let at = self.layout.on_swarm(self.hive.scouts[scout].at);
                    push(
                        &mut self.butts,
                        Butt {
                            at,
                            site,
                            by,
                            t0: t,
                            by_finger: finger,
                        },
                    );
                    self.sound.hit(sound::Hit::Stop { site });
                }
                Event::Recruit { .. } => {}
                Event::Pipe { .. } => self.sound.hit(sound::Hit::Pipe),
                Event::Liftoff { site } => {
                    self.sound.hit(sound::Hit::Liftoff { go: site.is_some() });
                    if let Some(s) = site {
                        self.game.point(Outcome::Seat(s));
                    }
                }
            }
        }
        let dancing = self.hive.dancers().count() as f32;
        self.sound
            .ears
            .busy
            .set((dancing / 30.0 + busy as f32 * 0.02).min(1.0));
        let warm = match self.hive.swarm {
            Flight::Warming { since, .. } => (since / hive::WARM) as f32,
            _ => 0.0,
        };
        self.sound.ears.warm.set(warm);
        for e in self.game.take_events() {
            if e == game::Event::Go {
                self.new_swarm(14.0);
            }
        }
        self.show();
    }

    /// The combs, the winner and the idle seats the ground shows, as they come in.
    fn show(&mut self) {
        let mut shown = self.shown;
        let since = self.flown();
        for (i, s) in self.game.scores().iter().enumerate().take(SITES) {
            let flying_here =
                matches!(self.hive.swarm, Flight::Flying { site: Some(f), .. } if f == i);
            if *s < shown[i] || !flying_here || since >= FILL.1 {
                shown[i] = *s;
            }
        }
        let winner = match self.game.stage() {
            Stage::Won {
                outcome: Outcome::Seat(w),
                for_s,
            } if for_s >= WON.0 => Some(w),
            _ => None,
        };
        // who is playing: a seat touched in the last while; when anyone is, the others' things go faint
        let t = self.t;
        let playing = self.played.map(|l| l >= 0.0 && t - l < IDLE);
        let anyone = playing.iter().any(|p| *p);
        let idle = playing.map(|p| anyone && !p);
        if let (Some(w), None) = (winner, self.shown_winner) {
            self.sound.hit(sound::Hit::Won { site: w });
        }
        if shown != self.shown || winner != self.shown_winner || idle != self.shown_idle {
            self.shown = shown;
            self.shown_winner = winner;
            self.shown_idle = idle;
            self.ground_dirty = true;
        }
    }

    /// Seconds the swarm has been in the air (0 when it isn't).
    fn flown(&self) -> f64 {
        match self.hive.swarm {
            Flight::Flying { since, .. } => since,
            _ => 0.0,
        }
    }

    /// A comb being filled now (its box, which, how far) and the winner standing big (seat, how grown).
    fn moments(&self) -> Moments {
        let filling = match self.hive.swarm {
            Flight::Flying {
                site: Some(s),
                since,
            } if (FILL.0..FILL.1).contains(&since) => Some((
                s,
                self.shown[s] as usize,
                (since - FILL.0) / (FILL.1 - FILL.0),
            )),
            _ => None,
        };
        let winner = match self.game.stage() {
            Stage::Won {
                outcome: Outcome::Seat(w),
                for_s,
            } if for_s >= WON.0 => Some((w, ((for_s - WON.0) / 1.2).min(1.0))),
            _ => None,
        };
        (filling, winner)
    }

    /// The swarm's state for drawing: how much hangs on the mount, its flight, a new one arriving.
    fn view_state(&self) -> Shape {
        match self.hive.swarm {
            Flight::Flying { site, since } => {
                let form = match site {
                    Some(_) if matches!(self.game.stage(), Stage::Won { .. }) => {
                        (1.0 - since / 1.2).max(0.0)
                    }
                    Some(_) => {
                        if since < 7.0 {
                            (1.0 - since / 1.2).max(0.0)
                        } else {
                            ((since - 7.0) / 2.2).min(1.0)
                        }
                    }
                    None if since < 1.2 => 1.0 - since / 1.2,
                    None if since > 3.5 => ((since - 3.5) / 1.5).min(1.0),
                    None => 0.0,
                };
                // (after the match's last swarm, the winner stands alone: no new swarm until the next match)
                let won = matches!(self.game.stage(), Stage::Won { .. });
                let arriving =
                    (site.is_some() && since > 6.4 && !won).then(|| ((since - 6.4) / 2.8).min(1.0));
                (form, Some((site, since)), arriving)
            }
            _ => (1.0, None, None),
        }
    }

    fn paint_ground(&mut self, ctx: &mut Ctx) {
        {
            let mut b = brush::Brush::new(&mut self.wax, &mut self.ink, self.ppp, 31);
            ground::paint(
                &mut b,
                &self.layout,
                &self.shown,
                self.shown_winner,
                &self.shown_idle,
                31,
            );
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let clear = Some([0.0, 0.0, 0.0, 0.0]);
        self.wax.render(
            &ctx.gpu,
            &mut enc,
            &self.sheets[0].view,
            self.sheets[0].size,
            clear,
        );
        self.ink.render(
            &ctx.gpu,
            &mut enc,
            &self.sheets[1].view,
            self.sheets[1].size,
            clear,
        );
        self.ground_print.render(
            &ctx.gpu,
            &mut enc,
            &self.bg.view,
            self.size,
            0.0,
            [self.ppp as f32, 0.37, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// Drawings a second: half as many with Reduce Motion on. The figures' clock is the drawing's count
    /// over this, so it keeps the real clock's seconds (a tap's age is never negative).
    fn rate(&self) -> f64 {
        if self.still {
            DRAWINGS / 2.0
        } else {
            DRAWINGS
        }
    }

    fn paint_figures(&mut self, ctx: &mut Ctx) {
        let (form, flying, arriving) = self.view_state();
        let (filling, winner) = self.moments();
        let seed = if self.still { 5 } else { self.drawing as u64 };
        let rate = self.rate();
        {
            let mut b = brush::Brush::new(&mut self.wax, &mut self.ink, self.ppp, seed);
            let v = View {
                hive: &self.hive,
                l: &self.layout,
                t: self.drawing as f64 / rate,
                dances: &self.dances,
                butts: &self.butts,
                form,
                flying,
                arriving,
                drawing: self.drawing,
                filling,
                winner,
            };
            figures::paint(&mut b, &v);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let clear = Some([0.0, 0.0, 0.0, 0.0]);
        self.wax.render(
            &ctx.gpu,
            &mut enc,
            &self.sheets[2].view,
            self.sheets[2].size,
            clear,
        );
        self.ink.render(
            &ctx.gpu,
            &mut enc,
            &self.sheets[3].view,
            self.sheets[3].size,
            clear,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// A point on `seat`'s side, between the swarm and its box (for plans and the demo).
    fn side_pt(&self, seat: usize) -> [f64; 2] {
        let l = &self.layout;
        let d = l.toward(seat);
        [l.c[0] + d[0] * l.r * 0.6, l.c[1] + d[1] * l.r * 0.6]
    }

    /// A rival's dancer as seen from `seat`, nearest that player's side.
    fn rival_pt(&self, seat: usize) -> Option<[f64; 2]> {
        let me = self.side_pt(seat);
        self.hive
            .dancers()
            .filter(|d| d.1 != seat)
            .map(|d| self.layout.on_swarm(d.2))
            .min_by(|a, b| {
                let da = (a[0] - me[0]).hypot(a[1] - me[1]);
                let db = (b[0] - me[0]).hypot(b[1] - me[1]);
                da.total_cmp(&db)
            })
    }
}

/// Remembers something shown, keeping only the most recent.
fn push<T>(v: &mut Vec<T>, x: T) {
    if v.len() >= 40 {
        v.remove(0);
    }
    v.push(x);
}

impl Toy for Swarm {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        let seats = Seats::facing(SITES, pts);
        let layout = Layout::new(pts, &seats);
        let rules = Rules {
            players: SITES,
            play: game::Play::Against,
            first_to: 3,
            countdown: 0.0,
            point_pause: POINT_PAUSE,
            won_pause: WON.1,
        };
        // the match is under way from the first second: the swarm is already choosing
        let mut game = Match::new(rules);
        game.touch(0.0);
        game.take_events();
        let mut s = Swarm {
            hive: Hive::new(1),
            seats,
            layout,
            game,
            sound: sound::Sound::default(),
            wax: Painter::new(&ctx.gpu),
            ink: Painter::new(&ctx.gpu),
            sheets: sheets(ctx, size),
            bg: Layer::new(&ctx.gpu, size),
            ground_print: Print::new(&ctx.gpu, "swarm ground", GROUND, 2),
            compose: Print::new(&ctx.gpu, "swarm compose", COMPOSE, 3),
            ground_dirty: true,
            dances: Vec::with_capacity(48),
            butts: Vec::with_capacity(48),
            last_tap: [-1.0; SITES],
            played: [-1.0; SITES],
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            drawing: 0,
            drawn: None,
            round: 0,
            next_gull: 6.0,
            shown: [0; SITES],
            shown_winner: None,
            shown_idle: [false; SITES],
        };
        s.bind(ctx);
        // it opens with the choosing well under way: scouts dancing, the boxes filling
        s.new_swarm(22.0);
        Ok(s)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        // (both prints' pipelines are made on threads of their own)
        let a = self.ground_print.ready();
        let b = self.compose.ready();
        a && b
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        let pts = self.points();
        self.seats.resize(pts);
        self.layout = Layout::new(pts, &self.seats);
        self.sheets = sheets(ctx, self.size);
        self.bg = Layer::new(&ctx.gpu, self.size);
        self.bind(ctx);
        self.ground_dirty = true;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let seat = self.seats.finger(&e);
        if e.phase == Phase::Down {
            let p = [e.x, e.y];
            // on the swarm itself, a finger is the player's whose box that side of it faces
            let seat = if self.layout.over_swarm(p) {
                Some(self.layout.side_of_swarm(p))
            } else {
                seat
            };
            if let Some(s) = seat {
                self.act(ctx, s, p, e.t);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.hive.run(dt);
        self.game.update(t);
        if let Stage::Won { for_s, .. } = self.game.stage() {
            if for_s > WON.2 {
                // nobody touched: the next match begins by itself
                self.game.restart();
                self.game.touch(t);
            }
        }
        self.take_events(t);
        if t > self.next_gull {
            let mut r = hive::Rng::new((t * 1000.0) as u64);
            self.next_gull = t + 9.0 + r.unit() * 14.0;
            self.sound.hit(sound::Hit::Gull {
                pan: r.signed() as f32 * 0.8,
            });
        }
        self.drawing = (t * self.rate()).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.ground_dirty {
            self.paint_ground(ctx);
            self.ground_dirty = false;
            self.drawn = None;
        }
        if self.drawn != Some(self.drawing) {
            self.paint_figures(ctx);
            self.drawn = Some(self.drawing);
        }
        let e = (self.t * FRAMES).floor();
        let mut r = hive::Rng::new(e as u64 ^ 0x5EED);
        let k = if self.still { 0.0 } else { 1.0 };
        let weave = [
            r.signed() * 0.5 * self.ppp * k,
            r.signed() * 0.4 * self.ppp * k,
        ];
        let flicker = 1.0 + 0.02 * r.signed() * k;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.compose.render(
            &ctx.gpu,
            &mut enc,
            target,
            [ctx.width, ctx.height],
            self.t as f32,
            [
                self.ppp as f32,
                (self.drawing.rem_euclid(997) as f32) * 0.31,
                weave[0] as f32,
                weave[1] as f32,
                (e % 100_000.0) as f32,
                flicker as f32,
                1.0,
                if self.still { 1.0 } else { 0.0 },
            ],
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.round, self.game.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Some((round, m)) = saved.split_once(' ') else {
            return;
        };
        let (Ok(round), Some(m)) = (round.parse::<u64>(), Match::restored(m)) else {
            return;
        };
        if m.players() != SITES {
            return;
        }
        self.round = round % 1_000_000;
        self.game = m;
        for (a, &b) in self.shown.iter_mut().zip(self.game.scores()) {
            *a = b;
        }
        self.ground_dirty = true;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = vec![("swarm".to_string(), self.layout.c)];
        for (i, seat) in self.seats.iter().enumerate().take(SITES) {
            let name = game::name(seat.edge);
            out.push((name.to_string(), self.side_pt(i)));
            out.push((format!("{name}-box"), self.layout.nests[i].at));
            // (with no rival dancing, a dance on that side)
            let p = self.rival_pt(i).unwrap_or_else(|| self.side_pt(i));
            out.push((format!("{name}-rival"), p));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let me = self.side_pt(0);
        let mut strokes: Vec<info::Stroke> = (0..6)
            .map(|k| {
                info::Stroke::tap(
                    0.4 + k as f64 * 0.35,
                    [me[0] + (k % 3) as f64 * 6.0 - 6.0, me[1]],
                )
            })
            .collect();
        if let Some(p) = self.rival_pt(0) {
            strokes.push(info::Stroke::tap(3.0, p));
        }
        Some(info::Demo::new(
            "Tap your side to dance for your box. Tap a rival's dancer to stop her.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A honeybee swarm on Appledore Island, Maine, choosing a new home. Each box at the table's edge is a player's, in their colour.",
            "Scouts dance figure-eights aimed at their box, and dances send more scouts. Rivals head-butt each other's dancers. When 15 scouts stand on one box's board, the swarm flies there and fills a honeycomb beside it.",
            "The rules are above.",
            "Tap your side to dance. Tap a rival's dancer to stop her. Three honeycombs win.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Moonbird",
            maker: "John and Faith Hubley",
            place: "New York",
            year: 1959,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&hive::RULES, &self.hive.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.hive.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Swarm);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Moonbird",
            "John and Faith Hubley, New York, 1959",
            "Paraffin rubbed hard on paper, watercolour ink washed over it, the wax resisting. Figures double-exposed over backgrounds made the same way.",
        )
        .at(-74.00, 40.71)
        .see(
            "Read about it at Animation Obsessive",
            "https://animationobsessive.substack.com/p/truth-and-the-budget-have-the-last",
        ),
        Exhibit::sound(
            "Moonbird's soundtrack",
            "Mark and Ray Hubley, recorded by their parents",
            "Their film's sound is their two sons at play, taped at bedtime. Here the swarm makes the sound: wings, waggle buzzes and piping, taped the way theirs was.",
        )
        .at(-74.00, 40.71)
        .see(
            "Read about it at Skwigly",
            "https://www.skwigly.co.uk/100-greatest-animated-shorts-moonbird-john-faith-hubley/",
        ),
        Exhibit::real(
            "Group Decision Making in Honey Bee Swarms",
            "Seeley, Visscher and Passino, American Scientist, 2006",
            "They gave swarms nest boxes on a treeless island and counted the scouts. Fifteen at one box at once, and the swarm gets ready to fly.",
        )
        .here()
        .see("Read the article", "https://bees.ucr.edu/media/156/download"),
        Exhibit::place(
            "Appledore Island, Isles of Shoals, Maine",
            "The Shoals Marine Laboratory, Cornell and the University of New Hampshire",
            "In summer, docents take day trips out by research boat from New Castle, New Hampshire. The rocks are rough; mind the nesting gulls.",
        )
        .see(
            "See the walking tours",
            "https://www.shoalsmarinelaboratory.org/public-programs/appledore-island-walking-tours",
        ),
    ]
}
