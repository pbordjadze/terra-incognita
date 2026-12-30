//! A stationnaire: his eye at the telescope on the station before his, he waits for a finished signal,
//! forms it on his own machine with the beam at work (oblique), then finishes it, level or upright, "aussi
//! exactement et rapidement que possible" (SOURCES.md). He does not take up the next until the station after
//! his has repeated his last (the rule "Wait to be copied"). He never errs: here only readers do.

use crate::line::{World, BEAM, PARIS, WAIT};
use crate::sig::{Arms, Sig};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    /// At the telescope, reading what he will copy.
    Reading,
    /// Moving the wings, the beam at work.
    Forming,
    /// Bringing the beam level or upright.
    Finishing,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ai {
    pub phase: Phase,
    pub until: f64,
    pub target: Option<(u8, Sig)>,
}

/// How long a stationnaire takes to read a signal at the telescope (seconds): a little different each time,
/// the same on every phone.
fn reading(t: usize, i: u8, attempt: u8) -> f64 {
    let mut h = (t as u32 * 7919) ^ ((i as u32) << 8) ^ ((attempt as u32) << 16) ^ 0x51ED_270B;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    1.1 + 1.3 * (h % 1000) as f64 / 1000.0
}

/// Whether station `t` must still wait for the one after it to repeat its last signal.
fn waiting(w: &World, t: usize, next: (u8, Sig)) -> bool {
    let own = w.towers[t].carry;
    let Some((i, _)) = own else {
        return false;
    };
    w.on[WAIT] && t < PARIS && next.0 != i && w.towers[t + 1].carry != own
}

/// One step of the stationnaire at station `t`.
pub fn keep(w: &mut World, t: usize, dt: f64) {
    let _ = dt;
    if let Some(s) = w.salute_for(t) {
        w.towers[t].want = s;
        w.towers[t].ai = Ai::default();
        return;
    }
    if w.saluting().is_some() {
        return;
    }
    let copy = w.to_copy(t);
    let clock = w.clock;
    let beam = w.on[BEAM];
    let attempt = w.attempt;
    let mut ai = w.towers[t].ai;
    let tw = &mut w.towers[t];
    match ai.phase {
        Phase::Idle => match copy {
            Some(c) if Some(c) != tw.carry => {
                ai.phase = Phase::Reading;
                ai.until = clock + reading(t, c.0, attempt);
                ai.target = Some(c);
            }
            None if tw.carry.is_none() && tw.want != Arms::rest() && w_light_ok(clock) => {
                tw.want = Arms::rest();
            }
            _ => {}
        },
        Phase::Reading => {
            if clock >= ai.until {
                match copy {
                    Some(c) if Some(c) != tw.carry => {
                        ai.target = Some(c);
                        ai.phase = Phase::Forming;
                        let s = c.1;
                        tw.want = if beam { s.working() } else { s };
                    }
                    _ => ai = Ai::default(),
                }
            }
        }
        Phase::Forming => {
            if copy != ai.target && copy.is_some() && copy != tw.carry {
                // what he was copying changed (a correction): read it again
                ai.phase = Phase::Reading;
                ai.until = clock + 0.6;
            } else if tw.settled() {
                match ai.target {
                    Some((_, s)) if beam && tw.want != s => {
                        tw.want = s;
                        ai.phase = Phase::Finishing;
                    }
                    _ => ai = Ai::default(),
                }
            }
        }
        Phase::Finishing => {
            if tw.settled() {
                ai = Ai::default();
            }
        }
    }
    // the next is taken up only once the station below has his last
    if ai.phase == Phase::Reading {
        if let Some(c) = ai.target {
            if waiting(w, t, c) {
                ai.until = ai.until.max(clock + 0.3);
            }
        }
    }
    w.towers[t].ai = ai;
}

fn w_light_ok(clock: f64) -> bool {
    crate::sky::light(clock) >= crate::sky::READABLE
}
