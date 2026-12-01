//! The troupe behind the screen: five projectionists, each with a furo in their hands and a lantern slide in
//! its gate (as many as five, Willis's account says), and two furo on stands throwing the valley and the moon.
//! Each projectionist follows one lantern of the sky (`sky.rs`): walks the furo to where the lantern stands
//! on the screen, carries it nearer the screen to shrink the figure as the lantern goes away, slides the next
//! pane through the gate when the lantern changes, waves a hand across the lens to make its flame flicker,
//! and lowers the cloth over the lens to put it out. Then lights the next one.
//!
//! Where a lantern stands on the screen is a watcher's view from the crowd's back: across by its bearing,
//! up by how high it stands in the sky; its size falls with its distance, though more slowly than a camera
//! would show it (the performer's judgement, not a lens's law: SOURCES.md).

use crate::rng::Rng;
use crate::sky::{self, Lantern, Stage, HELD_Z, PACE};
use crate::slides::{BODY_V, CELL, LIFT, PANES, RING_V, YOURS};
use crate::valley::CROWD_V;

/// Hand-held furo.
pub const HANDS: usize = 5;
/// The watcher's eye (m), and where the crowd lights its lanterns (m away).
const EYE: f32 = 1.6;
const FIELD: [f32; 2] = [10.5, 14.0];
/// The view: half its width in bearing (rad), its top in elevation (rad).
const HALF_BEARING: f32 = 0.62;
const TOP_ELEV: f32 = 1.40;
/// A lantern's body at `NEAR` m is this share of the screen's height; it falls as distance^-`SHRINK`.
const BODY_H: f32 = 0.15;
const NEAR: f32 = 12.0;
const SHRINK: f32 = 0.7;
/// Smaller than this (share of the screen's height) and the projectionist puts it out.
const SMALLEST: f32 = 0.028;

/// Something the troupe did that the music answers.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// a lantern lit in the crowd (by a finger: `finger`)
    Lit { pan: f32, finger: bool },
    /// the slide pushed one pane along in the gate (wood on wood)
    Clack { pan: f32 },
    /// let go, and it lifts (by a finger: `finger`)
    Rises { pan: f32, finger: bool },
    /// let go too soon: it settles back into the hands
    Sags { pan: f32 },
    /// a finger's lantern has heated enough to lift itself: it pulls at the hands
    Pulls { pan: f32 },
    /// the crown caught fire
    Catches { pan: f32 },
    /// the cloth comes down over a lens
    Out { pan: f32 },
}

pub struct Furo {
    pub lantern: Option<Lantern>,
    /// the slide's place in the gate (panes; 0 the first)
    pub slide: f32,
    slide_to: f32,
    /// the cloth over the lens: 0 up (open) .. 1 down
    pub lid: f32,
    lid_to: f32,
    lid_speed: f32,
    /// where the pane's middle stands on the screen and how tall it is (points)
    pub at: [f32; 2],
    pub size: f32,
    /// how far out of focus (mip levels)
    pub defocus: f32,
    /// the hand waved across the lens: brightness 0..1
    pub flicker: f32,
    /// seconds till this projectionist lights the next
    idle: f32,
    pub finger: Option<u64>,
    /// which slide is in the gate (`slides::YOURS` for a finger's lantern)
    pub row: usize,
    /// a finger's lantern has begun to pull at the hands (said once)
    pulled: bool,
    phase: [f32; 3],
    seed: u32,
}

pub struct Troupe {
    pub furo: Vec<Furo>,
    pub size_pt: [f32; 2],
    pub on: [bool; 3],
    pub cues: Vec<Cue>,
    rng: Rng,
    t: f32,
    gust: f32,
    /// the cloth over the moon's lens (0 up .. 1 down)
    pub moon_lid: f32,
}

/// Where a point of the sky stands on the screen (points) and how tall a lantern there is drawn (points).
pub fn project(p: [f32; 3], size: [f32; 2]) -> ([f32; 2], f32) {
    let (w, h) = (size[0], size[1]);
    let flat = (p[0] * p[0] + p[1] * p[1]).sqrt().max(0.5);
    let elev = (p[2] - EYE).atan2(flat);
    let bearing = p[0].atan2(p[1].max(0.5));
    let horizon = h * 0.93;
    let sy = horizon - (horizon - h * 0.04) * (elev / TOP_ELEV);
    let sx = w * 0.5 + bearing / HALF_BEARING * w * 0.5;
    let d = (flat * flat + (p[2] - EYE).powi(2)).sqrt();
    let body = h * BODY_H * (d / NEAR).max(0.3).powf(-SHRINK);
    ([sx, sy], body)
}

/// A finger's place across the screen as a point across the launch field (m), at `y` away.
fn across(sx: f32, w: f32, y: f32) -> f32 {
    let bearing = (sx / w * 2.0 - 1.0) * HALF_BEARING;
    bearing.tan() * y
}

/// What every projectionist's step shares: the screen (points), the clock, the rules, the wind, the step.
struct Now {
    size: [f32; 2],
    t: f32,
    on: [bool; 3],
    gust: f32,
    dt: f32,
}

fn pan_of(x: f32, size: [f32; 2]) -> f32 {
    (x / size[0] * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.8
}

impl Furo {
    /// The sky's own step for this furo's lantern, `PACE` times faster than the toy's, in small pieces; and
    /// what it means for the show (a cue when it rises, sags or catches).
    fn fly(&mut self, now: &Now, rng: &mut Rng, cues: &mut Vec<Cue>) {
        let Some(l) = &mut self.lantern else { return };
        let was = l.stage;
        let real = now.dt * PACE;
        let n = (real / 0.05).ceil().max(1.0) as usize;
        for _ in 0..n {
            l.step(real / n as f32, &now.on, now.gust, rng);
        }
        let pan = pan_of(self.at[0], now.size);
        if l.sagged {
            l.sagged = false;
            cues.push(Cue::Sags { pan });
        }
        if was != l.stage {
            match l.stage {
                Stage::Free if matches!(was, Stage::Held { by_finger: false }) => {
                    cues.push(Cue::Rises { pan, finger: false })
                }
                Stage::Burning => cues.push(Cue::Catches { pan }),
                _ => {}
            }
        }
    }

    /// The projectionist follows the lantern: the furo's place a little behind, its size (walking it nearer
    /// or farther from the screen) a little more behind, the focus racked after that; the pane its state
    /// wants; the flame's flicker; and the cloth, lowered when it is out of sight or cold.
    fn follow(&mut self, now: &Now, rng: &mut Rng, cues: &mut Vec<Cue>) {
        self.fly(now, rng, cues);
        let Some(l) = &self.lantern else { return };
        let (dt, size, t) = (now.dt, now.size, now.t);
        let (c, pane_h) = aim(self.phase, l, size, t);
        if self.finger.is_some() && !self.pulled && l.pull(now.on[sky::WEIGHT]) > 0.0 {
            self.pulled = true;
            cues.push(Cue::Pulls {
                pan: pan_of(c[0], size),
            });
        }
        let k_at = 1.0 - (-dt / 0.06).exp();
        let k_size = 1.0 - (-dt / 0.14).exp();
        self.at[0] += (c[0] - self.at[0]) * k_at;
        self.at[1] += (c[1] - self.at[1]) * k_at;
        let before = self.size;
        self.size += (pane_h - self.size) * k_size;
        let rate = ((self.size / before.max(1e-3)).ln().abs() / dt.max(1e-3)).min(4.0);
        self.defocus += (0.35 + rate * 1.2 - self.defocus) * (1.0 - (-dt / 0.25).exp());
        let want = pane_for(l);
        if (want - self.slide_to).abs() > 0.5 {
            self.slide_to = want;
        }
        let gone = l.stage == Stage::Gone
            || self.size * BODY_V < size[1] * SMALLEST
            || c[1] < -pane_h * 0.6
            || c[0] < -pane_h * 0.5
            || c[0] > size[0] + pane_h * 0.5;
        // a cold lantern's slide dims under the cloth as it cools
        let cool = if l.fuel <= 0.0 && l.stage != Stage::Burning {
            1.0 - ((l.inside - sky::air(l.pos[2]).0) / 60.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if gone && self.finger.is_none() && self.lid_to < 1.0 {
            self.lid_to = 1.0;
            self.lid_speed = 1.1;
            cues.push(Cue::Out {
                pan: pan_of(self.at[0], size),
            });
        } else if self.lid_to < 1.0 {
            // and a guttering one's half under it: the flame low, the paper dim
            let gutter = if l.stage == Stage::Free {
                ((0.45 - l.flame()) / 0.45).clamp(0.0, 1.0) * 0.45
            } else {
                0.0
            };
            self.lid_to = (cool * 0.85).max(gutter);
        }
        // a hand waved across the lens: the flame's flicker, wild when the crown burns
        let n1 = (t * 11.0 + self.phase[0]).sin() * (t * 7.3 + self.phase[1]).sin();
        let wild = if l.stage == Stage::Burning {
            0.45
        } else {
            0.07 * l.flame()
        };
        self.flicker = 1.0 - wild * (0.5 + 0.5 * n1);
        if self.lid >= 0.999 && self.lid_to >= 1.0 {
            self.lantern = None;
            self.idle = rng.range(0.3, 2.2);
        }
    }

    /// The slide moves at a performer's push: a pane in about a fifth of a second, a clack as each one lands.
    fn push_slide(&mut self, now: &Now, cues: &mut Vec<Cue>) {
        if (self.slide_to - self.slide).abs() <= 1e-3 {
            return;
        }
        let before = self.slide.round();
        let step = (self.slide_to - self.slide).signum() * now.dt * 5.0;
        if step.abs() >= (self.slide_to - self.slide).abs() {
            self.slide = self.slide_to;
        } else {
            self.slide += step;
        }
        if self.slide.round() != before {
            cues.push(Cue::Clack {
                pan: pan_of(self.at[0], now.size),
            });
        }
    }
}

/// The pane a lantern's state shows.
fn pane_for(l: &Lantern) -> f32 {
    match l.stage {
        Stage::Held { .. } if l.pulling > 0.0 => 2.0,
        Stage::Held { .. } if l.fill >= 0.8 => 1.0,
        Stage::Held { .. } => 0.0,
        Stage::Free | Stage::Gone => 3.0,
        Stage::Burning => 4.0,
    }
}

impl Furo {
    fn new(seed: u32) -> Furo {
        Furo {
            lantern: None,
            slide: 0.0,
            slide_to: 0.0,
            lid: 1.0,
            lid_to: 1.0,
            lid_speed: 2.0,
            at: [0.0; 2],
            size: 1.0,
            defocus: 0.0,
            flicker: 1.0,
            idle: 0.0,
            finger: None,
            row: 0,
            pulled: false,
            phase: [seed as f32 * 1.3, seed as f32 * 2.1, seed as f32 * 0.7],
            seed,
        }
    }
}

/// Where a pane should be for its lantern now (middle, height), with the performer's hand (`phase`) in it.
fn aim(phase: [f32; 3], l: &Lantern, size: [f32; 2], t: f32) -> ([f32; 2], f32) {
    {
        let (ring, body) = project(l.pos, size);
        let pane_h = body / BODY_V;
        let mut c = [ring[0], ring[1] - (RING_V - 0.5) * pane_h];
        // a lantern pulling at the hands tugs up in little jerks
        if let Stage::Held { .. } = l.stage {
            let pull = l.pull(true) / (l.mass() * 9.81);
            if pull > 0.0 {
                // it lifts itself: up off the hands, straining in jerks
                let tug = 0.4 + pull.min(0.6);
                c[1] -= pane_h * tug * 0.07 * (0.75 + 0.25 * (t * 9.0 + phase[0]).sin().signum());
            }
        }
        // just let go, it keeps the lift it had pulling (that pane draws it higher), fading as it climbs clear
        if l.stage == Stage::Free {
            let clear = ((l.pos[2] - HELD_Z) / 0.8).clamp(0.0, 1.0);
            c[1] -= pane_h * LIFT * (1.0 - clear);
        }
        // the hand that holds the furo is never quite still
        let sway = pane_h * 0.006;
        c[0] += sway * ((t * 0.9 + phase[1]).sin() + 0.5 * (t * 2.3 + phase[2]).sin());
        c[1] += sway * ((t * 0.7 + phase[2]).cos() + 0.4 * (t * 1.9).sin());
        (c, pane_h)
    }
}

impl Troupe {
    pub fn new(size_pt: [f32; 2], seed: u32) -> Troupe {
        let mut t = Troupe {
            furo: (0..HANDS).map(|i| Furo::new(i as u32 + 1)).collect(),
            size_pt,
            on: [true; 3],
            cues: Vec::new(),
            rng: Rng::new(seed),
            t: 0.0,
            gust: 1.0,
            moon_lid: 0.0,
        };
        for (i, f) in t.furo.iter_mut().enumerate() {
            f.idle = i as f32 * 2.6;
        }
        t
    }

    fn pan(&self, x: f32) -> f32 {
        (x / self.size_pt[0] * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.8
    }

    /// A projectionist lights a lantern in the crowd at `x` m across (and `y` away).
    fn light(&mut self, i: usize, x: f32, y: f32, finger: Option<u64>) {
        let l = Lantern::lit([x, y, 0.0], finger.is_some(), &mut self.rng);
        let (c, pane_h) = aim(self.furo[i].phase, &l, self.size_pt, self.t);
        let f = &mut self.furo[i];
        f.lantern = Some(l);
        f.finger = finger;
        f.row = if finger.is_some() { YOURS } else { i % YOURS };
        f.pulled = false;
        f.slide = 0.0;
        f.slide_to = 0.0;
        f.at = c;
        f.size = pane_h;
        f.lid = 1.0;
        f.lid_to = 0.0;
        f.lid_speed = if finger.is_some() { 9.0 } else { 2.5 };
        let pan = self.pan(c[0]);
        self.cues.push(Cue::Lit {
            pan,
            finger: finger.is_some(),
        });
    }

    /// A finger comes down: the nearest free projectionist (or the one whose lantern is smallest, who puts it
    /// out at once) lights a lantern there for the finger to hold.
    pub fn down(&mut self, id: u64, p: [f32; 2]) {
        let i = self
            .furo
            .iter()
            .position(|f| f.lantern.is_none() && f.finger.is_none())
            .or_else(|| {
                (0..HANDS)
                    .filter(|&i| self.furo[i].finger.is_none())
                    .min_by(|&a, &b| self.furo[a].size.total_cmp(&self.furo[b].size))
            });
        let Some(i) = i else { return };
        // a step in front of the crowd's own: the finger's lantern is the nearest
        let y = FIELD[0] - 1.5;
        let x = across(
            p[0].clamp(self.size_pt[0] * 0.08, self.size_pt[0] * 0.92),
            self.size_pt[0],
            y,
        );
        self.light(i, x, y, Some(id));
    }

    pub fn moved(&mut self, id: u64, p: [f32; 2]) {
        let w = self.size_pt[0];
        if let Some(f) = self.furo.iter_mut().find(|f| f.finger == Some(id)) {
            if let Some(l) = &mut f.lantern {
                if let Stage::Held { by_finger: true } = l.stage {
                    l.pos[0] = across(p[0].clamp(w * 0.08, w * 0.92), w, l.pos[1]);
                }
            }
        }
    }

    pub fn up(&mut self, id: u64) {
        let mut cue = None;
        if let Some(f) = self.furo.iter_mut().find(|f| f.finger == Some(id)) {
            f.finger = None;
            if let Some(l) = &mut f.lantern {
                let held = matches!(l.stage, Stage::Held { .. });
                let rising = !held || l.pull(self.on[sky::WEIGHT]) > 0.0;
                l.let_go();
                cue = Some((f.at[0], rising));
            }
        }
        if let Some((x, rising)) = cue {
            let pan = self.pan(x);
            // too soon, it sags back: its flight says so (Furo::fly), once
            if rising {
                self.cues.push(Cue::Rises { pan, finger: true });
            }
        }
    }

    /// The air's wind strength now (a slow swell and ease).
    pub fn gust(&self) -> f32 {
        self.gust
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let t = self.t;
        self.gust = 1.0 + 0.25 * (t * 0.11).sin() + 0.12 * (t * 0.37 + 1.0).sin();
        for i in 0..HANDS {
            self.step_one(i, dt);
        }
        self.make_room(dt);
        self.moon_cloth(dt);
    }

    /// The moon's projectionist lowers the cloth part way while a near lantern crosses the moon, so the moon
    /// doesn't show through the lantern's paper (the two lamps' light would add on the screen).
    fn moon_cloth(&mut self, dt: f32) {
        let (w, h) = (self.size_pt[0], self.size_pt[1]);
        let (mx, my, mr) = (w * 0.27, h * 0.12, w * 0.13 * 0.8);
        let aspect = CELL[0] as f32 / CELL[1] as f32;
        let mut cover: f32 = 0.0;
        for f in &self.furo {
            if f.lantern.is_none() || f.lid > 0.9 {
                continue;
            }
            // the lantern's body on the screen, as a box
            let (hw, hh) = (f.size * 0.5 * aspect * 0.75, f.size * BODY_V * 0.5);
            let cy = f.at[1] + f.size * (RING_V - 0.5) - hh;
            let ox = ((mx + mr).min(f.at[0] + hw) - (mx - mr).max(f.at[0] - hw)).max(0.0);
            let oy = ((my + mr).min(cy + hh) - (my - mr).max(cy - hh)).max(0.0);
            cover = cover.max(ox * oy / (4.0 * mr * mr) * (1.0 - f.lid));
        }
        let want = (cover * 2.5).min(0.8);
        self.moon_lid += (want - self.moon_lid) * (1.0 - (-dt / 0.3).exp());
    }

    /// While a finger holds a lantern, the crowd's held lanterns near it are carried aside, so the finger's is
    /// alone in front.
    fn make_room(&mut self, dt: f32) {
        let Some(mine) = self.furo.iter().find_map(|f| {
            let l = f.lantern.as_ref()?;
            matches!(l.stage, Stage::Held { by_finger: true }).then(|| l.pos[0].atan2(l.pos[1]))
        }) else {
            return;
        };
        for f in &mut self.furo {
            let Some(l) = &mut f.lantern else { continue };
            if !matches!(l.stage, Stage::Held { by_finger: false }) {
                continue;
            }
            let b = l.pos[0].atan2(l.pos[1]);
            let gap = b - mine;
            if gap.abs() < 0.42 {
                // walked aside at a brisk step, toward the side with more room
                let side = if gap.abs() < 1e-3 {
                    -mine.signum()
                } else {
                    gap.signum()
                };
                let edge = (HALF_BEARING * 0.74).tan() * l.pos[1];
                l.pos[0] = (l.pos[0] + side * 2.2 * dt).clamp(-edge, edge);
            }
        }
    }

    fn step_one(&mut self, i: usize, dt: f32) {
        let now = Now {
            size: self.size_pt,
            t: self.t,
            on: self.on,
            gust: self.gust,
            dt,
        };
        let mut cues = Vec::new();
        let f = &mut self.furo[i];
        let mut light = false;
        if f.lantern.is_some() {
            f.follow(&now, &mut self.rng, &mut cues);
        } else if f.finger.is_none() {
            f.idle -= dt;
            light = f.idle <= 0.0;
        }
        f.push_slide(&now, &mut cues);
        let k = (dt * f.lid_speed).min(1.0);
        f.lid += (f.lid_to - f.lid).clamp(-k, k);
        self.cues.extend(cues);
        if light {
            self.crowd_lights(i);
        }
    }

    /// The crowd lights the next lantern for projectionist `i`: two held at most at once, and where there is room.
    fn crowd_lights(&mut self, i: usize) {
        let y = self.rng.range(FIELD[0], FIELD[1]);
        let near = |l: &&Lantern| match l.stage {
            Stage::Held { .. } => true,
            // one just let go is still low and near: a new one would rise through it
            Stage::Free | Stage::Burning => l.pos[2] < 25.0,
            Stage::Gone => false,
        };
        let held = self
            .furo
            .iter()
            .filter_map(|f| f.lantern.as_ref())
            .filter(|l| matches!(l.stage, Stage::Held { .. }))
            .count();
        let taken: Vec<f32> = self
            .furo
            .iter()
            .filter_map(|f| f.lantern.as_ref())
            .filter(near)
            .map(|l| l.pos[0].atan2(l.pos[1]))
            .collect();
        if held >= 2 {
            self.furo[i].idle = 0.5;
            return;
        }
        let mut best = (0.0, f32::MIN);
        for _ in 0..8 {
            let b = self.rng.range(-0.5, 0.5);
            let room = taken.iter().map(|h| (h - b).abs()).fold(1.0, f32::min);
            if room > best.1 {
                best = (b, room);
            }
        }
        if best.1 < 0.26 {
            // no room yet: wait for the low ones to climb clear
            self.furo[i].idle = 0.6;
            return;
        }
        let x = best.0.tan() * y;
        self.light(i, x, y, None);
    }

    /// Whether any lantern is in a finger's hands (for the sound's holding tremolo): its fill and heat.
    pub fn held(&self) -> Option<(f32, f32, f32)> {
        self.furo.iter().find_map(|f| {
            let l = f.lantern.as_ref()?;
            if let Stage::Held { by_finger: true } = l.stage {
                let need = l.needs();
                let t_out = sky::air(l.pos[2]).0;
                let heat = ((l.inside - t_out) / (need - t_out).max(1.0)).clamp(0.0, 1.5);
                Some((heat, pan_of(f.at[0], self.size_pt), l.fill))
            } else {
                None
            }
        })
    }

    /// The highest lantern still lit (m), for the wind's sound.
    pub fn highest(&self) -> f32 {
        self.furo
            .iter()
            .filter_map(|f| f.lantern.as_ref())
            .filter(|l| l.stage == Stage::Free)
            .map(|l| l.pos[2])
            .fold(HELD_Z, f32::max)
    }

    /// For the plans: where the crowd stands on the screen.
    pub fn crowd_y(&self) -> f32 {
        self.size_pt[1] * CROWD_V
    }

    /// Panes on a slide (so the drawing knows where the strip ends).
    pub fn panes() -> usize {
        PANES
    }

    /// A pane's aspect (width over height).
    pub fn aspect() -> f32 {
        CELL[0] as f32 / CELL[1] as f32
    }

    pub fn seed_of(&self, i: usize) -> u32 {
        self.furo[i].seed
    }
}
