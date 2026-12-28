//! The herd: groups of the Taymyr's wild reindeer coming over the ridge in autumn, down the far slope to
//! the Kheta, across it swimming and up the near bank, going south.
//!
//! The rules followed (SOURCES.md): the herd follows a cow; once a leader has started to cross, the others
//! follow it in spite of danger, each the one in front (Baskin 2003); they swim at about 5.5 km/h
//! (Michurin, in Baskin) and the river carries them; their hollow hair holds them high in the water. A
//! group mills at the water's edge until its leader steps in. What is ours: the group sizes, the gaps,
//! how long a leader waits, and time run three times faster than the real crossing.

use crate::view::{elevation, View, FAR_EDGE, NEAR_EDGE, RIDGE, Z_BOTTOM};

/// The most reindeer at once, and the most groups.
pub const MAX: usize = 230;
const GROUPS: usize = 8;
/// Simulated seconds a real second: the real crossing, three times faster.
pub const SPEED: f32 = 3.0;
/// Speeds (m/s): walking down the slope, swimming (5.5 km/h), swimming without the hair's lift, and
/// trotting away up the near bank.
const WALK: f32 = 3.6;
const SWIM: f32 = 1.53;
const SWIM_LOW: f32 = 1.0;
const TROT: f32 = 2.4;
/// The river's fastest current, mid-stream (m/s), toward +x.
const CURRENT: f32 = 0.6;
/// The gap a follower keeps behind the one it follows (m), and the room each keeps around it.
const GAP: f32 = 3.4;
const ROOM: f32 = 1.6;
/// How much a gap in depth counts against a gap across, in keeping room.
const DEPTH: f32 = 0.4;
/// How far up the near bank a reindeer climbs out (m), and how fast (m/s), before it shakes.
pub const CLIMB: f32 = 2.5;
/// How far out from the near bank the river shallows enough to stand in (m).
pub const SHALLOWS: f32 = 6.0;
const CLIMBING: f32 = 0.9;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Each follows the one in front",
    "The river carries them",
    "Hollow hair holds them up",
];
pub const FOLLOW: usize = 0;
pub const RIVER: usize = 1;
pub const HAIR: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Gone,
    Bank,
    Swim,
    Ashore,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Cow,
    Bull,
    Calf,
}

#[derive(Clone, Copy, Debug)]
pub struct Deer {
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub state: State,
    pub kind: Kind,
    /// the gait's cycle (0..1 a stride), which way it faces on the glass (+1 right), and a seed of its own
    pub phase: f32,
    pub face: f32,
    pub seed: f32,
    /// the one it follows (a slot), its group, and whether it leads it
    pub lead: Option<u16>,
    pub group: u16,
    pub leader: bool,
    /// the group's pale cow, the one who led it in (she keeps her coat when the lead passes on)
    pub pale: bool,
    /// where on the near bank it makes for (x), and the shake left after climbing out (s)
    pub land: f32,
    pub shake: f32,
}

impl Deer {
    const NONE: Deer = Deer {
        x: 0.0,
        z: 0.0,
        vx: 0.0,
        vz: 0.0,
        state: State::Gone,
        kind: Kind::Cow,
        phase: 0.0,
        face: 1.0,
        seed: 0.0,
        lead: None,
        group: 0,
        leader: false,
        pale: false,
        land: 0.0,
        shake: 0.0,
    };
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Group {
    pub live: bool,
    /// its leader's slot, how long it still waits at the edge (s), and a finger's ground point it heads for
    pub leader: u16,
    pub wait: f32,
    pub finger: Option<(f32, f32)>,
    /// where on the far bank its leader goes in (x, m)
    pub entry: f32,
}

/// What the sound hears of a step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    pub walking_far: f32,
    pub walking_near: f32,
    pub swimming: f32,
    pub entered: u32,
    pub climbed: u32,
    /// the herd's middle across the glass (-1..1)
    pub pan: f32,
}

pub struct Herd {
    pub deer: Vec<Deer>,
    pub groups: [Group; GROUPS],
    pub on: [bool; 3],
    order: Vec<u16>,
    rng: u32,
    next: f32,
    pub heard: Heard,
    view: View,
}

/// Afloat: swimming out in the river, not standing in the shallows or on land. Those afloat keep their
/// room from each other, those standing from each other.
fn afloat(d: &Deer) -> bool {
    d.state == State::Swim && d.z >= NEAR_EDGE + SHALLOWS
}

impl Herd {
    pub fn new(view: View, seed: u32) -> Herd {
        Herd {
            deer: vec![Deer::NONE; MAX],
            groups: [Group::default(); GROUPS],
            on: [true; 3],
            order: Vec::with_capacity(MAX),
            rng: seed | 1,
            next: 0.0,
            heard: Heard::default(),
            view,
        }
    }

    pub fn set_view(&mut self, view: View) {
        self.view = view;
    }

    pub fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn live(&self) -> usize {
        self.deer.iter().filter(|d| d.state != State::Gone).count()
    }

    /// The opening: one group strung across the river in a line the current bends, one coming down the
    /// slope, then `seconds` simulated so they are under way.
    pub fn opening(&mut self, seconds: f32) {
        let hw = self.view.half_width(RIDGE);
        if let Some(g) = self.spawn(-0.55 * hw, 34, 0.0) {
            let n = self
                .deer
                .iter()
                .filter(|d| d.state != State::Gone && d.group as usize == g)
                .count();
            for (k, d) in self
                .deer
                .iter_mut()
                .filter(|d| d.state != State::Gone && d.group as usize == g)
                .enumerate()
            {
                let t = k as f32 / n.max(1) as f32;
                // from the leader two thirds across, back to the far bank and up the slope
                let z = NEAR_EDGE + 30.0 + t * (FAR_EDGE + 25.0 - NEAR_EDGE - 30.0);
                let bow = (std::f32::consts::PI * t).sin() * 9.0;
                d.x = -3.0 - t * 0.5 * hw + bow;
                d.z = z;
                d.state = if z < FAR_EDGE {
                    State::Swim
                } else {
                    State::Bank
                };
                d.face = 1.0;
            }
            self.groups[g].entry = -0.3 * hw;
        }
        // the next group already partway down the slope, coming on
        self.spawn_from(-0.08 * hw, RIDGE - 30.0, 26, 0.0);
        self.next = 30.0;
        self.run_in(seconds);
    }

    /// `seconds` simulated, the sound's events forgotten.
    pub fn run_in(&mut self, seconds: f32) {
        let steps = (seconds / 0.12) as usize;
        for _ in 0..steps {
            self.step(0.12);
        }
        self.heard = Heard::default();
    }

    /// A group over the ridge at `x` (m), `n` strong; its leader waits `wait` s at the edge. None when
    /// there is no room.
    pub fn spawn(&mut self, x: f32, n: usize, wait: f32) -> Option<usize> {
        self.spawn_from(x, RIDGE + 4.0, n, wait)
    }

    /// As `spawn`, its leader at `z0` (m) and the rest behind her.
    pub fn spawn_from(&mut self, x: f32, z0: f32, n: usize, wait: f32) -> Option<usize> {
        let g = self.groups.iter().position(|g| !g.live)?;
        let free = self.deer.iter().filter(|d| d.state == State::Gone).count();
        let n = n.min(free);
        if n < 6 {
            return None;
        }
        let land = (self.rand() - 0.4) * 6.0;
        let mut prev: Option<u16> = None;
        let mut slot = 0;
        let mut back = 0.0;
        for k in 0..n {
            while self.deer[slot].state != State::Gone {
                slot += 1;
            }
            let kind = if k == 0 {
                Kind::Cow
            } else {
                match self.rand() {
                    r if r < 0.42 => Kind::Cow,
                    r if r < 0.72 => Kind::Calf,
                    _ => Kind::Bull,
                }
            };
            back += if k == 0 {
                0.0
            } else {
                2.2 * (0.5 + self.rand())
            };
            let jx = (self.rand() - 0.5) * 9.0;
            let seed = self.rand();
            let ldx = (self.rand() - 0.5) * 11.0;
            self.deer[slot] = Deer {
                x: x + jx + (k as f32 * 0.37).sin() * 5.0,
                z: z0 + back,
                vx: 0.0,
                vz: -WALK,
                state: State::Bank,
                kind,
                phase: seed,
                face: if x > 0.0 { -1.0 } else { 1.0 },
                seed,
                lead: prev,
                group: g as u16,
                leader: k == 0,
                pale: k == 0,
                land: land + ldx,
                shake: 0.0,
            };
            if k == 0 {
                self.groups[g] = Group {
                    live: true,
                    leader: slot as u16,
                    wait,
                    finger: None,
                    entry: x * 0.35 + land,
                };
            }
            prev = Some(slot as u16);
        }
        Some(g)
    }

    /// The finger's ground point for group `g` (None lets it go).
    pub fn lead_to(&mut self, g: usize, at: Option<(f32, f32)>) {
        if let Some(gr) = self.groups.get_mut(g) {
            if gr.live {
                gr.finger = at;
                if at.is_some() {
                    gr.wait = 0.0;
                }
            }
        }
    }

    /// The group whose leader is nearest the glass's point `p` (px), within `reach` px, still on the far
    /// bank or in the water.
    pub fn nearest_group(&self, p: [f32; 2], reach: f32) -> Option<usize> {
        let mut best = None;
        let mut bd = reach;
        for (g, gr) in self.groups.iter().enumerate() {
            if !gr.live {
                continue;
            }
            let d = &self.deer[gr.leader as usize];
            if !matches!(d.state, State::Bank | State::Swim) || d.z > RIDGE + 1.0 {
                continue;
            }
            let q = self.view.px(d.x, d.z, elevation(d.z));
            let dist = (q[0] - p[0]).hypot(q[1] - p[1]);
            if dist < bd {
                bd = dist;
                best = Some(g);
            }
        }
        best
    }

    fn current(&self, z: f32) -> f32 {
        if self.on[RIVER] {
            Herd::flow(z)
        } else {
            0.0
        }
    }

    /// The river's current at `z` (m/s) whether or not it is switched on, for the water's drawing.
    pub fn flow(z: f32) -> f32 {
        if !(NEAR_EDGE..=FAR_EDGE).contains(&z) {
            return 0.0;
        }
        let s = ((z - NEAR_EDGE) / (FAR_EDGE - NEAR_EDGE)).clamp(0.0, 1.0);
        CURRENT * (std::f32::consts::PI * s).sin().powf(0.6)
    }

    /// Where `i` heads by itself: the edge while its group waits, the finger, the landing, then south.
    fn own_target(&self, i: usize) -> (f32, f32) {
        let d = &self.deer[i];
        let gr = &self.groups[d.group as usize];
        if d.state == State::Ashore {
            // off along the bank under the camera and out at the side, across the glass's foot in
            // full view, not down past the camera's feet
            let out = if d.land >= 0.0 { 1.0 } else { -1.0 };
            let z = Z_BOTTOM + 2.0 + 3.0 * d.seed;
            if d.z > z + 2.5 {
                // first down the bank toward the camera, bearing a little out
                return (d.land + out * 2.0, z - 1.0);
            }
            return (out * (self.view.half_width(z) + 9.0), z);
        }
        if d.leader {
            if let Some(f) = gr.finger {
                return f;
            }
            if d.state == State::Bank {
                return (gr.entry, FAR_EDGE - 3.0);
            }
        }
        if self.on[FOLLOW] {
            (d.land, NEAR_EDGE - 4.0)
        } else {
            // with no one to follow, each makes for a bank of its own choosing
            (d.land + (d.seed - 0.5) * 26.0, NEAR_EDGE - 4.0)
        }
    }

    fn desired(&self, i: usize) -> (f32, f32) {
        let d = &self.deer[i];
        let speed = match d.state {
            State::Bank => WALK,
            State::Swim if self.on[HAIR] => SWIM,
            State::Swim => SWIM_LOW,
            State::Ashore if d.shake < 0.0 => CLIMBING,
            _ => TROT,
        };
        let follow = self.on[FOLLOW] && d.state != State::Ashore;
        let lead = d
            .lead
            .map(|l| self.deer[l as usize])
            .filter(|l| follow && l.state != State::Gone && l.state != State::Ashore && !d.leader);
        let (tx, tz, k) = match lead {
            Some(l) => {
                // a little to one side of the one in front, so the line is a ragged file, not a rope
                // and each keeps a gap of its own, so the file is not spaced like a stair
                // and on the slope, where depth closes up on the glass, wider still, so a group
                // coming down spreads across the hill rather than standing in a column;
                // and there, each also keeps to a lane of its own beside the front cow's, so
                // the offsets down the file don't add up and carry the tail off the hill
                let (wide, lane) = if d.state == State::Bank {
                    let front = &self.deer[self.groups[d.group as usize].leader as usize];
                    (3.0, Some(front.x + ((d.seed * 5.3).fract() - 0.5) * 36.0))
                } else {
                    (1.0, None)
                };
                let side = (d.seed - 0.5) * 4.5 * wide;
                let tx = match lane {
                    Some(x) => 0.35 * (l.x + side) + 0.65 * x,
                    None => l.x + side,
                };
                let gap = GAP * (0.35 + 0.6 * (d.seed * 13.7).fract());
                let dist = (tx - d.x).hypot(l.z - d.z);
                (tx, l.z, ((dist - gap) / 1.5).clamp(0.0, 1.3))
            }
            None => {
                let (tx, tz) = self.own_target(i);
                let dist = (tx - d.x).hypot(tz - d.z);
                (tx, tz, (dist / 3.0).clamp(0.0, 1.0))
            }
        };
        let (dx, dz) = (tx - d.x, tz - d.z);
        let len = dx.hypot(dz).max(1e-3);
        (dx / len * speed * k, dz / len * speed * k)
    }

    /// Room: each pushed off those nearer than `ROOM`, found through the order by distance.
    fn room(&self, i: usize, at: usize) -> (f32, f32) {
        let d = &self.deer[i];
        let (mut px, mut pz) = (0.0, 0.0);
        // drawn larger the farther off they are, so each keeps more room there; and a gap in depth
        // hardly parts two figures on the glass, so it counts for less than a gap across
        // and under the camera, where the figures are biggest and those landing together climb out
        // side by side, more room still, so none stands on another's back
        let landing = d.z < NEAR_EDGE + SHALLOWS;
        // and on the far slope, where a figure is drawn three times its true size, the room of its drawing
        let room = ROOM
            * crate::view::exag(d.z)
            * if landing {
                2.1
            } else if d.z > FAR_EDGE {
                1.9
            } else {
                1.2
            };
        let near = |j: usize| {
            let o = &self.deer[self.order[j] as usize];
            (o.z - d.z).abs() < room / (DEPTH * 0.75)
        };
        let mut j = at + 1;
        let look = |j: usize, px: &mut f32, pz: &mut f32| {
            let o = &self.deer[self.order[j] as usize];
            if o.state == State::Gone || afloat(o) != afloat(d) {
                return;
            }
            let (dx, dz) = (
                d.x - o.x,
                (d.z - o.z) * if landing { DEPTH * 0.75 } else { DEPTH },
            );
            let r = dx.hypot(dz);
            if r < room {
                // stacked exactly: part them by their seeds
                let (ux, uz) = if r > 1e-4 {
                    (dx / r, dz / r)
                } else {
                    (if d.seed > o.seed { 1.0 } else { -1.0 }, 0.0)
                };
                let push = (room - r) / room * if landing { 8.0 } else { 3.4 };
                *px += ux * push;
                *pz += uz * push * 0.5;
            }
        };
        while j < self.order.len() && near(j) {
            look(j, &mut px, &mut pz);
            j += 1;
        }
        let mut j = at;
        while j > 0 && near(j - 1) {
            look(j - 1, &mut px, &mut pz);
            j -= 1;
        }
        (px, pz)
    }

    /// The herd sorted far to near (the order they are drawn in, and the neighbours' search).
    pub fn order(&self) -> &[u16] {
        &self.order
    }

    fn sort(&mut self) {
        self.order.clear();
        for (i, d) in self.deer.iter().enumerate() {
            if d.state != State::Gone {
                self.order.push(i as u16);
            }
        }
        let deer = &self.deer;
        self.order.sort_by(|a, b| {
            deer[*b as usize]
                .z
                .partial_cmp(&deer[*a as usize].z)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    /// One step of `dt` simulated seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.3)
        } else {
            0.0
        };
        self.next -= dt;
        if self.next <= 0.0 {
            let hw = self.view.half_width(RIDGE) * 0.75;
            let x = (self.rand() * 2.0 - 1.0) * hw;
            let n = 22 + (self.rand() * 30.0) as usize;
            let wait = 2.0 + self.rand() * 5.0;
            self.next = if self.spawn(x, n, wait).is_some() {
                40.0 + self.rand() * 25.0
            } else {
                6.0
            };
        }
        for g in &mut self.groups {
            g.wait = (g.wait - dt).max(0.0);
        }
        self.sort();
        for at in 0..self.order.len() {
            let i = self.order[at] as usize;
            self.move_one(i, at, dt);
        }
        self.cross(dt);
        self.leave();
    }

    fn move_one(&mut self, i: usize, at: usize, dt: f32) {
        let (wx, wz) = self.desired(i);
        let (rx, rz) = self.room(i, at);
        let flow = if self.deer[i].state == State::Swim {
            self.current(self.deer[i].z)
        } else {
            0.0
        };
        // swimmers head a little upstream into the current, as swimmers crossing a river do
        let wx = wx - flow * if self.deer[i].leader { 1.0 } else { 0.8 };
        let d = &mut self.deer[i];
        if d.shake > 0.0 {
            d.shake = (d.shake - dt).max(0.0);
            d.vx *= 0.8;
            d.vz *= 0.8;
            d.phase = (d.phase + dt * 3.0).fract();
            // still giving room, so those landing together do not stand in one heap
            d.x += rx * 0.6 * dt;
            d.z += rz * 0.6 * dt;
            return;
        }
        let k = 1.0 - (-dt * 2.5).exp();
        d.vx += (wx + rx - d.vx) * k;
        d.vz += (wz + rz - d.vz) * k;
        d.x += (d.vx + flow) * dt;
        d.z += d.vz * dt;
        let stride = if d.state == State::Swim { 1.3 } else { 1.7 };
        let sp = d.vx.hypot(d.vz);
        d.phase = (d.phase + sp * dt / stride).fract();
        // which way it faces on the glass: the screen's motion, with a little hysteresis
        let sx = (d.vx + flow) - d.x * d.vz / d.z.max(1.0);
        if sx.abs() > 0.35 {
            d.face = sx.signum();
        }
    }

    /// Into the water and out of it.
    fn cross(&mut self, dt: f32) {
        let _ = dt;
        for i in 0..MAX {
            let d = self.deer[i];
            match d.state {
                State::Bank if d.z < FAR_EDGE => {
                    let gr = self.groups[d.group as usize];
                    if d.leader && gr.wait > 0.0 {
                        self.deer[i].z = FAR_EDGE + 0.5;
                    } else {
                        self.deer[i].state = State::Swim;
                        self.heard.entered += 1;
                    }
                }
                State::Swim if d.z < NEAR_EDGE => {
                    if d.leader {
                        self.hand_on(i);
                    }
                    self.deer[i].state = State::Ashore;
                    // a shake still to come, once it is up the bank
                    self.deer[i].shake = -1.0;
                    self.heard.climbed += 1;
                }
                State::Ashore if d.shake < 0.0 && d.z < NEAR_EDGE - CLIMB => {
                    self.deer[i].shake = 0.9 + d.seed * 0.6;
                }
                _ => {}
            }
        }
    }

    /// A leader ashore hands the lead to the one behind her, still in the water.
    fn hand_on(&mut self, i: usize) {
        let g = self.deer[i].group as usize;
        if let Some(n) = self
            .deer
            .iter()
            .position(|d| d.state != State::Gone && d.lead == Some(i as u16))
        {
            self.deer[i].leader = false;
            self.deer[n].leader = true;
            self.deer[n].lead = None;
            self.groups[g].leader = n as u16;
        }
    }

    /// Those gone past the camera leave; their followers follow whom they followed.
    fn leave(&mut self) {
        for i in 0..MAX {
            let d = self.deer[i];
            if d.state == State::Gone {
                continue;
            }
            let wide = self.view.half_width(d.z.max(Z_BOTTOM)) + 6.0;
            let bad = !(d.x.is_finite() && d.z.is_finite());
            let out = d.state == State::Ashore
                && d.x.abs() > self.view.half_width(d.z.max(Z_BOTTOM)) + 4.0;
            if bad
                || out
                || d.z < Z_BOTTOM - 6.0
                || d.x.abs() > wide.max(140.0)
                || d.z > RIDGE + 400.0
            {
                self.remove(i);
            }
        }
        for g in 0..GROUPS {
            if self.groups[g].live
                && !self
                    .deer
                    .iter()
                    .any(|d| d.state != State::Gone && d.group as usize == g)
            {
                self.groups[g] = Group::default();
            }
        }
    }

    fn remove(&mut self, i: usize) {
        let up = self.deer[i].lead;
        let g = self.deer[i].group as usize;
        self.deer[i].state = State::Gone;
        for d in self.deer.iter_mut() {
            if d.state != State::Gone && d.lead == Some(i as u16) {
                d.lead = up;
            }
        }
        if self.groups[g].leader as usize == i {
            // the next in line leads
            if let Some(n) = self
                .deer
                .iter()
                .position(|d| d.state != State::Gone && d.group as usize == g && d.lead == up)
            {
                self.groups[g].leader = n as u16;
                self.deer[n].leader = true;
                self.deer[n].lead = None;
            }
        }
    }

    /// What the sound hears now, and the events since last asked.
    pub fn listen(&mut self) -> Heard {
        let mut h = Heard {
            entered: self.heard.entered,
            climbed: self.heard.climbed,
            ..Heard::default()
        };
        self.heard.entered = 0;
        self.heard.climbed = 0;
        let mut sum = 0.0;
        let mut w = 0.0;
        for d in &self.deer {
            let moving = d.vx.hypot(d.vz) > 0.4;
            match d.state {
                State::Bank if moving && d.z < RIDGE + 2.0 => h.walking_far += 1.0,
                State::Ashore if moving || d.shake > 0.0 => h.walking_near += 1.0,
                State::Swim => h.swimming += 1.0,
                _ => continue,
            }
            let p = self.view.px(d.x, d.z, 0.0);
            let near = 60.0 / d.z.max(20.0);
            sum += (p[0] / self.view.w * 2.0 - 1.0).clamp(-1.0, 1.0) * near;
            w += near;
        }
        h.pan = if w > 0.0 { sum / w } else { 0.0 };
        h
    }

    /// The saved state: the switches.
    pub fn save(&self) -> String {
        self.on.iter().map(|&b| if b { '1' } else { '0' }).collect()
    }

    pub fn restore(&mut self, s: &str) {
        for (i, c) in s.trim().chars().take(3).enumerate() {
            self.on[i] = c != '0';
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_cross_and_leave() {
        let v = View::new(1179.0, 2556.0, 3.0);
        let mut h = Herd::new(v, 7);
        let mut crossed = 0;
        for _ in 0..4000 {
            h.step(0.1);
            crossed += h.listen().climbed;
        }
        assert!(crossed > 20, "{crossed} came ashore");
        assert!(h.live() <= MAX);
        assert!(h
            .deer
            .iter()
            .all(|d| d.state == State::Gone || (d.x.is_finite() && d.z.is_finite())));
    }
}
