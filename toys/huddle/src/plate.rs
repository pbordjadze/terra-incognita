//! The huddle read as an ANS plate (`sound.rs`): a reading line sweeps across the screen, faster as the
//! wind blows harder, and the penguins under it are the scratches it reads, each at the microtone of its
//! height on the screen.

use crate::sound::{Ears, OCTAVES, SLOTS, STEPS};

/// Microtones the screen's height spans.
const RANGE: usize = (STEPS * OCTAVES) as usize;
/// The reading line takes this long to cross the screen in a calm, and is this wide (pt).
const CROSS_S: f32 = 9.0;
pub const LINE_PT: f64 = 9.0;

pub struct Plate {
    /// Where the line is, 0 the left edge .. 1 the right.
    pub at: f32,
    /// Which microtone each slot is sounding (-1 none), kept where it can be so a tone holds.
    slots: [i32; SLOTS],
    counts: Vec<u16>,
}

impl Default for Plate {
    fn default() -> Plate {
        Plate {
            at: 0.0,
            slots: [-1; SLOTS],
            counts: vec![0; RANGE + 1],
        }
    }
}

/// A height on the screen (pt from the top, of `h`) as the plate's microtone.
pub fn step_of(y: f64, h: f64) -> f32 {
    // on the plate's grid: a scratch is on one of its tracks
    ((1.0 - y / h.max(1.0)).clamp(0.0, 1.0) * RANGE as f64).floor() as f32
}

impl Plate {
    /// The line moves on `dt` in a wind of `wind` (0..1); the birds at screen points `birds` (on a screen
    /// `size` points) under it are what the sound hears.
    pub fn read(
        &mut self,
        birds: impl Iterator<Item = [f64; 2]>,
        size: [f64; 2],
        dt: f32,
        wind: f32,
        e: &Ears,
    ) {
        self.at = (self.at + dt / CROSS_S * (0.6 + 1.4 * wind)).fract();
        let x = self.at as f64 * size[0];
        self.counts.iter_mut().for_each(|c| *c = 0);
        for p in birds {
            if (p[0] - x).abs() < LINE_PT && p[1] >= 0.0 && p[1] <= size[1] {
                let k = (step_of(p[1], size[1]) as usize).min(RANGE);
                self.counts[k] = self.counts[k].saturating_add(1);
            }
        }
        // the loudest microtones, up to a slot each
        let mut want: Vec<(u16, usize)> = self
            .counts
            .iter()
            .enumerate()
            .filter(|(_, c)| **c > 0)
            .map(|(k, c)| (*c, k))
            .collect();
        // the most birds first; among equals, those already sounding, then spread over the range (so a
        // crowded column keeps its bottom as well as its top)
        let slots = self.slots;
        let key = |c: u16, k: usize| (c, slots.contains(&(k as i32)), (k * 97) % (RANGE + 1));
        want.sort_unstable_by_key(|w| std::cmp::Reverse(key(w.0, w.1)));
        want.truncate(SLOTS);
        // a slot already on a wanted microtone keeps it; the rest are freed and take the others
        let held = |k: usize, slots: &[i32; SLOTS]| slots.contains(&(k as i32));
        for s in self.slots.iter_mut() {
            if *s >= 0 && !want.iter().any(|w| w.1 as i32 == *s) {
                *s = -1;
            }
        }
        for (_, k) in &want {
            if !held(*k, &self.slots) {
                if let Some(s) = self.slots.iter_mut().find(|s| **s < 0) {
                    *s = *k as i32;
                }
            }
        }
        for (i, s) in self.slots.iter().enumerate() {
            if *s >= 0 {
                let c = self.counts[*s as usize] as f32;
                e.step[i].set(*s as f32);
                e.level[i].set((c / 2.0).min(1.0));
            } else {
                e.level[i].set(0.0);
            }
        }
        e.line.set(self.at * 2.0 - 1.0);
        e.wind.set(wind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Regression (283e85ac): a height was read between the plate's tracks, so a scratch sounded off its grid.
    #[test]
    fn a_height_is_read_on_one_of_the_plates_tracks() {
        for i in 0..=1000 {
            let s = step_of(i as f64 * 0.8443, 844.0);
            assert_eq!(s.fract(), 0.0, "{s} is between the tracks");
            assert!((0.0..=RANGE as f32).contains(&s));
        }
    }

    // Regression (283e85ac): equal counts sorted by microtone, so a column of birds crowded past the slots
    // was heard only at its top; it keeps its bottom as well.
    #[test]
    fn a_crowded_column_keeps_its_bottom_as_well_as_its_top() {
        let mut plate = Plate::default();
        let ears = Ears::default();
        let h = 844.0;
        // one bird on every microtone, at the line's first place
        let birds: Vec<[f64; 2]> = (0..=RANGE)
            .map(|k| [0.0, h * (1.0 - (k as f64 + 0.5) / RANGE as f64)])
            .filter(|p| p[1] >= 0.0)
            .collect();
        assert!(birds.len() > SLOTS);
        plate.read(birds.iter().copied(), [390.0, h], 0.0, 0.0, &ears);
        let held: Vec<i32> = plate.slots.iter().copied().filter(|s| *s >= 0).collect();
        assert_eq!(held.len(), SLOTS);
        let (lo, hi) = (held.iter().min().unwrap(), held.iter().max().unwrap());
        assert!(
            *lo < (RANGE / 4) as i32,
            "the column's bottom went unheard: lowest {lo}"
        );
        assert!(
            *hi > (3 * RANGE / 4) as i32,
            "the column's top went unheard: highest {hi}"
        );
    }
}
