//! A female at a burrow: down it a moment on a visit and out again, back to the middle; at the end, down
//! one out of the tide, or the chosen male's to stay, and he after her.
use super::{turn_to, Beach, Doing, Female, Said, VISIT_S, WALK};

impl Beach {
    /// Down his burrow a moment, then out again and on: she passes him by for a while.
    pub(super) fn visiting(&mut self, fe: &mut Female, i: usize, since: f32, jitter: f32) {
        let s = self.t - since;
        fe.down = if s < 0.5 {
            s / 0.5
        } else if s < VISIT_S - 0.5 {
            1.0
        } else {
            (1.0 - (s - VISIT_S + 0.5) / 0.5).max(0.0)
        };
        if s > VISIT_S {
            if let Some(m) = self.males.get_mut(i) {
                m.visited = false;
            }
            let b = self.males.get(i).map_or(fe.pos, |m| m.pos);
            let away = [fe.pos[0] - b[0], fe.pos[1] - b[1]];
            fe.heading = away[1].atan2(away[0]) + jitter;
            fe.passed = (i, self.t + 6.0);
            fe.doing = Doing::Walk;
            fe.pull = 0.0;
            let [w, h] = self.size;
            let (r, q) = (self.rand(), self.rand());
            fe.back = Some([w * (0.3 + 0.4 * r), h * (0.36 + 0.28 * q)]);
        }
    }

    /// Going down a burrow out of the tide, or to stay with the male she chose. Her speed.
    pub(super) fn going_down(&mut self, fe: &mut Female, i: usize, dt: f32) -> f32 {
        let u = self.u;
        let Some(m) = self.males.get(i).copied() else {
            return 0.0;
        };
        let b = m.burrow(u);
        let to = [b[0] - fe.pos[0], b[1] - fe.pos[1]];
        let stay = matches!(fe.doing, Doing::Stay(_));
        if to[0].hypot(to[1]) > 0.4 * u {
            // the one who stays waits a moment as the others go down, then walks to him as he waves
            if stay && self.t < self.flood_t + 1.2 {
                return 0.0;
            }
            turn_to(&mut fe.heading, to[1].atan2(to[0]), dt * 8.0);
            return WALK * if stay { 1.0 } else { 1.5 } * u;
        }
        fe.down = (fe.down + dt * 1.6).min(1.0);
        if fe.down >= 1.0 {
            fe.inside += dt;
        }
        // he waves on over her a moment, then goes down after her
        if fe.inside > 1.6 && stay && m.plug == 0.0 && self.t > self.flood_t + 9.4 {
            // he goes down after her and closes the burrow over them
            self.males[i].plug = 0.01;
            self.males[i].visited = false;
            self.said.push(Said::Sealed { male: i });
        }
        0.0
    }
}
