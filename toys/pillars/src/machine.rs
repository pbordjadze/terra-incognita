//! The Light Prop's turning parts, in front of every boat's lamps (`scene.wgsl`, `parts`).
//!
//! Moholy-Nagy's Prop turned a perforated polished disc, wire netting and a glass spiral in front of bulbs
//! switched by a drum, and what *Lichtspiel* films is mostly the light they throw: hard-edged dots, moving
//! shadow lines and caustics on the dark. Here the boats' lamps are the bulbs and the crystals the screen the
//! light is thrown on: each lamp shines through one of the three parts as it turns, so its pillar is made of
//! that part's light, mirrored again in the sea. At each of the drum's phases every lamp moves on to its next
//! part at once, the turning lurches and reverses, and every pillar flares: the drum's beat. A gust (a
//! shake) prints a few frames as the negative, as the film has a brief negative passage.

/// How much of a pillar's light comes through the parts while the drum turns, and while a finger plays.
const WEIGHT_DRUM: f32 = 0.9;
const WEIGHT_PLAY: f32 = 0.7;
/// How long a gust's negative lasts (s), and a change of parts (s).
const NEGATIVE: f32 = 0.25;
const CHANGE: f32 = 0.12;
/// How long the drum's beat rings (s).
const BEAT: f32 = 0.45;
/// How fast the parts turn (radians a second), and under Reduce Motion.
const TURN: f32 = 0.16;
const TURN_SLOW: f32 = 0.03;

pub struct Machine {
    weight: f32,
    spin: f32,
    turn: f32,
    /// the drum's phase the parts are set for, and how far the last change has gone (0..1)
    phase: usize,
    fade: f32,
    negative: f32,
    /// the drum's beat: 1 as a phase falls, dying away
    beat: f32,
}

impl Default for Machine {
    fn default() -> Self {
        Machine {
            weight: WEIGHT_DRUM,
            spin: 0.0,
            turn: 1.0,
            phase: 0,
            fade: 1.0,
            negative: 0.0,
            beat: 0.0,
        }
    }
}

impl Machine {
    /// A gust: the negative's few frames.
    pub fn gust(&mut self) {
        self.negative = NEGATIVE;
    }

    /// `drum` is the drum's phase while it turns; `slow` for Reduce Motion.
    pub fn step(&mut self, dt: f32, drum: Option<usize>, slow: bool) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let want = if drum.is_some() {
            WEIGHT_DRUM
        } else {
            WEIGHT_PLAY
        };
        self.weight += (want - self.weight) * (1.0 - (-dt).exp());
        if let Some(n) = drum.filter(|&n| n != self.phase) {
            self.phase = n;
            self.fade = 0.0;
            self.turn = -self.turn;
            self.beat = 1.0;
        }
        self.beat *= (-dt / BEAT).exp();
        self.fade = (self.fade + dt / CHANGE).min(1.0);
        // at the beat the parts lurch round, then settle to their steady turn
        let rate = if slow {
            TURN_SLOW
        } else {
            TURN * (1.0 + 8.0 * self.beat)
        };
        self.spin = (self.spin + self.turn * rate * dt) % std::f32::consts::TAU;
        self.negative = (self.negative - dt).max(0.0);
    }

    /// The parts in front of boat `id`'s lamps: (its turn, and how much perforated disc, netting and spiral).
    pub fn parts(&self, id: u32) -> [f32; 4] {
        let k = id as usize;
        let now = (k + self.phase) % 3;
        let was = (k + self.phase + 2) % 3;
        let f = self.fade * self.fade * (3.0 - 2.0 * self.fade);
        let mut w = [0.0f32; 3];
        w[now] += f * self.weight;
        w[was] += (1.0 - f) * self.weight;
        // each lamp's parts turn at their own angle, some the other way
        let dir = if k.is_multiple_of(2) { 1.0 } else { -0.8 };
        [self.spin * dir + k as f32 * 1.3, w[0], w[1], w[2]]
    }

    /// The drum's beat now (0..1): every pillar flares with it.
    pub fn beat(&self) -> f32 {
        self.beat
    }

    pub fn negative(&self, slow: bool) -> bool {
        self.negative > 0.0 && !slow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_finite_and_weighed() {
        let mut m = Machine::default();
        for i in 0..2000 {
            let dt = [0.016, 1e9, f32::NAN, 0.0][i % 4];
            m.step(dt, Some(i / 7), false);
            for id in 0..12 {
                let p = m.parts(id);
                assert!(p.iter().all(|v| v.is_finite()));
                let sum = p[1] + p[2] + p[3];
                assert!((0.0..=1.0).contains(&sum));
            }
        }
    }
}
