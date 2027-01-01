//! What goes between phones (`toy_kit::together`), and how a phone takes it.
//!
//! - Each phone sends its own orca a few times a second (`Pose`), and at once when it flashes (`Flash`) or
//!   asks to slap (`Slap`).
//! - The keeper (the lowest seat) sends the world a few times a second (`World`: the round, the ball, the
//!   pod, the switches, its clock and the last slaps), and every slap it decides at once (`Struck`).
//! - Everyone else adopts the keeper's world, on the keeper's clock; their own orca stays theirs.
//!
//! Everything received is checked: unknown kinds, numbers that aren't finite or are out of range, seats that
//! aren't in the ring, and long texts are dropped, so a mangled or hostile message can neither panic the toy
//! nor grow its memory.

use crate::sea::{self, Orca, Phase, Sea, Struck, ORCAS, POD, RING, SLAPS};
use serde::{Deserialize, Serialize};
use toy_kit::together::{Line, News};

/// How often a phone tells its orca, and the keeper the world (s).
const POSE_EVERY: f64 = 0.16;
const WORLD_EVERY: f64 = 0.2;
/// Slaps repeated in each world message, in case one was lost.
const RESEND: usize = 3;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "k")]
pub enum Msg {
    /// my orca: angle, distance out, height, angular speed, last flash and slap (shared clock), and my own
    /// clock as I sent it, for the keeper to hand back (`World::e`)
    #[serde(rename = "o")]
    Pose {
        a: f64,
        r: f64,
        y: f64,
        w: f64,
        f: f64,
        s: f64,
        #[serde(default)]
        c: f64,
    },
    #[serde(rename = "f")]
    Flash { t: f64 },
    #[serde(rename = "s")]
    Slap { a: f64, t: f64 },
    /// a switch turned on this phone, for the keeper to apply to everyone
    #[serde(rename = "sw")]
    Switch { i: usize, on: bool },
    #[serde(rename = "x")]
    Struck {
        id: u32,
        t: f64,
        by: u8,
        a: f64,
        n: u32,
        big: bool,
    },
    #[serde(rename = "w")]
    World(World),
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct World {
    /// the keeper's clock
    pub t: f64,
    pub n: u32,
    pub t0: f64,
    pub rest: bool,
    pub end: f64,
    pub d: f64,
    pub sc: f64,
    pub gp: f64,
    pub lk: f64,
    pub ml: f64,
    pub ea: u32,
    pub lg: u32,
    pub bo: f64,
    pub sw: [bool; 4],
    /// the pod's: angle, distance, height, speed, here, last flash, last slap, in the ring
    pub pod: Vec<[f64; 8]>,
    pub sl: Vec<[f64; 6]>,
    /// each follower's last pose clock handed back: seat, its clock, and how long the keeper held it (s),
    /// so the follower can take the way there and back out of the keeper's clock
    #[serde(default)]
    pub e: Vec<[f64; 3]>,
}

fn fine(x: f64, lo: f64, hi: f64) -> bool {
    x.is_finite() && (lo..=hi).contains(&x)
}

/// A moment in the shared clock: near enough to now to be believed.
fn when(x: f64, now: f64) -> bool {
    x.is_finite() && (x - now).abs() < 600.0
}

/// A moment the keeper keeps (the boil, the round's end): any time before now, however long ago, or a
/// little ahead (the boil is called ahead).
fn past(x: f64, now: f64) -> bool {
    x.is_finite() && x - now < 60.0
}

/// A friend's orca as it last told us, run on between messages.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    pub at: f64,
    pub a: f64,
    pub r: f64,
    pub y: f64,
    pub w: f64,
}

/// What happened this frame that the picture and the sound show: a friend's flash or slap, someone coming
/// or going.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seen {
    Flash(usize),
    Slap(usize),
    Came(usize),
    Went(usize),
    /// this phone left its room
    Parted,
    Struck(Struck),
}

pub struct Net {
    /// the keeper's clock less mine
    pub offset: f64,
    synced: bool,
    last_pose: f64,
    last_world: f64,
    last_boil: f64,
    heard: [Heard; RING],
    pub seen: Vec<Seen>,
    /// the world arrived since we joined
    pub adopted: bool,
    /// the slot this phone swims
    pub me: usize,
    /// as keeper: each seat's last pose clock, and when (shared clock) it came
    echo: [(f64, f64); RING],
}

impl Default for Net {
    fn default() -> Self {
        Net {
            offset: 0.0,
            synced: false,
            last_pose: -9.0,
            last_world: -9.0,
            last_boil: f64::NAN,
            heard: [Heard::default(); RING],
            seen: Vec::with_capacity(16),
            adopted: false,
            me: 0,
            echo: [(f64::NAN, 0.0); RING],
        }
    }
}

/// The slot this phone swims: its seat in a room; alone, the one it last swam (`last`), so an orca keeps
/// how it is drawn when its friends go.
pub fn mine(line: &Line, last: usize) -> usize {
    if line.with_friends() {
        line.me()
            .map(|m| m as usize)
            .filter(|&m| m < RING)
            .unwrap_or(last.min(RING - 1))
    } else {
        last.min(RING - 1)
    }
}

/// The seats in the ring now (alone: just this phone's).
pub fn seats(line: &Line, me: usize, out: &mut Vec<u8>) {
    out.clear();
    if line.with_friends() {
        out.extend(line.here().iter().copied().filter(|&s| (s as usize) < RING));
    }
    if out.is_empty() {
        out.push(me as u8);
    }
}

impl Net {
    /// The shared clock, from this phone's.
    pub fn now(&self, t: f64) -> f64 {
        t + self.offset
    }

    fn send(line: &mut Line, m: &Msg) {
        if let Ok(s) = serde_json::to_string(m) {
            line.send(s);
        }
    }

    pub fn flash(&self, line: &mut Line, now: f64) {
        if line.with_friends() {
            Net::send(line, &Msg::Flash { t: now });
        }
    }

    pub fn slap(&self, line: &mut Line, a: f64, now: f64) {
        if line.with_friends() && !line.keeper() {
            Net::send(line, &Msg::Slap { a, t: now });
        }
    }

    pub fn struck(line: &mut Line, s: &Struck) {
        if line.with_friends() {
            Net::send(
                line,
                &Msg::Struck {
                    id: s.id,
                    t: s.t,
                    by: s.by,
                    a: s.a,
                    n: s.n,
                    big: s.big,
                },
            );
        }
    }

    pub fn switch(line: &mut Line, i: usize, on: bool) {
        if line.with_friends() && !line.keeper() {
            Net::send(line, &Msg::Switch { i, on });
        }
    }

    /// The line's news and messages, taken into the sea. Returns whether a slap must be resolved by the
    /// keeper here: (slot, angle, when it struck on the shared clock).
    pub fn take(&mut self, line: &mut Line, sea: &mut Sea, t: f64) -> Vec<(u8, f64, f64)> {
        let mut asks = Vec::new();
        self.news(line, sea, t);
        let lowest = line.here().iter().copied().min();
        for m in line.take() {
            if m.text.len() > toy_kit::together::MOST_TEXT || (m.from as usize) >= RING {
                continue;
            }
            let Ok(msg) = serde_json::from_str::<Msg>(&m.text) else {
                continue;
            };
            let from_keeper = !line.keeper() && Some(m.from) == lowest;
            self.message(line, sea, msg, m.from as usize, from_keeper, t, &mut asks);
        }
        asks
    }

    fn news(&mut self, line: &mut Line, sea: &mut Sea, t: f64) {
        for n in line.take_news() {
            match n {
                News::Came(s) if (s as usize) < RING => self.seen.push(Seen::Came(s as usize)),
                News::Went(s) if (s as usize) < RING => self.seen.push(Seen::Went(s as usize)),
                News::Joined(_) => self.adopted = line.keeper(),
                News::Parted => {
                    self.seen.push(Seen::Parted);
                    // alone again: my clock is the shared one from here, the world goes on as it was
                    let now = self.now(t);
                    self.offset = 0.0;
                    self.synced = false;
                    shift(sea, t - now);
                }
                _ => {}
            }
        }
    }

    /// One checked message from seat `from`; `from_keeper` if it came from the room's keeper (and this
    /// phone is not it).
    #[allow(clippy::too_many_arguments)] // the line, the sea and the message's own facts, each used once
    fn message(
        &mut self,
        line: &Line,
        sea: &mut Sea,
        msg: Msg,
        from: usize,
        from_keeper: bool,
        t: f64,
        asks: &mut Vec<(u8, f64, f64)>,
    ) {
        let now = self.now(t);
        let keeper = line.keeper();
        let mine = mine(line, self.me);
        match msg {
            Msg::Pose {
                a,
                r,
                y,
                w,
                f,
                s,
                c,
            } if from != mine => {
                self.pose(sea, from, [a, r, y, w, f, s], t);
                self.echo_of(keeper, from, c, now);
            }
            Msg::Flash { t: ft } if when(ft, now) && from != mine => {
                let o = &mut sea.orcas[from];
                // flashed as it arrives here: its lag is not time the ball misses
                o.flash = ft.max(now - 0.3).min(now);
                self.seen.push(Seen::Flash(from));
            }
            Msg::Slap { a, t: st } if keeper && fine(a, -10.0, 10.0) && when(st, now) => {
                // struck when the friend's tail struck, so its star shows on every phone in the same
                // frames (a moment's lag is all the leeway: a stale or early time is brought to now)
                asks.push((from as u8, a, st.clamp(now - 0.4, now)));
            }
            Msg::Switch { i, on } if keeper && i < sea.on.len() => sea.on[i] = on,
            Msg::Struck {
                id,
                t: st,
                by,
                a,
                n,
                big,
            } if from_keeper => {
                if let Some(s) = valid_struck(id, st, by, a, n, big, now) {
                    if !sea.slaps.iter().any(|k| k.same(&s)) {
                        self.seen.push(Seen::Struck(s));
                    }
                    sea.remember(s, now);
                }
            }
            Msg::World(w) if from_keeper => self.adopt(sea, &w, t),
            _ => {}
        }
    }

    /// As keeper, a follower's pose clock kept to hand back in the next world.
    fn echo_of(&mut self, keeper: bool, from: usize, c: f64, now: f64) {
        if keeper && c.is_finite() {
            if let Some(e) = self.echo.get_mut(from) {
                *e = (c, now);
            }
        }
    }

    /// A friend's orca as they told it: angle, distance, height, speed, last flash and slap.
    fn pose(&mut self, sea: &mut Sea, from: usize, p: [f64; 6], t: f64) {
        let [a, r, y, w, f, s] = p;
        if !(fine(a, -10.0, 10.0)
            && fine(r, 0.0, 60.0)
            && fine(y, -40.0, 20.0)
            && fine(w, -5.0, 5.0))
        {
            return;
        }
        let now = self.now(t);
        self.heard[from] = Heard {
            at: t,
            a: sea::wrap(a),
            r,
            y,
            w,
        };
        let o = &mut sea.orcas[from];
        if when(f, now) && f > o.flash + 0.05 {
            o.flash = f;
        }
        if when(s, now) {
            o.slap = o.slap.max(s);
        }
    }

    /// The keeper's world taken in: its clock, the round, the ball, the pod, the switches.
    fn adopt(&mut self, sea: &mut Sea, w: &World, t: f64) {
        if !fine(w.t, -1e7, 1e9) {
            return;
        }
        let cand = w.t + self.half_trip(w, t) - t;
        let jump = !self.synced || (cand - self.offset).abs() > 1.5;
        let offset = if jump {
            cand
        } else {
            self.offset + (cand - self.offset) * 0.1
        };
        // every field judged on the clock it would set, before the clock or the sea moves
        let now = t + offset;
        if !(fine(w.d, 0.0, 1.0)
            && fine(w.sc, 0.0, sea::SCHOOL)
            && fine(w.gp, -10.0, 10.0)
            && fine(w.lk, 0.0, 1.0)
            && fine(w.ml, -10.0, 10.0)
            && when(w.t0, now)
            && past(w.bo, now)
            && past(w.end, now))
        {
            return;
        }
        if jump {
            shift(sea, cand - self.offset);
            self.synced = true;
        }
        self.offset = offset;
        let first = !self.adopted;
        self.adopted = true;
        if w.n != sea.round {
            sea.slaps = [Struck::default(); SLAPS];
        }
        sea.round = w.n;
        sea.t0 = w.t0;
        sea.phase = if w.rest { Phase::Rest } else { Phase::Herd };
        sea.ended = w.end.max(now - 600.0);
        let k = if first { 1.0 } else { 0.35 };
        sea.dense += (w.d - sea.dense) * k;
        sea.school += (w.sc - sea.school) * k;
        sea.gap = sea::wrap(w.gp);
        sea.leak = w.lk;
        sea.mill += sea::wrap(w.ml - sea.mill) * k;
        sea.eaten = w.ea.min(10_000);
        sea.last_gulls = w.lg.min(sea::MOST_GULLS);
        sea.boil = w.bo.max(now - 600.0);
        sea.on = w.sw;
        adopt_pod(sea, &w.pod, first, now);
        for s in w.sl.iter().take(RESEND) {
            if let Some(s) = valid_struck(
                s[0] as u32,
                s[1],
                s[2] as u8,
                s[3],
                s[4] as u32,
                s[5] > 0.5,
                now,
            ) {
                sea.remember(s, now);
            }
        }
    }

    /// Half the way to the keeper and back, from the pose clock it handed back to this seat (or none heard
    /// yet: 0, and the clock runs a lag behind until it is).
    fn half_trip(&self, w: &World, t: f64) -> f64 {
        w.e.iter()
            .take(RING)
            .find(|e| e[0] == self.me as f64)
            .map(|e| (t - e[1] - e[2]) * 0.5)
            .filter(|h| fine(*h, 0.0, 2.0))
            .unwrap_or(0.0)
    }

    /// The friends' orcas run on from what they last said, eased toward it.
    pub fn friends(&mut self, sea: &mut Sea, me: usize, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        let ring = sea.ring_r();
        for i in 0..RING {
            if i == me || !sea.orcas[i].on {
                continue;
            }
            let h = self.heard[i];
            if h.at <= 0.0 {
                // not heard yet: it swims round until it is
                let o = &mut sea.orcas[i];
                o.w += (3.4 / o.r.max(3.0) - o.w) * (1.0 - (-dt / 0.8).exp());
                o.a = sea::wrap(o.a + o.w * dt);
                o.r += (ring - o.r) * (1.0 - (-dt / 2.0).exp());
                o.y += (0.0 - o.y) * (1.0 - (-dt / 2.0).exp());
                continue;
            }
            let since = (t - h.at).clamp(0.0, 1.0);
            let a = sea::wrap(h.a + h.w * (since + 0.08));
            let o = &mut sea.orcas[i];
            let k = 1.0 - (-dt / 0.25).exp();
            o.w = h.w;
            o.a = sea::wrap(o.a + o.w * dt);
            o.a = sea::wrap(o.a + sea::wrap(a - o.a) * k);
            o.r += (h.r - o.r) * k;
            o.y += (h.y - o.y) * k;
        }
    }

    /// Forget a seat that left, so a newcomer in it starts fresh.
    pub fn forget(&mut self, seat: usize) {
        if let Some(h) = self.heard.get_mut(seat) {
            *h = Heard::default();
        }
        if let Some(e) = self.echo.get_mut(seat) {
            *e = (f64::NAN, 0.0);
        }
    }

    /// Tell the others my orca, and, as keeper, the world, when it's time.
    pub fn tell(&mut self, line: &mut Line, sea: &Sea, me: usize, t: f64) {
        if !line.with_friends() {
            return;
        }
        let o = sea.orcas[me];
        if t - self.last_pose >= POSE_EVERY || t < self.last_pose {
            self.last_pose = t;
            Net::send(
                line,
                &Msg::Pose {
                    a: round(o.a, 1e3),
                    r: round(o.r, 1e2),
                    y: round(o.y, 1e2),
                    w: round(o.w, 1e3),
                    f: round(o.flash, 1e3),
                    s: round(o.slap, 1e3),
                    c: round(t, 1e4),
                },
            );
        }
        // the boil called: at once, not at the next world
        let called = sea.boil != self.last_boil;
        if line.keeper() && (called || t - self.last_world >= WORLD_EVERY || t < self.last_world) {
            self.last_world = t;
            self.last_boil = sea.boil;
            let now = self.now(t);
            let mut w = world(sea, now);
            for &s in line.here() {
                let (c, got) = self
                    .echo
                    .get(s as usize)
                    .copied()
                    .unwrap_or((f64::NAN, 0.0));
                if s as usize != me && c.is_finite() && (0.0..2.0).contains(&(now - got)) {
                    w.e.push([s as f64, c, round(now - got, 1e4)]);
                }
            }
            Net::send(line, &Msg::World(w));
        }
    }
}

/// The keeper's pod taken in, eased toward (or set at once, the first time).
fn adopt_pod(sea: &mut Sea, pod: &[[f64; 8]], first: bool, now: f64) {
    for (k, p) in pod.iter().take(POD).enumerate() {
        if !(fine(p[0], -10.0, 10.0)
            && fine(p[1], 0.0, 80.0)
            && fine(p[2], -40.0, 20.0)
            && fine(p[3], -5.0, 5.0)
            && fine(p[4], 0.0, 1.0))
        {
            continue;
        }
        let o = &mut sea.orcas[RING + k];
        let lead = 0.1;
        let a = sea::wrap(p[0] + p[3] * lead);
        if first {
            o.a = a;
            o.r = p[1];
            o.y = p[2];
            o.here = p[4];
        }
        o.a = sea::wrap(o.a + sea::wrap(a - o.a) * 0.5);
        o.r += (p[1] - o.r) * 0.5;
        o.y += (p[2] - o.y) * 0.5;
        o.w = p[3];
        o.here += (p[4] - o.here) * 0.5;
        o.on = p[7] > 0.5;
        if when(p[5], now) {
            o.flash = p[5];
        }
        if when(p[6], now) {
            o.slap = p[6];
        }
    }
}

fn valid_struck(id: u32, t: f64, by: u8, a: f64, n: u32, big: bool, now: f64) -> Option<Struck> {
    (id != 0
        && when(t, now)
        && (by as usize) < ORCAS
        && fine(a, -10.0, 10.0)
        && n <= sea::MOST_STUN)
        .then_some(Struck {
            id,
            t,
            by,
            a: sea::wrap(a),
            n,
            big,
        })
}

/// The keeper's world, as sent.
pub fn world(sea: &Sea, now: f64) -> World {
    let pod = (0..POD)
        .map(|k| {
            let o: &Orca = &sea.orcas[RING + k];
            [
                round(o.a, 1e3),
                round(o.r, 1e2),
                round(o.y, 1e2),
                round(o.w, 1e3),
                round(o.here, 1e3),
                round(o.flash, 1e3),
                round(o.slap, 1e3),
                if o.on { 1.0 } else { 0.0 },
            ]
        })
        .collect();
    let mut recent: Vec<&Struck> = sea.slaps.iter().filter(|s| s.id != 0).collect();
    recent.sort_by(|a, b| b.t.total_cmp(&a.t));
    let sl = recent
        .iter()
        .take(RESEND)
        .map(|s| {
            [
                s.id as f64,
                round(s.t, 1e3),
                s.by as f64,
                round(s.a, 1e3),
                s.n as f64,
                if s.big { 1.0 } else { 0.0 },
            ]
        })
        .collect();
    World {
        t: round(now, 1e3),
        n: sea.round,
        t0: round(sea.t0, 1e3),
        rest: sea.phase == Phase::Rest,
        end: round(sea.ended, 1e3),
        d: round(sea.dense, 1e4),
        sc: round(sea.school, 1e2),
        gp: round(sea.gap, 1e3),
        lk: round(sea.leak, 1e3),
        ml: round(sea.mill, 1e3),
        ea: sea.eaten,
        lg: sea.last_gulls,
        bo: round(sea.boil, 1e3),
        sw: sea.on,
        pod,
        sl,
        e: Vec::new(),
    }
}

fn round(x: f64, k: f64) -> f64 {
    (x * k).round() / k
}

fn shift(sea: &mut Sea, by: f64) {
    sea.shift(by);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_world_fits_a_message() {
        let mut s = Sea::new(0.0);
        for i in 0..SLAPS {
            s.remember(
                Struck {
                    id: i as u32 + 1,
                    t: 1234.567 + i as f64,
                    by: 5,
                    a: -3.1,
                    n: 15,
                    big: true,
                },
                1300.0,
            );
        }
        let mut w = world(&s, 123_456.789);
        for k in 1..RING {
            w.e.push([k as f64, 98_765.432_1, 0.1234]);
        }
        let w = serde_json::to_string(&Msg::World(w)).unwrap();
        assert!(w.len() < 900, "{} bytes: {w}", w.len());
    }

    #[test]
    fn a_bad_world_moves_neither_the_clock_nor_the_sea() {
        let sea0 = Sea::new(0.0);
        let mut bad = world(&sea0, 500.0);
        bad.d = 5.0;
        let mut net = Net::default();
        let mut sea = Sea::new(0.0);
        let t0 = sea.t0;
        net.adopt(&mut sea, &bad, 10.0);
        assert_eq!(net.offset, 0.0);
        assert!(!net.synced);
        assert_eq!(sea.t0, t0);
        let good = world(&sea0, 500.0);
        net.adopt(&mut sea, &good, 10.0);
        assert!(net.synced && (net.offset - 490.0).abs() < 1e-9);
    }

    #[test]
    fn junk_is_refused() {
        for text in [
            r#"{"k":"o","a":1e308,"r":5,"y":0,"w":0,"f":0,"s":0}"#,
            r#"{"k":"w","t":"x"}"#,
            r#"{"k":"x","id":1,"t":0,"by":200,"a":0,"n":9,"big":false}"#,
            r#"[1,2,3]"#,
        ] {
            let m = serde_json::from_str::<Msg>(text);
            if let Ok(Msg::Struck { by, n, .. }) = m {
                assert!(valid_struck(1, 0.0, by, 0.0, n, false, 0.0).is_none());
            }
        }
    }
}
