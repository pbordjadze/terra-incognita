//! What the reef does to the dish (`dye.rs`) and what is laid on the stage glass over it (`draw.rs`): a
//! colony letting go pours its colour's oil into the water over it, which rises in cells with the bundles
//! shouldering through; the sperm on the surface dyes the water there its colony's colour, so whose slick is
//! where can be seen; an egg met by another colony's sperm flares; a finger's drag swirls the dish and draws
//! a thread of its reader's dye round with it; the hand at the projector adds a drop of clear oil now and
//! then.

use crate::draw::{self, Flare, Stage, FLARE_S, REEF_TINT, TINT};
use crate::water::{self, Kind, BINS};
use crate::Spawning;

/// The most flares at once (the newest kept).
const FLARES: usize = 90;
/// The most beads in the dawn's count, and when (seconds into the dawn) they begin.
const TALLY: usize = 40;
pub(crate) const TALLY_AT: f32 = 0.6;

impl Spawning {
    /// A touch's ring on the dish (pixels), in a seat's colour.
    pub(crate) fn press_at(&mut self, px: [f32; 2], seat: u8) {
        if self.presses.len() >= 12 {
            self.presses.remove(0);
        }
        self.presses.push((px, 0.0, seat));
    }

    /// A drag's swirl at a place (fractions), in a seat's colour: the dish turns there, and a thread of the
    /// reader's dye goes round with it.
    pub(crate) fn stir(&mut self, x: f32, y: f32, spin: f32, seat: u8) {
        self.dye.swirl(x, y, spin);
        let tint = TINT[seat as usize % 4];
        self.dye
            .tint(x, y.max(water::SURFACE + 0.01), tint, 0.5, 1.4);
    }

    /// The reef's part in the dish this step: oil poured where colonies let go, the bundles' push, the
    /// slick's colours, the flares where eggs were met, and the hand's drops.
    pub(crate) fn dish(&mut self, dt: f32, emitted: &[u32], before: &[bool]) {
        self.pour_spawn(dt, emitted, before);
        self.shed(dt);
        self.slick(dt);
        self.flares(dt);
        for x in self.water.broke_at.drain(..) {
            self.dye.stain(x, water::SURFACE + 0.006, 3, 0.05, 1.2);
        }
        // the hand at the projector adds a drop of clear oil now and then, which the heat carries round
        self.next_drop -= dt;
        if self.next_drop <= 0.0 {
            let h = &mut self.hand;
            self.next_drop = h.range(3.0, 6.0);
            let (x, y, r) = (h.range(0.12, 0.88), h.range(0.3, 0.7), h.range(1.8, 3.2));
            let clear = [REEF_TINT[0], REEF_TINT[1] * 0.5, REEF_TINT[2] * 0.5];
            self.dye.pour(x, y, clear, 1.0, r);
        }
        for c in self.reef.iter_mut() {
            c.leaving = (c.leaving - dt / 3.0).max(0.0);
        }
        for p in self.presses.iter_mut() {
            p.1 += dt;
        }
        self.presses.retain(|p| p.1 < 1.2);
        for c in self.calls.iter_mut() {
            c.1 += dt;
        }
        self.calls.retain(|c| c.1 < 2.0);
        self.dye.wiping = self.dawn.is_some();
    }

    /// Drops of a colony's oil from among its polyps while it lets go, a reader's larger.
    fn pour_spawn(&mut self, dt: f32, emitted: &[u32], before: &[bool]) {
        let pts = self.points();
        for (i, c) in self.reef.iter().enumerate() {
            if emitted[i] > 0 || (before[i] && c.emitting > 0.0) {
                // a drop of its oil from among its polyps now and then while it lets go, a reader's larger
                let foot = c.foot(pts);
                let u = c.unit(pts[0]);
                let tint = draw::tint(c);
                let (chance, r) = match (c.seat.is_some(), c.back) {
                    (true, _) => (8.0, 1.9),
                    (false, false) => (1.4, 2.0),
                    (false, true) => (0.7, 1.6),
                };
                if self.hand.f() < chance * dt && !c.polyps.is_empty() {
                    let q = c.polyps[self.hand.below(c.polyps.len())];
                    let (x, y) = (
                        (foot[0] + q[0] * u) / pts[0],
                        (foot[1] + q[1] * u - 10.0) / pts[1],
                    );
                    let r = r * self.hand.range(0.8, 1.2);
                    self.dye.pour(x, y, tint, 1.0, r);
                }
                let y = (foot[1] + c.top() * u * 0.8) / pts[1];
                let wash = if c.seat.is_some() { 1.0 } else { 0.25 };
                self.dye.tint(c.x, y, tint, wash * dt, 3.5);
            }
        }
    }

    /// The bundles shoulder the oil aside, and now and then one on its way up sheds a drop of its colony's oil.
    fn shed(&mut self, dt: f32) {
        let mut rising = 0usize;
        for d in &self.water.drops {
            if d.kind == Kind::Bundle && d.gone == 0.0 {
                self.dye.crowd_at(d.x, d.y);
                rising += 1;
            }
        }
        // now and then a bundle on its way up sheds a drop of its colony's oil, which it leaves behind
        if rising > 0 && self.hand.f() < (rising.min(500) as f32 * 0.006 * dt).min(1.0) {
            let n = self.hand.below(rising);
            let d = self
                .water
                .drops
                .iter()
                .filter(|d| d.kind == Kind::Bundle && d.gone == 0.0)
                .nth(n)
                .copied();
            if let Some(d) = d.filter(|d| d.y > water::SURFACE + 0.08) {
                let c = &self.reef[(d.from as usize).min(self.reef.len() - 1)];
                let r = self.hand.range(1.8, 2.5);
                self.dye.pour(d.x, d.y, draw::tint(c), 1.0, r);
            }
        }
    }

    /// The sperm along the surface dyes the water under it its reader's colour (the reef's own, milk).
    fn slick(&mut self, dt: f32) {
        for (row, c) in self.water.sperm.iter().zip(self.reef.iter()) {
            let Some(seat) = c.seat else {
                continue;
            };
            let tint = TINT[seat as usize % 4];
            for (b, v) in row.iter().enumerate() {
                if *v > 0.05 {
                    let x = (b as f32 + 0.5) / BINS as f32;
                    let a = (v * 0.35).min(1.5) * dt;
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
        let pts = self.points();
        let k = self.ppp as f32;
        for m in self.water.met.iter() {
            if self.flares.len() >= FLARES {
                self.flares.remove(0);
            }
            let colour = |i: u8| draw::colour(&self.reef[(i as usize).min(self.reef.len() - 1)]);
            self.flares.push(Flare {
                at: [m.x * pts[0] * k, m.y * pts[1] * k],
                egg: colour(m.egg),
                sperm: colour(m.sperm),
                age: 0.0,
            });
        }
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
                stage.colony(&mut self.painter, c, i == mine);
            }
        }
        let colours: Vec<[f32; 3]> = self.reef.iter().map(draw::colour).collect();
        stage.drops(&mut self.painter, &self.water, &colours);
        for f in &self.flares {
            stage.flare(&mut self.painter, f);
        }
        for p in &self.presses {
            stage.press(&mut self.painter, p.0, p.1, p.2);
        }
        for c in &self.calls {
            stage.call(&mut self.painter, c.0, c.1, c.2, c.3);
        }
        if let Some(d) = self.dawn {
            stage.tally(&mut self.painter, &self.tally, d - TALLY_AT, water::SURFACE);
        }
    }

    /// The dawn's count as beads of oil along the sky's glass, a colony's run in its colour: the reader's,
    /// then each friend's, at most `TALLY` beads in all (each bead then several larvae).
    pub(crate) fn count(&mut self, parts: &[(usize, u32)]) {
        self.tally.clear();
        let all: u32 = parts.iter().map(|p| p.1).sum();
        let each = all.div_ceil(TALLY as u32).max(1);
        for (i, n) in parts {
            let c = draw::colour(&self.reef[*i]);
            for _ in 0..n.div_ceil(each) {
                if self.tally.len() < TALLY {
                    self.tally.push(c);
                }
            }
        }
    }
}
