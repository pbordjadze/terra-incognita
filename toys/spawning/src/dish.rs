//! What the reef does to the dish (`dye.rs`, `oil.rs`) and what is laid on the stage glass over it
//! (`draw.rs`): a colony letting go pours drops of its colour's oil into the water over it, which rise with
//! the bundles shouldering through; the sperm on the surface dyes the water there its colony's colour, so
//! whose slick is where can be seen; an egg met by another colony's sperm sparkles, and where two colonies'
//! eggs and sperm meet their colours run together in a drop that opens there (a bloom); a finger's drag
//! swirls the dish and draws a thread of its reader's dye round with it; the hand at the projector adds a
//! drop of clear oil now and then and rocks the dish, so it is never still.
//!
//! Every draw here is from the night's seed and the step (`rng::hash`), never a phone's own stream, so
//! two phones that see the same night pour the same drops.

use crate::draw::{self, Bloom, Flare, Stage, BLOOM_S, FLARE_S, REEF_TINT, TINT};
use crate::rng::hash;
use crate::water::{self, Kind, BINS};
use crate::Spawning;

/// A hand's touch on the dish takes effect this long after it (seconds of the night's clock), on its own
/// phone and every friend's alike, so their dishes turn the same (a word takes 0.05 to 0.4 s to come).
pub(crate) const HAND_DELAY: f32 = 0.25;
/// The most hands' touches waiting.
const PENDING: usize = 32;

/// What a hand does to the dish, waiting for its moment.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Hand {
    /// a swirl: where (fractions), how hard, whose dye
    Stir(f32, f32, f32, u8),
    /// a press: where (fractions)
    Press(f32, f32),
    /// the wind on the slick
    Blow(f32),
    /// a reader's colony let go: which, and how much of its bundles
    LetGo(usize, f32),
}

/// The most sparkles and blooms at once (the newest kept).
const FLARES: usize = 90;
const BLOOMS: usize = 8;

impl Spawning {
    /// A draw from 0..1 for this step, the same on every phone: `what` names the draw.
    fn draw_now(&self, what: u64) -> f32 {
        hash(
            (self.night.seed as u64) << 32 | self.night.round as u64,
            self.stepped as u64 * 64 + what,
        )
    }

    /// A touch's ring on the dish (pixels), in a seat's colour, shown at once.
    pub(crate) fn press_at(&mut self, px: [f32; 2], seat: u8) {
        if self.presses.len() >= 12 {
            self.presses.remove(0);
        }
        self.presses.push((px, 0.0, seat));
    }

    /// A hand's touch on the dish to take effect at `at` (the night's clock).
    pub(crate) fn later(&mut self, at: f32, hand: Hand) {
        if !at.is_finite() {
            return;
        }
        if self.pending.len() >= PENDING {
            self.pending.remove(0);
        }
        self.pending.push((at, hand));
    }

    /// The hands' touches whose moment has come (one far in the future is junk, and dropped).
    pub(crate) fn due_hands(&mut self) {
        let now = self.clock();
        self.pending.retain(|p| p.0 < now + 5.0);
        // (in the order of their moments, as on every phone, whatever order their words came in)
        self.pending.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut i = 0;
        while i < self.pending.len() {
            if self.pending[i].0 > now {
                i += 1;
                continue;
            }
            match self.pending.remove(i).1 {
                Hand::Stir(x, y, spin, seat) => self.stir(x, y, spin, seat),
                Hand::Press(x, y) => self.dye.oil.press(x, y, 1.0),
                Hand::Blow(v) => self.water.blow(v),
                Hand::LetGo(c, amount) => {
                    let last = self.reef.len() - 1;
                    let c = &mut self.reef[c.min(last)];
                    if !c.spawned && self.dawn.is_none() {
                        c.spawn(amount);
                        c.holding = false;
                    }
                }
            }
        }
    }

    /// A drag's swirl at a place (fractions), in a seat's colour: the dish turns there, and a thread of the
    /// reader's dye goes round with it.
    pub(crate) fn stir(&mut self, x: f32, y: f32, spin: f32, seat: u8) {
        self.dye.swirl(x, y, spin);
        let tint = TINT[seat as usize % 4];
        self.dye
            .tint(x, y.max(water::SURFACE + 0.01), tint, 0.7, 1.6);
    }

    /// The reef's part in the dish this step: oil poured where colonies let go, the bundles' push, the
    /// slick's colours, the sparkles and blooms where eggs were met, and the hand's drops and rocking.
    pub(crate) fn dish(&mut self, dt: f32, emitted: &[u32], before: &[bool]) {
        self.pour_spawn(dt, emitted, before);
        self.shed();
        self.slick(dt);
        self.flares(dt);
        for x in self.water.broke_at.drain(..) {
            self.dye.stain(x, water::SURFACE + 0.006, 3, 0.05, 1.2);
        }
        self.hand(dt);
        for c in self.reef.iter_mut() {
            c.leaving = (c.leaving - dt / 4.0).max(0.0);
        }
        for p in self.presses.iter_mut() {
            p.1 += dt;
        }
        self.presses.retain(|p| p.1 < 1.2);
        for c in self.calls.iter_mut() {
            c.1 += dt;
        }
        self.calls.retain(|c| c.1 < 2.5);
        self.dye.oil.wiping = self.dawn.is_some();
    }

    /// The hand at the projector: a drop of clear oil now and then, which the heat carries round, and now
    /// and then a rock of the dish, a slow swirl somewhere (not at dawn, when it wipes the dish).
    fn hand(&mut self, dt: f32) {
        self.next_drop -= dt;
        if self.next_drop <= 0.0 {
            self.next_drop = 3.0 + 3.0 * self.draw_now(1);
            let (x, y) = (0.12 + 0.76 * self.draw_now(2), 0.3 + 0.4 * self.draw_now(3));
            let r = 1.8 + 1.8 * self.draw_now(4);
            let clear = [REEF_TINT[0], REEF_TINT[1] * 0.5, REEF_TINT[2] * 0.5];
            if self.dawn.is_none() {
                self.dye.oil.pour(x, y, clear, r, true);
                // (and now and then a drop of food colouring in the water, which spreads and is carried)
                let k = (self.draw_now(11) * 3.0) as usize;
                let dye = [[0.0, 0.9, 0.0], [0.0, 0.1, 0.9], [0.6, 0.0, 0.7]][k.min(2)];
                let (dx, dy) = (
                    0.1 + 0.8 * self.draw_now(12),
                    0.35 + 0.35 * self.draw_now(13),
                );
                self.dye.tint(dx, dy, dye, 0.9, 5.5);
            }
        }
        self.next_rock -= dt;
        if self.next_rock <= 0.0 {
            self.next_rock = 4.0 + 4.0 * self.draw_now(5);
            let (x, y) = (0.15 + 0.7 * self.draw_now(6), 0.3 + 0.45 * self.draw_now(7));
            let spin =
                (8.0 + 8.0 * self.draw_now(8)) * if self.draw_now(9) < 0.5 { -1.0 } else { 1.0 };
            if self.dawn.is_none() && self.motion {
                self.dye.swirl(x, y, spin);
            }
        }
    }

    /// Drops of a colony's oil from among its polyps while it lets go, a reader's larger, and its dye
    /// washed into the water over it.
    fn pour_spawn(&mut self, dt: f32, emitted: &[u32], before: &[bool]) {
        let pts = self.points();
        for i in 0..self.reef.len() {
            let c = &self.reef[i];
            if !(emitted[i] > 0 || (before[i] && c.emitting > 0.0)) {
                continue;
            }
            let foot = c.foot(pts);
            let u = c.unit(pts[0]);
            let tint = draw::tint(c, i);
            let (chance, r) = match (c.seat.is_some(), c.back) {
                (true, _) => (9.0, 2.6),
                (false, false) => (2.2, 2.2),
                (false, true) => (1.0, 1.6),
            };
            let y = (foot[1] + c.top() * u * 0.8) / pts[1];
            let wash = if c.seat.is_some() { 2.2 } else { 1.1 };
            let x = c.x;
            let draws = [10 + i as u64, 40 + i as u64, 70 + i as u64];
            if self.draw_now(draws[0]) < chance * dt && !c.polyps.is_empty() {
                let at = ((self.draw_now(draws[1]) * c.polyps.len() as f32) as usize)
                    .min(c.polyps.len() - 1);
                let q = c.polyps[at];
                let (px, py) = (
                    (foot[0] + q[0] * u) / pts[0],
                    (foot[1] + q[1] * u - 10.0) / pts[1],
                );
                let v = self.draw_now(draws[2]);
                // (mostly small drops, now and then a big one)
                let r = r * if v < 0.18 { 1.8 + v } else { 0.45 + v };
                self.dye.oil.pour(px, py, tint, r, true);
            }
            self.dye.tint(x, y, tint, wash * dt, 5.0);
        }
    }

    /// The bundles shoulder the oil aside, and now and then one on its way up sheds a drop of its colony's
    /// oil, which it leaves behind.
    fn shed(&mut self) {
        let mut rising = 0usize;
        for d in &self.water.drops {
            if d.kind == Kind::Bundle && d.gone == 0.0 {
                self.dye.crowd_at(d.x, d.y);
                rising += 1;
            }
        }
        let dt = 1.0 / crate::STEP_HZ;
        if rising == 0 || self.draw_now(100) >= (rising.min(500) as f32 * 0.008 * dt).min(1.0) {
            return;
        }
        let n = ((self.draw_now(101) * rising as f32) as usize).min(rising - 1);
        let d = self
            .water
            .drops
            .iter()
            .filter(|d| d.kind == Kind::Bundle && d.gone == 0.0)
            .nth(n)
            .copied();
        if let Some(d) = d.filter(|d| d.y > water::SURFACE + 0.08) {
            let i = (d.from as usize).min(self.reef.len() - 1);
            let r = 1.6 + 1.0 * self.draw_now(102);
            self.dye
                .oil
                .pour(d.x, d.y, draw::tint(&self.reef[i], i), r, true);
        }
    }

    /// The sperm along the surface dyes the water under it its colony's colour (the reef's own, paler).
    fn slick(&mut self, dt: f32) {
        for (i, (row, c)) in self.water.sperm.iter().zip(self.reef.iter()).enumerate() {
            // (the reef's own sperm only clouds the water, its milk; a reader's dyes it a little)
            let _ = i;
            let Some(seat) = c.seat else {
                continue;
            };
            let (tint, k) = (TINT[seat as usize % 4], 0.1);
            for (b, v) in row.iter().enumerate() {
                if *v > 0.05 {
                    let x = (b as f32 + 0.5) / BINS as f32;
                    let a = (v * k).min(1.5) * dt;
                    self.dye.tint(x, water::SURFACE + 0.022, tint, a, 1.6);
                }
            }
        }
    }

    fn flares(&mut self, dt: f32) {
        for f in self.flares.iter_mut() {
            f.age += dt;
        }
        self.flares.retain(|f| f.age < FLARE_S);
        for b in self.blooms.iter_mut() {
            b.age += dt;
        }
        self.blooms.retain(|b| b.age < BLOOM_S);
        let pts = self.points();
        let k = self.ppp as f32;
        let met = std::mem::take(&mut self.water.met);
        for m in met.iter() {
            if self.flares.len() >= FLARES {
                self.flares.remove(0);
            }
            let (e, s) = (
                (m.egg as usize).min(self.reef.len() - 1),
                (m.sperm as usize).min(self.reef.len() - 1),
            );
            let at = [m.x * pts[0] * k, m.y * pts[1] * k];
            self.flares.push(Flare {
                at,
                egg: draw::colour(&self.reef[e], e),
                sperm: draw::colour(&self.reef[s], s),
                age: 0.0,
            });
            self.bloom(e, s, m.x, m.y);
        }
        self.water.met = met;
    }

    /// Where a reader's colony's eggs meet another colony's sperm (or another's eggs a reader's sperm): a
    /// bloom there, or one already opening near it for the same two grown stronger.
    fn bloom(&mut self, e: usize, s: usize, x: f32, y: f32) {
        let (ce, cs) = (&self.reef[e], &self.reef[s]);
        let readers = ce.seat.is_some() as u8 + cs.seat.is_some() as u8;
        if readers == 0 {
            return;
        }
        let pair = ((e.min(s)) as u8, (e.max(s)) as u8);
        let pts = self.points();
        let k = self.ppp as f32;
        let at = [x * pts[0] * k, y * pts[1] * k];
        let friends = readers == 2;
        // (two readers' colonies open one drop at a time, which grows as more of theirs meet; a reader's and
        // the reef's, one near each place)
        let near = (if friends { 2.0 } else { 0.09 } * pts[0] * k).powi(2);
        let young = if friends { 2.5 } else { 1.6 };
        if let Some(b) = self.blooms.iter_mut().find(|b| {
            b.pair == pair
                && b.age < young
                && (b.at[0] - at[0]).powi(2) + (b.at[1] - at[1]).powi(2) < near
        }) {
            b.strength += 1.0;
            b.age = b.age.min(0.8);
            return;
        }
        if self.blooms.len() >= BLOOMS {
            self.blooms.remove(0);
        }
        let mix = draw::mixed(draw::tint(ce, e), draw::tint(cs, s));
        let seen = draw::seen(mix);
        // (the drop of their mixed dyes opens where they met, larger for two readers)
        if friends {
            self.dye.oil.pour(x, y + 0.012, mix, 7.5, true);
            self.dye.tint(x, y + 0.02, mix, 0.8, 4.0);
        }
        self.blooms.push(Bloom {
            at,
            colour: [
                0.35 + 0.65 * seen[0],
                0.35 + 0.65 * seen[1],
                0.35 + 0.65 * seen[2],
            ],
            pair,
            strength: 1.0,
            age: 0.0,
            friends,
        });
        self.sound.bloom(e, s, friends);
    }

    /// Everything on the stage glass, back to front.
    pub(crate) fn paint(&mut self) {
        let stage = Stage {
            ppp: self.ppp as f32,
            size: [self.size[0] as f32, self.size[1] as f32],
            t: self.t,
        };
        let mine = self.mine();
        for f in &self.water.fish {
            stage.fish(&mut self.painter, f);
        }
        // (the back row first, the front row over it)
        for back in [true, false] {
            for (i, c) in self.reef.iter().enumerate().filter(|(_, c)| c.back == back) {
                stage.colony(&mut self.painter, c, i, i == mine);
            }
        }
        let colours: Vec<[f32; 3]> = self
            .reef
            .iter()
            .enumerate()
            .map(|(i, c)| draw::colour(c, i))
            .collect();
        stage.drops(&mut self.painter, &self.water, &colours);
        for b in &self.blooms {
            stage.bloom(&mut self.painter, b);
        }
        for f in &self.flares {
            stage.flare(&mut self.painter, f);
        }
        for p in &self.presses {
            stage.press(&mut self.painter, p.0, p.1, p.2);
        }
        for c in &self.calls {
            stage.call(&mut self.painter, c.0, c.1, c.2, c.3);
        }
    }
}
