//! The herd's rules, each animal by itself (no one steers the herd as a whole):
//!
//! - **Follow the lead.** Each reindeer heads for the nearest one that is nearer the lead than it is: so
//!   a herd strings out into files behind its leader, as the herders' own words and every film of a swim
//!   show ("the reindeer form themselves into a single file", AFP, 2023). The lead is one animal caught
//!   first and roped behind the boat (NRK, 2009).
//! - **Keep together.** Each keeps near its neighbours and not on top of them: toward the middle of those
//!   round it, away from any too close (Hamilton's selfish herd, 1971).
//! - **Wait at the water's edge.** At the water's edge a reindeer stops unless the one it follows is already
//!   swimming close in front, or the lead is near, or a herder presses it; a herd whose lead has gone too
//!   far ahead stands at the edge and then turns back (NRK, 2017: startled, "the whole herd could turn back").
//! - **Swim and drift.** In the water each swims at about 1 m/s and the current carries it; a reindeer
//!   startled close by a fast boat swims in circles for a while and loses its way (Nicholas Tyler, NRK,
//!   2017), and the bell rung from the boat turns the herd's heads back to it (AFP, 2023).

use crate::water::{Water, SWIM, TROT, WALK};

/// Where an animal is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// on the mainland, waiting or walking to the water
    Land,
    /// swimming
    Water,
    /// landed on Kvaløya off the beach: walking back along the shore to it
    Ashore,
    /// on the landing, gone up to the pasture
    Home,
}

#[derive(Clone, Copy, Debug)]
pub struct Deer {
    pub p: [f64; 2],
    /// the way it faces (radians in the world, 0 = +x, π/2 = across toward Kvaløya)
    pub face: f64,
    /// its own speed through the water or over the ground (m/s), for the drawing and the sound
    pub speed: f64,
    pub at: At,
    /// how far through a stride (for the legs and the clicks)
    pub gait: f64,
    /// seconds left swimming in circles, and which way they turn
    pub circling: f64,
    pub turn: f64,
    /// how ready it is to go in at the edge (enters at 1)
    pub will: f64,
    /// seconds stood at the edge
    pub balked: f64,
    /// landed off the beach (swept past the landing)
    pub swept: bool,
    /// its size against the herd's (does vary; this year's calves are not yet born)
    pub size: f64,
    /// where it goes on the pasture once home
    pub spot: [f64; 2],
    /// seconds left heeding the bell: it swims for the boat
    pub heed: f64,
}

impl Deer {
    pub fn new(p: [f64; 2], size: f64) -> Deer {
        Deer {
            p,
            face: std::f64::consts::FRAC_PI_2,
            heed: 0.0,
            speed: 0.0,
            at: At::Land,
            gait: 0.0,
            circling: 0.0,
            turn: 1.0,
            will: 0.0,
            balked: 0.0,
            swept: false,
            size,
            spot: p,
        }
    }
}

/// Which of the rules are on (the switches).
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub follow: bool,
    pub together: bool,
    pub balk: bool,
}

/// What a step heard, for the sound.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    /// animals that went into the water this step
    pub splashes: u32,
    /// animals that climbed out
    pub landings: u32,
    /// animals that began to circle
    pub startled: u32,
}

/// The pull an animal at the edge feels to go in (per second).
pub struct Pull {
    /// the boat's (and the lead's) place
    pub lead: [f64; 2],
    pub boat: [f64; 2],
    /// the bell rang this recently (s), or long ago
    pub bell: f64,
    /// how nervous this herd is (0..1)
    pub nervous: f64,
    /// how many of this animal's neighbours are already swimming close by (each one that goes in
    /// draws the next: they go in together)
    pub wet: f64,
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn len(a: [f64; 2]) -> f64 {
    a[0].hypot(a[1])
}

fn unit(a: [f64; 2]) -> [f64; 2] {
    let l = len(a);
    if l < 1e-9 {
        [0.0, 0.0]
    } else {
        [a[0] / l, a[1] / l]
    }
}

/// Spacing: the drawn reindeer are larger than life against the sound (a sketch's figures), and they
/// keep the room their drawings need.
pub const ROOM: f64 = 18.0;
/// How far an animal looks for one to follow, and for neighbours.
const SEE: f64 = 80.0;

/// What one animal sees of the others: the nearest one nearer the lead (to follow), the middle of
/// those in sight and how many, and the push away from any too close.
struct Seen {
    follow: Option<([f64; 2], f64)>,
    mid: [f64; 2],
    n: f64,
    away: [f64; 2],
}

fn look(herd: &[Deer], i: usize, lead: [f64; 2]) -> Seen {
    let me = herd[i];
    let mine = len(sub(me.p, lead));
    let mut s = Seen {
        follow: None,
        mid: [0.0, 0.0],
        n: 0.0,
        away: [0.0, 0.0],
    };
    for (j, o) in herd.iter().enumerate() {
        if j == i || o.at == At::Home {
            continue;
        }
        let d = sub(o.p, me.p);
        let dist = len(d);
        // in the water, only those swimming count as neighbours, and on land only those on land
        if dist > SEE || ((o.at == At::Water) != (me.at == At::Water) && dist > ROOM * 1.6) {
            continue;
        }
        if len(sub(o.p, lead)) < mine - 3.0 && s.follow.is_none_or(|(_, f)| dist < f) {
            s.follow = Some((o.p, dist));
        }
        s.mid = [s.mid[0] + o.p[0], s.mid[1] + o.p[1]];
        s.n += 1.0;
        if dist < ROOM {
            let k = (ROOM - dist) / ROOM;
            let u = unit(d);
            s.away = [s.away[0] - u[0] * k, s.away[1] - u[1] * k];
        }
    }
    s
}

/// The way animal `i` wants to go by the rules, from the others (a unit vector, or zero); `gate` is
/// where the herd has been going into the water.
pub fn wanted(herd: &[Deer], i: usize, lead: [f64; 2], gate: [f64; 2], rules: Rules) -> [f64; 2] {
    let me = herd[i];
    let mine = len(sub(me.p, lead));
    let Seen {
        follow,
        mid,
        n,
        away,
    } = look(herd, i, lead);
    let mut want = [0.0, 0.0];
    if rules.follow {
        let to = match follow {
            Some((p, d)) if d > ROOM * 0.8 => unit(sub(p, me.p)),
            Some(_) => [0.0, 0.0],
            // on land with no one ahead in sight: to where the others went in
            None if me.at == At::Land => unit(sub(gate, me.p)),
            None if mine < 260.0 => unit(sub(lead, me.p)),
            None => [0.0, 0.0],
        };
        want = [to[0], to[1]];
        if me.at == At::Land {
            // on the shore the herd moves as a mass more than a file, the way it is going: to the water
            // where the others went in
            let g = unit(sub(gate, me.p));
            want = [0.6 * want[0] + 0.5 * g[0], 0.6 * want[1] + 0.5 * g[1] + 0.3];
        }
    }
    if rules.together {
        if n > 0.0 {
            let c = unit(sub([mid[0] / n, mid[1] / n], me.p));
            want = [want[0] + 0.35 * c[0], want[1] + 0.35 * c[1]];
        }
        want = [want[0] + 1.4 * away[0], want[1] + 1.4 * away[1]];
    }
    want
}

/// Turns `face` toward `to` at most `rate` radians.
pub fn steer(face: f64, to: f64, rate: f64) -> f64 {
    let mut d = (to - face).rem_euclid(std::f64::consts::TAU);
    if d > std::f64::consts::PI {
        d -= std::f64::consts::TAU;
    }
    face + d.clamp(-rate, rate)
}

/// One animal on the mainland for `dt`: it walks where the rules want (pushed by the herders), and at
/// the edge it goes in or balks. Returns whether it went in.
pub fn on_land(
    d: &mut Deer,
    want: [f64; 2],
    water: &Water,
    pull: &Pull,
    herders: &[[f64; 2]],
    rules: Rules,
    dt: f64,
) -> bool {
    // the herders behind press it on
    let mut push = [0.0, 0.0];
    for h in herders {
        let v = sub(d.p, *h);
        let dist = len(v);
        if dist < 46.0 {
            let u = unit(v);
            let k = (46.0 - dist) / 46.0;
            push = [push[0] + u[0] * k * 1.6, push[1] + u[1] * k * 1.6];
        }
    }
    let go = [want[0] + push[0], want[1] + push[1]];
    let speed = if len(push) > 0.3 { TROT } else { WALK } * len(go).min(1.0);
    let mut step = [unit(go)[0] * speed * dt, unit(go)[1] * speed * dt];
    let edge = water.near(d.p[0] + step[0]) - 1.5;
    if d.p[1] + step[1] > edge {
        // at the water: in, or not yet
        let lead_near = len(sub(pull.lead, d.p)) < 90.0;
        let bell = if pull.bell < 3.0 { 0.8 } else { 0.0 };
        let pressed = if len(push) > 0.25 { 0.5 } else { 0.0 };
        let ahead = if want[1] > 0.4 { 0.9 } else { 0.0 };
        let together = (pull.wet * 0.45).min(1.8);
        let gain = f64::from(u8::from(lead_near)) * 0.9 + bell + pressed + ahead + together;
        d.will += dt * gain * (1.8 - pull.nervous);
        if !rules.balk || d.will >= 1.0 {
            d.at = At::Water;
            d.p[1] = d.p[1].max(edge + 2.0);
            d.balked = 0.0;
            return true;
        }
        d.balked += dt;
        d.will = (d.will - dt * 0.05).max(0.0);
        // it stops at the edge and turns along it
        step = [step[0] * 0.3, (edge - d.p[1]).min(0.0)];
    } else {
        d.balked = (d.balked - dt).max(0.0);
    }
    d.p = [d.p[0] + step[0], d.p[1] + step[1]];
    d.speed = len(step) / dt.max(1e-6);
    if d.speed > 0.5 {
        d.face = steer(d.face, step[1].atan2(step[0]), 6.0 * dt);
    }
    false
}

/// One animal milling on the mainland: trotting round the herd's middle, as a turned-back herd does.
pub fn mill(d: &mut Deer, centre: [f64; 2], dt: f64) {
    let r = sub(d.p, centre);
    let dist = len(r).max(1.0);
    let round = [-r[1] / dist * d.turn, r[0] / dist * d.turn];
    let inward = (dist - 34.0) / 34.0;
    let go = unit([
        round[0] - r[0] / dist * inward,
        round[1] - r[1] / dist * inward,
    ]);
    d.p = [d.p[0] + go[0] * TROT * dt, d.p[1] + go[1] * TROT * dt];
    d.speed = TROT;
    d.face = steer(d.face, go[1].atan2(go[0]), 5.0 * dt);
}

/// One animal swimming for `dt`, carried by the current and the wind; `lost` is how far it has
/// fallen from the herd (0 with it, 1 lost to it), and `hurry` how far it has fallen behind the one
/// it follows (it swims up to a third faster to close up).
pub fn swim(d: &mut Deer, want: [f64; 2], lost: f64, hurry: f64, drift: [f64; 2], dt: f64) {
    let speed = if d.circling > 0.0 {
        d.circling = (d.circling - dt).max(0.0);
        d.face += d.turn * 1.4 * dt;
        SWIM * 0.55
    } else {
        // always a pull to the land it can see ahead, Kvaløya: the further it is from the herd it
        // follows (`lost`, 0..1), the more it makes for the nearest shore instead
        let w = [
            want[0] * (1.0 - 0.7 * lost),
            want[1] * (1.0 - 0.7 * lost) + 0.3 + 0.9 * lost,
        ];
        if len(w) > 1e-6 {
            d.face = steer(d.face, w[1].atan2(w[0]), 2.2 * dt);
        }
        SWIM * len(w).clamp(0.35, 1.0) * (1.0 + 0.3 * hurry.clamp(0.0, 1.0))
    };
    d.p = [
        d.p[0] + (d.face.cos() * speed + drift[0]) * dt,
        d.p[1] + (d.face.sin() * speed + drift[1]) * dt,
    ];
    d.speed = speed;
}

/// One animal landed off the beach, walking back along Kvaløya's shore; at the beach it goes home.
pub fn walk_back(d: &mut Deer, water: &Water, dt: f64) {
    let way = (water.beach - d.p[0]).signum();
    let x = d.p[0] + way * WALK * dt;
    let y = water.far(x) + 7.0;
    d.face = steer(d.face, (y - d.p[1]).atan2(x - d.p[0]), 6.0 * dt);
    d.p = [x, y];
    d.speed = WALK;
    if water.on_beach(x) {
        d.at = At::Home;
    }
}

/// One animal home: it walks up to its spot on the pasture and grazes.
pub fn graze(d: &mut Deer, dt: f64) {
    let v = sub(d.spot, d.p);
    let dist = len(v);
    if dist > 1.0 {
        let s = (dist * 1.5).min(WALK);
        let u = unit(v);
        d.p = [d.p[0] + u[0] * s * dt, d.p[1] + u[1] * s * dt];
        d.speed = s;
        d.face = steer(d.face, v[1].atan2(v[0]), 4.0 * dt);
    } else {
        d.speed = 0.0;
    }
}
