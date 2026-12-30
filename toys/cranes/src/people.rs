//! The roost's comings and goings: a new night (everyone in from the sky again), the water rule turned (the
//! near roost walking out onto the sand and back), and a person's crane coming into the roost and leaving
//! it, the roost's own crane on that place standing aside for it and coming back after.

use crate::roost::{landing_due, Act, Air, Crane, Roost, Who, BAR, CYCLE, DAWN_AT, WATER};

impl Roost {
    pub(crate) fn new_night(&mut self) {
        self.t -= CYCLE;
        self.night = self.night.wrapping_add(1);
        self.waves = 0;
        self.next_wave = DAWN_AT + 3.0;
        self.fliers.clear();
        self.coyote = None;
        let t = self.t;
        for c in &mut self.cranes {
            c.x = c.home[0];
            c.z = c.home[1];
            c.to = c.home;
            c.act = Act::Stand;
            c.bout = 0;
            c.stick = None;
            c.answer_in = -1.0;
            c.catch_in = -1.0;
            if c.who != Who::Wild && c.who != Who::Me {
                // a person's crane comes in with the others
                c.air = Air::Gone;
            }
        }
        self.settle_for(t);
        for i in 0..self.cranes.len() {
            if let Who::Other(_) = self.cranes[i].who {
                let due = landing_due(self.cranes[i].seed, false);
                let h = self.r.range(14.0, 40.0);
                self.cranes[i].air = Air::Landing {
                    h,
                    from: due - 6.0,
                    at: due,
                };
            }
        }
        self.walk_all();
    }

    /// The water rule turned: the near roost walks out of the channels onto the sand, or back.
    pub fn walk_all(&mut self) {
        let dry = !self.on[WATER];
        for c in &mut self.cranes {
            if c.who == Who::Wild || matches!(c.who, Who::Other(_)) {
                c.to = if dry && c.home[1] < 20.0 {
                    let z = BAR[0] + 0.4 + (c.seed % 997) as f32 / 997.0 * (BAR[1] - BAR[0] - 0.8);
                    [c.home[0] * z / c.home[1].max(1.0), z]
                } else {
                    c.home
                };
            }
            if !c.grounded() {
                c.x = c.to[0];
                c.z = c.to[1];
            }
        }
    }

    /// A person came: their crane glides in and lands in their place.
    pub fn arrive(&mut self, seat: u32, at: [f32; 2]) {
        if self.cranes.iter().any(|c| c.who == Who::Other(seat)) {
            return;
        }
        let mut c = Crane::new(at[0], at[1], Who::Other(seat), &mut self.r);
        let t = self.t as f32;
        // the roost's own crane on that place gives it up as theirs touches down, under its wings (or at
        // once, for those already here when the reader came: they are simply standing there)
        let same = |h: [f32; 2]| (h[0] - at[0]).abs() < 0.01 && (h[1] - at[1]).abs() < 0.01;
        let settled = self.age < 2.0;
        if let Some(w) = self
            .cranes
            .iter()
            .position(|o| o.who == Who::Wild && !o.aside && same(o.home))
        {
            self.cranes[w].aside = true;
            if settled || !self.cranes[w].grounded() {
                self.cranes[w].air = Air::Gone;
            }
        }
        if settled && self.t < DAWN_AT {
            c.air = Air::Ground;
        } else if self.t < DAWN_AT {
            c.air = Air::Landing {
                h: self.r.range(10.0, 22.0),
                from: t,
                at: t + 4.5,
            };
        } else {
            c.air = Air::Gone;
        }
        if !self.on[WATER] {
            let z = BAR[0] + 1.0;
            c.to = [at[0] * z / at[1].max(1.0), z];
            c.x = c.to[0];
            c.z = c.to[1];
        }
        self.cranes.push(c);
    }

    /// The roost's own crane standing where a person's has just touched down goes.
    pub(crate) fn make_room(&mut self, home: [f32; 2]) {
        let same = |h: [f32; 2]| (h[0] - home[0]).abs() < 0.01 && (h[1] - home[1]).abs() < 0.01;
        for c in &mut self.cranes {
            if c.who == Who::Wild && c.aside && same(c.home) {
                c.air = Air::Gone;
            }
        }
    }

    /// A person left: their crane goes up and away, quietly.
    pub fn depart(&mut self, seat: u32) {
        if let Some(i) = self.cranes.iter().position(|c| c.who == Who::Other(seat)) {
            // and the roost's own crane that gave the place up comes back down to it
            let at = self.cranes[i].home;
            let same = |h: [f32; 2]| (h[0] - at[0]).abs() < 0.01 && (h[1] - at[1]).abs() < 0.01;
            if let Some(w) = self
                .cranes
                .iter()
                .position(|o| o.who == Who::Wild && o.aside && same(o.home))
            {
                let t = self.t as f32;
                let back = self.t < DAWN_AT - 6.0;
                let h = self.r.range(10.0, 22.0);
                let c = &mut self.cranes[w];
                c.aside = false;
                if back {
                    c.x = c.to[0];
                    c.z = c.to[1];
                    c.act = Act::Stand;
                    c.air = Air::Landing {
                        h,
                        from: t + 1.0,
                        at: t + 6.0,
                    };
                }
            }
            if self.cranes[i].grounded() {
                crate::dawn::take_off(self, i, 0.6);
            }
            self.cranes.swap_remove(i);
            // (the mates are re-paired: the indices moved)
            crate::place::pair(&mut self.cranes);
        }
    }

    /// A call between people answered, a beat later, as the roost answers its own: the reader's call by the
    /// nearest people's cranes (two at most), a person's call by the reader's crane when it stands free (not
    /// more than once in four seconds, so a crowd's calls don't keep it calling). Both phones do the same, so
    /// the answer is seen alike on each: here theirs answers yours, there yours answers theirs.
    pub(crate) fn answer_people(&mut self, i: usize) {
        let (x, z, who) = (self.cranes[i].x, self.cranes[i].z, self.cranes[i].who);
        let free =
            |c: &Crane| c.grounded() && c.answer_in < 0.0 && !c.act.dancing() && c.act != Act::Call;
        match who {
            Who::Me => {
                let mut near: Vec<(f32, usize)> = (0..self.cranes.len())
                    .filter(|&j| {
                        matches!(self.cranes[j].who, Who::Other(_)) && free(&self.cranes[j])
                    })
                    .map(|j| ((self.cranes[j].x - x).hypot(self.cranes[j].z - z), j))
                    .collect();
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (k, &(_, j)) in near.iter().take(2).enumerate() {
                    self.cranes[j].answer_in = 0.55 + 0.35 * k as f32;
                }
            }
            Who::Other(_) => {
                if let Some(m) = self.cranes.iter_mut().find(|c| c.who == Who::Me) {
                    if free(m) && m.cool < -2.0 && !self.held {
                        m.answer_in = 0.55;
                    }
                }
            }
            Who::Wild => {}
        }
    }
}
