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

/// What a stationnaire sees and may do this step.
struct Sight {
    t: usize,
    copy: Option<(u8, Sig)>,
    clock: f64,
    beam: bool,
    attempt: u8,
}

/// At rest: he takes up a new finished signal to read, or puts his machine to rest when there is none.
fn idle(ai: &mut Ai, tw: &mut crate::line::Tower, s: &Sight) {
    match s.copy {
        Some(c) if Some(c) != tw.carry => {
            ai.phase = Phase::Reading;
            ai.until = s.clock + reading(s.t, c.0, s.attempt);
            ai.target = Some(c);
        }
        None if tw.carry.is_none() && tw.want != Arms::rest() && w_light_ok(s.clock) => {
            tw.want = Arms::rest();
        }
        _ => {}
    }
}

/// Read: he forms what he read, the beam at work.
fn read(ai: &mut Ai, tw: &mut crate::line::Tower, s: &Sight) {
    if s.clock < ai.until {
        return;
    }
    match s.copy {
        Some(c) if Some(c) != tw.carry => {
            ai.target = Some(c);
            ai.phase = Phase::Forming;
            tw.want = if s.beam { c.1.working() } else { c.1 };
        }
        _ => *ai = Ai::default(),
    }
}

/// Formed: he finishes it, or reads again if what he copies changed.
fn form(ai: &mut Ai, tw: &mut crate::line::Tower, s: &Sight) {
    if s.copy != ai.target && s.copy.is_some() && s.copy != tw.carry {
        // what he was copying changed (a correction): read it again
        ai.phase = Phase::Reading;
        ai.until = s.clock + 0.6;
    } else if tw.settled() {
        match ai.target {
            Some((_, sig)) if s.beam && tw.want != sig => {
                tw.want = sig;
                ai.phase = Phase::Finishing;
            }
            _ => *ai = Ai::default(),
        }
    }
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
    let sight = Sight {
        t,
        copy: w.to_copy(t),
        clock: w.clock,
        beam: w.on[BEAM],
        attempt: w.attempt,
    };
    let mut ai = w.towers[t].ai;
    let tw = &mut w.towers[t];
    match ai.phase {
        Phase::Idle => idle(&mut ai, tw, &sight),
        Phase::Reading => read(&mut ai, tw, &sight),
        Phase::Forming => form(&mut ai, tw, &sight),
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
                ai.until = ai.until.max(sight.clock + 0.3);
            }
        }
    }
    w.towers[t].ai = ai;
}

fn w_light_ok(clock: f64) -> bool {
    crate::sky::light(clock) >= crate::sky::READABLE
}
