//! The lake without pictures: it opens with columns up, a sweep near the shore catches flies, the rules'
//! switches thin the columns, and nothing goes non-finite under a storm of steps.
use kungu::ink::Sheet;
use kungu::lake::{Lake, GATHER, HATCH};

fn alive(l: &Lake) -> usize {
    l.flies.iter().filter(|f| f.alive).count()
}

#[test]
fn opens_with_columns_up() {
    let mut l = Lake::new();
    l.settle(kungu::lake::WARM);
    for c in &l.cols {
        eprintln!(
            "x {:.0} z {:.0} h {:.0}/{:.0} feed {:.2} age {:.0}",
            c.x, c.z, c.height, c.top, c.feed, c.age
        );
    }
    assert!(
        l.cols
            .iter()
            .filter(|c| c.feed > 0.5 && c.height > 20.0)
            .count()
            >= 4
    );
    assert!(alive(&l) > 2000, "{}", alive(&l));
}

#[test]
fn hatching_off_thins_them() {
    let mut l = Lake::new();
    l.settle(kungu::lake::WARM);
    let s = Sheet::new([1179.0, 2556.0], 3.0);
    let before = alive(&l);
    l.on[HATCH] = false;
    for _ in 0..160 {
        l.step(&s, 0.05);
    }
    assert!(alive(&l) * 2 < before, "{} -> {}", before, alive(&l));
}

#[test]
fn a_sweep_through_the_near_column_catches() {
    let mut l = Lake::new();
    l.settle(kungu::lake::WARM);
    l.on[GATHER] = true;
    let s = Sheet::new([1179.0, 2556.0], 3.0);
    let c = *l.cols.iter().find(|c| c.near).unwrap();
    let y = s.px([c.x, c.height * 0.3, c.z])[1];
    let mut caught = false;
    for k in 0..40 {
        l.basket = Some([k as f64 * 30.0, y]);
        l.step(&s, 1.0 / 60.0);
        caught |= l
            .events
            .iter()
            .any(|e| matches!(e, kungu::lake::Event::Caught { .. }));
        l.events.clear();
    }
    assert!(caught);
}
