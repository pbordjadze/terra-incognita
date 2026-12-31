//! The Bottle (a working title): a message in a bottle on the North Atlantic, its light off Cape Hatteras where
//! the Gulf Stream leaves the coast. Tap the sea and a note comes out; draw a mark on it and tap the bottle to
//! throw it there, and its link goes to a friend. Whenever the friend opens it, the bottle is where the real
//! currents have carried it in the real days since (`drift.rs`, the NOAA drifter climatology month by month,
//! eddies, the coast), its track behind it, or ashore. Uncorked, its marks draw themselves again; with a mark of
//! one's own added it goes back to sea from where it is. Alone, the sea's own bottles drift from where Albert I
//! of Monaco threw his floats (`fleet.rs`), and a new throw's next weeks run ahead as ghosts.
//!
//! Drawn as Winsor McCay made The Sinking of the Lusitania (1918), the long way (`stage.rs`): a background
//! painted once and held (`paint.wgsl`), the sea's waves a cycle of sixteen drawings made once and looped
//! (`waves.wgsl`), the bottles and the note inked in black and white on a cel each drawing (`ink.rs`), shot on
//! twos at sixteen frames a second onto black-and-white film with its grain and weave (`camera.wgsl`).

mod closeup;
mod curve;
mod dip;
pub mod drift;
pub mod fleet;
mod glass;
mod hand;
pub mod ink;
mod letters;
pub mod note;
pub mod pass;
mod pen;
mod roll;
mod shoot;
mod sky;
pub mod sound;
pub mod stage;
pub mod view;
mod words;
pub use words::museum;

use drift::Sea;
use fleet::{Fleet, Kind};
use ink::Card;
use note::{Note, Stroke};
use sound::{Hit, Sound};
use stage::Stage;
use toy_kit::gift::{Gift, Share};
use toy_kit::later::Later;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Terra's light: the open North Atlantic, where the Gulf Stream turns east (lon, lat; clear of Woods Hole's and
/// the Green Swamp's lights, which a light off Hatteras gathered with).
pub const PLACE: (f64, f64) = (-50.0, 40.0);
/// Where a throw off Hatteras goes in, a little out to sea, and where the bottle waits to be taken up: in the
/// Gulf Stream's core as the climatology has it (about 1 m/s there, at 35.25 to 35.75 N, 74.75 to 74.25 W).
const OFF_HATTERAS: (f64, f64) = (-74.7, 35.4);
pub(crate) const HATTERAS_TAP: (f64, f64) = (-74.55, 35.45);
/// A friend's bottle found: the close view of it riding the swells (seconds), then its track drawing itself,
/// then the chart held on it before the camera trucks back out to the whole sea.
pub(crate) const CLOSE: f64 = 5.5;
pub(crate) const TRACK: f64 = 3.5;
pub(crate) const HOLD: f64 = 14.0;
pub(crate) const OUT: f64 = 3.0;

const RULES: [&str; 3] = [
    "The currents carry them",
    "Eddies scatter them",
    "They wash ashore",
];
/// A finger that moves less than this (points) taps.
const TAP_PT: f64 = 10.0;
/// How near a bottle a tap must be to find it (points).
const FIND_PT: f64 = 28.0;
/// Drift steps a frame once open, and while a switched rule runs the years again.
/// Drift steps a slice of the warm-up works (a few milliseconds).
const WARM_STEPS: u32 = 2_500;
const STEPS: u32 = 4_000;
const RERUN: u32 = 9_000;
/// The uncorked note's marks draw themselves this fast (points a second).
const PEN: f32 = 260.0;

/// A note out of its bottle, on the card.
struct Out {
    /// where it will be thrown, and the bottle it came from (none: a new one)
    at: (f64, f64),
    from: Option<usize>,
    note: Note,
    opened: f64,
    closing: Option<f64>,
    /// how much of the marks has drawn itself (pixels), and the last note it played
    inked: f32,
    played: f32,
}

struct Finger {
    id: u64,
    start: [f64; 2],
    moved: bool,
    drawing: bool,
    path: f32,
}

pub struct Bottle {
    view: View,
    near: f64,
    card: Card,
    frame: closeup::Frame,
    stage: Stage,
    /// the sea, and its coast encoded for the shaders
    loading: Option<Loading>,
    sea: Option<Sea>,
    fleet: Fleet,
    sound: Sound,
    roll: roll::Roll,
    /// how far up the keys the run under a friend's track has gone
    ran: i32,
    out: Option<Out>,
    /// a reader's unthrown marks, kept for the next note
    draft: Vec<Stroke>,
    finger: Option<Finger>,
    /// gifts and saved bottles waiting for the sea to load
    waiting: Vec<(Kind, Note)>,
    share: Option<Share>,
    t: f64,
    now: f64,
    drawn: Option<i64>,
    dirty: bool,
    splash: Option<((f64, f64), f64)>,
    ghost_t: f64,
    /// a friend's bottle's track drawing itself from this time, and the words to say once it has
    reveal: Option<f64>,
    /// the words, and from when until when they show
    notice: Option<(String, f64, f64)>,
    /// the chart's framing of a friend's bottle's journey (the unmoved picture's point and how near), and its
    /// label's two lines
    framing: Option<([f64; 2], f64)>,
    label: [String; 2],
    told: bool,
    rerun: bool,
    motion: bool,
    paused: bool,
}

/// The sea loading off the frame, with its coast encoded for the shaders.
type Loading = Later<anyhow::Result<(Sea, Vec<u8>)>>;

fn load(ctx: &Ctx) -> Loading {
    let currents = ctx.assets.read("OceanCurrents.png");
    let geo = ctx.assets.read("geo.png");
    Later::new(move || {
        let c = toy_kit::gpu::textures::decode(&currents?, 3)?;
        let g = toy_kit::gpu::textures::decode(&geo?, 4)?;
        Sea::new(
            &c.data,
            c.width as usize,
            c.channels as usize,
            &g.data,
            g.width as usize,
            g.channels as usize,
        )
        .map(|sea| {
            let px = stage::coast_pixels(sea.coast().0);
            (sea, px)
        })
    })
}

impl Bottle {
    /// How open the card is now (0..1).
    fn open(&self) -> f32 {
        let Some(o) = &self.out else {
            return 0.0;
        };
        let up = ((self.t - o.opened) / 0.35).clamp(0.0, 1.0) as f32;
        match o.closing {
            Some(c) => up * (1.0 - ((self.t - c) / 0.3).clamp(0.0, 1.0) as f32),
            None => up,
        }
    }

    /// The bottle nearest a point (pixels), if one is near enough: a friend's or the reader's first.
    fn find(&self, px: [f64; 2]) -> Option<usize> {
        let reach = FIND_PT * self.view.ppp;
        let mut best: Option<(usize, f64)> = None;
        for (i, b) in self.fleet.bottles.iter().enumerate() {
            let (lon, lat) = b.at(self.now);
            let Some(p) = self.view.px(lon, lat) else {
                continue;
            };
            let len = ink::size_at(&self.view, self.near, lon, lat) as f64;
            let d = (p[0] - px[0]).hypot(p[1] - px[1] + len * 0.2);
            let weight = if matches!(b.kind, Kind::Own(_)) {
                1.0
            } else {
                0.7
            };
            if d < reach && best.is_none_or(|(_, e)| d * weight < e) {
                best = Some((i, d * weight));
            }
        }
        best.map(|(i, _)| i)
    }

    /// A point of open sea near (lon, lat) that no bottle answers a tap at, on a widening ring.
    fn open_sea(&self, lon: f64, lat: f64) -> Option<[f64; 2]> {
        for k in 0..36 {
            let (r, a) = (0.2 * (k / 6) as f64, k as f64 * 1.047 + 0.5);
            let (x, y) = (lon + r * a.cos(), lat + r * a.sin());
            let land = self.sea.as_ref().is_some_and(|s| s.is_land(x, y));
            match self.view.px(x, y) {
                Some(p) if !land && self.find(p).is_none() => return Some(p),
                _ => {}
            }
        }
        self.view.px(lon, lat)
    }

    fn tap(&mut self, ctx: &mut Ctx, px: [f64; 2]) {
        let p = [px[0] as f32, px[1] as f32];
        if self.out.as_ref().is_some_and(|o| o.closing.is_none()) {
            if self.card.on_cork(p) {
                self.throw(ctx);
            } else if !self.card.inside(p) {
                self.put_away();
            }
            return;
        }
        if self.sea.is_none() {
            return;
        }
        // a tap on the close view goes on to the chart
        if let Some(age) = self.close_age() {
            let early = CLOSE - age;
            if let Some(r) = self.reveal.as_mut() {
                *r -= early;
            }
            if let Some(n) = self.notice.as_mut() {
                n.1 -= early;
                n.2 -= early;
            }
            self.sound.key(9, 0.3);
            self.dirty = true;
            return;
        }
        if let Some(i) = self.find(px) {
            self.uncork(ctx, i);
            return;
        }
        let Some((lon, lat)) = self.view.place(px) else {
            return;
        };
        let sea = self.sea.as_ref().expect("loaded");
        match sea.seaward(lon, lat, 40.0) {
            Some(at) => {
                self.sound.key(7, 0.35);
                self.sound.key(9, 0.25);
                self.take_out(at, None, Note::default());
                ctx.haptic();
            }
            None => self.sound.hit(Hit::Drum, 0.0, 0.25),
        }
    }

    /// A friend's note, or a kept one, put to sea now the sea is here.
    fn launch(&mut self, kind: Kind, note: Note) -> bool {
        let Some(sea) = self.sea.as_ref() else {
            self.waiting
                .retain(|w| w.0 != Kind::Friend || kind != Kind::Friend);
            self.waiting.push((kind, note));
            return true;
        };
        if self.fleet.add(kind, note, sea).is_none() {
            return false;
        }
        if kind == Kind::Friend {
            self.reveal = Some(self.t);
            self.told = false;
            self.out = None;
        }
        self.dirty = true;
        true
    }

    /// The words once a friend's bottle has drifted to now.
    fn tell(&mut self) {
        if self.told || self.reveal.is_none() || !self.fleet.done(self.now) {
            return;
        }
        self.told = true;
        if let Some(b) = self.fleet.bottles.iter().find(|b| b.kind == Kind::Friend) {
            let d = b.last();
            let line = words::found(
                (self.now - d.t0) / 86_400.0,
                drift::km(d.start, b.at(self.now)),
                b.ashore().then(|| d.days()),
            );
            let shown = self.t + CLOSE + TRACK;
            self.notice = Some((line, shown, shown + 8.0));
            self.label = words::label(
                (self.now - d.t0) / 86_400.0,
                drift::km(d.start, b.at(self.now)),
                b.ashore().then(|| d.days()),
            );
            self.framing = Some(framing(&self.view, d, b.at(self.now)));
            self.reveal = Some(self.t);
            // the glass, knocking as it comes up out of the swell
            self.sound.hit(Hit::Bell, 1174.66, 0.3);
        }
    }
}

impl Bottle {
    /// The roll plays on, its tune read off the heights of the sea's bottles on the screen.
    fn play_roll(&mut self, t: f64, open: f32) {
        let soft = if self.close_age().is_some() {
            0.7
        } else {
            1.0 - 0.55 * open
        };
        let (fleet, view, now) = (&self.fleet, &self.view, self.now);
        let n = fleet.bottles.len() as u64;
        self.roll.play(t, &self.sound, soft, |k| {
            (0..6u64).find_map(|j| {
                let b = fleet.bottles.get(((k * 7 + j * 3) % n.max(1)) as usize)?;
                let (lon, lat) = b.at(now);
                let p = view.px(lon, lat)?;
                let top = view.horizon();
                ((0.0..view.size[0]).contains(&p[0]) && p[1] > top && p[1] < view.size[1])
                    .then(|| (p[1] - top) / (view.size[1] - top))
            })
        });
    }
}

/// The chart framed on a journey: the middle of its track (the unmoved picture's pixels) and how near the camera
/// comes so the whole of it, the throw to today, fills the screen with room for the label.
fn framing(view: &View, d: &drift::Drift, now: (f64, f64)) -> ([f64; 2], f64) {
    let mut v = *view;
    v.truck([v.size[0] * 0.5, v.size[1] * 0.5], 1.0);
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    let mut grow = |p: [f64; 2]| {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    };
    for q in d
        .track
        .iter()
        .chain(std::iter::once(&[now.0 as f32, now.1 as f32]))
    {
        if let Some(p) = v.px(q[0] as f64, q[1] as f64) {
            grow(p);
        }
    }
    if lo[0] > hi[0] {
        return ([v.size[0] * 0.5, v.size[1] * 0.5], 1.0);
    }
    let span = [(hi[0] - lo[0]).max(1.0), (hi[1] - lo[1]).max(1.0)];
    let zoom = (v.size[0] * 0.62 / span[0])
        .min(v.size[1] * 0.42 / span[1])
        .clamp(1.0, 2.2);
    (
        [
            (lo[0] + hi[0]) * 0.5,
            (lo[1] + hi[1]) * 0.5 + v.size[1] * 0.04 / zoom,
        ],
        zoom,
    )
}

/// A point on the paper's note: higher up the paper, higher up the keys.
fn pitch_of(p: [u8; 2]) -> i32 {
    5 + ((255 - p[1]) as i32 * 11) / 256
}

impl Toy for Bottle {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = View::new(ctx.width, ctx.height, ctx.ppp);
        let near = view.depth(OFF_HATTERAS.0, OFF_HATTERAS.1);
        Ok(Bottle {
            card: Card::new(view.size),
            frame: closeup::Frame::new(view.size),
            view,
            near,
            stage: Stage::new(&ctx.gpu, [ctx.width, ctx.height]),
            loading: Some(load(ctx)),
            sea: None,
            fleet: Fleet::new(),
            sound: Sound::default(),
            roll: roll::Roll::default(),
            ran: 0,
            out: None,
            draft: Vec::new(),
            finger: None,
            waiting: Vec::new(),
            share: None,
            t: 0.0,
            now: toy_kit::gift::now(),
            drawn: None,
            dirty: true,
            splash: None,
            ghost_t: -100.0,
            reveal: None,
            notice: None,
            framing: None,
            label: Default::default(),
            told: false,
            rerun: false,
            motion: !ctx.reduce_motion,
            paused: false,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        self.warm_slice(ctx)
    }
    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = View::new(ctx.width, ctx.height, ctx.ppp);
        self.near = self.view.depth(OFF_HATTERAS.0, OFF_HATTERAS.1);
        self.card = Card::new(self.view.size);
        self.frame = closeup::Frame::new(self.view.size);
        self.stage.resize(&ctx.gpu, [ctx.width, ctx.height]);
        self.finger = None;
        self.dirty = true;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let px = [e.x * ctx.ppp, e.y * ctx.ppp];
        let p32 = [px[0] as f32, px[1] as f32];
        match e.phase {
            Phase::Down => {
                if self.finger.is_some() {
                    return;
                }
                let drawing = self.stroke_down(p32);
                self.finger = Some(Finger {
                    id: e.id,
                    start: [e.x, e.y],
                    moved: false,
                    drawing,
                    path: 0.0,
                });
            }
            Phase::Move => {
                let Some(mut f) = self.finger.take().filter(|f| f.id == e.id) else {
                    return;
                };
                if (e.x - f.start[0]).hypot(e.y - f.start[1]) > TAP_PT {
                    f.moved = true;
                }
                if f.drawing {
                    let mut path = f.path;
                    self.stroke_move(p32, &mut path);
                    f.path = path;
                }
                self.finger = Some(f);
            }
            Phase::Up => {
                let Some(f) = self.finger.take().filter(|f| f.id == e.id) else {
                    return;
                };
                if !f.moved && !f.drawing {
                    self.tap(ctx, px);
                }
            }
            Phase::Cancel => self.finger = None,
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.paused = false;
        let now = toy_kit::gift::now();
        self.now = if now.is_finite() { now } else { self.now };
        if self.sea.is_none() {
            self.warm(ctx);
        }
        if let Some(sea) = self.sea.as_ref() {
            self.fleet.lay(sea, self.now);
            let budget = if self.rerun { RERUN } else { STEPS };
            let done = self.fleet.work(sea, self.now, budget);
            if done && self.rerun {
                self.rerun = false;
                self.dirty = true;
            }
        }
        self.tell();
        self.frame_chart();
        self.pen(dt as f32);
        if let Some(o) = &self.out {
            if o.closing.is_some_and(|c| t - c > 0.35) {
                self.out = None;
                self.dirty = true;
            }
        }
        if self.notice.as_ref().is_some_and(|n| t > n.2) {
            self.notice = None;
        }
        let rate = if self.motion {
            stage::FPS / stage::TWOS as f64
        } else {
            1.0
        };
        let d = (t * rate).floor() as i64;
        if self.drawn != Some(d) {
            self.drawn = Some(d);
            self.dirty = true;
        }
        let frame = (t * stage::FPS).floor() as i64 / stage::TWOS;
        let open = self.open();
        self.play_roll(t, open);
        // a run up the keys as a friend's track draws itself
        let run = (self.track_drawn() * 8.0).floor() as i32;
        if self.told && self.reveal.is_some() && run > self.ran && run <= 8 {
            self.ran = run;
            self.sound.key(4 + run, 0.22);
        } else if run == 0 {
            self.ran = 0;
        }
        self.sound.set(
            0.8 - 0.4 * open,
            (frame.rem_euclid(stage::CYCLE)) as f32 / stage::CYCLE as f32,
            if self.rerun { 1.0 } else { 0.0 },
            self.roll.chord(),
        );
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.dirty {
            self.ink_cel(ctx, &mut enc);
            self.dirty = false;
        }
        let u = self.uniform(self.open());
        self.stage.shoot(&ctx.gpu, &mut enc, target, &u);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.paused = true;
        self.finger = None;
    }

    fn take_share(&mut self) -> Option<Share> {
        self.share.take()
    }

    fn received(&mut self, _ctx: &mut Ctx, gift: Gift) -> bool {
        if gift.toy != "bottle" {
            return false;
        }
        let now = toy_kit::gift::now();
        match Note::read(&gift.bytes, now) {
            Some(n) => self.launch(Kind::Friend, n),
            None => false,
        }
    }

    fn notice(&self) -> Option<String> {
        self.notice
            .as_ref()
            .filter(|n| self.t >= n.1)
            .map(|n| n.0.clone())
    }

    fn save(&self) -> Option<String> {
        let mut s = String::new();
        for b in &self.fleet.bottles {
            let tag = match b.kind {
                Kind::Mine => 'm',
                Kind::Friend => 'f',
                Kind::Own(_) => continue,
            };
            s.push(tag);
            s.push(' ');
            for byte in b.note.bytes() {
                s.push_str(&format!("{byte:02x}"));
            }
            s.push('\n');
        }
        (!s.is_empty()).then_some(s)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let now = toy_kit::gift::now();
        for line in saved.lines().take(8) {
            let Some((tag, hex)) = line.split_once(' ') else {
                continue;
            };
            let kind = match tag {
                "m" => Kind::Mine,
                "f" => Kind::Friend,
                _ => continue,
            };
            if hex.len() > 2 * toy_kit::gift::MOST || hex.len() % 2 == 1 || !hex.is_ascii() {
                continue;
            }
            let bytes: Option<Vec<u8>> = (0..hex.len() / 2)
                .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
                .collect();
            if let Some(n) = bytes.and_then(|b| Note::read(&b, now)) {
                // (a bottle already here is kept as it is: given back what it saved, the toy holds the same)
                let bytes = n.bytes();
                let held = self
                    .fleet
                    .bottles
                    .iter()
                    .any(|b| b.kind == kind && b.note.bytes() == bytes)
                    || self
                        .waiting
                        .iter()
                        .any(|(k, w)| *k == kind && w.bytes() == bytes);
                if held {
                    continue;
                }
                if let Some(sea) = self.sea.as_ref() {
                    self.fleet.add(kind, n, sea);
                } else {
                    self.waiting.push((kind, n));
                }
            }
        }
        self.dirty = true;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.view.ppp;
        let pt = |p: [f64; 2]| [p[0] / k, p[1] / k];
        let mut a = Vec::new();
        for (name, lon, lat) in [
            ("hatteras", HATTERAS_TAP.0, HATTERAS_TAP.1),
            ("sea", -62.0, 31.0),
        ] {
            if let Some(p) = self.open_sea(lon, lat) {
                a.push((name.to_string(), pt(p)));
            }
        }
        let c = &self.card;
        a.push((
            "paper".into(),
            pt([
                (c.square[0] + c.square[2] * 0.5) as f64,
                (c.square[1] + c.square[2] * 0.5) as f64,
            ]),
        ));
        a.push(("cork".into(), pt([c.cork[0] as f64, c.cork[1] as f64])));
        a.push((
            "sky".into(),
            pt([self.view.size[0] * 0.5, self.view.horizon() * 0.4]),
        ));
        for (name, kind) in [("friend", Kind::Friend), ("mine", Kind::Mine)] {
            if let Some(b) = self.fleet.bottles.iter().rev().find(|b| b.kind == kind) {
                let (lon, lat) = b.at(self.now);
                if let Some(p) = self.view.px(lon, lat) {
                    a.push((name.into(), pt(p)));
                }
            }
        }
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| a.iter().find(|x| x.0 == n).map_or([200.0, 500.0], |x| x.1);
        let (paper, sky) = (at("paper"), at("sky"));
        let w = (self.card.square[2] as f64 / self.view.ppp) * 0.3;
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::tap(0.3, at("hatteras")),
                info::Stroke::drag(
                    1.3,
                    0.5,
                    [paper[0] - w, paper[1] - w * 0.5],
                    [paper[0], paper[1] + w * 0.5],
                ),
                info::Stroke::drag(
                    2.0,
                    0.5,
                    [paper[0], paper[1] - w * 0.5],
                    [paper[0] + w, paper[1] + w * 0.5],
                ),
                info::Stroke::tap(3.4, sky),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&words::RULES))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Sinking of the Lusitania",
            maker: "Winsor McCay",
            place: "New York",
            year: 1918,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        let r = self.fleet.rules;
        Switch::all(&RULES, &[r.currents, r.eddies, r.ashore])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let mut r = self.fleet.rules;
        match i {
            0 => r.currents = on,
            1 => r.eddies = on,
            2 => r.ashore = on,
            _ => return,
        }
        if r != self.fleet.rules {
            self.fleet.set_rules(r);
            self.rerun = true;
            self.dirty = true;
        }
    }
}

toy_kit::ios_shell!(Bottle);

impl Bottle {
    /// One slice of the warm-up: the sea loaded (off the frame), then the background and the waves' sheets
    /// painted a band at a time, then the sea's bottles drifted to now.
    fn warm_slice(&mut self, ctx: &mut Ctx) -> bool {
        if self.sea.is_none() {
            let Some(l) = self.loading.as_mut() else {
                return true;
            };
            if !l.ready() {
                return false;
            }
            match l.take() {
                Some(Ok((sea, px))) => {
                    self.stage.set_coast(&ctx.gpu, &px, sea.coast().1);
                    self.now = toy_kit::gift::now();
                    self.fleet.lay(&sea, self.now);
                    self.sea = Some(sea);
                    for (k, n) in std::mem::take(&mut self.waiting) {
                        self.launch(k, n);
                    }
                }
                Some(Err(e)) => {
                    toy_kit::log(&format!("bottle: the sea didn't load: {e}"));
                    self.loading = None;
                    return true;
                }
                None => return false,
            }
            return false;
        }
        if !self.stage.painted() {
            let u = self.uniform(0.0);
            self.stage.paint_one(&ctx.gpu, &u);
            return false;
        }
        let sea = self.sea.as_ref().expect("loaded");
        // the sea's bottles drifted to now before the toy opens: it opens already going
        self.fleet.work(sea, self.now, WARM_STEPS)
    }
}
