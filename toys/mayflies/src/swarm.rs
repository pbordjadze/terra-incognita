//! One evening's swarm, as each fly's whole life written down when the evening begins (SOURCES.md has
//! the numbers): a fly's place at any moment is a function of the evening's clock, so the evening can be
//! dragged back and forth, and a jump of the clock never breaks anything.
//!
//! - A male's nymph rises to the surface and splits (a ring on the water, its empty skin left floating);
//!   the subimago flies to the bank, moults a second time there (his tails grow), and comes back to fly
//!   low over the water, zigzagging 10–50 cm above it, looking for females.
//! - A female splits out of her skin and is set upon at once: her flower of males. Then she climbs to
//!   5–10 m and flies upstream (the compensation flight) and on out of sight.
//! - Females that came up downstream pass over, upstream; some come down here, lay and die on the water.
//! - Mated males die at once; the rest by dark. The dead lie spent on the water, wings out, and drift.
//!
//! Each rule can be switched off (`Rules`), changing the lives written for the evening.

use crate::evening::{lerp, smooth, Rng};
use crate::view::View;

/// The switches. Fish always rise (a fourth rule, `FISH`, stays on: switched off it showed too little).
pub const RULES: [&str; 3] = [
    "Females fly upstream to lay",
    "Males moult a second time",
    "They all die tonight",
];
pub const COMPENSATION: usize = 0;
pub const MOULT: usize = 1;
pub const DIE: usize = 2;
pub const FISH: usize = 3;

const MALES: usize = 1250;
/// Of the males, those beyond these are the far crowd (drawn as ticks over the water toward the far bank).
const NEAR_MALES: usize = 950;
const FEMALES: usize = 50;
const PASSERS: usize = 200;
/// How long a nymph takes to split and the subimago to come out (σ).
const SPLIT: f64 = 1.3;
/// A mating flower's length (σ).
const FLOWER: f64 = 2.6;
/// The current at the surface, metres a show second (drawn; the spent drift with it, to the left).
pub const CURRENT: f64 = 0.45;
/// How long the dead stay drawn (σ), drifting.
const SPENT_FOR: f64 = 26.0;
/// How long an empty nymph skin floats (σ).
const SKIN_FOR: f64 = 7.0;
/// The flower's radius (m): wide enough at the drawing's scale that its males read as petals round her.
const FLOWER_R: f64 = 0.2;
/// The males kept near the eye and out of the flowers, so a few are always drawn large.
const HEROES: std::ops::Range<usize> = 8..20;
/// The first females, who come up close to the eye, so a flower is seen near.
const NEAR_FEMALES: usize = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Male,
    Female,
    /// A female from downstream, passing over on her flight upstream.
    Passer,
}

/// What a fly looks like at a moment.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// Splitting out of the nymph at the surface (0 nymph .. 1 out).
    Split(f64),
    /// In the air: `adult` once moulted (long tails, clean wings).
    Flying { adult: bool },
    /// Clinging to the twig, moulting (0 subimago .. 1 the adult out of the old skin).
    Moulting(f64),
    /// Dead on the water, wings out; `bloom` 0..1 as the drawing turns it to a blossom.
    Spent { bloom: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub p: [f64; 3],
    pub form: Form,
    pub kind: Kind,
    /// A turn in the picture's plane (radians), for flowers; otherwise from the flight.
    pub turn: Option<f64>,
    /// Laying: eggs falling from her (0..1 of the laying).
    pub laying: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
struct Patrol {
    xc: f64,
    zc: f64,
    drift: f64,
    amp: f64,
    freq: f64,
    phase: f64,
    height: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Fly {
    pub kind: Kind,
    /// When the nymph splits at the surface (σ); a passer's entering the view.
    pub te: f64,
    x0: f64,
    pub z0: f64,
    /// Male: to the bank, moulting, back (σ each); which twig leaf, if he moults in sight.
    to_bank: f64,
    moult: f64,
    back: f64,
    pub twig: Option<usize>,
    bank: [f64; 3],
    patrol: Patrol,
    /// When the flower is (σ) and this fly's place in it (k of n), with the female's index.
    pub mate: Option<(f64, usize, usize, usize)>,
    /// A male unmated dies at this σ.
    death: f64,
    /// Female: her flight's height and speed (m, m/σ); a passer's lay, if she comes down here (σ).
    fly_y: f64,
    speed: f64,
    pub lay: Option<f64>,
    /// Eaten at this σ (a fish, a gull).
    pub gone: f64,
}

pub struct Swarm {
    pub flies: Vec<Fly>,
    pub on: [bool; 4],
    pub day: u64,
}

/// Where on the reeds moulting males cling, as fractions of the screen (the reeds are drawn there).
pub const TWIG_LEAVES: [[f64; 2]; 5] = [
    [0.105, 0.66],
    [0.085, 0.74],
    [0.035, 0.75],
    [0.068, 0.83],
    [0.045, 0.84],
];
/// The reeds' depth (m).
pub const TWIG_Z: f64 = 0.9;

impl Swarm {
    pub fn new(day: u64, on: [bool; 4]) -> Swarm {
        let mut r = Rng::new(0x715A ^ day.wrapping_mul(7919));
        let mut flies = Vec::with_capacity(MALES + FEMALES + PASSERS);
        for i in 0..MALES {
            flies.push(male(&mut r, i, on));
        }
        for k in 0..FEMALES {
            flies.push(female(&mut r, k < NEAR_FEMALES));
        }
        for _ in 0..PASSERS {
            flies.push(passer(&mut r, on));
        }
        let mut s = Swarm { flies, on, day };
        s.pair(&mut r);
        s
    }

    /// Each female's flower: the nearest males already back over the water when she comes out.
    fn pair(&mut self, r: &mut Rng) {
        let mut females: Vec<usize> = (MALES..MALES + FEMALES).collect();
        females.sort_by(|a, b| self.flies[*a].te.total_cmp(&self.flies[*b].te));
        // the few close to the eye stay out of the flowers, so there is always someone near (drawn)
        let mut taken: Vec<bool> = (0..MALES).map(|m| HEROES.contains(&m)).collect();
        let mut near: Vec<(f64, usize)> = Vec::with_capacity(MALES);
        for fi in females {
            let f = self.flies[fi];
            let tm = f.te + SPLIT + 0.6;
            near.clear();
            for (m, fly) in self.flies[..MALES].iter().enumerate() {
                if !taken[m] && fly.patrol_from() < tm - 1.0 && fly.death > tm + FLOWER {
                    let d = (fly.patrol.xc - f.x0).abs() + (fly.patrol.zc - f.z0).abs() * 1.5;
                    near.push((d / (1.0 + f.z0 * 0.3), m));
                }
            }
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let n = (r.range(10.0, 17.0) as usize).min(near.len());
            for (k, &(_, m)) in near.iter().take(n).enumerate() {
                taken[m] = true;
                self.flies[m].mate = Some((tm, k, n, fi));
            }
            self.flies[fi].mate = Some((tm, n, n, fi));
        }
    }

    /// Where fly `i` is and what it looks like at σ; None while it isn't anywhere to be seen.
    pub fn pose(&self, i: usize, s: f64, view: &View) -> Option<Pose> {
        let f = &self.flies[i];
        if s >= f.gone || s < f.te {
            return None;
        }
        match f.kind {
            Kind::Male => self.male_pose(f, s, view),
            Kind::Female => self.female_pose(f, s),
            Kind::Passer => self.passer_pose(f, s),
        }
    }

    fn flower_centre(&self, fi: usize, s: f64) -> [f64; 3] {
        let f = &self.flies[fi];
        let (tm, ..) = f.mate.unwrap_or((f.te, 0, 0, fi));
        let k = s - tm;
        [f.x0 + 0.06 * k, 0.45 + 0.1 * k, f.z0]
    }

    fn male_pose(&self, f: &Fly, s: f64, view: &View) -> Option<Pose> {
        let moult = self.on[MOULT];
        let home = [f.x0, 0.0, f.z0];
        let pose = |p, form| {
            Some(Pose {
                p,
                form,
                kind: Kind::Male,
                turn: None,
                laying: None,
            })
        };
        let a = s - f.te;
        if a < SPLIT {
            return pose(home, Form::Split(a / SPLIT));
        }
        let up = [f.x0, 0.25, f.z0];
        let adult = moult;
        let t_patrol = f.patrol_from();
        if moult && s < t_patrol {
            let b = a - SPLIT;
            let bank = match f.twig {
                Some(k) => twig_spot(view, k),
                None => f.bank,
            };
            if b < f.to_bank {
                let u = smooth(0.0, 1.0, b / f.to_bank);
                return pose(arc(up, bank, u, 0.6), Form::Flying { adult: false });
            }
            let c = b - f.to_bank;
            if c < f.moult {
                return match f.twig {
                    Some(_) => pose(bank, Form::Moulting(smooth(0.55, 1.0, c / f.moult))),
                    None => None,
                };
            }
            let d = (c - f.moult) / f.back;
            let to = f.patrol_at(t_patrol, false);
            return pose(
                arc(bank, to, smooth(0.0, 1.0, d), 0.4),
                Form::Flying { adult: true },
            );
        }
        let die = self.on[DIE];
        let clumsy = !moult;
        let first = if moult { t_patrol } else { f.te + SPLIT };
        if let Some((tm, k, n, fi)) = f.mate {
            let t_end = tm + FLOWER;
            if s >= tm - 0.9 && s < t_end {
                let c = self.flower_centre(fi, s.max(tm));
                let ang = std::f64::consts::TAU
                    * (k as f64 / n.max(1) as f64 + crate::evening::hash(fi as u64, 21));
                let rr = FLOWER_R;
                let slot = [c[0] + rr * ang.cos(), c[1] + rr * ang.sin(), c[2]];
                let from = f.patrol_at(s.max(first), clumsy);
                let u = smooth(tm - 0.9, tm - 0.1, s);
                return Some(Pose {
                    p: lerp3(from, slot, u),
                    form: Form::Flying { adult },
                    kind: Kind::Male,
                    turn: (u > 0.6).then_some(ang + std::f64::consts::PI),
                    laying: None,
                });
            }
            if s >= t_end && die {
                let c = self.flower_centre(fi, t_end);
                let ang = std::f64::consts::TAU
                    * (k as f64 / n.max(1) as f64 + crate::evening::hash(fi as u64, 21));
                let at = [c[0] + FLOWER_R * ang.cos(), c[1], c[2]];
                return self.spent(at, s - t_end, Kind::Male);
            }
        }
        if die && s >= f.death {
            return self.spent(f.patrol_at(f.death, clumsy), s - f.death, Kind::Male);
        }
        if s < first {
            return None;
        }
        // straight from the water to the patrol when there's no moult to fly to
        let p = f.patrol_at(s, clumsy);
        let p = if moult {
            p
        } else {
            lerp3(up, p, smooth(f.te + SPLIT, f.te + SPLIT + 1.5, s))
        };
        pose(p, Form::Flying { adult })
    }

    /// The dead: falling to the water, then spent on it, drifting with the current.
    fn spent(&self, at: [f64; 3], since: f64, kind: Kind) -> Option<Pose> {
        if since > SPENT_FOR {
            return None;
        }
        let fall = smooth(0.0, 1.0, since);
        let p = if since < 1.0 {
            [at[0], at[1] * (1.0 - fall), at[2]]
        } else {
            [at[0] - CURRENT * (since - 1.0), 0.0, at[2]]
        };
        Some(Pose {
            p,
            form: if since < 1.0 {
                Form::Flying { adult: true }
            } else {
                Form::Spent {
                    bloom: smooth(2.0, 7.0, since),
                }
            },
            kind,
            turn: None,
            laying: None,
        })
    }

    fn female_pose(&self, f: &Fly, s: f64) -> Option<Pose> {
        let home = [f.x0, 0.0, f.z0];
        let a = s - f.te;
        let pose = |p, form, laying| {
            Some(Pose {
                p,
                form,
                kind: Kind::Female,
                turn: None,
                laying,
            })
        };
        if a < SPLIT {
            return pose(home, Form::Split(a / SPLIT), None);
        }
        let (tm, ..) = f.mate.unwrap_or((f.te + SPLIT + 0.6, 0, 0, 0));
        let fi = f.mate.map_or(0, |m| m.3);
        if s < tm {
            let u = smooth(f.te + SPLIT, tm, s);
            let c = self.flower_centre(fi, tm);
            return pose(
                lerp3([f.x0, 0.05, f.z0], c, u),
                Form::Flying { adult: false },
                None,
            );
        }
        let t_end = tm + FLOWER;
        if s < t_end {
            // at the flower's heart (a turn marks her as in it, facing on along the river)
            return Some(Pose {
                p: self.flower_centre(fi, s),
                form: Form::Flying { adult: false },
                kind: Kind::Female,
                turn: Some(0.0),
                laying: None,
            });
        }
        let c = self.flower_centre(fi, t_end);
        let b = s - t_end;
        if self.on[COMPENSATION] {
            // up to her height and away upstream
            let p = [
                c[0] + f.speed * b * smooth(0.0, 1.5, b),
                lerp(c[1], f.fly_y, smooth(0.0, 3.0, b)),
                c[2],
            ];
            return (b < 60.0).then_some(Pose {
                p,
                form: Form::Flying { adult: false },
                kind: Kind::Female,
                turn: None,
                laying: None,
            });
        }
        // no flight upstream: she lays where she mated
        self.lay_here(c, b, f, Kind::Female)
    }

    /// A female coming down to the water to lay, laying, and (if they die) dying there.
    fn lay_here(&self, from: [f64; 3], b: f64, f: &Fly, kind: Kind) -> Option<Pose> {
        let down = 2.0;
        let lay = 1.6;
        let water = [from[0] + 0.6, 0.04, from[2]];
        let pose = |p, form, laying| {
            Some(Pose {
                p,
                form,
                kind,
                turn: None,
                laying,
            })
        };
        if b < down {
            return pose(
                arc(from, water, smooth(0.0, down, b), -0.3),
                Form::Flying { adult: false },
                None,
            );
        }
        if b < down + lay {
            let u = (b - down) / lay;
            return pose(
                [
                    water[0] - 0.2 * u,
                    water[1] + 0.06 * (u * 9.0).sin().abs(),
                    water[2],
                ],
                Form::Flying { adult: false },
                Some(u),
            );
        }
        if self.on[DIE] {
            return self.spent(water, b - down - lay, kind);
        }
        // she lives: back up and on upstream
        let c = b - down - lay;
        (c < 30.0).then(|| Pose {
            p: [
                water[0] + f.speed * c,
                lerp(water[1], f.fly_y, smooth(0.0, 3.0, c)),
                water[2],
            ],
            form: Form::Flying { adult: false },
            kind,
            turn: None,
            laying: None,
        })
    }

    fn passer_pose(&self, f: &Fly, s: f64) -> Option<Pose> {
        if !self.on[COMPENSATION] {
            return None;
        }
        let a = s - f.te;
        let x = f.x0 + f.speed * a;
        let wave = 0.25 * (a * 2.3 + f.patrol.phase).sin();
        let p = [x, f.fly_y + wave, f.z0];
        match f.lay {
            Some(tl) if s >= tl => {
                let at = [f.x0 + f.speed * (tl - f.te), f.fly_y, f.z0];
                self.lay_here(at, s - tl, f, Kind::Passer)
            }
            _ => (a < 40.0).then_some(Pose {
                p,
                form: Form::Flying { adult: false },
                kind: Kind::Passer,
                turn: None,
                laying: None,
            }),
        }
    }

    /// The water's rings and skins: (where, how long since, what) for every split this evening.
    pub fn splits(&self, s: f64) -> impl Iterator<Item = ([f64; 3], f64, usize)> + '_ {
        self.flies.iter().enumerate().filter_map(move |(i, f)| {
            if f.kind == Kind::Passer {
                return None;
            }
            let a = s - f.te;
            (0.0..SKIN_FOR + SPLIT).contains(&a).then(|| {
                let drift = CURRENT * (a - SPLIT).max(0.0);
                ([f.x0 - drift, 0.0, f.z0], a, i)
            })
        })
    }

    /// How many came out between two moments (for the pianist): splits and deaths.
    pub fn count_between(&self, s0: f64, s1: f64) -> (usize, usize, usize) {
        if s1 <= s0 {
            return (0, 0, 0);
        }
        let mut split = 0;
        let mut flowers = 0;
        let mut lays = 0;
        for f in &self.flies {
            if f.kind != Kind::Passer && f.te > s0 && f.te <= s1 {
                split += 1;
            }
            if f.kind == Kind::Female {
                if let Some((tm, ..)) = f.mate {
                    if tm > s0 && tm <= s1 {
                        flowers += 1;
                    }
                }
            }
            if let Some(tl) = f.lay {
                if tl > s0 && tl <= s1 && self.on[COMPENSATION] {
                    lays += 1;
                }
            }
        }
        (split, flowers, lays)
    }
}

/// Where a male perches on the twig to moult (world), just on top of the branch.
pub fn twig_spot(view: &View, k: usize) -> [f64; 3] {
    let l = TWIG_LEAVES[k % TWIG_LEAVES.len()];
    view.at_depth([l[0] * view.size[0], l[1] * view.size[1] - 4.0], TWIG_Z)
}

impl Swarm {
    /// The skins left perched on the twig by the males that moulted there, from the moment they did.
    pub fn skins(&self, s: f64, view: &View) -> impl Iterator<Item = (usize, [f64; 3])> + '_ {
        let moult = self.on[MOULT];
        let view = *view;
        self.flies.iter().enumerate().filter_map(move |(i, f)| {
            let k = f.twig?;
            let from = f.te + SPLIT + f.to_bank;
            (moult && s >= from && s < from + 200.0).then(|| (i, twig_spot(&view, k)))
        })
    }
}

impl Fly {
    fn patrol_from(&self) -> f64 {
        self.te + SPLIT + self.to_bank + self.moult + self.back
    }

    /// The male's zigzag low over the water (triangle waves, sharp turns).
    fn patrol_at(&self, s: f64, clumsy: bool) -> [f64; 3] {
        let p = &self.patrol;
        let ph = s * p.freq + p.phase;
        let tri = 2.0 * (ph - (ph + 0.5).floor()).abs() * 2.0 - 1.0;
        let bob = if clumsy {
            0.12 * (s * 5.3 + p.phase).sin() + 0.08 * (s * 8.9).sin()
        } else {
            0.05 * (s * 2.1 + p.phase).sin()
        };
        [
            p.xc + p.drift * (s - self.te) + p.amp * tri,
            p.height + bob,
            p.zc + 0.25 * p.amp * (ph * 0.61).sin(),
        ]
    }
}

/// From a to b with a bow up (or down) of `bow` metres.
fn arc(a: [f64; 3], b: [f64; 3], u: f64, bow: f64) -> [f64; 3] {
    let mut p = lerp3(a, b, u);
    p[1] += bow * 4.0 * u * (1.0 - u);
    p
}

pub fn lerp3(a: [f64; 3], b: [f64; 3], u: f64) -> [f64; 3] {
    [
        lerp(a[0], b[0], u),
        lerp(a[1], b[1], u),
        lerp(a[2], b[2], u),
    ]
}

/// A distance across the river, near ones commoner, as the eye sees most of what's close.
fn depth(r: &mut Rng) -> f64 {
    1.0 + 60.0 * r.f().powf(1.25)
}

/// Across the view at that depth, a little past either edge.
fn across(r: &mut Rng, z: f64) -> f64 {
    (r.f() - 0.5) * 1.35 * z
}

fn emerge(r: &mut Rng, mean_hour: f64, sd_hours: f64) -> f64 {
    let h = (mean_hour + sd_hours * r.gauss()).clamp(17.75, 20.4);
    crate::evening::sigma_of(h)
}

fn male(r: &mut Rng, i: usize, _on: [bool; 4]) -> Fly {
    let far = i >= NEAR_MALES;
    let z0 = if far {
        12.0 + 100.0 * r.f().powf(1.4)
    } else {
        depth(r)
    };
    let x0 = across(r, z0);
    // males come up first (SOURCES.md)
    let te = emerge(r, 18.2, 0.3);
    // the one by the eye is up early, so he is there from the start
    let te = if i == HEROES.start {
        crate::evening::sigma_of(17.8)
    } else {
        te
    };
    let twig = (i < TWIG_LEAVES.len()).then_some(i);
    let z0 = if twig.is_some() {
        r.range(1.5, 4.0)
    } else {
        z0
    };
    let bank = [x0 * 0.3 + r.range(-1.5, 1.5), r.range(0.6, 2.0), -1.5];
    let dist = ((x0 - bank[0]).powi(2) + (z0 - bank[2]).powi(2)).sqrt();
    let to_bank = (dist / r.range(3.0, 4.5)).max(1.2);
    // a few close by, a metre or two off the bank, where the eye sees them large
    let hero = HEROES.contains(&i);
    let star = i == HEROES.start;
    let zc = if far {
        12.0 + 100.0 * r.f().powf(1.4)
    } else if star {
        // one close by the eye, drawn large
        0.62
    } else if hero {
        r.range(1.1, 2.4)
    } else {
        depth(r)
    };
    Fly {
        kind: Kind::Male,
        te,
        x0,
        z0,
        to_bank,
        moult: if twig.is_some() {
            r.range(9.0, 14.0)
        } else {
            r.range(4.0, 9.0)
        },
        back: (dist / r.range(3.5, 5.0)).max(1.0),
        twig,
        bank,
        patrol: Patrol {
            xc: if hero {
                r.range(-0.3, 0.3) * zc
            } else {
                across(r, zc)
            },
            zc,
            // the close ones keep near (a drift would carry them out of the picture)
            drift: if hero { 0.0 } else { r.range(-0.15, 0.15) },
            amp: if star {
                0.12
            } else if hero {
                r.range(0.15, 0.5)
            } else {
                r.range(0.4, 2.2)
            },
            freq: r.range(0.12, 0.35),
            phase: r.range(0.0, 10.0),
            // 10–50 cm over the water (Kriska); the one by the eye a little higher, to be in the picture
            height: if star { 0.6 } else { r.range(0.1, 0.5) },
        },
        mate: None,
        death: crate::evening::sigma_of((20.6 + 0.2 * r.gauss()).clamp(20.1, 21.2)),
        fly_y: 0.0,
        speed: 0.0,
        lay: None,
        gone: f64::INFINITY,
    }
}

fn female(r: &mut Rng, near: bool) -> Fly {
    let z0 = if near { r.range(1.6, 3.2) } else { depth(r) };
    let x0 = if near {
        r.range(-0.3, 0.3) * z0
    } else {
        across(r, z0)
    };
    Fly {
        kind: Kind::Female,
        te: emerge(r, 19.0, 0.38),
        x0,
        z0,
        to_bank: 0.0,
        moult: 0.0,
        back: 0.0,
        twig: None,
        bank: [0.0; 3],
        patrol: Patrol::default(),
        mate: None,
        death: f64::INFINITY,
        // 5–10 m over the river, upstream (hu.wikipedia, Daily News Hungary)
        fly_y: r.range(5.0, 10.0),
        speed: r.range(3.0, 5.0),
        lay: None,
        gone: f64::INFINITY,
    }
}

fn passer(r: &mut Rng, _on: [bool; 4]) -> Fly {
    let z0 = 2.5 + 60.0 * r.f().powf(1.8);
    let speed = r.range(3.0, 5.0);
    let x0 = -0.75 * z0 - 3.0;
    let te = crate::evening::sigma_of((19.0 + 0.4 * r.gauss()).clamp(18.4, 20.5));
    // a third of them have flown their kilometres by here and come down to lay
    let lay = (r.f() < 0.33).then(|| te + (r.range(0.1, 0.65) * 1.5 * z0 + 3.0) / speed);
    Fly {
        kind: Kind::Passer,
        te,
        x0,
        z0,
        to_bank: 0.0,
        moult: 0.0,
        back: 0.0,
        twig: None,
        bank: [0.0; 3],
        patrol: Patrol {
            phase: r.range(0.0, 10.0),
            ..Patrol::default()
        },
        mate: None,
        death: f64::INFINITY,
        fly_y: r.range(5.0, 10.0),
        speed,
        lay,
        gone: f64::INFINITY,
    }
}
