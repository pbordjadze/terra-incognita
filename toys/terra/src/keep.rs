//! What Terra keeps between launches: the Earth as it was left (a toy open is put away on the way out: Terra
//! reopens on the Earth), the toys it already knew (`doors/fresh.rs`), the toys whose demo has played (each
//! plays once, ever), whether the Earth's own demo has been seen, and the reader's reactions and times in each
//! toy (`tally.rs`).

use serde::{Deserialize, Serialize};
use toy_kit::Camera;

use crate::{State, Terra};

#[derive(Serialize, Deserialize)]
struct Saved {
    camera: Camera,
    known: Option<Vec<String>>, // the toys no longer new; None: a save from before the list
    #[serde(default)]
    mapped: Option<Vec<String>>, // every toy on the map then; None: a save from before (Dec 1, 2026)
    #[serde(default)]
    shown: Vec<String>, // the toys whose demo has played; empty in a save from before: each plays once more
    #[serde(default)]
    introduced: Option<bool>, // None: a save from before, by someone who has used Terra already
    #[serde(default, deserialize_with = "or_none")]
    tally: crate::tally::Tallies, // the reader's reactions and times in each toy (`tally.rs`)
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    kept: std::collections::BTreeMap<String, String>, // what each toy keeps between visits (`Toy::kept`)
}

/// The tally as saved, or none if this build can't read it (a reaction a later build added, say): the rest of
/// the save is still taken back, not lost with it.
fn or_none<'de, D: serde::Deserializer<'de>>(d: D) -> Result<crate::tally::Tallies, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

impl Terra {
    pub(crate) fn saved(&self) -> Option<String> {
        let camera = self.globe.camera;
        let ids = |set: &std::collections::HashSet<usize>| {
            let mut v: Vec<String> = set
                .iter()
                .map(|&i| self.life.doors[i].id.to_string())
                .collect();
            v.sort();
            v
        };
        // (kept as `held` gives it back, so a save given back saves the same: the idle drift takes the
        // longitude past -180 and doesn't wrap it)
        let hand = &self.globe.hand;
        let camera = Camera {
            zoom: camera.zoom.min(2.5),
            ..camera
        };
        serde_json::to_string(&Saved {
            camera: held(camera, hand.min_zoom, hand.max_zoom).unwrap_or(camera),
            known: Some(self.life.known()),
            mapped: Some(self.life.mapped()),
            shown: ids(&self.seen),
            introduced: Some(self.introduced),
            tally: self.tally.clone(),
            kept: self.all_kept(),
        })
        .ok()
    }

    pub(crate) fn take_back(&mut self, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        let new = self.life.know(s.known.as_deref(), s.mapped.as_deref());
        self.introduced = s.introduced.unwrap_or(true);
        self.tally = s.tally;
        self.kept = s.kept;
        self.seen = s
            .shown
            .iter()
            .filter_map(|id| self.life.doors.iter().position(|d| d.id == id))
            .collect();
        let hand = &self.globe.hand;
        if let (State::Atlas, Some(camera)) =
            (&self.state, held(s.camera, hand.min_zoom, hand.max_zoom))
        {
            // turned toward a toy an update brought, so its mark is in view
            self.globe.camera = new.map_or(camera, |at| Camera::new(at[0], at[1], camera.zoom));
        }
    }
}

impl Terra {
    /// What every toy keeps, the open one's as it is now.
    fn all_kept(&self) -> std::collections::BTreeMap<String, String> {
        let mut all = self.kept.clone();
        if let Some(k) = self.room.as_ref().and_then(|r| r.kept()) {
            all.insert(self.life.doors[self.door].id.to_string(), k);
        }
        all
    }

    /// The open toy's keepsake taken in, before it is let go or another takes its place.
    pub(crate) fn keep_room(&mut self) {
        if let Some(k) = self.room.as_ref().and_then(|r| r.kept()) {
            self.kept
                .insert(self.life.doors[self.door].id.to_string(), k);
        }
    }

    /// A toy opening at door `i` is given back what it kept.
    pub(crate) fn give_kept(&self, i: usize, room: &mut dyn crate::rooms::Room) {
        if let Some(k) = self.kept.get(self.life.doors[i].id) {
            room.take_kept(k);
        }
    }
}

/// A saved camera as one the hand could have left: every number a number, the zoom inside the hand's
/// `min..max`; None (the Earth stays as it is) if any isn't. A zoom of 0 given back (a save cut or damaged)
/// once became the Earth's: the next flight's zoom, eased in its logarithm, was `-inf * 0`, NaN, and every
/// light's place with it (the deep monkey, seed 43 on Dec 8, 2026, a junk save of zeros).
fn held(c: Camera, min: f64, max: f64) -> Option<Camera> {
    [c.lon, c.lat, c.zoom, c.roll]
        .iter()
        .all(|v| v.is_finite())
        .then(|| Camera {
            // (wrapped only when past a turn: a save given back must save the same, to the last bit)
            lon: if c.lon.abs() > 180.0 {
                (c.lon + 180.0).rem_euclid(360.0) - 180.0
            } else {
                c.lon
            },
            lat: c.lat.clamp(-90.0, 90.0),
            zoom: c.zoom.clamp(min, max),
            roll: if c.roll.abs() > 360.0 {
                c.roll % 360.0
            } else {
                c.roll
            },
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doors::Life;

    /// An update's new toys turn the Earth toward one of them at the first launch after it; at later launches
    /// the reader's own place is kept, though the lights stay marked new until opened (found by the monkey's
    /// junk saves: a save given back turned the Earth each time, so it never saved the same).
    #[test]
    fn an_update_turns_the_earth_once() {
        let mut life = Life::new();
        let all = life.mapped();
        let (old, brought) = all.split_at(all.len() - 3);
        // a save from before the update: three toys missing from both lists
        let turned = life.know(Some(old), Some(old));
        assert_eq!(turned, Some(life.doors[all.len() - 3].at));
        assert_eq!(life.known().len(), old.len());
        // the next launch: those three still new, but the Earth stays where the reader left it
        let (known, mapped) = (life.known(), life.mapped());
        assert_eq!(life.know(Some(&known), Some(&mapped)), None);
        assert_eq!(life.known().len(), old.len());
        // a save from before the map was kept turns toward the first new light, as it did
        let mut first = Life::new();
        assert!(first.know(Some(old), None).is_some());
        assert!(brought.iter().all(|b| !first.known().contains(b)));
    }

    /// A save's camera is given back only as one the hand could have left (a junk save's zeros once made the
    /// Earth's zoom 0, and the next flight NaN).
    #[test]
    fn a_saved_camera_is_held_to_the_hand() {
        let c = |lon, lat, zoom, roll| Camera {
            lon,
            lat,
            zoom,
            roll,
        };
        let back = |json: &str| {
            let s: Saved = serde_json::from_str(json).expect(json);
            held(s.camera, 0.6, 40.0)
        };
        let zero =
            back(r#"{"camera":{"lon":0.0,"lat":0.0,"zoom":0.0,"roll":0.0},"known":null}"#).unwrap();
        assert_eq!(zero.zoom, 0.6);
        let nines =
            back(r#"{"camera":{"lon":99.99,"lat":99.99,"zoom":9999.9,"roll":9.9},"known":null}"#);
        assert_eq!(nines, Some(c(99.99, 90.0, 40.0, 9.9)));
        let huge =
            back(r#"{"camera":{"lon":1e308,"lat":-1e308,"zoom":0,"roll":1e300},"known":null}"#)
                .unwrap();
        assert!(
            huge.lon.abs() <= 180.0
                && huge.lat == -90.0
                && huge.zoom == 0.6
                && huge.roll.abs() <= 360.0
        );
        assert_eq!(
            held(c(1.0, 2.0, 1.2, 3.0), 0.6, 40.0),
            Some(c(1.0, 2.0, 1.2, 3.0))
        );
        assert_eq!(
            held(c(-190.0, 2.0, 1.2, -30.0), 0.6, 40.0),
            Some(c(170.0, 2.0, 1.2, -30.0))
        );
        assert_eq!(held(c(f64::NAN, 2.0, 1.2, 3.0), 0.6, 40.0), None);
        assert_eq!(held(c(1.0, 2.0, f64::INFINITY, 3.0), 0.6, 40.0), None);
        assert_eq!(held(c(1.0, 2.0, -1.0, 3.0), 0.6, 40.0).unwrap().zoom, 0.6);
    }

    #[test]
    fn a_tally_this_build_cannot_read_loses_only_itself() {
        let camera = r#"{"lon":10.0,"lat":20.0,"zoom":1.2,"roll":0.0}"#;
        for tally in [r#""a later kind""#, "3", r#"{"toys":7}"#, "null"] {
            let json = format!(
                r#"{{"camera":{camera},"known":["marsh"],"shown":["bats"],"introduced":true,"tally":{tally}}}"#
            );
            let s: Saved = serde_json::from_str(&json).expect(&json);
            assert_eq!(s.known, Some(vec!["marsh".to_string()]), "{json}");
            assert_eq!(s.shown, vec!["bats".to_string()]);
        }
    }
}
