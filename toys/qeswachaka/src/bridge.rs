//! The bridge: six grass cables hung between stone anchors across the gorge, four side by side for the
//! floor and two higher for the handrails, the handrails tied down to the outer floor cables along the
//! whole span and the floor cables tied to each other by the mat laid across them. Each cable is a chain
//! of masses joined by stiff, slightly stretchy links (position-based dynamics in small steps, XPBD), so
//! under its own weight it hangs in a catenary, under a walker it dips where he stands, and in a gust the
//! whole trough swings sideways like a pendulum hung from the anchors and rolls.
//!
//! How hard each cable is hauled in is its slack: how much longer it is than the span. Haul it in and the
//! sag falls and the tension climbs (a shallow cable's pull at the anchor is about wL²/8d), until a link
//! pulls harder than the grass can hold and the cable parts there. Grass rope creeps under load, so the
//! slack grows a little all the time.
//!
//! Units: metres, kilograms, seconds, newtons. x runs along the span from the near anchor (0) to the far
//! one (SPAN), y up, z across the gorge's line (the wind's).

/// The span between the anchor stones (Wikipedia: 28 m).
pub const SPAN: f64 = 28.0;
/// Nodes along each cable (a link a metre).
pub const N: usize = 29;
/// The four floor cables and the two handrails.
pub const CABLES: usize = 6;
pub const FLOOR: [usize; 4] = [0, 1, 2, 3];
pub const RAILS: [usize; 2] = [4, 5];
/// Where each cable is anchored across the deck (z) and how high (y), both ends alike.
pub const Z: [f64; CABLES] = [-0.6, -0.2, 0.2, 0.6, -0.68, 0.68];
pub const Y: [f64; CABLES] = [0.0, 0.0, 0.0, 0.0, 0.95, 0.95];
/// A cable's mass a metre: a braid about 15 cm across of q'oya grass (Slate: three dozen cords braided to
/// a rope about 6 inches thick), at about 250 kg a cubic metre.
const ROPE_KG_M: f64 = 4.5;
/// The floor's mat of sticks and grass, shared by the four floor cables.
const MAT_KG_M: f64 = 6.0;
/// What a fresh cable holds before it parts (Ochsendorf's test, reported by Slate: 4,000 lb).
pub const STRENGTH_N: f64 = 17_800.0;
/// Its stiffness EA: grass rope stretches several per cent before it parts (drawn: about 8%).
const EA_N: f64 = 220_000.0;
/// The handrails' ties to the floor: their length when the handrails stand where they're anchored.
const TIE: f64 = 0.95;
/// Air at about 3,700 m (the gorge near Quehue), and a rope's drag coefficient.
const AIR: f64 = 0.85;
const CD: f64 = 1.2;
const G: f64 = 9.81;
/// Steps a second (XPBD's small steps, one solve each).
const HZ: f64 = 1800.0;
/// The most slack a group can be given or reach (m of rope beyond the span): a sag of about 4.4 m.
pub const SLACK_MAX: f64 = 1.85;
/// The least: hauled in so hard that the rope, unstretched, would be this much shorter than the span (it
/// is stretched taut across it).
pub const SLACK_MIN: f64 = -2.2;

/// The rules the bridge follows (the sheet's switches).
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// the handrails are tied down to the floor (off: the floor hangs alone)
    pub ties: bool,
    /// the grass weakens with the months since the bridge was made (off: always new)
    pub ageing: bool,
    /// the wind blows up the gorge (off: still air)
    pub wind: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            ties: true,
            ageing: true,
            wind: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub p: [f64; 3],
    pub prev: [f64; 3],
    /// the node's own mass (rope and mat)
    pub m: f64,
    /// its inverse mass this step, with any walker's share on it (0: held by its anchor)
    pub w: f64,
}

/// A walker on the floor: where along it (x) and across it (z), and the weight he and his load put on it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Load {
    pub x: f64,
    pub z: f64,
    pub kg: f64,
    /// a push sideways on him (the wind on his body and bundle, his steps), N
    pub side: f64,
    /// his steps' push down, N (on top of his weight)
    pub down: f64,
}

pub struct Bridge {
    pub nodes: [[Node; N]; CABLES],
    /// each cable's rest length a link
    rest: [f64; CABLES],
    /// each link still whole
    pub whole: [[bool; N - 1]; CABLES],
    /// each link's pull now, N
    pub pull: [[f64; N - 1]; CABLES],
    /// the slack asked for, floor and rails (what the hauling sets)
    pub slack: [f64; 2],
    /// how much of a fresh cable's strength the grass still has
    pub sound: f64,
    pub rules: Rules,
    /// the wind across the gorge now, m/s (signed along z)
    pub wind: f64,
    pub load: Option<Load>,
    /// a cable just parted (taken by the toy)
    pub parted: Option<usize>,
    acc: f64,
}

/// A cable's sag at mid-span for a slack (parabola: s = 8d²/3L).
pub fn sag_of(slack: f64) -> f64 {
    (3.0 * SPAN * slack.max(0.0) / 8.0).sqrt()
}

/// The slack that hangs a cable with this sag.
pub fn slack_of(sag: f64) -> f64 {
    8.0 * sag * sag / (3.0 * SPAN)
}

fn group(c: usize) -> usize {
    usize::from(c >= 4)
}

impl Bridge {
    pub fn new(slack: [f64; 2], sound: f64) -> Bridge {
        let mut b = Bridge {
            nodes: [[Node::default(); N]; CABLES],
            rest: [1.0; CABLES],
            whole: [[true; N - 1]; CABLES],
            pull: [[0.0; N - 1]; CABLES],
            slack,
            sound,
            rules: Rules::default(),
            wind: 0.0,
            load: None,
            parted: None,
            acc: 0.0,
        };
        b.hang();
        b
    }

    /// Hangs every cable afresh in its parabola for the slack asked for (a new bridge).
    pub fn hang(&mut self) {
        // the handrails hang no lower than the floor they're tied to
        let floor = sag_of(self.slack[0].clamp(SLACK_MIN, SLACK_MAX));
        for c in 0..CABLES {
            let s = self.slack[group(c)].clamp(SLACK_MIN, SLACK_MAX);
            self.rest[c] = (SPAN + s) / (N - 1) as f64;
            let d = sag_of(s);
            let floor = if c >= 4 { floor } else { 0.0 };
            let m = ROPE_KG_M + if c < 4 { MAT_KG_M / 4.0 } else { 0.0 };
            let sag = d.max(floor);
            for (i, x) in along_arc(sag).into_iter().enumerate() {
                let u = x / SPAN;
                let y = Y[c] - 4.0 * sag * u * (1.0 - u);
                let p = [x, y, Z[c]];
                let w = if Self::fixed(i) { 0.0 } else { 1.0 / m };
                self.nodes[c][i] = Node { p, prev: p, m, w };
            }
            self.whole[c] = [true; N - 1];
        }
    }

    /// A node held by its anchor stone.
    fn fixed(i: usize) -> bool {
        i == 0 || i == N - 1
    }

    /// The pull at the anchors of a group's cables, the most of any (N), and the most of any link
    /// against what it can hold (1 = parting).
    pub fn strain(&self, g: usize) -> (f64, f64) {
        let set: &[usize] = if g == 0 { &FLOOR } else { &RAILS };
        let mut most = 0.0f64;
        for &c in set {
            for k in 0..N - 1 {
                most = most.max(self.pull[c][k]);
            }
        }
        (most, most / self.strength())
    }

    /// What a link can hold now (N): fresh grass's strength, less what the months have taken.
    pub fn strength(&self) -> f64 {
        STRENGTH_N * if self.rules.ageing { self.sound } else { 1.0 }
    }

    /// Runs the bridge on by `dt` seconds.
    pub fn run(&mut self, dt: f64) {
        self.acc = (self.acc + dt.clamp(0.0, 0.1)).min(0.1);
        let h = 1.0 / HZ;
        while self.acc >= h {
            self.acc -= h;
            self.step(h);
        }
    }

    fn step(&mut self, h: f64) {
        self.creep(h);
        self.integrate(h);
        for c in 0..CABLES {
            self.links(c, h);
        }
        if self.rules.ties {
            self.ties(h);
        }
        self.mat(h);
        self.snap();
    }

    /// The rope eases out toward the slack asked for (hauling in or paying out takes a moment), and grass
    /// creeps a little longer under load.
    fn creep(&mut self, h: f64) {
        for c in 0..CABLES {
            let g = group(c);
            let want = (SPAN + self.slack[g].clamp(SLACK_MIN, SLACK_MAX)) / (N - 1) as f64;
            self.rest[c] += (want - self.rest[c]) * (h * 4.0).min(1.0);
        }
        let (_, k) = self.strain(0);
        // a few centimetres over a crossing when hauled hard (drawn)
        let creep = 0.0008 * k * h;
        self.slack[0] = (self.slack[0] + creep).min(SLACK_MAX);
        self.slack[1] = (self.slack[1] + creep * 0.5).min(SLACK_MAX);
    }

    /// Gravity, wind and the walker, then each node carried on (Verlet, lightly damped by the air).
    fn integrate(&mut self, h: f64) {
        let wind = if self.rules.wind { self.wind } else { 0.0 };
        // drag a metre of rope; the handrails also carry the woven side walls, so they catch more
        let q = 0.5 * AIR * CD * wind * wind.abs();
        let load = self.load;
        for c in 0..CABLES {
            let catch = if c >= 4 { 0.15 + 0.35 } else { 0.15 };
            for i in 1..N - 1 {
                let n = &mut self.nodes[c][i];
                let mut f = [0.0, -n.m * G, q * catch];
                let mut m = n.m;
                if let Some(l) = load.filter(|_| c < 4) {
                    let share = load_share(&l, c, i);
                    if share > 0.0 {
                        f[1] -= share * (l.kg * G + l.down);
                        f[2] += share * l.side;
                        m += share * l.kg;
                    }
                }
                n.w = 1.0 / m;
                let damp = 0.9992;
                let mut next = [0.0; 3];
                for k in 0..3 {
                    let v = (n.p[k] - n.prev[k]) * damp;
                    next[k] = n.p[k] + v + f[k] / m * h * h;
                }
                n.prev = n.p;
                n.p = next;
            }
        }
    }

    /// Each cable's links held to their rest length; a link only pulls (a rope can't push), and its pull
    /// is kept for the anchors and the parting.
    fn links(&mut self, c: usize, h: f64) {
        let alpha = self.rest[c] / EA_N / (h * h);
        for k in 0..N - 1 {
            if !self.whole[c][k] {
                self.pull[c][k] = 0.0;
                continue;
            }
            let (a, b) = (self.nodes[c][k], self.nodes[c][k + 1]);
            let d = sub(b.p, a.p);
            let len = norm(d).max(1e-9);
            let stretch = len - self.rest[c];
            if stretch <= 0.0 {
                self.pull[c][k] = 0.0;
                continue;
            }
            let (wa, wb) = (a.w, b.w);
            let dl = -stretch / (wa + wb + alpha);
            self.pull[c][k] = -dl / (h * h);
            let nrm = scale(d, 1.0 / len);
            for i in 0..3 {
                self.nodes[c][k].p[i] -= wa * dl * nrm[i];
                self.nodes[c][k + 1].p[i] += wb * dl * nrm[i];
            }
        }
    }

    /// The handrails' ties: each handrail node hangs from (is held no further than a tie's length from)
    /// the outer floor node under it. Ties only pull, like the cables.
    fn ties(&mut self, h: f64) {
        let alpha = TIE / (EA_N * 0.05) / (h * h);
        for (rail, floor) in [(4usize, 0usize), (5, 3)] {
            for i in 1..N - 1 {
                let (a, b) = (self.nodes[rail][i], self.nodes[floor][i]);
                let d = sub(b.p, a.p);
                let len = norm(d).max(1e-9);
                let stretch = len - TIE;
                if stretch <= 0.0 {
                    continue;
                }
                let (wa, wb) = (a.w, b.w);
                let dl = -stretch / (wa + wb + alpha);
                let nrm = scale(d, 1.0 / len);
                for k in 0..3 {
                    self.nodes[rail][i].p[k] -= wa * dl * nrm[k];
                    self.nodes[floor][i].p[k] += wb * dl * nrm[k];
                }
            }
        }
    }

    /// The mat: the floor cables kept their spacing apart across the deck (sticks laid across push as
    /// well as pull).
    fn mat(&mut self, h: f64) {
        let alpha = 0.4 / (EA_N * 0.2) / (h * h);
        for c in 0..3 {
            let gap = Z[c + 1] - Z[c];
            for i in 1..N - 1 {
                let (a, b) = (self.nodes[c][i], self.nodes[c + 1][i]);
                let d = sub(b.p, a.p);
                let len = norm(d).max(1e-9);
                let (wa, wb) = (a.w, b.w);
                let dl = -(len - gap) / (wa + wb + alpha);
                let nrm = scale(d, 1.0 / len);
                for k in 0..3 {
                    self.nodes[c][i].p[k] -= wa * dl * nrm[k];
                    self.nodes[c + 1][i].p[k] += wb * dl * nrm[k];
                }
            }
        }
    }

    /// A link pulled past what the grass holds parts.
    fn snap(&mut self) {
        let s = self.strength();
        for c in 0..CABLES {
            for k in 0..N - 1 {
                if self.whole[c][k] && self.pull[c][k] > s {
                    self.whole[c][k] = false;
                    self.pull[c][k] = 0.0;
                    if self.parted.is_none() {
                        self.parted = Some(c);
                    }
                }
            }
        }
    }

    /// Whether any cable has parted.
    pub fn broken(&self) -> bool {
        self.whole.iter().any(|w| w.iter().any(|&k| !k))
    }

    /// A point along a cable at x (m), between its nodes.
    pub fn at(&self, c: usize, x: f64) -> [f64; 3] {
        let u = (x / SPAN * (N - 1) as f64).clamp(0.0, (N - 1) as f64 - 1e-9);
        let i = u.floor() as usize;
        let f = u - i as f64;
        let (a, b) = (self.nodes[c][i].p, self.nodes[c][i + 1].p);
        [
            lerp(a[0], b[0], f),
            lerp(a[1], b[1], f),
            lerp(a[2], b[2], f),
        ]
    }

    /// Where the floor is at x: the middle of its four cables, its roll (rad, about the span's line), and
    /// its slope along the span (rise per metre toward the far end).
    pub fn deck(&self, x: f64) -> Deck {
        let p: Vec<[f64; 3]> = FLOOR.iter().map(|&c| self.at(c, x)).collect();
        let mid = scale(add(add(p[0], p[1]), add(p[2], p[3])), 0.25);
        let roll = (p[3][1] - p[0][1]).atan2(p[3][2] - p[0][2]);
        let a = self.deck_y(x - 0.5);
        let b = self.deck_y(x + 0.5);
        Deck {
            mid,
            roll,
            slope: b - a,
        }
    }

    fn deck_y(&self, x: f64) -> f64 {
        FLOOR.iter().map(|&c| self.at(c, x)[1]).sum::<f64>() / 4.0
    }

    /// Whether every node is a number and within the gorge (a broken state is hung afresh).
    pub fn sane(&self) -> bool {
        self.nodes.iter().flatten().all(|n| {
            n.p.iter().chain(n.prev.iter()).all(|v| v.is_finite())
                && n.p[1] > -40.0
                && n.p[1] < 10.0
                && n.p[2].abs() < 30.0
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Deck {
    pub mid: [f64; 3],
    pub roll: f64,
    pub slope: f64,
}

/// Where N nodes sit along a parabola of this sag, evenly spaced along the rope (not along the span), so
/// a cable hung afresh starts with every link alike.
fn along_arc(sag: f64) -> [f64; N] {
    const FINE: usize = 400;
    let y = |x: f64| -4.0 * sag * (x / SPAN) * (1.0 - x / SPAN);
    let mut arc = [0.0; FINE + 1];
    for k in 1..=FINE {
        let (x0, x1) = ((k - 1) as f64, k as f64);
        let (x0, x1) = (x0 * SPAN / FINE as f64, x1 * SPAN / FINE as f64);
        arc[k] = arc[k - 1] + (x1 - x0).hypot(y(x1) - y(x0));
    }
    let mut out = [0.0; N];
    let mut k = 0;
    for (i, o) in out.iter_mut().enumerate() {
        let want = arc[FINE] * i as f64 / (N - 1) as f64;
        while k < FINE - 1 && arc[k + 1] < want {
            k += 1;
        }
        let f = ((want - arc[k]) / (arc[k + 1] - arc[k]).max(1e-12)).clamp(0.0, 1.0);
        *o = (k as f64 + f) * SPAN / FINE as f64;
    }
    out
}

/// How much of a walker's weight node `i` of floor cable `c` takes: shared between the two nodes either
/// side of him, and across the floor by how near each cable is to where he stands.
fn load_share(l: &Load, c: usize, i: usize) -> f64 {
    let u = l.x / SPAN * (N - 1) as f64;
    let along = (1.0 - (u - i as f64).abs()).max(0.0);
    if along <= 0.0 {
        return 0.0;
    }
    let mut w = [0.0; 4];
    let mut sum = 0.0;
    for k in 0..4 {
        w[k] = (1.0 - (Z[k] - l.z).abs() / 0.8).max(0.05);
        sum += w[k];
    }
    along * w[c] / sum
}

pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn norm(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(b: &mut Bridge, s: f64) {
        for _ in 0..(s * 60.0) as usize {
            b.run(1.0 / 60.0);
        }
    }

    #[test]
    fn hangs_in_its_sag_and_pulls_as_a_catenary() {
        // rope just the span's length: it sags by its own stretch, about two metres
        let mut b = Bridge::new([0.0, 0.0], 1.0);
        b.rules.wind = false;
        settle(&mut b, 8.0);
        let sag = -b.deck(SPAN / 2.0).mid[1];
        assert!(sag > 1.5 && sag < 3.0, "sag {sag}");
        // wL²/8d for the floor's weight, a cable
        let w = (ROPE_KG_M + MAT_KG_M / 4.0) * G;
        let h = w * SPAN * SPAN / (8.0 * sag);
        let (pull, _) = b.strain(0);
        assert!(pull > h * 0.6 && pull < h * 2.0, "pull {pull} vs {h}");
    }

    #[test]
    fn hauled_too_tight_a_cable_parts() {
        // hauled two metres short on year-old grass
        let mut b = Bridge::new([-2.0, 0.0], 0.4);
        b.rules.wind = false;
        b.load = Some(Load {
            x: 14.0,
            kg: 110.0,
            ..Default::default()
        });
        settle(&mut b, 4.0);
        assert!(b.broken());
    }

    #[test]
    fn a_gust_swings_a_slack_bridge_wider() {
        let swing = |sag: f64| {
            let mut b = Bridge::new([slack_of(sag), slack_of(sag * 0.8)], 1.0);
            b.wind = 14.0;
            let mut most = 0.0f64;
            for _ in 0..240 {
                b.run(1.0 / 60.0);
                most = most.max(b.deck(14.0).mid[2].abs());
            }
            most
        };
        assert!(swing(3.0) > swing(1.0) * 1.5);
    }
}
