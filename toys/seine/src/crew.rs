//! Who is on the ropes, and how they move, read from the shared haul (the keeper's game) at the shared
//! clock's `now`, so every phone shows the same. The four players' places (the front two of each line) are
//! held by friends while they're here and by the crew when they aren't: a friend who comes runs in from the
//! side and takes the rope from the crewman, who steps back up the beach; one who goes lets go, steps out of
//! the line, waves goodbye and walks off, and the crewman walks down from the crew line and takes up the rope.
//! On the phone that left, nobody walks off: your own hauler waves goodbye, the friends wave back where they
//! stand, and their places are the crew's again (`Presence::Behind`). At the catch the whole beach throws its
//! arms up together (`cheer`).
//!
//! The crew lean on the song's pull, all together (or each to his own time, with the song's rule off); a
//! player leans when they pull, and every pull leaves a mark where it was made (`game::Mark`).

use crate::game::{self, Game, Mark, Phase, Pull, SEATS};

/// How long a friend takes to run in and take the rope, and to let go, wave and walk off (s).
pub const ARRIVE: f64 = 1.8;
pub const LEAVE: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Presence {
    /// arriving (1: on the rope)
    Coming(f32),
    /// leaving (1: gone)
    Going(f32),
    /// left behind on their own beach because this phone left the room: they wave you off where they stand
    /// and the place is the crew's again (1: the crewman's)
    Behind(f32),
    Away,
}

/// How present a player is in their place, and how far through arriving or leaving.
pub fn presence(g: &Game, s: usize, now: f64) -> Presence {
    let Some(w) = g.w.get(s) else {
        return Presence::Away;
    };
    let a = now - w.t;
    if w.on {
        Presence::Coming((a / ARRIVE).clamp(0.0, 1.0) as f32)
    } else if (0.0..LEAVE).contains(&a) {
        let k = (a / LEAVE) as f32;
        if w.stay {
            Presence::Behind(k)
        } else {
            Presence::Going(k)
        }
    } else {
        Presence::Away
    }
}

/// How far the whole beach has flung its arms up for the catch (0..1): from the bag's landing until the
/// basins are carried off, read from the shared haul's phase and clock alone, so every hauler on every
/// phone cheers in the same frames, friends' haulers and the crew alike.
pub fn cheer(g: &Game) -> f32 {
    if g.ph != Phase::Catch {
        return 0.0;
    }
    let up = ((g.c - 0.15) / 0.45).clamp(0.0, 1.0);
    let down = ((game::CATCH - 0.5 - g.c) / 0.8).clamp(0.0, 1.0);
    (up * down) as f32
}

/// A seat's last pull, if it is still showing.
pub fn last_pull(g: &Game, s: u8) -> Option<&Mark> {
    g.m.iter().rev().find(|m| m.s == s)
}

/// How far back a crewman of a line leans now, by the song's clock: on the pull, all together; with the
/// rule off, each at his own moment.
pub fn crew_lean(g: &Game, line: usize, i: usize) -> f32 {
    match g.ph {
        Phase::Haul => {
            let into = g.c - game::SET;
            let off = if g.rt {
                (game::hash(line as u32, i as u32, 5) - 0.5) as f64 * 0.12
            } else {
                let k = (into / game::BEAT).floor() as u32;
                (game::hash(g.n ^ k, i as u32 * 3 + 1, line as u32) - 0.5) as f64 * 1.6
            };
            let ph = (into - off).rem_euclid(game::BEAT);
            let d = (ph - game::PULL - 0.1) / 0.32;
            (0.25 + 0.75 * (-d * d).exp()) as f32
        }
        Phase::Set => 0.1,
        Phase::Beach => 0.6,
        Phase::Catch => 0.0,
    }
}

/// How far back a player leans, from their last pull (none showing: standing ready).
pub fn player_lean(g: &Game, s: u8, now: f64) -> f32 {
    let Some(m) = last_pull(g, s) else {
        return 0.2;
    };
    let a = (now - m.t).max(0.0);
    let k = (-a / 0.38).exp() as f32;
    match m.pull() {
        Some(Pull::Slack) => 0.2 - 0.3 * k,
        _ => 0.2 + 0.8 * k,
    }
}

/// A seat number in range, for the arrays.
pub fn seat_ok(s: u8) -> bool {
    usize::from(s) < SEATS
}
