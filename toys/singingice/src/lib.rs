//! Singing Ice (a working title): the black ice of Lake Baikal off Listvyanka in March, a metre thick and
//! clear to the depths, with the methane bubbles frozen in it in white stacks. Thick floating ice is a
//! plate for bending waves, and in it high notes outrun low ones (`wave`): a knock far off arrives as a
//! falling "pew", a crack running across the lake as a long whistle falling to a boom. The cold draws the
//! sheet tight until it cracks; the warmth swells it against the pressure ridge, which heaves.
//!
//! Photographed as Étienne-Jules Marey photographed movement at the Station Physiologique in Paris in the
//! 1880s: one fixed plate in the camera, a slotted disc turning before it, an exposure every tenth of a
//! second, white subjects on a dark field, so what moves leaves a row of images and what stands still
//! burns in (`plate`, `shot`). The black ice is the dark field. A tap throws a white stone that skips and
//! slides away, singing at each touch; a finger held is you, standing (dressed as Marey's walkers were,
//! `figure`), and the strained ice lets go under you.

pub mod crack;
pub mod figure;
pub mod lake;
pub mod phono;
pub mod plate;
pub mod ridge;
pub mod shot;
pub mod snow;
pub mod sound;
pub mod stone;
pub mod wave;

use crack::Crack;
use figure::Figure;
use lake::{Lake, Rng, View};
use plate::Plate;
use ridge::Ridge;
use shot::{Mark, Shot};
use snow::Snow;
use sound::{Ears, Hit, Kind};
use stone::Stone;
use toy_kit::{Ctx, Phase, PointerEvent, Toy};

/// A finger on the glass: its id, where it went down, when, where it is now, and whether it has become a
/// hold or a drag (no longer a tap).
type Finger = (u64, [f64; 2], f64, [f64; 2], bool);

/// The opening walker's path (m out on the ice) and how many exposures of it, and of the opening stone, the
/// first plate already holds.
const WALK_Z: f32 = 5.6;
const WALKED: u32 = 16;
const STONE_Z: f32 = 5.5;
const FLOWN: u32 = 6;

/// How many exposures of the still scene the first plate has had before the reader arrives.
const PRIMED: u32 = 40;

/// The disc's exposures: one every tenth of a second.
const EVERY_S: f64 = 0.1;
/// A plate holds this many exposures before it is changed (the dark field's fog builds up after a few
/// hundred, as Marey found).
const PLATE_FULL: u32 = 200;
/// A tap changes a plate already this full first, so the throw has a clean plate.
const PLATE_TAP: u32 = 120;
/// How long the dark slide takes to come down (s).
const SLIDE_S: f64 = 0.22;
/// A touch's fresh plate: how long what crossed the old one takes to fade, and how much of it is left
/// (the still lake stays).
const FADE_S: f64 = 0.3;
const FADE_LEFT: f32 = 0.04;
/// How long you must stand still before the strained ice lets go under you (s).
const LOAD_S: f32 = 1.8;
/// A finger held this long, or moved farther than `TAP_PT`, is you standing or walking (a touch throws as
/// it goes down).
const TAP_S: f64 = 0.3;
const TAP_PT: f64 = 14.0;
/// Most marks kept waiting for the plate (a headless run draws seldom; on a phone the plate takes them
/// every frame). The still scene is laid down once for many exposures, so this is seldom reached.
const MOST_MARKS: usize = 200_000;
/// The most cracks kept running and drawn at once: the oldest go first.
const MOST_CRACKS: usize = 8;
/// Exposures of the still scene kept waiting before they are laid down together.
const MOST_WAITING: usize = 64;

pub const RULES: [&str; 3] = [
    "High notes outrun low",
    "Cold cracks the ice",
    "Warmth heaves the ridge",
];

/// Where it is on Terra's globe (longitude, latitude): the ice off Listvyanka, at the Angara's source.
pub const PLACE: (f64, f64) = (104.90, 51.85);

pub struct SingingIce {
    view: View,
    lake: Lake,
    ridge: Ridge,
    cracks: Vec<Crack>,
    stones: Vec<Stone>,
    figure: Figure,
    snow: Snow,
    plate: Plate,
    marks: Vec<Mark>,
    /// the exposures (time, weight) the still scene has not yet been laid down for, and the time of the
    /// last one it was
    waiting: Vec<(f64, f32)>,
    waited: f64,
    exposures: u32,
    next_exposure: f64,
    last_exposure: f64,
    plate_no: u32,
    slide: Option<f64>,
    /// a touch's fresh plate coming: since when, and the stone it throws (from, to); and when the old
    /// plate was last dimmed
    fading: Option<(f64, [f32; 2], [f32; 2])>,
    dimmed: f64,
    t: f64,
    rng: Rng,
    hits: Vec<Hit>,
    ears: Ears,
    on: [bool; 3],
    /// the finger: its id, where it went down (pt), when, where it is now (pt), whether it became a hold
    finger: Option<Finger>,
    /// when you let go (the figure leaves a moment after)
    left_at: Option<f64>,
    next_crack: f64,
    next_shove: f64,
    next_far: f64,
    creak: f32,
    opening: u32,
    /// the opening's walker is crossing the plate (not yet you)
    passing: bool,
}

impl SingingIce {
    fn make_view(ctx: &Ctx) -> View {
        View::new(ctx.width, ctx.height, ctx.ppp)
    }

    /// The ice under a point (pt) on the screen; above the horizon, far out that way.
    fn ice_at(&self, pt: [f64; 2]) -> [f32; 2] {
        let px = [pt[0] as f32 * self.view.ppp, pt[1] as f32 * self.view.ppp];
        self.view.ground(px).unwrap_or_else(|| {
            let dx = (px[0] - self.view.cx) / self.view.f;
            [dx * 400.0, 400.0]
        })
    }

    /// How far out to the side (m) the picture reaches at distance `z` on the ice.
    fn edge(&self, z: f32) -> f32 {
        let v = &self.view;
        let mut lo = 0.0f32;
        let mut hi = 4.0 * z + 20.0;
        // the screen's edge at that depth: find x where the ice point (x, z) projects to the edge
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            match v.project([mid, 0.0, z]) {
                Some((p, _)) if p[0] < v.w => lo = mid,
                _ => hi = mid,
            }
        }
        lo
    }

    /// One opening of the disc: everything lit is laid on the plate once more.
    fn expose(&mut self) {
        let w = if self.exposures % 5 == 4 { 1.6 } else { 1.0 };
        let mut scratch = Vec::new();
        let marks = if self.marks.len() < MOST_MARKS {
            &mut self.marks
        } else {
            &mut scratch
        };
        let mut s = Shot { marks, w };
        let v = self.view;
        self.lake.needle(&mut s, &v, self.t);
        self.snow.expose(&mut s, &v);
        for c in &self.cracks {
            c.expose(&mut s, &v, self.last_exposure);
        }
        for st in &self.stones {
            st.expose(&mut s, &v);
        }
        self.figure.expose(&mut s, &v);
        self.waiting.push((self.t, w));
        if self.waiting.len() >= MOST_WAITING {
            self.lay_still();
        }
        self.exposures += 1;
        self.last_exposure = self.t;
        self.ears.tick();
    }

    /// The still scene and the cracks' open stretches for the exposures waiting, laid down at once with
    /// their summed weight (the plate adds light, so one mark of weight 3 is three exposures of it).
    fn lay_still(&mut self) {
        if self.waiting.is_empty() {
            return;
        }
        let v = self.view;
        let sum: f32 = self.waiting.iter().map(|e| e.1).sum();
        let mut scratch = Vec::new();
        let marks = if self.marks.len() < MOST_MARKS {
            &mut self.marks
        } else {
            &mut scratch
        };
        let mut s = Shot { marks, w: sum };
        self.lake.expose_still(&mut s, &v);
        self.ridge.expose(&mut s, &v);
        s.w = 1.0;
        for c in &self.cracks {
            c.expose_open(&mut s, &v, &self.waiting, self.waited);
        }
        self.waited = self.waiting.last().map(|e| e.0).unwrap_or(self.waited);
        self.waiting.clear();
    }

    /// The plate as the reader finds it: the shutter already open for a few seconds on the still scene, so
    /// the first frame is the ice and the far shore, not black glass.
    fn prime(&mut self) {
        let v = self.view;
        for k in 0..PRIMED {
            let w = if k % 5 == 4 { 1.6 } else { 1.0 };
            let mut s = Shot {
                marks: &mut self.marks,
                w,
            };
            let t = -EVERY_S * (PRIMED - k) as f64;
            self.lake.needle(&mut s, &v, t);
            self.waiting.push((t, w));
            if self.opening == 0 {
                // first sight only: Marey's walker already crossing the near ice, a stone already
                // skipping in close, each laid down at every opening of the disc
                let left = PRIMED - k;
                if left <= WALKED {
                    for _ in 0..4 {
                        self.figure.step(EVERY_S as f32 / 4.0);
                    }
                    self.figure.expose(&mut s, &v);
                }
                if left <= FLOWN {
                    let mut heard = Vec::new();
                    for st in self.stones.iter_mut() {
                        for _ in 0..8 {
                            st.step(EVERY_S as f32 / 8.0, &mut heard);
                        }
                        st.expose(&mut s, &v);
                    }
                }
            }
        }
        self.exposures = PRIMED;
        self.opening = self.opening.max(1);
    }

    /// First sight: Marey's subject walking across the near ice from the left, and a stone thrown in close.
    fn open_scene(&mut self) {
        let e = self.edge(WALK_Z);
        self.figure.here = true;
        self.figure.face = 0.0;
        self.figure.at = [-e - 0.4, WALK_Z];
        self.figure.to = [e + 1.5, WALK_Z];
        self.passing = true;
        // from beside the camera, out away from it: it skips off into the distance, staying in the picture
        self.stones
            .push(Stone::from_to([-1.2, 1.3, 1.5], [0.2, STONE_Z]));
    }

    /// Starts changing the plate (the dark slide comes down; then a fresh plate).
    fn change_plate(&mut self) {
        if self.slide.is_none() {
            self.slide = Some(self.t);
            self.ears.slide();
        }
    }

    /// A fresh plate in the camera's back now, laid at once with the still lake.
    fn fresh_plate(&mut self) {
        self.slide = None;
        self.marks.clear();
        self.waiting.clear();
        self.waited = self.t;
        self.plate.fresh = true;
        self.exposures = 0;
        self.plate_no += 1;
        self.next_exposure = self.t;
        // the still ice and the far shore laid at once as the few seconds' exposures they would
        // have had (the slide is drawn while the lens stays open on the field), so the fresh plate
        // is the lake, clear of what crossed it before
        let w = PRIMED as f32 * 1.12;
        self.waiting.push((self.t, w));
        self.lay_still();
        self.exposures = PRIMED;
    }

    fn camera(&mut self) {
        self.faded();
        if let Some(t0) = self.slide {
            if self.t - t0 >= SLIDE_S {
                self.fresh_plate();
            }
            return;
        }
        let mut n = 0;
        while self.t >= self.next_exposure && n < 4 {
            self.expose();
            self.next_exposure += EVERY_S;
            n += 1;
        }
        if self.t > self.next_exposure + 1.0 {
            self.next_exposure = self.t;
        }
        if self.exposures >= PLATE_FULL {
            self.change_plate();
        }
    }

    fn crack_at(&mut self, at: [f32; 2], loud: f32, len: f32) {
        let dir = self.rng.range(0.0, std::f32::consts::TAU);
        let speed = self.rng.range(110.0, 190.0);
        let seed = (self.rng.f() * 1e6) as u32;
        self.hits
            .push(Hit::at([at[0], 0.0, at[1]], loud, Kind::Break));
        self.cracks
            .push(Crack::new(at, dir, len, speed, loud * 0.7, seed, self.t));
        // a stand's star and its long crack come in a pair: keep the newest few, however many come
        while self.cracks.len() > MOST_CRACKS {
            self.cracks.remove(0);
        }
    }

    /// The lake left to itself: cracks as the cold draws it tight, shoves at the ridge, the far ice talking.
    fn weather(&mut self) {
        if self.t >= self.next_crack {
            self.next_crack = self.t + self.rng.range(14.0, 24.0) as f64;
            if self.on[1] {
                let z = 25.0 + 260.0 * self.rng.f().powi(2);
                let x = self.rng.range(-0.2, 0.2) * z;
                let len = self.rng.range(500.0, 1400.0);
                let loud = self.rng.range(0.55, 0.9);
                self.crack_at([x, z], loud, len);
            }
        }
        if self.t >= self.next_shove {
            self.next_shove = self.t + self.rng.range(12.0, 22.0) as f64;
            if self.on[2] {
                self.ridge.shove();
            }
        }
        if self.t >= self.next_far {
            self.next_far = self.t + self.rng.range(6.0, 14.0) as f64;
            if self.on[1] {
                let x = self.rng.range(300.0, 3500.0);
                let amp = self.rng.range(0.15, 0.4);
                self.hits.push(Hit {
                    x,
                    amp,
                    kind: Kind::Far,
                });
            }
        }
        // first sight: then a crack across the view
        if self.opening == 1 && self.t > 0.7 {
            self.opening = 2;
            if self.on[1] {
                self.crack_at([2.0, 48.0], 0.85, 1100.0);
            }
        }
    }

    /// The finger held still: you stand and load the ice; it creaks, and if the cold has it tight, it goes.
    fn stand(&mut self, ctx: &mut Ctx, dt: f32) {
        if let Some(t0) = self.left_at {
            if self.t - t0 > 1.2 {
                self.figure.here = false;
                self.left_at = None;
            }
        }
        if self.passing {
            // the opening's walker goes on out of the picture
            if self.figure.at[0] >= self.figure.to[0] - 0.3 {
                self.figure.here = false;
                self.passing = false;
            }
            return;
        }
        if !self.figure.here || self.left_at.is_some() {
            return;
        }
        let st = self.figure.still;
        if st > 0.3 {
            self.creak -= dt;
            if self.creak <= 0.0 {
                self.creak = (0.45 - 0.2 * st).max(0.08);
                let at = self.figure.at;
                let d = self.rng.range(0.5, 4.0);
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let p = [at[0] + d * a.cos(), 0.0, at[1] + d * a.sin()];
                self.hits
                    .push(Hit::at(p, 0.2 + 0.1 * st.min(2.0), Kind::Creak));
            }
        }
        if st >= LOAD_S && self.on[1] {
            let at = self.figure.at;
            // under a point the ice breaks first in a star, then one crack runs off across the lake
            let seed = (self.rng.f() * 1e6) as u32;
            let n = 4 + (self.rng.f() * 3.0) as usize;
            self.cracks.push(Crack::star(at, n, 7.0, 0.6, seed, self.t));
            self.crack_at(at, 1.0, 900.0);
            self.figure.still = -2.5;
            ctx.feel(toy_kit::Haptic::Thud);
        }
    }

    fn throw(&mut self, ctx: &mut Ctx, pt: [f64; 2]) {
        let to = self.ice_at(pt);
        self.stones.retain(|s| !s.done);
        if self.stones.len() >= 5 {
            self.stones.remove(0);
        }
        // from you: where you stand on the ice, or else just under the camera, at the picture's foot
        let from = if self.figure.here && !self.passing {
            self.figure.at
        } else {
            let foot = self.ice_at([
                0.5 * pt[0] + 0.25 * self.view.w as f64 / self.view.ppp as f64,
                self.view.hgt as f64 / self.view.ppp as f64,
            ]);
            [foot[0], foot[1] + 1.5]
        };
        // a full plate, or the opening's (the walker's crossing would hide your stone): what is on it fades
        // as a fresh one is loaded, as Marey loaded a fresh plate for each subject, and your stone goes
        // onto the fresh one
        ctx.haptic();
        if self.fading.is_none() && (self.exposures > PLATE_TAP || self.plate_no == 0) {
            self.ears.slide();
            self.fading = Some((self.t, from, to));
            self.dimmed = self.t;
            return;
        }
        if self.fading.is_none() {
            self.stones.push(Stone::skimmed(from, to));
            self.ears.throw();
        }
    }

    /// The fade to a touch's fresh plate, when it is over: the still lake laid on it, and the stone thrown.
    fn faded(&mut self) {
        let Some((_, from, to)) = self.fading.filter(|f| self.t - f.0 >= FADE_S) else {
            return;
        };
        self.fading = None;
        self.plate_no += 1;
        self.exposures = PRIMED;
        self.stones.retain(|s| !s.done);
        if self.stones.len() >= 5 {
            self.stones.remove(0);
        }
        self.stones.push(Stone::skimmed(from, to));
        self.ears.throw();
    }
}

impl Toy for SingingIce {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let seed = 0xba1_ca1u32;
        let view = SingingIce::make_view(ctx);
        let mut toy = SingingIce {
            view,
            lake: Lake::new(seed),
            ridge: Ridge::new(seed ^ 0x7070),
            cracks: Vec::new(),
            stones: Vec::new(),
            figure: Figure::new(),
            snow: Snow::new(seed ^ 0x5e0),
            plate: Plate::new(&ctx.gpu, [ctx.width, ctx.height]),
            marks: Vec::new(),
            waiting: Vec::with_capacity(MOST_WAITING + 1),
            waited: f64::NEG_INFINITY,
            exposures: 0,
            next_exposure: 0.0,
            last_exposure: 0.0,
            plate_no: 0,
            slide: None,
            fading: None,
            dimmed: 0.0,
            t: 0.0,
            rng: Rng(seed ^ 0x5151_5151),
            hits: Vec::new(),
            ears: Ears::new(),
            on: [true; 3],
            finger: None,
            left_at: None,
            next_crack: 11.0,
            next_shove: 5.0,
            next_far: 2.5,
            creak: 0.0,
            opening: 0,
            passing: false,
        };
        toy.open_scene();
        toy.prime();
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = SingingIce::make_view(ctx);
        self.plate.resize(&ctx.gpu, [ctx.width, ctx.height]);
        self.marks.clear();
        self.waiting.clear();
        self.plate.fresh = true;
        self.prime();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let at = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some((e.id, at, self.t, at, false));
                    // a touch throws at once: the stone is in the picture on the next exposure
                    self.throw(ctx, at);
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.0 == e.id) {
                    f.3 = at;
                    let moved = ((at[0] - f.1[0]).powi(2) + (at[1] - f.1[1]).powi(2)).sqrt();
                    if moved > TAP_PT {
                        f.4 = true;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(f) = self.finger.filter(|f| f.0 == e.id) {
                    self.finger = None;
                    if f.4 && self.figure.here {
                        self.left_at = Some(self.t);
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        let dtf = dt as f32;
        // a finger held past a tap's length is you, standing; moved, you walk after it
        if let Some(f) = self.finger.as_mut() {
            if self.t - f.2 >= TAP_S {
                f.4 = true;
            }
            if f.4 {
                let first = !self.figure.here || self.left_at.is_some() || self.passing;
                let pt = f.3;
                self.passing = false;
                let to = self.ice_at(pt);
                let to = [to[0].clamp(-60.0, 60.0), to[1].clamp(3.5, 120.0)];
                if first {
                    self.left_at = None;
                    self.figure.here = false;
                    self.figure.stand(to);
                    ctx.haptic();
                } else {
                    self.figure.to = to;
                }
            }
        }
        let n = 4;
        for _ in 0..n {
            for s in self.stones.iter_mut() {
                s.step(dtf / n as f32, &mut self.hits);
            }
        }
        for c in self.cracks.iter_mut() {
            c.step(dtf, self.t, &mut self.hits);
        }
        self.ridge.step(dtf, &mut self.hits);
        self.figure.step(dtf);
        self.snow.step(dtf);
        self.stand(ctx, dtf);
        self.weather();
        self.camera();
        self.ears.hear(&mut self.hits);
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        self.lay_still();
        self.plate.resize(&ctx.gpu, [ctx.width, ctx.height]);
        let slide = self
            .slide
            .map(|t0| (((self.t - t0) / SLIDE_S) as f32).clamp(0.001, 1.0))
            .unwrap_or(0.0);
        let hz = self.view.horizon();
        // what the old plate holds fading toward black over FADE_S, a little each frame
        let dim = if self.fading.is_some() {
            let dt = (self.t - self.dimmed).max(0.0) as f32;
            self.dimmed = self.t;
            let d = 1.0 - FADE_LEFT.powf(dt / FADE_S as f32);
            // the still lake laid again as much as it was dimmed, so it stays while what crossed it fades
            self.waiting.push((self.t, d * PRIMED as f32 * 1.12));
            self.lay_still();
            d
        } else {
            0.0
        };
        self.plate.draw(
            &ctx.gpu,
            out,
            &mut self.marks,
            dim,
            self.exposures,
            self.plate_no.wrapping_mul(7919).wrapping_add(13),
            slide,
            hz,
            self.view.ppp,
        );
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(self.ears.synth())
    }

    fn demo(&self, ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        let [w, h] = ctx.points();
        Some(toy_kit::info::Demo::new(
            "Baikal's black ice sings. Tap to skim a stone.",
            vec![
                toy_kit::info::Stroke::tap(0.4, [0.55 * w, 0.42 * h]),
                toy_kit::info::Stroke::tap(2.4, [0.4 * w, 0.3 * h]),
                toy_kit::info::Stroke::hold(4.4, 2.6, [0.62 * w, 0.62 * h]),
            ],
        ))
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(toy_kit::info::Style {
            name: "chronophotography on a fixed plate",
            maker: "Étienne-Jules Marey",
            place: "Station Physiologique, Paris",
            year: 1882,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look("[Bird in Flight]", "Étienne-Jules Marey, Paris, 1886", "A slotted disc turned before the lens, laying many exposures on one glass plate: one bird became a fan of birds on black.")
                .see("See the plate at the Met", "https://www.metmuseum.org/art/collection/search/286544"),
            Exhibit::sound("The tinfoil phonograph", "Thomas Edison, Menlo Park, 1877", "A stylus dented tinfoil on a hand-cranked cylinder. Played back, the dents gave the voice again, thin and hissing.")
                .see("See it at the Smithsonian", "https://amhistory.si.edu/documentsgallery/exhibitions/hear-my-voice/4.html"),
            Exhibit::real("Ice that sings", "Frozen lakes, recorded by UiT The Arctic University of Norway", "In floating ice, high notes outrun low ones, so a far knock arrives as a falling whistle.")
                .see("Hear the recordings at DataverseNO", "https://doi.org/10.18710/C2ONEX"),
            Exhibit::place("Lake Baikal", "Siberia; the ice holds from February to April", "Go on a cold night. The clearest lake ice on Earth, black and a metre thick, cracks and booms around you.")
                .see("Visit Baikal's protected areas", "https://zapovednoe-podlemorye.ru/"),
        ]
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "Lake Baikal's ice is a metre thick and clear, and it floats like a plate.",
            "What does a far knock sound like? A falling \u{201c}pew\u{201d}. High notes travel through it faster than low ones.",
            "Cold cracks it; warmth heaves the ridges. The rules are above.",
            "A touch skims a stone. Keep holding to stand there; stand still and the ice cracks under you.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        if i == 0 {
            self.ears.disperse(on);
        }
    }
}

toy_kit::ios_shell!(SingingIce);
