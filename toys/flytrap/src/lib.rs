//! Flytraps (a working title): wild Venus flytraps in the Green Swamp, Brunswick County, North Carolina,
//! the only country they grow in (within about 120 km of Wilmington), on the sand of a longleaf pine
//! savanna. Ants, spiders, beetles and flies walk over the traps; a trap counts the touches on its trigger
//! hairs, and two within about thirty seconds snap it shut (trap.rs). Shot as F. Percy Smith shot his nature
//! films for Charles Urban, the camera low and close, and coloured by stencil as Pathé coloured its prints
//! (render.rs); accompanied as a picture palace accompanied them, by a pianist and the drummer's traps
//! (sound.rs). A finger is a probe, a bristle on a holder, touching the hairs as an insect's foot does.

pub mod bugs;
pub mod draw;
pub mod mesh;
pub mod piano;
pub mod render;
pub mod scene;
pub mod sound;
pub mod trap;
pub mod traps;

use bugs::{Bug, Kind, On, Rng};
use mesh::Mesh;
use render::Film;
use scene::{Cam, V3};
use toy_kit::{later::Later, Ctx, Phase, PointerEvent, Toy};
use trap::{Event, Trap};

/// Where the toy is: the Green Swamp Preserve, Brunswick County, North Carolina (lon, lat).
pub const PLACE: (f64, f64) = (-78.28, 34.07);

/// The flower cluster at the top of the hero rosette's stalk (cm).
pub const FLOWERS: V3 = [-3.0, 12.5, 16.0];

/// The rules as switches: the trap counts to two, it seals at five, its teeth let small prey out.
pub const RULES: [&str; 3] = [
    "Counts two touches",
    "Seals at five",
    "Small prey slips out",
];

/// How near (points) a finger must come to a hair to bend it.
const REACH_PT: f64 = 34.0;

/// A finger down: its id, where it is, the hair under it (trap, lobe, hair), and how far it has gone.
type Finger = (u64, [f64; 2], Option<(usize, usize, usize)>, f32);

pub struct Flytrap {
    /// Made off the frame (`Film::later`), `warm` waiting for it; the tests' patch has none, never drawn.
    film: Option<Later<Film>>,
    /// The last drawing's vertices, kept so the next is built without allocating.
    verts: Vec<mesh::Vert>,
    traps: Vec<Trap>,
    bugs: Vec<Bug>,
    plants: draw::Plants,
    rng: Rng,
    t: f32,
    pub on: [bool; 3],
    /// The finger: its id, where (points), the hair it last bent, the depth to draw the probe at.
    finger: Option<Finger>,
    next_spawn: f32,
    pit: sound::Pit,
    soft: bool,
    /// Where the probe last poked the sand (cm on the ground) and when: a dimple, filling in.
    pokes: Vec<(V3, f32)>,
    /// The target's size and pixels a point, as last drawn (for the anchors).
    last_size: Option<[f32; 3]>,
}

impl Flytrap {
    fn cam(ctx: &Ctx) -> Cam {
        Cam::new(ctx.width as f32, ctx.height as f32)
    }

    /// Where on the screen (px) the camera sees a place, if it does.
    fn screen(&self, ctx: &Ctx, p: V3) -> Option<[f32; 3]> {
        Self::cam(ctx).project(p)
    }

    /// The opening: already busy. A spider stands by a trigger hair on the hero trap, which it brushed a
    /// moment ago, and is about to touch another; an ant on the trap beside it touched one a while back;
    /// a fly comes in; ants cross the sand; a trap at the back is digesting, another reopening; the
    /// pollinator works the flowers.
    /// The patch at its opening, with or without its film (the tests have no GPU).
    fn build(seed: u32, film: Option<Later<Film>>, size: [f32; 3], soft: bool) -> Flytrap {
        let traps: Vec<Trap> = scene::leaves().into_iter().map(Trap::new).collect();
        let mut toy = Flytrap {
            film,
            verts: Vec::new(),
            traps,
            bugs: Vec::with_capacity(48),
            plants: draw::Plants::new(),
            rng: Rng(seed | 1),
            t: 0.0,
            on: [true; 3],
            finger: None,
            next_spawn: 3.0,
            pit: sound::Pit::new(),
            soft,
            last_size: Some(size),
            pokes: Vec::new(),
        };
        toy.opening();
        toy
    }

    /// The patch's time moves on by `dt`, in fine steps so a quick snap is seen whole.
    fn sim(&mut self, dt: f32) {
        let n = (dt / (1.0 / 60.0)).ceil().max(1.0) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            self.t += h;
            let t = self.t;
            for i in 0..self.traps.len() {
                let ev = self.traps[i].step(t, h, self.on[1]);
                self.events(i, &ev);
            }
            let touches = bugs::step(&mut self.bugs, &self.traps, &mut self.rng, t, h);
            for (tr, lobe, hair) in touches {
                self.touched(tr, lobe, hair);
            }
            // a loosely shut trap's prey may slip out between the teeth
            for i in 0..self.traps.len() {
                if !self.traps[i].is_loose() {
                    continue;
                }
                if let Some(b) = self.traps[i].prey {
                    if bugs::try_slip(&mut self.bugs[b], &mut self.rng, self.on[2], h) {
                        self.traps[i].prey = None;
                        let pan = self.traps[i].leaf.heart[0].clamp(-8.0, 8.0) / 8.0 * 0.6;
                        self.pit.slip(pan);
                    }
                }
            }
            for b in &mut self.bugs {
                if b.husk && b.fade > 0.0 {
                    b.fade -= h / 14.0;
                    if b.fade <= 0.0 {
                        b.gone = true;
                    }
                }
            }
        }
        self.spawn();
    }

    fn opening(&mut self) {
        let t = 0.0;
        // the hero trap: touched once, half a second ago
        self.traps[0].touch(1, 0, -0.5, true, true);
        let mut spider = Bug::new(
            Kind::Spider,
            On::Lobe {
                trap: 0,
                lobe: 1,
                s: -0.15,
                rho: 0.93,
            },
            0,
        );
        // it walks in from the rim's nectar, straight for the middle hair
        spider.aim = Some([trap::HAIRS[2][0], trap::HAIRS[2][1]]);
        spider.speed = 0.55;
        spider.until = 3.0;
        spider.on_hair = None;
        self.add_bug(spider);
        // the trap to its left: touched once, twelve seconds ago, an ant still on it
        self.traps[1].touch(0, 1, -12.0, true, true);
        self.traps[1].ca *= (-12.0 / trap::tau()).exp();
        let mut ant = Bug::new(
            Kind::Ant,
            On::Lobe {
                trap: 1,
                lobe: 0,
                s: 0.5,
                rho: 0.8,
            },
            1,
        );
        ant.heading = 2.6;
        self.add_bug(ant);
        // a trap shut and sealed, digesting; one at the back reopening
        self.traps[4].state = trap::State::Digest { until: 20.0 };
        self.traps[4].gape = 0.0;
        self.traps[4].cup = -0.45;
        self.traps[4].upright = 1.0;
        self.traps[4].closings = 1;
        self.traps[7].state = trap::State::Reopen {
            t0: -6.0,
            from: trap::LOOSE,
        };
        self.traps[7].closings = 2;
        // a fly coming in to the right-hand trap
        let goal = 12;
        let mut fly = Bug::new(
            Kind::Fly,
            On::Air {
                p: [7.0, 6.5, -3.0],
                v: [-6.0, -1.0, 4.0],
            },
            goal,
        );
        fly.until = t;
        self.add_bug(fly);
        // ants on the sand, making for the rosettes
        for (i, &(x, z, goal)) in [(-9.0, 1.5, 15usize), (8.5, 4.0, 11), (-6.0, -2.5, 19)]
            .iter()
            .enumerate()
        {
            let mut a = Bug::new(Kind::Ant, On::Ground { x, z }, goal);
            a.heading = if x < 0.0 { 1.4 } else { -1.4 };
            a.gait = i as f32;
            self.add_bug(a);
        }
        // a beetle at the back plant's heart
        let mut beetle = Bug::new(Kind::Beetle, On::Petiole { trap: 6, u: 0.3 }, 6);
        beetle.walking = true;
        self.add_bug(beetle);
        self.bugs
            .push(Bug::new(Kind::Bee, On::Flower { a: 0.0 }, 0));
    }

    /// Keeps the patch busy: a new visitor now and then, as many as the patch holds.
    fn spawn(&mut self) {
        if self.t < self.next_spawn {
            return;
        }
        self.next_spawn = self.t + self.rng.range(3.5, 7.0);
        let walking = self
            .bugs
            .iter()
            .filter(|b| !b.gone && !b.dead && !b.husk && !b.flier())
            .count();
        let flies = self
            .bugs
            .iter()
            .filter(|b| !b.gone && b.kind == Kind::Fly)
            .count();
        let goal = (self.rng.f() * self.traps.len() as f32) as usize % self.traps.len();
        if walking < 5 {
            let r = self.rng.f();
            let kind = if r < 0.62 {
                Kind::Ant
            } else if r < 0.85 {
                Kind::Spider
            } else {
                Kind::Beetle
            };
            let left = self.rng.f() < 0.5;
            let x = if left { -12.5 } else { 12.5 };
            let z = self.rng.range(-1.0, 8.0);
            let mut b = Bug::new(kind, On::Ground { x, z }, goal);
            b.heading = if left { 1.5 } else { -1.5 };
            self.add_bug(b);
        } else if flies < 2 {
            let left = self.rng.f() < 0.5;
            let p = [
                if left { -14.0 } else { 14.0 },
                self.rng.range(4.0, 9.0),
                self.rng.range(-4.0, 6.0),
            ];
            let mut b = Bug::new(
                Kind::Fly,
                On::Air {
                    p,
                    v: [if left { 6.0 } else { -6.0 }, 0.0, 2.0],
                },
                goal,
            );
            b.until = self.t;
            self.add_bug(b);
        }
    }

    /// A new insect, in the slot of one long gone if there is one (indices stay put: a trap's prey is
    /// an index into the bugs).
    fn add_bug(&mut self, b: Bug) {
        let held = |i: usize| self.traps.iter().any(|t| t.prey == Some(i));
        match (0..self.bugs.len()).find(|&i| self.bugs[i].gone && !held(i)) {
            Some(i) => self.bugs[i] = b,
            None => self.bugs.push(b),
        }
    }

    /// A hair bent: the trap counts, and what follows follows.
    fn touched(&mut self, trap: usize, lobe: usize, hair: usize) {
        let t = self.t;
        let ev = self.traps[trap].touch(lobe, hair, t, self.on[0], self.on[1]);
        self.events(trap, &ev);
    }

    fn events(&mut self, i: usize, ev: &[Event]) {
        let pan = self.traps[i].leaf.heart[0].clamp(-8.0, 8.0) / 8.0 * 0.6
            + (self.traps[i].leaf.heading.sin() * 0.25);
        for e in ev {
            if std::env::var_os("FLYTRAP_LOG").is_some() {
                println!(
                    "t {:6.2} trap {i:2} {e:?} prey {:?}",
                    self.t,
                    self.traps[i].prey.map(|b| self.bugs[b].kind)
                );
            }
            match *e {
                Event::Touch { count } => self.pit.touch(count, pan, self.traps[i].is_open()),
                Event::Snap => {
                    let t = self.t;
                    if let Some(b) = bugs::snapped(&mut self.bugs, &self.traps, i, &mut self.rng, t)
                    {
                        self.traps[i].prey = Some(b);
                    }
                    self.pit.snap(self.traps[i].closings, pan);
                }
                Event::Seal => {
                    if let Some(b) = self.traps[i].prey {
                        if let Some(bug) = self.bugs.get_mut(b) {
                            bug.dead = true;
                        }
                    }
                    self.pit.seal(pan);
                }
                Event::Reopen { fed } => {
                    if let Some(b) = self.traps[i].prey.take() {
                        if let Some(bug) = self.bugs.get_mut(b) {
                            if fed {
                                bug.husk = true;
                                bug.caught = false;
                            } else if !bug.dead {
                                bug.caught = false;
                                bug.leaving = true;
                            }
                        }
                    }
                    self.pit.reopen(fed, pan);
                }
                Event::Spent => {
                    if let Some(b) = self.traps[i].prey.take() {
                        if let Some(bug) = self.bugs.get_mut(b) {
                            bug.gone = true;
                        }
                    }
                }
            }
        }
    }

    /// The hair nearest a screen point (points), within reach, on a trap that can still count.
    fn hair_at(&self, ctx: &Ctx, at: [f64; 2], reach: f64) -> Option<((usize, usize, usize), f32)> {
        let cam = Self::cam(ctx);
        let k = ctx.ppp as f32;
        let p = [at[0] as f32 * k, at[1] as f32 * k];
        let mut best: Option<((usize, usize, usize), f32, f32)> = None;
        for (i, tr) in self.traps.iter().enumerate() {
            if !(tr.is_open() || tr.is_loose()) || tr.grown < 0.9 {
                continue;
            }
            let fr = tr.frame();
            for lobe in 0..2 {
                for (h, hp) in trap::HAIRS.iter().enumerate() {
                    let (w, n) = tr.lobe_point(&fr, lobe, hp[0], hp[1]);
                    // the lens must see the hair's face (inside an open trap)
                    if tr.is_open() && scene::dot(n, scene::sub(cam.eye, w)) < 0.0 {
                        continue;
                    }
                    let Some(s) = cam.project(w) else { continue };
                    let d = ((s[0] - p[0]).powi(2) + (s[1] - p[1]).powi(2)).sqrt();
                    if d < reach as f32 * k && best.is_none_or(|b| d < b.1) {
                        best = Some(((i, lobe, h), d, s[2]));
                    }
                }
            }
        }
        best.map(|b| (b.0, b.2))
    }

    /// A finger came down off any trap: insects near it run, flies take off.
    fn scatter(&mut self, ctx: &Ctx, at: [f64; 2]) -> bool {
        let k = ctx.ppp as f32;
        let p = [at[0] as f32 * k, at[1] as f32 * k];
        let t = self.t;
        let mut any = false;
        for i in 0..self.bugs.len() {
            let (w, _, _) = self.bugs[i].place(&self.traps, t);
            let Some(s) = self.screen(ctx, w) else {
                continue;
            };
            let d = ((s[0] - p[0]).powi(2) + (s[1] - p[1]).powi(2)).sqrt();
            let b = &mut self.bugs[i];
            if d < 110.0 * k && !b.caught && !b.dead && !b.husk {
                any = true;
                if b.flier() && !matches!(b.on, On::Air { .. }) {
                    b.leaving = true;
                    b.on = On::Air {
                        p: w,
                        v: [self.rng.range(-6.0, 6.0), 8.0, -2.0],
                    };
                } else {
                    b.heading = (s[0] - p[0]).atan2(p[1] - s[1]);
                    b.speed *= 1.6;
                    b.walking = true;
                    b.until = t + 1.5;
                }
            }
        }
        any
    }
}

impl Toy for Flytrap {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let seed = std::env::var("FLYTRAP_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x0f17_7a95u32);
        let film = Film::later(&ctx.gpu, [ctx.width, ctx.height]);
        let size = [ctx.width as f32, ctx.height as f32, ctx.ppp as f32];
        Ok(Flytrap::build(seed, Some(film), size, ctx.reduce_motion))
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.last_size = Some([ctx.width as f32, ctx.height as f32, ctx.ppp as f32]);
        if let Some(f) = self.film.as_mut().and_then(Later::get_mut) {
            f.resize(&ctx.gpu, [ctx.width, ctx.height]);
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.finger.is_some() {
                    return;
                }
                let at = [e.x, e.y];
                let mut depth = scene::FOCUS_CM;
                let mut last = None;
                if let Some((h, d)) = self.hair_at(ctx, at, REACH_PT) {
                    self.touched(h.0, h.1, h.2);
                    depth = d - 0.3;
                    last = Some(h);
                    ctx.feel(toy_kit::Haptic::Tick);
                } else {
                    self.scatter(ctx, at);
                    self.pit.miss(((e.x / ctx.points()[0]) as f32 - 0.5) * 1.2);
                    // the probe dents the sand
                    let cam = Self::cam(ctx);
                    let k = ctx.ppp as f32;
                    let ray = cam.ray([at[0] as f32 * k, at[1] as f32 * k]);
                    if ray[1] < -0.01 {
                        let g = scene::madd(cam.eye, ray, -cam.eye[1] / ray[1]);
                        depth = scene::dot(scene::sub(g, cam.eye), cam.fwd);
                        self.pokes.push((g, self.t));
                        if self.pokes.len() > 12 {
                            self.pokes.remove(0);
                        }
                    }
                }
                self.finger = Some((e.id, at, last, depth));
            }
            Phase::Move => {
                let Some((id, _, last, depth)) = self.finger else {
                    return;
                };
                if id != e.id {
                    return;
                }
                let at = [e.x, e.y];
                let now = self.hair_at(ctx, at, REACH_PT * 0.5).map(|h| h.0);
                if let Some(h) = now.filter(|_| now != last) {
                    self.touched(h.0, h.1, h.2);
                    ctx.feel(toy_kit::Haptic::Tick);
                }
                self.finger = Some((
                    id,
                    at,
                    now.or(if now.is_none() { None } else { last }),
                    depth,
                ));
            }
            Phase::Up | Phase::Cancel => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        self.sim((dt as f32).min(0.1));
        // the sound hears the patch: the flies in the air and how near any trap is to snapping
        let cam = Self::cam(ctx);
        let flies: Vec<(f32, f32)> = self
            .bugs
            .iter()
            .filter(|b| !b.gone && b.kind == Kind::Fly && b.flying())
            .filter_map(|b| {
                let (p, _, _) = b.place(&self.traps, self.t);
                let s = cam.project(p)?;
                Some((
                    (s[0] / ctx.width as f32 - 0.5) * 2.0,
                    (20.0 / s[2]).min(1.5),
                ))
            })
            .collect();
        let tension = self
            .traps
            .iter()
            .filter(|t| t.is_open())
            .map(|t| t.ca)
            .fold(0.0f32, f32::max);
        self.pit.set(&flies, tension, self.t);
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.film.as_mut().is_none_or(Later::ready)
    }
    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let Some(reel) = self.film.as_mut() else {
            return;
        };
        reel.wait();
        let film = reel.get_mut().expect("the film, made by wait");
        if film.size != [ctx.width, ctx.height] {
            film.resize(&ctx.gpu, [ctx.width, ctx.height]);
        }
        let d = (self.t as f64 * render::FPS).floor() as i64;
        if film.drawn != Some(d) {
            let cam = Self::cam(ctx);
            let mut m = Mesh::reuse(cam, std::mem::take(&mut self.verts));
            let t = self.t;
            let wind = if self.soft {
                0.0
            } else {
                0.6 + 0.4 * (t * 0.13).sin()
            };
            self.plants.draw(&mut m, t, wind);
            draw::flowers(&mut m, t, wind);
            for tr in &self.traps {
                draw::petiole(&mut m, tr);
                draw::trap(&mut m, tr);
            }
            for b in &self.bugs {
                draw::bug(&mut m, b, &self.traps, t);
            }
            for &(g, at) in &self.pokes {
                draw::dimple(&mut m, g, t - at);
            }
            if let Some((_, at, _, depth)) = self.finger {
                let k = ctx.ppp as f32;
                draw::probe(
                    &mut m,
                    [at[0] as f32 * k, at[1] as f32 * k],
                    depth,
                    ctx.width as f32,
                    ctx.height as f32,
                );
            }
            let u = film_uniform(film, &cam, d, t, ctx, self.soft);
            if std::env::var_os("FLYTRAP_LOG").is_some() && d % 32 == 0 {
                println!("drawing {d}: {} vertices", m.v.len());
            }
            film.make(&ctx.gpu, &u, &m.v);
            film.drawn = Some(d);
            self.verts = m.v;
        }
        film.show(&ctx.gpu, out);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.soft = ctx.reduce_motion;
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(self.pit.synth())
    }

    fn demo(&self, ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        // two taps on the hero trap's hairs, a second apart
        let cam = Self::cam(ctx);
        let tr = &self.traps[0];
        let fr = tr.frame();
        let k = ctx.ppp;
        let at = |lobe, h: usize| {
            let hp = trap::HAIRS[h];
            let (w, _) = tr.lobe_point(&fr, lobe, hp[0], hp[1]);
            let s =
                cam.project(w)
                    .unwrap_or([0.5 * ctx.width as f32, 0.55 * ctx.height as f32, 0.0]);
            [s[0] as f64 / k, s[1] as f64 / k]
        };
        Some(toy_kit::info::Demo::new(
            "Touch a trap's hairs: it counts to two.",
            vec![
                toy_kit::info::Stroke::tap(0.6, at(1, 2)),
                toy_kit::info::Stroke::tap(1.8, at(0, 1)),
            ],
        ))
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(toy_kit::info::Style {
            name: "a time-lapse nature film, stencil-coloured",
            maker: "F. Percy Smith, with Pathé's stencil colouring",
            place: "London and Paris",
            year: 1910,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "The Birth of a Flower",
                "F. Percy Smith for Kineto, London, 1910",
                "A plant photographed a frame at a time over days, then shown at speed: time-lapse.",
            )
            .see("Read the BFI's natural history films", "https://www.bfi.org.uk/lists/10-great-natural-history-films"),
            Exhibit::look(
                "Pathécolor stencil colour",
                "Pathé Frères, Vincennes, from 1905",
                "Each colour cut by hand, frame by frame, into a stencil print, and the dye brushed through it onto the film.",
            )
            .see("See stencil-coloured frames", "https://filmcolors.org/timeline-entry/1218/"),
            Exhibit::sound(
                "The photoplayer",
                "American picture palaces, about 1910 to 1928",
                "A piano with a rack of drums, bells and whistles, its effects pulled by cords as the film ran.",
            )
            .see("Read about the photoplayer", "https://en.wikipedia.org/wiki/Photoplayer"),
            Exhibit::real(
                "The flytrap counts",
                "Böhm and others, Current Biology, 2016",
                "Two touches of the trigger hairs close the trap; more touches set the digestion going.",
            )
            .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4751343/"),
            Exhibit::place(
                "Green Swamp Preserve, North Carolina",
                "The Nature Conservancy, Brunswick County",
                "One of the few places they still grow wild: nowhere but within about 120 km of Wilmington.",
            )
            .see("Visit the Green Swamp Preserve", "https://www.nature.org/en-us/get-involved/how-to-help/places-we-protect/green-swamp-preserve/"),
        ]
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "Wild Venus flytraps grow only near Wilmington, North Carolina.",
            "A trap counts touches on its trigger hairs: two within 30 seconds snap it shut.",
            "Small prey slips out between the teeth; a struggling one keeps touching, and at five touches the trap seals.",
            "Touch the hairs: the gold along its teeth is the count.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        // the hairs of the front traps, by trap and lobe and hair, and a bare patch of sand
        let mut v = Vec::new();
        if let Some(ctx_size) = self.last_size {
            let cam = Cam::new(ctx_size[0], ctx_size[1]);
            let k = ctx_size[2] as f64;
            for &i in &[0usize, 12, 15, 19] {
                let tr = &self.traps[i];
                let fr = tr.frame();
                for lobe in 0..2 {
                    for (h, hp) in trap::HAIRS.iter().enumerate() {
                        let (w, _) = tr.lobe_point(&fr, lobe, hp[0], hp[1]);
                        if let Some(s) = cam.project(w) {
                            v.push((
                                format!("hair-{i}-{lobe}-{h}"),
                                [s[0] as f64 / k, s[1] as f64 / k],
                            ));
                        }
                    }
                }
            }
            v.push((
                "sand".into(),
                [0.75 * ctx_size[0] as f64 / k, 0.9 * ctx_size[1] as f64 / k],
            ));
        }
        v
    }
}

/// The film's uniform for drawing `d`: the camera, then the frame's flicker and weave and each stencil's
/// register, which drift slowly and jump a little every frame, and each dye's density this frame.
fn film_uniform(film: &Film, cam: &Cam, d: i64, t: f32, ctx: &Ctx, soft: bool) -> render::U {
    let mut u = film.uniform(cam);
    let h = |k: u32| scene::hash((d as u32).wrapping_mul(2_654_435_761) ^ k.wrapping_mul(0x9e37));
    let jitter = if soft { 0.0 } else { 1.0 };
    let df = d as f32;
    u.eye[3] = t;
    u.film = [
        if soft { 0.0 } else { (d % 100_000) as f32 },
        1.0 + jitter * 0.07 * (h(1) - 0.5) * 2.0,
        jitter * (0.6 * (df * 0.37).sin() + 0.8 * (h(2) - 0.5)),
        jitter * (0.9 * (df * 0.23).sin() + 1.2 * (h(3) - 0.5)),
    ];
    // each stencil's own error: a set offset, a slow drift as the band stretched, a jump each frame
    let base: [[f32; 2]; 6] = [
        [1.6, -1.1],
        [-1.3, 1.4],
        [0.8, 1.8],
        [-1.8, -0.6],
        [1.2, 0.9],
        [-0.9, -1.5],
    ];
    let mut reg = [[0.0f32; 2]; 6];
    for (k, r) in reg.iter_mut().enumerate() {
        let kf = k as f32;
        r[0] = base[k][0]
            + jitter * (0.9 * (t * 0.31 + kf * 1.7).sin() + 0.8 * (h(10 + k as u32) - 0.5));
        r[1] = base[k][1]
            + jitter * (0.9 * (t * 0.27 + kf * 2.3).cos() + 0.8 * (h(20 + k as u32) - 0.5));
    }
    u.reg = [
        [reg[0][0], reg[0][1], reg[1][0], reg[1][1]],
        [reg[2][0], reg[2][1], reg[3][0], reg[3][1]],
        [reg[4][0], reg[4][1], reg[5][0], reg[5][1]],
    ];
    let w = |k: u32, base: f32| base * (0.93 + jitter * 0.12 * h(30 + k));
    u.dens = [w(0, 0.85), w(1, 0.72), w(2, 0.62), w(3, 0.82)];
    let srgb = if ctx.gpu.format.is_srgb() { 1.0 } else { 0.0 };
    u.dens2 = [w(4, 0.8), w(5, 0.95), srgb, scene::FOCUS_CM];
    u.misc = [ctx.ppp as f32, if soft { 1.0 } else { 0.0 }, 0.0, 0.0];
    u
}

toy_kit::ios_shell!(Flytrap);

#[cfg(test)]
mod cost {
    use super::*;

    /// The CPU's share of a drawing: the patch's mesh built for a phone-sized frame. `cargo test --release -p
    /// flytrap --lib mesh_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn mesh_cost() {
        let traps: Vec<Trap> = scene::leaves().into_iter().map(Trap::new).collect();
        let plants = draw::Plants::new();
        let cam = Cam::new(1179.0, 2556.0);
        let t0 = std::time::Instant::now();
        let mut n = 0;
        for i in 0..50 {
            let mut m = Mesh::new(cam);
            plants.draw(&mut m, i as f32 * 0.06, 0.8);
            draw::flowers(&mut m, 0.0, 0.8);
            for tr in &traps {
                draw::petiole(&mut m, tr);
                draw::trap(&mut m, tr);
            }
            n = m.v.len();
        }
        println!(
            "{} vertices, {:.2} ms a drawing",
            n,
            t0.elapsed().as_secs_f64() * 1000.0 / 50.0
        );
    }
}

#[cfg(test)]
mod long_run {
    use super::*;

    /// Half an hour of the patch at a coarse step, insects coming and going: every trap's prey is always
    /// a live, caught insect (the bugs' slots are reused, never removed, so the indices hold), and the
    /// slots stay few.
    #[test]
    fn prey_stays_valid_for_half_an_hour() {
        for seed in [1u32, 2, 3] {
            let mut toy = Flytrap::build(seed, None, [1170.0, 2532.0, 3.0], false);
            for step in 0..(30 * 60 * 10) {
                toy.sim(0.1);
                for (i, tr) in toy.traps.iter().enumerate() {
                    if let Some(b) = tr.prey {
                        let bug = toy.bugs.get(b).unwrap_or_else(|| {
                            panic!("seed {seed} step {step}: trap {i}'s prey {b} out of range")
                        });
                        assert!(
                            bug.caught && !bug.gone,
                            "seed {seed} step {step}: trap {i}'s prey {b} isn't a caught insect: caught {} gone {} husk {} dead {} trap {:?}",
                            bug.caught, bug.gone, bug.husk, bug.dead, tr.state
                        );
                    }
                }
            }
            assert!(
                toy.bugs.len() < 64,
                "seed {seed}: {} bug slots",
                toy.bugs.len()
            );
        }
    }
}
