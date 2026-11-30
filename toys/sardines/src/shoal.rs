//! The shoal: each sardine follows Couzin, Krause, James, Ruxton and Franks's three zones (Journal of
//! Theoretical Biology 218, 2002), in the side plane of the picture. Within the zone of repulsion it turns away
//! from those too near, and nothing else counts; otherwise it turns with those in the zone of orientation and
//! toward those in the zone of attraction, half each; it sees nothing in a blind cone behind it (a field of
//! perception of 270 degrees), errs a little (0.05 rad), and turns no faster than its turning rate. With the
//! orientation zone narrow and the attraction zone wide, the paper's groups form a torus: they mill round an
//! empty core. Nothing here makes the ball turn; it turns because of that.
//!
//! On top of Couzin's rules, the predators: a fish inside a predator's reach turns away from it and swims
//! faster, harder the nearer it is (the hole that opens round a strike). The dolphins' ring is a wall round the
//! ball: a fish heading out across it is turned along it, as fish turn along a tank's wall, unless it is
//! frightened; in that pen the torus forms whatever the start. The surface is a wall; with nothing
//! below them, sardines go down by day (SANBI: they rise at dusk and go down at dawn). Neighbours are found
//! through a grid of cells as wide as the orientation zone; the attraction zone's far neighbours are summed a
//! coarser cell at a time (their count and centre), so a couple of thousand fish step in about a millisecond.

/// A sardine's length (m): the unit the zones are measured in (SANBI: close to 25 cm standard length).
pub const BL: f32 = 0.2;
/// The zones (m): repulsion, orientation, attraction (rr = 1 body length; Δro small, Δra wide: the torus).
/// Each sardine drawn stands for many (the ball holds hundreds of cut fish, not tens of thousands), so the zones
/// are measured against the drawn fish: one keeps about its own drawn length from the next.
const RR: f32 = 0.8 * BL;
const RO: f32 = 6.0 * BL;
const RA: f32 = 30.0 * BL;
/// The fine grid's cells (m): at least the widest orientation zone tried.
const CELL: f32 = 6.0 * BL;
/// The field of perception: the cosine of half the blind cone's complement (270 degrees seen).
const SEEN_COS: f32 = -0.707;
/// Speed (m/s): cruising, and the most a fright adds.
pub const CRUISE: f32 = 4.0 * BL;
const BURST: f32 = 9.0 * BL;
/// Turning rates (rad/s): calm, and frightened.
const TURN: f32 = 0.6;
const TURN_FLEE: f32 = 1.5;
/// How hard a fish turns from a predator against its wish to stay with the others.
const FLEE: f32 = 1.6;
/// The error on each choice (rad, a step): Couzin's 0.05 at his 0.1 s step, here at a 24th of a second.
const ERR: f32 = 0.032;
/// How fast the shoal goes down when nothing holds it up (m/s), a drift under its swimming.
const SINK: f32 = 0.15;
/// How fast the dolphins working below drive it up (m/s).
const RISE: f32 = 0.1;
/// Where the dolphins hold the ball: its middle this deep (m), its top just under the surface.
pub const HELD: f32 = -5.5;
/// How hard the dolphins' ring turns a fish back in, against its wish to stay with the others.
const PEN: f32 = 8.0;
/// The world the grid covers (m): x from -W to W, y from BOTTOM to 0 (the surface).
pub const W: f32 = 24.0;
pub const BOTTOM: f32 = -34.0;
/// The reef's highest rocks (m), as table.wgsl's `reef` cuts them: the picture's floor, drawn, not a sounding.
/// A fish nearing it turns along it, as along the surface, and a sinking shoal settles above it.
pub const FLOOR: f32 = -14.0;
/// How far above the reef a fish begins to turn from it (m).
const FLOOR_FEEL: f32 = 3.0;
/// How far inside the picture's side a fish begins to turn back (m).
const FRAME_FEEL: f32 = 2.0;

/// The zones and the turning, as numbers a tool may change (examples/sim.rs); the defaults are the toy's.
#[derive(Clone, Copy)]
pub struct Zones {
    pub rr: f32,
    pub ro: f32,
    pub ra: f32,
    pub turn: f32,
    pub err: f32,
}

impl Default for Zones {
    fn default() -> Zones {
        Zones {
            rr: RR,
            ro: RO,
            ra: RA,
            turn: TURN,
            err: ERR,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Fish {
    pub p: [f32; 2],
    /// heading, a unit vector
    pub d: [f32; 2],
    pub speed: f32,
    /// how frightened (0..1), easing off
    pub fear: f32,
    /// the tail's beat (rad), and false while it is eaten and waits to come back
    pub beat: f32,
    pub alive: bool,
    /// seconds until an eaten fish comes back, from the edge of the run
    pub wait: f32,
}

/// Something the fish flee: where it is, how far they keep (m), and how frightening (0..1).
#[derive(Clone, Copy)]
pub struct Threat {
    pub p: [f32; 2],
    pub reach: f32,
    pub fright: f32,
    /// Where a fish it frightens goes: straight away from it, or (Some) into the ball, to hide among the
    /// others ("each fish scrambles to get away from the surface of the ball and hide in the interior").
    pub hide: Option<[f32; 2]>,
}

pub struct Shoal {
    pub fish: Vec<Fish>,
    pub keep_close: bool,
    /// dolphins below are driving the shoal up (their switch)
    pub held_up: bool,
    /// the ring of dolphins round the ball (its middle and radius, m): a fish outside it is turned back in,
    /// unless it is frightened; None when nothing holds it
    pub pen: Option<([f32; 2], f32)>,
    /// the picture's sides: the camera's middle x and half its width (m); a fish nearing one turns back, softly,
    /// so the shoal never leaves the picture or heaps against its edge (the camera's frame, not the sea's)
    pub frame: [f32; 2],
    rng: u64,
    pub zones: Zones,
    // the fine grid: cells CELL wide, fish sorted into them
    cols: usize,
    rows: usize,
    start: Vec<u32>,
    order: Vec<u32>,
    // the coarse grid: per cell, the count and the sum of positions
    ccols: usize,
    crows: usize,
    csum: Vec<[f32; 3]>,
    next: Vec<Fish>,
    ball: [f32; 2],
    // kept from step to step, so a step makes nothing new: the fish's cells, the sort's fill, the ball's distances
    keys: Vec<u32>,
    fill: Vec<u32>,
    dists: Vec<f32>,
}

const COARSE: f32 = 5.0 * BL;

pub fn rand(s: &mut u64) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 40) as f32 / (1u64 << 24) as f32
}

fn norm(v: [f32; 2]) -> Option<[f32; 2]> {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    (l > 1e-6).then(|| [v[0] / l, v[1] / l])
}

impl Shoal {
    /// `n` fish in a loose cloud round `at`, heading every way.
    pub fn new(n: usize, at: [f32; 2], seed: u64) -> Shoal {
        let mut rng = seed | 1;
        let mut fish = Vec::with_capacity(n);
        for _ in 0..n {
            let a = rand(&mut rng) * std::f32::consts::TAU;
            let r = 4.5 * rand(&mut rng).sqrt();
            let h = rand(&mut rng) * std::f32::consts::TAU;
            fish.push(Fish {
                p: [at[0] + r * a.cos() * 1.3, at[1] + r * a.sin()],
                d: [h.cos(), h.sin()],
                speed: CRUISE,
                fear: 0.0,
                beat: rand(&mut rng) * std::f32::consts::TAU,
                alive: true,
                wait: 0.0,
            });
        }
        let cols = (2.0 * W / CELL).ceil() as usize;
        let rows = (-BOTTOM / CELL).ceil() as usize + 1;
        let ccols = (2.0 * W / COARSE).ceil() as usize;
        let crows = (-BOTTOM / COARSE).ceil() as usize + 1;
        Shoal {
            fish,
            keep_close: true,
            held_up: true,
            pen: None,
            frame: [0.0, W],
            zones: Zones::default(),
            rng,
            cols,
            rows,
            start: vec![0; cols * rows + 1],
            order: vec![0; n],
            ccols,
            crows,
            csum: vec![[0.0; 3]; ccols * crows],
            next: Vec::with_capacity(n),
            keys: Vec::with_capacity(n),
            fill: Vec::new(),
            dists: Vec::with_capacity(n),
            ball: at,
        }
    }

    fn cell(&self, p: [f32; 2]) -> (usize, usize) {
        let c = ((p[0] + W) / CELL).clamp(0.0, self.cols as f32 - 1.0) as usize;
        let r = ((-p[1]) / CELL).clamp(0.0, self.rows as f32 - 1.0) as usize;
        (c, r)
    }

    fn ccell(&self, p: [f32; 2]) -> (usize, usize) {
        let c = ((p[0] + W) / COARSE).clamp(0.0, self.ccols as f32 - 1.0) as usize;
        let r = ((-p[1]) / COARSE).clamp(0.0, self.crows as f32 - 1.0) as usize;
        (c, r)
    }

    /// Sorts the living fish into the fine grid (a counting sort) and sums the coarse one.
    fn sort(&mut self) {
        self.start.iter_mut().for_each(|s| *s = 0);
        self.csum.iter_mut().for_each(|s| *s = [0.0; 3]);
        let n = self.fish.len();
        let mut keys = std::mem::take(&mut self.keys);
        keys.clear();
        keys.resize(n, u32::MAX);
        for i in 0..n {
            let f = self.fish[i];
            if !f.alive {
                continue;
            }
            let (c, r) = self.cell(f.p);
            let k = r * self.cols + c;
            keys[i] = k as u32;
            self.start[k + 1] += 1;
            let (cc, cr) = self.ccell(f.p);
            let s = &mut self.csum[cr * self.ccols + cc];
            s[0] += 1.0;
            s[1] += f.p[0];
            s[2] += f.p[1];
        }
        for k in 1..self.start.len() {
            self.start[k] += self.start[k - 1];
        }
        let mut fill = std::mem::take(&mut self.fill);
        fill.clear();
        fill.extend_from_slice(&self.start);
        self.order.resize(n, 0);
        for (i, &k) in keys.iter().enumerate() {
            if k != u32::MAX {
                let k = k as usize;
                self.order[fill[k] as usize] = i as u32;
                fill[k] += 1;
            }
        }
        self.keys = keys;
        self.fill = fill;
    }

    /// Couzin's desired direction for fish `i` (None: keep on as it is).
    fn social(&self, i: usize) -> Option<[f32; 2]> {
        let f = self.fish[i];
        let (c, r) = self.cell(f.p);
        let (mut rep, mut ori, mut nr, mut no) = ([0.0f32; 2], [0.0f32; 2], 0, 0);
        for rr in r.saturating_sub(1)..=(r + 1).min(self.rows - 1) {
            for cc in c.saturating_sub(1)..=(c + 1).min(self.cols - 1) {
                let k = rr * self.cols + cc;
                for &j in &self.order[self.start[k] as usize..self.start[k + 1] as usize] {
                    let j = j as usize;
                    if j == i {
                        continue;
                    }
                    let g = &self.fish[j];
                    let dx = [g.p[0] - f.p[0], g.p[1] - f.p[1]];
                    let d2 = dx[0] * dx[0] + dx[1] * dx[1];
                    if d2 < self.zones.rr * self.zones.rr {
                        let d = d2.sqrt().max(1e-4);
                        rep[0] -= dx[0] / d;
                        rep[1] -= dx[1] / d;
                        nr += 1;
                    } else if nr == 0 && d2 < self.zones.ro * self.zones.ro {
                        let d = d2.sqrt();
                        if (dx[0] * f.d[0] + dx[1] * f.d[1]) / d > SEEN_COS {
                            ori[0] += g.d[0];
                            ori[1] += g.d[1];
                            no += 1;
                        }
                    }
                }
            }
        }
        if nr > 0 {
            return norm(rep);
        }
        let att = if self.keep_close {
            self.attraction(f)
        } else {
            None
        };
        let ori = if no > 0 {
            norm([ori[0] + f.d[0], ori[1] + f.d[1]])
        } else {
            None
        };
        match (ori, att) {
            (Some(o), Some(a)) => norm([o[0] + a[0], o[1] + a[1]]),
            (Some(o), None) => Some(o),
            (None, Some(a)) => Some(a),
            (None, None) => None,
        }
    }

    /// Toward the shoal within the attraction zone, seen a coarse cell at a time (each cell's fish as one
    /// weight at their centre), outside the blind cone.
    fn attraction(&self, f: Fish) -> Option<[f32; 2]> {
        let (c, r) = self.ccell(f.p);
        let (ro, ra) = (self.zones.ro, self.zones.ra);
        let reach = (ra / COARSE).ceil() as usize;
        let mut a = [0.0f32; 2];
        for rr in r.saturating_sub(reach)..=(r + reach).min(self.crows - 1) {
            for cc in c.saturating_sub(reach)..=(c + reach).min(self.ccols - 1) {
                let s = self.csum[rr * self.ccols + cc];
                if s[0] < 0.5 {
                    continue;
                }
                let m = [s[1] / s[0] - f.p[0], s[2] / s[0] - f.p[1]];
                let d = (m[0] * m[0] + m[1] * m[1]).sqrt();
                if !(ro..=ra).contains(&d) || (m[0] * f.d[0] + m[1] * f.d[1]) / d < SEEN_COS {
                    continue;
                }
                a[0] += s[0] * m[0] / d;
                a[1] += s[0] * m[1] / d;
            }
        }
        norm(a)
    }

    /// One step of `dt` seconds with these threats about. Returns nothing; eaten fish are marked by `eat`.
    pub fn step(&mut self, dt: f32, threats: &[Threat], ball: [f32; 2]) {
        self.sort();
        self.ball = ball;
        self.next.clear();
        for i in 0..self.fish.len() {
            let mut f = self.fish[i];
            if !f.alive {
                f.wait -= dt;
                if f.wait <= 0.0 {
                    f = self.arrive(f);
                }
                self.next.push(f);
                continue;
            }
            // a fish far from the ball is lost to the run (or to what was waiting there); another takes its place
            if (f.p[0] - ball[0]).abs() > 13.0 || (f.p[1] - ball[1]).abs() > 12.0 {
                f.alive = false;
                f.wait = 1.0 + 3.0 * rand(&mut self.rng);
                self.next.push(f);
                continue;
            }
            let want = self.social(i).unwrap_or(f.d);
            let mut w = want;
            // the predators: away, harder the nearer
            let mut flee = [0.0f32; 2];
            let mut fright = 0.0f32;
            for t in threats {
                let dx = [f.p[0] - t.p[0], f.p[1] - t.p[1]];
                let d = (dx[0] * dx[0] + dx[1] * dx[1]).sqrt();
                if d < t.reach && d > 1e-4 {
                    let k = (1.0 - d / t.reach) * t.fright;
                    let away = match t.hide {
                        Some(c) => {
                            norm([c[0] - f.p[0], c[1] - f.p[1]]).unwrap_or([dx[0] / d, dx[1] / d])
                        }
                        None => [dx[0] / d, dx[1] / d],
                    };
                    flee[0] += away[0] * k;
                    flee[1] += away[1] * k;
                    fright = fright.max(k);
                }
            }
            if fright > 0.0 {
                w[0] += flee[0] * FLEE;
                w[1] += flee[1] * FLEE;
            }
            if let Some(back) = self.pen_back(f) {
                w[0] += back[0];
                w[1] += back[1];
            }
            // the surface: a wall (and the run's edges, softly)
            if f.p[1] > -0.35 {
                w[1] -= (f.p[1] + 0.35) * 6.0 + 0.3;
            }
            if f.p[0].abs() > W - 3.0 {
                w[0] -= f.p[0].signum() * (f.p[0].abs() - (W - 3.0));
            }
            let side = f.p[0] - self.frame[0];
            let edge = self.frame[1] - FRAME_FEEL;
            if self.pen.is_none() && side.abs() > edge {
                w[0] -= side.signum() * (side.abs() - edge) * 1.5;
            }
            let low = FLOOR + FLOOR_FEEL;
            if f.p[1] < low {
                w[1] += (low - f.p[1]) * 1.5;
            }
            let mut want = norm(w).unwrap_or(f.d);
            let e = (rand(&mut self.rng) + rand(&mut self.rng) + rand(&mut self.rng) - 1.5)
                * 2.0
                * self.zones.err;
            want = [
                want[0] * e.cos() - want[1] * e.sin(),
                want[0] * e.sin() + want[1] * e.cos(),
            ];
            f.fear = (f.fear * (-dt / 0.6).exp()).max(fright.min(1.0));
            let rate = self.zones.turn + (TURN_FLEE - self.zones.turn) * f.fear;
            f.d = turn(f.d, want, rate * dt);
            let target = CRUISE + BURST * f.fear;
            f.speed += (target - f.speed) * (1.0 - (-dt / 0.15).exp());
            f.p[0] += f.d[0] * f.speed * dt;
            f.p[1] += f.d[1] * f.speed * dt;
            // going down, as sardines do by day; with the dolphins working below, kept up near the surface
            let up = if self.held_up {
                ((HELD - self.ball[1]) * 0.1).clamp(-SINK, RISE)
            } else {
                -SINK
            };
            // a sinking shoal settles over the reef
            let up = if f.p[1] < FLOOR + FLOOR_FEEL + 0.5 {
                up.max(0.0)
            } else {
                up
            };
            f.p[1] += up * dt;
            f.p[1] = f.p[1].clamp(FLOOR + 0.6, -0.05);
            f.beat += dt * (8.0 + 10.0 * f.speed / CRUISE);
            self.next.push(f);
        }
        std::mem::swap(&mut self.fish, &mut self.next);
    }

    /// The dolphins' ring turning fish `f` back in: nothing inside most of the ring; past that, a fish heading
    /// out is turned along the ring (as fish turn along a tank's wall), and one outside it drawn back in, harder
    /// the further out it is. A frightened fish breaks through it.
    fn pen_back(&self, f: Fish) -> Option<[f32; 2]> {
        let (c, r) = self.pen?;
        let n = [f.p[0] - c[0], f.p[1] - c[1]];
        let d = (n[0] * n[0] + n[1] * n[1]).sqrt();
        let out = (d - r * 0.8) / (r * 0.4);
        (out > 0.0 && d > 1e-4).then(|| {
            let n = [n[0] / d, n[1] / d];
            let k = out.min(1.5) * PEN * (1.0 - 0.6 * f.fear);
            let heading_out = (f.d[0] * n[0] + f.d[1] * n[1]).max(0.0);
            let back = heading_out * k + (out - 1.0).max(0.0) * k * 0.5;
            [-n[0] * back, -n[1] * back]
        })
    }

    /// An eaten fish's place taken by one arriving from the run: from below the ball, or from the side when
    /// nothing holds it, heading in.
    fn arrive(&mut self, mut f: Fish) -> Fish {
        let side = if rand(&mut self.rng) < 0.5 { -1.0 } else { 1.0 };
        let b = self.ball;
        if let Some((c, r)) = self.pen {
            let a = (rand(&mut self.rng) - 0.5) * 2.4;
            let (s, k) = a.sin_cos();
            f.p = [c[0] + (r + 0.6) * s, (c[1] - (r + 0.6) * k).min(-0.5)];
            f.d = [-s, k];
        } else {
            f.p = [
                (b[0] + side * (7.0 + 1.5 * rand(&mut self.rng))).clamp(-W + 1.0, W - 1.0),
                (b[1] + 3.0 * (rand(&mut self.rng) - 0.5)).min(-0.5),
            ];
            f.d = [-side, 0.0];
        }
        f.speed = CRUISE;
        f.fear = 0.0;
        f.alive = true;
        f
    }

    /// Fish `i` is eaten; another comes in from the run after a while.
    pub fn eat(&mut self, i: usize) {
        let w = 4.0 + 6.0 * rand(&mut self.rng);
        if let Some(f) = self.fish.get_mut(i) {
            f.alive = false;
            f.wait = w;
        }
    }

    /// The nearest living fish to `p` within `r` (m).
    pub fn nearest(&self, p: [f32; 2], r: f32) -> Option<usize> {
        let mut best = (r * r, None);
        for (i, f) in self.fish.iter().enumerate() {
            if !f.alive {
                continue;
            }
            let d2 = (f.p[0] - p[0]).powi(2) + (f.p[1] - p[1]).powi(2);
            if d2 < best.0 {
                best = (d2, Some(i));
            }
        }
        best.1
    }

    /// The shoal's middle and size: the centre of the fish near its densest part (the part nearest where it
    /// was, if it has split: the dolphins stay with the one they hold), and the distance that holds most of them
    /// (m).
    pub fn ball(&mut self, was: Option<[f32; 2]>) -> ([f32; 2], f32) {
        // the coarse cell with the most fish round it, then the mean of the fish within 8 m of it
        let mut best = (0.0f32, [0.0f32, -5.0]);
        for r in 0..self.crows {
            for c in 0..self.ccols {
                let mut n = 0.0;
                let mut s = [0.0f32; 2];
                for rr in r.saturating_sub(2)..=(r + 2).min(self.crows - 1) {
                    for cc in c.saturating_sub(2)..=(c + 2).min(self.ccols - 1) {
                        let q = self.csum[rr * self.ccols + cc];
                        n += q[0];
                        s[0] += q[1];
                        s[1] += q[2];
                    }
                }
                if n < 1.0 {
                    continue;
                }
                let m = [s[0] / n, s[1] / n];
                let near = was.map_or(1.0, |w| {
                    (-((m[0] - w[0]).powi(2) + (m[1] - w[1]).powi(2)).sqrt() / 4.0).exp()
                });
                if n * near > best.0 {
                    best = (n * near, m);
                }
            }
        }
        let c0 = best.1;
        let (mut n, mut s) = (0.0f32, [0.0f32; 2]);
        for f in self.fish.iter().filter(|f| f.alive) {
            if (f.p[0] - c0[0]).powi(2) + (f.p[1] - c0[1]).powi(2) < 64.0 {
                n += 1.0;
                s[0] += f.p[0];
                s[1] += f.p[1];
            }
        }
        if n < 1.0 {
            return (c0, 2.0);
        }
        let c = [s[0] / n, s[1] / n];
        let mut d = std::mem::take(&mut self.dists);
        d.clear();
        d.extend(
            self.fish
                .iter()
                .filter(|f| f.alive)
                .map(|f| ((f.p[0] - c[0]).powi(2) + (f.p[1] - c[1]).powi(2)).sqrt())
                .filter(|&d| d < 8.0),
        );
        let r = if d.is_empty() {
            2.0
        } else {
            let k = d.len() * 4 / 5;
            *d.select_nth_unstable_by(k, |a, b| a.total_cmp(b)).1
        };
        self.dists = d;
        (c, r.max(0.8))
    }
}

impl Shoal {
    /// The middle of all the live fish (m): where the camera looks when nothing holds them in one ball.
    pub fn middle(&self) -> Option<[f32; 2]> {
        let (mut n, mut s) = (0.0f32, [0.0f32; 2]);
        for f in self.fish.iter().filter(|f| f.alive) {
            n += 1.0;
            s[0] += f.p[0];
            s[1] += f.p[1];
        }
        (n > 0.0).then(|| [s[0] / n, s[1] / n])
    }
}

/// Turns heading `d` toward `want` by at most `max` radians.
pub fn turn(d: [f32; 2], want: [f32; 2], max: f32) -> [f32; 2] {
    let cross = d[0] * want[1] - d[1] * want[0];
    let dot = d[0] * want[0] + d[1] * want[1];
    let a = cross.atan2(dot).clamp(-max, max);
    let (s, c) = a.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}
