//! The game is honest (`rams::bots`): whole matches over many seeds, both seats, no GPU. A hammering,
//! idle or flailing thumb doesn't carry it, a player who has read the rules beats them, the ram's own side
//! answers them but loses to that player about as often as it wins, the bottom and top seats are even, and
//! rounds end with a winner.
//!
//!     cd toys && cargo test -p rams --test bots
use rams::bots::{match_of, matches, Tally, Thumb};
use rams::duel::LONGEST;
use Thumb::*;

const SEEDS: u64 = 12;

fn against(a: Thumb, b: Option<Thumb>) -> Tally {
    matches([Some(a), b], SEEDS)
}

#[test]
fn the_sensible_player_beats_the_dumb_thumbs() {
    for b in [Mash, Idle, Flail, Tapper, Holder] {
        let t = against(Sensible, Some(b));
        assert!(
            t.share(0) > 0.75 && t.matches[0] >= 3 * t.matches[1],
            "sensible v {b:?}: {t:?}"
        );
    }
}

#[test]
fn idle_never_beats_flail() {
    let t = against(Flail, Some(Idle));
    assert_eq!(t.matches[1], 0, "idle won a match: {t:?}");
    assert!(t.share(1) < 0.15, "idle won rounds: {t:?}");
}

#[test]
fn a_dumb_thumb_does_not_carry_it_against_the_rams_own_side() {
    for a in [Idle, Mash, Tapper, Holder, Flail] {
        let t = against(a, None);
        assert!(t.share(0) < 0.25, "{a:?} v the toy: {t:?}");
        // a ram shoved up its end catches on its lip, so a newcomer's round lasts long enough to read
        assert!(
            t.median() >= 4.0,
            "{a:?} v the toy, rounds too short: {t:?}"
        );
    }
}

#[test]
fn one_person_alone_wins_with_effort_and_a_first_try_sometimes() {
    let t = against(Sensible, None);
    assert!(
        (0.35..0.8).contains(&t.share(0)),
        "sensible v the toy: {t:?}"
    );
    // the gesture tried blindly, hold and let go: some rounds, never most
    let t = against(Swiper, None);
    assert!((0.15..0.5).contains(&t.share(0)), "swiper v the toy: {t:?}");
}

#[test]
fn bottom_and_top_are_even() {
    for a in [Some(Flail), Some(Sensible), Some(Swiper), None] {
        let mut all = Tally::default();
        for seed in 1..=4 * SEEDS {
            all.add(&match_of([a, a], seed));
        }
        assert!(
            (0.38..0.62).contains(&all.share(0)),
            "{a:?} in both seats: {all:?}"
        );
    }
}

#[test]
fn rounds_end_with_a_winner_before_the_cap() {
    let mut all = Tally::default();
    for (a, b) in [
        (Some(Sensible), Some(Sensible)),
        (Some(Flail), Some(Flail)),
        (Some(Mash), Some(Mash)),
        (Some(Sensible), None),
        (None, None),
    ] {
        all.add(&matches([a, b], SEEDS));
    }
    assert!(
        all.draws * 50 <= all.rounds(),
        "draws {} of {}",
        all.draws,
        all.rounds()
    );
    assert!(all.longest() < 2.0 * LONGEST, "longest {}", all.longest());
    assert!(
        all.lengths.iter().filter(|&&l| l < 1.5).count() * 20 <= all.lengths.len(),
        "rounds over before they're read"
    );
}
