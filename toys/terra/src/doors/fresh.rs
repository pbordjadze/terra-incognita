//! New lights: a toy an update brought is marked on the Earth until it has been opened once (painting-company
//! row 342). Terra keeps, with its camera, the toys it already knew (`known`); a light whose toy is not among
//! them wears a thin ring of deep gold, a second ring breathing out of it, until it is touched and its toy
//! opens. A first launch knows every toy it holds (nothing is new to someone who has seen none of them).
//!
//! An update that brings many toys at once (Dec 28 2026: about a hundred) would ring most of the Earth, and a
//! mark on everything marks nothing: at most `AT_ONCE` new lights wear it at a time, spread as far apart round
//! the Earth as they can be, so wherever the reader looks there is about one; each one opened hands its mark
//! to the next.

use toy_kit::paint::Painter;
use toy_kit::LonLat;

use super::Life;

/// The toys new when this mark came in, for a save written before it (which knew no list): the two that
/// landed just before it. Every later toy is new by its absence from the saved list.
const NEW_BEFORE_THE_LIST: [&str; 2] = ["pando", "moonroad"];

/// The mark's gold: warm, as a lit town's sodium glow is, against the night map's cool.
const GOLD: [f32; 3] = [0.95, 0.74, 0.32];

/// The ring's beat (s).
const BEAT: f64 = 3.2;

/// The most new lights marked at once.
pub const AT_ONCE: usize = 6;
/// The face of the Earth round the first new light (degrees of arc) its fellows are marked within first.
const FACE: f64 = 60.0;
/// The least arc (degrees) between two marked lights while any new light farther from the others is left: two
/// rings closer than this read as one mark.
const APART: f64 = 12.0;

impl Life {
    /// The toys no longer new (to keep with the camera).
    pub fn known(&self) -> Vec<String> {
        self.doors
            .iter()
            .zip(&self.new)
            .filter(|(_, &n)| !n)
            .map(|(d, _)| d.id.to_string())
            .chain(self.away.iter().cloned())
            .collect()
    }

    /// Every toy on this build's map (kept with the camera: the next launch tells the toys an update brought
    /// from those still new since an earlier one).
    pub fn mapped(&self) -> Vec<String> {
        self.doors.iter().map(|d| d.id.to_string()).collect()
    }

    /// Takes back what was known (`None`: a save from before the list) and what was on the map when it was
    /// saved (`None`: a save from before that); returns where the first light an update brought is, so the
    /// Earth can open turned toward it. A light still new from an earlier update keeps its mark but doesn't turn
    /// the Earth again: the reader's own place is kept from the second launch on (and a save given back saves
    /// the same).
    pub fn know(
        &mut self,
        known: Option<&[String]>,
        mapped: Option<&[String]>,
    ) -> Option<[f64; 2]> {
        self.new = self
            .doors
            .iter()
            .map(|d| match known {
                Some(k) => !k.iter().any(|id| id == d.id),
                None => NEW_BEFORE_THE_LIST.contains(&d.id),
            })
            .collect();
        // toys known but off this build's map (Bell, the whales): kept, so they are not new if they come back
        self.away = known
            .unwrap_or_default()
            .iter()
            .filter(|id| !self.doors.iter().any(|d| d.id == id.as_str()))
            .cloned()
            .collect();
        let brought = |i: usize| mapped.is_none_or(|m| !m.iter().any(|id| id == self.doors[i].id));
        let first = (0..self.new.len()).find(|&i| self.new[i] && brought(i));
        self.ringed = vec![false; self.new.len()];
        self.spread_new(first);
        self.pick_dozen();
        let first = first?;
        // the light that beckons is the new one the Earth opens turned toward
        self.beckon = Some(first);
        Some(self.doors[first].at)
    }

    /// Light `i`'s toy was opened: it is new no longer.
    pub fn tried(&mut self, i: usize) {
        if let Some(n) = self.new.get_mut(i) {
            if std::mem::take(n) {
                self.spread_new(None);
                self.pick_dozen();
            }
        }
    }

    /// Which new lights wear the mark: those already marked keep it (a mark never hops while it is looked
    /// for), then, from `first` if given (the one the Earth opens turned toward), each time the new light
    /// farthest from every one marked, among those on the face of the Earth the first one is on (within
    /// `FACE` degrees of it, so the launch's first look counts them all) before any beyond, and never within
    /// `APART` of another while a light farther off is left, until `AT_ONCE` are.
    fn spread_new(&mut self, first: Option<usize>) {
        let n = self.new.len();
        self.ringed.resize(n, false);
        for i in 0..n {
            self.ringed[i] &= self.new[i];
        }
        if let Some(f) = first {
            self.ringed[f] = true;
        }
        let xyz = |i: usize| LonLat::new(self.doors[i].at[0], self.doors[i].at[1]).to_xyz();
        while self.ringed.iter().filter(|&&r| r).count() < AT_ONCE {
            let marked: Vec<[f64; 3]> = (0..n).filter(|&i| self.ringed[i]).map(xyz).collect();
            let face = first.map(xyz);
            let near_face = |i: usize| {
                face.is_none_or(|f| {
                    let p = xyz(i);
                    (p[0] * f[0] + p[1] * f[1] + p[2] * f[2]) > FACE.to_radians().cos()
                })
            };
            let apart = |i: usize| {
                let p = xyz(i);
                marked
                    .iter()
                    .all(|q| p[0] * q[0] + p[1] * q[1] + p[2] * q[2] < APART.to_radians().cos())
            };
            let open: Vec<usize> = (0..n).filter(|&i| self.new[i] && !self.ringed[i]).collect();
            // on the first face and apart, then apart anywhere, then whatever is left
            let pool: Vec<usize> = [
                &(|i: usize| near_face(i) && apart(i)) as &dyn Fn(usize) -> bool,
                &apart,
                &|_| true,
            ]
            .into_iter()
            .map(|keep| {
                open.iter()
                    .copied()
                    .filter(|&i| keep(i))
                    .collect::<Vec<_>>()
            })
            .find(|p| !p.is_empty())
            .unwrap_or_default();
            let far = pool
                .into_iter()
                .map(|i| {
                    let p = xyz(i);
                    let near = marked
                        .iter()
                        .map(|q| p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
                        .fold(-1.0f64, f64::max);
                    (i, near)
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            match far {
                Some((i, _)) => self.ringed[i] = true,
                None => break,
            }
        }
    }

    /// Whether light `i` wears the new mark now.
    pub fn marked_new(&self, i: usize) -> bool {
        self.ringed.get(i).copied().unwrap_or(false)
    }

    /// The new mark round light `i` (pixels: centre `c`, the light's size `r` points, `k` pixels a point,
    /// `a` its visibility): a steady ring of gold just outside the light, and another breathing out of it.
    /// Reduce Motion: the steady ring alone.
    #[allow(clippy::too_many_arguments)] // a drawing call: each argument is one thing it draws with
    pub(super) fn paint_new(
        &self,
        p: &mut Painter,
        i: usize,
        c: [f32; 2],
        r: f64,
        k: f64,
        t: f64,
        a: f32,
        still: bool,
    ) {
        if !self.marked_new(i) || a <= 0.01 {
            return;
        }
        let kf = k as f32;
        let [g0, g1, g2] = GOLD;
        let ph = if still {
            0.0
        } else {
            (t / BEAT).rem_euclid(1.0)
        };
        let breath = if still {
            0.8
        } else {
            0.8 + 0.2 * (std::f64::consts::TAU * ph).cos()
        } as f32;
        let at = (r * 1.4 * k) as f32;
        p.ring(c, at, 1.5 * kf, 1.0, [g0, g1, g2, breath * a]);
        if !still {
            // a pulse: out and gone in the first two thirds of the beat, then a rest
            let u = (ph / 0.65).min(1.0);
            let out = (r * (1.4 + 1.2 * u) * k) as f32;
            let fade = ((1.0 - u).powf(1.6) * 0.6) as f32 * a;
            p.ring(c, out, 0.8 * kf, 1.2, [g0, g1, g2, fade]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A toy known but off this build's map stayed known only while it was on it: back on the map, it came
    /// back as new; and the light that beckons is the first new one (steam press: regression).
    #[test]
    fn a_toy_off_the_map_stays_known_and_the_new_light_beckons() {
        let mut life = Life::new();
        let ids: Vec<String> = life.doors.iter().map(|d| d.id.to_string()).collect();
        let fresh = ids.len() / 2;
        let mut known: Vec<String> = ids
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != fresh)
            .map(|(_, id)| id.clone())
            .collect();
        known.push("a-toy-gone-from-the-map".into());
        assert_eq!(life.know(Some(&known), None), Some(life.doors[fresh].at));
        assert_eq!(life.beckon, Some(fresh));
        // still new from an earlier update (it was on the map then): marked, but the Earth isn't turned
        let mut again = Life::new();
        assert_eq!(again.know(Some(&known), Some(&ids)), None);
        assert!(!again.known().contains(&ids[fresh]));
        let kept = life.known();
        assert!(kept.iter().any(|id| id == "a-toy-gone-from-the-map"));
        assert!(!kept.contains(&ids[fresh]));
        life.tried(fresh);
        let kept = life.known();
        assert!(kept.contains(&ids[fresh]));
        // the next launch: nothing new, nothing beckons, and the toy off the map is still known
        let mut next = Life::new();
        assert_eq!(next.know(Some(&kept), None), None);
        assert_eq!(next.beckon, None);
        assert!(next
            .known()
            .iter()
            .any(|id| id == "a-toy-gone-from-the-map"));
        // a first launch's save from before the list: only the two toys new then
        let mut old = Life::new();
        old.know(None, None);
        assert_eq!(
            ids.len() - old.known().len(),
            NEW_BEFORE_THE_LIST
                .iter()
                .filter(|id| ids.iter().any(|d| d == *id))
                .count()
        );
    }

    /// An update of many toys marks a few at a time, spread round the Earth, and each one opened hands its mark
    /// to another (Dec 28 2026: about a hundred toys coming in one update).
    #[test]
    fn many_new_toys_are_marked_a_few_at_a_time_far_apart() {
        let mut life = Life::new();
        let ids: Vec<String> = life.doors.iter().map(|d| d.id.to_string()).collect();
        // everything but the first five is new
        life.know(Some(&ids[..5]), Some(&ids[..5]));
        let marked = |l: &Life| {
            (0..l.doors.len())
                .filter(|&i| l.marked_new(i))
                .collect::<Vec<_>>()
        };
        let m = marked(&life);
        assert_eq!(m.len(), AT_ONCE);
        assert!(
            life.beckon.is_some_and(|b| m.contains(&b)),
            "the one the Earth turns to is marked"
        );
        let arc = |a: usize, b: usize| {
            let (p, q) = (
                LonLat::new(life.doors[a].at[0], life.doors[a].at[1]).to_xyz(),
                LonLat::new(life.doors[b].at[0], life.doors[b].at[1]).to_xyz(),
            );
            (p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees()
        };
        let closest = m
            .iter()
            .flat_map(|&a| m.iter().filter(move |&&b| b != a).map(move |&b| (a, b)))
            .map(|(a, b)| arc(a, b))
            .fold(f64::MAX, f64::min);
        assert!(
            closest > APART,
            "spread round the Earth: two only {closest:.0} degrees apart"
        );
        // one opened: its mark goes to another new one; the others keep theirs
        life.tried(m[1]);
        let after = marked(&life);
        assert_eq!(after.len(), AT_ONCE);
        assert!(!after.contains(&m[1]));
        assert!(m.iter().filter(|&&i| i != m[1]).all(|i| after.contains(i)));
        // a handful new: every one marked
        let mut few = Life::new();
        few.know(Some(&ids[3..]), Some(&ids[3..]));
        assert_eq!(marked(&few), vec![0, 1, 2]);
    }

    /// The first marks of a launch go on the face of the Earth it opens turned toward, where they are seen at
    /// once, before any beyond (53fd4b6: they went round the far side, out of the first look).
    #[test]
    fn a_launchs_first_marks_are_on_the_face_it_opens_on() {
        let mut life = Life::new();
        let ids: Vec<String> = life.doors.iter().map(|d| d.id.to_string()).collect();
        life.know(Some(&ids[..5]), Some(&ids[..5]));
        let first = life.beckon.expect("a new light beckons");
        let xyz = |i: usize| LonLat::new(life.doors[i].at[0], life.doors[i].at[1]).to_xyz();
        let arc = |a: usize, b: usize| {
            let (p, q) = (xyz(a), xyz(b));
            (p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees()
        };
        let marked: Vec<usize> = (0..life.doors.len())
            .filter(|&i| life.marked_new(i))
            .collect();
        assert_eq!(marked.len(), AT_ONCE);
        let off: Vec<usize> = marked
            .iter()
            .copied()
            .filter(|&i| arc(i, first) >= FACE)
            .collect();
        // a mark beyond the face only once every new light on it is marked or beside a mark
        for i in (0..life.doors.len()).filter(|&i| life.new[i] && arc(i, first) < FACE) {
            assert!(
                off.is_empty() || marked.iter().any(|&m| m == i || arc(m, i) < APART),
                "{} on the first face left unmarked while {} beyond it is marked",
                life.doors[i].id,
                life.doors[off[0]].id
            );
        }
        assert!(
            marked.iter().filter(|&&i| arc(i, first) < FACE).count() >= 3,
            "the face's new lights marked"
        );
    }
}
