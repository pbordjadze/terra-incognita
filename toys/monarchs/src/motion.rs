//! How the monarchs move in each state: flying about the light, flying to a slot, gliding down cold,
//! crawling back up a trunk, and going down to the stream to drink.

use crate::grove::{Grove, MID, NEAR};
use crate::perch::{self, Slot};
use crate::sky::{Sky, DIR};
use crate::swarm::{State, Swarm, World, CRAWL};

/// Flying speed on a near bough's scale (points a second; drawn).
const SPEED: f32 = 62.0;
/// Crawling speed (points a second; drawn).
const CREEP: f32 = 5.0;
/// How hard a gust carries the flying and the falling (points a second at its height; drawn).
const BLOW: f32 = 110.0;

/// Which side of the beam's centre line `p` is (points; positive to the right of it).
fn across(sky: &Sky, p: [f32; 2]) -> f32 {
    let q = [p[0] - sky.gap, p[1]];
    q[0] * DIR[1] - q[1] * DIR[0]
}

fn toward(p: [f32; 2], goal: [f32; 2]) -> ([f32; 2], f32) {
    let d = [goal[0] - p[0], goal[1] - p[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
    ([d[0] / l, d[1] / l], l)
}

impl Swarm {
    pub(crate) fn fly(&mut self, i: usize, w: &mut World, light: f32) {
        if self.m[i].temp < self.m[i].thresh {
            self.let_go(i, w);
            return;
        }
        self.m[i].timer -= w.dt;
        if self.m[i].timer < 0.0 {
            self.go_settle(i, w);
            return;
        }
        let drink = self.on[2] && !self.m[i].restless && light > 0.5;
        if drink && self.rng().chance(0.05 * w.dt) {
            let x = self.rng().range(10.0, 380.0);
            let m = &mut self.m[i];
            m.state = State::ToWater;
            m.goal = [x, w.grove.stream_at(x) - 3.0];
            return;
        }
        let g = self.rng().gauss();
        let m = &mut self.m[i];
        m.head += g * 2.6 * w.dt;
        let mut d = [m.head.cos(), m.head.sin()];
        let a = across(w.sky, m.p);
        if !m.restless && w.sky.sun() > 0.6 {
            let n = [DIR[1], -DIR[0]];
            if a.abs() > crate::sky::BEAM * 0.8 {
                // back toward the light
                let s = -a.signum() * 0.6;
                d = [d[0] + n[0] * s, d[1] + n[1] * s];
            } else if m.p[1] > 90.0 {
                // in it, up it toward the sun, curving as they go
                let curl = (m.phase * 0.04 + (m.seed % 97) as f32).sin() * 0.7;
                d = [
                    d[0] - DIR[0] * 0.55 + n[0] * curl,
                    d[1] - DIR[1] * 0.55 + n[1] * curl,
                ];
            }
        }
        if m.restless {
            d[1] -= 0.35;
        }
        // the frame's edges turn it back
        d[0] += ((-10.0 - m.p[0]).max(0.0) - (m.p[0] - 400.0).max(0.0)) * 0.05;
        d[1] += ((10.0 - m.p[1]).max(0.0) - (m.p[1] - 650.0).max(0.0)) * 0.05;
        m.head = d[1].atan2(d[0]);
        let speed = SPEED * (0.8 + 0.4 * ((m.seed >> 5) % 100) as f32 / 100.0) * m.z;
        m.v = [
            m.head.cos() * speed,
            m.head.sin() * speed + m.phase.sin() * 10.0 * m.z,
        ];
        m.v[0] += BLOW * w.sky.gust * w.sky.gust_dir;
        m.p = [m.p[0] + m.v[0] * w.dt, m.p[1] + m.v[1] * w.dt];
        let zw = ((m.seed as f32) * 0.37 + m.phase * 0.013).sin();
        m.z = (m.z + zw * 0.12 * w.dt).clamp(0.45, 1.8);
    }

    pub(crate) fn settle(&mut self, i: usize, w: &mut World) {
        let m = &mut self.m[i];
        let Some(s) = m.slot else {
            m.state = State::Fly;
            m.timer = 1.0;
            return;
        };
        let goal = perch::at(w.grove, s);
        if m.temp < m.thresh - 1.0 {
            // too cold to climb to it: glide down instead
            if goal[1] > m.p[1] {
                m.state = State::Glide;
                m.goal = goal;
            } else {
                self.let_go(i, w);
            }
            return;
        }
        let (dir, dist) = toward(m.p, goal);
        let zs = perch::scale(w.grove, s);
        m.z += (zs - m.z) * (w.dt * 1.5).min(1.0);
        if dist < 2.5 {
            m.p = goal;
            m.state = State::Hang;
            m.restless = false;
            return;
        }
        let speed = (SPEED * m.z.max(0.6)).min(dist * 5.0);
        m.v = [dir[0] * speed, dir[1] * speed + m.phase.sin() * 8.0 * m.z];
        m.head = dir[1].atan2(dir[0]);
        m.p = [m.p[0] + m.v[0] * w.dt, m.p[1] + m.v[1] * w.dt];
    }

    pub(crate) fn glide(&mut self, i: usize, w: &mut World) {
        let m = &mut self.m[i];
        let goal = match m.slot {
            Some(s) => perch::at(w.grove, s),
            None => m.goal,
        };
        let vy = 55.0 * m.z.max(0.5) + m.phase.sin() * 12.0;
        let t = ((goal[1] - m.p[1]) / vy.max(5.0)).max(0.15);
        // a gust carries it downwind (its goal was taken downwind: `Swarm::glide_goal`)
        let most = 45.0 + BLOW * 0.6 * w.sky.gust;
        let vx = ((goal[0] - m.p[0]) / t).clamp(-most, most) + m.phase.cos() * 6.0;
        m.v = [vx, vy];
        m.p = [m.p[0] + vx * w.dt, m.p[1] + vy * w.dt];
        m.head = std::f32::consts::FRAC_PI_2 + vx * 0.01;
        let close = (goal[0] - m.p[0]).abs() < 3.0 && (goal[1] - m.p[1]).abs() < 3.0;
        if close || m.p[1] >= goal[1] {
            m.p = goal;
            if let Some(s) = m.slot {
                m.z = perch::scale(w.grove, s);
                m.state = State::Hang;
            } else {
                m.state = State::Ground;
            }
        }
    }

    pub(crate) fn crawl(&mut self, i: usize, w: &mut World, light: f32) {
        let m = &self.m[i];
        if m.temp > m.thresh && light > 0.3 && self.on[0] {
            self.take_off(i, w, false);
            return;
        }
        if m.temp < CRAWL {
            return;
        }
        let cel = if m.z > 0.8 { NEAR } else { MID };
        let t = w.grove.nearest_trunk(m.p, cel);
        let trunk = &w.grove.trunks[t];
        let cx = trunk.cx(m.p[1]);
        let side = if m.p[0] < cx { -1.0 } else { 1.0 };
        let edge = cx + side * trunk.half(m.p[1]) * 0.9;
        let step = CREEP * m.z * w.dt;
        let m = &mut self.m[i];
        if m.state == State::Ground {
            let dx = edge - m.p[0];
            m.p[0] += dx.clamp(-step, step);
            if dx.abs() < 1.5 {
                m.state = State::Climb;
            }
            return;
        }
        m.p = [edge, (m.p[1] - step).max(4.0)];
        m.head = -std::f32::consts::FRAC_PI_2;
        let p = m.p;
        let at_bough = w
            .grove
            .boughs
            .iter()
            .any(|b| b.trunk == t && (b.root[1] - p[1]).abs() <= 3.0);
        if at_bough {
            if !self.on[1] {
                // with the rule off it walks out along the boughs to a place of its own
                let light = |q: [f32; 2]| w.sky.light(q);
                let want = perch::Want {
                    from: p,
                    cluster: false,
                    shade: false,
                    reach: 140.0,
                    below: None,
                };
                let cols = self.columns();
                if let Some(s) = perch::choose(w.grove, &cols, self.rng(), want, &light, 30) {
                    let m = &mut self.m[i];
                    m.slot = Some(s);
                    m.state = State::Walk;
                    m.z = perch::scale(w.grove, s);
                    return;
                }
            }
            if let Some(s) = reach_bough(w.grove, t, p) {
                perch::take(w.grove, s);
                let m = &mut self.m[i];
                m.slot = Some(s);
                m.state = State::Walk;
                m.z = perch::scale(w.grove, s);
                return;
            }
        }
        // nowhere left above it on this trunk: it lets go (or, warm, flies)
        let above = w
            .grove
            .boughs
            .iter()
            .any(|b| b.trunk == t && b.root[1] < p[1] - 3.0);
        if !above || p[1] <= 4.0 {
            if self.m[i].temp > self.m[i].thresh {
                self.take_off(i, w, false);
            } else {
                self.let_go(i, w);
            }
        }
    }

    pub(crate) fn walk(&mut self, i: usize, w: &mut World) {
        let m = &mut self.m[i];
        let Some(s) = m.slot else {
            m.state = State::Ground;
            return;
        };
        let goal = perch::at(w.grove, s);
        let (dir, dist) = toward(m.p, goal);
        let step = CREEP * 2.0 * m.z * w.dt;
        m.head = dir[1].atan2(dir[0]);
        if dist <= step {
            m.p = goal;
            m.state = State::Hang;
        } else {
            m.p = [m.p[0] + dir[0] * step, m.p[1] + dir[1] * step];
        }
    }

    pub(crate) fn water(&mut self, i: usize, w: &mut World, light: f32) {
        let on = self.on[2];
        let m = &mut self.m[i];
        if m.state == State::Drink {
            m.timer -= w.dt;
            if !on || m.timer < 0.0 || w.sky.shadow_at(m.p) > 0.5 {
                if m.temp > m.thresh {
                    self.take_off(i, w, false);
                } else {
                    m.state = State::Ground;
                }
            }
            return;
        }
        if m.temp < m.thresh {
            self.let_go(i, w);
            return;
        }
        if !on || w.sky.shadow_at(m.p) > 0.5 || light < 0.08 {
            // shaded on the way down by a cloud: back to the colony (Calvert et al. 1992)
            m.restless = true;
            self.go_settle(i, w);
            return;
        }
        let (dir, dist) = toward(m.p, m.goal);
        m.z += (1.15 - m.z) * (w.dt * 0.8).min(1.0);
        if dist < 3.0 {
            m.state = State::Drink;
            m.timer = 3.0 + (m.seed % 50) as f32 / 10.0;
            return;
        }
        let speed = (SPEED * 1.1 * m.z).min(dist * 4.0);
        m.v = [dir[0] * speed, dir[1] * speed + m.phase.sin() * 8.0];
        m.head = dir[1].atan2(dir[0]);
        m.p = [m.p[0] + m.v[0] * w.dt, m.p[1] + m.v[1] * w.dt];
    }
}

/// A climbing monarch at `p` on trunk `t` that has reached one of its boughs: a slot on it near the trunk.
fn reach_bough(g: &Grove, t: usize, p: [f32; 2]) -> Option<Slot> {
    for (bi, b) in g.boughs.iter().enumerate() {
        if b.trunk != t || (b.root[1] - p[1]).abs() > 3.0 {
            continue;
        }
        for (c, &rows) in b.rows.iter().enumerate() {
            let taken = b.taken[c];
            if let Some(r) = (0..rows as u32).find(|r| taken & (1u64 << r) == 0) {
                return Some(Slot {
                    bough: bi as u16,
                    col: c as u16,
                    row: r as u8,
                });
            }
        }
    }
    None
}
