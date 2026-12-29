//! The forest floor and its two satin bowerbirds: each male fetches blue things to the court in front of
//! his bower, and raids the other's court while its owner is away; a male at home flies at a raider, who
//! drops what he carries (as Wojcieszek and colleagues watched at the Bunya Mountains: decorations are
//! stolen back and forth between neighbours, most by the males with the bowers nearest). Crimson rosellas
//! cross overhead and moult blue tail feathers, the decoration stolen most of all. At the round's end a
//! female (a "green bird") comes and visits the court with the most blue.
//!
//! Everything here is in screen points; each bird belongs to a seat (`toy_kit::seats`), whose own frame
//! places its bower and court.

use toy_kit::seats::{Seat, Seats};

/// Seconds a round is collected before the female chooses.
pub const ROUND: f64 = 18.0;
/// How long before she chooses that she is seen coming.
pub const FEMALE_IN: f64 = 4.5;
/// The most things on the floor at once.
const MOST_ITEMS: usize = 40;

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 3] = [
    "Only blue counts",
    "A male at home guards his court",
    "Rosellas drop blue feathers",
];
pub const BLUE: usize = 0;
pub const GUARD: usize = 1;
pub const ROSELLAS: usize = 2;

/// What a thing on the floor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// a crimson rosella's blue tail feather
    Feather,
    /// a blue plastic bottle top
    Cap,
    /// a blue berry
    Berry,
    /// a blue flower
    Flower,
    /// a yellow leaf
    Leaf,
    /// a pale snail shell
    Shell,
}

impl Kind {
    pub fn blue(self) -> bool {
        !matches!(self, Kind::Leaf | Kind::Shell)
    }
}

/// Where a thing is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Loose,
    /// on this seat's court
    Court(usize),
    /// in this seat's bird's bill
    Bill(usize),
    /// falling from a rosella, this high (points)
    Falling(f64),
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub p: [f64; 2],
    pub kind: Kind,
    pub at: At,
    /// how it lies (radians)
    pub turn: f64,
}

/// One male.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bird {
    pub p: [f64; 2],
    /// where he's going (a finger, or his own mind)
    pub to: [f64; 2],
    pub carrying: Option<usize>,
    /// which way he faces in his seat's frame: 1 to his player's right, -1 left
    pub face: f64,
    /// speed now (points a second)
    pub speed: f64,
    /// seconds he's still shaken after being chased off
    pub stun: f64,
    /// seconds left flying at a raider
    pub lunge: f64,
    /// how much he's displaying (0..1): puffed, wings flicking
    pub dance: f64,
    /// a played seat's bird follows a finger; otherwise he plays himself
    pub played: bool,
    /// the clock when his player last touched
    pub touched: f64,
    /// the next time he thinks again (himself)
    pub think: f64,
}

/// The female: coming, waiting at the middle, or visiting a court.
#[derive(Clone, Copy, Debug)]
pub struct Female {
    pub p: [f64; 2],
    pub to: [f64; 2],
    pub visiting: Option<usize>,
    pub face: f64,
}

/// A rosella crossing overhead.
#[derive(Clone, Copy, Debug)]
pub struct Rosella {
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// where it lets its feather go (along its way across)
    pub drop_x: f64,
    pub dropped: bool,
    pub flap: f64,
}

/// What happened, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// a thing laid on a court: whose, and how many blue things it holds now
    Placed { seat: usize, count: usize },
    /// a thing picked up off the floor
    Picked { seat: usize },
    /// a thing taken off the other's court
    Stole { seat: usize },
    /// a raider chased off: by whom
    Chased { seat: usize },
    /// a rosella's feather let go
    Moult,
    /// the bell with the courts level: she waits for one to lead
    Waits,
    /// the female seen coming
    Arrive,
    /// she chose a court (None: neither)
    Chose(Option<usize>),
}

/// A seat's bower and court, in that seat's frame (points from its left and its edge).
#[derive(Clone, Copy, Debug)]
pub struct Bower {
    pub seat: Seat,
    /// the avenue's middle
    pub bower: [f64; 2],
    /// the court's middle, and its half-width and half-depth
    pub court: [f64; 2],
    pub reach: [f64; 2],
}

impl Bower {
    fn of(seat: Seat) -> Bower {
        let [w, h] = seat.size();
        let d = h.min(w * 1.25);
        Bower {
            seat,
            bower: [w * 0.5, d * 0.22],
            court: [w * 0.5, d * 0.50],
            reach: [(w * 0.27).min(d * 0.4), d * 0.12],
        }
    }
    /// How far into the court a screen point is (1 at its rim).
    pub fn inside(&self, p: [f64; 2]) -> f64 {
        let q = self.seat.to_local(p);
        let dx = (q[0] - self.court[0]) / self.reach[0];
        let dy = (q[1] - self.court[1]) / self.reach[1];
        (dx * dx + dy * dy).sqrt()
    }
    pub fn court_pt(&self) -> [f64; 2] {
        self.seat.to_screen(self.court)
    }
    pub fn bower_pt(&self) -> [f64; 2] {
        self.seat.to_screen(self.bower)
    }
    /// A place on the court, `u` -1..1 across and `v` -1..1 deep.
    pub fn on_court(&self, u: f64, v: f64) -> [f64; 2] {
        self.seat.to_screen([
            self.court[0] + u * self.reach[0] * 0.85,
            self.court[1] + v * self.reach[1] * 0.8,
        ])
    }
}

/// A small seeded random source.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

pub struct Game {
    pub seats: Seats,
    pub size: [f64; 2],
    pub bowers: [Bower; 2],
    pub birds: [Bird; 2],
    pub items: Vec<Item>,
    pub female: Option<Female>,
    pub rosellas: Vec<Rosella>,
    pub on: [bool; 3],
    pub events: Vec<Ev>,
    /// when the next rosella comes (seconds of the clock)
    pub(crate) next_rosella: f64,
    pub(crate) rng: Rng,
    pub t: f64,
    /// the floor's own seed (each round's layout is drawn from it and the round's number)
    pub seed: u64,
    /// no one is playing: both birds play themselves keenly (before a match; in a match a bird no one
    /// has played is a weaker one, so one player alone can beat him with effort)
    pub alone: bool,
    /// the bell has gone with the courts level: since when she has waited at the middle for one to lead
    pub waiting: Option<f64>,
}

/// Which of two counts leads: 0, 1, or None when level.
fn lead(a: usize, b: usize) -> Option<usize> {
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => Some(0),
        std::cmp::Ordering::Less => Some(1),
        std::cmp::Ordering::Equal => None,
    }
}

pub(crate) fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Game {
    pub fn new(size: [f64; 2]) -> Game {
        let seats = Seats::facing(2, size);
        let bowers = [Bower::of(*seats.seat(0)), Bower::of(*seats.seat(1))];
        let mut g = Game {
            seats,
            size,
            bowers,
            birds: [Bird::default(); 2],
            items: Vec::with_capacity(MOST_ITEMS),
            female: None,
            rosellas: Vec::with_capacity(4),
            on: [true; 3],
            events: Vec::with_capacity(32),
            next_rosella: 1.2,
            rng: Rng::new(0xB0E5),
            t: 0.0,
            seed: 0,
            alone: true,
            waiting: None,
        };
        g.reset(0);
        g
    }

    /// The screen changed: the seats and bowers laid out again, everything kept where it is in its seat.
    pub fn resize(&mut self, size: [f64; 2]) {
        let old = self.bowers;
        self.size = size;
        self.seats.resize(size);
        self.bowers = [
            Bower::of(*self.seats.seat(0)),
            Bower::of(*self.seats.seat(1)),
        ];
        let carry = |p: [f64; 2]| -> [f64; 2] {
            // through the half it was in: its place in that seat's frame, scaled to the new seat
            let i = usize::from(old[1].seat.contains(p));
            let (a, b) = (old[i].seat, self.bowers[i].seat);
            let q = a.to_local(p);
            let (sa, sb) = (a.size(), b.size());
            b.to_screen([q[0] / sa[0].max(1.0) * sb[0], q[1] / sa[1].max(1.0) * sb[1]])
        };
        for it in &mut self.items {
            it.p = carry(it.p);
        }
        for b in &mut self.birds {
            b.p = carry(b.p);
            b.to = carry(b.to);
        }
        if let Some(f) = self.female.as_mut() {
            f.p = carry(f.p);
            f.to = carry(f.to);
        }
        self.rosellas.clear();
    }

    pub(crate) fn add(&mut self, p: [f64; 2], kind: Kind, at: At) {
        if self.items.len() < MOST_ITEMS {
            let turn = self.rng.unit() * std::f64::consts::TAU;
            self.items.push(Item { p, kind, at, turn });
        }
    }

    /// Whether a thing counts for the female (and is worth taking).
    pub fn wanted(&self, k: Kind) -> bool {
        k.blue() || !self.on[BLUE]
    }

    /// How many things on a seat's court count.
    pub fn count(&self, s: usize) -> usize {
        self.items
            .iter()
            .filter(|i| i.at == At::Court(s) && self.wanted(i.kind))
            .count()
    }

    /// Whether a bird is at home on his court, and so guarding it.
    pub fn home(&self, s: usize) -> bool {
        let b = &self.birds[s];
        b.stun <= 0.0 && self.bowers[s].inside(b.p) < 1.5
    }

    /// One step of the floor: `play` says whether the birds may fetch (a round on, or the toy playing
    /// itself); `clock` is the toy's.
    pub fn run(&mut self, dt: f64, clock: f64, play: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.t = clock;
        for s in 0..2 {
            if play {
                self.think(s);
            }
            self.fly(s, dt);
        }
        if play {
            for s in 0..2 {
                self.fetch(s);
            }
            self.guard();
        }
        self.rosellas(dt);
        self.fall(dt);
        self.female_step(dt);
        // a thing in a bill goes where the bill goes
        for s in 0..2 {
            if let Some(i) = self.birds[s].carrying {
                let p = self.bill(s);
                if let Some(it) = self.items.get_mut(i) {
                    it.p = p;
                }
            }
        }
    }

    /// Where a bird's bill is (screen points), facing as he faces in his seat.
    pub fn bill(&self, s: usize) -> [f64; 2] {
        let b = &self.birds[s];
        let seat = &self.bowers[s].seat;
        let q = seat.to_local(b.p);
        seat.to_screen([q[0] + 22.0 * b.face, q[1] + 12.0])
    }

    /// A bird flies to where he's going: a played bird fast after the finger, one playing himself slower.
    fn fly(&mut self, s: usize, dt: f64) {
        let lunge_to = (self.birds[s].lunge > 0.0).then(|| self.birds[1 - s].p);
        let pace = self.mind().pace;
        let b = &mut self.birds[s];
        b.stun = (b.stun - dt).max(0.0);
        b.lunge = (b.lunge - dt).max(0.0);
        b.dance = (b.dance - dt * 0.6).max(0.0);
        let to = lunge_to.unwrap_or(b.to);
        let most = match (lunge_to.is_some(), b.played) {
            (true, _) => 720.0,
            (false, true) => 640.0,
            (false, false) => pace,
        };
        let d = [to[0] - b.p[0], to[1] - b.p[1]];
        let l = d[0].hypot(d[1]);
        let step = (l * (1.0 - (-dt * 10.0).exp())).min(most * dt);
        if l > 1e-6 && l.is_finite() {
            b.p = [b.p[0] + d[0] / l * step, b.p[1] + d[1] / l * step];
        }
        b.speed = if dt > 0.0 { step / dt } else { 0.0 };
        let seat = &self.bowers[s].seat;
        let across = seat.to_local(to)[0] - seat.to_local(b.p)[0];
        if across.abs() > 4.0 {
            b.face = across.signum();
        }
        let w = self.size;
        b.p = [b.p[0].clamp(8.0, w[0] - 8.0), b.p[1].clamp(8.0, w[1] - 8.0)];
    }

    /// A bird picks up what's at his feet, or lays what he carries on his own court.
    fn fetch(&mut self, s: usize) {
        if self.birds[s].stun > 0.0 {
            return;
        }
        let o = 1 - s;
        if let Some(i) = self.birds[s].carrying {
            if self.bowers[s].inside(self.birds[s].p) < 0.95 {
                let p = self.laid(s, i);
                self.items[i].p = p;
                self.items[i].at = At::Court(s);
                self.birds[s].carrying = None;
                self.birds[s].dance = 0.5;
                let count = self.count(s);
                self.events.push(Ev::Placed { seat: s, count });
            }
            return;
        }
        let bill = self.bill(s);
        let p = self.birds[s].p;
        let guarded = self.on[GUARD] && self.home(o);
        let pick = self.items.iter().position(|it| {
            let near = dist(it.p, p).min(dist(it.p, bill)) < 24.0;
            let free = it.at == At::Loose || (it.at == At::Court(o) && !guarded);
            near && free && self.wanted(it.kind)
        });
        if let Some(i) = pick {
            let stolen = self.items[i].at == At::Court(o);
            self.items[i].at = At::Bill(s);
            self.birds[s].carrying = Some(i);
            self.events.push(if stolen {
                Ev::Stole { seat: s }
            } else {
                Ev::Picked { seat: s }
            });
        }
    }

    /// Where a carried thing is laid: where the bird is, held inside his court.
    fn laid(&mut self, s: usize, i: usize) -> [f64; 2] {
        let b = self.bowers[s];
        let q = b.seat.to_local(self.items[i].p);
        let dx = (q[0] - b.court[0]) / (b.reach[0] * 0.85);
        let dy = (q[1] - b.court[1]) / (b.reach[1] * 0.8);
        // laid a little in from where he came onto the court, so the hoard spreads over it
        let r = dx.hypot(dy).max(1e-6);
        let k = 0.25 + 0.5 * self.rng.unit();
        b.on_court(
            dx / r * k + 0.15 * self.rng.signed(),
            dy / r * k + 0.25 * self.rng.signed(),
        )
    }

    /// A male at home flies at a raider on his court; caught, the raider drops what he carries and flees.
    fn guard(&mut self) {
        if !self.on[GUARD] {
            return;
        }
        for g in 0..2 {
            let r = 1 - g;
            let raider_in = self.bowers[g].inside(self.birds[r].p) < 1.25;
            if self.birds[g].lunge <= 0.0 && self.home(g) && raider_in && self.birds[r].stun <= 0.0
            {
                self.birds[g].lunge = 0.8;
            }
            if self.birds[g].lunge > 0.0 && dist(self.birds[g].p, self.birds[r].p) < 28.0 {
                self.chase_off(g, r);
            }
        }
    }

    fn chase_off(&mut self, g: usize, r: usize) {
        self.birds[g].lunge = 0.0;
        self.birds[g].to = self.bowers[g].court_pt();
        self.birds[g].dance = 0.8;
        // the raider flung back toward the middle, shaken a moment
        let b = self.bowers[g];
        let q = b.seat.to_local(self.birds[r].p);
        let back = b.seat.to_screen([q[0], b.court[1] + b.reach[1] * 2.6]);
        if let Some(i) = self.birds[r].carrying.take() {
            // he lets it go as he flees: it falls off the court, anyone's who picks it up
            let it = &mut self.items[i];
            it.at = At::Loose;
            it.p = [
                it.p[0] + (back[0] - it.p[0]) * 0.6,
                it.p[1] + (back[1] - it.p[1]) * 0.6,
            ];
        }
        let rb = &mut self.birds[r];
        rb.p = [
            rb.p[0] + (back[0] - rb.p[0]) * 0.35,
            rb.p[1] + (back[1] - rb.p[1]) * 0.35,
        ];
        rb.to = back;
        rb.stun = 0.7;
        self.events.push(Ev::Chased { seat: g });
    }

    /// Rosellas cross the middle now and then; one lets a blue tail feather go.
    fn rosellas(&mut self, dt: f64) {
        // they cross along the line where the halves meet: across an upright phone, down one on its side
        let [w, h] = self.size;
        let along = usize::from(h < w);
        let span = self.size[along];
        if self.on[ROSELLAS] && self.t >= self.next_rosella && self.rosellas.len() < 3 {
            let off = 0.18 * self.rng.signed();
            let drop = 0.25 + 0.5 * self.rng.unit();
            self.launch(off, drop, None);
            self.next_rosella = self.t + 3.0 + 3.0 * self.rng.unit();
        }
        if self.next_rosella > self.t + 10.0 || !self.next_rosella.is_finite() {
            self.next_rosella = self.t + 3.0;
        }
        let mut drops = [None; 3];
        for (k, r) in self.rosellas.iter_mut().enumerate() {
            r.p = [r.p[0] + r.v[0] * dt, r.p[1] + r.v[1] * dt];
            r.flap += dt * 7.0;
            let (x, vx) = (r.p[along], r.v[along]);
            let past = (vx > 0.0 && x > r.drop_x) || (vx < 0.0 && x < r.drop_x);
            if !r.dropped && past {
                r.dropped = true;
                drops[k] = Some(r.p);
            }
        }
        for p in drops.into_iter().flatten() {
            if self.on[ROSELLAS] {
                self.add(p, Kind::Feather, At::Falling(70.0));
                self.events.push(Ev::Moult);
            }
        }
        self.rosellas
            .retain(|r| r.p[along] > -60.0 && r.p[along] < span + 60.0);
    }

    /// Falling feathers drift down and lie where they land.
    fn fall(&mut self, dt: f64) {
        let t = self.t;
        for it in &mut self.items {
            if let At::Falling(h) = it.at {
                let h = h - dt * 38.0;
                it.p[0] += (t * 2.3 + it.turn).sin() * dt * 30.0;
                it.turn += dt * 1.5;
                it.at = if h <= 0.0 { At::Loose } else { At::Falling(h) };
            }
        }
    }

    /// The female comes in, waits at the middle, and at the round's end visits the court with most blue.
    pub fn bring_female(&mut self) {
        if self.female.is_some() {
            return;
        }
        let [w, h] = self.size;
        let from_left = self.rng.unit() < 0.5;
        let mid = [w * 0.5, h * 0.5];
        // (landscape: the seats are left and right, she comes in from the top)
        let start = if h >= w {
            [if from_left { -30.0 } else { w + 30.0 }, h * 0.46]
        } else {
            [w * 0.46, -30.0]
        };
        self.female = Some(Female {
            p: start,
            to: mid,
            visiting: None,
            face: if from_left { 1.0 } else { -1.0 },
        });
        self.events.push(Ev::Arrive);
    }

    /// She chooses: the seat with more of what counts, or None for a tie.
    pub fn choose(&mut self) -> Option<usize> {
        let w = lead(self.count(0), self.count(1));
        self.choose_for(w)
    }

    /// She has waited as long as she will with the courts level: she goes by everything on them, blue or
    /// not, and if those are level too, by her own fancy (a coin: neither player's doing).
    pub fn choose_at_last(&mut self) -> Option<usize> {
        let all = |s: usize| self.items.iter().filter(|i| i.at == At::Court(s)).count();
        let w = self
            .choose_lead()
            .or_else(|| lead(all(0), all(1)))
            .or_else(|| Some(usize::from(self.rng.unit() < 0.5)));
        self.choose_for(w)
    }

    fn choose_lead(&self) -> Option<usize> {
        lead(self.count(0), self.count(1))
    }

    /// She visits seat `w`'s court (None: neither, and she leaves).
    pub fn choose_for(&mut self, w: Option<usize>) -> Option<usize> {
        self.bring_female();
        if let Some(f) = self.female.as_mut() {
            f.visiting = w;
            match w {
                Some(s) => f.to = self.bowers[s].on_court(-0.45, -0.35),
                // neither court has more: she leaves the way she was going
                None => {
                    let [sw, sh] = self.size;
                    f.to = if sh >= sw {
                        [if f.face > 0.0 { sw + 40.0 } else { -40.0 }, f.p[1]]
                    } else {
                        [f.p[0], sh + 40.0]
                    };
                }
            }
        }
        for s in 0..2 {
            // home; the chosen one to his court's side, to dance to her
            self.birds[s].to = if w == Some(s) {
                self.bowers[s].on_court(0.35, -0.1)
            } else {
                self.bowers[s].court_pt()
            };
            self.birds[s].lunge = 0.0;
        }
        self.events.push(Ev::Chose(w));
        w
    }

    fn female_step(&mut self, dt: f64) {
        let visiting = match self.female.as_mut() {
            Some(f) => {
                let d = [f.to[0] - f.p[0], f.to[1] - f.p[1]];
                let l = d[0].hypot(d[1]);
                let step = (l * (1.0 - (-dt * 3.0).exp())).min(420.0 * dt);
                if l > 1e-6 {
                    f.p = [f.p[0] + d[0] / l * step, f.p[1] + d[1] / l * step];
                    if d[0].abs() > 2.0 {
                        f.face = d[0].signum();
                    }
                }
                f.visiting
            }
            None => None,
        };
        // the chosen male displays to her: puffed, wings flicking, a decoration held up
        if let (Some(s), Some(f)) = (visiting, self.female) {
            let seat = self.bowers[s].seat;
            let across = seat.to_local(f.p)[0] - seat.to_local(self.birds[s].p)[0];
            let b = &mut self.birds[s];
            b.dance = 1.0;
            if across.abs() > 3.0 {
                b.face = across.signum();
            }
        }
    }

    /// A finger steers a seat's bird (or lets him go home).
    pub fn steer(&mut self, s: usize, to: Option<[f64; 2]>, clock: f64) {
        let home = self.bowers[s].court_pt();
        let b = &mut self.birds[s];
        b.played = true;
        b.touched = clock;
        b.to = to.unwrap_or(home);
    }

    /// A finger held down keeps its seat its player's.
    pub fn held(&mut self, clock: f64, held: [bool; 2]) {
        for (s, b) in self.birds.iter_mut().enumerate() {
            if held[s] {
                b.touched = clock;
            }
        }
    }

    pub fn take_events(&mut self) -> Vec<Ev> {
        std::mem::take(&mut self.events)
    }

    /// Everything held to its bounds (after a restore or a storm of fingers).
    pub fn sane(&mut self) {
        let [w, h] = self.size;
        let fix = |p: &mut [f64; 2]| {
            if !(p[0].is_finite() && p[1].is_finite()) {
                *p = [w * 0.5, h * 0.5];
            }
            p[0] = p[0].clamp(-80.0, w + 80.0);
            p[1] = p[1].clamp(-80.0, h + 80.0);
        };
        for b in &mut self.birds {
            fix(&mut b.p);
            fix(&mut b.to);
            if b.carrying.is_some_and(|i| i >= self.items.len()) {
                b.carrying = None;
            }
        }
        for it in &mut self.items {
            fix(&mut it.p);
        }
    }
}
