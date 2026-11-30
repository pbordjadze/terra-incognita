//! Everyone in the field of view, and what passes between them: the carnivore finds and swallows rotifers,
//! bears jostle, moults leave cuticles and eggs, eggs hatch in the wet, and when the field runs short of an
//! animal one wanders in from the moss beyond the view (the cushion is far bigger than the microscope's
//! field). The opening is set here: wet, bears trundling, one mid-meal, a sleeper in the dry corner.

use crate::bear::{Bear, Env, Kind, State, HUSK_S, MIL_LEN, RAM_LEN, WAKE};
use crate::crowd::{touches, Cuticle, Egg, RState, Rotifer, Worm};
use crate::event::Event;
use crate::moss::{Kind as Cell, Moss};
use crate::water::Water;
use crate::world::{at, dir, dist, wrap, Rng};

/// How many herbivores the field holds at most (eggs wait beyond that), and the fewest before one wanders in.
const RAM_MAX: usize = 6;
const RAM_MIN: usize = 3;
const ROT_MIN: usize = 2;
/// Eggs hatch after this long in the wet (s; days in life, Horikawa et al. 2008: 4–9 d).
const HATCH_S: [f32; 2] = [35.0, 60.0];

/// The rules a finger can switch (`Toy::switches`).
pub const RULES: [&str; 3] = ["Curl into tuns", "Moss holds water", "Eat moss cells"];

pub struct Life {
    pub bears: Vec<Bear>,
    pub rotifers: Vec<Rotifer>,
    pub worms: Vec<Worm>,
    pub eggs: Vec<Egg>,
    pub cuticles: Vec<Cuticle>,
    pub rng: Rng,
    /// the rules: curl into tuns, (the moss holds water: the water's own), eat moss cells
    pub tuns: bool,
    pub eat: bool,
    wander_in: f32,
    rot_in: f32,
    next_voice: u8,
}

impl Life {
    pub fn new(size: [f32; 2], moss: &mut Moss, water: &Water, seed: u32) -> Life {
        let mut rng = Rng::new(seed);
        let mut life = Life {
            bears: Vec::with_capacity(16),
            rotifers: Vec::with_capacity(8),
            worms: Vec::with_capacity(4),
            eggs: Vec::with_capacity(16),
            cuticles: Vec::with_capacity(8),
            rng: rng.clone(),
            tuns: true,
            eat: true,
            wander_in: 0.0,
            rot_in: 0.0,
            next_voice: 0,
        };
        let [w, h] = size;
        let n = ((w * h / 900_000.0).round() as usize).clamp(2, 5);
        for i in 0..n {
            let p = life.spot(size, water, moss, true, &mut rng);
            let v = life.voice();
            let mut b = Bear::new(
                Kind::Ram,
                p,
                rng.range(0.0, std::f32::consts::TAU),
                rng.range(0.8, 1.0),
                v,
                &mut rng,
            );
            if i == 0 {
                // the one mid-meal: walked onto a green cell
                for _ in 0..60 {
                    if b.start_meal(moss) {
                        break;
                    }
                    b.p = life.spot(size, water, moss, true, &mut rng);
                }
            }
            life.bears.push(b);
        }
        // the sleeper in the dry corner
        let v = life.voice();
        let mut t = Bear::new(Kind::Ram, [w * 0.8, h * 0.075], 2.4, 0.95, v, &mut rng);
        t.as_tun();
        life.bears.push(t);
        let p = life.spot(size, water, moss, false, &mut rng);
        let v = life.voice();
        life.bears.push(Bear::new(
            Kind::Mil,
            p,
            rng.range(0.0, std::f32::consts::TAU),
            1.0,
            v,
            &mut rng,
        ));
        for _ in 0..3 {
            let p = life.spot(size, water, moss, false, &mut rng);
            life.rotifers.push(Rotifer::new(
                p,
                rng.range(0.0, std::f32::consts::TAU),
                &mut rng,
            ));
        }
        let p = life.spot(size, water, moss, false, &mut rng);
        life.worms.push(Worm::new(
            p,
            rng.range(0.0, std::f32::consts::TAU),
            &mut rng,
        ));
        let mut dry = Worm::new([w * 0.62, h * 0.05], 0.3, &mut rng);
        dry.dry = true;
        dry.coil = 1.0;
        life.worms.push(dry);
        // a carnivore's old cuticle with its eggs, and two of a herbivore's, from before we looked
        let p = life.spot(size, water, moss, false, &mut rng);
        life.lay(
            p,
            rng.range(0.0, std::f32::consts::TAU),
            MIL_LEN * 0.95,
            false,
            5,
            &mut rng,
        );
        let p = life.spot(size, water, moss, true, &mut rng);
        life.lay(p, 0.0, RAM_LEN, true, 2, &mut rng);
        for e in &mut life.eggs {
            e.age = rng.range(0.0, 20.0);
        }
        life.rng = rng;
        life
    }

    fn voice(&mut self) -> u8 {
        self.next_voice = self.next_voice.wrapping_add(3) % 8;
        self.next_voice
    }

    /// A wet place in the field, on a leaf if `leaf`, clear of the edges.
    fn spot(
        &self,
        size: [f32; 2],
        water: &Water,
        moss: &Moss,
        leaf: bool,
        rng: &mut Rng,
    ) -> [f32; 2] {
        let mut p = [size[0] * 0.5, size[1] * 0.5];
        for _ in 0..80 {
            p = [
                rng.range(0.15, 0.85) * size[0],
                rng.range(0.15, 0.9) * size[1],
            ];
            let on = matches!(moss.under(p), Some((_, _, Cell::Green)));
            let clear = self.bears.iter().all(|b| dist(b.p, p) > 260.0);
            if water.at(p) > 0.9 && (on || !leaf) && clear {
                break;
            }
        }
        p
    }

    /// Leaves a cuticle at `p` (its owner `len` long) and `eggs` eggs: ornamented beside it, or smooth in it.
    fn lay(&mut self, p: [f32; 2], head: f32, len: f32, ornate: bool, eggs: u8, rng: &mut Rng) {
        if !ornate || rng.chance(0.5) {
            if self.cuticles.len() >= 6 {
                self.cuticles.remove(0);
            }
            self.cuticles.push(Cuticle {
                p,
                head,
                len,
                age: 0.0,
                seed: rng.u32(),
            });
        }
        for _ in 0..eggs {
            if self.eggs.len() >= 14 {
                self.eggs.remove(0);
            }
            let q = if ornate {
                at(
                    p,
                    dir(rng.range(0.0, std::f32::consts::TAU)),
                    rng.range(0.4, 0.8) * len,
                    0.0,
                )
            } else {
                at(p, dir(head), rng.sym() * 0.25 * len, rng.sym() * 0.12 * len)
            };
            self.eggs.push(Egg {
                p: q,
                age: 0.0,
                hatch: rng.range(HATCH_S[0], HATCH_S[1]),
                ornate,
                seed: rng.u32(),
            });
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        water: &Water,
        moss: &mut Moss,
        ev: &mut Vec<Event>,
        size: [f32; 2],
    ) {
        let mut rng = self.rng.clone();
        self.hunt(ev, size);
        for i in 0..self.bears.len() {
            let mut env = Env {
                water,
                moss,
                rng: &mut rng,
                ev,
                size,
                tuns: self.tuns,
                eat: self.eat,
            };
            self.bears[i].step(dt, &mut env);
            if let Some((eggs, p)) = self.bears[i].moulted.take() {
                let (b, ornate) = (&self.bears[i], self.bears[i].kind == Kind::Ram);
                let room = ornate
                    && self.count(Kind::Ram) + self.eggs.iter().filter(|e| e.ornate).count()
                        < RAM_MAX + 2;
                let (head, len) = (b.head, b.len());
                let eggs = if ornate && !room { 0 } else { eggs };
                self.lay(p, head, len, ornate, eggs, &mut rng);
            }
        }
        self.jostle(dt);
        for r in &mut self.rotifers {
            r.step(dt, water, size, &mut rng, ev);
        }
        for w in &mut self.worms {
            w.step(dt, water, size, &mut rng, ev);
        }
        self.hatch(dt, water, size, ev, &mut rng);
        self.bears
            .retain(|b| !(b.state == State::Dead && b.t > HUSK_S));
        self.rotifers.retain(|r| !r.gone);
        for c in &mut self.cuticles {
            c.age += dt;
        }
        self.cuticles.retain(|c| c.age < 160.0);
        self.newcomers(dt, water, moss, size, &mut rng);
        self.rng = rng;
    }

    /// Herbivores (living, tuns included).
    fn count(&self, kind: Kind) -> usize {
        self.bears
            .iter()
            .filter(|b| b.kind == kind && b.alive())
            .count()
    }

    /// The carnivore steers to the nearest active rotifer and swallows it whole when its mouth reaches it.
    fn hunt(&mut self, ev: &mut Vec<Event>, size: [f32; 2]) {
        for b in self.bears.iter_mut().filter(|b| b.kind == Kind::Mil) {
            b.aim = None;
            if b.state != State::Walk || b.inside > 0.3 {
                continue;
            }
            let m = b.mouth();
            let near = self
                .rotifers
                .iter_mut()
                .filter(|r| !r.gone && r.state != RState::Dry)
                .min_by(|a, c| dist(a.body(0.5), m).total_cmp(&dist(c.body(0.5), m)));
            if let Some(r) = near {
                if dist(r.body(0.5), m) < 420.0 {
                    b.aim = Some(r.body(0.5));
                }
                if touches(r, m, 30.0 + b.len() * 0.05) {
                    r.gone = true;
                    b.inside = 1.0;
                    b.gut = (b.gut + 0.4).min(1.0);
                    ev.push(Event::Swallow {
                        x: (m[0] / size[0]).clamp(0.0, 1.0),
                    });
                }
            }
        }
    }

    /// Walking bears that bump turn aside and part.
    fn jostle(&mut self, dt: f32) {
        let n = self.bears.len();
        for i in 0..n {
            for j in i + 1..n {
                let (a, b) = (&self.bears[i], &self.bears[j]);
                let reach = 0.4 * (a.len() + b.len());
                let d = dist(a.p, b.p);
                if d >= reach || d < 1e-3 {
                    continue;
                }
                let push = (reach - d) * 0.5 * (dt * 6.0).min(1.0);
                let u = [(b.p[0] - a.p[0]) / d, (b.p[1] - a.p[1]) / d];
                for (k, s) in [(i, -1.0f32), (j, 1.0)] {
                    let bear = &mut self.bears[k];
                    if bear.state.active() {
                        bear.p = [bear.p[0] + u[0] * push * s, bear.p[1] + u[1] * push * s];
                        let away = (u[1] * s).atan2(u[0] * s);
                        bear.head += wrap(away - bear.head).clamp(-1.0, 1.0) * dt * 2.0;
                    }
                }
            }
        }
    }

    fn hatch(
        &mut self,
        dt: f32,
        water: &Water,
        size: [f32; 2],
        ev: &mut Vec<Event>,
        rng: &mut Rng,
    ) {
        let mut i = 0;
        while i < self.eggs.len() {
            let e = &mut self.eggs[i];
            if water.at(e.p) > WAKE {
                e.age += dt;
            }
            let kind = if e.ornate { Kind::Ram } else { Kind::Mil };
            let room = match kind {
                Kind::Ram => self.count(Kind::Ram) < RAM_MAX,
                Kind::Mil => self.count(Kind::Mil) < 2,
            };
            if self.eggs[i].age >= self.eggs[i].hatch && room {
                let e = self.eggs.remove(i);
                let v = self.voice();
                self.bears.push(Bear::new(
                    kind,
                    e.p,
                    rng.range(0.0, std::f32::consts::TAU),
                    0.5,
                    v,
                    rng,
                ));
                ev.push(Event::Hatch {
                    x: (e.p[0] / size[0]).clamp(0.0, 1.0),
                });
            } else {
                i += 1;
            }
        }
    }

    /// When the field runs short, an animal walks in from the moss beyond its edge, where the film is.
    fn newcomers(&mut self, dt: f32, water: &Water, moss: &Moss, size: [f32; 2], rng: &mut Rng) {
        if water.mean() < 0.4 {
            return;
        }
        self.wander_in += dt;
        self.rot_in += dt;
        let edge = |rng: &mut Rng| -> ([f32; 2], f32) {
            let s = rng.f();
            let p = if s < 0.5 {
                [
                    if s < 0.25 { -30.0 } else { size[0] + 30.0 },
                    rng.range(0.1, 0.9) * size[1],
                ]
            } else {
                [
                    rng.range(0.1, 0.9) * size[0],
                    if s < 0.75 { -30.0 } else { size[1] + 30.0 },
                ]
            };
            let c = [size[0] * 0.5, size[1] * 0.5];
            (p, (c[1] - p[1]).atan2(c[0] - p[0]))
        };
        if self.count(Kind::Ram) < RAM_MIN && self.wander_in > 9.0 {
            let (p, a) = edge(rng);
            let inside = at(p, dir(a), 80.0, 0.0);
            if water.at(inside) > WAKE {
                let v = self.voice();
                self.bears
                    .push(Bear::new(Kind::Ram, p, a, rng.range(0.75, 1.0), v, rng));
                self.wander_in = 0.0;
            }
        }
        if self.count(Kind::Mil) == 0 && self.wander_in > 30.0 {
            let (p, a) = edge(rng);
            let v = self.voice();
            self.bears.push(Bear::new(Kind::Mil, p, a, 1.0, v, rng));
            self.wander_in = 0.0;
        }
        let rots = self.rotifers.iter().filter(|r| !r.gone).count();
        if rots < ROT_MIN && self.rot_in > 12.0 && self.rotifers.len() < 6 {
            let (p, a) = edge(rng);
            if water.at(at(p, dir(a), 80.0, 0.0)) > WAKE {
                self.rotifers.push(Rotifer::new(p, a, rng));
                self.rot_in = 0.0;
            }
        }
        let _ = moss;
    }

    /// A finger at `p` touches whatever animal is under it (the nearest within `reach` µm): a nudge. Returns
    /// whether it touched one.
    pub fn nudge(
        &mut self,
        p: [f32; 2],
        reach: f32,
        water: &Water,
        moss: &mut Moss,
        ev: &mut Vec<Event>,
        size: [f32; 2],
    ) -> bool {
        let x = (p[0] / size[0]).clamp(0.0, 1.0);
        let bear = self
            .bears
            .iter()
            .enumerate()
            .filter(|(_, b)| b.state != State::Dead)
            .map(|(i, b)| (i, dist(b.p, p) - b.len() * 0.45))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, d)) = bear.filter(|&(_, d)| d < reach) {
            let _ = d;
            let mut rng = self.rng.clone();
            let mut env = Env {
                water,
                moss,
                rng: &mut rng,
                ev,
                size,
                tuns: self.tuns,
                eat: self.eat,
            };
            self.bears[i].nudge(p, &mut env);
            self.rng = rng;
            return true;
        }
        if let Some(r) = self
            .rotifers
            .iter_mut()
            .find(|r| touches(r, p, reach + 20.0))
        {
            r.nudge(ev, x);
            return true;
        }
        if let Some(w) = self
            .worms
            .iter_mut()
            .find(|w| w.pts.iter().any(|q| dist(*q, p) < reach + 10.0))
        {
            w.nudge(ev, x);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_opening_has_its_cast_and_runs_without_trouble() {
        let size = [1200.0, 2600.0];
        let mut moss = Moss::new(size[0], size[1], 9);
        let mut water = Water::new(size[0], size[1]);
        let mut life = Life::new(size, &mut moss, &water, 4);
        assert!(life.bears.iter().any(|b| b.state == State::Feed));
        assert!(life.bears.iter().any(|b| b.state == State::Tun));
        assert!(life.bears.iter().any(|b| b.kind == Kind::Mil));
        let mut ev = Vec::new();
        for i in 0..1800 {
            let suns = if i % 300 < 60 {
                vec![[600.0, 1300.0]]
            } else {
                vec![]
            };
            water.step(1.0 / 30.0, &suns);
            moss.step(&water, 1.0 / 30.0);
            life.step(1.0 / 30.0, &water, &mut moss, &mut ev, size);
        }
        assert!(ev.iter().any(|e| matches!(e, Event::Step { .. })));
        assert!(ev.iter().any(|e| matches!(e, Event::Pierce { .. })));
        for b in &life.bears {
            assert!(b.p[0].is_finite() && b.p[1].is_finite());
        }
    }
}
