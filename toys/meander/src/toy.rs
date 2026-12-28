//! The toy: the Rio Beni's floodplain (Sentinel-2, today's river taken out), a river on it that wanders
//! by `sim`, the sand it leaves on the inside of its bends greening over, and the lakes it cuts off,
//! all of it shown as sand on a lightbox (`glass`, `board`, `sand`). One gesture: a finger pushes the
//! river, ploughing the sand as it goes; the old course is left to fill in.

use crate::glass::Glass;
use crate::sim::{dist, River, W};
use crate::{extend, opening_course, seed_wobble, YEARS_A_SECOND};
use toy_kit::gpu::textures::Pixels;
use toy_kit::{Ctx, PointerEvent, Toy};

/// The sheet: metres a side (plain.json), and the deposit grid's cells a side.
const SIDE: f64 = 22000.0;
/// The sheet's middle (its UTM 19S centre 711800 E, 8566130 N in plain.json, as longitude and latitude) and
/// its turn, degrees: its up is this far east of north (tools/toys/meander/build.py's TURN).
const SHEET_LONLAT: (f64, f64) = (-67.0475, -12.9631);
const TURN: f64 = 29.0;
const NG: usize = 880;
const NEVER: f32 = -1.0e9;
/// How long a lake lives on screen, years: dark water, then a marsh, then forest.
/// The clock while nothing on screen is about to happen, years a second.
const FAST_YEARS: f64 = 20.0;
const LAKE_LIFE: f64 = 320.0; // a lake silts up and is forest again in under half a minute
/// The screen's longer side, m: a few loops at a time, each big enough to watch.
const VIEW_M: f64 = 13000.0;
/// The finger's brush: points across (a fingertip, a little more), and metres of river gained a tick.
const BRUSH_PT: f64 = 38.0;
const TICK_M: f64 = 450.0;
/// The fingertip in the sand: the furrow it ploughs, points across its half.
const FINGER_PT: f64 = 9.0;
/// Grains a second a hard push ploughs (the sound's loudest).
const GRAINS_HARD: f64 = 120_000.0;
/// With other fingers down, how far a finger carries its reach before letting it go: about a bend's width, points.
const LET_GO_PT: f64 = 90.0;
/// The same for a bend pushed in toward its middle, which would flatten it.
const LET_GO_IN_PT: f64 = 35.0;
const COURSE_LIFE: f64 = 28.0; // an abandoned course silts and greens over in under three seconds

struct Hand {
    id: u64,
    at: [f64; 2],
    /// Where it was on the screen (points), for the furrow.
    pt: [f64; 2],
    travel: f64,
    gained: f64,
    ticks: i32,
    /// The node of the river this finger holds (once it has met the river), and how far (points) it
    /// has carried it.
    hook: Option<usize>,
    carried: f64,
    /// Where the finger let its reach go, while it is still that close (it catches nothing more until
    /// it has moved a fingertip clear).
    dropped: Option<[f64; 2]>,
}

struct Ripple {
    at: [f64; 2],
    t: f64,
    strong: bool,
}

mod story;
mod warm;

pub struct Meander {
    /// the lamp and the camera over the sand (`sand`)
    light: crate::sand::Lightbox,
    river: River,
    /// The year each cell last had the river in it (NEVER if it never has).
    dep: Vec<f32>,
    epoch: f64,
    /// The floodplain's photograph, decoded off the frame (`warm`), then kept to read the ground from.
    photo: toy_kit::later::Later<anyhow::Result<Pixels>>,
    pixels: Option<Pixels>,
    /// Years of the opening's run-ahead still to run (`warm`).
    run_ahead: u32,
    /// The glass in the world, the photograph's ground on it (grains), the board this drawing wants,
    /// and the sand.
    view: Option<crate::board::View>,
    ground: Vec<f32>,
    board: Vec<f32>,
    /// For each cell of the glass: its deposit grid cell (u32::MAX off the sheet), the year the river
    /// was last there, its unevenness.
    dep_cell: Vec<u32>,
    years: Vec<f32>,
    noise: Vec<f32>,
    /// The board is made; the hand works the sand next frame.
    hand_due: bool,
    glass: Option<Glass>,
    /// The drawing last made, and whether the glass changed since it was sent.
    drawn: Option<i64>,
    sent: bool,
    /// The cell each fleck's pellet lay in last drawing.
    pellets: Vec<Option<usize>>,
    /// The fingers in the river, each a push of its own: its id, where it was last (m), how far it has
    /// gone (points), the river's length gained since it touched, and the ticks struck for that.
    hands: Vec<Hand>,
    /// When a finger last pushed the river (s).
    pushed: f64,
    /// When a tick last sounded (s): with several fingers pushing, one note and one tap at a time.
    ticked: f64,
    /// When the river was last laid (it swells from a thread to its width).
    laid: f64,
    ripples: Vec<Ripple>,
    cuts_seen: usize,
    /// The clock now, years a second.
    pace: f64,
    /// Cuts on screen: when, and where the neck broke (the new channel there flashes).
    flashes: Vec<(f64, [f64; 2])>,
    t: f64,
    /// Flecks on the water, as fractions of its length.
    flecks: Vec<(f64, f64)>,
    /// what the sound hears, and the sand pushed since the last step
    heard: crate::sound::Heard,
    reduce_motion: bool,
    frame: u64,
}

impl Meander {
    /// Points a metre, and the sheet's point at the screen's centre.
    fn view(&self, ctx: &Ctx) -> (f64, [f64; 2]) {
        let [wp, hp] = ctx.points();
        let s = wp.max(hp) / VIEW_M;
        let half = [wp / s * 0.5, hp / s * 0.5];
        let lim = |h: f64| (SIDE * 0.5 - h).max(0.0);
        let cx = 1100.0f64.clamp(-lim(half[0]), lim(half[0]));
        (s, [cx, 0.0])
    }

    fn to_world(&self, ctx: &Ctx, p: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.view(ctx);
        let [wp, hp] = ctx.points();
        [(p[0] - wp * 0.5) / s + c[0], (p[1] - hp * 0.5) / s + c[1]]
    }

    fn view_bounds(&self, ctx: &Ctx) -> [f64; 4] {
        let [wp, hp] = ctx.points();
        let a = self.to_world(ctx, [0.0, 0.0]);
        let b = self.to_world(ctx, [wp, hp]);
        [a[0], a[1], b[0], b[1]]
    }

    /// Points a cell of sand.
    fn cell_pt(ctx: &Ctx) -> f64 {
        let [wp, hp] = ctx.points();
        wp.min(hp).max(1.0) / crate::sand::CELLS
    }

    /// The glass laid over the screen: cells across and down, and where it lies in the world.
    fn glass_view(&self, ctx: &Ctx) -> crate::board::View {
        let [wp, hp] = ctx.points();
        let cp = Self::cell_pt(ctx);
        let (s, _) = self.view(ctx);
        crate::board::View {
            w: (wp / cp).ceil().max(1.0) as usize,
            h: (hp / cp).ceil().max(1.0) as usize,
            cell_m: cp / s,
            origin: self.to_world(ctx, [0.0, 0.0]),
        }
    }

    /// The deposit grid's cell at a world point (None off the sheet).
    fn dep_index(&self, p: [f64; 2]) -> Option<usize> {
        let cell = SIDE / NG as f64;
        let gx = ((p[0] + SIDE * 0.5) / cell).floor();
        let gy = ((p[1] + SIDE * 0.5) / cell).floor();
        if gx < 0.0 || gy < 0.0 || gx >= NG as f64 || gy >= NG as f64 {
            return None;
        }
        Some(gy as usize * NG + gx as usize)
    }

    /// The fingertip's furrow through the sand from `from` to `to` (points), the sand heaped ahead of it.
    fn furrow(&mut self, ctx: &Ctx, from: [f64; 2], to: [f64; 2]) {
        let cp = Self::cell_pt(ctx);
        if let Some(g) = &mut self.glass {
            g.plough(
                [(to[0] / cp) as f32, (to[1] / cp) as f32],
                [
                    ((to[0] - from[0]) / cp) as f32,
                    ((to[1] - from[1]) / cp) as f32,
                ],
                (FINGER_PT / cp) as f32,
            );
            self.sent = false;
        }
    }

    /// The river stretching: a rising tick every few hundred metres finger `k` gains it, heard where
    /// the finger is (`x`, points); with several fingers, a note at most every 70 ms, so they don't
    /// stutter.
    fn strike(&mut self, ctx: &mut Ctx, k: usize, x: f64) {
        let h = &mut self.hands[k];
        let mut strike = None;
        while h.gained > (h.ticks + 1) as f64 * TICK_M && h.ticks < 24 {
            h.ticks += 1;
            strike = Some(h.ticks);
        }
        if let Some(n) = strike {
            if self.t - self.ticked > 0.07 {
                self.ticked = self.t;
                let pan =
                    ((x / ctx.points()[0].max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32 * 0.5;
                self.heard.ears.stretch_step.set((n - 1) as f32);
                self.heard.ears.stretch_pan.set(pan);
                self.heard.ears.stretches.add(1.0);
                ctx.haptic();
            }
        }
    }

    /// Marks the cells under the channel with this year.
    fn stamp(&mut self) {
        let cell = SIDE / NG as f64;
        let r = W * 0.5 / cell;
        let y = (self.river.year - self.epoch) as f32;
        let mut last: Option<[f64; 2]> = None;
        for &p in &self.river.line {
            if let Some(q) = last {
                if dist(p, q) < cell * 0.8 {
                    continue;
                }
            }
            last = Some(p);
            let gx = (p[0] + SIDE * 0.5) / cell;
            let gy = (p[1] + SIDE * 0.5) / cell;
            let (x0, x1) = ((gx - r).floor() as i64, (gx + r).ceil() as i64);
            let (y0, y1) = ((gy - r).floor() as i64, (gy + r).ceil() as i64);
            for yy in y0.max(0)..=y1.min(NG as i64 - 1) {
                for xx in x0.max(0)..=x1.min(NG as i64 - 1) {
                    let dx = xx as f64 + 0.5 - gx;
                    let dy = yy as f64 + 0.5 - gy;
                    if dx * dx + dy * dy <= r * r {
                        self.dep[yy as usize * NG + xx as usize] = y;
                    }
                }
            }
        }
    }
}

fn smooth01(e0: f64, e1: f64, x: f64) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

impl Toy for Meander {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        toy_kit::step("the floodplain");
        // (decoded off the frame: some 60 ms in one go)
        let bytes = ctx.assets.read("plain.jpg")?;
        let photo = toy_kit::later::Later::new(move || toy_kit::gpu::textures::decode(&bytes, 4));
        let mut toy = Meander {
            light: crate::sand::Lightbox::new(&ctx.gpu),
            river: River::new(Vec::new(), 7),
            dep: vec![NEVER; NG * NG],
            epoch: 0.0,
            photo,
            pixels: None,
            run_ahead: warm::RUN_AHEAD,
            view: None,
            ground: Vec::new(),
            board: Vec::new(),
            dep_cell: Vec::new(),
            years: Vec::new(),
            noise: Vec::new(),
            hand_due: false,
            glass: None,
            drawn: None,
            sent: false,
            pellets: Vec::new(),
            hands: Vec::new(),
            ticked: -100.0,
            pushed: -100.0,
            laid: -10.0,
            ripples: Vec::new(),
            cuts_seen: 0,
            pace: YEARS_A_SECOND,
            flashes: Vec::new(),
            t: 0.0,
            flecks: Vec::new(),
            heard: Default::default(),
            reduce_motion: ctx.reduce_motion,
            frame: 0,
        };
        let b = toy.view_bounds(ctx);
        toy.river = River::new(seed_wobble(&extend(&opening_course(7), b), 3), 7);
        let mut s = 0x51u64;
        toy.flecks = (0..90)
            .map(|_| (crate::sim::rand(&mut s), crate::sim::rand(&mut s)))
            .collect();
        toy.pellets = vec![None; toy.flecks.len()];
        Ok(toy)
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.warm_some(ctx)
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(crate::sound::Sound::new(self.heard.ears.clone())))
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.to_world(ctx, [e.x, e.y]);
        let (s, _) = self.view(ctx);
        match e.phase {
            toy_kit::Phase::Down => {
                // every finger is a push of its own (a stale one with the same id is replaced)
                self.hands.retain(|h| h.id != e.id);
                self.hands.push(Hand {
                    id: e.id,
                    at: w,
                    pt: [e.x, e.y],
                    travel: 0.0,
                    gained: 0.0,
                    ticks: 0,
                    hook: None,
                    carried: 0.0,
                    dropped: None,
                });
            }
            toy_kit::Phase::Move => {
                let Some(k) = self.hands.iter().position(|h| h.id == e.id) else {
                    return;
                };
                let h = &mut self.hands[k];
                let d = [w[0] - h.at[0], w[1] - h.at[1]];
                h.travel += dist(w, h.at) * s;
                let from = std::mem::replace(&mut h.pt, [e.x, e.y]);
                self.furrow(ctx, from, [e.x, e.y]);
                let h = &mut self.hands[k];
                self.heard.pan =
                    ((e.x / ctx.points()[0].max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32;
                h.at = w;
                // the finger is a brush about a fingertip wide: whatever river it passes through is
                // carried along, as a string is through wet sand
                // with other fingers down, a finger lets its reach go after about a bend's width, so a
                // hand rubbing across the valley dents each strand it meets instead of gathering them
                // into one string (a finger alone keeps its long pull)
                let many = self.hands.len() > 1;
                let h = &mut self.hands[k];
                if let Some(i) = h.hook {
                    h.carried += dist(w, [w[0] - d[0], w[1] - d[1]]) * s;
                    // a bend pushed in toward its own middle (being flattened) is let go sooner than
                    // one pushed out
                    let inward = self
                        .river
                        .bend_out(i)
                        .is_some_and(|o| o[0] * d[0] + o[1] * d[1] < 0.0);
                    let limit = if inward { LET_GO_IN_PT } else { LET_GO_PT };
                    if many && h.carried > limit {
                        h.hook = None;
                        h.carried = 0.0;
                        h.dropped = Some(w);
                        // the bend it let go keeps the finger's push: its bank loosened, as a lifted
                        // finger's is, so it swells and cuts rather than being smoothed away
                        let at = self.river.line[i.min(self.river.line.len() - 1)];
                        self.river.kick(at, 0.9);
                        self.pushed = self.t;
                    }
                }
                if let Some(q) = h.dropped {
                    if dist(q, w) * s > BRUSH_PT * 1.5 {
                        h.dropped = None;
                    }
                }
                let gained = if h.dropped.is_none() {
                    let mut hook = h.hook;
                    let g = self.river.push(w, d, BRUSH_PT / s, &mut hook);
                    self.hands[k].hook = hook;
                    g
                } else {
                    0.0
                };
                if gained.abs() > 1.0 {
                    self.pushed = self.t;
                }
                let h = &mut self.hands[k];
                h.gained += gained.max(0.0);
                self.strike(ctx, k, e.x);
            }
            toy_kit::Phase::Up | toy_kit::Phase::Cancel => {
                let Some(k) = self.hands.iter().position(|h| h.id == e.id) else {
                    return;
                };
                let h = self.hands.remove(k);
                if h.travel < 12.0 && e.phase == toy_kit::Phase::Up {
                    // a touch: the nearest bank nudged toward the finger and loosened, so a bend starts there
                    self.river.nudge(w, W * 1.2);
                    self.river.kick(w, 1.2);
                    self.ripples.push(Ripple {
                        at: w,
                        t: self.t,
                        strong: false,
                    });
                    if self.river.distance(w) < W * 6.0 {
                        self.heard.ears.touches.add(1.0);
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.frame += 1;
        // the grains the fingers moved since the last step, heard as they tick and hiss on the glass
        // (a hard push moves some GRAINS_HARD a second)
        if dt > 0.0 {
            let moved = self
                .glass
                .as_mut()
                .map_or(0, |g| std::mem::take(&mut g.by_finger));
            let rate = moved as f64 / dt / GRAINS_HARD;
            self.heard.ears.sand.set(rate.min(1.0) as f32);
            self.heard.ears.sand_pan.set(self.heard.pan);
        }
        // the river doesn't move while a new course is being drawn over it
        // the clock runs fast while bends grow and slows as a neck on screen closes, so each cut is
        // seen: from about twenty years a second down to six
        let b = self.view_bounds(ctx);
        let closing = self
            .river
            .necks()
            .iter()
            .filter(|(at, _)| at[0] > b[0] && at[0] < b[2] && at[1] > b[1] && at[1] < b[3])
            .map(|n| n.1)
            .fold(0.0f64, f64::max);
        let target =
            FAST_YEARS + (YEARS_A_SECOND - FAST_YEARS) * smooth01(0.0, 0.5, closing) as f64;
        let since_cut = self.flashes.last().map_or(9.0, |f| t - f.0);
        let target = if since_cut < 1.5 {
            YEARS_A_SECOND
        } else {
            target
        };
        let ease = 1.0 - (-dt * 2.0).exp();
        self.pace += (target - self.pace) * ease;
        // while a push is fresh the rest of the river holds still-ish, so the next cut is the finger's
        self.river.calm = 0.85 * (1.0 - smooth01(5.0, 11.0, t - self.pushed) as f64);
        let years = dt * self.pace;
        self.river.advance(years);
        if self.river.year - self.epoch > 30000.0 {
            let shift = 20000.0;
            self.epoch += shift;
            for d in self.dep.iter_mut() {
                if *d > NEVER {
                    *d = (*d - shift as f32).max(-60000.0);
                }
            }
        }
        self.stamp();
        // a neck cut: a flash where it broke, a soft low note, a tap in the hand
        while self.cuts_seen < self.river.cuts.len() {
            let (_, at) = self.river.cuts[self.cuts_seen];
            self.cuts_seen += 1;
            if at[0] > b[0] && at[0] < b[2] && at[1] > b[1] && at[1] < b[3] {
                if std::env::var("MEANDER_CUTS").is_ok() {
                    eprintln!("meander: cut on screen at t={t:.1}s");
                }
                self.flashes.push((t, at));
                ctx.haptic();
                let pan = (((at[0] - b[0]) / (b[2] - b[0])) * 2.0 - 1.0) as f32;
                let mut s = self.frame ^ 0x77;
                let chord = (crate::sim::rand(&mut s) * 5.0) as usize % 5;
                self.heard.ears.cut_chord.set(chord as f32);
                self.heard.ears.cut_pan.set(pan * 0.6);
                self.heard.ears.cuts.add(1.0);
            }
        }
        self.ripples.retain(|r| t - r.t < 2.0);
        self.flashes.retain(|f| t - f.0 < 0.9);
        // the lakes age out
        let year = self.river.year;
        self.river
            .oxbows
            .retain(|o| year - o.born < if o.course { COURSE_LIFE } else { LAKE_LIFE });
        // the flecks ride the current downstream
        let len = self.river.length().max(1.0);
        let speed = if self.reduce_motion { 0.0 } else { 900.0 }; // metres a second, on screen
        for f in self.flecks.iter_mut() {
            f.0 = (f.0 + speed * dt / len) % 1.0;
        }
        // a new drawing twelve times a second: the hand at the sand
        self.drawing_due(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let gpu = &ctx.gpu;
        if let (false, Some(glass)) = (self.sent, &self.glass) {
            self.light.send(gpu, glass);
            self.sent = true;
        }
        let cell = (Self::cell_pt(ctx) * ctx.ppp) as f32;
        let drawing = if self.reduce_motion {
            0.0
        } else {
            self.drawn.unwrap_or(0) as f32 % 997.0
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.light
            .film(gpu, &mut enc, out, [ctx.width, ctx.height], cell, drawing);
        gpu.queue.submit([enc.finish()]);
    }

    fn demo(&self, ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        let [wp, hp] = ctx.points();
        let path: Vec<[f64; 2]> = (0..=16)
            .map(|i| {
                let f = i as f64 / 16.0;
                [wp * (0.1 + 0.8 * f), hp * (0.5 + 0.03 * (f * 5.0).sin())]
            })
            .collect();
        Some(toy_kit::info::Demo::new(
            "A river. Push it with a finger.",
            vec![toy_kit::info::Stroke {
                start: 0.4,
                seconds: 1.2,
                path,
            }],
        ))
    }

    fn seen_from_above(&self, ctx: &Ctx) -> Option<toy_kit::Above> {
        // the floodplain seen from straight above at its true scale (painting-company row 258): where the
        // screen's middle lies on the Earth, from the sheet's middle (its UTM centre, plain.json) and where the
        // view sits in the turned sheet (metres right and down of its middle)
        let (s, c) = self.view(ctx);
        let t = TURN.to_radians();
        let e = c[0] * t.cos() - c[1] * t.sin();
        let n = -c[0] * t.sin() - c[1] * t.cos();
        let (lon0, lat0) = SHEET_LONLAT;
        let r = 6_371_000.0;
        let centre = [
            lon0 + (e / (r * lat0.to_radians().cos())).to_degrees(),
            lat0 + (n / r).to_degrees(),
        ];
        let sheet = toy_kit::Sheet {
            image: "plain.jpg".into(),
            centre: [lon0, lat0],
            side_m: SIDE,
            turn: TURN,
            lift: [0.06, 1.18, 1.15],
        };
        Some(toy_kit::Above {
            centre,
            metres_per_point: 1.0 / s,
            turn: TURN,
            sheet: Some(sheet),
        })
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(crate::sand::STYLE)
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum::labels()
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
                "A river wears away the outside of each bend and leaves sand on the inside, so every bend grows. About twenty years pass a second.",
                "When a loop's neck closes, the river cuts through and the loop becomes a lake. The dark crescents are real old lakes on Bolivia's Rio Beni. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&crate::sim::RULES, &self.river.on)
    }

    fn set_switch(&mut self, _ctx: &mut toy_kit::Ctx, i: usize, on: bool) {
        if let Some(r) = self.river.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Meander);
