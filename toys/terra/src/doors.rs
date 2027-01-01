//! The lights on Terra's Earth: one for each toy it holds, at the place where the toy is real. Every light is
//! the same plain light of its toy's colour (painting-company row 355: a new toy needs only its place, its
//! colour and its postcard's words, `places.rs`). Lights that would touch from afar gather into one, which
//! shows how many it holds as small dots of their colours round it; pinched closer, or touched, they part.
//! From afar a light glints now and then; touched, it stirs.

use std::sync::Arc;
use toy_kit::paint::Painter;
use toy_kit::{Assets, Ctx, Globe, LonLat};

use crate::rooms::Room;

mod crowd;
mod dozen;
pub use dozen::OPEN_AT;
mod fan;
mod far_lands;
mod fresh;
pub use fan::FAN_AT;
mod kept;
mod places;
pub mod play;
mod together;
pub use places::doors;

pub type Opener = fn(&Ctx, &Arc<dyn Assets>) -> anyhow::Result<Box<dyn Room>>;

pub struct Door {
    pub id: &'static str,
    /// Its toy's name (its postcard's heading; VoiceOver says it).
    pub name: &'static str,
    /// Where it is, in words (its postcard's second line).
    pub place: &'static str,
    /// What it is, in one short line (its postcard's third).
    pub line: &'static str,
    /// Where the light is: where the toy is real.
    pub at: [f64; 2],
    pub tint: [f32; 3],
    /// Its note when touched (a pentatonic degree).
    pub degree: i32,
    pub open: Opener,
    /// Its toy's museum card (`<toy>::museum`, as `Toy::museum` gives it), for the wings' globes: each label
    /// says where its work comes from (`Exhibit::at`), and in that wing the light stands there.
    pub museum: fn() -> Vec<toy_kit::info::Exhibit>,
}

/// Lights that would come closer than this many of their sizes gather into one.
const GATHER: f64 = 2.6;

/// A light as shown: one toy's, or several gathered (`doors` holds them, nearest the middle first).
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub doors: Vec<usize>,
    /// Where it is on screen (points) and how far it faces the reader.
    pub at: [f64; 2],
    pub facing: f64,
}

/// What a touch found.
pub enum Hit {
    Door(usize),
    /// Several gathered: the place to come down toward (their middle).
    Many(LonLat),
    /// Several gathered that no nearness parts (`NEIGHBOURS`): each touch raises the next one's card.
    Neighbours(Vec<usize>),
}

/// Lights closer than this many degrees of arc stay gathered even at the nearest the Earth comes (a toy's
/// light 15 km from another's), so their gathering hands out their cards in turn instead of coming nearer.
const NEIGHBOURS: f64 = 1.0;
/// In a wing of the museum, lights this close are one city's (a film studio's, a lab's, a city's makers): their
/// gathering hands out its cards in turn as the toys of one place do, never parting however near the Earth comes.
const ONE_CITY: f64 = 2.5;

/// The lights' life: their glints, a touch's stir, a bare tap's ring.
pub struct Life {
    pub doors: Vec<Door>,
    glint_at: Vec<f64>,
    stir_at: Vec<f64>,
    /// Bare taps: where (lon, lat) and when.
    rings: Vec<(LonLat, f64)>,
    /// The light that beckons until the first touch (Terra sets it at launch).
    pub beckon: Option<usize>,
    /// Lights whose toys an update brought and that have not been opened yet (`fresh`).
    new: Vec<bool>,
    /// Toys known before, which this build's map no longer holds (kept in the saved list).
    away: Vec<String>,
    /// The museum's wing shown, and each light's place in every wing (`Kind::ALL`'s order) and now.
    pub halls: crate::halls::Halls,
    pub wings: Vec<[[f64; 2]; crate::halls::WINGS]>,
    now: Vec<[f64; 2]>,
    /// Whether each light has a place in every wing (only games have one in Games), and how far it shows now.
    present: Vec<[bool; crate::halls::WINGS]>,
    seen: Vec<f64>,
    /// Each light's card's words in every wing (`halls::words`).
    words: Vec<[[&'static str; 3]; crate::halls::WINGS]>,
    /// Who each toy is for (`play.rs`): its light shows it.
    pub company: Vec<play::Company>,
    /// The day's bright dozen (`dozen.rs`).
    dozen: Option<Vec<bool>>,
    /// The day it is for.
    day: Option<u64>,
    /// A spin stopped (`find.rs`): where the fingers stopped it, the light it picked, and when: a thread of
    /// that light's colour runs from each finger to it, and fades.
    pub thread: Option<(Vec<LonLat>, usize, f64)>,
    /// The reader's own constellation (`kept.rs`): the toys they loved or kept coming back to, in the order
    /// its gold line joins them.
    pub kept: Vec<usize>,
    /// The new lights wearing the gold mark now: a few at a time, spread round the Earth (`fresh.rs`).
    ringed: Vec<bool>,
    /// A crowd of one place fanned out round it (`fan.rs`).
    pub fan: Option<fan::Fan>,
}

impl Default for Life {
    fn default() -> Self {
        Self::new()
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Each light's place and card words in every wing of the museum (`Kind::ALL`'s order), from its toy's labels.
/// And whether it has a light there at all (`halls::present`).
type Wings = (
    Vec<[[f64; 2]; crate::halls::WINGS]>,
    Vec<[[&'static str; 3]; crate::halls::WINGS]>,
    Vec<[bool; crate::halls::WINGS]>,
);
fn in_every_wing(doors: &[Door]) -> Wings {
    let mut wings = Wings::default();
    for d in doors {
        let m = (d.museum)();
        let together = play::company(d.id).together();
        let all = toy_kit::info::Kind::ALL;
        wings.0.push(all.map(|k| crate::halls::spot(d, &m, k)));
        wings.1.push(all.map(|k| crate::halls::words(d, &m, k)));
        wings
            .2
            .push(all.map(|k| crate::halls::present(&m, k, together)));
    }
    wings
}

impl Life {
    pub fn new() -> Life {
        let doors = doors();
        let n = doors.len();
        let (wings, words, present) = in_every_wing(&doors);
        let mut life = Life {
            company: doors.iter().map(|d| play::company(d.id)).collect(),
            dozen: None,
            day: None,
            thread: None,
            kept: Vec::new(),
            ringed: vec![false; n],
            fan: None,
            words,
            present,
            seen: vec![1.0; n],
            now: doors.iter().map(|d| d.at).collect(),
            halls: Default::default(),
            wings,
            doors,
            glint_at: (0..n).map(|i| 1.5 + i as f64 * 1.37).collect(),
            stir_at: vec![-100.0; n],
            rings: Vec::new(),
            beckon: None,
            new: vec![false; n],
            away: Vec::new(),
        };
        life.pick_dozen();
        life
    }

    /// The lights' own lists made to fit `doors` again (a test that adds lights: `scale_tests.rs`).
    #[cfg(test)]
    pub(crate) fn fit(&mut self) {
        let n = self.doors.len();
        self.glint_at = (0..n).map(|i| 1.5 + i as f64 * 1.37).collect();
        self.stir_at = vec![-100.0; n];
        self.new = vec![false; n];
        self.ringed = vec![false; n];
        self.kept.clear();
        self.fan = None;
        self.company = self.doors.iter().map(|d| play::company(d.id)).collect();
        (self.wings, self.words, self.present) = in_every_wing(&self.doors);
        self.seen = vec![1.0; n];
        self.now = self.doors.iter().map(|d| d.at).collect();
        self.pick_dozen();
    }

    pub fn update(&mut self, t: f64, dt: f64) {
        self.rings.retain(|r| t - r.1 < 1.6);
        self.fan_step(dt);
        self.dozen_step();
        let n = self.doors.len();
        for (i, w) in self.wings.iter().enumerate() {
            self.now[i] = self.halls.now(t, i, n, w);
            self.seen[i] = self.halls.seen(t, i, n, &self.present[i]);
        }
        for (i, g) in self.glint_at.iter_mut().enumerate() {
            if t > *g + 1.4 {
                *g = t + 8.0 + (i as f64 * 1.9) % 5.0;
            }
        }
    }

    pub fn stir(&mut self, i: usize, t: f64) {
        self.stir_at[i] = t;
    }

    pub fn glint(&mut self, i: usize, t: f64) {
        self.glint_at[i] = t;
    }

    pub fn ring(&mut self, at: LonLat, t: f64) {
        self.rings.push((at, t));
    }

    /// Where light `i` is on the Earth now (longitude, latitude): its toy's place, or in a wing of the museum
    /// where its label there comes from (`halls`), or on its way between.
    pub fn at(&self, i: usize) -> [f64; 2] {
        self.now[i]
    }

    /// How close lights are to stay gathered however near the Earth comes (`NEIGHBOURS`; `ONE_CITY` in a wing).
    fn neighbours(&self) -> f64 {
        if self.halls.kind == toy_kit::info::Kind::Place {
            NEIGHBOURS
        } else {
            ONE_CITY
        }
    }

    /// Whether any light has a place in wing `kind`.
    pub fn lit_in(&self, kind: toy_kit::info::Kind) -> bool {
        let w = crate::halls::wing(kind);
        self.present.iter().any(|p| p[w])
    }

    /// Whether light `i` has a place in the wing shown (in Games, only a game's).
    pub fn here_now(&self, i: usize) -> bool {
        self.present[i][crate::halls::wing(self.halls.kind)]
    }

    /// Light `i`'s card's words in the wing shown (its name, place and line in Place).
    pub fn words(&self, i: usize) -> [&'static str; 3] {
        self.words[i][crate::halls::wing(self.halls.kind)]
    }

    /// Where light `i` is on screen (points) and how far it faces the reader.
    pub fn spot(&self, globe: &Globe, i: usize) -> ([f64; 2], f64) {
        let d = self.at(i);
        let (p, f) = globe.project(LonLat::new(d[0], d[1]));
        // a light with no place in the wing shown (a toy that is no game, in Games) fades out and can't be touched
        (p, f * self.seen[i])
    }

    /// The light's size, points: grows a little as the reader comes closer, and with the screen (the reading
    /// scale twice: a big screen's Earth is held farther off and is larger, and its lights must read from
    /// across it as a phone's do; painting-company row 246).
    pub fn size(globe: &Globe) -> f64 {
        11.0 * globe.reading().powi(2) * globe.camera.zoom.clamp(1.0, 5.0).sqrt()
    }

    /// The lights as shown now, those facing the reader: each toy's alone, unless lights would touch, when
    /// they gather into one at their middle (`GATHER`), the gathering taken greedily from the light nearest the
    /// middle of the screen outward so the one the reader looks at keeps its place.
    pub fn shown(&self, globe: &Globe) -> Vec<Shown> {
        let view = globe.view();
        let mid = [
            view.width as f64 / view.ppp / 2.0,
            view.height as f64 / view.ppp / 2.0,
        ];
        let mut lit: Vec<(usize, [f64; 2], f64)> = (0..self.doors.len())
            .map(|i| {
                let (p, f) = self.spot(globe, i);
                (i, p, f)
            })
            .filter(|&(i, _, f)| {
                f > 0.3
                    && !self.fan.as_ref().is_some_and(|w| w.doors.contains(&i))
                    && !self.faint(globe, i)
            })
            .collect();
        let dist = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        lit.sort_by(|a, b| dist(a.1, mid).total_cmp(&dist(b.1, mid)));
        let room = Self::size(globe) * GATHER;
        let mut out: Vec<Shown> = Vec::new();
        for (i, p, f) in lit {
            match out.iter_mut().find(|s| dist(s.at, p) < room) {
                Some(s) => {
                    let n = s.doors.len() as f64;
                    s.at = [
                        (s.at[0] * n + p[0]) / (n + 1.0),
                        (s.at[1] * n + p[1]) / (n + 1.0),
                    ];
                    s.facing = s.facing.min(f);
                    s.doors.push(i);
                }
                None => out.push(Shown {
                    doors: vec![i],
                    at: p,
                    facing: f,
                }),
            }
        }
        out.extend(self.fan_shown(globe));
        out
    }

    /// What is under a point: the nearest light within reach (its own size, at least a fingertip's 30 points
    /// at the reading scale), a toy's or a gathering's.
    pub fn hit(&self, globe: &Globe, p: [f64; 2]) -> Option<Hit> {
        let reach = (Self::size(globe) * 1.8).max(30.0 * globe.reading());
        let s = self
            .shown(globe)
            .into_iter()
            .filter(|s| s.facing > 0.35)
            .map(|s| {
                let d = (s.at[0] - p[0]).hypot(s.at[1] - p[1]);
                (s, d)
            })
            .filter(|(s, d)| *d < reach * if s.doors.len() > 1 { 1.3 } else { 1.0 })
            .min_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        if s.doors.len() == 1 {
            return Some(Hit::Door(s.doors[0]));
        }
        let arc = |a: usize, b: usize| {
            let (p, q) = (self.at(a), self.at(b));
            let (p, q) = (
                LonLat::new(p[0], p[1]).to_xyz(),
                LonLat::new(q[0], q[1]).to_xyz(),
            );
            (p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees()
        };
        if s.doors
            .iter()
            .all(|&a| s.doors.iter().all(|&b| arc(a, b) < self.neighbours()))
        {
            let mut all = s.doors.clone();
            all.sort_unstable();
            return Some(Hit::Neighbours(all));
        }
        globe.unproject(s.at[0], s.at[1]).map(Hit::Many)
    }

    /// The toy's light nearest a point among those shown alone and facing the reader.
    pub fn nearest(&self, globe: &Globe, p: [f64; 2]) -> Option<usize> {
        self.shown(globe)
            .into_iter()
            .filter(|s| s.facing > 0.35 && s.doors.len() == 1)
            .map(|s| (s.doors[0], (s.at[0] - p[0]).hypot(s.at[1] - p[1])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Every light into the painter (pixels: `k` pixels a point). `fade` dims them all; `chosen` is the light
    /// whose postcard is up (a ring round it).
    #[allow(clippy::too_many_arguments)] // a drawing call: each argument is one thing it draws with
    pub fn paint(
        &self,
        p: &mut Painter,
        globe: &Globe,
        t: f64,
        k: f64,
        fade: f64,
        reduce_motion: bool,
        chosen: Option<usize>,
    ) {
        let kf = k as f32;
        let r = Self::size(globe);
        let px = |pt: [f64; 2]| [(pt[0] * k) as f32, (pt[1] * k) as f32];
        // bare taps: a soft ripple of ink where the finger was (not gold, which means a toy not yet opened)
        for (ll, t0) in &self.rings {
            let (s, f) = globe.project(*ll);
            if f > 0.0 {
                let u = ((t - t0) / 1.6).clamp(0.0, 1.0);
                let a = (1.0 - u).powf(1.5) * smooth(0.0, 0.2, f) * 0.55;
                p.ring(
                    px(s),
                    ((6.0 + 34.0 * u) * k) as f32,
                    1.4 * kf,
                    1.0,
                    [0.16, 0.2, 0.26, a as f32],
                );
            }
        }
        self.paint_kept(p, globe, k, fade);
        self.paint_fan(p, globe, k, fade);
        self.paint_thread(p, globe, t, k, fade);
        let view = globe.view();
        let [sw, sh] = [view.width as f64 / view.ppp, view.height as f64 / view.ppp];
        for s in self.shown(globe) {
            let edge = s.at[0].min(sw - s.at[0]).min(s.at[1]).min(sh - s.at[1]);
            let vis = smooth(0.3, 0.5, s.facing) * smooth(r * 0.9, r * 1.6, edge) * fade;
            if vis <= 0.01 {
                continue;
            }
            let c = px(s.at);
            let a = vis as f32;
            if s.doors.len() > 1 {
                self.paint_many(p, &s.doors, c, r, k, a);
                // (a new toy gathered in it: the gathering wears the mark, so it is counted from afar)
                if let Some(&i) = s.doors.iter().find(|&&i| self.marked_new(i)) {
                    self.paint_new(p, i, c, r * 1.3, k, t, a, reduce_motion);
                }
                continue;
            }
            let i = s.doors[0];
            let tint = self.doors[i].tint;
            // the beckoning light (until the first touch): a slow ring breathing out of it
            if Some(i) == self.beckon && !reduce_motion {
                let ph = (t / 2.6).rem_euclid(1.0);
                let al = ((1.0 - ph).powf(1.5) * 0.7) as f32 * a;
                p.ring(
                    c,
                    ((r * (1.1 + 1.6 * ph)) * k) as f32,
                    1.6 * kf,
                    1.5,
                    [tint[0], tint[1], tint[2], al],
                );
            }
            Self::paint_light(p, c, r, k, tint, a, globe.night);
            let mark = self.company[i];
            mark.paint(p, c, r, k, tint, a, t, i, reduce_motion, chosen == Some(i));
            if chosen == Some(i) {
                p.ring(
                    c,
                    (r * 1.75 * k) as f32,
                    1.6 * kf,
                    1.0,
                    [1.0, 1.0, 1.0, 0.95 * a],
                );
            }
            self.paint_new(p, i, c, r, k, t, a, reduce_motion);
            // touched: it stirs (a ring of its colour going out)
            let u = t - self.stir_at[i];
            if (0.0..1.0).contains(&u) {
                let al = ((1.0 - u).powf(1.4) * 0.9) as f32 * a;
                p.ring(
                    c,
                    ((r * 0.6 + r * 2.6 * u) * k) as f32,
                    2.0 * kf,
                    1.5,
                    [tint[0], tint[1], tint[2], al],
                );
            }
            let gt = t - self.glint_at[i];
            if (0.0..1.3).contains(&gt) && globe.camera.zoom < 2.2 && !reduce_motion {
                Self::paint_glint(
                    p,
                    c,
                    r,
                    k,
                    (std::f64::consts::PI * gt / 1.3).sin().powi(2) as f32 * a,
                );
            }
        }
        // (the pinpricks over every light's halo, so none is smudged by a neighbour's)
        self.paint_faint(p, globe, k, fade);
    }

    /// A stopped spin's thread from the finger to the light it picked: drawn out over a quarter second, held,
    /// then fading by a second and a half.
    fn paint_thread(&self, p: &mut Painter, globe: &Globe, t: f64, k: f64, fade: f64) {
        let Some((froms, i, t0)) = self.thread.as_ref() else {
            return;
        };
        let u = t - t0;
        let (b, fb) = self.spot(globe, *i);
        if !(0.0..1.5).contains(&u) || fb <= 0.0 {
            return;
        }
        for &from in froms {
            self.paint_one_thread(p, globe.project(from), b, *i, u, k, fade);
        }
    }

    #[allow(clippy::too_many_arguments)] // a drawing call: each argument is one thing it draws with
    fn paint_one_thread(
        &self,
        p: &mut Painter,
        (a, fa): ([f64; 2], f64),
        b: [f64; 2],
        i: usize,
        u: f64,
        k: f64,
        fade: f64,
    ) {
        if fa <= 0.0 {
            return;
        }
        let grow = smooth(0.0, 0.25, u);
        let end = [a[0] + (b[0] - a[0]) * grow, a[1] + (b[1] - a[1]) * grow];
        let al = ((1.0 - smooth(0.8, 1.5, u)) * fade) as f32;
        let c = self.doors[i].tint;
        let px = |q: [f64; 2]| [(q[0] * k) as f32, (q[1] * k) as f32];
        // (its colour laid over the ground, so it reads on pale ice as on the sea, with a soft glow along it)
        let kf = k as f32;
        p.line(px(a), px(end), 1.3 * kf, 0.8, [c[0], c[1], c[2], 0.95 * al]);
        p.glow(
            px(a),
            px(end),
            2.0 * kf,
            3.0 * kf,
            [c[0], c[1], c[2], 0.35 * al],
        );
    }

    /// One plain light: a soft pale halo so it reads from across the Earth, its colour, a white rim.
    fn paint_light(
        p: &mut Painter,
        c: [f32; 2],
        r: f64,
        k: f64,
        tint: [f32; 3],
        a: f32,
        night: f32,
    ) {
        let kf = k as f32;
        p.disc(
            c,
            (r * 1.2 * k) as f32,
            (r * 1.1 * k) as f32,
            [1.0, 0.99, 0.95, 0.5 * a * (1.0 - night)],
        );
        p.disc(
            c,
            (r * 1.0 * k) as f32,
            (r * 0.9 * k) as f32,
            [tint[0], tint[1], tint[2], 0.35 * a],
        );
        p.disc(
            c,
            (r * 0.55 * k) as f32,
            1.0,
            [tint[0], tint[1], tint[2], a],
        );
        p.ring(
            c,
            (r * 0.55 * k) as f32,
            1.3 * kf,
            0.8,
            [1.0, 1.0, 1.0, 0.9 * a],
        );
    }

    /// A gathering: a pale light a little larger than one, with a small dot of each toy's colour round it.
    fn paint_many(&self, p: &mut Painter, doors: &[usize], c: [f32; 2], r: f64, k: f64, a: f32) {
        let kf = k as f32;
        // the core in its members' colours mixed, so it reads as their light, not an empty pin
        let n = doors.len().max(1) as f32;
        let mut m = [0.0f32; 3];
        for &i in doors {
            for (c, t) in m.iter_mut().zip(self.doors[i].tint) {
                *c += t / n;
            }
        }
        p.disc(
            c,
            (r * 1.5 * k) as f32,
            (r * 1.2 * k) as f32,
            [m[0], m[1], m[2], 0.4 * a],
        );
        p.disc(c, (r * 0.7 * k) as f32, 1.0, [m[0], m[1], m[2], a]);
        p.ring(
            c,
            (r * 0.7 * k) as f32,
            1.2 * kf,
            0.8,
            [1.0, 1.0, 1.0, 0.9 * a],
        );
        let n = doors.len();
        for (j, &i) in doors.iter().enumerate() {
            // (in an arc over the top, a crown of its toys, closing to a ring as they grow many)
            let step = (std::f64::consts::TAU / n as f64).min(0.9);
            let ang = -std::f64::consts::FRAC_PI_2 + step * (j as f64 - (n - 1) as f64 / 2.0);
            let q = [
                c[0] + (ang.cos() * r * 1.15 * k) as f32,
                c[1] + (ang.sin() * r * 1.15 * k) as f32,
            ];
            let t = self.doors[i].tint;
            p.disc(q, (r * 0.32 * k) as f32, 1.0, [t[0], t[1], t[2], a]);
            p.ring(
                q,
                (r * 0.32 * k) as f32,
                0.9 * kf,
                0.8,
                [1.0, 1.0, 1.0, 0.85 * a],
            );
        }
    }

    /// From afar, now and then, a glint: a soft swell of light round it, so the eye is drawn before it knows
    /// to what (no cross: still, a cross read as a sight).
    fn paint_glint(p: &mut Painter, c: [f32; 2], r: f64, k: f64, g: f32) {
        let kf = k as f32;
        p.disc(
            c,
            (r * 2.2 * k) as f32,
            (r * 1.8 * k) as f32,
            [1.0, 0.97, 0.88, 0.45 * g],
        );
        p.glow(c, c, 3.0 * kf, 4.0 * kf, [1.0, 0.95, 0.8, 0.7 * g]);
    }
}
