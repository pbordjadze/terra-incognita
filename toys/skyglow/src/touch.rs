//! A finger on the town: a tap switches the nearest square's lights on or off; a drag along the town sets
//! every square it passes as the first one went (a street darkened, or lit); a finger held still on a light
//! bares its fixtures, or shields them again. A finger on the sky reaches the square under it.

use crate::sound::Event;
use crate::Skyglow;
use toy_kit::{Ctx, Phase, PointerEvent};

/// A finger moved farther than this (points) is dragging; a square nearer than this to the finger is reached.
const SLOP: f32 = 10.0;
const REACH: f32 = 34.0;
const DEEP: f32 = 140.0;
/// A tap switches the squares this near (points) to the one it meant, too.
const BLOCKS: f32 = 44.0;
/// A finger held still this long (s) bares or shields.
const HOLD_S: f64 = 0.55;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Pending,
    Drag,
    Held,
}

struct Finger {
    id: u64,
    from: [f32; 2],
    at: [f32; 2],
    t0: f64,
    mode: Mode,
    /// what a drag sets each square to
    sets: bool,
}

/// A touch's answer on the glass, where a square was switched by hand: a ring (a tap) or a shade coming down
/// over a lamp, or lifting off it (a hold).
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: [f32; 2],
    pub t0: f64,
    pub shade: bool,
    /// only where a finger just went down: which square it reaches (a small ring tightening onto it)
    pub aim: bool,
    /// the square lit (or the shade closed) by it
    pub on: bool,
}

/// How long a mark shows (s).
pub const MARK_S: f64 = 1.1;

#[derive(Default)]
pub struct Touch {
    fingers: Vec<Finger>,
    pub marks: Vec<Mark>,
}

impl Touch {
    fn mark(&mut self, m: Mark) {
        self.marks.retain(|k| m.t0 - k.t0 < MARK_S);
        if self.marks.len() >= 16 {
            self.marks.remove(0);
        }
        self.marks.push(m);
    }
}

/// Each projector's place on the glass (its lamps' middle), for those the eye can see.
fn place(toy: &Skyglow, i: usize) -> Option<[f32; 2]> {
    let p = &toy.town.projectors[i];
    if p.lamps.is_empty() {
        return None;
    }
    let pt = toy.cam.to_pt(p.alt, p.az);
    let inside = pt[0] > -20.0
        && pt[0] < toy.cam.size[0] + 20.0
        && pt[1] > 0.0
        && pt[1] < toy.cam.size[1] + 20.0;
    inside.then_some(pt)
}

/// The nearest projector to `at` within `reach` points.
fn nearest(toy: &Skyglow, at: [f32; 2], reach: f32) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for i in 0..toy.town.projectors.len() {
        if let Some(p) = place(toy, i) {
            let d = (p[0] - at[0]).hypot(p[1] - at[1]);
            if d < reach && best.is_none_or(|b| d < b.0) {
                best = Some((d, i));
            }
        }
    }
    best.map(|b| b.1)
}

/// The square a touch means: the nearest within reach, or else, for a touch on the sky or the dark between
/// squares, the one under it along that line of sight (nearest across, then nearest down): a touch anywhere
/// answers in the town below it.
fn meant(toy: &Skyglow, at: [f32; 2]) -> Option<usize> {
    nearest(toy, at, REACH).or_else(|| {
        let mut best: Option<(f32, usize)> = None;
        for i in 0..toy.town.projectors.len() {
            if let Some(p) = place(toy, i) {
                let d = (p[0] - at[0]).abs() + 0.15 * (p[1] - at[1]).abs();
                if best.is_none_or(|b| d < b.0) {
                    best = Some((d, i));
                }
            }
        }
        best.map(|b| b.1)
    })
}

fn switch(toy: &mut Skyglow, i: usize, on: bool) {
    if set(toy, i, on) {
        heard(toy, i, on);
    }
}

/// Sets square `i` on or off without a sound; true if it changed.
fn set(toy: &mut Skyglow, i: usize, on: bool) -> bool {
    let p = &mut toy.town.projectors[i];
    let changed = p.on != on;
    p.on = on;
    changed
}

/// The relay's sound for square `i` switched.
fn heard(toy: &mut Skyglow, i: usize, on: bool) {
    let pan = toy.pan(toy.town.projectors[i].az);
    toy.sound.send(if on {
        Event::Start { pan }
    } else {
        Event::Stop { pan }
    });
}

pub fn pointer(toy: &mut Skyglow, ctx: &mut Ctx, e: PointerEvent) {
    let at = [e.x as f32, e.y as f32];
    match e.phase {
        Phase::Down => {
            toy.touch.fingers.retain(|f| f.id != e.id);
            // a finger whose lift never came is forgotten once there are more than a hand holds
            if toy.touch.fingers.len() >= 10 {
                toy.touch.fingers.remove(0);
            }
            let aimed = meant(toy, at);
            let sets = aimed.is_some_and(|i| !toy.town.projectors[i].on);
            // at once, the square the finger reaches (on the sky too: the one below it)
            if let Some(p) = aimed.and_then(|i| place(toy, i)) {
                let t0 = toy.t;
                toy.touch.mark(Mark {
                    at: p,
                    t0,
                    shade: false,
                    aim: true,
                    on: sets,
                });
            }
            toy.touch.fingers.push(Finger {
                id: e.id,
                from: at,
                at,
                t0: toy.t,
                mode: Mode::Pending,
                sets,
            });
            let pan = ((at[0] / toy.cam.size[0]) * 2.0 - 1.0).clamp(-1.0, 1.0);
            toy.sound.send(Event::Touch { pan });
        }
        Phase::Move => {
            let Some(k) = toy.touch.fingers.iter().position(|f| f.id == e.id) else {
                return;
            };
            let f = &mut toy.touch.fingers[k];
            f.at = at;
            let moved = (at[0] - f.from[0]).hypot(at[1] - f.from[1]);
            if f.mode == Mode::Pending && moved > SLOP {
                f.mode = Mode::Drag;
            }
            if f.mode == Mode::Drag {
                let sets = f.sets;
                drag(toy, ctx, at, sets);
            }
        }
        Phase::Up | Phase::Cancel => {
            let Some(k) = toy.touch.fingers.iter().position(|f| f.id == e.id) else {
                return;
            };
            let f = toy.touch.fingers.swap_remove(k);
            if f.mode == Mode::Pending && e.phase == Phase::Up {
                if let Some(i) = meant(toy, f.from) {
                    let on = !toy.town.projectors[i].on;
                    switch(toy, i, on);
                    if let Some(at) = place(toy, i) {
                        // and its neighbourhood: a tap puts out (or lights) a few blocks, enough for
                        // the sky over them to answer
                        for j in 0..toy.town.projectors.len() {
                            if place(toy, j)
                                .is_some_and(|q| (q[0] - at[0]).hypot(q[1] - at[1]) < BLOCKS)
                            {
                                set(toy, j, on); // heard once, as the one it meant
                            }
                        }
                        let t0 = toy.t;
                        toy.touch.mark(Mark {
                            at,
                            t0,
                            shade: false,
                            aim: false,
                            on,
                        });
                    }
                    ctx.haptic();
                }
            }
        }
    }
}

/// A dragging finger at `at` sets every square within reach across, at any distance along that line of sight
/// (the near ones below the glass's edge too): a swipe along the town sweeps the streets from the eye out.
fn drag(toy: &mut Skyglow, ctx: &mut Ctx, at: [f32; 2], sets: bool) {
    let mut any = false;
    for i in 0..toy.town.projectors.len() {
        let p = &toy.town.projectors[i];
        if p.lamps.is_empty() || p.on == sets {
            continue;
        }
        let pt = toy.cam.to_pt(p.alt, p.az);
        // a finger at the glass's edge reaches the squares beyond it too, so a swipe across puts out the town
        let w = toy.cam.size[0];
        let across = (pt[0] - at[0]).abs() < REACH * 0.8
            || (at[0] < REACH && pt[0] < at[0])
            || (at[0] > w - REACH && pt[0] > at[0]);
        if across && pt[1] > toy.cam.horizon - DEEP {
            switch(toy, i, sets);
            any = true;
        }
    }
    if any {
        ctx.haptic();
    }
}

/// A finger held still long enough bares the nearest square's fixtures, or shields them.
pub fn hold(toy: &mut Skyglow, ctx: &mut Ctx) {
    let t = toy.t;
    let mut held = Vec::new();
    for f in &mut toy.touch.fingers {
        if f.mode == Mode::Pending && t - f.t0 >= HOLD_S {
            f.mode = Mode::Held;
            held.push(f.from);
        }
    }
    for at in held {
        if let Some(i) = meant(toy, at) {
            let p = &mut toy.town.projectors[i];
            p.shield = !p.shield;
            p.on = true;
            let shield = p.shield;
            if let Some(at) = place(toy, i) {
                let t0 = toy.t;
                toy.touch.mark(Mark {
                    at,
                    t0,
                    shade: true,
                    aim: false,
                    on: shield,
                });
            }
            let pan = toy.pan(toy.town.projectors[i].az);
            toy.sound.send(Event::Mask { pan, on: shield });
            ctx.feel(toy_kit::Haptic::Thud);
        }
    }
}

/// The squares a plan may name: the old unshielded ones (`bare0`..), and the town's left, middle and right.
pub fn anchors(toy: &Skyglow) -> Vec<(String, [f64; 2])> {
    let mut out = Vec::new();
    let mut bare = 0;
    for (i, p) in toy.town.projectors.iter().enumerate() {
        if !p.shield {
            if let Some(pt) = place(toy, i) {
                out.push((format!("bare{bare}"), [pt[0] as f64, pt[1] as f64]));
                bare += 1;
            }
        }
    }
    let line = town_line(toy);
    let mid = [
        (line[0][0] + line[1][0]) * 0.5,
        (line[0][1] + line[1][1]) * 0.5,
    ];
    out.push(("town-left".into(), line[0]));
    out.push(("town-right".into(), line[1]));
    out.push(("town".into(), mid));
    for (name, x) in [("left", 0.2f32), ("middle", 0.5), ("right", 0.8)] {
        let at = [toy.cam.size[0] * x, toy.cam.size[1] * 0.78];
        if let Some(i) = nearest(toy, at, 400.0) {
            if let Some(pt) = place(toy, i) {
                out.push((name.into(), [pt[0] as f64, pt[1] as f64]));
            }
        }
    }
    out
}

/// A line along the town, left to right, through its lit squares (points): the demo's drag.
pub fn town_line(toy: &Skyglow) -> [[f64; 2]; 2] {
    let w = toy.cam.size[0];
    let mut ys = Vec::new();
    for i in 0..toy.town.projectors.len() {
        if let Some(p) = place(toy, i) {
            if p[0] > w * 0.1 && p[0] < w * 0.9 {
                ys.push(p[1]);
            }
        }
    }
    ys.sort_by(f32::total_cmp);
    let y = ys
        .get(ys.len() / 2)
        .copied()
        .unwrap_or(toy.cam.horizon + 40.0) as f64;
    [[w as f64 * 0.03, y], [w as f64 * 0.97, y]]
}
