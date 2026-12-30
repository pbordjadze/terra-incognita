//! The troop: four Verreaux's sifakas (and one infant riding its mother) in the gallery forest at Berenty,
//! each with a trunk of its own on either side of a strip of open red sand. Trees there stand apart, so to
//! go from one side to the other they come down and cross the open ground on their hind legs, in sideways
//! bounds with their arms held up for balance, and leap back onto a trunk on the far side.
//!
//! What a finger does: a tap starts a crossing (or, while one is under way, sends the next one over at
//! once); a finger held on the ground is danger there: the troop gives its alarm call and every one makes
//! for the nearest trunk and climbs high, looking down, until it has gone.
//!
//! The three rules a reader can switch off are the anatomy and the alarm (`RULES`).

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 3] = [
    "Legs longer than arms",
    "Arms up for balance",
    "Climb from danger",
];
pub const LEGS: usize = 0;
pub const ARMS: usize = 1;
pub const CLIMB: usize = 2;

/// Each sifaka's crossing line, metres from the camera: its own two trunks stand at this depth.
/// The nearest crosses just in front of us, its trunks at the picture's edges, large in the lower picture.
pub const LANES: [f32; 4] = [1.55, 2.7, 4.1, 6.0];
pub const N: usize = 4;
/// The pelvis's height over the ground, crouched and stretched (metres, at size 1).
pub const CROUCH: f32 = 0.14;
pub const STAND: f32 = 0.30;
/// The low sun's shadow on the ground, per metre of height (to the right and away from us).
pub const SHADOW: [f32; 2] = [1.55, 0.95];

/// A trunk: where it stands, its radius and its lean (metres of x per metre up).
#[derive(Clone, Copy, Debug)]
pub struct Trunk {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub lean: f32,
}

/// A lane's trunk on a side (0 left, 1 right).
pub fn lane_trunk(lane: usize, side: usize) -> Trunk {
    let l = lane.min(N - 1);
    let z = LANES[l];
    let s = if side == 0 { -1.0 } else { 1.0 };
    // each lane's trunks at their own place across the picture, so the forest is not a wall of pillars
    // (the screen x of a trunk is set by x / z alone); the nearest pair at the picture's very edges
    let k = if side == 0 {
        [0.52, 0.46, 0.30, 0.20][l]
    } else {
        [0.50, 0.36, 0.43, 0.24][l]
    };
    Trunk {
        x: s * k * z,
        z: z + 0.15,
        r: [0.17, 0.15, 0.13, 0.2][l] + if side == 0 { 0.02 } else { 0.0 },
        lean: s * [0.10, -0.12, 0.20, -0.10][l] + [0.0, 0.05, 0.10, 0.04][l],
    }
}

/// Where a sifaka clings on a trunk at height `h`: on its face toward us, a little round toward the sand.
pub fn cling_at(tr: &Trunk, h: f32) -> [f32; 3] {
    let open = if tr.x < 0.0 { 1.0 } else { -1.0 };
    [
        tr.x + tr.lean * h + open * 0.45 * tr.r,
        h,
        tr.z - tr.r - 0.06,
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// on a trunk
    Cling,
    /// a leap off a trunk to the ground
    Down,
    /// a leap from the ground onto a trunk
    Up,
    /// a hitch up or down the same trunk
    Climb,
    /// one sideways bound on the hind legs
    Bound,
    /// one shuffle on all fours (with the legs rule off)
    Shuffle,
}

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub to: [f32; 3],
    pub kind: Kind,
    pub dur: f32,
    pub apex: f32,
}

const PLAN: usize = 16;

#[derive(Clone, Copy, Debug)]
pub struct Sifaka {
    /// where the root is: the ground under the pelvis on the ground, the pelvis itself on a trunk
    pub pos: [f32; 3],
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub kind: Kind,
    /// time into the move, its length, the height of its arc
    pub t: f32,
    pub dur: f32,
    pub apex: f32,
    /// the way it is going, -1 left, 1 right
    pub dir: f32,
    pub side: usize,
    pub lane: usize,
    plan: [Move; PLAN],
    n: usize,
    i: usize,
    /// seconds before its plan starts
    pub wait: f32,
    pub size: f32,
    pub baby: bool,
    /// where its head turns (-1..1), and down (0..1)
    pub look: f32,
    pub down: f32,
    pub bounds: u32,
    pub tooth: usize,
    /// a call it will give, in so many seconds (negative: none)
    call_in: f32,
}

impl Sifaka {
    fn new(lane: usize, side: usize, h: f32, size: f32) -> Sifaka {
        let p = cling_at(&lane_trunk(lane, side), h);
        Sifaka {
            pos: p,
            from: p,
            to: p,
            kind: Kind::Cling,
            t: 0.0,
            dur: 1.0,
            apex: 0.0,
            dir: if side == 0 { 1.0 } else { -1.0 },
            side,
            lane,
            plan: [Move {
                to: p,
                kind: Kind::Cling,
                dur: 1.0,
                apex: 0.0,
            }; PLAN],
            n: 0,
            i: 0,
            wait: 0.0,
            size,
            baby: false,
            look: 0.0,
            down: 0.0,
            bounds: 0,
            tooth: lane * 2,
            call_in: -1.0,
        }
    }

    /// The move under way as a fraction (0..1).
    pub fn u(&self) -> f32 {
        if self.dur > 0.0 {
            (self.t / self.dur).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    pub fn on_ground(&self) -> bool {
        matches!(self.kind, Kind::Bound | Kind::Shuffle)
    }

    pub fn busy(&self) -> bool {
        self.kind != Kind::Cling || self.i < self.n
    }

    fn push(&mut self, m: Move) {
        if self.n < PLAN {
            self.plan[self.n] = m;
            self.n += 1;
        }
    }

    fn clear_plan(&mut self) {
        self.n = 0;
        self.i = 0;
    }
}

/// What the troop did this step that the sound hears.
#[derive(Clone, Copy, Default, Debug)]
pub struct Heard {
    /// feet landing: the comb tooth each plucks, how hard, where (-1..1); at most eight a step
    pub plucks: [(usize, f32, f32); 8],
    pub n_plucks: usize,
    /// landings' weight on the sand
    pub thump: f32,
    /// alarm calls given, and where the last was
    pub calls: u32,
    pub call_pan: f32,
    /// a leap onto or off a trunk (the bark's scrape)
    pub scrapes: u32,
}

impl Heard {
    fn pluck(&mut self, tooth: usize, v: f32, pan: f32) {
        if self.n_plucks < self.plucks.len() {
            self.plucks[self.n_plucks] = (tooth, v, pan);
            self.n_plucks += 1;
        }
    }
}

pub struct Troop {
    pub s: [Sifaka; N],
    pub on: [bool; 3],
    /// the side the troop is going to, or last went to
    pub goal: usize,
    /// seconds since the troop was last all settled (or disturbed)
    calm: f32,
    /// seconds of calm before it crosses again by itself
    rest: f32,
    /// the held finger's ground (x, z), when danger is there
    pub danger: Option<[f32; 2]>,
    since_danger: f32,
    pub heard: Heard,
    rng: u32,
    /// footprints in the sand: (x, z, the clock when made), a ring
    pub prints: [[f32; 3]; PRINTS],
    next_print: usize,
    pub clock: f32,
}

pub const PRINTS: usize = 96;

/// A comb tooth for each landing in turn: each sifaka plays its own little figure up the pentatonic comb.
const FIGURE: [usize; 6] = [0, 2, 4, 3, 5, 7];

impl Troop {
    pub fn new() -> Troop {
        let sizes = [1.0, 0.97, 1.03, 0.86];
        let mut s = [Sifaka::new(0, 0, 1.4, 1.0); N];
        for (lane, x) in s.iter_mut().enumerate() {
            *x = Sifaka::new(lane, 0, 1.0 + 0.15 * lane as f32, sizes[lane]);
        }
        s[2].baby = true;
        Troop {
            s,
            on: [true; 3],
            goal: 0,
            calm: 0.0,
            rest: 0.6,
            danger: None,
            since_danger: 99.0,
            heard: Heard::default(),
            rng: 0x51FA_CA11,
            prints: [[0.0, 0.0, -1000.0]; PRINTS],
            next_print: 0,
            clock: 0.0,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The opening: a crossing already half done, the leader out on the sand mid-bound.
    pub fn open(&mut self) {
        self.cross(1, 0);
        // run it on a little, so the first picture already has one in the air and one coming down
        for _ in 0..(0.9 / 0.02) as usize {
            self.step(0.02);
        }
        self.heard = Heard::default();
    }

    /// Back to all on the left trunks, settled (a restore's quiet state).
    pub fn settle(&mut self, side: usize) {
        for (lane, x) in self.s.iter_mut().enumerate() {
            let baby = x.baby;
            let size = x.size;
            *x = Sifaka::new(lane, side, 1.0 + 0.15 * lane as f32, size);
            x.baby = baby;
        }
        self.goal = side;
        self.calm = 0.0;
        self.danger = None;
        self.since_danger = 99.0;
    }

    /// Plans one sifaka's way from where its plan now ends to its trunk on `side`.
    fn plan_cross(&mut self, k: usize, side: usize, wait: f32, flee: bool) {
        let legs = self.on[LEGS];
        let arms = self.on[ARMS];
        let r: [f32; 6] = [
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
        ];
        let a = &mut self.s[k];
        // from where the move under way ends (a plan not yet begun is dropped)
        let start = if a.kind == Kind::Cling { a.pos } else { a.to };
        let lane = a.lane;
        let to = lane_trunk(lane, side);
        let dir = if to.x > start[0] { 1.0 } else { -1.0 };
        a.clear_plan();
        a.wait = wait;
        a.side = side;
        let z = LANES[lane];
        let mut x = start[0];
        if a.kind == Kind::Cling || start[1] > 0.5 {
            // down off the trunk, a little out from it (the nearest less: its trunks are at the edges)
            x = start[0] + dir * if lane == 0 { 0.3 } else { 0.4 };
            a.push(Move {
                to: [x, 0.0, z],
                kind: Kind::Down,
                dur: 0.44 + 0.06 * r[0],
                apex: 0.18,
            });
        }
        let land = to.x - dir * if lane == 0 { 0.3 } else { 0.4 };
        let gap = (land - x) * dir;
        if gap > 0.05 {
            let (stride, dur, apex, kind) = if legs {
                let fast = if flee { 1.25 } else { 1.0 };
                let wobble = if arms { 1.0 } else { 0.8 };
                (
                    (1.0 + 0.3 * r[1]) * fast * wobble,
                    0.44 + 0.05 * r[2],
                    0.30 * fast * wobble,
                    Kind::Bound,
                )
            } else {
                (0.42 + 0.08 * r[1], 0.46 + 0.05 * r[2], 0.05, Kind::Shuffle)
            };
            // the nearest's crossing in two bounds or three, so each one reads across the picture
            let stride = if lane == 0 { stride * 0.5 } else { stride };
            let n = (gap / stride).ceil().max(1.0) as usize;
            for i in 1..=n.min(PLAN - 3) {
                let xi = x + dir * gap * i as f32 / n as f32;
                a.push(Move {
                    to: [xi, 0.0, z],
                    kind,
                    dur,
                    apex,
                });
            }
        }
        let h = if flee {
            2.1 + 0.3 * r[3]
        } else {
            0.9 + 0.7 * r[4]
        };
        a.push(Move {
            to: cling_at(&to, h),
            kind: Kind::Up,
            dur: 0.50 + 0.08 * r[5],
            apex: 0.35,
        });
    }

    /// A crossing to the other side, led by the one at `first`'s lane, the rest in turn by how near they are.
    pub fn cross(&mut self, side: usize, first: usize) {
        self.goal = side;
        let mut order = [0usize; N];
        for (i, o) in order.iter_mut().enumerate() {
            *o = i;
        }
        order.sort_by_key(|&k| (k as i32 - first as i32).abs() * 10 + k as i32);
        let mut wait = 0.0;
        for &k in &order {
            if self.s[k].side == side && !self.s[k].busy() {
                continue;
            }
            self.plan_cross(k, side, wait, false);
            wait += 0.5 + 0.5 * self.rand();
        }
        self.calm = 0.0;
    }

    /// A tap: the one whose lane is nearest goes at once. Waiting its turn, it goes now; settled on a trunk,
    /// it leads the troop across (or, the troop being under way, crosses back by itself); already out on the
    /// sand, the next one waiting goes instead.
    pub fn tap(&mut self, near_lane: usize) {
        let k = near_lane.min(N - 1);
        let waiting = |a: &Sifaka| a.wait > 0.05 && a.i < a.n && a.kind == Kind::Cling;
        if waiting(&self.s[k]) {
            self.hurry(k);
            return;
        }
        if !self.s[k].busy() {
            if self.s.iter().any(Sifaka::busy) {
                let side = 1 - self.s[k].side;
                self.plan_cross(k, side, 0.0, false);
            } else {
                self.cross(1 - self.majority(), k);
            }
            let a = &self.s[k];
            self.heard.pluck(
                FIGURE[0] + a.tooth,
                0.7,
                if a.side == 1 { -0.5 } else { 0.5 },
            );
            return;
        }
        if let Some(j) = (0..N)
            .filter(|&j| waiting(&self.s[j]))
            .min_by(|&a, &b| self.s[a].wait.total_cmp(&self.s[b].wait))
        {
            self.hurry(j);
        }
    }

    /// One waiting its turn goes now, and the rest after it move up as much.
    fn hurry(&mut self, k: usize) {
        let w = self.s[k].wait;
        for x in self.s.iter_mut() {
            if x.i < x.n && x.wait >= w {
                x.wait = (x.wait - w).max(0.0);
            }
        }
        self.s[k].wait = 0.0;
        let a = &mut self.s[k];
        a.look = a.dir;
        let (tooth, pan) = (FIGURE[0] + a.tooth, a.dir * -0.5);
        self.heard.pluck(tooth, 0.6, pan);
    }

    /// The side most of the troop is on (or going to).
    pub fn majority(&self) -> usize {
        let right = self.s.iter().filter(|a| a.side == 1).count();
        if right * 2 > N {
            1
        } else {
            0
        }
    }

    /// A finger held on the open ground: danger there.
    pub fn alarm(&mut self, at: [f32; 2]) {
        let fresh = self.danger.is_none();
        self.danger = Some(at);
        self.since_danger = 0.0;
        if !fresh || !self.on[CLIMB] {
            return;
        }
        for k in 0..N {
            let r = self.rand();
            let a = &self.s[k];
            let call_in = if k == 0 { 0.0 } else { 0.08 + 0.5 * r };
            if a.on_ground() || a.kind == Kind::Down {
                // the nearer trunk of its own two
                let x = a.to[0];
                let side = if x > 0.0 { 1 } else { 0 };
                self.plan_cross(k, side, 0.0, true);
            } else {
                // already on a trunk (or leaping onto one): up it, high
                let p = if a.kind == Kind::Cling { a.pos } else { a.to };
                let tr = lane_trunk(a.lane, a.side);
                let a = &mut self.s[k];
                a.clear_plan();
                a.wait = 0.0;
                a.push(Move {
                    to: cling_at(&tr, (p[1] + 0.7).clamp(2.0, 2.4)),
                    kind: Kind::Climb,
                    dur: 0.55,
                    apex: 0.0,
                });
            }
            self.s[k].call_in = call_in;
        }
    }

    pub fn release(&mut self) {
        self.danger = None;
    }

    fn begin(&mut self, k: usize) {
        let a = &mut self.s[k];
        let m = a.plan[a.i];
        a.i += 1;
        a.from = if a.kind == Kind::Cling { a.pos } else { a.to };
        a.to = m.to;
        a.kind = m.kind;
        a.dur = m.dur;
        a.apex = m.apex;
        a.t = 0.0;
        if (m.to[0] - a.from[0]).abs() > 0.02 {
            a.dir = (m.to[0] - a.from[0]).signum();
        }
        if matches!(m.kind, Kind::Down | Kind::Up) {
            self.heard.scrapes += 1;
        }
    }

    fn land(&mut self, k: usize) {
        let a = &mut self.s[k];
        let pan = (a.pos[0] / (0.4 * a.pos[2] + 1.0)).clamp(-1.0, 1.0);
        match a.kind {
            Kind::Bound | Kind::Shuffle | Kind::Down => {
                let print = [a.pos[0], a.pos[2], self.clock];
                self.prints[self.next_print] = print;
                self.next_print = (self.next_print + 1) % PRINTS;
                let a = &mut self.s[k];
                let tooth = FIGURE[a.bounds as usize % FIGURE.len()] + a.tooth;
                let v = if a.kind == Kind::Shuffle { 0.35 } else { 0.8 } / a.pos[2].sqrt() * 2.0;
                a.bounds += 1;
                let w = if a.kind == Kind::Shuffle { 0.3 } else { 1.0 };
                self.heard.thump += w * a.size / a.pos[2].max(1.0) * 3.0;
                self.heard.pluck(tooth, v.min(1.0), pan);
            }
            Kind::Up => {
                a.bounds = 0;
                self.heard.pluck(a.tooth + 9, 0.5, pan);
            }
            _ => {}
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.clock += dt;
        self.since_danger += dt;
        let mut settled = true;
        for k in 0..N {
            self.step_one(k, dt);
            if self.s[k].busy() {
                settled = false;
            }
        }
        if settled && self.danger.is_none() {
            self.calm += dt;
            // after danger, they come down to their usual height first
            if self.since_danger > 2.5 && self.since_danger < 2.5 + dt * 1.5 {
                self.come_down();
            }
            if self.calm > self.rest && self.since_danger > 5.0 {
                // the nearest leads one crossing in two, so the hop's rhythm is often close to us
                let first = if self.rand() < 0.5 {
                    0
                } else {
                    (self.rand() * N as f32) as usize
                };
                self.rest = 0.3 + 0.5 * self.rand();
                self.cross(1 - self.majority(), first.min(N - 1));
            }
        } else {
            self.calm = 0.0;
        }
    }

    fn come_down(&mut self) {
        for a in self.s.iter_mut() {
            if a.kind == Kind::Cling && a.pos[1] > 1.95 {
                let tr = lane_trunk(a.lane, a.side);
                a.clear_plan();
                a.push(Move {
                    to: cling_at(&tr, 1.0 + 0.15 * a.lane as f32),
                    kind: Kind::Climb,
                    dur: 1.1,
                    apex: 0.0,
                });
            }
        }
    }

    fn step_one(&mut self, k: usize, dt: f32) {
        let danger = self.danger.is_some() && self.on[CLIMB];
        {
            let a = &mut self.s[k];
            // the head: down at danger, toward the way it goes, otherwise back to us
            let look_to = if a.on_ground() || a.wait < 0.6 && a.i < a.n {
                a.dir
            } else {
                0.0
            };
            a.look += (look_to - a.look) * (dt * 4.0).min(1.0);
            let d = if danger { 1.0 } else { 0.0 };
            a.down += (d - a.down) * (dt * 5.0).min(1.0);
            if a.call_in >= 0.0 {
                a.call_in -= dt;
                if a.call_in < 0.0 {
                    self.heard.calls += 1;
                    self.heard.call_pan = (a.pos[0] / (0.4 * a.pos[2] + 1.0)).clamp(-1.0, 1.0);
                    // and again, as they do, while the danger stays
                    if danger {
                        a.call_in = 1.6 + 0.3 * (k as f32);
                    }
                }
            }
        }
        let a = &self.s[k];
        if a.kind == Kind::Cling {
            if a.i < a.n {
                let a = &mut self.s[k];
                a.wait -= dt;
                // nobody leaves a trunk while danger is on the ground
                if a.wait <= 0.0 && !(danger && a.plan[a.i].kind == Kind::Down) {
                    self.begin(k);
                }
            }
            return;
        }
        let a = &mut self.s[k];
        a.t += dt;
        let u = a.u();
        a.pos = travel(a.from, a.to, a.kind, u, a.apex);
        if u >= 1.0 {
            a.pos = a.to;
            self.land(k);
            let a = &mut self.s[k];
            if a.i < a.n {
                self.begin(k);
            } else {
                a.kind = Kind::Cling;
                a.t = 0.0;
                a.dir = if a.pos[0] < 0.0 { 1.0 } else { -1.0 };
            }
        }
    }

    /// For the save: the side each is on.
    pub fn sides(&self) -> [usize; N] {
        let mut s = [0; N];
        for (o, a) in s.iter_mut().zip(self.s.iter()) {
            *o = a.side;
        }
        s
    }

    pub fn take_heard(&mut self) -> Heard {
        std::mem::take(&mut self.heard)
    }
}

impl Default for Troop {
    fn default() -> Self {
        Troop::new()
    }
}

/// Where a move has carried the root at `u` (0..1). A bound spends its first fifth on the ground (the
/// crouch and push), then flies; a leap flies all the way.
pub fn travel(from: [f32; 3], to: [f32; 3], kind: Kind, u: f32, apex: f32) -> [f32; 3] {
    let (along, h) = match kind {
        Kind::Bound | Kind::Shuffle => {
            let c = 0.22;
            if u < c {
                (0.0, 0.0)
            } else {
                let v = (u - c) / (1.0 - c);
                (v, 4.0 * v * (1.0 - v))
            }
        }
        Kind::Climb => {
            let e = u * u * (3.0 - 2.0 * u);
            (e, 0.0)
        }
        _ => (u, 4.0 * u * (1.0 - u)),
    };
    [
        from[0] + (to[0] - from[0]) * along,
        from[1] + (to[1] - from[1]) * along + apex * h,
        from[2] + (to[2] - from[2]) * along,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crossing_ends_on_the_far_trunks() {
        let mut t = Troop::new();
        t.rest = 1e9;
        t.cross(1, 0);
        for _ in 0..(20.0 / 0.02) as usize {
            t.step(0.02);
            assert!(t.s.iter().all(|a| a.pos.iter().all(|v| v.is_finite())));
        }
        assert!(t.s.iter().all(|a| a.side == 1));
        assert!(t.s.iter().all(|a| a.pos[0] > 0.0));
    }

    #[test]
    fn danger_sends_them_up() {
        let mut t = Troop::new();
        t.open();
        t.alarm([0.0, 4.0]);
        for _ in 0..(6.0 / 0.02) as usize {
            t.step(0.02);
        }
        assert!(t.s.iter().all(|a| a.kind == Kind::Cling && a.pos[1] > 1.9));
    }

    #[test]
    fn on_all_fours_is_slower() {
        let time = |legs: bool| {
            let mut t = Troop::new();
            t.rest = 1e9;
            t.on[LEGS] = legs;
            t.cross(1, 3);
            // the time spent out on the sand, between leaving the trunk and leaping onto the next
            let (mut s, mut all) = (0.0, 0.0);
            while t.s[3].kind != Kind::Cling || t.s[3].side != 1 || t.s[3].busy() {
                t.step(0.02);
                all += 0.02;
                if matches!(t.s[3].kind, Kind::Bound | Kind::Shuffle) {
                    s += 0.02;
                }
                if all > 60.0 {
                    break;
                }
            }
            s
        };
        assert!(time(false) > time(true) * 1.5);
    }

    #[test]
    fn the_sand_is_never_empty_long() {
        let mut t = Troop::new();
        t.open();
        let (mut gap, mut worst) = (0.0f32, 0.0f32);
        for _ in 0..(60.0 / 0.02) as usize {
            t.step(0.02);
            let out =
                t.s.iter()
                    .any(|a| matches!(a.kind, Kind::Bound | Kind::Shuffle));
            gap = if out { 0.0 } else { gap + 0.02 };
            worst = worst.max(gap);
        }
        eprintln!("longest empty: {worst:.2} s");
        assert!(worst < 2.0, "no one bounded for {worst} s");
    }

    #[test]
    fn the_nearest_crosses_in_front_of_us_often() {
        let mut t = Troop::new();
        t.open();
        let (mut gap, mut worst) = (0.0f32, 0.0f32);
        for _ in 0..(90.0 / 0.02) as usize {
            t.step(0.02);
            let out = t.s[0].kind != Kind::Cling;
            gap = if out { 0.0 } else { gap + 0.02 };
            worst = worst.max(gap);
        }
        eprintln!("longest without the nearest moving: {worst:.2} s");
        assert!(worst < 12.0, "the nearest sat still {worst} s");
    }
}
