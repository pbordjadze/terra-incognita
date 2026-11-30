//! Who is in the Piazza: people crossing in profile (on the raised boards, the passerelle, or wading in
//! boots, the doorway overshoes or waders), the two workers who lay the boards, and the pigeons. Fewer cross
//! as the water deepens; the boards' deck stands at +120 cm (the city lays them so), so above it those on
//! them wade too, and well above it the boards float. The sirocco tilts umbrellas and turns them inside out,
//! and puts the pigeons up.

use crate::band::Hand;
use crate::figure::{aniline as a, Feet, Look};
use crate::water::Ground;

/// The boards' deck, cm on ZMPS, and the rows they run in (m ahead), across the Piazza.
pub const DECK: f32 = 120.0;
pub const ROWS: [f32; 2] = [5.2, 13.0];
/// A board's length (m).
pub const BOARD: f32 = 2.0;

/// Where the screen's edges are at `z` metres ahead (x, m), with a margin.
pub fn edges(z: f32) -> (f32, f32) {
    let k = z / crate::view::F;
    let l = (crate::view::SQ0[0] - crate::view::VX) * k;
    let r = (crate::view::SQ0[0] + crate::view::SQ - crate::view::VX) * k;
    (l - 0.8, r + 0.8)
}

pub struct Board {
    pub x: f32,
    pub row: usize,
    /// how far it has floated off its trestles (m across, m up, a turn)
    pub drift: [f32; 3],
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lane {
    Ground,
    Boards(usize),
}

pub struct Person {
    pub look: Look,
    pub x: f32,
    pub z: f32,
    pub dir: f32,
    pub speed: f32,
    pub phase: f32,
    pub lane: Lane,
    /// the umbrella's lean and how far it's turned inside out
    pub tilt: f32,
    pub inside_out: f32,
    gust: f32,
    /// a worker of the board crew: carrying a board to `slot`, or walking back for the next
    pub crew: Option<(usize, bool)>,
}

pub struct Pigeon {
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub v: [f32; 2],
    pub flying: bool,
    pub phase: f32,
    pub seed: u32,
    away: f32,
}

pub struct Crowd {
    pub people: Vec<Person>,
    pub boards: Vec<Board>,
    pub pigeons: Vec<Pigeon>,
    /// slots of the back row still to lay (the crew lays from the right)
    to_lay: Vec<f32>,
    hand: Hand,
    next: f32,
    /// a pigeon flock went up just now (for the sound)
    pub flushed: bool,
    /// a board was set down just now
    pub laid: bool,
}

impl Default for Crowd {
    fn default() -> Self {
        Crowd::new()
    }
}

impl Crowd {
    pub fn new() -> Crowd {
        let mut c = Crowd {
            people: Vec::new(),
            boards: Vec::new(),
            pigeons: Vec::new(),
            to_lay: Vec::new(),
            hand: Hand::new(1892),
            next: 0.0,
            flushed: false,
            laid: false,
        };
        // the front row is out; the back row half laid, the crew at it
        let (l, r) = edges(ROWS[0]);
        let mut x = l - 1.0;
        while x < r + 1.0 {
            c.boards.push(Board {
                x,
                row: 0,
                drift: [0.0; 3],
            });
            x += BOARD;
        }
        let (l, r) = edges(ROWS[1]);
        let mut x = r + 0.5;
        let mut k = 0;
        while x > l - 1.0 {
            if k < 3 {
                c.boards.push(Board {
                    x,
                    row: 1,
                    drift: [0.0; 3],
                });
            } else {
                c.to_lay.push(x);
            }
            x -= BOARD;
            k += 1;
        }
        for (i, dx) in [(0usize, 0.0f32), (1, 2.3)] {
            let mut look = c.look(Feet::Wellies);
            look.coat = a::ORANGE;
            look.hat = false;
            look.umbrella = None;
            let slot = c.to_lay.first().copied().unwrap_or(0.0);
            c.people.push(Person {
                look,
                x: slot + 3.0 + dx,
                // the second a hand's breadth behind the first, so the plank between them passes in front
                z: ROWS[1] + 1.2 + 0.05 * i as f32,
                dir: -1.0,
                speed: 1.0,
                phase: i as f32 * 0.5,
                lane: Lane::Ground,
                tilt: 0.0,
                inside_out: 0.0,
                gust: 0.0,
                crew: Some((i, true)),
            });
        }
        // and people already crossing
        for (x, z, lane, dir, feet) in [
            (-2.4, ROWS[0], Lane::Boards(0), 1.0, Feet::Shoes),
            (-0.6, ROWS[0], Lane::Boards(0), 1.0, Feet::Shoes),
            (1.4, ROWS[0], Lane::Boards(0), 1.0, Feet::Covers),
            (3.0, 17.0, Lane::Ground, -1.0, Feet::Covers),
            (-5.0, 26.0, Lane::Ground, 1.0, Feet::Wellies),
        ] {
            let look = c.look(feet);
            c.people
                .push(Person::new(look, x, keep_right(z, dir, lane), dir, lane));
        }
        for k in 0..9 {
            let seed = 300 + k;
            let h = |n: u32| crate::band::hash(seed, n);
            c.pigeons.push(Pigeon {
                x: -1.5 + 3.0 * h(1),
                z: 15.5 + 3.0 * h(2),
                y: 0.0,
                v: [0.0, 0.0],
                flying: false,
                phase: h(3) * 4.0,
                seed,
                away: 0.0,
            });
        }
        c
    }

    fn look(&mut self, feet: Feet) -> Look {
        let h = &mut self.hand;
        let coats = [
            a::MAUVE,
            a::FUCHSINE,
            a::BLUE,
            a::GREEN,
            a::BROWN,
            a::VIOLET,
            a::YELLOW,
        ];
        let covers = [a::YELLOW, a::FUCHSINE, a::GREEN, a::ORANGE];
        let pick = |h: &mut Hand, v: &[[f32; 3]]| v[(h.f() * v.len() as f32) as usize % v.len()];
        let coat = pick(h, &coats);
        let boots = match feet {
            Feet::Covers => pick(h, &covers),
            Feet::Waders => a::BROWN,
            _ => pick(h, &[a::DARK, a::GREEN, a::YELLOW]),
        };
        let umbrella = (h.f() < 0.45).then(|| pick(h, &[a::DARK, a::FUCHSINE, a::BLUE, a::MAUVE]));
        let woman = h.f() < 0.5;
        Look {
            woman,
            coat,
            legs: pick(h, &[a::DARK, a::BLUE, a::BROWN]),
            feet,
            boots,
            hat: h.f() < if woman { 0.1 } else { 0.55 },
            umbrella,
            height: if woman { 1.58 } else { 1.7 } + 0.15 * h.f(),
            seed: (h.f() * 1e6) as u32,
        }
    }

    /// Runs `dt` seconds on: the crowd walks, comes and goes by the water `ground` and the lagoon's
    /// `level`, the wind (`wind`, 0..1) works on umbrellas, boards and pigeons.
    pub fn update(&mut self, dt: f32, ground: &Ground, level: f32, wind: f32) {
        self.flushed = false;
        self.laid = false;
        self.walk(dt, ground, wind);
        self.crew(dt);
        self.spawn(dt, ground, level);
        self.float(dt, level, wind);
        self.pigeons(dt, ground, wind);
    }

    fn walk(&mut self, dt: f32, ground: &Ground, wind: f32) {
        // each keeps behind whoever walks ahead of them in their lane
        let ahead: Vec<f32> = self
            .people
            .iter()
            .map(|p| {
                self.people
                    .iter()
                    .filter(|q| (q.z - p.z).abs() < 0.3 && q.dir == p.dir)
                    .map(|q| (q.x - p.x) * p.dir)
                    .filter(|&d| d > 0.0)
                    .fold(f32::MAX, f32::min)
            })
            .collect();
        for (p, gap) in self.people.iter_mut().zip(ahead) {
            let water = p.water(ground);
            let wade = (water / 0.35).clamp(0.0, 1.0);
            let slow = 1.0 - 0.45 * wade - 0.25 * wind * (p.dir > 0.0) as u8 as f32;
            let room = if p.crew.is_some() {
                1.0
            } else {
                ((gap - 0.9) / 0.7).clamp(0.0, 1.0)
            };
            p.x += p.dir * p.speed * slow * room * dt;
            p.phase += p.speed * slow * room * dt / (1.25 * p.look.height / 1.7);
            p.gust += (wind - p.gust) * (dt * 3.0).min(1.0);
            p.tilt += (-0.75 * p.gust * p.dir.signum() - p.tilt) * (dt * 4.0).min(1.0);
            if p.look.umbrella.is_some() {
                if p.gust > 0.72 {
                    p.inside_out = (p.inside_out + dt * 4.0).min(1.0);
                } else if p.gust < 0.3 {
                    p.inside_out = (p.inside_out - dt * 0.8).max(0.0);
                }
            }
        }
        // where the boards are not (not laid yet, or floated off and not yet set back) they step down and wade
        let off: Vec<bool> = self
            .people
            .iter()
            .map(|p| match p.lane {
                Lane::Boards(row) => {
                    let (l, r) = edges(p.z);
                    p.x > l + 0.8 && p.x < r - 0.8 && !self.board_at(row, p.x)
                }
                Lane::Ground => false,
            })
            .collect();
        for (p, off) in self.people.iter_mut().zip(off) {
            if off && p.crew.is_none() {
                p.lane = Lane::Ground;
            }
        }
        self.people.retain(|p| {
            let (l, r) = edges(p.z);
            p.crew.is_some() || (p.x > l - 1.5 && p.x < r + 1.5)
        });
    }

    /// The two workers carry a board from the right to the next slot of the back row, set it down, and go
    /// back for another.
    fn crew(&mut self, dt: f32) {
        let slot = self.to_lay.first().copied();
        let (_, r) = edges(ROWS[1]);
        let mut set = false;
        for p in self.people.iter_mut().filter(|p| p.crew.is_some()) {
            let Some((i, carrying)) = p.crew else {
                continue;
            };
            let off = i as f32 * 2.0 - 1.0;
            match (slot, carrying) {
                (Some(s), true) => {
                    p.dir = -1.0;
                    if p.x <= s + off + 1.0 && i == 0 {
                        set = true;
                    }
                }
                (_, false) => {
                    p.dir = 1.0;
                    if p.x > r + 1.0 {
                        p.crew = Some((i, slot.is_some()));
                        p.dir = -1.0;
                    }
                }
                (None, true) => p.crew = Some((i, false)),
            }
        }
        if set {
            if let Some(s) = slot {
                self.to_lay.remove(0);
                self.boards.push(Board {
                    x: s,
                    row: 1,
                    drift: [0.0; 3],
                });
                self.laid = true;
            }
            for p in self.people.iter_mut() {
                if let Some((i, _)) = p.crew {
                    p.crew = Some((i, false));
                }
            }
        }
        let _ = dt;
        // the crew leaves for good once the row is laid and they're off the screen
        let done = self.to_lay.is_empty();
        self.people
            .retain(|p| !(done && p.crew.is_some_and(|c| !c.1) && p.x > r + 0.9));
    }

    fn spawn(&mut self, dt: f32, ground: &Ground, level: f32) {
        self.next -= dt;
        if self.next > 0.0 {
            return;
        }
        self.next = 0.6 + 1.4 * self.hand.f();
        let walkers = self.people.iter().filter(|p| p.crew.is_none()).count();
        let want = if level < 115.0 {
            8
        } else if level < 140.0 {
            5
        } else if level < 160.0 {
            3
        } else {
            2
        };
        if walkers >= want {
            return;
        }
        let deck_dry = level < DECK + 8.0;
        // the near row is the one the eye is on: it's kept walked
        let near = self
            .people
            .iter()
            .filter(|p| p.z < 8.0 && p.crew.is_none())
            .count();
        let choice = if near < 3 { 0.0 } else { self.hand.f() };
        let (lane, z) = if !deck_dry && near < 2 {
            // the boards are afloat: the near ones wade where the boards were
            (Lane::Ground, 6.2)
        } else if deck_dry && choice < 0.75 {
            let row = (near >= 3 && self.hand.f() < 0.5) as usize;
            if row == 1 && !self.to_lay.is_empty() {
                (Lane::Boards(0), ROWS[0])
            } else {
                (Lane::Boards(row), ROWS[row])
            }
        } else {
            let zs = [9.0, 17.0, 22.0, 28.0, 36.0];
            (
                Lane::Ground,
                zs[(self.hand.f() * zs.len() as f32) as usize % zs.len()],
            )
        };
        // one way along each lane, in file (as on the passerelle): no one meets anyone head on
        let dir = lane_dir(z, lane);
        let (l, r) = edges(z);
        let x = if dir > 0.0 { l - 0.6 } else { r + 0.6 };
        let depth = if lane == Lane::Ground {
            ground.depth(x.clamp(-23.0, 23.0), z) / 100.0
        } else {
            ((level - DECK) / 100.0).max(0.0)
        };
        let wet = self.hand.f() < 0.55;
        let feet = feet_for(depth, lane, wet);
        let look = self.look(feet);
        // not into someone's back: wait for the next gap if the lane's mouth is taken
        if self
            .people
            .iter()
            .any(|p| (p.z - keep_right(z, dir, lane)).abs() < 0.3 && (p.x - x).abs() < 1.6)
        {
            return;
        }
        self.people
            .push(Person::new(look, x, keep_right(z, dir, lane), dir, lane));
    }

    /// Well above their deck the boards lift off their trestles and drift with the wind; they settle back
    /// where they are as the water goes down.
    fn float(&mut self, dt: f32, level: f32, wind: f32) {
        let lift = ((level - DECK - 6.0) / 100.0).max(0.0);
        for (k, b) in self.boards.iter_mut().enumerate() {
            if lift > 0.0 {
                let sway = crate::band::hash(k as u32, 9) - 0.5;
                b.drift[0] -= (0.05 + 0.6 * wind * wind) * dt * (0.6 + sway);
                b.drift[1] = lift;
                b.drift[2] += (sway * 0.3 - b.drift[2]) * dt * 0.5;
            } else {
                // settled on the stones again, the crews set each board back on its trestles
                b.drift[1] = 0.0;
                let k = (dt * 0.25).min(1.0);
                b.drift[0] -= b.drift[0] * k;
                b.drift[2] -= b.drift[2] * k;
            }
        }
        if lift > 0.0 {
            // the boards afloat, those on them step down into the water and wade on
            for p in self.people.iter_mut() {
                if let Lane::Boards(_) = p.lane {
                    p.lane = Lane::Ground;
                }
            }
        }
    }

    fn pigeons(&mut self, dt: f32, ground: &Ground, wind: f32) {
        let mut flushed = false;
        for g in &mut self.pigeons {
            if g.flying {
                g.x += g.v[0] * dt;
                g.y += g.v[1] * dt;
                g.v[0] -= 2.5 * wind * dt;
                g.phase += dt * 9.0;
                g.away += dt;
                if g.away > 9.0 && wind < 0.3 && ground.depth(g.x.clamp(-2.0, 2.0), 14.0) < 1.0 {
                    // back again where it's dry
                    g.flying = false;
                    g.y = 0.0;
                    g.x = -1.5 + 3.0 * crate::band::hash(g.seed, g.away as u32);
                }
            } else {
                g.phase += dt * 2.0;
                g.x += (crate::band::hash(g.seed, g.phase as u32) - 0.5) * dt * 0.3;
                let wet = ground.depth(g.x, g.z) > 1.0;
                if wet || wind > 0.55 {
                    g.flying = true;
                    g.away = 0.0;
                    let h = |n: u32| crate::band::hash(g.seed, n);
                    g.v = [-1.5 - 3.0 * h(5) - 3.0 * wind, 1.2 + 1.5 * h(6)];
                    flushed = true;
                }
            }
        }
        self.flushed = flushed;
    }

    /// The board under `x` in row `row`, if it's laid.
    pub fn board_at(&self, row: usize, x: f32) -> bool {
        self.boards.iter().any(|b| {
            b.row == row
                && b.drift[1] <= 0.0
                && b.drift[0].abs() < 0.3
                && (x - b.x - b.drift[0] - BOARD * 0.5).abs() <= BOARD * 0.5 + 0.3
        })
    }
}

/// The way a lane runs: the near boards to the right, the far ones to the left, the wading lanes by turns.
fn lane_dir(z: f32, lane: Lane) -> f32 {
    match lane {
        Lane::Boards(0) => 1.0,
        Lane::Boards(_) => -1.0,
        Lane::Ground => {
            if (z.round() as i32).rem_euclid(2) == 0 {
                1.0
            } else {
                -1.0
            }
        }
    }
}

/// What someone wears to cross water `depth` m deep (`covers`: the doorway overshoes rather than boots).
fn feet_for(depth: f32, lane: Lane, covers: bool) -> Feet {
    if depth > 0.45 {
        Feet::Waders
    } else if depth > 0.12 {
        if covers {
            Feet::Covers
        } else {
            Feet::Wellies
        }
    } else if lane == Lane::Ground {
        Feet::Wellies
    } else {
        Feet::Shoes
    }
}

/// On the boards, those going right keep to the near side and those going left to the far, so two who meet
/// pass, one in front of the other.
fn keep_right(z: f32, dir: f32, lane: Lane) -> f32 {
    match lane {
        Lane::Boards(_) => z - 0.22 * dir.signum(),
        Lane::Ground => z,
    }
}

impl Person {
    fn new(look: Look, x: f32, z: f32, dir: f32, lane: Lane) -> Person {
        Person {
            // on the boards, in file, slower
            speed: if lane == Lane::Ground { 1.0 } else { 0.62 }
                + 0.25 * crate::band::hash(look.seed, 3),
            phase: crate::band::hash(look.seed, 4) * 4.0,
            look,
            x,
            z,
            dir,
            lane,
            tilt: 0.0,
            inside_out: 0.0,
            gust: 0.0,
            crew: None,
        }
    }

    /// The water over their feet (m).
    pub fn water(&self, ground: &Ground) -> f32 {
        match self.lane {
            Lane::Ground => ground.depth(self.x, self.z) / 100.0,
            Lane::Boards(_) => {
                let s = ground.surface(self.x, self.z).unwrap_or(0.0);
                ((s - DECK) / 100.0).max(0.0)
            }
        }
    }

    /// How high their feet are above the paving (m): on the boards, the deck.
    pub fn lift(&self, ground: &Ground) -> f32 {
        match self.lane {
            Lane::Ground => 0.0,
            Lane::Boards(_) => ((DECK - ground.paving(self.x, self.z)) / 100.0).max(0.0),
        }
    }
}
