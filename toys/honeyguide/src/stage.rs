//! Each frame on the set: where the camera tracks to, how the lamps stand (the sun's clay disc on its arc
//! through the day), what pieces go down in what order, and what the hunt's turns sound like.

use crate::figures::{self, Look, Perch};
use crate::hunt::{hole, wax_at, Phase, World, DAY, REACH};
use crate::nest::{self, NestLook};
use crate::pieces::{Lamp, Pieces};
use crate::play::{Ev, Play};
use crate::scene;
use crate::sound::{Hit, Sound};
use crate::view::{self, Cam, Pen, Shot, View};

/// The figures are built bigger than the set, so they read: the hunters by this much, the bird more.
pub const PUPPET: f64 = 1.65;
pub const BIRD: f64 = 2.3;

/// How dark it is: night before dawn and after dusk (0 day, 1 night).
pub fn night(w: &World) -> f64 {
    let u = w.hour() / DAY;
    let late = smooth((u - 0.95) / 0.05);
    let early = 1.0 - smooth(u / 0.025);
    late.max(early)
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The sun's disc on the sky board (pixels), rising on the left and setting on the right.
fn sun(v: &View, u: f64) -> [f64; 2] {
    let a = std::f64::consts::PI * u;
    [
        v.size[0] * (0.08 + 0.84 * u),
        v.horizon - v.size[1] * (0.02 + 0.36 * a.sin()),
    ]
}

/// Where the rig goes: a hunter's phone keeps the camera at a hunter's height, close on the hunters with
/// the bird up ahead; the bird's phone rides with the bird up in the canopy, the hunters' heads below.
pub fn frame_camera(cam: &mut Cam, play: &Play, aspect: f64, dt: f64) {
    let aspect = if aspect.is_finite() {
        aspect.clamp(0.4, 3.0)
    } else {
        2.0
    };
    let shot = if play.role == crate::play::Role::Bird {
        bird_shot(play, aspect)
    } else {
        hunter_shot(play, aspect)
    };
    cam.aim(shot, dt);
}

fn hunter_shot(play: &Play, aspect: f64) -> Shot {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut add = |x: f64| {
        if x.is_finite() {
            lo = lo.min(x);
            hi = hi.max(x);
        }
    };
    add(play.me.x);
    for f in &play.friends {
        if let (Some(h), None) = (f.hunter, f.went) {
            add(h.x);
        }
    }
    let w = &play.world;
    let (b, _) = play.bird();
    let lead = play.lead();
    let mut high = None;
    if b.here {
        let (at, _) = b.pos(w.clock);
        if (at[0] - lead).abs() < 7.0 {
            add(at[0]);
            high = Some(at[1]);
        }
    }
    if matches!(w.phase, Phase::Found | Phase::Feast) {
        add(w.nest_x());
    }
    // a friend's bird just gone: its colours falling are kept in the frame
    if let Some(th) = play.thread.filter(|th| play.t - th.t < 4.0) {
        add(th.at[0]);
    }
    let near = if w.phase == Phase::Feast { 4.4 } else { 5.2 };
    let width = (hi - lo + 3.0).clamp(near, 7.6);
    // raised only as far as keeps a bird perched high in the frame
    let lift = high.map_or(0.0, |y| {
        view::lift_for(y + 0.6, 0.08, aspect, width).clamp(0.0, 1.2)
    });
    // your own hunter is always in the frame, a little room either side
    let me = play.me.x;
    let cx = (0.5 * (lo + hi) + 0.5).clamp(me - 0.5 * width + 0.9, me + 0.5 * width - 1.4);
    Shot { cx, w: width, lift }
}

fn bird_shot(play: &Play, aspect: f64) -> Shot {
    let w = &play.world;
    let (at, _) = play.my_bird.pos(w.clock);
    let lead = play.lead();
    let mut lo = at[0] - 1.2;
    let mut hi = at[0] + 3.2;
    if lead.is_finite() && lead > at[0] - 8.0 {
        lo = lo.min(lead - 0.4);
        hi = hi.max(lead);
    }
    if matches!(w.phase, Phase::Found | Phase::Feast) {
        lo = lo.min(w.nest_x() - 0.6);
        hi = hi.max(w.nest_x() + 0.6);
    }
    let near = if w.phase == Phase::Feast { 4.8 } else { 5.2 };
    let width = (hi - lo + 0.6).clamp(near, 7.8);
    let cx = (0.5 * (lo + hi)).clamp(at[0] + 3.4 - 0.5 * width, at[0] - 1.4 + 0.5 * width);
    // up among the leaves: the floor below the frame's foot, the hunters' heads and shoulders at it
    let tall = view::tall(aspect, width);
    let lift = view::lift_for(at[1], 0.38, aspect, width).clamp(0.16 * tall, 0.37 * tall);
    Shot { cx, w: width, lift }
}

/// Whether the camera should take every frame (24 a second): something moving fast.
pub fn action(play: &Play) -> bool {
    let w = &play.world;
    let (b, _) = play.bird();
    let chop = play.t - play.my_anim.chop_t < 0.6
        || play.friends.iter().any(|f| play.t - f.anim.chop_t < 0.6);
    (b.here && b.flying(w.clock))
        || chop
        || (w.phase == Phase::Feast && w.clock - w.since < 2.5)
        || w.stinging()
}

pub fn lamp(play: &Play, v: &View) -> Lamp {
    let w = &play.world;
    let u = w.hour() / DAY;
    let s = sun(v, u);
    let d = [s[0] - v.size[0] * 0.5, s[1] - v.size[1] * 0.62];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
    let warm = smooth((u - 0.86) / 0.09).max(1.0 - smooth(u / 0.07));
    let dark = night(w) as f32;
    let warm = warm as f32;
    let key = [
        (0.78 + 0.18 * warm) * (1.0 - 0.7 * dark),
        (0.74 - 0.12 * warm) * (1.0 - 0.68 * dark),
        (0.66 - 0.28 * warm) * (1.0 - 0.45 * dark),
        1.0,
    ];
    let fill = [
        0.42 - 0.24 * dark,
        0.42 - 0.22 * dark,
        0.46 - 0.12 * dark,
        1.0,
    ];
    Lamp {
        size: [v.size[0] as f32, v.size[1] as f32],
        dir: [(d[0] / len) as f32, (d[1] / len) as f32],
        key,
        fill,
        p: [0.0, v.ppp as f32, 0.25, 0.0],
    }
}

fn nest_look(play: &Play) -> NestLook {
    let w = &play.world;
    let h = hole(w.seed, w.nest);
    let mut chop_t: f64 = -100.0;
    let mut bundle = None;
    let mut each = |x: f64, smoking: bool, ct: f64| {
        if (x - h[0]).abs() < REACH + 1.0 {
            chop_t = chop_t.max(ct);
            if smoking && w.phase == Phase::Found {
                let side = if x < h[0] { -1.0 } else { 1.0 };
                bundle = Some([h[0] + side * 0.32, h[1] - 0.22]);
            }
        }
    };
    if play.role == crate::play::Role::Hunter {
        each(play.me.x, play.me.smoking, play.my_anim.chop_t);
    }
    for f in &play.friends {
        if let (Some(hn), None) = (f.hunter, f.went) {
            each(hn.x, hn.smoking, f.anim.chop_t);
        }
    }
    NestLook {
        hole: h,
        wax: wax_at(w.seed, w.nest),
        known: w.nest_known(),
        smoke: w.smoke,
        cut: w.chops as f64 / crate::hunt::CHOPS as f64,
        open: (w.phase == Phase::Feast).then_some(w.clock - w.since),
        angry: w.stinging(),
        bundle,
        chop_t,
        t: play.t,
        clock: w.clock,
    }
}

/// Every piece of the frame, back to front.
pub fn build(out: &mut Pieces, play: &Play, v: &View, frame: u32, still: bool) {
    let w = &play.world;
    let u = w.hour() / DAY;
    let mut pen = Pen::new(out, *v, frame);
    pen.fade = (night(w) * 0.55) as f32;
    pen.blur = 5.0;
    scene::sky(&mut pen, sun(v, u), w.clock);
    pen.blur = 4.5;
    scene::mountain(&mut pen);
    let haze = [0.74, 0.76, 0.72, 1.0];
    pen.blur = 3.2;
    scene::far_trees(&mut pen, 0.42, w.seed ^ 0x0f0f, haze);
    pen.blur = 2.6;
    scene::tufts(&mut pen, w.seed, 0.5, 0.9, 0.7);
    pen.blur = 1.8;
    scene::far_trees(&mut pen, 0.66, w.seed ^ 0x3c3c, [0.6, 0.62, 0.54, 1.0]);
    pen.blur = 1.0;
    scene::tufts(&mut pen, w.seed, 0.8, 0.8, 0.8);
    pen.blur = 0.0;
    let lamp = lamp(play, v);
    let lean = (-lamp.dir[0] as f64 / (-lamp.dir[1] as f64).max(0.35)).clamp(-2.5, 2.5);
    scene::floor_shade(&mut pen, w.seed, lean * 1.5, 0.22 * (1.0 - night(w) as f32));
    scene::litter(&mut pen, w.seed);
    let off = [
        -lamp.dir[0] as f64 * 16.0 * v.ppp,
        -lamp.dir[1] as f64 * 16.0 * v.ppp,
    ];
    let look = nest_look(play);
    pen.shadow = Some((off, 0.2 * (1.0 - night(w) as f32), 7.0));
    let known = look.known || look.open.is_some();
    scene::trees(&mut pen, w.seed, |pen, t| {
        if t.i == w.nest && known {
            let keep = pen.shadow.take();
            nest::hole(pen, &look);
            pen.shadow = keep;
        }
    });
    pen.shadow = None;
    nest::comb(&mut pen, &look);
    nest::chips(&mut pen, &look);
    pen.boil = if still { 0.0 } else { 0.55 };
    pen.shadow = Some((
        [off[0] * 0.5, off[1] * 0.5],
        0.16 * (1.0 - night(w) as f32),
        4.0,
    ));
    hunters(&mut pen, play, &look);
    bird(&mut pen, play);
    pen.shadow = None;
    nest::bees(&mut pen, &look);
    nest::smoke(&mut pen, &look);
    if let Some(th) = play.thread {
        let age = play.t - th.t;
        if age < crate::marks::THREAD {
            crate::marks::thread(&mut pen, th.at, age, th.seat);
        }
    }
    pen.boil = 0.0;
    pen.blur = 2.5;
    scene::grass(&mut pen, w.seed);
}

fn hunters(pen: &mut Pen, play: &Play, look: &NestLook) {
    let w = &play.world;
    let (b, _) = play.bird();
    let bx = b.pos(w.clock).0[0];
    let mut lead = u8::MAX;
    if play.role == crate::play::Role::Hunter {
        lead = play.seat;
    }
    for f in &play.friends {
        if f.hunter.is_some() && f.went.is_none() {
            lead = lead.min(f.seat);
        }
    }
    let one = |pen: &mut Pen, h: &crate::hunt::Hunter, anim, (seat, pot): (u8, bool), fade: f32| {
        let at_nest = look.known && (h.x - look.hole[0]).abs() < REACH + 1.0;
        let face = if at_nest && !h.walking() {
            (look.hole[0] - h.x).signum()
        } else {
            figures::facing(h, bx)
        };
        let smoke_to = if h.smoking { look.bundle } else { None };
        let comb = look.open.filter(|age| *age < 2.6 && at_nest);
        let l = Look {
            h,
            anim,
            seat,
            fade,
            combs: pot.then_some(w.combs),
            smoke_to,
            comb,
            face,
            t: play.t,
        };
        pen.scale = PUPPET;
        pen.anchor = [h.x, 0.0];
        figures::hunter(pen, &l);
        crate::marks::call_mark(pen, h, anim, seat, face, play.t);
        pen.scale = 1.0;
        if fade > 0.99 {
            crate::marks::peg(pen, anim, seat, play.t);
        }
    };
    for f in &play.friends {
        if let Some(h) = f.hunter {
            let fade = match f.went {
                Some(g) => (1.0 - (play.t - g) / crate::play::GOING).clamp(0.0, 1.0) as f32,
                None => ((play.t - f.came) / 0.4).clamp(0.0, 1.0) as f32,
            };
            if fade > 0.01 {
                one(pen, &h, &f.anim, (f.seat, f.seat == lead), fade);
            }
        }
    }
    if play.role == crate::play::Role::Hunter {
        one(
            pen,
            &play.me,
            &play.my_anim,
            (play.colour, play.seat == lead),
            1.0,
        );
    }
}

fn bird(pen: &mut Pen, play: &Play) {
    let w = &play.world;
    let (b, seat) = play.bird();
    if !b.here && !b.flying(w.clock) {
        return;
    }
    let (at, _) = b.pos(w.clock);
    let lead = play.lead();
    let look = if w.phase == Phase::Feast {
        // at the wax it faces the comb laid out ahead of it
        1.0
    } else if lead < at[0] {
        -1.0
    } else {
        1.0
    };
    let eating = w.phase == Phase::Feast && w.clock - w.since > 1.4 && !b.flying(w.clock);
    let p = Perch {
        b: &b,
        anim: &play.bird_anim,
        clock: w.clock,
        t: play.t,
        look,
        seat,
        eating,
    };
    pen.scale = BIRD;
    pen.anchor = at;
    figures::bird(pen, &p);
    pen.scale = 1.0;
}

/// A seat's voice: each hunter a little higher or lower than the next.
fn voice_hz(seat: u8) -> f32 {
    [118.0, 132.0, 104.0, 146.0, 96.0, 124.0, 110.0, 138.0][(seat as usize) % 8]
}

/// What the hunt's turns sound like, and what the sound is told every frame.
pub fn voice(play: &Play, sound: &Sound, v: &View, cam: &Cam) {
    let pan_of = |x: f64| ((x - cam.cx) / (cam.w * 0.5)).clamp(-1.0, 1.0) as f32 * 0.8;
    for e in &play.evs {
        sound.hit(hit_of(e, &pan_of));
    }
    let w = &play.world;
    let ears = &sound.ears;
    let known = w.nest_known() && w.phase != Phase::Feast;
    let near = ((w.nest_x() - cam.cx).abs() / cam.w).min(2.0);
    let bees = if known || w.stinging() {
        (1.0 - 0.6 * w.smoke) * (1.0 - 0.4 * near)
    } else {
        0.0
    };
    ears.bees.set(if w.stinging() { 1.4 } else { bees as f32 });
    ears.bees_pan.set(pan_of(w.nest_x()));
    ears.angry.set(if w.stinging() { 1.0 } else { 0.0 });
    let smoking = play.me.smoking
        || play
            .friends
            .iter()
            .any(|f| f.hunter.is_some_and(|h| h.smoking));
    ears.fire.set(if smoking { 1.0 } else { 0.0 });
    let mut walking = 0.0;
    if play.role == crate::play::Role::Hunter && play.me.walking() {
        walking += 1.0;
    }
    walking += play
        .friends
        .iter()
        .filter(|f| f.hunter.is_some_and(|h| h.walking()))
        .count() as f32;
    ears.steps.set(walking);
    // the feast: a few smoked bees still about the opened nest, and the bird at the wax
    if w.phase == Phase::Feast {
        ears.bees.set((0.3 * (1.0 - 0.4 * near)) as f32);
        let (b, _) = play.bird();
        let eating = w.clock - w.since > 1.4 && !b.flying(w.clock);
        ears.feast.set(if eating { 1.0 } else { 0.0 });
        ears.feast_pan.set(pan_of(b.pos(w.clock).0[0]));
    } else {
        ears.feast.set(0.0);
    }
    let u = w.hour() / DAY;
    ears.dusk.set(smooth((u - 0.9) / 0.05) as f32);
    ears.night.set(night(w) as f32);
    let _ = v;
}

/// The sound of one of the hunt's turns.
fn hit_of(e: &Ev, pan_of: &dyn Fn(f64) -> f32) -> Hit {
    match *e {
        Ev::Call { seat, x, .. } => Hit::Call {
            hz: voice_hz(seat),
            pan: pan_of(x),
        },
        Ev::Chat { at, friend } => Hit::Chat {
            pan: pan_of(at[0]),
            notes: 5,
            low: friend,
        },
        Ev::Chop { x, .. } => Hit::Chop { pan: pan_of(x) },
        Ev::Came { .. } => figure(&[0, 2, 4, 7, 9], 0.09, 0.7),
        Ev::Went { .. } => figure(&[9, 7, 4, 2, 0], 0.11, 0.6),
        Ev::BirdCame => figure(&[4, 5, 7], 0.14, 0.55),
        Ev::BirdLeft => figure(&[7, 5, 2], 0.16, 0.5),
        Ev::Found => figure(&[7, 9, 11, 9, 7], 0.13, 0.7),
        Ev::Feast => figure(&[7, 9, 11, 14, 11, 9, 11, 7], 0.17, 0.9),
        Ev::Angry => Hit::Chop { pan: 0.0 },
        Ev::Dawn => figure(&[0, 4, 7, 11], 0.2, 0.55),
    }
}

fn figure(steps: &[i8], gap: f32, vel: f32) -> Hit {
    let mut s = [-1i8; 8];
    for (i, x) in steps.iter().take(8).enumerate() {
        s[i] = *x;
    }
    Hit::Figure { steps: s, gap, vel }
}

/// Places a plan can touch by name (points, kept inside the frame): your hunter, a step ahead of him and
/// behind, the nest, its tree's foot, the bird, a step past it on the floor, and the next tree on (for the
/// bird: a place up in the canopy ahead of it).
pub fn anchors(play: &Play, v: &View) -> Vec<(String, [f64; 2])> {
    let w = &play.world;
    let pt = |p: [f64; 2]| {
        [
            p[0].clamp(v.size[0] * 0.04, v.size[0] * 0.96) / v.ppp,
            p[1].clamp(v.size[1] * 0.06, v.size[1] * 0.96) / v.ppp,
        ]
    };
    let floor = v.ground + 0.04 * (v.size[1] - v.ground).max(0.0);
    let on_floor = |x: f64| pt([v.at([x, 0.0], 1.0)[0], floor]);
    let mut a = vec![
        (
            "hunter".to_string(),
            pt(v.at([play.me.x, 0.9 * PUPPET], 1.0)),
        ),
        ("ahead".to_string(), on_floor(play.me.x + 4.0)),
        ("behind".to_string(), on_floor(play.me.x - 4.0)),
        ("nest".to_string(), pt(v.at(hole(w.seed, w.nest), 1.0))),
        ("tree".to_string(), on_floor(w.nest_x())),
    ];
    let (b, _) = play.bird();
    let (at, _) = b.pos(w.clock);
    a.push(("bird".to_string(), pt(v.at(at, 1.0))));
    a.push(("past".to_string(), on_floor(at[0] + 3.0)));
    let next = if play.role == crate::play::Role::Bird {
        pt(v.at([at[0] + 2.8, at[1]], 1.0))
    } else {
        on_floor(crate::hunt::tree_x(w.seed, b.tree + 1))
    };
    a.push(("next".to_string(), next));
    a
}

pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Bimbo's Books",
            "Ted Berenson, Klaybow Films, Cape Town, 1985 to 1987",
            "Sets and figures all of plasticine, moved by hand a frame at a time, the camera on rigs the studio built itself.",
        ).at(18.42, -33.92)
        .see(
            "Read the history of the studio",
            "https://wiredspace.wits.ac.za/items/442ddc08-d53f-4680-a41f-7f5caaadfb25",
        ),
        Exhibit::sound(
            "The Yamaha DX7",
            "Six-operator FM synthesizer, 1983",
            "The classic synthesizer of 1980s pop: six oscillators for each note, sixteen notes at once.",
        ).at(137.73, 34.71)
        .see(
            "Read how its chip works",
            "https://www.righto.com/2021/12/yamaha-dx7-chip-reverse-engineering.html",
        ),
        Exhibit::real(
            "Reciprocal signaling in honeyguide-human mutualism",
            "Claire Spottiswoode, Keith Begg and Colleen Begg, Science, 2016",
            "Played back in Niassa, the hunters' call raised the chance of being led by a honeyguide from 33% to 66%.",
        ).here()
        .see(
            "Read about the study",
            "https://www.cam.ac.uk/research/news/how-humans-and-wild-birds-collaborate-to-get-precious-resources-of-honey-and-wax",
        ),
        Exhibit::place(
            "The Niassa Reserve, Mozambique",
            "Over 42,000 square kilometres of Niassa and Cabo Delgado provinces",
            "Half of it miombo woodland. Yao honey-hunters still call the birds there.",
        )
        .see(
            "Read about the reserve",
            "https://en.wikipedia.org/wiki/Niassa_Reserve",
        ),
    ]
}
