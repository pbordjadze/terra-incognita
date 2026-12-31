//! Rounds, sides and scores: the kit's seats and rounds (`toy_kit::seats`, `toy_kit::rounds`), and the
//! little this toy adds to them: a seat's directions on the screen, the margin its edge keeps clear, and
//! the name its plans call it by.
//!
//! A round is one swarm choosing: it ends when the swarm lifts off for a box, a point to that box's seat
//! (`Outcome::Seat`). Four seats always, one box at each edge: a box with no one at it is the bees' own,
//! and it can win as any player's can. First to three combs wins the match.

pub use toy_kit::rounds::{Event, Match, Outcome, Play, Rules, Stage};
pub use toy_kit::seats::{Edge, Seat, Seats};

/// The seat's "up" on the screen: from its edge toward the middle.
pub fn up(s: &Seat) -> [f64; 2] {
    s.edge.up()
}

/// The seat's "right" on the screen: along its edge, to that player's right hand.
pub fn right(s: &Seat) -> [f64; 2] {
    let a = s.angle();
    [a.cos(), a.sin()]
}

/// The middle of the seat's own stretch of the screen's edge (points).
pub fn edge_middle(s: &Seat) -> [f64; 2] {
    s.to_screen([s.size()[0] * 0.5, 0.0])
}

/// What each edge keeps clear (points): the status bar and the info mark at the top, the home bar at the
/// bottom, the system's back swipe on the left.
pub fn clear(e: Edge) -> f64 {
    match e {
        Edge::Bottom => 26.0,
        Edge::Right => 12.0,
        Edge::Top => 58.0,
        Edge::Left => 20.0,
    }
}

/// The edge's name, as plans and anchors call a seat.
pub fn name(e: Edge) -> &'static str {
    match e {
        Edge::Bottom => "bottom",
        Edge::Right => "right",
        Edge::Top => "top",
        Edge::Left => "left",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seats_frame_turns_with_it() {
        let s = Seats::facing(4, [400.0, 800.0]);
        for seat in s.iter() {
            let (u, r) = (up(seat), right(seat));
            let m = edge_middle(seat);
            let a = seat.to_screen([seat.size()[0] * 0.5 + 10.0, 20.0]);
            // ten to the player's right and twenty in, by the frame's own vectors
            let b = [
                m[0] + r[0] * 10.0 + u[0] * 20.0,
                m[1] + r[1] * 10.0 + u[1] * 20.0,
            ];
            assert!(
                (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9,
                "{:?}",
                seat.edge
            );
        }
    }
}
