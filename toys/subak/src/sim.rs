//! The year on the terraces, after Lansing and Kremer's model of the subaks of Bali (American
//! Anthropologist, 1993; Lansing and Fox, Phil. Trans. R. Soc. B, 2011): a chain of subaks down one canal,
//! upstream first. Each subak plants when it chooses (here, when a finger plants it); its fields then flood,
//! grow and ripen. The water is the river's, taken upstream first, and the river follows the rains. The
//! pests (brown planthoppers, rats) breed in growing rice and, when a field is harvested or still under its
//! flood, have nowhere to live there: they move to a neighbour's growing rice if there is one, and die if
//! there is not. So neighbours who plant together starve the pests, and if everyone floods at once the
//! subaks at the bottom of the canal go dry. The harvest is the rice the pests and the drought left.
//!
//! The model's real shape is kept (water stress from upstream use, pest growth and spread between
//! neighbours, harvest reduced by both); its numbers are drawn so a year plays in about a minute
//! (SOURCES.md says which).

/// Seconds a year takes: twelve lunar months (sasih) of six seconds.
pub const YEAR: f64 = 72.0;
pub const MONTH: f64 = YEAR / 12.0;
/// A crop's stages after it is planted: the flood (the nursery and the fields under water), growing, ripening.
pub const FLOOD: f64 = 5.0;
pub const GROW: f64 = 19.0;
pub const RIPE: f64 = 6.0;
pub const CROP: f64 = FLOOD + GROW + RIPE;
/// The last moment a field can be planted and still ripen in the year.
pub const LAST_PLANT: f64 = YEAR - CROP - 4.0;
/// How long the year's end is shown before the next begins.
pub const SHOW: f64 = 7.5;
/// A harvest this good (of a perfect one) is a good harvest.
pub const GOOD: f64 = 0.5;
/// The most subaks a year has.
pub const MAX: usize = 10;

/// Water a field asks for in its flood and while growing (in floods: the river's flow at full rain is
/// `cap` of these).
const FLOOD_NEED: f64 = 1.0;
const GROW_NEED: f64 = 0.22;
/// Pests: growth in growing rice (a second), spread between growing neighbours, leaving a field with no
/// rice, dying without it, arriving from the hills, and the harm they do.
const BREED: f64 = 0.15;
const SPREAD: f64 = 0.2;
const LEAVE: f64 = 0.25;
const DIE: f64 = 0.3;
const DIE_FALLOW: f64 = 0.025;
/// pests under a field's flood drown
const DROWN: f64 = 0.5;
const ARRIVE: f64 = 0.0025;
const HARM: f64 = 0.18;

/// The rules a switch can turn off.
pub const RULES: [&str; 3] = [
    "Pests move next door",
    "Upstream drinks first",
    "The dry season comes",
];
pub const R_PESTS: usize = 0;
pub const R_UPSTREAM: usize = 1;
pub const R_RAIN: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// not yet planted: dry stubble from last year
    Fallow,
    Flood,
    Grow,
    Ripe,
    /// cut, the sheaves standing
    Cut,
}

/// How a field's year ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Gold,
    /// most of it lost to the pests
    Pests,
    /// most of it lost to the drought
    Dry,
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// when it was planted (s into the year), if it has been
    pub planted: Option<f64>,
    /// when it plants itself if no one plants it
    pub own: f64,
    /// pests, 0..1 of what the rice can hold
    pub pests: f64,
    /// the pests' harm and the drought's so far, 0..1 each
    pub harm: f64,
    pub dry: f64,
    /// the water it asked for and got this step (0..1 of its need), for the eye and the ear
    pub got: f64,
    pub need: f64,
    /// water standing in it, 0..1 (follows what it gets)
    pub wet: f64,
    /// pests that left it this step toward each neighbour (up, down), for the planthoppers drawn crossing
    pub moved: [f64; 2],
    /// all the pests it has sent its neighbours this year (the out-of-step field a loss is traced to)
    pub sent: f64,
}

impl Field {
    fn new(own: f64) -> Field {
        Field {
            planted: None,
            own,
            pests: 0.0,
            harm: 0.0,
            dry: 0.0,
            got: 1.0,
            need: 0.0,
            wet: 0.0,
            moved: [0.0; 2],
            sent: 0.0,
        }
    }
    pub fn stage(&self, t: f64) -> Stage {
        match self.planted {
            None => Stage::Fallow,
            Some(p) if t < p + FLOOD => Stage::Flood,
            Some(p) if t < p + FLOOD + GROW => Stage::Grow,
            Some(p) if t < p + CROP => Stage::Ripe,
            Some(_) => Stage::Cut,
        }
    }
    /// 0..1 through its current stage
    pub fn into(&self, t: f64) -> f64 {
        let Some(p) = self.planted else { return 0.0 };
        let a = t - p;
        let u = if a < FLOOD {
            a / FLOOD
        } else if a < FLOOD + GROW {
            (a - FLOOD) / GROW
        } else if a < CROP {
            (a - FLOOD - GROW) / RIPE
        } else {
            (a - CROP) / 4.0
        };
        u.clamp(0.0, 1.0)
    }
    fn host(&self, t: f64) -> bool {
        matches!(self.stage(t), Stage::Grow | Stage::Ripe)
    }
    /// The harvest, 0..1 of a perfect one.
    pub fn harvest(&self) -> f64 {
        ((1.0 - self.harm.min(1.0)) * (1.0 - self.dry.min(1.0))).clamp(0.0, 1.0)
    }
    pub fn end(&self) -> End {
        if self.harvest() >= GOOD {
            End::Gold
        } else if self.harm >= self.dry {
            End::Pests
        } else {
            End::Dry
        }
    }
}

/// What a year is like.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub n: usize,
    /// the river at full rain, in floods
    pub cap: f64,
    /// a dry year: the rains end two months early and are thinner
    pub dry: bool,
    /// a subak whose stubble still holds pests when the year begins (and how many)
    pub pests_in: Option<(usize, f64)>,
}

impl Kind {
    /// The year for the `level`th go (0 the first), from `seed`: more subaks, a dry year, pests already in.
    pub fn of(level: u32, seed: u64) -> Kind {
        let mut r = Rng::new(seed ^ 0x5B4C);
        match level {
            0 => Kind {
                n: 5,
                cap: 6.5,
                dry: false,
                pests_in: None,
            },
            1 => Kind {
                n: 6,
                cap: 3.6,
                dry: false,
                pests_in: None,
            },
            2 => Kind {
                n: 7,
                cap: 4.4,
                dry: false,
                pests_in: Some((2 + r.below(3), 0.35)),
            },
            3 => Kind {
                n: 7,
                cap: 4.0,
                dry: true,
                pests_in: None,
            },
            _ => {
                let n = (7 + level as usize / 2 + r.below(2)).min(MAX);
                let dry = r.unit() < 0.45;
                let pests = r.unit() < 0.6;
                Kind {
                    n,
                    cap: n as f64 * (0.5 + 0.12 * r.unit()) + if dry { 0.6 } else { 0.0 },
                    dry,
                    pests_in: pests.then(|| (1 + r.below(n - 2), 0.3 + 0.15 * r.unit())),
                }
            }
        }
    }
}

/// The year.
#[derive(Clone, Debug)]
pub struct Year {
    pub kind: Kind,
    pub fields: Vec<Field>,
    /// seconds into the year
    pub t: f64,
    /// the river now (floods), following the rain with a lag
    pub river: f64,
    pub on: [bool; 3],
    /// when the year was settled (every field cut), if it has been
    pub done: Option<f64>,
    /// what happened this step, for the sound and the eye
    pub events: Vec<Event>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Planted {
        i: usize,
        by_hand: bool,
    },
    Harvest {
        i: usize,
        end: End,
        yield_: f64,
    },
    /// every field is cut: the year's verdict
    Settled {
        gold: bool,
    },
}

impl Year {
    pub fn new(kind: Kind, seed: u64) -> Year {
        let mut r = Rng::new(seed);
        let n = kind.n.clamp(3, MAX);
        // left to themselves, each subak plants when it suits it: one after another, out of step
        let mut fields: Vec<Field> = (0..n).map(|_| Field::new(9.0 + 26.0 * r.unit())).collect();
        if let Some((i, p)) = kind.pests_in {
            if let Some(f) = fields.get_mut(i.min(n - 1)) {
                f.pests = p;
            }
        }
        let mut y = Year {
            kind,
            fields,
            t: 0.0,
            river: 0.0,
            on: [true; 3],
            done: None,
            events: Vec::new(),
        };
        y.river = y.flow_at(0.0);
        y
    }

    /// The rain now, 0..1 (the wet season first, then the dry).
    pub fn rain_at(&self, t: f64) -> f64 {
        if !self.on[R_RAIN] {
            return 0.7;
        }
        let m = t / MONTH;
        let end = if self.kind.dry { 3.6 } else { 5.6 };
        let top = if self.kind.dry { 0.8 } else { 1.0 };
        let wet = if m < end {
            1.0
        } else {
            (1.0 - (m - end) / 1.6).max(0.0)
        };
        let early = (0.7 + 0.3 * (m / 0.8).min(1.0)).min(1.0);
        top * wet * early
    }

    /// The river the rain makes (floods): springs keep a little in it all year.
    fn flow_at(&self, t: f64) -> f64 {
        self.kind.cap * (0.3 + 0.7 * self.rain_at(t))
    }

    /// Plants field `i` now, if it can still be planted.
    pub fn plant(&mut self, i: usize, by_hand: bool) -> bool {
        let t = self.t;
        match self.fields.get_mut(i) {
            Some(f) if f.planted.is_none() && t <= LAST_PLANT && self.done.is_none() => {
                f.planted = Some(t);
                self.events.push(Event::Planted { i, by_hand });
                true
            }
            _ => false,
        }
    }

    pub fn step(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        if dt <= 0.0 {
            return;
        }
        let t = self.t + dt;
        self.t = t;
        // a settled year stands still as it was decided, so its cause can be seen
        if self.done.is_some() {
            return;
        }
        // the ones no one planted plant themselves when it suits them
        for i in 0..self.fields.len() {
            let f = self.fields[i];
            if f.planted.is_none() && t >= f.own.min(LAST_PLANT) {
                self.plant(i, false);
            }
        }
        let k = 1.0 - (-dt / 3.0).exp();
        self.river += (self.flow_at(t) - self.river) * k;
        self.water(dt);
        self.pests(dt);
        self.harvests(dt);
    }

    /// The canal: each subak takes what it needs from what is left, upstream first (or, with that rule off,
    /// everyone the same share of what they ask).
    fn water(&mut self, dt: f64) {
        let t = self.t;
        let mut left = self.river;
        let want: f64 = self.fields.iter().map(|f| need(f, t)).sum();
        let share = if want > 0.0 {
            (self.river / want).min(1.0)
        } else {
            1.0
        };
        for f in &mut self.fields {
            let n = need(f, t);
            let got = if self.on[R_UPSTREAM] {
                let g = n.min(left);
                left -= g;
                g
            } else {
                n * share
            };
            f.need = n;
            f.got = if n > 0.0 { got / n } else { 1.0 };
            let short = 1.0 - f.got;
            // a field short of water dries: a flood short of it cracks before it is planted out,
            // and growing rice short of it wilts
            match f.stage(t) {
                Stage::Flood => f.dry += short * dt * 0.5 / FLOOD * 2.0,
                Stage::Grow => f.dry += short * dt * 0.6 / GROW * 1.6,
                _ => {}
            }
            let target = match f.stage(t) {
                Stage::Flood | Stage::Grow => f.got,
                Stage::Ripe => 0.4,
                _ => 0.0,
            };
            f.wet += (target - f.wet) * (1.0 - (-dt / 1.2).exp());
        }
    }

    fn pests(&mut self, dt: f64) {
        let t = self.t;
        let n = self.fields.len();
        let host: Vec<bool> = self.fields.iter().map(|f| f.host(t)).collect();
        let p: Vec<f64> = self.fields.iter().map(|f| f.pests).collect();
        let mut dp = vec![0.0; n];
        let mut moved = vec![[0.0; 2]; n];
        for i in 0..n {
            let nb = [i.checked_sub(1), (i + 1 < n).then_some(i + 1)];
            if host[i] {
                dp[i] += BREED * p[i] * (1.0 - p[i]) + ARRIVE;
                if self.on[R_PESTS] {
                    for j in nb.into_iter().flatten() {
                        if host[j] {
                            dp[i] += SPREAD * (p[j] - p[i]);
                            // the ones crossing from here to there, for the eye
                            moved[i][usize::from(j > i)] += SPREAD * (p[i] - p[j]).max(0.0);
                        }
                    }
                }
            } else {
                // nothing to eat here: they leave for a neighbour's rice, or die
                let homes: Vec<usize> = if self.on[R_PESTS] {
                    nb.into_iter().flatten().filter(|&j| host[j]).collect()
                } else {
                    Vec::new()
                };
                let die = match self.fields[i].stage(t) {
                    Stage::Fallow => DIE_FALLOW,
                    Stage::Flood => DROWN,
                    _ => DIE,
                };
                dp[i] -= die * p[i];
                if !homes.is_empty() {
                    let out = LEAVE * p[i];
                    dp[i] -= out;
                    for &j in &homes {
                        dp[j] += out / homes.len() as f64;
                        moved[i][usize::from(j > i)] = out / homes.len() as f64;
                    }
                }
            }
        }
        for (i, f) in self.fields.iter_mut().enumerate() {
            f.pests = (f.pests + dp[i] * dt).clamp(0.0, 1.0);
            f.moved = moved[i];
            f.sent += (moved[i][0] + moved[i][1]) * dt;
            if host[i] {
                f.harm += HARM * f.pests * f.pests * dt;
            }
        }
    }

    fn harvests(&mut self, dt: f64) {
        let t = self.t;
        for i in 0..self.fields.len() {
            let f = &self.fields[i];
            if let Some(p) = f.planted {
                if t >= p + CROP && t - dt < p + CROP {
                    let end = f.end();
                    let yield_ = f.harvest();
                    self.events.push(Event::Harvest { i, end, yield_ });
                }
            }
        }
        // a field's harvest only ever falls, so once one is lost the year is decided: it ends there
        let lost = self
            .fields
            .iter()
            .any(|f| f.planted.is_some() && f.harvest() < GOOD);
        if self.done.is_none()
            && (lost || self.fields.iter().all(|f| matches!(f.stage(t), Stage::Cut)))
        {
            self.done = Some(t);
            let gold = self.gold();
            self.events.push(Event::Settled { gold });
        }
    }

    pub fn gold(&self) -> bool {
        self.fields.iter().all(|f| f.end() == End::Gold)
    }

    /// How fast the year runs: once nothing is left to choose (every field planted and out of its flood,
    /// or too late to plant), the months pass three times as fast until the year is decided.
    pub fn pace(&self) -> f64 {
        let t = self.t;
        let settled = self
            .fields
            .iter()
            .all(|f| f.planted.is_some() && !matches!(f.stage(t), Stage::Flood));
        if self.done.is_none() && (settled || t > LAST_PLANT + 2.0) {
            3.0
        } else {
            1.0
        }
    }

    /// The field the year's pests came from: the one that sent its neighbours the most.
    pub fn source(&self) -> Option<usize> {
        let (i, f) = self
            .fields
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.sent.total_cmp(&b.1.sent))?;
        (f.sent > 0.05).then_some(i)
    }

    /// Whether the year has been shown long enough and the next can begin.
    pub fn over(&self) -> bool {
        self.done.is_some_and(|d| self.t > d + SHOW) || self.t > YEAR + SHOW
    }
}

fn need(f: &Field, t: f64) -> f64 {
    match f.stage(t) {
        Stage::Flood => FLOOD_NEED,
        Stage::Grow => GROW_NEED,
        _ => 0.0,
    }
}

/// A small seeded random source.
#[derive(Clone, Debug)]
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
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n.saturating_sub(1))
    }
}
