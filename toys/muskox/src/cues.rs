//! What each happening sounds like (`sound.rs`'s instruments), and who it was: your ox and the herd on the
//! fiddle, a friend on the accordion, a little higher or lower by their seat.

use crate::herd::Kind;
use crate::sound::{Hit, Sound};

/// Whose doing a happening was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Me,
    Friend(usize),
    Herd,
}

const D4: f32 = 293.66;
const FS4: f32 = 369.99;
const A4: f32 = 440.0;
const B4: f32 = 493.88;
const D5: f32 = 587.33;
const E5: f32 = 659.26;
const FS5: f32 = 739.99;
const A5: f32 = 880.0;

/// A friend's accordion: the chord's root by seat.
fn reed_root(seat: usize) -> f32 {
    [D4, A4 * 0.5, FS4 * 0.5, B4 * 0.5][seat % 4]
}

fn chord(s: &mut Sound, root: f32, dur: f32, vel: f32, pan: f32, up: bool) {
    let steps: [f32; 3] = if up { [0.0, 4.0, 7.0] } else { [7.0, 4.0, 0.0] };
    for (i, st) in steps.iter().enumerate() {
        let hz = root * 2f32.powf(st / 12.0);
        s.hit_in(0.06 * i as f64, Hit::Reed(hz, dur, vel * 0.8, pan));
    }
}

/// A happening at `pan` (-1 left .. 1 right), done by `who`.
pub fn play(s: &mut Sound, kind: Kind, who: Who, pan: f32) {
    match (kind, who) {
        (Kind::Charge, Who::Me) => {
            for (i, hz) in [A4, D5, FS5].iter().enumerate() {
                s.hit_in(0.09 * i as f64, Hit::Bow(*hz, 0.12, 0.75, pan, 0.0));
            }
            s.hit(Hit::Burst(1400.0, 0.0, 0.5, 0.5, pan));
        }
        (Kind::Charge, Who::Friend(seat)) => {
            chord(s, reed_root(seat) * 2.0, 0.55, 0.8, pan, true);
            s.hit(Hit::Burst(1400.0, 0.0, 0.5, 0.5, pan));
        }
        (Kind::Charge, Who::Herd) => {
            s.hit(Hit::Bow(D4, 0.3, 0.45, pan, 0.0));
            s.hit(Hit::Burst(1200.0, 0.0, 0.45, 0.35, pan));
        }
        (Kind::Hit, Who::Friend(seat)) => {
            chord(s, reed_root(seat) * 2.0, 0.9, 1.0, pan, true);
            s.hit(Hit::Burst(900.0, 0.0, 0.35, 0.7, pan));
            s.hit(Hit::Burst(600.0, 300.0, 0.25, 0.5, pan));
        }
        (Kind::Hit, _) => {
            let v = if who == Who::Me { 0.95 } else { 0.6 };
            s.hit(Hit::Bow(D4, 0.5, v, pan, 0.0));
            s.hit(Hit::Bow(A4, 0.5, v, pan, 0.0));
            s.hit(Hit::Bow(FS5, 0.6, v * 0.8, pan, 0.0));
            s.hit(Hit::Burst(900.0, 0.0, 0.35, 0.7, pan));
            // the wolf's yelp
            s.hit(Hit::Burst(1100.0, 520.0, 0.18, 0.45, pan));
        }
        (Kind::Balk, Who::Friend(seat)) => {
            chord(s, reed_root(seat) * 2.0, 0.18, 0.75, pan, false);
            s.hit(Hit::Burst(1600.0, 0.0, 0.3, 0.45, pan));
            yip(s, pan);
        }
        (Kind::Balk, _) => {
            let v = if who == Who::Me { 0.8 } else { 0.55 };
            s.hit(Hit::Bow(A4, 0.16, v, pan, 0.0));
            s.hit(Hit::Bow(E5, 0.16, v, pan, 0.0));
            s.hit(Hit::Burst(1600.0, 0.0, 0.3, 0.45, pan));
            yip(s, pan);
        }
        (Kind::Breach, _) => {
            s.hit(Hit::Bow(E5, 0.9, 0.7, pan, A4 * 0.94));
            s.hit(Hit::Burst(3200.0, 0.0, 0.6, 0.35, pan));
            // the calf's bleat
            s.hit(Hit::Burst(1800.0, 430.0, 0.35, 0.5, pan));
        }
        (Kind::Stare, _) => s.hit(Hit::Pluck(146.83, 0.55, pan)),
        (Kind::Won, _) => springar(s),
        (Kind::Lost, _) => s.hit(Hit::Bow(A4, 2.5, 0.4, 0.0, D4)),
        (Kind::Round, _) => s.hit(Hit::Howl([A4, D5, E5, A4], 3.2, 0.7, 0.3)),
        (Kind::Warn, _) => {
            // a calf's bleat at each of its two jumps, and the fiddle's low string plucked twice, quick:
            // turn your horns there
            s.hit(Hit::Burst(1500.0, 470.0, 0.32, 0.5, pan));
            s.hit_in(0.5, Hit::Burst(1650.0, 500.0, 0.26, 0.42, pan));
            let v = if who == Who::Me { 0.75 } else { 0.45 };
            s.hit(Hit::Pluck(220.0, v, pan));
            s.hit_in(0.14, Hit::Pluck(220.0, v * 0.8, pan));
        }
    }
}

/// A balked wolf's yip as it starts back from the horns: short, high, falling.
fn yip(s: &mut Sound, pan: f32) {
    s.hit_in(0.04, Hit::Burst(1350.0, 640.0, 0.12, 0.42, pan));
}

/// The pack gives up: a springar's phrase on the fiddle, and the bulls bellowing.
fn springar(s: &mut Sound) {
    let tune = [
        (D5, 0.0),
        (FS5, 0.22),
        (A5, 0.44),
        (FS5, 0.62),
        (E5, 0.8),
        (D5, 1.02),
        (E5, 1.24),
        (FS5, 1.42),
        (D5, 1.64),
    ];
    for (i, (hz, at)) in tune.iter().enumerate() {
        let long = if i + 1 == tune.len() { 1.4 } else { 0.2 };
        s.hit_in(*at, Hit::Bow(*hz, long, 0.8, 0.0, 0.0));
    }
    s.hit(Hit::Bow(D4, 3.2, 0.5, -0.3, 0.0));
    s.hit(Hit::Bow(A4, 3.2, 0.45, 0.3, 0.0));
    for (i, p) in [-0.6f32, 0.1, 0.6].iter().enumerate() {
        s.hit_in(
            0.3 + 1.3 * i as f64,
            Hit::Burst(
                420.0 + 60.0 * i as f32,
                88.0 + 9.0 * i as f32,
                1.4,
                0.55,
                *p,
            ),
        );
    }
}

/// A touch on the snow: a soft note on the fiddle, higher the further round to the right the horns go.
pub fn touch(s: &mut Sound, offset: f64, pan: f32) {
    let scale = [D5, E5, FS5, A5];
    let u = ((offset + 1.4) / 2.8).clamp(0.0, 0.999);
    let hz = scale[(u * scale.len() as f64) as usize];
    s.hit(Hit::Bow(hz, 0.22, 0.4, pan, 0.0));
}

/// A friend comes: their accordion's chord rising, and their ox's bellow; goes: the chord falling, the
/// bellows letting out their last air, and the fiddle closing a phrase down to the home note.
pub fn arrive(s: &mut Sound, seat: usize, came: bool, pan: f32) {
    if came {
        chord(s, reed_root(seat) * 2.0, 0.7, 0.75, pan, true);
        s.hit(Hit::Burst(440.0, 92.0, 1.0, 0.5, pan));
        return;
    }
    chord(s, reed_root(seat) * 2.0, 1.1, 0.9, pan, false);
    s.hit_in(0.2, Hit::Reed(reed_root(seat), 1.6, 0.6, pan));
    for (i, (hz, long)) in [(A4, 0.28), (FS4, 0.28), (E5 * 0.5, 0.3), (D4, 1.5)]
        .iter()
        .enumerate()
    {
        s.hit_in(0.45 + 0.3 * i as f64, Hit::Bow(*hz, *long, 0.7, 0.0, 0.0));
    }
}
