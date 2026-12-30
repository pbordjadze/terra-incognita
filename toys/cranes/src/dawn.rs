//! The roost in the air: cranes gliding down at dusk, leaving at dawn in waves, and the coyote that comes
//! when they sleep on the sand instead of in the water.
//!
//! At dawn the roost goes up a part at a time: one crane lifts and those around it are pulled after it, so a
//! wave runs through a stretch of the river and the rest stand. The waves come every few seconds; the more
//! the roost has danced (`Roost::excite`), the more each takes and the sooner the next. One crane can start a
//! wave of its own (a person's, swiped up). The keeper's roost times the waves for everyone (`Roost::leads`);
//! the others launch one when the keeper says another has gone.

use crate::roost::{Act, Air, Ev, Roost, Scene, Who, BAR, DAWN_AT, OUT_AT};

/// The most cranes in the air at once (each drawn): a wave past it goes up, unseen, beyond the trees.
pub const FLIERS: usize = 420;

#[derive(Clone, Copy, Debug)]
pub struct Flier {
    /// across, height, out from the blind (m)
    pub p: [f32; 3],
    pub v: [f32; 3],
    /// the wingbeat's phase (cycles)
    pub beat: f32,
    pub age: f32,
    /// coming down at dusk (wings set, legs down) rather than going
    pub landing: bool,
    pub who: Who,
}

#[derive(Clone, Copy, Debug)]
pub struct Coyote {
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    /// its trot's phase (s)
    pub t: f32,
}

/// One step of everything in the air.
pub fn step(r: &mut Roost, dt: f32) {
    // the reader's crane, if it has gone up and will come round again: kept in sight
    let me = r
        .cranes
        .iter()
        .find(|c| c.who == Who::Me && c.air == Air::Gone && c.back_at >= 0.0)
        .map(|c| {
            let span = crate::takeoff::ME_BACK - crate::takeoff::RISE;
            (c.to, c.face, 1.0 - (c.back_at - r.t as f32) / span)
        });
    for f in &mut r.fliers {
        f.age += dt;
        if let (Who::Me, Some((home, face, u))) = (f.who, me) {
            crate::takeoff::steer(f, home, face, u, dt);
        }
        let hz = if f.landing { 0.0 } else { 2.6 + (f.v[1] * 0.2) };
        f.beat += hz * dt;
        for k in 0..3 {
            f.p[k] += f.v[k] * dt;
        }
        if f.landing {
            // a glide down that flattens as it comes in
            f.v[1] = (-0.4 - 0.12 * f.p[1]).max(-4.0);
        } else if f.who != Who::Me || me.is_none() {
            // climbing, then levelling once clear of the trees
            f.v[1] = if f.p[1] > 30.0 { f.v[1] * 0.99 } else { f.v[1] };
        }
    }
    r.fliers.retain(|f| {
        f.age < 30.0 && f.p[2] > 1.2 && f.p[1] < 120.0 && !(f.landing && f.p[1] <= 0.05)
    });
    if r.scene() == Scene::Dusk && r.fliers.len() < 120 && r.r.chance(dt * 9.0) {
        // the far roost coming down: small figures gliding in over the channels
        let z = r.r.range(45.0, 220.0);
        let x = r.r.s() * 0.33 * z;
        let who = Who::Wild;
        r.fliers.push(Flier {
            p: [x, r.r.range(18.0, 45.0), z],
            v: [r.r.s() * 2.0, -2.0, r.r.range(-2.0, 1.0)],
            beat: r.r.f(),
            age: 0.0,
            landing: true,
            who,
        });
    }
    waves(r);
    coyote(r, dt);
}

fn waves(r: &mut Roost) {
    if r.t < DAWN_AT {
        return;
    }
    if r.t >= OUT_AT - 2.0 {
        // the last of them, all together
        // (but the late few, still standing as the iris closes)
        let all: Vec<usize> = (0..r.cranes.len())
            .filter(|&i| r.cranes[i].grounded() && !late(r.cranes[i].seed))
            .collect();
        let mut n = all.len() as u32;
        for i in all {
            let wait = r.r.range(0.0, 0.8);
            crate::takeoff::rise(r, i, 1.0, wait);
        }
        for f in &mut r.far {
            if f.here {
                f.here = false;
                n += 1;
            }
        }
        if n > 0 {
            r.events.push(Ev::Wave { n, x: 0.0 });
        }
        return;
    }
    if r.leads && r.t >= r.next_wave {
        wave(r);
    }
}

/// One wave: a stretch of the river goes up.
pub fn wave(r: &mut Roost) {
    r.waves += 1;
    let e = r.excite;
    let gap = 6.0 - 3.5 * e + r.r.range(-1.0, 1.0);
    r.next_wave = r.t + gap.max(1.5) as f64;
    let centre = r.r.s() * 0.26;
    let width = 0.08 + 0.1 * e;
    let take = 0.25 + 0.45 * e;
    let mut n = 0;
    for i in 0..r.cranes.len() {
        let c = &r.cranes[i];
        if c.grounded()
            && c.who == Who::Wild
            && !late(c.seed)
            && ((c.x / c.z) - centre).abs() < width
            && r.r.chance(take)
        {
            // not all at once: one raises its wings and the others follow, "though there's no hurry"
            let wait = r.r.range(0.0, 1.2);
            crate::takeoff::rise(r, i, 1.0, wait);
            if r.r.chance(0.14) {
                // and now and then one circles back and comes down again
                r.cranes[i].back_at = r.t as f32 + wait + r.r.range(7.0, 12.0);
            }
            n += 1;
        }
    }
    let mut seen = 0;
    for k in 0..r.far.len() {
        let f = r.far[k];
        if f.here && ((f.x / f.z) - centre).abs() < width * 1.3 && r.r.chance(take * 0.6) {
            r.far[k].here = false;
            n += 1;
            if seen < 70 && r.fliers.len() < FLIERS {
                seen += 1;
                let v = [r.r.s() * 3.0, r.r.range(2.0, 3.6), r.r.range(-4.0, 3.0)];
                r.fliers.push(Flier {
                    p: [f.x, 0.5, f.z],
                    v,
                    beat: r.r.f(),
                    age: 0.0,
                    landing: false,
                    who: Who::Wild,
                });
            }
        }
    }
    r.events.push(Ev::Wave { n, x: centre });
}

/// Crane `i` goes up (`takeoff.rs`: a crouch, a run on the water, the first wingbeats, then a flier). `go`
/// scales how hard it climbs.
pub fn take_off(r: &mut Roost, i: usize, go: f32) {
    crate::takeoff::rise(r, i, go, 0.0);
}

/// A wave started by crane `i`: it goes, and its neighbours are pulled after it.
pub fn lift_around(r: &mut Roost, i: usize, boost: f32) {
    let Some(c) = r.cranes.get(i) else { return };
    if !c.grounded() {
        return;
    }
    let (x, z, who, mate) = (c.x, c.z, c.who, c.mate);
    take_off(r, i, 1.1);
    // a person's crane (and the reader's mate with it) circles back and comes down again, to go again
    if who != Who::Wild {
        let back = if who == Who::Me {
            crate::takeoff::ME_BACK
        } else {
            crate::takeoff::BACK
        };
        r.cranes[i].back_at = r.t as f32 + back;
        if let Some(m) = mate.filter(|&m| r.cranes.get(m).is_some_and(|o| o.grounded())) {
            crate::takeoff::rise(r, m, 1.0, 0.25);
            r.cranes[m].back_at = r.t as f32 + crate::takeoff::BACK + 0.6;
        }
    }
    let p = (0.45 + 0.3 * boost + 0.4 * r.excite).min(0.95);
    let reach = 4.0 + 5.0 * r.excite + 2.0 * boost;
    let mut n = 1;
    for j in 0..r.cranes.len() {
        let o = &r.cranes[j];
        if !o.grounded() || o.who != Who::Wild {
            continue;
        }
        let d = (o.x - x).abs() + (o.z - z).abs() * 0.6;
        if d < reach && r.r.chance(p * (1.0 - 0.5 * d / reach)) {
            let wait = 0.3 + 0.12 * d + r.r.range(0.0, 0.4);
            crate::takeoff::rise(r, j, 1.0, wait);
            n += 1;
        }
    }
    let ang = x / z.max(1.0);
    for k in 0..r.far.len() {
        let f = r.far[k];
        if f.here && ((f.x / f.z) - ang).abs() < 0.05 * (1.0 + r.excite) && r.r.chance(p * 0.6) {
            r.far[k].here = false;
            n += 1;
        }
    }
    r.events.push(Ev::Wave { n, x: ang });
}

/// A crane of the roost's own that stays on when the rest have gone (one in seven), still standing as the
/// iris closes on the morning.
pub fn late(seed: u32) -> bool {
    seed % 7 == 3
}

/// The coyote: only when the cranes stand on the sand, where it can reach them.
fn coyote(r: &mut Roost, dt: f32) {
    let dry = !r.on[crate::roost::WATER];
    if let Some(k) = r.coyote.as_mut() {
        k.x += k.vx * dt;
        k.t += dt;
        let (x, z) = (k.x, k.z);
        let gone = x.abs() > 0.36 * z + 1.5;
        if gone {
            r.coyote = None;
        } else {
            flush(r, x, z);
        }
        return;
    }
    if !dry || r.t >= OUT_AT - 4.0 {
        r.coyote_in = 3.0;
        return;
    }
    r.coyote_in -= dt;
    if r.coyote_in < 0.0 {
        r.coyote_in = r.r.range(8.0, 12.0);
        let side = if r.r.chance(0.5) { 1.0 } else { -1.0 };
        let z = (BAR[0] + BAR[1]) * 0.5 + r.r.s() * 0.6;
        r.coyote = Some(Coyote {
            x: -side * (0.36 * z + 1.2),
            z,
            vx: side * 3.4,
            t: 0.0,
        });
    }
}

/// Cranes near the coyote go up: a hop and a few wingbeats away from it, alarm calls, then down again.
fn flush(r: &mut Roost, x: f32, z: f32) {
    for i in 0..r.cranes.len() {
        let c = &r.cranes[i];
        if !c.grounded() || c.who == Who::Me {
            continue;
        }
        let dx = c.x - x;
        let d = (dx * dx + (c.z - z).powi(2)).sqrt();
        if d < 2.6 && c.act != Act::Leap {
            let away = if dx.abs() < 0.1 { 1.0 } else { dx.signum() };
            let c = &mut r.cranes[i];
            c.act = Act::Leap;
            c.at = 0.0;
            c.to = [c.to[0] + away * r.r.range(1.6, 2.8), c.to[1]];
            c.face = away;
            let (cx, cz, female, who) = (c.x, c.z, c.female, c.who);
            r.events.push(Ev::Flush { x: cx, z: cz });
            if r.r.chance(0.5) {
                r.events.push(Ev::Call {
                    x: cx,
                    z: cz,
                    female,
                    who,
                });
            }
        } else if d < 6.0 && c.act == Act::Stand {
            r.cranes[i].act = Act::Alert;
            r.cranes[i].at = 0.0;
        }
    }
}
