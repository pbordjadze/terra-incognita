use super::*;

fn down(id: u64, x: f64, y: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase: Phase::Down,
        x,
        y,
        t: 0.0,
    }
}

fn close(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
}

#[test]
fn every_point_of_the_screen_is_one_seat() {
    for n in 1..=MOST {
        for size in [[390.0, 844.0], [844.0, 390.0], [1024.0, 1366.0], [1.0, 1.0]] {
            let s = Seats::facing(n, size);
            assert_eq!(s.len(), n);
            for i in 0..40 {
                for j in 0..40 {
                    let p = [
                        size[0] * (i as f64 + 0.5) / 40.0,
                        size[1] * (j as f64 + 0.5) / 40.0,
                    ];
                    let holding = s.iter().filter(|seat| seat.contains(p)).count();
                    assert_eq!(holding, 1, "{n} seats {size:?} at {p:?}");
                }
            }
        }
    }
}

#[test]
fn a_seats_own_frame_goes_there_and_back() {
    for n in 1..=MOST {
        for size in [[390.0, 844.0], [844.0, 390.0]] {
            for seat in Seats::facing(n, size).iter() {
                let [a, d] = seat.size();
                for q in [[0.0, 0.0], [a * 0.3, d * 0.7], [a, d]] {
                    assert!(close(seat.to_local(seat.to_screen(q)), q));
                }
                // the seat's frame covers its rect: its middle is the middle of its frame
                assert!(close(seat.to_screen([a * 0.5, d * 0.5]), seat.middle()));
                // y = 0 is on its own edge; +y goes toward the middle of the screen
                let edge = seat.to_screen([a * 0.5, 0.0]);
                let inner = seat.to_screen([a * 0.5, 1.0]);
                let up = seat.edge.up();
                assert!(
                    close([inner[0] - edge[0], inner[1] - edge[1]], up),
                    "{:?}",
                    seat.edge
                );
            }
        }
    }
}

#[test]
fn a_players_left_is_on_their_left() {
    // the player at the top faces down the screen: their left hand is the screen's right
    let s = Seats::facing(2, [400.0, 800.0]);
    let (bottom, top) = (s.seat(0), s.seat(1));
    assert_eq!((bottom.edge, top.edge), (Edge::Bottom, Edge::Top));
    assert!(bottom.to_screen([0.0, 0.0])[0] < 1.0);
    assert!(top.to_screen([0.0, 0.0])[0] > 399.0);
    // on its side, the two sit at the short ends
    let s = Seats::facing(2, [800.0, 400.0]);
    let edges: Vec<Edge> = s.iter().map(|x| x.edge).collect();
    assert_eq!(edges, vec![Edge::Right, Edge::Left]);
    assert_eq!(s.seat(0).size(), [400.0, 400.0]);
}

#[test]
fn a_finger_keeps_its_seat_until_it_lifts() {
    let mut s = Seats::facing(2, [400.0, 800.0]);
    assert_eq!(s.finger(&down(1, 200.0, 700.0)), Some(0));
    assert_eq!(s.finger(&down(2, 200.0, 100.0)), Some(1));
    let mv = PointerEvent {
        phase: Phase::Move,
        y: 50.0,
        ..down(1, 200.0, 50.0)
    };
    assert_eq!(
        s.finger(&mv),
        Some(0),
        "dragged into the other half, still the first's"
    );
    assert_eq!((s.down_in(0), s.down_in(1)), (1, 1));
    let up = PointerEvent {
        phase: Phase::Up,
        ..mv
    };
    assert_eq!(s.finger(&up), Some(0));
    assert_eq!(s.down_in(0), 0);
    assert_eq!(s.finger(&down(3, f64::NAN, 10.0)), None);
    s.set_count(1);
    assert_eq!(s.down_in(1), 0, "a seat that went lets its fingers go");
}

#[test]
fn the_screens_far_edges_are_someones() {
    for n in 1..=MOST {
        let s = Seats::facing(n, [331.0, 977.0]);
        for p in [
            [331.0, 977.0],
            [0.0, 976.99999999999],
            [165.0, 977.0],
            [331.0, 0.0],
        ] {
            assert!(s.at(p).is_some(), "{n} seats at {p:?}");
        }
        assert!(s.at([332.0, 10.0]).is_none());
    }
}
