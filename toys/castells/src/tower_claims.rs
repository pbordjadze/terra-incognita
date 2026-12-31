//! Who a tower goes to: a save wins it, a finger held still or none does not.
use super::*;

/// Rounds with seat 1 holding a finger still at the left from the start and seat 2 aiming (a finger down
/// on the right when the tower leans that way, lifted when it leans back): how many each was crowned.
fn crowns(rounds: u64) -> [usize; 3] {
    let mut won = [0; 3];
    for seed in 0..rounds {
        let mut c = Castell::new(seed * 13 + 5);
        c.down(1, -3.4, 1);
        c.form();
        let (mut aim, mut away) = (false, 0.0);
        for _ in 0..(120 * 60) {
            let dt = 1.0 / 60.0;
            if !aim && c.standing() && c.lean > 0.0 && c.over_by() > 0.15 {
                c.down(2, 3.4, 2);
                (aim, away) = (true, 0.0);
            } else if aim {
                away = if c.lean < 0.0 { away + dt } else { 0.0 };
                if away > 0.3 {
                    c.up(2);
                    aim = false;
                }
            }
            c.run(dt);
            if let Some(o) = c.over() {
                if let (
                    crate::game::Outcome::Descarregat(_) | crate::game::Outcome::Carregat(_),
                    Some(w),
                ) = (o, c.crown)
                {
                    won[w as usize] += 1;
                }
                break;
            }
        }
    }
    won
}

#[test]
fn a_save_wins_the_tower_and_standing_there_does_not() {
    let won = crowns(60);
    assert_eq!(won[0], 0, "nobody played seat 0: {won:?}");
    assert_eq!(won[1], 0, "a finger held still claims nothing: {won:?}");
    assert!(
        won[2] >= 8,
        "the seat catching the lean wins towers: {won:?}"
    );
}
