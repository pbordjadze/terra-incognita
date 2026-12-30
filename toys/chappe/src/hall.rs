//! The Diorama's lights for one moment of the line (`cloth::Hall`): which coloured screens the skylight and
//! the back windows pass through, as the day goes, as mist comes, and when a dispatch arrives; and where the
//! moving pieces stand.

use crate::cloth::{Hall, Piece};
use crate::line::{Keep, World};
use crate::scene::{Layout, HORIZON};
use crate::sky;

/// The readers' colours, a seat each, the same on every phone: amber, madder rose, Prussian blue, verdigris.
pub const SEAT_COLOURS: [[f32; 3]; 4] = [
    [0.96, 0.66, 0.26],
    [0.93, 0.4, 0.44],
    [0.4, 0.56, 0.96],
    [0.46, 0.8, 0.56],
];

pub fn colour(seat: u8) -> [f32; 3] {
    SEAT_COLOURS[seat as usize % SEAT_COLOURS.len()]
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn scale3(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// How strong a dispatch's arrival light is, `s` seconds into it: up over a second and a half, held, down.
fn arrival(s: f64, len: f64) -> f32 {
    let up = (s / 1.5).clamp(0.0, 1.0);
    let down = ((len - s) / 2.5).clamp(0.0, 1.0);
    let x = up.min(down) as f32;
    x * x * (3.0 - 2.0 * x)
}

/// What one phone shows of the line.
pub struct Look<'a> {
    pub world: &'a World,
    pub at: &'a Layout,
    pub mine: usize,
    /// The reader's seat in a room (None alone), and the last seat to keep each station.
    pub seat: Option<u8>,
    pub last: &'a [u8],
    pub time: f32,
    pub ppp: f32,
    /// The hall turning to another tableau (0 to 1: dark).
    pub turn: f32,
    /// The manipulator's pieces as drawn (radians), and the seat this phone last had (its colour stays).
    pub hand: [f32; 3],
    pub was_seat: u8,
}

pub fn hall(k: &Look) -> Hall {
    let w = k.world;
    let l = w.light();
    let s = sky::sun(w.clock);
    // the skylight: white at midday, rose at the ends of the day, through a grey screen as mist comes
    let low_sun = 1.0 - (s * (1.0 - s) * 4.0).clamp(0.0, 1.0);
    let mut front = mix3([1.04, 1.0, 0.94], [1.02, 0.8, 0.62], low_sun * 0.8);
    let near_mist = [
        k.mine.checked_sub(1).map(|g| w.mist(g)).unwrap_or(0.0),
        w.mist(k.mine.min(sky::GAPS - 1)),
    ];
    let mist = near_mist[0].max(near_mist[1]);
    front = mix3(front, [0.82, 0.84, 0.86], mist * 0.55);
    // at night the skylight is all but shut, a little moonlight left through a blue screen
    front = mix3(
        scale3([0.55, 0.62, 0.85], 0.14),
        scale3(front, 0.14 + 0.86 * l),
        l.sqrt(),
    );
    // the back windows: shut by day; at dusk and dawn through a red screen, at night a blue one
    let glow = (1.0 - ((l - 0.45).abs() / 0.35).min(1.0)) * 0.7;
    let mut back = mix3([0.3, 0.32, 0.44], [0.95, 0.5, 0.3], (glow / 0.7).min(1.0));
    back = scale3(back, (1.0 - l) * 1.9 + glow);
    let lamps = (1.0 - l / 0.6).clamp(0.0, 1.0);
    // a dispatch come whole: the sun's shafts from behind the clouds over Paris's side, for as long as the
    // line salutes; one come wrong: the skylight dims a moment
    let mut rays = [0.0f32; 3];
    let since = w.clock - w.arrived_at;
    if (0.0..crate::line::PAYOFF).contains(&since) {
        let a = arrival(since, crate::line::PAYOFF);
        if w.whole {
            rays = scale3([1.0, 0.78, 0.46], a * 1.25);
            front = scale3(front, 1.0 - 0.25 * a);
        } else {
            front = scale3(front, 1.0 - 0.2 * a);
        }
    }
    let at = k.at;
    let mut tw = [Piece::default(); 6];
    for seen in at.seen(k.mine) {
        tw[seen.slot] = piece(k, &seen);
    }
    let gap = |rel: i32| -> f32 {
        let g = k.mine as i32 + rel;
        if g < 0 || g >= sky::GAPS as i32 {
            0.0
        } else {
            w.mist(g as usize)
        }
    };
    tw[crate::scene::HAND_SLOT] = hand(k);
    Hall {
        time: k.time,
        ppp: k.ppp,
        lf: [front[0], front[1], front[2], mist * 0.5],
        lb: [back[0], back[1], back[2], 0.0],
        lr: [rays[0], rays[1], rays[2], at.x0],
        sun: [at.x0 + at.fw * 0.24, at.h * 0.15, at.fw, 0.5],
        mist: [gap(-1), gap(0), gap(-2), gap(1)],
        tally: [w.today as f32, lamps, k.turn, at.h * HORIZON],
        tw,
    }
}

fn piece(k: &Look, seen: &crate::scene::Seen) -> Piece {
    let w = k.world;
    let t = &w.towers[seen.tower];
    let clock = w.clock;
    let (col, up) = match t.keep {
        Keep::Seat(s) if k.seat.is_some() => {
            let up = ((clock - t.came) / 2.2).clamp(0.0, 1.0) as f32;
            (colour(s), up)
        }
        _ => {
            let since = clock - t.went;
            let up = if k.seat.is_some() || since < 3.5 {
                (1.0 - since / 3.5).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            (colour(k.last.get(seen.tower).copied().unwrap_or(0)), up)
        }
    };
    let friend = matches!(t.keep, Keep::Seat(s) if Some(s) != k.seat) && k.seat.is_some();
    // a friend's mark: the framed light behind their station when they finish a signal, and when they come
    let mut glow = 0.0f32;
    if friend {
        let f = clock - t.finished_at;
        if (0.0..2.0).contains(&f) {
            glow = glow.max((1.0 - f / 2.0) as f32);
        }
        let c = clock - t.came;
        if (0.0..3.0).contains(&c) {
            glow = glow.max((c / 0.6).min(1.0).min((3.0 - c) / 1.5) as f32 * 0.8);
        }
    }
    let ghost = if friend {
        (0.8 - (clock - t.moved_at) / 0.9).clamp(0.0, 0.8) as f32
    } else {
        0.0
    };
    Piece {
        at: [seen.pivot[0], seen.pivot[1], seen.scale, 1.0],
        ang: [t.ang[0], t.ang[1], t.ang[2], ghost],
        was: [t.was[0], t.was[1], t.was[2], up],
        col: [col[0], col[1], col[2], glow],
    }
}

/// The manipulator, at the reader's hand: its pieces, and the reader's own colour on its handle (amber alone,
/// their seat's in a room), lit a moment when they finish a signal.
fn hand(k: &Look) -> Piece {
    let s = k.at.hand(k.mine);
    let t = &k.world.towers[k.mine];
    let col = colour(k.seat.unwrap_or(k.was_seat));
    let f = k.world.clock - t.finished_at;
    let glow = if (0.0..1.2).contains(&f) {
        (1.0 - f / 1.2) as f32
    } else {
        0.0
    };
    Piece {
        at: [s.pivot[0], s.pivot[1], s.scale, 1.0],
        ang: [k.hand[0], k.hand[1], k.hand[2], 0.0],
        was: [0.0; 4],
        col: [col[0], col[1], col[2], glow],
    }
}
