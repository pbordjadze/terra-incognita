//! The toy's world: the ball, its skin peeling off as gores and lying on the table, the four brass hands that
//! hold the sheet's corners and stretch it, and fingers pulling the paper itself. `mesh` lays the skin out
//! for the GPU each frame.

use crate::skin::{self, Pull, Shape, COLS, GORES, ROWS};
use std::f32::consts::PI;

/// The rules a switch turns (lib.rs lists their words).
pub const CUT: usize = 0;
pub const TRUE_SHAPES: usize = 1;
pub const CIRCLES: usize = 2;
pub const RHUMBS: usize = 3;
pub const RULES: usize = 4;

/// The ball's tilt toward the eye (north nearer), and how fast it turns when left alone (radians a second).
const TILT: f32 = 0.38;
const TURN: f32 = 0.11;
/// How long the skin takes to come off the ball, or go back on (seconds).
const PEEL_S: f32 = 2.6;
/// How the gores take turns: the one facing us first, the far one this much of the peel later.
const STAGGER: f32 = 0.55;
/// The stretch a finger's outward drag of one table unit gives (a hand's full pull is about this far).
pub const PULL_RANGE: f32 = 1.3;
/// The most fingers that pull the paper at once.
const PULLS: usize = 5;

/// What happened this frame, for the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Gore `k` tore free of the ball (pan -1..1).
    Tear(usize, f32),
    /// Gore `k` laid back on the ball.
    Pasted(usize, f32),
    /// A finger took the paper at this latitude (radians), pan.
    Took(f32, f32),
    /// A brass hand took its corner.
    Grip(f32),
}

/// One vertex of the skin as the GPU takes it: where on the screen (pixels) and how high above the table
/// (table units), the Earth's point (lon, lat), the plate's own across-coordinate, the paper's facing, and
/// how far it is lifted by fingers, and its gore's middle.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub lonlat: [f32; 2],
    pub pu: f32,
    pub normal: [f32; 3],
    pub lift: f32,
    /// The gore's central meridian (its edges lie half a gore either side).
    pub lk: f32,
}

/// The screen: where the table's middle is and how many pixels a table unit is, unzoomed.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    pub centre: [f32; 2],
    pub scale: f32,
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        // (a screen of no size, as a frame may report for a moment, is taken as one pixel)
        let (w, h, ppp) = (w.max(1.0), h.max(1.0), ppp.max(0.1));
        // Mercator's whole map (to 80°, short of the poles as his 1569 map is) is a little less tall than wide: fit its width, and its height on a
        // wide screen
        let scale = (0.72 * w / (2.0 * PI)).min(0.62 * h / (2.0 * skin::merc(skin::TOP)));
        View {
            w,
            h,
            ppp,
            centre: [0.5 * w, 0.5 * h],
            scale,
        }
    }

    /// The ball's radius on screen when it is the whole picture, in table units at zoom 1.
    pub fn ball_zoom(&self) -> f32 {
        (0.36 * self.w.min(0.6 * self.h)) / self.scale
    }

    pub fn screen(&self, p: [f32; 2], zoom: f32) -> [f32; 2] {
        [
            self.centre[0] + p[0] * self.scale * zoom,
            self.centre[1] - p[1] * self.scale * zoom,
        ]
    }

    pub fn table(&self, s: [f32; 2], zoom: f32) -> [f32; 2] {
        [
            (s[0] - self.centre[0]) / (self.scale * zoom),
            -(s[1] - self.centre[1]) / (self.scale * zoom),
        ]
    }
}

/// A hand at a corner: which (east +1 / west -1, north +1 / south -1) and the finger holding it.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub id: u64,
    pub sx: f32,
    pub sy: f32,
    /// The stretch when it was taken, and the finger's table point then.
    pub t0: f32,
    pub from: [f32; 2],
}

pub struct Sheet {
    pub on: [bool; RULES],
    /// 0 on the ball, 1 lying flat, and where it is going.
    pub peel: f32,
    pub peel_to: f32,
    /// How far the hands have stretched it (0 gores, 1 closed, and Mercator's when shapes are kept true).
    pub stretch: f32,
    /// The shape eases to what the rules and the stretch ask.
    pub shape: Shape,
    /// The ball's turn (radians of longitude brought to the front), and a finger's spin.
    pub spin: f32,
    pub spin_v: f32,
    pub pulls: Vec<Pull>,
    pub grip: Option<Grip>,
    /// The fingers' and hands' moves this frame (table units), for the sound.
    pub motion: f32,
    pub events: Vec<Event>,
    /// Each gore's own peel last frame (0..1), to hear it tear.
    gore_s: [f32; GORES],
    /// The mesh's vertices as last laid out, kept to find what a finger touched.
    pub verts: Vec<Vertex>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self::new()
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

impl Sheet {
    pub fn new() -> Sheet {
        Sheet {
            on: [true, true, false, true],
            peel: 0.0,
            peel_to: 0.0,
            stretch: 0.0,
            shape: Shape {
                close: 0.0,
                tall: 0.0,
                cut: 1.0,
            },
            // Africa and the Atlantic toward us, as the sheet will lie
            spin: 0.0,
            spin_v: 0.0,
            pulls: Vec::new(),
            grip: None,
            motion: 0.0,
            events: Vec::new(),
            gore_s: [0.0; GORES],
            verts: Vec::new(),
        }
    }

    /// How far gore `k` has come off the ball.
    pub fn gore_peel(&self, k: usize) -> f32 {
        let front = wrap(skin::centre(k) + self.spin).abs() / PI;
        ease((self.peel * (1.0 + STAGGER) - STAGGER * front).clamp(0.0, 1.0))
    }

    /// The camera's zoom: close on the ball, back to the whole table once flat.
    pub fn zoom(&self, v: &View) -> f32 {
        let k = ease(self.peel * 1.4);
        v.ball_zoom() + (1.0 - v.ball_zoom()) * k
    }

    /// The shape the rules and the stretch ask for.
    fn wanted(&self) -> Shape {
        Shape {
            close: self.stretch,
            tall: if self.on[TRUE_SHAPES] {
                self.stretch
            } else {
                0.0
            },
            cut: if self.on[CUT] { 1.0 } else { 0.0 },
        }
    }

    pub fn flat(&self) -> bool {
        self.peel >= 0.999 && self.peel_to >= 1.0
    }

    pub fn on_ball(&self) -> bool {
        self.peel <= 0.001 && self.peel_to <= 0.0
    }

    /// Peel the skin off the ball, or paste it back.
    pub fn peel_off(&mut self) {
        self.peel_to = 1.0;
    }

    pub fn paste_back(&mut self) {
        self.peel_to = 0.0;
        self.grip = None;
        for p in self.pulls.iter_mut() {
            p.held = false;
        }
    }

    pub fn step(&mut self, dt: f32, reduce_motion: bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.advance_peel(dt);
        if self.on_ball() {
            // left alone, the ball turns; a fling spins it and slows
            let free = if reduce_motion { 0.0 } else { TURN };
            self.spin_v += (free - self.spin_v) * (1.0 - (-dt * 0.8).exp());
            self.spin = wrap(self.spin + self.spin_v * dt);
        }
        self.hear_gores();
        self.ease_shape(dt);
        for p in self.pulls.iter_mut() {
            p.relax(dt);
        }
        self.pulls.retain(|p| !p.resting());
    }

    /// The skin coming off or going back on, once the ball has turned to face us and the stretch let go.
    fn advance_peel(&mut self, dt: f32) {
        // the stretch lets go before the skin goes back on the ball
        if self.peel_to < 1.0 && self.stretch > 0.0 {
            self.stretch = (self.stretch - dt / 0.9).max(0.0);
        }
        // the ball turns to bring the prime meridian's gores toward us before it peels
        if self.peel_to > self.peel && self.peel < 0.02 {
            self.spin_v = 0.0;
            let d = wrap(self.spin);
            self.spin = d * (-dt * 6.0).exp();
            if d.abs() < 0.03 {
                self.spin = 0.0;
            }
        }
        let peel_ready = !(self.peel_to > self.peel && self.peel < 0.02 && self.spin != 0.0);
        let unstretched = self.peel_to >= 1.0 || self.stretch <= 0.0;
        if peel_ready && unstretched {
            let step = dt / PEEL_S;
            let before = self.peel;
            self.peel = if self.peel_to > self.peel {
                (self.peel + step).min(self.peel_to)
            } else {
                (self.peel - step).max(self.peel_to)
            };
            // the paper moving as it peels: heard as a rustle and the bass viol's bow
            self.motion += (self.peel - before).abs() * 3.0;
        }
    }

    /// Before anyone has touched it, the brass hands draw the sheet out to Mercator's by themselves,
    /// slowly, as soon as it lies flat in their clips.
    pub fn self_stretch(&mut self, dt: f32) {
        if self.grip.is_none() && self.peel >= 1.0 && self.peel_to >= 1.0 && self.stretch < 1.0 {
            let before = self.stretch;
            self.stretch = (self.stretch + dt / 3.0).min(1.0);
            self.motion += (self.stretch - before) * PULL_RANGE;
        }
    }

    fn hear_gores(&mut self) {
        // each gore tearing free (or going back), heard
        for k in 0..GORES {
            let s = self.gore_peel(k);
            let pan = (skin::centre(k) / PI).clamp(-1.0, 1.0);
            if self.gore_s[k] < 0.08 && s >= 0.08 {
                self.events.push(Event::Tear(k, pan));
            }
            if self.gore_s[k] > 0.08 && s <= 0.08 {
                self.events.push(Event::Pasted(k, pan));
            }
            self.gore_s[k] = s;
        }
    }

    fn ease_shape(&mut self, dt: f32) {
        // the shape eases to what is asked: quickly for a held stretch, slowly for a rule's switch
        let want = self.wanted();
        let k = 1.0 - (-dt * 14.0).exp();
        let slow = 1.0 - (-dt * 2.2).exp();
        self.shape.close += (want.close - self.shape.close) * k;
        self.shape.tall +=
            (want.tall - self.shape.tall) * if self.grip.is_some() { k } else { slow };
        self.shape.cut += (want.cut - self.shape.cut) * slow;
    }

    /// Where a hand's corner is on the table (sx, sy: ±1).
    pub fn corner(&self, sx: f32, sy: f32) -> [f32; 2] {
        let c = self.shape.corner();
        [c[0] * sx, c[1] * sy]
    }

    /// Where the hand at a corner holds it now: the corner, and the paper drawn out by its pull.
    pub fn hand(&self, sx: f32, sy: f32) -> [f32; 2] {
        let c = self.corner(sx, sy);
        let d = self
            .pulls
            .iter()
            .find(|p| p.hand && p.id == hand_id(sx, sy))
            .map(|p| p.d)
            .unwrap_or([0.0; 2]);
        [c[0] + d[0], c[1] + d[1]]
    }

    /// How much the hands show: they reach in once the skin is flat.
    pub fn hands_in(&self) -> f32 {
        ease((self.peel - 0.75) / 0.25)
    }

    /// A finger took hand (sx, sy) at table point `at`.
    pub fn take_hand(&mut self, id: u64, sx: f32, sy: f32, at: [f32; 2]) {
        self.grip = Some(Grip {
            id,
            sx,
            sy,
            t0: self.stretch,
            from: at,
        });
        let lat = self.shape.grip_lat() * sy;
        let lon = PI * sx;
        let k = if sx > 0.0 { GORES - 1 } else { 0 };
        self.pulls.retain(|p| !(p.hand && p.id == hand_id(sx, sy)));
        self.pulls.push(Pull {
            id: hand_id(sx, sy),
            lon,
            lat,
            k,
            d: [0.0; 2],
            vel: [0.0; 2],
            held: true,
            hand: true,
            grab: [0.0; 2],
        });
        self.events.push(Event::Grip(sx));
    }

    /// The finger holding a hand moved to `at`: the stretch follows its outward pull, and what the stretch
    /// can't give draws the corner out toward the finger.
    pub fn drag_hand(&mut self, at: [f32; 2]) {
        let Some(g) = self.grip else { return };
        let out = {
            let n = (g.sx * g.sx + g.sy * g.sy).sqrt();
            [g.sx / n, g.sy / n]
        };
        let along = (at[0] - g.from[0]) * out[0] + (at[1] - g.from[1]) * out[1];
        let before = self.stretch;
        self.stretch = (g.t0 + along / PULL_RANGE).clamp(0.0, 1.0);
        self.motion += (self.stretch - before).abs() * PULL_RANGE;
        // the hand is where the finger is; the paper's corner reaches to it
        let corner = self.corner(g.sx, g.sy);
        // where the finger took hold, relative to the corner then
        let id = hand_id(g.sx, g.sy);
        if let Some(p) = self.pulls.iter_mut().find(|p| p.hand && p.id == id) {
            let d = [at[0] - corner[0], at[1] - corner[1]];
            // only outward of the corner: a push in is the stretch letting go
            let outward = d[0] * out[0] + d[1] * out[1];
            let d = if outward > 0.0 { d } else { [0.0, 0.0] };
            self.motion += (d[0] - p.d[0]).hypot(d[1] - p.d[1]);
            p.d = d;
        }
    }

    pub fn let_go_hand(&mut self, id: u64) {
        if let Some(g) = self.grip.take_if(|g| g.id == id) {
            let hid = hand_id(g.sx, g.sy);
            for p in self.pulls.iter_mut().filter(|p| p.hand && p.id == hid) {
                p.held = false;
            }
        }
    }

    /// A finger at table point `at` took the paper at a point of the skin; true if there was paper there.
    pub fn take_paper(&mut self, id: u64, at: [f32; 2], lon: f32, lat: f32, k: usize) -> bool {
        if self.pulls.iter().filter(|p| p.held).count() >= PULLS {
            return false;
        }
        let from = self.shape.flat(lon, lat, k);
        self.pulls.push(Pull {
            id,
            lon,
            lat,
            k,
            d: [0.0; 2],
            vel: [0.0; 2],
            held: true,
            hand: false,
            grab: [at[0] - from[0], at[1] - from[1]],
        });
        self.events
            .push(Event::Took(lat, (lon / PI).clamp(-1.0, 1.0)));
        true
    }

    /// The finger holding the paper is now at table point `at`: the paper it took follows it, from wherever
    /// the sheet's shape has since put that point.
    pub fn drag_paper(&mut self, id: u64, at: [f32; 2]) {
        let shape = self.shape;
        if let Some(p) = self
            .pulls
            .iter_mut()
            .find(|p| !p.hand && p.id == id && p.held)
        {
            let from = shape.flat(p.lon, p.lat, p.k);
            let by = [at[0] - from[0] - p.grab[0], at[1] - from[1] - p.grab[1]];
            self.motion += (by[0] - p.d[0]).hypot(by[1] - p.d[1]);
            p.d = by;
        }
    }

    pub fn let_go_paper(&mut self, id: u64) {
        for p in self.pulls.iter_mut().filter(|p| !p.hand && p.id == id) {
            p.held = false;
        }
    }

    /// Where a pull's point of the skin lies now: a hand's at its corner as the stretch moves it.
    fn anchor(&self, p: &Pull) -> [f32; 2] {
        if p.hand {
            let sx = if p.lon > 0.0 { 1.0 } else { -1.0 };
            let sy = if p.lat > 0.0 { 1.0 } else { -1.0 };
            self.corner(sx, sy)
        } else {
            self.shape.flat(p.lon, p.lat, p.k)
        }
    }

    /// The skin lies flat as if it had always been: no tears to hear for it.
    pub fn lie_flat(&mut self) {
        self.peel = 1.0;
        self.peel_to = 1.0;
        self.spin = 0.0;
        self.gore_s = [1.0; GORES];
    }

    pub fn take_motion(&mut self) -> f32 {
        std::mem::take(&mut self.motion)
    }

    /// How strained the paper is now: the stretch's and the pulls' (0 none, about 1 at Mercator's, more
    /// with fingers).
    pub fn strain(&self) -> f32 {
        let s = 0.5 * (self.shape.close + self.shape.tall);
        let pulls: f32 = self.pulls.iter().map(|p| p.d[0].hypot(p.d[1])).sum();
        s + 0.6 * pulls
    }

    /// The ball's rotation of a point of the sphere (its unit vector) to the eye: x right, y up, z toward us.
    fn ball_point(&self, lon: f32, lat: f32) -> [f32; 3] {
        let (sl, cl) = (lon + self.spin).sin_cos();
        let (sp, cp) = lat.sin_cos();
        let v = [cp * sl, sp, cp * cl];
        let (st, ct) = TILT.sin_cos();
        // north tipped toward the eye
        [v[0], v[1] * ct - v[2] * st, v[1] * st + v[2] * ct]
    }

    /// The skin laid out for this frame: its vertices (into `self.verts`) and, once, the indices.
    pub fn mesh(&mut self, view: &View) {
        let zoom = self.zoom(view);
        let froms: Vec<[f32; 2]> = self.pulls.iter().map(|p| self.anchor(p)).collect();
        let top = self.shape.top();
        let mut verts = std::mem::take(&mut self.verts);
        verts.clear();
        for k in 0..GORES {
            let sk = self.gore_peel(k);
            let lk = skin::centre(k);
            for r in 0..=ROWS {
                let lat0 = -PI / 2.0 + PI * r as f32 / ROWS as f32;
                // a gore comes off from its north tip down, as a strip is peeled from one end
                let from_top = 1.0 - r as f32 / ROWS as f32;
                let s = ease(sk * 1.7 - 0.7 * from_top);
                // past Mercator's edge the rows fold onto it (the shader leaves them out)
                let lat = lat0.clamp(-top, top);
                for c in 0..=COLS {
                    let lon = lk + (c as f32 / COLS as f32 - 0.5) * skin::GORE;
                    let mut p = self.shape.flat(lon, lat, k);
                    let base = p;
                    let mut lifted = 0.0f32;
                    for (pull, from) in self.pulls.iter().zip(&froms) {
                        let m = pull.moves(base, k, *from, self.shape.cut);
                        p[0] += m[0];
                        p[1] += m[1];
                        lifted += m[0].hypot(m[1]);
                    }
                    let flat = view.screen(p, zoom);
                    let b = self.ball_point(lon, lat0);
                    // the ball sits on the table, its centre a radius up
                    let ball = view.screen([b[0], b[1]], zoom);
                    let rise = (PI * s).sin() * 0.9;
                    let h_ball = 1.0 + b[2];
                    let h_flat = 0.01 + 0.25 * lifted.min(2.0);
                    let height = h_ball + (h_flat - h_ball) * s + rise;
                    let n_flat = [0.0, 0.0, 1.0];
                    let normal = [
                        b[0] + (n_flat[0] - b[0]) * s,
                        b[1] + (n_flat[1] - b[1]) * s,
                        b[2] + (n_flat[2] - b[2]) * s,
                    ];
                    verts.push(Vertex {
                        pos: [
                            ball[0] + (flat[0] - ball[0]) * s,
                            ball[1] + (flat[1] - ball[1]) * s,
                            height,
                        ],
                        lonlat: [lon, lat0],
                        pu: lk + (lon - lk) * lat0.cos(),
                        normal,
                        lift: lifted,
                        lk,
                    });
                }
            }
        }
        self.verts = verts;
    }

    /// The point of the skin nearest a screen point (pixels), within `reach` pixels: (lon, lat, gore), the
    /// highest one there when gores overlap.
    pub fn touched(&self, at: [f32; 2], reach: f32) -> Option<(f32, f32, usize)> {
        let per_gore = (ROWS + 1) * (COLS + 1);
        let mut best: Option<(f32, usize)> = None;
        for (i, v) in self.verts.iter().enumerate() {
            let d = (v.pos[0] - at[0]).hypot(v.pos[1] - at[1]);
            // on the ball, only the side facing us
            if d < reach && v.normal[2] > -0.05 {
                let score = d - v.pos[2] * 4.0;
                if best.is_none_or(|(b, _)| score < b) {
                    best = Some((score, i));
                }
            }
        }
        best.map(|(_, i)| {
            let v = self.verts[i];
            (v.lonlat[0], v.lonlat[1], i / per_gore)
        })
    }
}

/// The pull a hand's finger makes is kept under an id of its own, one per corner.
pub fn hand_id(sx: f32, sy: f32) -> u64 {
    let i = (if sx > 0.0 { 1 } else { 0 }) + (if sy > 0.0 { 2 } else { 0 });
    u64::MAX - 16 + i
}

/// The indices of the mesh's triangles (the same every frame).
pub fn indices() -> Vec<u32> {
    let mut out = Vec::with_capacity(GORES * ROWS * COLS * 6);
    let row = (COLS + 1) as u32;
    for k in 0..GORES as u32 {
        let base = k * (ROWS as u32 + 1) * row;
        for r in 0..ROWS as u32 {
            for c in 0..COLS as u32 {
                let a = base + r * row + c;
                let b = a + 1;
                let d = a + row;
                let e = d + 1;
                out.extend_from_slice(&[a, b, e, a, e, d]);
            }
        }
    }
    out
}
