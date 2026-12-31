//! Who wins a tower, without pictures: rounds of the castell played by a few kinds of seat, and how often
//! each kind's seat is crowned (the enxaneta's hand up while that seat's hands held it best where it
//! leaned), how often it falls, and how often it is nobody's. To tune `tower::CLAIM` and the claims.
//! `cd toys && cargo run --release -p castells --example claims [-- <rounds a lineup>]`
//!
//! The kinds: **idle** (never touches), **holder** (one finger held still at a side of the pinya from the
//! start), **both** (two fingers, one each side, held from the start), **masher** (taps one side eight times a
//! second), **replacer** (one finger at a side, lifted and put back every three seconds, as the playtest's
//! holder), **aimer** (a person watching: when the tower leans toward their side they put a finger down
//! there and hold it; when it has leaned away a second and a half they lift it).
use castells::game::Outcome;
use castells::tower::{Castell, Stage};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Idle,
    Holder,
    Both,
    Masher,
    Aimer,
    Replacer,
}

struct Seat {
    kind: Kind,
    /// the side of the pinya the seat plays from (-1 left, 1 right)
    side: f64,
    down: Vec<(u64, f64)>,
    away: f64,
    next: f64,
}

fn play(c: &mut Castell, seats: &mut [Seat], k: usize, t: f64, dt: f64) {
    let s = &mut seats[k];
    let id = |n: u64| (k as u64) * 100 + n;
    match s.kind {
        Kind::Idle => {}
        Kind::Holder | Kind::Both => {
            if s.down.is_empty() && t > 0.2 {
                c.down(id(1), 3.4 * s.side, k as u8);
                s.down.push((id(1), t));
                if s.kind == Kind::Both {
                    c.down(id(2), -3.4 * s.side, k as u8);
                    s.down.push((id(2), t));
                }
            }
        }
        Kind::Masher => {
            if let Some(&(i, at)) = s.down.first() {
                if t - at > 0.06 {
                    c.up(i);
                    s.down.clear();
                    s.next = t + 0.065;
                }
            } else if t >= s.next {
                c.down(id(1), 3.4 * s.side, k as u8);
                s.down.push((id(1), t));
            }
        }
        Kind::Replacer => {
            if let Some(&(i, at)) = s.down.first() {
                if t - at > 2.9 {
                    c.up(i);
                    s.down.clear();
                    s.next = t + 0.1;
                }
            } else if t >= s.next {
                c.down(id(1), 3.4 * s.side, k as u8);
                s.down.push((id(1), t));
            }
        }
        Kind::Aimer => {
            let toward = c.lean * s.side > 0.0 && c.over_by() > 0.15;
            if s.down.is_empty() {
                if toward && c.standing() {
                    c.down(id(1), 3.4 * s.side, k as u8);
                    s.down.push((id(1), t));
                    s.away = 0.0;
                }
            } else {
                s.away = if c.lean * s.side < 0.0 {
                    s.away + dt
                } else {
                    0.0
                };
                if s.away > 0.3 {
                    c.up(id(1));
                    s.down.clear();
                }
            }
        }
    }
}

fn lineup(kinds: &[Kind], rounds: u64) {
    let mut crowned = vec![0usize; kinds.len()];
    let (mut fell, mut nobody) = (0, 0);
    let mut secs = 0.0;
    for seed in 0..rounds {
        let mut c = Castell::new(seed * 13 + 5);
        let mut seats: Vec<Seat> = kinds
            .iter()
            .enumerate()
            .map(|(i, &kind)| Seat {
                kind,
                side: if i % 2 == 0 { -1.0 } else { 1.0 },
                down: Vec::new(),
                away: 0.0,
                next: 0.0,
            })
            .collect();
        c.form();
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        while t < 200.0 {
            for k in 0..seats.len() {
                play(&mut c, &mut seats, k, t, dt);
            }
            c.run(dt);
            t += dt;
            if let Some(o) = c.over() {
                match (o, c.crown) {
                    (Outcome::Descarregat(_) | Outcome::Carregat(_), Some(w)) => {
                        crowned[w as usize] += 1
                    }
                    (Outcome::Descarregat(_) | Outcome::Carregat(_), None) => nobody += 1,
                    _ => fell += 1,
                }
                break;
            }
            if c.stage == Stage::Done {
                break;
            }
        }
        secs += t;
    }
    let k = rounds as f64;
    let names: Vec<String> = kinds.iter().map(|k| format!("{k:?}")).collect();
    let won: Vec<String> = crowned
        .iter()
        .map(|&n| format!("{:3.0}%", 100.0 * n as f64 / k))
        .collect();
    println!(
        "{:32} crowned {}  nobody's {:3.0}%  fell {:3.0}%  {:4.1} s",
        names.join(" v "),
        won.join(" "),
        100.0 * nobody as f64 / k,
        100.0 * fell as f64 / k,
        secs / k
    );
}

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    use Kind::*;
    for l in [
        vec![Idle, Idle, Idle],
        vec![Holder, Idle, Idle],
        vec![Holder, Holder, Idle],
        vec![Both, Idle, Idle],
        vec![Masher, Idle, Idle],
        vec![Masher, Masher, Masher],
        vec![Aimer, Idle, Idle],
        vec![Aimer, Holder, Idle],
        vec![Holder, Aimer, Idle],
        vec![Aimer, Both, Idle],
        vec![Aimer, Masher, Idle],
        vec![Aimer, Aimer, Holder],
        vec![Replacer, Idle, Idle],
        vec![Aimer, Replacer, Idle],
        vec![Replacer, Replacer, Replacer],
    ] {
        lineup(&l, n);
    }
}
