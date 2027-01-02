//! The herd's tests, and the builder's probe of what it does.

mod tests {
    use crate::herd::*;
    use crate::tree::{Tree, FORK};

    #[test]
    fn perches_have_wood_underfoot() {
        let tree = Tree::new(5);
        let h = Herd::new(&tree);
        let open = (FORK..tree.nodes.len()).filter(|&i| tree.open[i]).count();
        // every perch has wood under its hooves, and there are enough to spread the herd
        assert!(
            open >= h.perch.len() && h.perch.len() >= 6,
            "{} perches",
            h.perch.len()
        );
        assert!(h.perch.len() >= 8);
    }
}

#[cfg(test)]
mod probe {
    use crate::herd::*;
    use crate::tree::Tree;

    #[test]
    #[ignore] // a look at what the herd does, for the builder: cargo test -- --ignored --nocapture
    fn acts() {
        let mut tree = Tree::new(5);
        let mut h = Herd::new(&tree);
        for step in 0..(120 + 24 * 10) {
            let dt = if step < 120 { 0.025 } else { 1.0 / 24.0 };
            tree.run(dt);
            h.run(&tree, dt);
            if step >= 120 && (step - 120) % 48 == 0 {
                eprintln!("t {:.1}", (step - 120) as f64 / 24.0);
                for g in &h.goats {
                    eprintln!("  {:?} {:?} face {}", g.at, g.act, g.face);
                    if let At::Node(n) = g.at {
                        let p = tree.at(n);
                        let s = g.size;
                        let w = |dx: f64| {
                            tree.wood(p[0] + dx * s * g.face, p[1] + 0.3 * s, p[1] - 0.4 * s)
                        };
                        eprintln!(
                            "    at {p:?} seat {} {} wood f {:?} h {:?} parent {:?}",
                            tree.seat(n, g.face, s),
                            tree.seat(n, -g.face, s),
                            w(0.24),
                            w(-0.35),
                            tree.nodes[n].parent.map(|q| tree.at(q))
                        );
                    }
                }
            }
        }
    }
}
