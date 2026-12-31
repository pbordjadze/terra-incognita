//! The Chorus (a working title): the dawn chorus going round the whole Earth. Birds start singing as first
//! light reaches them, each kind at its own depth of twilight, so a band of song runs west round the planet
//! with the dawn, about 1,670 km an hour at the equator. Every land has its own singers (`songs.rs`); the
//! temperate ones sing most in their spring. Its light on Terra's globe is at Selborne, Hampshire, Gilbert
//! White's parish.
//!
//! Each person who has it open is one bird on one shared Earth (`world.rs`): a tap on the land sets yours
//! there (it flies to it, and sings when the dawn reaches it); a tap on it makes it sing now. Everyone's birds
//! sing in the same band. Nobody is shown but as a bird, and nothing is said but where it sits and when it
//! sings. Alone, the wild birds fill it as they always do.
//!
//! Photographed in Kinemacolor (`film.rs`), heard through an acoustic phonograph's horn (`sound.rs`).

pub mod birds;
pub mod crowd;
pub mod figures;
pub mod film;
pub mod marks;
pub mod sky;
pub mod songs;
pub mod sound;
pub mod world;

mod words;
pub use words::museum;

use birds::{Bird, Rules, Wild};
use film::Film;
use sky::View;
use sound::{Gramophone, Who};
use std::sync::{Arc, Mutex};
use toy_kit::switches::Switch;
use toy_kit::voice::Noise;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use world::{Clock, World};

/// Selborne, Hampshire (lon, lat): Gilbert White's village, where its light is on Terra's globe.
pub const PLACE: (f64, f64) = (-0.943, 51.098);

/// The rules the sheet can switch off.
pub const RULES: [&str; 3] = [
    "Sing at first light",
    "Each region its own songs",
    "An hour in five seconds",
];

/// The eye looks this far west of where the sun is overhead (degrees): just past the dawn, where the
/// chorus is.
const BEHIND_SUN: f64 = 84.0;
/// A finger moved this far (points) is a drag.
const DRAG_PT: f64 = 9.0;

struct Finger {
    id: u64,
    at: [f64; 2],
    last: [f64; 2],
    last_t: f64,
    moved: bool,
    vel: [f64; 2],
    /// when it went down, and whether it has done its tap yet (a held finger acts without waiting to lift)
    down_t: f64,
    acted: bool,
}

/// A held finger places the bird after this long, without waiting for it to lift (seconds).
const HOLD: f64 = 0.22;
/// The most others' birds drawn (the nearest the middle of the view), so a crowd never clots.
const OTHERS_DRAWN: usize = 40;

struct Other {
    seat: u32,
    bird: Bird,
    alpha: f32,
    leaving: bool,
}

/// The most of the others' phrases started for the ear in a second: a crowd is more voices, never a din.
const OTHERS_A_SECOND: usize = 3;
/// With the hour hurried, the green record is exposed this much of the Earth's time after the red (days):
/// twenty-four minutes (six degrees of the turning Earth, a little wider than the daylight's own ramp on the
/// ground), so the dawn's edge, moving over the land between them, stands fringed red on one side and green on
/// the other, seen at full size. (Invented: a real time-lapse at this pace would put about twenty seconds
/// between them, a hair's width.)
const LAPSE: f64 = 24.0 / 1440.0;

pub struct Chorus {
    film: Film,
    wild: Wild,
    me: Option<Bird>,
    others: Vec<Other>,
    world: World,
    crowd: Option<Arc<Mutex<crowd::Crowd>>>,
    clock: Clock,
    doy: f64,
    turn: f64,
    tilt: f64,
    spin: [f64; 2],
    fingers: Vec<Finger>,
    /// the last touch's place (points) and when, drawn at once as a ring
    touched: Option<([f64; 2], f64)>,
    t: f64,
    size: [f64; 2],
    ppp: f32,
    on: [bool; 3],
    reduce: bool,
    gram: Gramophone,
    rng: Noise,
    /// the others' phrases heard this second (from when)
    others_t: f64,
    others_n: usize,
    /// the clock when the toy opened (the check's strangers place their birds by it)
    opened: f64,
    /// the eye at the last frame drawn: (t, lon, tilt)
    last_look: (f64, f64, f64),
}

/// Days since J2000, now.
fn now_days() -> f64 {
    sky::days_of(toy_kit::wall_clock())
}

/// The day of the year (0 = January 1) of a moment.
fn day_of_year(days: f64) -> f64 {
    // J2000 is January 1, 2000, 12:00; a year of 365.2425 days is near enough for the seasons
    (days + 0.5).rem_euclid(365.2425)
}

/// The moment today when the sun is three degrees under Selborne's horizon and rising: the chorus there.
fn opening(now: f64) -> f64 {
    let midnight = (now + 0.5).floor() - 0.5;
    let p = sky::unit(PLACE.0, PLACE.1);
    let alt = |d: f64| {
        let (lon, lat) = sky::subsolar(d);
        sky::altitude(p, sky::unit(lon, lat))
    };
    let mut prev = alt(midnight);
    for m in 1..=1440 {
        let d = midnight + m as f64 / 1440.0;
        let a = alt(d);
        if prev < -3.0 && a >= -3.0 {
            return d;
        }
        prev = a;
    }
    midnight + 0.3
}

/// The globe's centre and radius for a screen (points).
fn layout(size: [f64; 2]) -> ([f64; 2], f64) {
    let (w, h) = (size[0].max(1.0), size[1].max(1.0));
    let r = (w * 0.47).min(h * 0.36).max(1.0);
    ([w * 0.5, h * 0.47], r)
}

impl Chorus {
    fn rules(&self) -> Rules {
        Rules {
            first_light: self.on[0],
            regions: self.on[1],
        }
    }

    fn sun(&self) -> [f64; 3] {
        let (lon, lat) = sky::subsolar(self.clock.days);
        sky::unit(lon, lat)
    }

    fn view(&self) -> View {
        let (c, r) = layout(self.size);
        let (slon, _) = sky::subsolar(self.clock.days);
        View::new(slon - BEHIND_SUN + self.turn, self.tilt, c, r)
    }

    fn at(&self, lon: f64, lat: f64) -> Option<[f64; 2]> {
        let (s, d) = self.view().project(sky::unit(lon, lat));
        (d > 0.05).then_some(s)
    }

    fn tap(&mut self, ctx: &mut Ctx, p: [f64; 2]) {
        let view = self.view();
        let rules = self.rules();
        if let Some(b) = self.me.as_mut() {
            if marks::on(b, &view, p, self.t) {
                let seed = (self.rng.uniform() * 1.0e9) as u32;
                let phrase = b.sing_now(self.t, seed, rules);
                self.gram.sing(phrase, 1.0, Who::Mine);
                self.world.call(seed);
                ctx.haptic();
                return;
            }
        }
        let Some(q) = view.unproject(p) else { return };
        let (lon, lat) = sky::lonlat(q);
        let song = birds::kind_at(lon, lat);
        let from = match &self.me {
            Some(b) => sky::lonlat(b.at(self.t).0),
            None => (lon - 4.0, (lat + 9.0).min(89.0)),
        };
        let seed = (self.rng.uniform() * 1.0e9) as u32;
        let bird = Bird::new(lon, lat, song, seed, self.t, from);
        self.gram.sing(songs::tsip(bird.pitch), 0.9, Who::Mine);
        self.me = Some(bird);
        self.world.place(lon, lat, song as u8);
        ctx.haptic();
    }

    fn drag(&mut self, i: usize, p: [f64; 2], t: f64) {
        let (_, r) = layout(self.size);
        let f = &mut self.fingers[i];
        let d = [p[0] - f.last[0], p[1] - f.last[1]];
        let dt = (t - f.last_t).max(1e-3);
        (f.last, f.last_t) = (p, t);
        if !f.moved && (p[0] - f.at[0]).hypot(p[1] - f.at[1]) > DRAG_PT {
            f.moved = true;
        }
        if !f.moved {
            return;
        }
        let k = 180.0 / std::f64::consts::PI / r;
        let (dl, dp) = (-d[0] * k, d[1] * k);
        let s = (dt / 0.06).min(1.0);
        f.vel = [
            f.vel[0] + (dl / dt - f.vel[0]) * s,
            f.vel[1] + (dp / dt - f.vel[1]) * s,
        ];
        if dl.is_finite() && dp.is_finite() {
            self.turn = (self.turn + dl).rem_euclid(360.0);
            self.tilt = (self.tilt + dp).clamp(-65.0, 65.0);
        }
        self.spin = [0.0; 2];
    }

    /// A finger held still acts as a tap once it has been down [`HOLD`] (the bird goes at once, not on lifting).
    fn held(&mut self, ctx: &mut Ctx) {
        let due = self
            .fingers
            .iter()
            .position(|f| !f.moved && !f.acted && self.t - f.down_t >= HOLD);
        if let Some(i) = due {
            self.fingers[i].acted = true;
            let p = self.fingers[i].last;
            self.tap(ctx, p);
        }
    }

    /// Everyone else's birds kept as the world has them: one lands as its person arrives, flies when they
    /// move it, falls quiet and fades as they leave.
    fn sync_others(&mut self) {
        let t = self.t;
        self.others
            .retain(|o| self.world.peers.iter().any(|p| p.seat == o.seat));
        for p in self.world.shown() {
            let alpha = match p.gone {
                Some(g) => (1.0 - (t - g) / world::FADE).clamp(0.0, 1.0) as f32,
                None => ((t - p.born) / 0.6).clamp(0.0, 1.0) as f32,
            };
            let song = songs::Song::from_u8(p.song).unwrap_or(songs::Song::Robin);
            match self.others.iter_mut().find(|o| o.seat == p.seat) {
                Some(o) => {
                    if (o.bird.lon, o.bird.lat) != (p.lon, p.lat) {
                        let from = sky::lonlat(o.bird.at(t).0);
                        o.bird = Bird::new(p.lon, p.lat, song, o.bird.id, t, from);
                    }
                    o.alpha = alpha;
                    o.leaving = p.gone.is_some();
                }
                None => {
                    let seed = p.seat.wrapping_mul(2_654_435_761);
                    let from = (p.lon - 5.0, (p.lat + 8.0).min(89.0));
                    self.others.push(Other {
                        seat: p.seat,
                        bird: Bird::new(p.lon, p.lat, song, seed, t, from),
                        alpha,
                        leaving: p.gone.is_some(),
                    });
                }
            }
        }
    }

    /// The others drawn: the [`OTHERS_DRAWN`] nearest the middle of the view.
    fn drawn_others(&self, view: &View) -> Vec<&Other> {
        let mut v: Vec<(f64, &Other)> = self
            .others
            .iter()
            .map(|o| (sky::dot(sky::unit(o.bird.lon, o.bird.lat), view.f), o))
            .filter(|(d, _)| *d > 0.0)
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().take(OTHERS_DRAWN).map(|(_, o)| o).collect()
    }

    /// How far into its dawn a bird's place is (0 asleep .. 1 the chorus there in full), and how lit its
    /// ground (0 night .. 1 day, as the film's Earth is lit).
    fn awake(&self, b: &Bird, sun: [f64; 3]) -> (f32, f32) {
        let p = sky::unit(b.lon, b.lat);
        let alt = sky::altitude(p, sun);
        let awake = birds::eagerness(b.song, alt, birds::morning(p, sun), self.on[0]).min(1.0);
        let lit = ((alt + 6.0) / 9.0).clamp(0.0, 1.0);
        (awake as f32, lit as f32)
    }

    /// How loud someone else's bird is: by how near the middle of the view it sits (always under mine).
    fn gain(&self, b: &Bird) -> f32 {
        let facing = sky::dot(sky::unit(b.lon, b.lat), self.view().f);
        if facing <= 0.0 {
            0.0
        } else {
            (0.28 + 0.27 * facing * facing) as f32
        }
    }

    /// Someone else's phrase to the horn, if the others haven't had their share of this second.
    fn heard_other(&mut self, p: songs::Phrase, g: f32) {
        if self.t - self.others_t >= 1.0 {
            (self.others_t, self.others_n) = (self.t, 0);
        }
        if self.others_n < OTHERS_A_SECOND && g > 0.0 {
            self.others_n += 1;
            self.gram.sing(p, g, Who::Other);
        }
    }

    fn sing_on(&mut self, news: world::News) {
        let (t, sun, rules) = (self.t, self.sun(), self.rules());
        for (seat, seed) in news.calls {
            if let Some(i) = self.others.iter().position(|o| o.seat == seat) {
                let p = self.others[i].bird.sing_now(t, seed, rules);
                let g = self.gain(&self.others[i].bird) * self.others[i].alpha;
                self.heard_other(p, g);
            }
        }
        if let Some(b) = self.me.as_mut() {
            if let Some(p) = b.step(t, sun, rules, &mut self.rng) {
                self.gram.sing(p, 1.0, Who::Mine);
            }
        }
        for i in 0..self.others.len() {
            if self.others[i].alpha < 1.0 && self.others[i].leaving {
                continue;
            }
            let rng = &mut self.rng;
            if let Some(p) = self.others[i].bird.step_other(t, sun, rules, rng) {
                let g = self.gain(&self.others[i].bird);
                self.heard_other(p, g);
            }
        }
    }

    /// Where a stranger of the check's crowd puts its bird (seat `seat`): land facing the eye as the toy opened,
    /// strung out along the whole dawn line, pole to pole (each seat its own latitude, spread by the golden
    /// ratio, and its own hour: from the night just west of the dawn, where it comes next, to just past
    /// sunrise), the land nearest that; a few anywhere in view; the same place every time.
    fn stranger_site(&self, seat: u32) -> Option<(f64, f64)> {
        let (c, r) = layout(self.size);
        let (slon, _) = sky::subsolar(self.opened);
        let view = View::new(slon - BEHIND_SUN, 18.0, c, r);
        let (lon, lat) = sky::subsolar(self.opened);
        let sun = sky::unit(lon, lat);
        let sites = &self.wild.sites;
        let gold = |k: f64| (seat as f64 * k).fract();
        let want_lat = -50.0 + 120.0 * gold(0.618_034);
        let want_alt = -28.0 + 34.0 * gold(0.414_214);
        let anywhere = seat.is_multiple_of(5);
        let miss = |s: &&birds::Site| {
            let alt = sky::altitude(s.p, sun);
            let ahead = birds::morning(s.p, sun) && (-34.0..8.0).contains(&alt);
            if view.project(s.p).1 <= 0.25 || !(anywhere || ahead) {
                return f64::INFINITY;
            }
            let dalt = if anywhere { 0.0 } else { alt - want_alt };
            // (and a little of the seat's own hash, so two seats wanting one latitude don't share a perch)
            let jitter = ((s.lat * 91.7 + seat as f64 * 12.9898).sin() * 43_758.5)
                .fract()
                .abs();
            (s.lat - want_lat).abs() + 0.35 * dalt.abs() + 6.0 * jitter
        };
        sites
            .iter()
            .map(|s| (miss(&s), s))
            .filter(|(m, _)| m.is_finite())
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, s)| sky::lonlat(s.p))
    }

    /// The eye at exposure `k` of this frame (the older of two due in one frame is shot from where the eye was
    /// then), and the sun the record saw: the green record, with the hour hurried, [`LAPSE`] later.
    fn exposure(&self, k: i64, view: &View) -> (View, [f64; 3]) {
        let tk = k as f64 / film::EXPOSURES;
        let (lt, llon, ltilt) = self.last_look;
        let (lon, tilt) = self.look();
        let w = if self.t > lt {
            ((tk - lt) / (self.t - lt)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let dl = ((lon - llon + 540.0).rem_euclid(360.0)) - 180.0;
        let v = if w < 1.0 && dl.abs() < 30.0 {
            View::new(llon + dl * w, ltilt + (tilt - ltilt) * w, view.c, view.r)
        } else {
            *view
        };
        let late = if k.rem_euclid(2) == 1 && self.clock.hurried {
            LAPSE
        } else {
            0.0
        };
        let (slon, slat) = sky::subsolar(self.clock.days + late);
        (v, sky::unit(slon, slat))
    }

    /// The eye's longitude and tilt now.
    fn look(&self) -> (f64, f64) {
        let (slon, _) = sky::subsolar(self.clock.days);
        (slon - BEHIND_SUN + self.turn, self.tilt)
    }
}

impl Toy for Chorus {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let now = now_days();
        let days = opening(now);
        let doy = day_of_year(days);
        let month = ((doy / 30.44) as u32).min(11);
        let film = Film::new(
            &ctx.gpu,
            ctx.assets.as_ref(),
            month,
            [ctx.width, ctx.height],
        );
        let size = ctx.points();
        let mut toy = Chorus {
            film,
            wild: Wild::new(doy),
            me: None,
            others: Vec::new(),
            // (the kit's world line: alone, as `world::Alone` is, until the line opens)
            world: World::new(Box::new(toy_kit::together::Mailbox::new())),
            crowd: None,
            clock: Clock {
                days,
                hurried: true,
            },
            doy,
            turn: 0.0,
            tilt: 18.0,
            spin: [0.0; 2],
            fingers: Vec::new(),
            touched: None,
            t: 0.0,
            size,
            ppp: ctx.ppp as f32,
            on: [true; 3],
            reduce: ctx.reduce_motion,
            gram: Gramophone::default(),
            rng: Noise::new(0xC0_0105),
            others_t: f64::NEG_INFINITY,
            others_n: 0,
            opened: days,
            last_look: (f64::NEG_INFINITY, 0.0, 0.0),
        };
        let n = crowd::wanted();
        if n > 0 {
            // the harness's crowd: strangers whose birds sit where the check's would
            let sites: Vec<(f64, f64)> = (1..=n).filter_map(|i| toy.stranger_site(i)).collect();
            let c = Arc::new(Mutex::new(crowd::Crowd::new(n, &sites)));
            toy.world = World::new(Box::new(crowd::CrowdNet(c.clone())));
            toy.crowd = Some(c);
        }
        Ok(toy)
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        match self.film.warm(&ctx.gpu) {
            Ok(done) => done,
            Err(e) => {
                // a missing picture leaves the Earth black rather than the toy stuck warming
                toy_kit::log(&format!("chorus: {e}"));
                true
            }
        }
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = ctx.points();
        self.ppp = ctx.ppp as f32;
        self.film.resize(&ctx.gpu, [ctx.width, ctx.height]);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= 10 || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                self.spin = [0.0; 2];
                self.touched = Some((p, self.t));
                // a touch on my bird sings at once
                let on_mine = self
                    .me
                    .as_ref()
                    .is_some_and(|b| marks::on(b, &self.view(), p, self.t));
                if on_mine {
                    self.tap(ctx, p);
                }
                self.fingers.push(Finger {
                    id: e.id,
                    at: p,
                    last: p,
                    last_t: e.t,
                    moved: false,
                    vel: [0.0; 2],
                    down_t: self.t,
                    acted: on_mine,
                });
            }
            Phase::Move => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    self.drag(i, p, e.t);
                }
            }
            _ => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    if !f.moved && !f.acted && matches!(e.phase, Phase::Up) {
                        self.tap(ctx, p);
                    } else if f.moved
                        && e.t - f.last_t < 0.08
                        && f.vel.iter().all(|v| v.is_finite())
                    {
                        self.spin = [f.vel[0].clamp(-120.0, 120.0), f.vel[1].clamp(-90.0, 90.0)];
                    }
                }
            }
        }
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::world(
            "chorus",
            world::MOST as u8,
        ))
    }

    /// A stranger's bird on land in view where the wild ones sing (its seat picks where), placed every few seconds,
    /// singing now and then; as keeper, the clock as this Earth has it. Sequence numbers from the clock, so
    /// each stranger's only rise.
    fn stranger(&self, seat: u8, keeper: bool, roll: u64) -> Option<String> {
        use world::{encode, Msg};
        let q = (self.t.max(0.0) * 100.0) as u32 + 1;
        if keeper {
            let u = (self.clock.days * 86_400_000.0).round() as i64;
            return Some(encode(&Msg::World {
                u,
                r: self.clock.hurried as u8,
                q,
            }));
        }
        let (lon, lat) = self.stranger_site(seat as u32)?;
        let m = match roll % 12 {
            0..=3 => Msg::Bird {
                x: (lon * 100.0).round() as i32,
                y: (lat * 100.0).round() as i32,
                s: birds::kind_at(lon, lat) as u8,
                q,
            },
            4 => Msg::Call {
                n: (roll >> 16) as u32,
                q,
            },
            _ => return None,
        };
        Some(encode(&m))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.world.net.sync(&mut ctx.together);
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.held(ctx);
        let pace = if self.reduce { 0.5 } else { 1.0 };
        self.clock.advance(dt * pace, now_days());
        let doy = day_of_year(self.clock.days);
        if (doy - self.doy).abs() > 3.0 {
            self.doy = doy;
            self.wild.reseason(doy);
        }
        self.turn = (self.turn + self.spin[0] * dt).rem_euclid(360.0);
        self.tilt = (self.tilt + self.spin[1] * dt).clamp(-65.0, 65.0);
        let k = (-dt / 0.7).exp();
        self.spin = [self.spin[0] * k, self.spin[1] * k];
        if let Some(c) = &self.crowd {
            if let Ok(mut c) = c.lock() {
                c.tick(t);
            }
        }
        let news = self.world.step(t, self.clock.days, self.clock.hurried);
        if let Some((days, hurried)) = news.clock {
            self.clock.follow(days, hurried, dt);
        }
        self.sync_others();
        self.sing_on(news);
        let (sun, rules, view) = (self.sun(), self.rules(), self.view());
        self.wild.step(t, sun, rules, &view, &self.gram);
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let (view, sun, t) = (self.view(), self.sun(), self.t);
        let px = Film::px(self.ppp);
        if !self.film.ready() {
            return;
        }
        let others: Vec<marks::Figure> = self
            .drawn_others(&view)
            .into_iter()
            .map(|o| {
                let (awake, lit) = self.awake(&o.bird, sun);
                marks::Figure {
                    awake,
                    lit,
                    ..marks::of(&o.bird, t, o.alpha, false)
                }
            })
            .collect();
        for k in self.film.due(t) {
            let (view, sun) = self.exposure(k, &view);
            marks::wild(&mut self.film.painter, &self.wild, &view, sun, t, px);
            for f in &others {
                marks::other(&mut self.film.painter, f, &view, px);
            }
            if let Some((at, t0)) = self.touched {
                let held = self.fingers.iter().any(|f| !f.moved);
                marks::touch(&mut self.film.painter, at, t - t0, held, px);
            }
            if let Some(b) = &self.me {
                marks::figure(
                    &mut self.film.painter,
                    &marks::of(b, t, 1.0, true),
                    &view,
                    px,
                );
            }
            self.film.expose(&ctx.gpu, k, &view, sun, t, self.ppp);
        }
        let (lon, tilt) = self.look();
        self.last_look = (t, lon, tilt);
        self.film.print(&ctx.gpu, out, t);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.gram.synth())
    }

    fn save(&self) -> Option<String> {
        let mut s = format!("{:.3} {:.3}", self.turn, self.tilt);
        if let Some(b) = &self.me {
            s.push_str(&format!(" {:.3} {:.3}", b.lon, b.lat));
        }
        Some(s)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse::<f64>().ok())
            .filter(|x| x.is_finite())
            .collect();
        if v.len() >= 2 {
            self.turn = v[0].rem_euclid(360.0);
            self.tilt = v[1].clamp(-65.0, 65.0);
        }
        if v.len() >= 4 && v[2].abs() <= 180.0 && v[3].abs() <= 90.0 {
            let song = birds::kind_at(v[2], v[3]);
            self.me = Some(Bird::new(v[2], v[3], song, 7, self.t - 10.0, (v[2], v[3])));
            self.world.place(v[2], v[3], song as u8);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (c, r) = layout(self.size);
        let mut a = vec![
            ("globe".to_string(), c),
            ("space".to_string(), [c[0], c[1] + r * 1.2]),
        ];
        if let Some(s) = self.at(PLACE.0, PLACE.1) {
            a.push(("selborne".to_string(), s));
        }
        // land in the dawn near the middle, and land in the day farther east
        let (view, sun) = (self.view(), self.sun());
        let mut dawn: Option<(f64, [f64; 2])> = None;
        let mut day: Option<(f64, [f64; 2])> = None;
        for s in &self.wild.sites {
            let (q, facing) = view.project(s.p);
            if facing < 0.6 {
                continue;
            }
            let alt = sky::altitude(s.p, sun);
            let d = (q[0] - c[0]).hypot(q[1] - c[1]);
            if (-6.0..2.0).contains(&alt) && dawn.is_none_or(|(b, _)| d < b) {
                dawn = Some((d, q));
            }
            if alt > 25.0 && day.is_none_or(|(b, _)| d < b) {
                day = Some((d, q));
            }
        }
        if let Some((_, q)) = dawn {
            a.push(("dawn".to_string(), q));
        }
        if let Some((_, q)) = day {
            a.push(("day".to_string(), q));
        }
        if let Some(b) = &self.me {
            let (q, facing) = view.project(b.at(self.t).0);
            if facing > 0.0 {
                a.push(("mine".to_string(), q));
            }
        }
        a
    }

    fn project(&self, lonlat: [f64; 2]) -> Option<[f64; 2]> {
        self.at(lonlat[0], lonlat[1])
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (c, r) = layout(self.size);
        let spot = self
            .anchors()
            .into_iter()
            .find(|(n, _)| n == "dawn")
            .map(|(_, p)| p)
            .unwrap_or([c[0] + r * 0.1, c[1]]);
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::tap(0.6, spot), info::Stroke::tap(3.2, spot)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&words::RULES_TEXT))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        if i == 2 {
            self.clock.hurried = on;
            if on {
                self.clock.days = opening(now_days());
            }
        }
        if i == 0 {
            // the birds look at the light again now, not at their old plans
            for s in &mut self.wild.sites {
                s.voice.next = s.voice.next.min(self.t + 0.5);
            }
        }
    }
}

toy_kit::ios_shell!(Chorus);
