//! The board and what slides on it: nineteen carrommen and the striker as discs on the powdered playing
//! surface, in metres from the board's centre, x to the right and y away from seat 0 (the south side).
//!
//! The sizes are the International Carrom Federation's (SOURCES.md): a playing surface 74 cm square, pockets
//! 4.45 cm across at the corners, carrommen 3.02 to 3.18 cm across and 5.25 to 5.50 g, the striker at most
//! 4.13 cm and 15 g, the two base lines 47 cm long, the lower 10.15 cm from the frame and the other 3.18 cm
//! further in, closed by base circles 3.18 cm across. The physics is written here: Coulomb friction on the
//! powder (a slide slowed at a steady rate, faster without powder, plus a little drag), impulses between
//! discs with a coefficient of restitution, rebounds off the frame's cushions that keep part of the speed,
//! and a disc falling once its centre is over a pocket. The numbers that aren't the ICF's are tuned, not
//! measured (no measurement of a carrom board's friction or restitution was found).
//!
//! It runs in fixed ticks of 1/240 s, each cut into equal substeps from the state alone (so short that the
//! fastest disc moves under a third of a carromman's radius in one), so a stroke from a position always comes
//! out the same, however the frames fall, on any machine: only `+ - * /` and `sqrt` (IEEE exact) are used.
//! Nothing allocates while it runs.

/// Half the playing surface's side (m): 74 cm square.
pub const HALF: f64 = 0.37;
/// A pocket's radius (m): 4.45 cm across.
pub const POCKET_R: f64 = 0.02225;
/// A pocket's centre from the board's centre, along x and y (m): the hole is cut into the corner, its rim
/// touching both cushions.
pub const POCKET_C: f64 = HALF - POCKET_R;
/// A carromman's radius and mass (m, kg): 3.10 cm across, 5.4 g.
pub const COIN_R: f64 = 0.0155;
pub const COIN_M: f64 = 0.0054;
/// The striker's (m, kg): 4.13 cm across, 15 g.
pub const STRIKER_R: f64 = 0.02065;
pub const STRIKER_M: f64 = 0.015;
/// The lower base line from the frame, the gap to the upper one, and their length (m).
pub const BASE_IN: f64 = 0.1015;
pub const BASE_GAP: f64 = 0.0318;
pub const BASE_LEN: f64 = 0.47;
/// A base circle's radius (m), and the red within it.
pub const BASE_CIRCLE_R: f64 = 0.0159;
pub const BASE_RED_R: f64 = 0.0127;
/// The striker's centre from the board's centre toward its player, on the base lines (it touches both).
pub const STRIKER_V: f64 = -(HALF - BASE_IN - BASE_GAP * 0.5);
/// How far the striker's centre may go along the base line either way: covering a base circle fully.
pub const STRIKER_U_MAX: f64 = BASE_LEN * 0.5 - BASE_CIRCLE_R;
/// The centre circle's radius (m), where the queen goes, and the outer circle's, within which dues are put.
pub const CENTRE_R: f64 = 0.0159;
pub const OUTER_R: f64 = 0.085;

/// Gravity (m/s²) and the friction of a disc sliding on the board, with its powder and without.
const G: f64 = 9.81;
const MU_POWDER: f64 = 0.105;
const MU_BARE: f64 = 0.30;
/// A little drag besides (1/s): the powder ploughed ahead of a fast disc.
const DRAG: f64 = 0.35;
/// Restitution: a carromman on a carromman, the striker on a carromman, a disc on a cushion; and how much of
/// its speed along the cushion a disc keeps.
const E_COIN: f64 = 0.86;
const E_STRIKER: f64 = 0.80;
const E_CUSHION: f64 = 0.68;
const CUSHION_KEEP: f64 = 0.92;
/// Below this speed a disc stops (m/s).
const REST: f64 = 0.004;

/// One tick of the board's clock (s).
pub const TICK: f64 = 1.0 / 240.0;

/// What a disc is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Striker,
    Queen,
    White,
    Black,
}

/// Disc 0 is the striker, 1 the queen, 2..11 the whites, 11..20 the blacks.
pub const N: usize = 20;
pub const STRIKER: usize = 0;
pub const QUEEN: usize = 1;
pub const WHITES: std::ops::Range<usize> = 2..11;
pub const BLACKS: std::ops::Range<usize> = 11..20;

pub fn kind(i: usize) -> Kind {
    match i {
        STRIKER => Kind::Striker,
        QUEEN => Kind::Queen,
        i if i < 11 => Kind::White,
        _ => Kind::Black,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Disc {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub r: f64,
    pub m: f64,
    /// On the playing surface (not in a pocket, not off the board).
    pub on: bool,
}

/// Something the sound and the picture hear about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// Two discs struck: their indices, the impulse's speed (m/s of closing), where.
    Disc {
        a: usize,
        b: usize,
        speed: f64,
        at: [f64; 2],
    },
    /// A disc struck a cushion at this speed into it.
    Cushion { a: usize, speed: f64, at: [f64; 2] },
    /// A disc fell into the pocket at `pocket` (0 SW, 1 SE, 2 NE, 3 NW) at this speed.
    Pocket { a: usize, pocket: usize, speed: f64 },
}

/// The most hits kept between two takes (a tick of a break holds a few dozen at most).
const MOST_HITS: usize = 96;

/// The pockets' centres, SW, SE, NE, NW.
pub const POCKETS: [[f64; 2]; 4] = [
    [-POCKET_C, -POCKET_C],
    [POCKET_C, -POCKET_C],
    [POCKET_C, POCKET_C],
    [-POCKET_C, POCKET_C],
];

#[derive(Clone, Debug)]
pub struct Board {
    pub d: [Disc; N],
    /// The powder on the board (the switch): off, every disc drags.
    pub powder: bool,
    /// Hits since the last `take_hits` (only while `hearing`).
    hits: Vec<Hit>,
    pub hearing: bool,
    /// What fell this stroke, in order (disc indices), and how many.
    pub fell: [u8; N],
    pub fell_n: usize,
    /// Whether the striker has touched a carromman this stroke (for the break).
    pub touched: bool,
    /// Work done (a disc moved one substep), for the computer's budget.
    pub work: u64,
    /// Seconds since the stroke began.
    pub stroke_t: f64,
}

impl Board {
    /// The carrommen arranged for the break (ICF law 41): the queen in the centre circle, six round her
    /// alternately black and white, then twelve: three whites in a "Y" with the first row's whites, the rest
    /// alternately. The striker is off the board until placed.
    pub fn new() -> Board {
        let coin = |p: [f64; 2]| Disc {
            p,
            v: [0.0; 2],
            r: COIN_R,
            m: COIN_M,
            on: true,
        };
        let mut d = [coin([0.0; 2]); N];
        d[STRIKER] = Disc {
            p: [0.0, STRIKER_V],
            v: [0.0; 2],
            r: STRIKER_R,
            m: STRIKER_M,
            on: false,
        };
        let gap = 2.0 * COIN_R + 2e-5;
        let (sin60, cos60) = (0.866_025_403_784_438_6, 0.5);
        // six directions (60° apart) and the six between them, the first pointing away from seat 0
        let six: [[f64; 2]; 6] = [
            [0.0, 1.0],
            [sin60, cos60],
            [sin60, -cos60],
            [0.0, -1.0],
            [-sin60, -cos60],
            [-sin60, cos60],
        ];
        let (mut w, mut b) = (WHITES.start, BLACKS.start);
        let mut put = |white: bool, p: [f64; 2], d: &mut [Disc; N]| {
            let i = if white {
                w += 1;
                w - 1
            } else {
                b += 1;
                b - 1
            };
            d[i] = coin(p);
        };
        for (k, u) in six.iter().enumerate() {
            put(k % 2 == 0, [u[0] * gap, u[1] * gap], &mut d);
        }
        // the second row, going round: on each direction at two gaps, and between each pair at √3 gaps
        for k in 0..6 {
            let u = six[k];
            let n = six[(k + 1) % 6];
            // straight out from the first row: white (from its whites, the "Y"; from its blacks, the
            // alternation going round the row, white, black, white)
            put(true, [u[0] * 2.0 * gap, u[1] * 2.0 * gap], &mut d);
            // between two of those: black
            let m = [(u[0] + n[0]) * gap, (u[1] + n[1]) * gap];
            put(false, m, &mut d);
        }
        d[QUEEN] = coin([0.0, 0.0]);
        Board {
            d,
            powder: true,
            hits: Vec::with_capacity(MOST_HITS),
            hearing: false,
            fell: [0; N],
            fell_n: 0,
            touched: false,
            work: 0,
            stroke_t: 0.0,
        }
    }

    /// Whether anything is moving.
    pub fn moving(&self) -> bool {
        self.d
            .iter()
            .any(|d| d.on && (d.v[0] != 0.0 || d.v[1] != 0.0))
    }

    /// The hits since the last take, into `out` (cleared first; nothing allocated once it has room).
    pub fn take_hits(&mut self, out: &mut Vec<Hit>) {
        out.clear();
        out.append(&mut self.hits);
    }

    fn hear(&mut self, h: Hit) {
        if self.hearing && self.hits.len() < MOST_HITS {
            self.hits.push(h);
        }
    }

    /// A new stroke: the striker at `p` (on the board) sent off at `v` (m/s).
    pub fn strike(&mut self, p: [f64; 2], v: [f64; 2]) {
        let s = &mut self.d[STRIKER];
        s.p = p;
        s.v = if v[0].is_finite() && v[1].is_finite() {
            v
        } else {
            [0.0; 2]
        };
        s.on = true;
        self.fell_n = 0;
        self.touched = false;
        self.stroke_t = 0.0;
    }

    /// One tick of the clock.
    pub fn tick(&mut self) {
        self.stroke_t += TICK;
        let vmax = self
            .d
            .iter()
            .filter(|d| d.on)
            .map(|d| d.v[0] * d.v[0] + d.v[1] * d.v[1])
            .fold(0.0f64, f64::max)
            .sqrt();
        if vmax == 0.0 {
            return;
        }
        let travel = vmax * TICK;
        let steps = ((travel / (0.3 * COIN_R)).ceil() as usize).clamp(1, 64);
        let dt = TICK / steps as f64;
        for _ in 0..steps {
            self.substep(dt);
        }
    }

    fn substep(&mut self, dt: f64) {
        let mu = if self.powder { MU_POWDER } else { MU_BARE };
        let slow = mu * G * dt;
        for i in 0..N {
            let d = &mut self.d[i];
            if !d.on || (d.v[0] == 0.0 && d.v[1] == 0.0) {
                continue;
            }
            self.work += 1;
            let sp = (d.v[0] * d.v[0] + d.v[1] * d.v[1]).sqrt();
            let next = (sp - slow) * (1.0 - DRAG * dt);
            if next <= REST {
                d.v = [0.0; 2];
                continue;
            }
            let k = next / sp;
            d.v = [d.v[0] * k, d.v[1] * k];
            d.p = [d.p[0] + d.v[0] * dt, d.p[1] + d.v[1] * dt];
        }
        self.collide();
        for i in 0..N {
            self.edges(i);
        }
    }

    /// Discs that overlap push apart, and those closing strike.
    fn collide(&mut self) {
        for i in 0..N {
            if !self.d[i].on {
                continue;
            }
            for j in i + 1..N {
                let (a, b) = (self.d[i], self.d[j]);
                if !b.on {
                    continue;
                }
                let moving = |d: &Disc| d.v[0] != 0.0 || d.v[1] != 0.0;
                if !moving(&a) && !moving(&b) {
                    continue;
                }
                let dx = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
                let rr = a.r + b.r;
                let d2 = dx[0] * dx[0] + dx[1] * dx[1];
                if d2 >= rr * rr || d2 == 0.0 {
                    continue;
                }
                self.work += 1;
                let dist = d2.sqrt();
                let n = [dx[0] / dist, dx[1] / dist];
                let (wa, wb) = (1.0 / a.m, 1.0 / b.m);
                // apart, each by its share
                let over = rr - dist;
                let (sa, sb) = (over * wa / (wa + wb), over * wb / (wa + wb));
                let vn = (b.v[0] - a.v[0]) * n[0] + (b.v[1] - a.v[1]) * n[1];
                let mut pa = [a.p[0] - n[0] * sa, a.p[1] - n[1] * sa];
                let mut pb = [b.p[0] + n[0] * sb, b.p[1] + n[1] * sb];
                let (mut va, mut vb) = (a.v, b.v);
                if vn < 0.0 {
                    let e = if i == STRIKER { E_STRIKER } else { E_COIN };
                    let jn = -(1.0 + e) * vn / (wa + wb);
                    va = [va[0] - jn * wa * n[0], va[1] - jn * wa * n[1]];
                    vb = [vb[0] + jn * wb * n[0], vb[1] + jn * wb * n[1]];
                    if i == STRIKER {
                        self.touched = true;
                    }
                    let at = [a.p[0] + n[0] * a.r, a.p[1] + n[1] * a.r];
                    self.hear(Hit::Disc {
                        a: i,
                        b: j,
                        speed: -vn,
                        at,
                    });
                }
                // (never pushed past a cushion)
                for p in [&mut pa, &mut pb] {
                    p[0] = p[0].clamp(-HALF, HALF);
                    p[1] = p[1].clamp(-HALF, HALF);
                }
                self.d[i].p = pa;
                self.d[i].v = va;
                self.d[j].p = pb;
                self.d[j].v = vb;
            }
        }
    }

    /// A pocket takes a disc whose centre is over it; a cushion turns one back.
    fn edges(&mut self, i: usize) {
        let d = self.d[i];
        if !d.on {
            return;
        }
        for (k, c) in POCKETS.iter().enumerate() {
            let (dx, dy) = (d.p[0] - c[0], d.p[1] - c[1]);
            if dx * dx + dy * dy < POCKET_R * POCKET_R {
                let speed = (d.v[0] * d.v[0] + d.v[1] * d.v[1]).sqrt();
                let dd = &mut self.d[i];
                dd.on = false;
                dd.v = [0.0; 2];
                dd.p = *c;
                if self.fell_n < N {
                    self.fell[self.fell_n] = i as u8;
                    self.fell_n += 1;
                }
                self.hear(Hit::Pocket {
                    a: i,
                    pocket: k,
                    speed,
                });
                return;
            }
        }
        let lim = HALF - d.r;
        let mut dd = d;
        let mut hit = 0.0f64;
        for ax in 0..2 {
            if dd.p[ax] > lim || dd.p[ax] < -lim {
                let side = dd.p[ax].signum();
                dd.p[ax] = side * (2.0 * lim - dd.p[ax].abs()).max(-lim);
                if dd.v[ax] * side > 0.0 {
                    hit = hit.max(dd.v[ax].abs());
                    dd.v[ax] = -dd.v[ax] * E_CUSHION;
                    let o = 1 - ax;
                    dd.v[o] *= CUSHION_KEEP;
                }
            }
        }
        if hit > 0.0 {
            self.d[i] = dd;
            self.hear(Hit::Cushion {
                a: i,
                speed: hit,
                at: dd.p,
            });
        } else {
            self.d[i].p = dd.p;
        }
    }

    /// Runs the stroke to rest (or `most` seconds), as fast as it goes: the computer's foresight.
    pub fn settle(&mut self, most: f64) {
        while self.moving() && self.stroke_t < most {
            self.tick();
        }
        self.stop();
    }

    /// Runs the stroke on until it rests (or `most` seconds) or `work` reaches `until`; whether it is over
    /// (then everything is stopped), so a foresight can be spread over frames.
    pub fn settle_within(&mut self, most: f64, until: u64) -> bool {
        while self.moving() && self.stroke_t < most {
            if self.work >= until {
                return false;
            }
            self.tick();
        }
        self.stop();
        true
    }

    /// Everything stops where it is.
    pub fn stop(&mut self) {
        for d in self.d.iter_mut() {
            d.v = [0.0; 2];
        }
    }

    /// Whether a disc of radius `r` at `p` would sit on the board clear of every disc on it but `skip`.
    pub fn clear_at(&self, p: [f64; 2], r: f64, skip: usize) -> bool {
        let lim = HALF - r;
        if !(p[0].abs() <= lim && p[1].abs() <= lim) {
            return false;
        }
        self.d.iter().enumerate().all(|(i, d)| {
            if i == skip || !d.on {
                return true;
            }
            let (dx, dy) = (d.p[0] - p[0], d.p[1] - p[1]);
            dx * dx + dy * dy >= (d.r + r) * (d.r + r)
        })
    }

    /// A free place for a carromman as near `want` as can be, within `most` of the centre (the outer circle
    /// for a due, the centre circle and round it for the queen): rings outward, in a fixed order.
    pub fn free_near(&self, want: [f64; 2], most: f64, skip: usize) -> [f64; 2] {
        if self.clear_at(want, COIN_R, skip) {
            return want;
        }
        let dirs = 24;
        for ring in 1..40 {
            let rad = ring as f64 * COIN_R * 0.5;
            for k in 0..dirs {
                let (s, c) = crate::trig::sin_cos(k as f64 * std::f64::consts::TAU / dirs as f64);
                let p = [want[0] + c * rad, want[1] + s * rad];
                if (p[0] * p[0] + p[1] * p[1]).sqrt() <= most && self.clear_at(p, COIN_R, skip) {
                    return p;
                }
            }
        }
        // nowhere within: the nearest clear place anywhere on the board
        for ring in 1..200 {
            let rad = ring as f64 * COIN_R * 0.5;
            for k in 0..dirs {
                let (s, c) = crate::trig::sin_cos(k as f64 * std::f64::consts::TAU / dirs as f64);
                let p = [want[0] + c * rad, want[1] + s * rad];
                if self.clear_at(p, COIN_R, skip) {
                    return p;
                }
            }
        }
        want
    }

    /// Puts disc `i` back on the board at `p`, still.
    pub fn place(&mut self, i: usize, p: [f64; 2]) {
        let d = &mut self.d[i];
        d.p = p;
        d.v = [0.0; 2];
        d.on = true;
    }

    /// Takes disc `i` off the board (into a pocket's net).
    pub fn lift(&mut self, i: usize) {
        self.d[i].on = false;
        self.d[i].v = [0.0; 2];
    }

    /// How many of a colour are on the board.
    pub fn count(&self, k: Kind) -> usize {
        (0..N).filter(|&i| kind(i) == k && self.d[i].on).count()
    }
}

impl Default for Board {
    fn default() -> Self {
        Board::new()
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
