//! How a goat decides what to do next, and starts each step of its way: up the trunk and along the
//! branches to the nearest fruit no other goat is after (spreading through the tree), down again when it
//! is full or when there is grass below, out to fruit that has fallen, or a while browsing the leaves.

use crate::herd::{dist, Act, At, Herd, Step, BARE, GROUND, REACH};
use crate::tree::{Tree, FORK};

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
        if in_tree && (full || !self.on[BARE]) {
            self.plan_down(tree, i);
        } else if !in_tree && full {
            let x = self.lie_spot(i);
            self.goats[i].route.extend([Step::Walk(x), Step::Lie]);
        } else if !in_tree && !self.on[BARE] {
            let g = &mut self.goats[i];
            let x = (g.pos[0] + g.rng.signed() * 0.9).clamp(GROUND.0, GROUND.1);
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
            let crowd = self.crowd(tree.at(n), i);
            if crowd == 0 && self.goats[i].rng.unit() < 0.6 {
                let g = &mut self.goats[i];
                let until = t + g.rng.range(1.0, 2.5);
                g.act = Act::Leaves { node: n, until };
                return;
            }
            // or off along the branches to where no other goat is
            if let Some(to) = self.quiet_perch(tree, i) {
                let mut path = std::mem::take(&mut self.scratch);
                tree.path(n, to, &mut path);
                let g = &mut self.goats[i];
                g.route.extend(path.iter().map(|&p| Step::Node(p)));
                self.scratch = path;
                g.act = Act::Stand { until: t + 0.2 };
                return;
            }
        }
        let g = &mut self.goats[i];
        g.act = Act::Stand {
            until: t + g.rng.range(0.6, 1.6),
        };
    }

    /// How many other goats are within a metre of `p`.
    fn crowd(&self, p: [f64; 2], me: usize) -> usize {
        self.goats
            .iter()
            .enumerate()
            .filter(|&(j, g)| j != me && dist(g.pos, p) < 1.0)
            .count()
    }

    /// Of a few perches picked at random, the one with fewest goats about it.
    fn quiet_perch(&mut self, tree: &Tree, i: usize) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for _ in 0..5 {
            let n = FORK + (self.goats[i].rng.bits() as usize) % (tree.nodes.len() - FORK);
            let node = &tree.nodes[n];
            if node.w < 0.06 || node.rest[0].abs() > 2.2 || node.out < 0.25 {
                continue;
            }
            let c = self.crowd(tree.at(n), i);
            if best.is_none_or(|b| c < b.1) {
                best = Some((n, c));
            }
        }
        best.map(|b| b.0)
    }

    fn lie_spot(&mut self, i: usize) -> f64 {
        let g = &mut self.goats[i];
        let side = if g.pos[0] >= 0.0 { 1.0 } else { -1.0 };
        side * g.rng.range(1.0, 2.2)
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
        let best = self
            .drops
            .iter_mut()
            .filter(|d| d.landed.is_some() && !d.claimed && d.p[0].abs() < GROUND.1)
            .min_by(|a, b| (a.p[0] - x).abs().total_cmp(&(b.p[0] - x).abs()));
        let Some(d) = best else { return false };
        d.claimed = true;
        let (id, dx) = (d.id, d.p[0]);
        let g = &mut self.goats[i];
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
            .map(|(k, f)| {
                // nearest, but not where other goats already are: they spread through the tree
                let q = tree.at(f.node);
                let crowd = self.goats.iter().filter(|g| dist(g.pos, q) < 1.0).count() as f64;
                (dist(q, p) + 2.5 * crowd, k)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, k)) = best else { return false };
        self.fruit[k].claimed = true;
        let id = self.fruit[k].id;
        let target = self.stand_for(tree, self.fruit[k].node, i);
        let mut path = std::mem::take(&mut self.scratch);
        let g = &mut self.goats[i];
        match g.at {
            At::Node(n) => tree.path(n, target, &mut path),
            At::Ground => {
                let side = if g.pos[0] >= 0.0 { 1.0 } else { -1.0 };
                g.route.extend([Step::Walk(0.55 * side), Step::Node(1)]);
                tree.path(1, target, &mut path);
            }
        }
        g.route.extend(path.iter().map(|&n| Step::Node(n)));
        g.route.push(Step::Eat(id));
        self.scratch = path;
        true
    }

    /// Where to stand for fruit on `node`: a branch that bears a goat, nearer the trunk if another is there.
    fn stand_for(&self, tree: &Tree, node: usize, me: usize) -> usize {
        let mut n = node;
        while tree.nodes[n].w < 0.06 {
            match tree.nodes[n].parent {
                Some(p) => n = p,
                None => break,
            }
        }
        for _ in 0..2 {
            let taken = self
                .goats
                .iter()
                .enumerate()
                .any(|(j, g)| j != me && g.at == At::Node(n));
            match tree.nodes[n].parent {
                Some(p) if taken && p > FORK => n = p,
                _ => break,
            }
        }
        n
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
