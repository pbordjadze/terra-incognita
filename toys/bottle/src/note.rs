//! What a bottle carries in its link (`toy_kit::gift`): where and when it was thrown, and again each time a
//! friend threw it back on (its legs), and the marks drawn on its note, stroke by stroke, each kept as the points
//! a finger drew on a square of paper 256 across.
//!
//! ```text
//! u8 version (1) · u8 legs (1..=8) · per leg: lon u16 (WEST..EAST), lat u16 (SOUTH..NORTH), u32 minutes since 1970
//! u8 strokes (..=64) · per stroke: u8 leg, u8 points (1..), its points (u8 x, u8 y)
//! ```
//!
//! At most `MOST_POINTS` points in all, so the bytes stay under about 900 and the link under 1,300 characters.
//! A link is anyone's to write: every count, place and time is checked, and a time before 2026 or after now
//! refused or clamped.

use crate::drift::{EAST, NORTH, SOUTH, WEST};
use toy_kit::gift::{Reader, Writer};

pub const VERSION: u8 = 1;
pub const MOST_LEGS: usize = 8;
pub const MOST_STROKES: usize = 64;
pub const MOST_POINTS: usize = 400;
/// 2026-01-01 00:00 UTC: no bottle was thrown before the toy was.
pub const EARLIEST: f64 = 1_767_225_600.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    pub lon: f64,
    pub lat: f64,
    /// seconds since 1970
    pub t: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// the leg whose thrower drew it
    pub leg: u8,
    pub points: Vec<[u8; 2]>,
}

/// A bottle's whole history, as a link carries it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub legs: Vec<Leg>,
    pub strokes: Vec<Stroke>,
}

impl Note {
    pub fn points(&self) -> usize {
        self.strokes.iter().map(|s| s.points.len()).sum()
    }

    /// Whether another point fits.
    pub fn has_room(&self) -> bool {
        self.points() < MOST_POINTS && self.strokes.len() <= MOST_STROKES
    }

    /// The bytes for a link.
    pub fn bytes(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.u8(VERSION);
        let legs = &self.legs[self.legs.len().saturating_sub(MOST_LEGS)..];
        w.u8(legs.len() as u8);
        for l in legs {
            w.unit(l.lon, WEST, EAST).unit(l.lat, SOUTH, NORTH);
            w.u32((l.t / 60.0).clamp(0.0, u32::MAX as f64) as u32);
        }
        let mut room = MOST_POINTS;
        let strokes: Vec<&Stroke> = self
            .strokes
            .iter()
            .filter(|s| !s.points.is_empty())
            .take(MOST_STROKES)
            .collect();
        let mut kept = Vec::new();
        for s in strokes {
            let n = s.points.len().min(room).min(255);
            if n == 0 {
                break;
            }
            room -= n;
            kept.push((s, n));
        }
        w.u8(kept.len() as u8);
        let dropped = self.legs.len().saturating_sub(MOST_LEGS);
        for (s, n) in kept {
            w.u8((s.leg as usize).saturating_sub(dropped) as u8);
            w.u8(n as u8);
            for p in &s.points[..n] {
                w.u8(p[0]).u8(p[1]);
            }
        }
        w.0
    }

    /// A note from a link's bytes, `now` the time the friend opens it; None if it can't be read.
    pub fn read(bytes: &[u8], now: f64) -> Option<Note> {
        let mut r = Reader::new(bytes);
        if r.u8()? != VERSION {
            return None;
        }
        let legs = read_legs(&mut r, now)?;
        let strokes = read_strokes(&mut r, legs.len())?;
        Some(Note { legs, strokes })
    }
}

/// The legs, each no earlier than the one before and none after now (a clock set ahead: thrown now).
fn read_legs(r: &mut Reader, now: f64) -> Option<Vec<Leg>> {
    let n = r.u8()? as usize;
    if n == 0 || n > MOST_LEGS {
        return None;
    }
    let mut legs: Vec<Leg> = Vec::with_capacity(n);
    for _ in 0..n {
        let lon = r.unit(WEST, EAST)?;
        let lat = r.unit(SOUTH, NORTH)?;
        let t = r.u32()? as f64 * 60.0;
        if !(t.is_finite() && t >= EARLIEST) {
            return None;
        }
        let earlier = legs.last().map_or(EARLIEST, |l| l.t);
        legs.push(Leg {
            lon,
            lat,
            t: t.min(now.max(EARLIEST)).max(earlier),
        });
    }
    Some(legs)
}

/// The marks, each on one of the `legs` legs, no more than MOST_POINTS points in all.
fn read_strokes(r: &mut Reader, legs: usize) -> Option<Vec<Stroke>> {
    let ns = r.u8()? as usize;
    if ns > MOST_STROKES {
        return None;
    }
    let mut strokes = Vec::with_capacity(ns);
    let mut points = 0;
    for _ in 0..ns {
        let leg = r.u8()?.min(legs as u8 - 1);
        let k = r.u8()? as usize;
        points += k;
        if k == 0 || points > MOST_POINTS {
            return None;
        }
        let mut p = Vec::with_capacity(k);
        for _ in 0..k {
            p.push([r.u8()?, r.u8()?]);
        }
        strokes.push(Stroke { leg, points: p });
    }
    Some(strokes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_798_459_200.0;

    fn note() -> Note {
        Note {
            legs: vec![
                Leg {
                    lon: -74.7,
                    lat: 35.4,
                    t: NOW - 40.0 * 86_400.0,
                },
                Leg {
                    lon: -50.25,
                    lat: 41.0,
                    t: NOW - 3.0 * 86_400.0,
                },
            ],
            strokes: vec![
                Stroke {
                    leg: 0,
                    points: vec![[10, 20], [30, 40], [50, 60]],
                },
                Stroke {
                    leg: 1,
                    points: vec![[200, 100]],
                },
            ],
        }
    }

    #[test]
    fn a_note_comes_back_as_it_went() {
        let n = note();
        let back = Note::read(&n.bytes(), NOW).unwrap();
        assert_eq!(back.strokes, n.strokes);
        for (a, b) in back.legs.iter().zip(&n.legs) {
            assert!((a.lon - b.lon).abs() < 0.01 && (a.lat - b.lat).abs() < 0.01);
            assert!((a.t - b.t).abs() <= 60.0);
        }
    }

    #[test]
    fn a_full_note_stays_under_the_gifts_limit() {
        let mut n = note();
        n.legs = (0..12)
            .map(|i| Leg {
                lon: -60.0,
                lat: 30.0,
                t: NOW - (12 - i) as f64 * 86_400.0,
            })
            .collect();
        n.strokes = (0..80)
            .map(|i| Stroke {
                leg: (i % 12) as u8,
                points: vec![[1, 2]; 40],
            })
            .collect();
        let b = n.bytes();
        assert!(b.len() <= toy_kit::gift::MOST, "{}", b.len());
        let back = Note::read(&b, NOW).unwrap();
        assert_eq!(back.legs.len(), MOST_LEGS);
        assert_eq!(back.points(), MOST_POINTS);
        assert!(back.strokes.iter().all(|s| (s.leg as usize) < MOST_LEGS));
    }

    #[test]
    fn a_written_or_cut_link_is_refused_or_kept_in_range() {
        let b = note().bytes();
        for cut in 0..b.len() {
            let _ = Note::read(&b[..cut], NOW);
        }
        assert!(Note::read(&b[..b.len() - 1], NOW).is_none());
        // junk never panics
        let mut x = 12345u32;
        for len in 0..300 {
            let junk: Vec<u8> = (0..len)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    x as u8
                })
                .collect();
            if let Some(n) = Note::read(&junk, NOW) {
                assert!(n.legs.iter().all(|l| l.t >= EARLIEST && l.t <= NOW));
                assert!(n.points() <= MOST_POINTS);
            }
        }
        // thrown in the future: thrown now
        let mut n = note();
        n.legs[1].t = NOW + 50.0 * 86_400.0;
        let back = Note::read(&n.bytes(), NOW).unwrap();
        assert!(back.legs[1].t <= NOW);
        // thrown before there was a toy: refused
        n.legs[0].t = 1_000_000_000.0;
        assert!(Note::read(&n.bytes(), NOW).is_none());
    }
}
