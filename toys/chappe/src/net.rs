//! What goes down the wire between friends, each a station on the same line.
//!
//! - A reader's own station, whenever its arms are sent somewhere or it finishes a signal, and every second:
//!   `{"t":[tower, reg, l, r, carried, creg, cl, cr, finishes]}` (`carried` -1 for nothing).
//! - The keeper's line, four times a second: `{"s":{...}}` (`Snap`): the clock, the dispatch, the day's
//!   count, the rules, and every station as above with who keeps it and when a reader came and went.
//! - A rule turned: `{"r":[i, on]}`.
//!
//! Everything read is checked: numbers finite and in range, lists no longer than the line, so a mangled
//! message is dropped or held to the machine's positions, never a panic or a growing list.

use crate::line::{Event, Keep, Tower, World, LEN, TOWERS};
use crate::sig::Arms;
use serde::{Deserialize, Serialize};

/// The seats' stations: the first reader the one at the middle of the line, the second the one after it,
/// then the one before, then the one after that, so friends are always neighbours.
pub const SEATS: [usize; 4] = [3, 4, 2, 5];
pub const MOST: u8 = SEATS.len() as u8;

pub fn tower_of(seat: u8) -> Option<usize> {
    SEATS.get(seat as usize).copied()
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Msg {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s: Option<Snap>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<(u8, bool)>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Snap {
    /// The clock; the dispatch's id, try, next signal, arrival, whether whole, when the next begins.
    pub c: f64,
    pub d: Vec<f64>,
    /// Today's count and the best day's.
    pub n: [u32; 2],
    pub on: [bool; 3],
    /// What Paris has written: three numbers a signal, -1 for one not yet in.
    pub g: Vec<i8>,
    /// Each station: its nine numbers (as `t`), then who keeps it (-1 itself), came, went, finished at.
    pub w: Vec<Vec<f64>>,
}

fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn tower_nums(i: usize, t: &Tower) -> Vec<f64> {
    let (ci, c) = match t.carry {
        Some((i, s)) => (i as f64, s.code()),
        None => (-1.0, [0, 1, 1]),
    };
    let w = t.want.code();
    vec![
        i as f64,
        w[0] as f64,
        w[1] as f64,
        w[2] as f64,
        ci,
        c[0] as f64,
        c[1] as f64,
        c[2] as f64,
        t.finishes as f64,
    ]
}

/// A reader's own station, as sent.
pub fn mine(w: &World, t: usize) -> String {
    let m = Msg {
        t: Some(tower_nums(t, &w.towers[t])),
        ..Default::default()
    };
    serde_json::to_string(&m).unwrap_or_default()
}

pub fn rule(i: usize, on: bool) -> String {
    format!("{{\"r\":[{i},{on}]}}")
}

/// The keeper's whole line.
pub fn snapshot(w: &World) -> String {
    let mut g = Vec::with_capacity(LEN * 3);
    for s in &w.got {
        match s {
            Some(s) => g.extend(s.code().map(|x| x as i8)),
            None => g.extend([-1, -1, -1]),
        }
    }
    let towers = w
        .towers
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let mut v = tower_nums(i, t);
            v.push(match t.keep {
                Keep::Itself => -1.0,
                Keep::Seat(s) => s as f64,
            });
            v.extend([r2(t.came), r2(t.went), r2(t.finished_at)]);
            v
        })
        .collect();
    let snap = Snap {
        c: r2(w.clock),
        d: vec![
            w.id as f64,
            w.attempt as f64,
            w.next as f64,
            r2(w.arrived_at),
            w.whole as u8 as f64,
            r2(w.begin_at),
        ],
        n: [w.today, w.best],
        on: w.on,
        g,
        w: towers,
    };
    serde_json::to_string(&Msg {
        s: Some(snap),
        ..Default::default()
    })
    .unwrap_or_default()
}

pub fn read(text: &str) -> Option<Msg> {
    if text.len() > toy_kit::together::MOST_TEXT {
        return None;
    }
    serde_json::from_str(text).ok()
}

/// A number from the wire as a small whole number in `lo..=hi`, if it is one.
fn small(x: f64, lo: i64, hi: i64) -> Option<i64> {
    (x.is_finite() && x.fract() == 0.0 && x >= lo as f64 && x <= hi as f64).then_some(x as i64)
}

/// A station's nine numbers, checked: (tower, arms, carry, finishes).
pub type TowerNums = (usize, Arms, Option<(u8, Arms)>, u32);

pub fn tower(v: &[f64]) -> Option<TowerNums> {
    if v.len() < 9 {
        return None;
    }
    let t = small(v[0], 0, TOWERS as i64 - 1)? as usize;
    let arms = Arms::valid(
        small(v[1], 0, 3)? as u8,
        small(v[2], 1, 7)? as u8,
        small(v[3], 1, 7)? as u8,
    );
    let ci = small(v[4], -1, LEN as i64 - 1)?;
    let carry = if ci < 0 {
        None
    } else {
        let c = Arms::valid(
            small(v[5], 0, 1)? as u8,
            small(v[6], 1, 7)? as u8,
            small(v[7], 1, 7)? as u8,
        );
        Some((ci as u8, c))
    };
    let n = small(v[8], 0, u32::MAX as i64)? as u32;
    Some((t, arms, carry, n))
}

/// Takes a station's numbers into the world: its arms toward their new place, its carry, its count (a
/// count gone up is a signal finished there, heard and marked here).
pub fn take_tower(w: &mut World, (t, arms, carry, n): TowerNums) {
    let clock = w.clock;
    let right = t == 0 || w.towers[t - 1].carry.map(|c| c.1) == Some(arms);
    let tw = &mut w.towers[t];
    if tw.want != arms {
        tw.was = tw.ang;
        tw.moved_at = clock;
        tw.want = arms;
    }
    tw.carry = carry;
    if n != tw.finishes {
        let fresh = n > tw.finishes && n - tw.finishes < 50;
        tw.finishes = n;
        if fresh && arms.finished() {
            tw.finished_at = clock;
            tw.right = right;
            w.event(Event::Finished {
                tower: t,
                sig: arms,
            });
        }
    }
}

fn time(x: f64) -> Option<f64> {
    (x.is_finite() && x.abs() < 1e9).then_some(x)
}

/// The keeper's dispatch, checked: its id, try, next signal, arrival, whether whole, when the next begins.
struct Head {
    clock: f64,
    id: u32,
    attempt: u8,
    next: u8,
    arrived: f64,
    whole: bool,
    begin: f64,
}

fn head(s: &Snap) -> Option<Head> {
    if s.w.len() != TOWERS || s.d.len() < 6 || s.g.len() != LEN * 3 {
        return None;
    }
    Some(Head {
        clock: time(s.c)?.max(0.0),
        id: small(s.d[0], 0, u32::MAX as i64)? as u32,
        attempt: small(s.d[1], 0, 9)? as u8,
        next: small(s.d[2], 0, LEN as i64)? as u8,
        arrived: time(s.d[3])?,
        whole: s.d[4] > 0.5,
        begin: time(s.d[5])?,
    })
}

/// The follower's clock drawn to the keeper's: jumped if far off, else eased.
fn clock_to(w: &mut World, clock: f64) {
    let gap = clock - w.clock;
    if gap.abs() > 1.5 {
        w.clock = clock;
    } else {
        w.clock += gap * 0.25;
    }
}

/// A dispatch the keeper has seen arrive just now, heard here too (Paris's last signal may not have reached
/// this phone: a whole dispatch had it as sent).
fn arrival(w: &mut World, h: &Head) {
    if h.arrived > w.arrived_at + 0.5 && h.clock - h.arrived < 3.0 {
        w.keep_last();
        if h.whole {
            w.was_got.clear();
            w.was_got.extend(w.signals.iter().map(|s| Some(*s)));
        }
        w.event(Event::Arrived { whole: h.whole });
    }
}

/// What a follower takes from the keeper's line: everything but its own station (once it has its own) and
/// the stations of friends it has heard from directly just now.
pub fn apply(w: &mut World, s: &Snap, own: bool, fresh: &[bool; TOWERS]) -> Option<()> {
    let h = head(s)?;
    clock_to(w, h.clock);
    arrival(w, &h);
    if h.id != w.id {
        w.id = h.id;
        w.signals = crate::sig::dispatch(h.id, LEN);
    }
    w.attempt = h.attempt;
    w.next = h.next;
    w.arrived_at = h.arrived;
    w.whole = h.whole;
    w.begin_at = h.begin;
    w.today = s.n[0].min(99);
    w.best = s.n[1].min(99);
    w.on = s.on;
    for (i, c) in s.g.chunks(3).enumerate() {
        w.got[i] = (c[0] >= 0).then(|| Arms::valid(c[0] as u8, c[1] as u8, c[2] as u8));
    }
    for (i, v) in s.w.iter().enumerate() {
        let Some(nums) = tower(v) else {
            continue;
        };
        if nums.0 != i || v.len() < 13 {
            continue;
        }
        let tw = &mut w.towers[i];
        tw.came = time(v[10]).unwrap_or(tw.came);
        tw.went = time(v[11]).unwrap_or(tw.went);
        if (i == w.mine && own) || fresh[i] {
            continue;
        }
        if let Some(f) = time(v[12]) {
            w.towers[i].finished_at = w.towers[i].finished_at.max(f);
        }
        take_tower(w, nums);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_goes_and_comes_back() {
        let mut a = World::new(11, 3);
        for _ in 0..600 {
            a.step(1.0 / 30.0);
        }
        let text = snapshot(&a);
        assert!(text.len() <= toy_kit::together::MOST_TEXT, "{}", text.len());
        let mut b = World::new(12, 4);
        b.keeper = false;
        let m = read(&text).unwrap();
        apply(&mut b, m.s.as_ref().unwrap(), false, &[false; TOWERS]).unwrap();
        assert_eq!(b.id, a.id);
        for t in 0..TOWERS {
            assert_eq!(b.towers[t].want, a.towers[t].want);
            assert_eq!(b.towers[t].carry, a.towers[t].carry);
        }
    }

    #[test]
    fn junk_is_dropped() {
        for junk in [
            "{\"t\":[1e308,0,0,0,0,0,0,0,0]}",
            "{\"t\":[3,9,9,9,-5,0,0,0,0]}",
            "{\"t\":[]}",
            "{\"s\":{\"c\":1,\"d\":[],\"n\":[0,0],\"on\":[true,true,true],\"g\":[],\"w\":[]}}",
            "not json",
        ] {
            if let Some(m) = read(junk) {
                if let Some(v) = m.t {
                    assert!(tower(&v).is_none(), "{junk}");
                }
                if let Some(s) = m.s {
                    let mut w = World::new(1, 3);
                    assert!(apply(&mut w, &s, false, &[false; TOWERS]).is_none());
                }
            }
        }
    }
}
