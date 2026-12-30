//! How a goat decides what to do next, and starts each step of its way: up the trunk and along the
//! branches to the nearest fruit no other goat is after (spreading through the tree), down again when it
//! is full or when there is grass below, out to fruit that has fallen, or a while browsing the leaves.

use crate::herd::{apart, dist, Act, At, Herd, Step, BARE, FIELD, GROUND, REACH};
use crate::tree::Tree;

/// The marks on the stage's floor where a goat on the ground stands, lies or grazes: two rows of three,
/// well apart along each and a goat's height and more between the rows, so goats on them never run
/// together. A goat that finds none clear stays up the tree.
pub(crate) const MARKS: [[f64; 2]; 6] = [
    [-1.75, -0.95],
    [0.0, -1.0],
    [1.75, -0.97],
    [-1.75, -1.88],
    [0.0, -1.94],
    [1.75, -1.86],
];

impl Herd {
    /// What goat `i` does next: the rest of its route, or a new plan.
    pub(crate) fn next(&mut self, tree: &Tree, i: usize) {
        if !self.goats[i].route.is_empty() {
            let step = self.goats[i].route.remove(0);
            self.take(tree, i, step);
            return;
        }
        let in_tree = matches!(self.goats[i].at, At::Node(_));
        let full = self.goats[i].fed >= self.goats[i].full;
        if in_tree && (full || !self.on[BARE]) && self.free_mark(i) {
            self.plan_down(tree, i);
        } else if !in_tree && full {
            let x = self.lie_spot(i);
            self.goats[i].route.extend([Step::Walk(x), Step::Lie]);
        } else if !in_tree && !self.on[BARE] {
            // where it is clear of the others, it mostly grazes on where it stands
            let here = self.goats[i].pos;
            if self.room(i, here) >= 1.0 && self.goats[i].rng.unit() < 0.8 {
                let g = &mut self.goats[i];
                // now and then turning about to the grass on its other side
                if g.rng.unit() < 0.3 {
                    g.face = -g.face;
                }
                g.route.push(Step::Graze);
                let t = self.t;
                g.act = Act::Stand { until: t };
                return;
            }
            let (x, lane) = self.ground_spot(i, 0.9);
            let g = &mut self.goats[i];
            g.lane = lane;
            g.route.extend([Step::Walk(x), Step::Graze]);
        } else if (in_tree || !self.plan_pick(i)) && !self.plan_fruit(tree, i) {
            self.idle(tree, i);
            return;
        }
        let t = self.t;
        self.goats[i].act = Act::Stand { until: t };
    }

    /// Nothing ripe: browse the leaves where it is, or stand and look about.
    fn idle(&mut self, tree: &Tree, i: usize) {
        let t = self.t;
        if let At::Node(n) = self.goats[i].at {
            let crowded = self.taken(tree, tree.at(n), i);
            // it browses the leaves only where it can stand: a perch, wood under all its hooves
            let seat = self.perch.contains(&n);
            if seat && !crowded && self.goats[i].rng.unit() < 0.6 {
                let g = &mut self.goats[i];
                let until = t + g.rng.range(1.0, 2.5);
                g.act = Act::Leaves { node: n, until };
                return;
            }
            // or off along the branches to where no other goat is; not standing about where the wood
            // won't take its hooves, it goes down if there is nowhere to go
            let perch = self.quiet_perch(tree, i);
            if perch.is_none() && !seat {
                self.plan_down(tree, i);
                self.goats[i].act = Act::Stand { until: t + 0.2 };
                return;
            }
            if let Some(to) = perch {
                let mut path = std::mem::take(&mut self.scratch);
                tree.path(n, to, &mut path);
                let g = &mut self.goats[i];
                g.route.extend(path.iter().map(|&p| Step::Node(p)));
                self.scratch = path;
                g.act = Act::Stand { until: t + 0.2 };
                return;
            }
        }
        if self.goats[i].at == At::Ground && self.goats[i].rng.unit() < 0.4 {
            // nothing to climb for: a few steps about the ground
            let (x, lane) = self.ground_spot(i, 0.6);
            let g = &mut self.goats[i];
            g.lane = lane;
            g.act = Act::Walk { to: x };
            return;
        }
        let g = &mut self.goats[i];
        g.act = Act::Stand {
            until: t + g.rng.range(0.6, 2.4),
        };
    }

    /// Whether another goat is at `p`, or on its way there: two would run together into one shadow.
    pub(crate) fn taken(&self, tree: &Tree, p: [f64; 2], me: usize) -> bool {
        self.goats.iter().enumerate().any(|(j, g)| {
            if j == me {
                return false;
            }
            let bound = match g.act {
                Act::Hop {
                    to: At::Node(_), x, ..
                } => Some(x),
                _ => None,
            };
            let dest = g.route.iter().rev().find_map(|s| match s {
                Step::Node(n) => Some(*n),
                _ => None,
            });
            !apart(g.pos, p)
                || bound.is_some_and(|x| (x - p[0]).abs() < 1.05 && (g.pos[1] - p[1]).abs() < 1.2)
                || dest.is_some_and(|n| !apart(tree.at(n), p))
        })
    }

    /// Of a few open perches picked at random, one no other goat is at or bound for.
    fn quiet_perch(&mut self, tree: &Tree, i: usize) -> Option<usize> {
        if self.perch.is_empty() {
            return None;
        }
        for _ in 0..6 {
            let n = self.perch[(self.goats[i].rng.bits() as usize) % self.perch.len()];
            if !self.taken(tree, tree.at(n), i) {
                return Some(n);
            }
        }
        None
    }

    /// A place on the ground in front of the tree, near `x`'s side, away from the other goats there:
    /// one of the stage's marks if one near is clear, else the clearest of a few tried.
    fn ground_spot(&mut self, i: usize, spread: f64) -> (f64, f64) {
        let x0 = self.goats[i].pos[0];
        let jig = self.goats[i].rng.signed() * 0.3;
        let mark = MARKS
            .iter()
            .filter(|m| (m[0] - x0).abs() < 2.0 * spread + 0.6)
            .filter(|m| self.room(i, **m) >= 1.0)
            .min_by(|a, b| {
                ((a[0] - x0).abs() + jig * a[1]).total_cmp(&((b[0] - x0).abs() + jig * b[1]))
            });
        if let Some(m) = mark {
            return (m[0], m[1]);
        }
        let mut best = ([0.0, 0.0], -1.0);
        for _ in 0..12 {
            let g = &mut self.goats[i];
            let x =
                (g.pos[0] + g.rng.signed() * 2.0 * spread).clamp(GROUND.0 + 0.1, GROUND.1 - 0.1);
            let p = [x, g.rng.range(FIELD.0, FIELD.1)];
            let room = self.room(i, p);
            if room > best.1 {
                best = (p, room);
            }
        }
        (best.0[0], best.0[1])
    }

    /// How clear `p` on the ground is of the other goats there or bound there (where each is and where it
    /// is walking to), in goat-widths: under 1, two shadows would run together.
    fn room(&self, me: usize, p: [f64; 2]) -> f64 {
        let far = |q: [f64; 2]| ((q[0] - p[0]).abs() / 1.3).max((q[1] - p[1]).abs() / 0.88);
        self.goats
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != me)
            .map(|(_, o)| {
                let going =
                    o.at == At::Ground || o.route.iter().any(|s| matches!(s, Step::Walk(_)));
                // a goat walking by doesn't hold the place it is passing
                let here = if o.at == At::Ground && !matches!(o.act, Act::Walk { .. }) {
                    far(o.pos)
                } else {
                    f64::MAX
                };
                let there = if going {
                    far([o.bound_x(), o.lane])
                } else {
                    f64::MAX
                };
                here.min(there)
            })
            .fold(f64::MAX, f64::min)
    }

    /// Whether any mark on the ground is clear for goat `i`.
    fn free_mark(&self, i: usize) -> bool {
        MARKS.iter().any(|m| self.room(i, *m) >= 1.0)
    }

    fn lie_spot(&mut self, i: usize) -> f64 {
        let (x, lane) = self.ground_spot(i, 1.2);
        self.goats[i].lane = lane;
        x
    }

    /// Down to the ground: along the branches to the trunk, a leap down, then lie or graze.
    fn plan_down(&mut self, tree: &Tree, i: usize) {
        self.release(i);
        let x = self.lie_spot(i);
        let last = if self.goats[i].fed >= self.goats[i].full {
            Step::Lie
        } else {
            Step::Graze
        };
        let mut path = std::mem::take(&mut self.scratch);
        let g = &mut self.goats[i];
        if let At::Node(n) = g.at {
            tree.path(n, 1, &mut path);
            g.route.extend(path.iter().map(|&p| Step::Node(p)));
        }
        self.scratch = path;
        g.route.extend([Step::Down(x * 0.55), Step::Walk(x), last]);
    }

    /// Fallen fruit on the ground: walk to the nearest no one is after.
    fn plan_pick(&mut self, i: usize) -> bool {
        let x = self.goats[i].pos[0];
        // not where another goat on the ground is or is going: two would run together into one shadow
        let best = self
            .drops
            .iter()
            .enumerate()
            .filter(|(_, d)| d.landed.is_some() && !d.claimed && d.p[0].abs() < GROUND.1 - 0.4)
            .filter(|(_, d)| self.room(i, [d.p[0], d.floor]) >= 1.0)
            .min_by(|a, b| (a.1.p[0] - x).abs().total_cmp(&(b.1.p[0] - x).abs()))
            .map(|(k, _)| k);
        let Some(k) = best else { return false };
        let d = &mut self.drops[k];
        d.claimed = true;
        let (id, dx, floor) = (d.id, d.p[0], d.floor);
        let g = &mut self.goats[i];
        g.lane = floor;
        let side = if dx >= x { -1.0 } else { 1.0 };
        g.route
            .extend([Step::Walk(dx + side * 0.6 * g.size), Step::Pick(id)]);
        true
    }

    /// Off to the nearest ripe fruit no one else is after.
    fn plan_fruit(&mut self, tree: &Tree, i: usize) -> bool {
        let p = self.goats[i].pos;
        let kid = self.goats[i].size < 0.8;
        let best = self
            .fruit
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.claimed && f.ripe > 0.9 && (!kid || tree.nodes[f.node].out < 0.8))
            .filter_map(|(k, f)| {
                // nearest, but only where no other goat is or is going: they spread through the tree
                let n = self.stand_near(tree, f.node)?;
                let q = tree.at(n);
                let mine = self.goats[i].at == At::Node(n);
                (mine || !self.taken(tree, q, i)).then(|| (dist(q, p), k, n))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, k, target)) = best else {
            return false;
        };
        self.fruit[k].claimed = true;
        let id = self.fruit[k].id;
        let mut path = std::mem::take(&mut self.scratch);
        let g = &mut self.goats[i];
        match g.at {
            At::Node(n) => tree.path(n, target, &mut path),
            At::Ground => {
                let side = if g.pos[0] >= 0.0 { 1.0 } else { -1.0 };
                g.lane = 0.0;
                g.route.extend([Step::Walk(0.55 * side), Step::Node(1)]);
                tree.path(1, target, &mut path);
            }
        }
        g.route.extend(path.iter().map(|&n| Step::Node(n)));
        g.route.push(Step::Eat(id));
        self.scratch = path;
        true
    }

    /// Where to stand for fruit on twig `node`: the open perch nearest it, within a neck's reach.
    pub(crate) fn stand_near(&self, tree: &Tree, node: usize) -> Option<usize> {
        let f = tree.nodes[node].rest;
        self.perch
            .iter()
            .map(|&n| (dist(tree.nodes[n].rest, f), n))
            .filter(|&(d, _)| d < 1.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, n)| n)
    }

    /// Starts one step of a route.
    fn take(&mut self, tree: &Tree, i: usize, step: Step) {
        let t = self.t;
        let g = &mut self.goats[i];
        g.act = match step {
            Step::Walk(x) if g.at == At::Ground => Act::Walk {
                to: x.clamp(GROUND.0, GROUND.1),
            },
            Step::Walk(_) => Act::Stand { until: t },
            Step::Down(x) => {
                g.face = if x >= g.pos[0] { 1.0 } else { -1.0 };
                Act::Hop {
                    from: g.pos,
                    to: At::Ground,
                    x,
                    t,
                    dur: 0.6,
                }
            }
            Step::Eat(fruit) => Act::Browse {
                fruit,
                until: t + g.rng.range(1.0, 1.7),
            },
            Step::Pick(drop) => Act::Pick {
                drop,
                until: t + g.rng.range(1.0, 1.5),
            },
            Step::Lie => Act::Lie {
                until: t + g.rng.range(8.0, 12.0),
                spit: t + 1.0,
            },
            Step::Graze => Act::Graze {
                until: t + g.rng.range(1.5, 3.5),
            },
            Step::Node(n) => {
                self.hop_towards(tree, i, n);
                return;
            }
        };
    }

    fn hop_towards(&mut self, tree: &Tree, i: usize, n: usize) {
        let t = self.t;
        let g = &mut self.goats[i];
        // leap past nodes within reach: the farthest node of the route one leap can take
        let mut to = n.min(tree.nodes.len() - 1);
        while let Some(Step::Node(m)) = g.route.first().copied() {
            if m < tree.nodes.len() && dist(tree.at(m), g.pos) < REACH {
                to = m;
                g.route.remove(0);
            } else {
                break;
            }
        }
        let end = tree.at(to);
        let from = g.pos;
        if (end[0] - from[0]).abs() > 0.05 {
            g.face = (end[0] - from[0]).signum();
        }
        let d = dist(from, end);
        if d < 0.05 {
            g.at = At::Node(to);
            g.act = Act::Stand { until: t + 0.05 };
            return;
        }
        g.act = Act::Hop {
            from,
            to: At::Node(to),
            x: end[0],
            t,
            dur: 0.34 + 0.16 * d,
        };
    }
}
