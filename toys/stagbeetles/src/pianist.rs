//! The pianist at the picture house, playing to the film as it runs, by ear: a slow waltz while the beetles
//! drink, a low trill for each one droning in on the wing, a tremolo when two square up, a galop while they
//! wrestle with a crashed chord at each shove, octaves climbing as one lifts the other, and the falling
//! body done as such pianists did it: a run down the keys and a crash in the bass. The tunes are invented;
//! the ways of playing are the trade's (`SOURCES.md`, The sound).

use crate::piano::Piano;

/// What the pianist sees on the screen.
#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub flying: f32,
    pub squaring: f32,
    pub wrestling: f32,
    pub lifting: f32,
}

/// Something that happens all at once on the screen, played as it happens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Land,
    Clash(f32),
    Tear,
    Throw,
    Thud,
    Retreat,
    Square,
    Set,
    Pick,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    Waltz,
    Tremolo,
    Galop,
    Climb,
}

/// A note waiting to be struck: in how many seconds, which, how hard, how long held.
#[derive(Clone, Copy, Default)]
struct Later {
    at: f32,
    m: f32,
    vel: f32,
    hold: f32,
}

const PENDING: usize = 48;

/// The evening waltz in A minor: eight bars' chords (bass, then the chord for the off beats).
const WALTZ_BASS: [f32; 8] = [45.0, 50.0, 40.0, 45.0, 41.0, 50.0, 40.0, 45.0];
const WALTZ_CHORD: [[f32; 3]; 8] = [
    [57.0, 60.0, 64.0],
    [57.0, 62.0, 65.0],
    [56.0, 62.0, 64.0],
    [57.0, 60.0, 64.0],
    [57.0, 60.0, 65.0],
    [57.0, 62.0, 65.0],
    [56.0, 62.0, 64.0],
    [57.0, 60.0, 64.0],
];
/// Its tune: (bar, beat, note, beats held).
const TUNE: [(u32, u32, f32, f32); 19] = [
    (0, 0, 76.0, 2.0),
    (0, 2, 74.0, 1.0),
    (1, 0, 72.0, 1.0),
    (1, 1, 74.0, 1.0),
    (1, 2, 77.0, 1.0),
    (2, 0, 76.0, 2.0),
    (2, 2, 71.0, 1.0),
    (3, 0, 72.0, 3.0),
    (4, 0, 72.0, 1.0),
    (4, 1, 74.0, 1.0),
    (4, 2, 76.0, 1.0),
    (5, 0, 77.0, 2.0),
    (5, 2, 74.0, 1.0),
    (6, 0, 71.0, 1.0),
    (6, 1, 74.0, 1.0),
    (6, 2, 68.0, 1.0),
    (7, 0, 69.0, 2.0),
    (7, 2, 64.0, 1.0),
    (7, 2, 57.0, 1.0),
];

pub struct Pianist {
    style: Style,
    /// eighth notes into the style's phrase
    step: u32,
    /// seconds to the next eighth, and to the trill's next stroke
    next: f32,
    trill: f32,
    trill_up: bool,
    pending: [Later; PENDING],
    seed: u32,
}

impl Default for Pianist {
    fn default() -> Pianist {
        Pianist {
            style: Style::Waltz,
            step: 0,
            next: 0.0,
            trill: 0.0,
            trill_up: false,
            pending: [Later::default(); PENDING],
            seed: 0x51A6_B33F,
        }
    }
}

impl Pianist {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    /// Strikes now, a touch uneven as a hand is.
    fn play(&mut self, piano: &mut Piano, m: f32, vel: f32, hold: f32) {
        let v = vel * (0.92 + 0.16 * self.rand());
        piano.strike(m, v, hold);
    }

    /// Strikes in `at` seconds.
    fn later(&mut self, at: f32, m: f32, vel: f32, hold: f32) {
        if let Some(slot) = self.pending.iter_mut().find(|l| l.vel <= 0.0) {
            *slot = Later { at, m, vel, hold };
        }
    }

    fn eighth(&self) -> f32 {
        match self.style {
            Style::Waltz => 0.357,
            Style::Tremolo => 0.09,
            Style::Galop => 0.2,
            Style::Climb => 0.13,
        }
    }

    /// Plays a cue at once.
    pub fn cue(&mut self, piano: &mut Piano, c: Cue) {
        match c {
            Cue::Throw => {
                // the body falls: a run down the white keys, and the crash in the bass
                const WHITE: [f32; 7] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0];
                for k in 0..22 {
                    let oct = 7 - (k / 7) as i32;
                    let m = 12.0 * oct as f32 + WHITE[6 - k % 7];
                    self.later(0.025 * k as f32, m, 0.55 - 0.012 * k as f32, 0.08);
                }
                for m in [21.0, 24.0, 28.0, 33.0, 36.0, 39.0] {
                    self.later(0.6, m, 1.05, 1.6);
                }
            }
            Cue::Thud => {
                for m in [21.0, 33.0] {
                    self.play(piano, m, 0.55, 0.4);
                }
            }
            Cue::Land => {
                self.play(piano, 81.0, 0.35, 0.05);
                for m in [69.0, 72.0, 76.0] {
                    self.later(0.06, m, 0.4, 0.25);
                }
            }
            Cue::Clash(f) => {
                for m in [52.0, 64.0, 68.0, 71.0, 74.0] {
                    self.play(piano, m, 0.55 + 0.3 * f.min(1.0), 0.12);
                }
            }
            Cue::Tear => {
                for m in [83.0, 84.0, 86.0] {
                    self.play(piano, m, 0.45, 0.06);
                }
            }
            Cue::Retreat => {
                for (k, m) in [64.0, 63.0, 62.0, 61.0].iter().enumerate() {
                    let hold = if k == 3 { 0.9 } else { 0.2 };
                    self.later(0.24 * k as f32, *m, 0.45, hold);
                    self.later(0.24 * k as f32, *m - 12.0, 0.35, hold);
                }
            }
            Cue::Square => {
                for m in [33.0, 45.0] {
                    self.play(piano, m, 0.9, 0.8);
                }
            }
            Cue::Set => {
                for m in [45.0, 57.0, 60.0, 64.0, 69.0] {
                    self.play(piano, m, 0.85, 0.35);
                }
            }
            Cue::Pick => {
                for (k, m) in [69.0, 72.0, 76.0, 81.0].iter().enumerate() {
                    self.later(0.05 * k as f32, *m, 0.4, 0.12);
                }
            }
        }
    }

    /// Advances `dt` seconds, playing what falls due.
    pub fn run(&mut self, piano: &mut Piano, seen: Seen, dt: f32) {
        let style = if seen.lifting > 0.5 {
            Style::Climb
        } else if seen.wrestling > 0.5 {
            Style::Galop
        } else if seen.squaring > 0.5 {
            Style::Tremolo
        } else {
            Style::Waltz
        };
        if style != self.style {
            self.style = style;
            self.step = 0;
            self.next = 0.0;
        }
        for k in 0..PENDING {
            if self.pending[k].vel > 0.0 {
                self.pending[k].at -= dt;
                if self.pending[k].at <= 0.0 {
                    let l = self.pending[k];
                    self.pending[k].vel = 0.0;
                    self.play(piano, l.m, l.vel, l.hold);
                }
            }
        }
        self.next -= dt;
        if self.next <= 0.0 {
            self.on_step(piano);
            self.step = self.step.wrapping_add(1);
            self.next += self.eighth() * (0.97 + 0.06 * self.rand());
        }
        // a beetle on the wing: the low trill, softly, faster for more
        if seen.flying > 0.0 && style == Style::Waltz {
            self.trill -= dt;
            if self.trill <= 0.0 {
                self.trill_up = !self.trill_up;
                let m = if self.trill_up { 29.0 } else { 28.0 };
                self.play(piano, m, 0.16 + 0.05 * seen.flying.min(3.0), 0.09);
                self.trill += 1.0 / (11.0 + 2.0 * seen.flying.min(3.0));
            }
        }
    }

    fn on_step(&mut self, piano: &mut Piano) {
        match self.style {
            Style::Waltz => self.waltz(piano),
            Style::Tremolo => {
                // a diminished chord shaken, over the low A
                if self.step.is_multiple_of(16) {
                    self.play(piano, 33.0, 0.6, 1.4);
                }
                let up = self.step.is_multiple_of(2);
                let swell = 0.25 + 0.03 * (self.step % 16) as f32;
                let pair = if up { [56.0, 62.0] } else { [59.0, 65.0] };
                for m in pair {
                    self.play(piano, m, swell, 0.1);
                }
            }
            Style::Galop => self.galop(piano),
            Style::Climb => {
                let n = 57.0 + (self.step % 24) as f32;
                let vel = 0.4 + 0.025 * (self.step % 24) as f32;
                self.play(piano, n, vel, 0.12);
                self.play(piano, n + 12.0, vel, 0.12);
                if self.step.is_multiple_of(4) {
                    self.play(piano, 33.0 + (self.step % 24) as f32 * 0.5, 0.5, 0.3);
                }
            }
        }
    }

    /// Oom-pah-pah, the tune over it.
    fn waltz(&mut self, piano: &mut Piano) {
        if !self.step.is_multiple_of(2) {
            return;
        }
        let beat = (self.step / 2) % 3;
        let bar = (self.step / 6) % 8;
        let quarter = 0.714;
        if beat == 0 {
            self.play(piano, WALTZ_BASS[bar as usize], 0.42, quarter * 0.9);
        } else {
            for m in WALTZ_CHORD[bar as usize] {
                self.play(piano, m, 0.2, quarter * 0.6);
            }
        }
        for (b, at, m, beats) in TUNE {
            if b == bar && at == beat {
                self.play(piano, m, 0.36, beats * quarter * 0.95);
            }
        }
    }

    /// A galop in two: bass and chord, the right hand running.
    fn galop(&mut self, piano: &mut Piano) {
        let bar = (self.step / 4) % 2;
        let i = self.step % 4;
        let (root, fifth, chord, run): (f32, f32, [f32; 3], [f32; 4]) = if bar == 0 {
            (33.0, 40.0, [57.0, 60.0, 64.0], [76.0, 72.0, 69.0, 72.0])
        } else {
            (40.0, 35.0, [56.0, 59.0, 62.0], [76.0, 74.0, 71.0, 68.0])
        };
        match i {
            0 => self.play(piano, root, 0.6, 0.18),
            2 => self.play(piano, fifth, 0.5, 0.18),
            _ => {
                for m in chord {
                    self.play(piano, m, 0.32, 0.12);
                }
            }
        }
        self.play(piano, run[i as usize], 0.42, 0.15);
        let half = self.eighth() * 0.5;
        self.later(half, run[i as usize] - 3.0, 0.3, 0.1);
    }
}
