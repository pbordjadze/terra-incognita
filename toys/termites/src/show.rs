//! What the panel shows now: which segments the game's program lights, from the mound's state. As in the FL
//! games, the program is all there is between the world and the glass: a segment is lit or it isn't, and
//! motion is a light stepping from one segment to the next at the program's own pace.

use crate::mound::{self, Mound, Phase};
use crate::panel::{
    Ids, Panel, CARRY, CLOUDS, MOONS, MUSHROOMS, NEST_STEPS, STALE_FRAMES, STEPS, SUNS,
};

/// The order the comb's fifteen lobes are hurt in (scattered over the three combs).
const HURT: [(usize, usize); 15] = [
    (1, 2),
    (0, 4),
    (2, 0),
    (1, 0),
    (0, 1),
    (2, 3),
    (1, 4),
    (0, 2),
    (2, 1),
    (1, 1),
    (0, 0),
    (2, 4),
    (1, 3),
    (0, 3),
    (2, 2),
];

/// The moving lights' own clocks (the program's counters), kept between frames.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counters {
    /// how far the air's marquee has stepped in each channel
    pub march: [f64; 3],
    /// the gust's streaks
    pub gust: f64,
    /// seconds left of the soldiers' drumming at a finger's knock on the nest
    pub knock: f64,
    /// the way the air is shown going (true: the day's, up the sides): it turns only once the flow has
    /// plainly turned, so a lull's wavering never flips the chevrons back and forth
    pub day: bool,
    /// seconds since the toy opened, for the program's opening sweep
    pub open: f64,
    /// the stale haze's drift: it rises as fast as air moves through the nest, and hangs where none does
    pub haze: f64,
}

impl Counters {
    /// Steps the counters by `dt` seconds at the mound's present flows.
    pub fn run(&mut self, m: &Mound, dt: f64) {
        let q = m.q.abs();
        let rate = (q * 7.0).min(9.0);
        self.march[0] += rate * dt;
        self.march[2] += rate * dt;
        self.march[1] += rate * (0.4 + 0.6 * m.through_nest) * dt;
        self.gust += (2.0 + 9.0 * m.wind) * dt;
        self.knock = (self.knock - dt).max(0.0);
        self.open += dt;
        self.haze = (self.haze + (0.8 + 2.5 * m.through_nest.min(1.0)) * dt) % 3000.0;
        if m.q > 0.15 {
            self.day = true;
        } else if m.q < -0.15 {
            self.day = false;
        }
        for c in &mut self.march {
            *c %= 3000.0;
        }
        self.gust %= 3000.0;
    }
}

fn on(out: &mut [bool], i: usize) {
    if let Some(o) = out.get_mut(i) {
        *o = true;
    }
}

/// Lights `out` (one flag a segment) for the mound at play time `t`.
pub fn lit(m: &Mound, c: &Counters, t: f64, p: &Panel, out: &mut [bool]) {
    out.iter_mut().for_each(|o| *o = false);
    let ids = &p.ids;
    if sweep(c.open, p, out) {
        return;
    }
    sky(m, c, t, ids, out);
    airflow(m, c, ids, out);
    tunnels(m, t, ids, out);
    garden(m, c, t, ids, out);
    colony(m, c, t, ids, out);
    tally(m, ids, out);
}

/// How long the program's opening sweep takes (s).
pub const SWEEP: f64 = 1.4;

/// The program's opening, as it starts: a band of lit segments passing down the whole panel, every anode
/// shown once, then the game. True while it runs.
fn sweep(open: f64, p: &Panel, out: &mut [bool]) -> bool {
    if open >= SWEEP {
        return false;
    }
    let band = (open / SWEEP) as f32 * 250.0 - 20.0;
    for (k, seg) in p.segs.iter().enumerate() {
        if (seg.y - band).abs() < 18.0 {
            out[k] = true;
        }
    }
    true
}

fn sky(m: &Mound, c: &Counters, t: f64, ids: &Ids, out: &mut [bool]) {
    let h = m.clock();
    // a day survived: the sun comes up on the horizon at once, the night gone (the win's own picture)
    if let Phase::Won(w) = m.phase {
        if w > 0.6 {
            on(out, ids.sun[0]);
            return;
        }
    }
    if (6.0..=18.5).contains(&h) {
        let i = (((h - 6.0) / 12.0) * (SUNS - 1) as f64).round() as usize;
        on(out, ids.sun[i.min(SUNS - 1)]);
    } else {
        let n = if h > 18.0 { h - 18.5 } else { h + 5.5 };
        let i = ((n / 11.0) * MOONS as f64)
            .floor()
            .clamp(0.0, (MOONS - 1) as f64) as usize;
        on(out, ids.moon[i]);
        for (k, &s) in ids.stars.iter().enumerate() {
            // a star dims now and then, as the program skips it (twinkling, of a kind)
            let skip = ((t * 1.3 + k as f64 * 0.77).floor() as i64 * 7 + k as i64) % 11 == 0;
            if !skip {
                on(out, s);
            }
        }
    }
    let c0 = m.season.cloud;
    if c0 > 0.0 && (m.h - c0).abs() < 1.3 {
        let i = (((m.h - c0 + 1.3) / 2.6) * CLOUDS as f64)
            .floor()
            .clamp(0.0, (CLOUDS - 1) as f64) as usize;
        on(out, ids.cloud[i]);
    }
    if m.wind > 0.45 {
        let s = c.gust.floor() as usize;
        on(out, ids.wind[s % 4]);
        if m.wind > 0.8 {
            on(out, ids.wind[(s + 2) % 4]);
        }
    }
}

/// Seconds into a lost garden's held moment, if it is in one.
pub fn held(m: &Mound) -> Option<f64> {
    match m.phase {
        Phase::Lost(_, s) if s < mound::PAUSE => Some(s),
        _ => None,
    }
}

fn airflow(m: &Mound, c: &Counters, ids: &Ids, out: &mut [bool]) {
    if m.q.abs() < 0.06 || held(m).is_some() {
        return;
    }
    let day = c.day;
    for ch in 0..3 {
        // the day's way: up the outer channels, down the chimney; at night the other way
        let up = if ch == 1 { !day } else { day };
        let temp = if ch == 1 { m.tc } else { m.tf };
        let warm = temp > 26.0;
        let k = c.march[ch].floor() as usize;
        let strong = m.q.abs() > 0.45;
        for s in 0..STEPS {
            // the chimney's foot only carries air while the nest is open to it
            if ch == 1 && s == 0 && m.through_nest < 0.25 {
                continue;
            }
            let pos = if up { s } else { STEPS - 1 - s };
            let every = if strong { 2 } else { 3 };
            if (pos + 3000 - k % 3000).is_multiple_of(every) {
                on(out, ids.air(ch, up, warm, s));
            }
        }
    }
    // the chimney's air on into the nest and over the combs, lit in the nest's own warmth: red as the
    // garden nears too hot, cyan else (the marquee carried on from the chimney's foot)
    if m.through_nest < 0.25 {
        return;
    }
    let warm = m.tn > mound::WARM_HI - 1.5;
    let k = c.march[1].floor() as usize;
    let every = if m.q.abs() > 0.45 { 2 } else { 3 };
    for s in 0..NEST_STEPS {
        // the nest's steps continue the chimney's below its foot (`s` 0 the lowest): by day the air comes
        // down into it after the chimney's last step, at night it starts here and goes on up
        let pos = if day {
            STEPS + (NEST_STEPS - 1 - s)
        } else {
            s + 3000 - NEST_STEPS
        };
        if (pos + 3000 - k % 3000).is_multiple_of(every) {
            on(out, ids.nest_air(!day, warm, s));
        }
    }
}

fn tunnels(m: &Mound, t: f64, ids: &Ids, out: &mut [bool]) {
    let pose = (t * 6.0).floor() as usize % 2;
    for (i, d) in m.doors.iter().enumerate() {
        if d.work > 0.0 {
            on(out, ids.digger[i * 2 + pose]);
            on(out, ids.pellet[i * 2 + pose]);
            if d.openness() > 0.5 {
                on(out, ids.open[i]);
            } else {
                on(out, ids.plug[i]);
            }
        } else if d.open {
            on(out, ids.open[i]);
        } else {
            on(out, ids.plug[i]);
        }
    }
}

fn garden(m: &Mound, c: &Counters, t: f64, ids: &Ids, out: &mut [bool]) {
    lobes(m, ids, out);
    cues(m, c, t, ids, out);
    ending(m, ids, out);
}

/// The comb's fifteen lobes: sound, browned or furred, as hurt as the garden is (or carried away). Through a
/// lost garden's held moment they are dark, so its cause's mark is the one thing lit at the combs.
fn lobes(m: &Mound, ids: &Ids, out: &mut [bool]) {
    if held(m).is_some() {
        return;
    }
    let total = m.brown + m.weed;
    let hurt = ((1.0 - m.health) * 15.0).round() as usize;
    let brown_share = if total > 0.0 { m.brown / total } else { 0.5 };
    let browns = (hurt as f64 * brown_share).round() as usize;
    let (gone, all) = match m.phase {
        // carried out a lobe at a time, once the held moment has passed
        Phase::Lost(k, s) if k.browns() => (((s - CARRIED) / 0.33).max(0.0) as usize, Some(1)),
        Phase::Lost(..) => (0, Some(2)),
        // a day survived: the combs shine twice as the dawn comes
        Phase::Won(s) if s < 1.6 && (s * 5.0).floor() as usize % 2 == 1 => (15, None),
        _ => (0, None),
    };
    for (k, &(cb, lb)) in HURT.iter().enumerate() {
        if 14usize.saturating_sub(k) < gone {
            continue;
        }
        let state = all.unwrap_or(match (k < hurt, k < browns) {
            (false, _) => 0,
            (true, true) => 1,
            (true, false) => 2,
        });
        on(out, ids.lobe(cb, lb, state));
    }
}

/// When the workers come for a browned comb (after the panel's held moment).
const CARRIED: f64 = mound::PAUSE + 0.4;

/// What is going wrong, at each comb, each cause its own mark: as it nears the band's edge its mark blinks
/// slowly; past the edge it is lit and moving. A lost garden keeps only its cause's mark lit, alone at the
/// darkened combs through the held moment, so the loss names what did it.
fn cues(m: &Mound, c: &Counters, t: f64, ids: &Ids, out: &mut [bool]) {
    let frame = (t * 4.0).floor() as usize % 2;
    // the stale haze drifts up only as fast as air moves through the nest, and hangs where it doesn't
    let drift = c.haze.floor() as usize % STALE_FRAMES;
    let level = match m.phase {
        Phase::Play => m.near(),
        Phase::Lost(k, s) => {
            let mut l = [0.0; 4];
            if s < mound::ENDING - 0.4 {
                l[k as usize] = 2.0;
            }
            l
        }
        Phase::Won(_) => [0.0; 4],
    };
    let slow = (t * 1.6).fract() < 0.55;
    for (cause, &n) in level.iter().enumerate() {
        let lit = n >= 1.0 || (n >= 0.6 && slow);
        if !lit {
            continue;
        }
        for comb in 0..3 {
            match cause {
                0 => on(out, ids.heat[comb * 2 + frame]),
                1 => on(out, ids.crack[comb]),
                2 => on(out, ids.cold[comb]),
                _ => on(out, ids.stale[comb * STALE_FRAMES + drift]),
            }
        }
    }
}

/// A lost garden's last scene: the comb carried out, or the weed's stalks rising.
fn ending(m: &Mound, ids: &Ids, out: &mut [bool]) {
    match m.phase {
        Phase::Lost(k, s) if k.browns() => {
            let i = ((s - CARRIED) / 0.33).max(0.0) as usize % CARRY;
            if s > CARRIED && s < mound::ENDING - 0.6 {
                on(out, ids.carry[i]);
            }
        }
        Phase::Lost(_, s) => {
            for c in 0..3 {
                for k in 0..3 {
                    if s > CARRIED + 0.9 * k as f64 + 0.3 * c as f64 {
                        on(out, ids.stalk[c * 3 + k]);
                    }
                }
            }
        }
        _ => {}
    }
}

fn colony(m: &Mound, c: &Counters, t: f64, ids: &Ids, out: &mut [bool]) {
    let alarm = m.alarm().max(if c.knock > 0.0 { 0.6 } else { 0.0 });
    let alarmed = alarm > 0.15;
    // (a lost garden's workers stand still through the held moment, then are gone)
    let lost = matches!(m.phase, Phase::Lost(..)) && held(m).is_none();
    let n = ids.worker.len() / 2;
    for k in 0..n {
        // alarmed, the workers hurry and those near the walls go deeper in; a lost garden empties
        if lost || (alarmed && k >= 4) {
            continue;
        }
        let rate = if alarmed { 5.0 } else { 1.6 };
        let pose = ((t * rate + k as f64 * 0.37).floor() as usize) % 2;
        let pose = if held(m).is_some() { 0 } else { pose };
        on(out, ids.worker[k * 2 + pose]);
    }
    for s in 0..3 {
        // soldiers stand guard; in alarm they drum their heads on the floor (drawn every other strike)
        let pose = if alarmed && !lost {
            let strikes = 11.0 * (0.6 + 0.4 * (alarm / 2.0).min(1.0));
            ((t * strikes * 0.5 + s as f64 * 0.31).floor() as usize) % 2
        } else {
            0
        };
        on(out, ids.soldier[(s * 2 + pose) * 2]);
        on(out, ids.soldier[(s * 2 + pose) * 2 + 1]);
    }
}

fn tally(m: &Mound, ids: &Ids, out: &mut [bool]) {
    let mut shown = m.tally as usize;
    if let Phase::Won(s) = m.phase {
        for (k, &f) in ids.fruit.iter().enumerate() {
            // one with each note of the dawn's tune
            if s > 0.2 * k as f64 && s < mound::ENDING - 0.3 {
                on(out, f);
            }
        }
        // today's mushroom joins the row once the fruiting has shown
        if s < 0.6 {
            shown = shown.saturating_sub(1);
        }
    }
    // past ten days the row starts again, as a counter wraps
    let row = if shown == 0 {
        0
    } else {
        (shown - 1) % MUSHROOMS + 1
    };
    for &k in ids.mushroom.iter().take(row) {
        on(out, k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dawn_air_shows() {
        let p = Panel::new();
        let mut m = Mound::new(1);
        m.run(0.5);
        let c = Counters {
            open: SWEEP,
            ..Counters::default()
        };
        let mut out = vec![false; p.segs.len()];
        lit(&m, &c, 0.5, &p, &mut out);
        let n = p.ids.air.iter().filter(|&&i| out[i]).count();
        println!("q {} tf {} tc {} air lit {n}", m.q, m.tf, m.tc);
        assert!(n >= 4);
    }
}
