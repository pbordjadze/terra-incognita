//! Each drawing of the poster's moving parts, stroke by stroke (brush.rs), far to near: the canoe setting
//! the net, the float line and its glass buoy, the fish in the net and those leaping out over it, the surf,
//! the ropes, the haulers and the caller, the basins, and each pull's mark. Everything is placed by the
//! shared haul (the keeper's game and the song's clock), so two phones paint the same picture.

use crate::brush::Brush;
use crate::crew::{self, Presence};
use crate::figures::{self, Hauler, CLOTH, SEAT};
use crate::game::Look;
use crate::game::{self, hash, Phase};
use crate::lay::{Lay, Net, LINE, ROPE_X};

/// What a drawing is made from.
pub struct Frame<'a> {
    pub lay: Lay,
    pub g: &'a game::Game,
    pub look: Look,
    /// this phone's seat (its own figure is marked)
    pub me: u8,
    /// the drawing's time on the shared clock (s), for the marks and the arrivals
    pub t: f64,
    /// with "Keep the wings even" off the bag drifts to the leading side
    pub skew: f32,
}

const CORK: [f32; 4] = [0.98, 0.62, 0.16, 1.0];
const ROPE: [f32; 4] = [0.80, 0.66, 0.42, 1.0];
const INK: [f32; 4] = [0.06, 0.04, 0.03, 1.0];
const SWELL: [f32; 4] = [0.14, 0.50, 0.56, 1.0];
const SHEET: [f32; 4] = [0.62, 0.84, 0.76, 1.0];
pub(crate) const SILVER: [f32; 4] = [0.86, 0.90, 0.95, 1.0];
const FOAM: [f32; 4] = [0.97, 0.97, 0.93, 1.0];

pub(crate) fn with_a(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

impl Frame<'_> {
    fn net(&self) -> Net {
        Net::of(self.g.ph, self.g.c, self.look.p, self.skew)
    }

    /// The sea's clock, the same on every phone: the net's number and the round's clock.
    fn sea_t(&self) -> f64 {
        f64::from(self.g.n % 64) * 97.0 + self.g.c
    }

    pub fn paint(&self, b: &mut Brush) {
        let net = self.net();
        self.surf(b);
        self.float_line(b, &net);
        if self.g.ph == Phase::Set {
            self.canoe(b, &net);
        }
        self.fish_in_net(b, &net);
        self.leaps(b, &net);
        self.ropes(b, &net);
        self.people(b, &net);
        self.basins(b);
        self.marks(b);
    }

    /// The breakers: a green wall rising, its crest curling over white, its foam running up the wet sand
    /// in a lace and sinking in.
    fn surf(&self, b: &mut Brush) {
        let l = &self.lay;
        let st = self.sea_t();
        let period = 6.2;
        for k in 0..3 {
            let tt = st + f64::from(k) * period / 3.0;
            let age = tt.rem_euclid(period) as f32;
            let seed = (tt / period).floor() as u32;
            // the wave comes in from 16 m out, breaks at 3 m, runs up to 1.5 m up the sand
            let z = 16.0 - age * 4.0;
            if z > 2.5 {
                self.swell(b, z, seed, (age / 1.0).min(1.0));
            } else {
                let run = ((2.5 - z) / 10.0).clamp(0.0, 1.0);
                self.foam(b, 2.5 - run * 4.0, seed, 1.0 - run);
            }
        }
        let _ = l;
    }

    /// A swell coming in: its face a band of deeper green drawn along the sea, and as it steepens its crest
    /// a drawn white curl along the top, each piece its own shape with its line.
    fn swell(&self, b: &mut Brush, z: f32, seed: u32, fade: f32) {
        let l = &self.lay;
        let m = l.m(z);
        let break_k = ((8.0 - z) / 5.5).clamp(0.0, 1.0);
        let ink = (0.012 * m).max(0.5);
        let mut x = -16.0 + hash(seed, 0, 5) * 3.0;
        let mut j = 0u32;
        while x < 16.0 {
            let len = 3.0 + 5.0 * hash(seed, j, 1);
            let dz = (hash(seed, j, 3) - 0.5) * 0.6;
            let a = l.up(x, z + dz, 0.35 * break_k);
            let c = l.up(x + len, z + dz, 0.35 * break_k);
            let w = (0.1 + 0.16 * break_k) * m * fade;
            if w < 0.4 {
                x += len + 1.0;
                j += 1;
                continue;
            }
            b.decor(
                [a[0], a[1] + w * 0.9],
                [c[0], c[1] + w * 0.9],
                [w, w * 0.9],
                SWELL,
                ink,
            );
            if break_k > 0.15 {
                let cw = w * 0.45 * break_k;
                b.decor(a, c, [cw, cw * 0.8], FOAM, ink);
                // the curl's spray: three small drawn tongues of white over the face
                for d in 0..3u32 {
                    let f = 0.2 + 0.3 * d as f32 + 0.1 * hash(seed, j * 7 + d, 6);
                    let p = [a[0] + (c[0] - a[0]) * f, a[1] + (c[1] - a[1]) * f + cw];
                    b.decor(
                        p,
                        [p[0] + w * 0.9, p[1] + w * 0.5],
                        [cw * 0.8, cw * 0.2],
                        FOAM,
                        ink,
                    );
                }
            }
            x += len + 0.3 + 1.2 * hash(seed, j, 2);
            j += 1;
        }
    }

    /// The foam run up the sand: a scalloped edge of white, drawn, and its thin sheet behind it.
    fn foam(&self, b: &mut Brush, z: f32, seed: u32, fade: f32) {
        if fade < 0.05 {
            return;
        }
        let l = &self.lay;
        let m = l.m(z);
        let ink = (0.01 * m).max(0.5);
        let n = 30;
        let mut prev: Option<[f32; 2]> = None;
        for i in 0..=n {
            let x = -16.0 + 32.0 * i as f32 / n as f32;
            let scallop = (x * 0.9 + seed as f32).sin() * 0.35 + (x * 2.3).sin() * 0.12;
            let p = l.at(x, z - scallop.abs());
            if let Some(a) = prev {
                b.decor(
                    [a[0], a[1] - 0.1 * m],
                    [p[0], p[1] - 0.1 * m],
                    [0.09 * m * fade, 0.09 * m * fade],
                    SHEET,
                    ink,
                );
                b.decor(a, p, [0.05 * m * fade, 0.05 * m * fade], FOAM, ink);
            }
            prev = Some(p);
        }
    }

    /// The float line: a cork every metre or so, the line between them, sinking where its wing sags.
    fn float_line(&self, b: &mut Brush, net: &Net) {
        let l = &self.lay;
        let n = 44;
        let mut prev: Option<[f32; 2]> = None;
        let st = self.sea_t() as f32;
        for i in 0..=n {
            let u = i as f32 / n as f32;
            if u > net.laid + 1e-4 {
                break;
            }
            let q = net.float(u);
            let side = if u < 0.5 { 0 } else { 1 };
            let towards_end = (u - 0.5).abs() * 2.0;
            let sag = self.look.g[side] * (0.3 + 0.7 * towards_end);
            let bob = (st * 1.3 + u * 17.0).sin() * 0.08;
            let p = l.up(q[0], q[1], 0.15 + bob - sag * 0.5);
            let m = l.m(q[1]);
            if let Some(a) = prev {
                b.line(a, p, (0.03 * m).max(0.5), with_a(INK, 0.8));
            }
            prev = Some(p);
            let r = (0.22 * m).max(1.6) * (1.0 - 0.6 * sag);
            b.dab(
                [p[0] - r * 0.8, p[1]],
                [p[0] + r * 0.8, p[1]],
                r,
                with_a(CORK, 1.0 - 0.5 * sag),
            );
            if sag > 0.15 {
                // the water closing over a sunk cork
                b.flat(
                    [p[0] - r * 2.5, p[1] + r * 0.5],
                    [p[0] + r * 2.5, p[1] + r * 0.5],
                    [r * 0.4, r * 0.4],
                    with_a(FOAM, sag * 0.6),
                    0.6,
                );
            }
        }
        // the glass buoy at the bag's end, in its rope cage
        if self.g.ph == Phase::Haul || (self.g.ph == Phase::Set && net.laid > 0.5) {
            let q = net.float(0.5);
            let m = l.m(q[1]);
            let p = l.up(q[0], q[1], 0.25);
            let r = (0.32 * m).max(1.5);
            b.form(
                [p[0], p[1] - r * 0.3],
                [p[0], p[1] + r * 0.3],
                [r, r],
                [0.10, 0.48, 0.38, 1.0],
                (r * 0.12).max(0.6),
            );
            b.dab(
                [p[0] - r * 0.4, p[1] - r * 0.5],
                [p[0] - r * 0.1, p[1] - r * 0.6],
                r * 0.22,
                [0.85, 1.0, 0.92, 0.9],
            );
            b.line(
                [p[0] - r, p[1]],
                [p[0] + r, p[1]],
                (r * 0.08).max(0.5),
                ROPE,
            );
            b.line(
                [p[0], p[1] - r],
                [p[0], p[1] + r],
                (r * 0.08).max(0.5),
                ROPE,
            );
        }
    }

    /// The canoe, paddled out through the surf and round, the net paying out over its stern.
    fn canoe(&self, b: &mut Brush, net: &Net) {
        let l = &self.lay;
        let u = net.laid.clamp(0.0, 1.0);
        let q = net.float(u);
        let ahead = net.float((u + 0.02).min(1.0));
        let m = l.m(q[1]);
        let p = l.up(q[0], q[1], 0.2);
        let pa = l.up(ahead[0], ahead[1], 0.2);
        let d = [pa[0] - p[0], pa[1] - p[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let dir = [d[0] / len, d[1] / len];
        let half = 5.0 * m;
        let a = [p[0] - dir[0] * half, p[1] - dir[1] * half];
        let c = [p[0] + dir[0] * half, p[1] + dir[1] * half];
        let w = (0.45 * m).max(1.5);
        b.form(
            a,
            c,
            [w * 0.6, w * 0.8],
            [0.30, 0.16, 0.08, 1.0],
            (w * 0.12).max(0.6),
        );
        // the painted band along its side
        b.flat(a, c, [w * 0.2, w * 0.25], [0.95, 0.80, 0.10, 1.0], 0.0);
        b.flat(a, c, [w * 0.08, w * 0.1], [0.85, 0.12, 0.10, 1.0], 0.0);
        let paddle = ((self.g.c * 2.4).sin() * 0.5 + 0.5) as f32;
        for k in 0..6 {
            let f = -0.7 + k as f32 * 0.28;
            let s = [p[0] + dir[0] * half * f, p[1] + dir[1] * half * f - w * 0.6];
            b.form(
                s,
                [s[0], s[1] - 1.0 * m],
                [0.16 * m, 0.13 * m],
                figures::SKIN,
                0.6,
            );
            b.line(
                [s[0], s[1] - 0.6 * m],
                [s[0] + (paddle - 0.5) * 1.2 * m, s[1] + 0.9 * m],
                (0.06 * m).max(0.5),
                [0.45, 0.30, 0.15, 1.0],
            );
        }
        // spray at the bow
        b.dab(
            c,
            [c[0] + dir[0] * w, c[1] - w * 0.8],
            w * 0.6,
            with_a(FOAM, 0.8),
        );
    }

    /// The fish in the net: silver under the water, more of them seen as the bag comes near.
    fn fish_in_net(&self, b: &mut Brush, net: &Net) {
        if self.g.ph != Phase::Haul {
            return;
        }
        let l = &self.lay;
        let near = self.g.haul().powf(1.5);
        let count = (self.look.f * 70.0 * near) as u32;
        let frame = (self.t * 10.0) as u32;
        let bag = net.float(0.5);
        let mouth = [
            (net.ends[0][0] + net.ends[1][0]) * 0.5,
            (net.ends[0][1] + net.ends[1][1]) * 0.5,
        ];
        for j in 0..count {
            let u = hash(self.g.n, j, 11);
            let v = hash(self.g.n, j, 12);
            let x = bag[0] + (u - 0.5) * (net.ends[1][0] - net.ends[0][0]) * 0.5 * (1.0 - v);
            let z = bag[1] + (mouth[1] - bag[1]) * v * 0.8;
            let flick = hash(j, frame, 13);
            if flick < 0.35 {
                continue;
            }
            let m = l.m(z);
            let p = l.at(x, z);
            let tilt = (hash(j, frame / 3, 14) - 0.5) * 0.6;
            b.dab(
                [p[0] - 0.18 * m, p[1] - tilt * m * 0.18],
                [p[0] + 0.18 * m, p[1] + tilt * m * 0.18],
                (0.05 * m).max(0.6),
                with_a(SILVER, 0.55 + 0.45 * flick),
            );
        }
    }

    /// Fish leaping out over a sagging float line, or round a lagging wing.
    fn leaps(&self, b: &mut Brush, net: &Net) {
        if self.g.ph != Phase::Haul {
            return;
        }
        let l = &self.lay;
        let look = &self.look;
        let skew = ((look.p[0] - look.p[1]).abs() - 0.025).max(0.0);
        let sag = look.g[0] + look.g[1];
        let rate = (sag * 1.6 + skew * 18.0 + 0.04).min(1.0);
        let st = self.sea_t();
        for j in 0..10u32 {
            let span = 0.75;
            let tt = st + f64::from(j) * 0.271;
            let k = (tt / span).floor() as u32;
            let age = ((tt / span).fract()) as f32;
            if hash(k, j, 21) > rate {
                continue;
            }
            // which side: where the line sags, or the lagging wing
            let w_left = look.g[0]
                + if look.p[0] < look.p[1] {
                    skew * 10.0
                } else {
                    0.0
                }
                + 0.02;
            let w_right = look.g[1]
                + if look.p[1] < look.p[0] {
                    skew * 10.0
                } else {
                    0.0
                }
                + 0.02;
            let left = hash(k, j, 22) * (w_left + w_right) < w_left;
            let along = 0.04 + 0.3 * hash(k, j, 23);
            let u = if left { along } else { 1.0 - along };
            let q = net.float(u);
            let out = if left { -1.0 } else { 1.0 };
            let x = q[0] + out * (age - 0.4) * 2.2;
            let z = q[1] + (age - 0.4) * 1.5;
            let h = 4.0 * age * (1.0 - age) * 1.3;
            let m = l.m(z);
            let p = l.up(x, z, h);
            let dir = out * (1.0 - 2.0 * age);
            b.dab(
                [p[0] - 0.25 * m * out, p[1] + dir * 0.12 * m],
                [p[0] + 0.25 * m * out, p[1] - dir * 0.12 * m],
                (0.07 * m).max(0.7),
                SILVER,
            );
            b.dab(
                p,
                [p[0] + 0.05 * m * out, p[1] - 0.04 * m],
                (0.035 * m).max(0.5),
                [1.0, 1.0, 1.0, 0.9],
            );
            if age > 0.85 {
                let s = l.up(x, z, 0.0);
                b.dab(
                    [s[0] - 0.3 * m, s[1]],
                    [s[0] + 0.3 * m, s[1] - 0.2 * m],
                    0.12 * m,
                    with_a(FOAM, 0.9),
                );
            }
        }
    }

    /// The two ropes: out of the sea to the wing's end, up the sand through every hauler's hands.
    fn ropes(&self, b: &mut Brush, net: &Net) {
        let l = &self.lay;
        for line in 0..2 {
            let side = if line == 0 { -1.0 } else { 1.0 };
            let sag = self.look.g[line];
            let end = net.ends[line];
            let shore = l.at(side * ROPE_X, 0.2);
            if net.laid > 0.0 || self.g.ph != Phase::Set {
                let e = l.up(end[0], end[1], 0.1);
                let mid = [
                    (e[0] + shore[0]) * 0.5,
                    (e[1] + shore[1]) * 0.5 + sag * 6.0 * l.ppp,
                ];
                b.line(e, mid, (0.02 * l.m(end[1])).max(0.5), with_a(ROPE, 0.9));
                b.line(mid, shore, (0.03 * l.m(0.0)).max(0.6), with_a(ROPE, 0.9));
            }
            let mut prev = shore;
            for i in (0..LINE).rev() {
                let mut h = self.hauler(line, i);
                if h.holding < 0.5 {
                    // a place changing hands: the rope lies where the hands will be
                    let (x, z) = l.hauler(line, i);
                    h.x = x;
                    h.z = z;
                    h.holding = 1.0;
                    h.wave = 0.0;
                }
                let hand = h.hands();
                let droop = sag * 0.25 * h.m();
                let mid = [(prev[0] + hand[0]) * 0.5, (prev[1] + hand[1]) * 0.5 + droop];
                let w = (0.028 * h.m()).max(0.6);
                let ink = (0.012 * h.m()).max(0.5);
                b.form(prev, mid, [w, w], ROPE, ink);
                b.form(mid, hand, [w, w], ROPE, ink);
                prev = hand;
            }
            // the rope's tail coiled behind the front hauler
            let front = self.hauler(line, 0);
            let (cx, cz) = (front.x + side * 0.7, front.z + 0.35);
            let coil = l.up(cx, cz, 0.05);
            let m = l.m(cz);
            b.form(
                prev,
                coil,
                [(0.028 * m).max(0.6); 2],
                ROPE,
                (0.012 * m).max(0.5),
            );
            for r in 0..3 {
                let rr = (0.32 - r as f32 * 0.07) * m;
                b.dab(
                    [coil[0] - rr, coil[1] - r as f32 * 0.05 * m],
                    [coil[0] + rr, coil[1] - r as f32 * 0.05 * m],
                    0.06 * m,
                    if r % 2 == 0 {
                        ROPE
                    } else {
                        [0.42, 0.30, 0.16, 1.0]
                    },
                );
            }
        }
    }

    /// One hauler: a crewman, or a player in their colour, arriving or leaving.
    pub fn hauler(&self, line: usize, i: usize) -> Hauler {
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
            holding: 1.0,
        };
        if i < 2 {
            self.as_player(&mut h, (i * 2 + line) as u8);
        }
        h
    }

    /// A player's place: theirs while they're here (coming in from the side), the crew's again when they go.
    fn as_player(&self, h: &mut Hauler, seat: u8) {
        let side = if h.x < 0.0 { -1.0 } else { 1.0 };
        let (x, z) = (h.x, h.z);
        let player = |h: &mut Hauler| {
            h.player = true;
            h.cloth = SEAT[usize::from(seat)];
            h.lean = crew::player_lean(self.g, seat, self.t);
            h.step = (self.look.p[usize::from(seat % 2)] * 24.0).fract();
        };
        match crew::presence(self.g, usize::from(seat), self.t) {
            Presence::Coming(k) if k >= 1.0 => player(h),
            Presence::Coming(k) => {
                // running in from the side; the crewman steps out as he comes
                player(h);
                let e = 1.0 - (1.0 - k) * (1.0 - k);
                h.x = x + side * 7.0 * (1.0 - e);
                h.z = z - 1.5 * (1.0 - e);
                h.step = (k * 6.0).fract();
                h.holding = ((k - 0.75) * 4.0).clamp(0.0, 1.0);
                h.lean *= h.holding;
                h.alpha = (k * 3.0).min(1.0);
            }
            Presence::Going(k) => {
                // lets go, waves, walks off to the side
                player(h);
                h.holding = (1.0 - k * 4.0).clamp(0.0, 1.0);
                h.wave =
                    ((k - 0.1) * 4.0).clamp(0.0, 1.0) * (1.0 - ((k - 0.7) * 4.0).clamp(0.0, 1.0));
                let walk = ((k - 0.55) / 0.45).clamp(0.0, 1.0);
                h.x = x + side * 4.0 * walk;
                h.z = z - 1.0 * walk;
                h.step = (walk * 5.0).fract();
                h.alpha = 1.0 - ((k - 0.7) / 0.3).clamp(0.0, 1.0);
                h.lean *= h.holding;
            }
            Presence::Away => {}
        }
    }

    /// The crewman who gives a player his place, stepping back in from the side as they go.
    fn crewman_aside(&self, line: usize, i: usize) -> Option<Hauler> {
        let seat = i * 2 + line;
        let k = match crew::presence(self.g, seat, self.t) {
            Presence::Coming(k) => 1.0 - k,
            Presence::Going(k) => k,
            Presence::Away => return None,
        };
        if k <= 0.0 {
            return None;
        }
        let l = &self.lay;
        let (x, z) = l.hauler(line, i);
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        let mut h = self.hauler(line, i);
        h.player = false;
        h.cloth = CLOTH[(line * 3 + i) % CLOTH.len()];
        h.x = x + side * 3.5 * (1.0 - k);
        h.z = z - 2.0 * (1.0 - k);
        h.holding = 0.0;
        h.lean = 0.0;
        h.alpha = k.min(1.0);
        h.step = (k * 4.0).fract();
        Some(h)
    }

    /// The haulers back to front, the caller among them.
    fn people(&self, b: &mut Brush, net: &Net) {
        let l = &self.lay;
        let (cx, cz) = l.caller();
        let mut caller_done = false;
        let mut bag_done = false;
        for i in (0..LINE).rev() {
            let (_, z) = l.hauler(0, i);
            if !bag_done && z < net.bag[1] {
                self.bag(b, net);
                bag_done = true;
            }
            if !caller_done && z < cz {
                self.paint_caller(b);
                caller_done = true;
            }
            for line in 0..2 {
                let h = self.hauler(line, i);
                if i < 2 && h.player {
                    if let Some(c) = self.crewman_aside(line, i) {
                        c.paint(b);
                    }
                }
                let mine = i < 2 && h.player && (i * 2 + line) as u8 == self.me;
                h.paint_marked(b, mine);
            }
        }
        if !caller_done {
            let _ = cx;
            self.paint_caller(b);
        }
        if !bag_done {
            self.bag(b, net);
        }
    }

    fn paint_caller(&self, b: &mut Brush) {
        let l = &self.lay;
        let (x, z) = l.caller();
        let call = if self.g.ph == Phase::Haul {
            let ph = (self.g.c - game::SET).rem_euclid(game::BEAT);
            let d = (ph - 0.45) / 0.35;
            (-d * d).exp() as f32
        } else {
            0.0
        };
        figures::caller(b, l.at(x, z), l.m(z), call);
    }

    /// The bag, coming up through the surf and lying on the sand, full of shimmering fish.
    pub(crate) fn bag(&self, b: &mut Brush, net: &Net) {
        if !matches!(self.g.ph, Phase::Beach | Phase::Catch) {
            return;
        }
        let l = &self.lay;
        let z = net.bag[1];
        let m = l.m(z);
        let c = l.up(0.0, z, 0.3);
        let f = self.look.f.clamp(0.05, 1.0);
        let half = (1.5 + 1.4 * f) * m;
        let tall = (0.32 + 0.3 * f) * m;
        let ink = (0.02 * m).max(0.7);
        // the bag's shape, its net dark with the sea, then the fish in it, then its mesh over them
        b.form(
            [c[0] - half, c[1]],
            [c[0] + half, c[1]],
            [tall, tall * 0.85],
            [0.60, 0.68, 0.74, 1.0],
            ink,
        );
        let frame = (self.t * 12.0) as u32;
        let n = (90.0 * f) as u32;
        for j in 0..n {
            let u = hash(j, 31, self.g.n) * 2.0 - 1.0;
            let v = hash(j, 32, self.g.n) * 2.0 - 1.0;
            let p = [
                c[0] + u * half * 0.86,
                c[1] + v * tall * 0.7 * (1.0 - u * u).sqrt(),
            ];
            let tilt = (hash(j, frame / 2, 34) - 0.5) * 1.2;
            let dir = if hash(j, 37, self.g.n) > 0.5 {
                1.0
            } else {
                -1.0
            };
            fish(
                b,
                p,
                0.3 * m,
                tilt,
                dir,
                hash(j, frame, 33) > 0.7,
                ink * 0.6,
            );
        }
        let step = 0.32 * m;
        let mut x = -half;
        while x < half {
            for k in [-1.0f32, 1.0] {
                // a mesh line slanting across, clipped to the bag's oval
                let y = |xx: f32| tall * 0.9 * (1.0 - (xx / half).powi(2)).max(0.0).sqrt();
                let x2 = (x + k * tall * 0.9).clamp(-half, half);
                let a = [c[0] + x, c[1] - y(x) * k];
                let e = [c[0] + x2, c[1] + y(x2) * k];
                b.line(a, e, (0.008 * m).max(0.4), with_a(INK, 0.7));
            }
            x += step;
        }
        // the glass buoy at its end
        let bp = [c[0] + half * 0.95, c[1] - tall * 0.4];
        let r = 0.22 * m;
        b.form(
            bp,
            [bp[0], bp[1] + r * 0.2],
            [r, r],
            [0.20, 0.62, 0.50, 1.0],
            ink,
        );
        b.dab(
            [bp[0] - r * 0.4, bp[1] - r * 0.4],
            [bp[0] - r * 0.2, bp[1] - r * 0.5],
            r * 0.18,
            [0.85, 1.0, 0.92, 1.0],
        );
        // the tiny ones jumping through the mesh, quicksilver, on the shared clock
        for j in 0..10u32 {
            let tt = self.t * 1.3 + f64::from(j) * 0.29;
            let age = tt.fract() as f32;
            let k = tt.floor() as u32;
            if hash(k, j, 35) > 0.7 {
                continue;
            }
            let x = (hash(k, j, 36) - 0.5) * 1.8 * half;
            let hgt = 4.0 * age * (1.0 - age) * 0.9 * m;
            let p = [c[0] + x + age * 0.3 * m, c[1] - tall - hgt];
            fish(b, p, 0.17 * m, (age - 0.5) * 2.0, 1.0, true, ink * 0.6);
        }
    }
}

/// One small fish drawn as the film draws a thing: its line, a silver body, a darker back; `tilt` turns its
/// nose up or down, `dir` which way it faces, `flash` a turn that catches the sun.
pub(crate) fn fish(
    b: &mut Brush,
    p: [f32; 2],
    len: f32,
    tilt: f32,
    dir: f32,
    flash: bool,
    ink: f32,
) {
    let d = [dir * len * 0.5, tilt * len * 0.25];
    let head = [p[0] + d[0], p[1] + d[1]];
    let tail = [p[0] - d[0], p[1] - d[1]];
    let body = if flash { [1.0, 1.0, 0.97, 1.0] } else { SILVER };
    b.form(tail, head, [len * 0.12, len * 0.16], body, ink);
    let fin = [tail[0] - d[0] * 0.5, tail[1] - d[1] * 0.5];
    b.form(
        tail,
        [fin[0], fin[1] - len * 0.12],
        [len * 0.04, len * 0.08],
        body,
        ink,
    );
    b.form(
        tail,
        [fin[0], fin[1] + len * 0.12],
        [len * 0.04, len * 0.08],
        body,
        ink,
    );
    if !flash {
        b.fill(
            [p[0] - d[0] * 0.6, p[1] - d[1] * 0.6 - len * 0.06],
            [p[0] + d[0] * 0.6, p[1] + d[1] * 0.6 - len * 0.06],
            [len * 0.05, len * 0.06],
            [0.36, 0.48, 0.58, 1.0],
        );
    }
}
