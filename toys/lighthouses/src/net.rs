//! Playing together: each friend keeps one light on their own phone (the first in the room La Vieille,
//! the second Ar-Men). Every phone runs the sea itself, so a touch is seen and heard at once; the keeper
//! of the shared world (`Line::keeper`, the lowest seat) sends it a few times a second (`Snap`: the night,
//! the fog, the ships, the lights, the count, the rules) and the others ease towards it. A touch travels
//! as it happens: a horn (`h`), the clockwork wound or let go with how wound it is (`w`), a rule turned
//! (`r`). Everything that arrives is checked (finite, in range, short) before it is used; anything else is
//! dropped. A friend who leaves hands their light back to itself.

use crate::sea::{Bank, Keep, World, AR_MEN, LIGHTS, MAX_BANKS, MAX_SHIPS, VIEILLE};
use crate::ships::{Fate, Ship};
use serde::Deserialize;
use std::fmt::Write;

/// The light a seat keeps (None for a seat past the two).
pub fn light_of(seat: u8) -> Option<usize> {
    match seat {
        0 => Some(VIEILLE),
        1 => Some(AR_MEN),
        _ => None,
    }
}

/// A message as it arrives (every field optional; checked before use).
#[derive(Deserialize, Default, Debug)]
#[serde(default)]
pub struct Msg {
    pub h: Option<i64>,
    pub w: Option<i64>,
    pub on: Option<bool>,
    pub v: Option<f64>,
    pub r: Option<Vec<serde_json::Value>>,
    pub s: Option<Snap>,
}

#[derive(Deserialize, Default, Debug)]
#[serde(default)]
pub struct Snap {
    /// The night, the seconds into it, the wind.
    pub n: f64,
    pub t: f64,
    pub wind: f64,
    /// Through, lost, best.
    pub c: Vec<f64>,
    /// The rules.
    pub on: Vec<bool>,
    /// Banks: x, d, rx, rd, thick, seed.
    pub f: Vec<Vec<f64>>,
    /// Ships: id, x, d, heading, fix, fate, age, route + 2 leg + 8 kind.
    pub p: Vec<Vec<f64>>,
    /// Lights: wound, air.
    pub l: Vec<Vec<f64>>,
}

fn num(v: Option<&f64>, lo: f64, hi: f64) -> Option<f32> {
    let v = *v?;
    (v.is_finite() && v >= lo && v <= hi).then_some(v as f32)
}

/// A horn from a friend: which light.
pub fn horn(m: &Msg) -> Option<usize> {
    let l = m.h?;
    (0..LIGHTS as i64).contains(&l).then_some(l as usize)
}

/// A winding from a friend: which light, wound or let go, and how wound.
pub fn winding(m: &Msg) -> Option<(usize, bool, f32)> {
    let l = m.w?;
    if !(0..LIGHTS as i64).contains(&l) {
        return None;
    }
    let v = num(m.v.as_ref(), 0.0, 1.0)?;
    Some((l as usize, m.on?, v))
}

/// A rule turned by a friend.
pub fn rule(m: &Msg) -> Option<(usize, bool)> {
    let r = m.r.as_ref()?;
    if r.len() != 2 {
        return None;
    }
    let i = r[0].as_u64()? as usize;
    let on = r[1].as_bool()?;
    (i < 4).then_some((i, on))
}

pub fn read(text: &str) -> Option<Msg> {
    if text.len() > toy_kit::together::MOST_TEXT {
        return None;
    }
    serde_json::from_str(text).ok()
}

/// The keeper's world, as short as it can be said.
pub fn snapshot(w: &World) -> String {
    let mut s = String::with_capacity(1024);
    let _ = write!(
        s,
        "{{\"s\":{{\"n\":{},\"t\":{:.2},\"wind\":{:.4},\"c\":[{},{},{}],\"on\":[{},{},{},{}],\"f\":[",
        w.night, w.t, w.wind, w.through, w.lost, w.best, w.on[0], w.on[1], w.on[2], w.on[3]
    );
    for (k, b) in w.banks.iter().enumerate() {
        let _ = write!(
            s,
            "{}[{:.3},{:.3},{:.3},{:.3},{:.2},{:.1}]",
            if k > 0 { "," } else { "" },
            b.x,
            b.d,
            b.rx,
            b.rd,
            b.thick,
            b.seed
        );
    }
    s.push_str("],\"l\":[");
    for (k, l) in w.lights.iter().enumerate() {
        let _ = write!(
            s,
            "{}[{:.3},{:.2}]",
            if k > 0 { "," } else { "" },
            l.wound,
            l.air
        );
    }
    s.push_str("],\"p\":[");
    let mut first = true;
    for sh in &w.ships {
        // a ship that would push the message past what the line carries waits for the next one
        if s.len() > 940 {
            break;
        }
        let fate = match sh.fate {
            Fate::Sailing => 0,
            Fate::Through => 1,
            Fate::Wrecked => 2,
        };
        let code = sh.route as u32 + 2 * sh.leg as u32 + 8 * sh.kind as u32;
        let _ = write!(
            s,
            "{}[{},{:.3},{:.3},{:.2},{:.2},{},{:.1},{}]",
            if first { "" } else { "," },
            sh.id,
            sh.x,
            sh.d,
            sh.h,
            sh.fix,
            fate,
            sh.age,
            code
        );
        first = false;
    }
    s.push_str("]}}");
    s
}

/// Eases this phone's sea towards the keeper's snapshot. `mine` is the light this phone keeps (its
/// clockwork is this phone's to say).
pub fn apply(w: &mut World, s: &Snap, mine: Option<usize>) {
    let (Some(n), Some(t)) = (num(Some(&s.n), 0.0, 1e6), num(Some(&s.t), 0.0, 200.0)) else {
        return;
    };
    let n = n as u32;
    if n != w.night || (t - w.t).abs() > 0.6 {
        w.night = n;
        w.t = t;
    }
    if let Some(wind) = num(Some(&s.wind), -0.1, 0.1) {
        w.wind = wind;
    }
    if s.c.len() == 3 {
        let c: Vec<Option<f32>> = s.c.iter().map(|v| num(Some(v), 0.0, 10_000.0)).collect();
        if let [Some(a), Some(b), Some(c)] = c[..] {
            if a as u32 > w.through {
                w.arrived = 0.0;
            }
            w.through = a as u32;
            w.lost = b as u32;
            w.best = w.best.max(c as u32);
        }
    }
    if s.on.len() == 4 {
        for (i, &on) in s.on.iter().enumerate() {
            w.on[i] = on;
        }
    }
    apply_banks(w, &s.f);
    for (i, l) in s.l.iter().take(LIGHTS).enumerate() {
        if Some(i) == mine || l.len() != 2 {
            continue;
        }
        if let (Some(wound), Some(air)) = (num(l.first(), 0.0, 1.0), num(l.get(1), 0.0, 1.0)) {
            w.lights[i].wound = wound;
            w.lights[i].air = air;
        }
    }
    apply_ships(w, &s.p);
}

fn apply_banks(w: &mut World, f: &[Vec<f64>]) {
    w.banks.clear();
    for b in f.iter().take(MAX_BANKS) {
        if b.len() != 6 {
            continue;
        }
        let v = |k: usize, lo: f64, hi: f64| num(b.get(k), lo, hi);
        if let (Some(x), Some(d), Some(rx), Some(rd), Some(thick), Some(seed)) = (
            v(0, -3.0, 3.0),
            v(1, -1.0, 2.0),
            v(2, 0.01, 2.0),
            v(3, 0.01, 1.0),
            v(4, 0.0, 3.0),
            v(5, 0.0, 1000.0),
        ) {
            w.banks.push(Bank {
                x,
                d,
                rx,
                rd,
                thick,
                seed,
            });
        }
    }
}

fn apply_ships(w: &mut World, p: &[Vec<f64>]) {
    let mut seen: [u16; MAX_SHIPS] = [0; MAX_SHIPS];
    let mut count = 0;
    for v in p.iter().take(MAX_SHIPS) {
        if v.len() != 8 {
            continue;
        }
        let g = |k: usize, lo: f64, hi: f64| num(v.get(k), lo, hi);
        let (Some(id), Some(x), Some(d), Some(h), Some(fix), Some(fate), Some(age), Some(code)) = (
            g(0, 1.0, 65_535.0),
            g(1, -2.0, 2.0),
            g(2, -0.5, 1.5),
            g(3, -2.0, 2.0),
            g(4, 0.0, 1.0),
            g(5, 0.0, 2.0),
            g(6, 0.0, 100.0),
            g(7, 0.0, 31.0),
        ) else {
            continue;
        };
        let id = id as u16;
        if seen[..count].contains(&id) {
            continue;
        }
        seen[count] = id;
        count += 1;
        let fate = match fate as u32 {
            1 => Fate::Through,
            2 => Fate::Wrecked,
            _ => Fate::Sailing,
        };
        let code = code as u32;
        let (route, leg, kind) = (
            (code & 1) as u8,
            ((code >> 1) & 3).min(2) as u8,
            ((code >> 3) % 3) as u8,
        );
        if let Some(s) = w.ships.iter_mut().find(|s| s.id == id) {
            let far = (s.x - x).hypot(s.d - d) > 0.08;
            let k = if far { 1.0 } else { 0.35 };
            s.x += (x - s.x) * k;
            s.d += (d - s.d) * k;
            s.h = h;
            s.fix = fix;
            s.route = route;
            s.leg = leg;
            if s.fate != fate {
                s.fate = fate;
                s.age = age;
            }
        } else if w.ships.len() < MAX_SHIPS {
            let mut s = Ship::new(
                id,
                x,
                d,
                route,
                crate::cut::hash(id as f32, 7.0) * 1000.0,
                kind,
            );
            s.h = h;
            s.fix = fix;
            s.leg = leg;
            s.fate = fate;
            s.age = age;
            w.ships.push(s);
        }
    }
    w.ships.retain(|s| seen[..count].contains(&s.id));
}

/// Who keeps each light, for the seats here now (`me` this phone's seat, kept while in a room even when
/// the friend has gone; with no room, this phone keeps La Vieille and Ar-Men keeps itself).
pub fn keepers(me: Option<u8>, here: &[u8]) -> [Keep; LIGHTS] {
    let mut k = [Keep::Itself; LIGHTS];
    match me {
        Some(my) if light_of(my).is_some() => {
            for &seat in here.iter().chain(std::iter::once(&my)) {
                if let Some(l) = light_of(seat) {
                    k[l] = if seat == my { Keep::Me } else { Keep::Friend };
                }
            }
        }
        _ => k[VIEILLE] = Keep::Me,
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_fits_the_line_and_reads_back() {
        let mut w = World::new(5);
        for _ in 0..3000 {
            w.step(1.0 / 30.0);
        }
        let s = snapshot(&w);
        assert!(s.len() <= toy_kit::together::MOST_TEXT, "{} bytes", s.len());
        let m = read(&s).expect("reads");
        let mut v = World::new(9);
        apply(&mut v, m.s.as_ref().expect("snap"), Some(VIEILLE));
        assert_eq!(v.night, w.night);
        assert_eq!(v.banks.len(), w.banks.len());
    }

    #[test]
    fn junk_changes_nothing_and_panics_never() {
        let mut w = World::new(5);
        for junk in [
            "",
            "{",
            "[]",
            "{\"h\":99}",
            "{\"w\":0,\"on\":true,\"v\":1e309}",
            "{\"r\":[7,true]}",
            "{\"s\":{\"n\":-1,\"t\":1e30,\"p\":[[1,1e9,0,0,0,0,0,0]],\"f\":[[0,0,0,0,0,0]]}}",
            "{\"s\":{\"n\":1,\"t\":3,\"p\":[[1,0,0,0,0,0,0,0],[1,0,0,0,0,0,0,0]],\"l\":[[2,2]]}}",
        ] {
            if let Some(m) = read(junk) {
                assert!(horn(&m).is_none() || junk.contains("\"h\""));
                assert!(winding(&m).is_none());
                assert!(rule(&m).is_none());
                if let Some(s) = &m.s {
                    apply(&mut w, s, None);
                }
            }
        }
        assert!(w.ships.len() <= MAX_SHIPS);
        assert!(w.lights.iter().all(|l| l.wound <= 1.0 && l.air <= 1.0));
    }

    #[test]
    fn two_friends_keep_one_light_each() {
        assert_eq!(keepers(Some(0), &[0, 1]), [Keep::Friend, Keep::Me]);
        assert_eq!(keepers(Some(1), &[0, 1]), [Keep::Me, Keep::Friend]);
        assert_eq!(keepers(None, &[]), [Keep::Itself, Keep::Me]);
        assert_eq!(keepers(Some(1), &[1]), [Keep::Me, Keep::Itself]);
    }
}
