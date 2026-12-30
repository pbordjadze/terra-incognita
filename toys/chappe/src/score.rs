//! What the line's events sound like on this phone (`sound.rs`'s cues), and how they feel.

use crate::line::{Event, Keep, World, LEN};
use crate::sig::Sig;
use crate::sound::{notes, Cue};

/// The cues for one step's events, heard from the reader's own station `mine`.
pub struct Ear {
    pub mine: usize,
    /// The reader's seat in a room (None alone).
    pub seat: Option<u8>,
}

/// Where a station is heard from: (pan, how loud, how far) for those near enough.
fn place(mine: usize, t: usize) -> Option<(f32, f32, f32)> {
    match t as i32 - mine as i32 {
        0 => Some((0.0, 1.0, 0.0)),
        -1 => Some((0.62, 0.36, 0.7)),
        1 => Some((-0.62, 0.32, 0.75)),
        -2 => Some((0.9, 0.14, 0.95)),
        2 => Some((-0.9, 0.12, 0.95)),
        _ => None,
    }
}

fn figure(out: &mut Vec<Cue>, sig: Sig, wait: f32, amp: f32, pan: f32, stop: u8) {
    let [a, b] = notes(sig);
    let low = if stop == 1 { 0.5 } else { 1.0 };
    out.push(Cue::Pipe {
        wait,
        f: a * low,
        len: 0.24,
        amp,
        pan,
        stop,
    });
    out.push(Cue::Pipe {
        wait: wait + 0.22,
        f: b * low,
        len: 0.38,
        amp,
        pan,
        stop,
    });
}

impl Ear {
    pub fn hear(&self, w: &World, events: &[Event], out: &mut Vec<Cue>) {
        for e in events {
            match *e {
                Event::Notch { tower } => {
                    if let Some((pan, amp, dull)) = place(self.mine, tower) {
                        out.push(Cue::Click {
                            amp: 0.5 * amp,
                            pan,
                            dull,
                        });
                    }
                }
                Event::Finished { tower, sig } => self.finished(w, tower, sig, out),
                Event::Arrived { whole } => tune(w, whole, out),
                Event::Nightfall => out.push(Cue::Pipe {
                    wait: 0.0,
                    f: 392.0,
                    len: 1.4,
                    amp: 0.12,
                    pan: 0.0,
                    stop: 1,
                }),
                Event::Begun | Event::Dawn => {}
            }
        }
    }

    fn finished(&self, w: &World, tower: usize, sig: Sig, out: &mut Vec<Cue>) {
        let Some((pan, amp, dull)) = place(self.mine, tower) else {
            return;
        };
        let friend = self.seat.is_some()
            && matches!(w.towers[tower].keep, Keep::Seat(s) if Some(s) != self.seat);
        out.push(Cue::Thunk {
            amp: 0.55 * amp,
            pan,
            dull,
        });
        // the reader's own signal sung out; the stations beside answering it, quieter, as it passes along
        let (stop, amp) = if friend {
            (1, 0.38)
        } else {
            (0, (0.5 * amp).max(0.12))
        };
        figure(out, sig, 0.05, amp, pan, stop);
    }

    /// A friend came up their station (`came`) or left it: three notes on their stop, rising or falling.
    pub fn friend(&self, tower: usize, came: bool, out: &mut Vec<Cue>) {
        let pan = place(self.mine, tower).map(|p| p.0).unwrap_or(0.0);
        let mut f = [392.0, 493.88, 587.33];
        if !came {
            f.reverse();
        }
        for (i, f) in f.iter().enumerate() {
            out.push(Cue::Pipe {
                wait: i as f32 * 0.16,
                f: *f,
                len: if i == 2 { 0.5 } else { 0.18 },
                amp: 0.3,
                pan,
                stop: 1,
            });
        }
    }
}

/// The dispatch played through on the serinette as it arrived, each signal two notes, then its cadence:
/// a whole one rising home, a wrong one sour where it went wrong and falling away.
fn tune(w: &World, whole: bool, out: &mut Vec<Cue>) {
    let start = 0.5;
    let step = 0.34;
    for i in 0..LEN.min(w.was_signals.len()) {
        let sent = w.was_signals[i];
        let got = w.was_got.get(i).copied().flatten();
        let [a, b] = notes(sent);
        let sour = if got == Some(sent) { 1.0 } else { 1.0595 };
        for (j, f) in [a, b].iter().enumerate() {
            out.push(Cue::Pipe {
                wait: start + i as f32 * step + j as f32 * 0.15,
                f: f * if j == 1 { sour } else { 1.0 },
                len: 0.16,
                amp: 0.3,
                pan: 0.0,
                stop: 0,
            });
        }
    }
    let end = start + LEN as f32 * step + 0.1;
    let cadence: [(f32, f32); 3] = if whole {
        [(1318.51, 0.2), (1174.66, 0.2), (1046.5, 1.6)]
    } else {
        [(987.77, 0.25), (880.0, 0.25), (698.46, 1.2)]
    };
    let mut t = end;
    for (f, len) in cadence {
        out.push(Cue::Pipe {
            wait: t,
            f,
            len,
            amp: 0.32,
            pan: 0.0,
            stop: 0,
        });
        if whole && len > 1.0 {
            out.push(Cue::Pipe {
                wait: t,
                f: 523.25,
                len,
                amp: 0.26,
                pan: 0.0,
                stop: 1,
            });
        }
        t += len.min(0.22);
    }
}
