//! Who stands where on the ropes in a drawing (scene.rs), read from the shared haul at the drawing's time:
//! each hauler's pose, a friend running in to take the rope from the crewman or handing it back to him,
//! waving goodbye and walking off, and the whole beach's cheer at the catch.

use crate::crew::{self, Presence};
use crate::figures::{Hauler, CLOTH, SEAT};
use crate::game::{self, hash};
use crate::lay::{LINE, ROPE_X};
use crate::scene::Frame;

/// 0 to 1, eased at both ends, across `k` 0..1.
fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Frame<'_> {
    /// One hauler: a crewman, or a player in their colour, arriving or leaving.
    pub(crate) fn hauler(&self, line: usize, i: usize) -> Hauler {
        let l = &self.lay;
        let (x, z) = l.hauler(line, i);
        // toward the next man down the rope (the first toward where it comes out of the sea)
        let (nx, nz) = if i + 1 < LINE {
            l.hauler(line, i + 1)
        } else {
            (if line == 0 { -ROPE_X } else { ROPE_X }, 0.0)
        };
        let d = [nx - x, nz - z];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let crew_step = ((self.g.c / game::BEAT) as f32 * 0.5 + i as f32 * 0.37).fract();
        let mut h = Hauler {
            lay: self.lay,
            x,
            z,
            fwd: [d[0] / len, d[1] / len],
            lean: crew::crew_lean(self.g, line, i),
            step: crew_step,
            cloth: CLOTH[(line * 3 + i) % CLOTH.len()],
            player: false,
            alpha: 1.0,
            wave: 0.0,
            cheer: 0.0,
            swing: 0.0,
            holding: 1.0,
        };
        // the catch: everyone lets the rope fall and flings both arms up, each in his own sway
        let cheer = crew::cheer(self.g);
        if cheer > 0.0 {
            h.cheer = cheer;
            h.holding = 1.0 - cheer;
            h.lean *= h.holding;
            h.swing = (self.t * 7.0) as f32 + hash(line as u32, i as u32, 61) * 6.3;
        }
        if i < 2 {
            self.as_player(&mut h, (i * 2 + line) as u8);
        }
        h
    }

    /// A player's place: theirs while they're here (coming in from the side), the crew's again when they go.
    fn as_player(&self, h: &mut Hauler, seat: u8) {
        let side = if h.x < 0.0 { -1.0 } else { 1.0 };
        let (x, z) = (h.x, h.z);
        let cheer = h.cheer;
        let player = |h: &mut Hauler| {
            h.player = true;
            h.cloth = SEAT[usize::from(seat)];
            h.lean = crew::player_lean(self.g, seat, self.t) * (1.0 - cheer);
            h.step = (self.look.p[usize::from(seat % 2)] * 24.0).fract();
        };
        match crew::presence(self.g, usize::from(seat), self.t) {
            Presence::Coming(k) if k >= 1.0 => player(h),
            Presence::Coming(k) => {
                // running in from the side; he takes the rope from the crewman, who steps out
                player(h);
                let e = 1.0 - (1.0 - k) * (1.0 - k);
                h.x = x + side * 7.0 * (1.0 - e);
                h.z = z - 1.5 * (1.0 - e);
                h.step = (k * 6.0).fract();
                h.holding = ((k - 0.75) * 4.0).clamp(0.0, 1.0) * (1.0 - cheer);
                h.lean *= h.holding;
                h.alpha = (k * 3.0).min(1.0);
            }
            Presence::Going(k) => {
                // the crewman comes in from the side and takes the rope from his hands; he steps back out of
                // the line, waves goodbye over his head, and walks off up the side of the beach
                player(h);
                let aside = smooth((k - 0.25) / 0.15);
                h.holding = (1.0 - (k - 0.3) * 10.0).clamp(0.0, 1.0) * (1.0 - cheer);
                h.cheer = 0.0;
                h.wave = smooth((k - 0.38) / 0.08) * (1.0 - smooth((k - 0.82) / 0.1));
                h.swing = (self.t * 9.0) as f32;
                let walk = ((k - 0.62) / 0.38).clamp(0.0, 1.0);
                h.x = x + side * (0.55 * aside + 3.5 * walk);
                h.z = z + 1.0 * aside + 2.0 * walk;
                h.step = (walk * 5.0).fract();
                h.alpha = 1.0 - ((k - 0.82) / 0.18).clamp(0.0, 1.0);
                h.lean *= h.holding;
            }
            Presence::Away => {}
        }
    }

    /// The crewman who gives a player his place and takes it back: holding the rope while a friend runs in,
    /// stepping back as they take it; walking in as one goes, and taking the rope from their hands before
    /// they let go, so it is never dropped.
    pub(crate) fn crewman_aside(&self, line: usize, i: usize) -> Option<Hauler> {
        let seat = i * 2 + line;
        // how far he is from his place (1 out at the side) and how much he holds the rope
        let (out, hold) = match crew::presence(self.g, seat, self.t) {
            Presence::Coming(k) => {
                let k = (k - 0.75) / 0.25;
                (smooth(k), 1.0 - smooth(k * 3.0))
            }
            Presence::Going(k) => {
                let k = k / 0.3;
                (1.0 - smooth(k), smooth((k - 1.0) * 4.0))
            }
            Presence::Away => return None,
        };
        if out >= 1.0 {
            return None;
        }
        let l = &self.lay;
        let (x, z) = l.hauler(line, i);
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        let mut h = self.hauler(line, i);
        h.player = false;
        h.wave = 0.0;
        h.cloth = CLOTH[(line * 3 + i) % CLOTH.len()];
        h.x = x + side * 3.5 * out;
        h.z = z - 2.0 * out;
        let cheer = crew::cheer(self.g) * (1.0 - out);
        h.cheer = cheer;
        h.holding = hold * (1.0 - cheer);
        h.lean = crew::crew_lean(self.g, line, i) * h.holding;
        h.alpha = ((1.0 - out) * 3.0).min(1.0);
        if out > 0.0 {
            h.step = (out * 4.0).fract();
        }
        Some(h)
    }

    /// Where a place's rope is in hand: the player's hands, or the crewman's taking it, or (no one holding,
    /// the net on the sand) lying at the place's feet.
    pub(crate) fn rope_at(&self, line: usize, i: usize) -> [f32; 2] {
        let h = self.hauler(line, i);
        if h.holding >= 0.5 {
            return h.hands();
        }
        if i < 2 && h.player {
            if let Some(c) = self.crewman_aside(line, i) {
                if c.holding >= 0.5 {
                    return c.hands();
                }
            }
        }
        let (x, z) = self.lay.hauler(line, i);
        let mut at = h;
        at.x = x;
        at.z = z;
        at.px([0.42, 0.05, 0.04])
    }
}
