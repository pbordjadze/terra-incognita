//! The music: a lancaran in slendro pathet manyura, as a village or school gamelan in Yogyakarta plays one.
//! A gongan is sixteen beats (keteg), its colotomic frame `TWTN TPTN TPTN TPTG` (Wikipedia, "Lancaran"):
//! the kethuk (T) on every odd beat, the kenong (N) every fourth, the kempul (P) between them but not in the
//! first quarter (the wela, W), and the gong ageng with the last kenong. The balungan (the skeleton melody)
//! is played by the sarons; in irama lancar it falls on every other beat (nibani), and when the kendhang
//! slows the pace to irama tanggung the elaborating instruments double their notes to each beat (the peking
//! one to two, Wikipedia, "Irama") and the saron fills every beat (mlaku).
//!
//! The clock is a beat position that only moves forward: `beat` counts beats since the piece began, its
//! pace (`dur`, seconds a beat) gliding to the section's. Everything that sounds is a [`Stroke`] at a
//! position; the sound is told each one shortly before its time, at its sample (`sound.rs`).
//!
//! Invented, for the toy (SOURCES.md): the two gongan of balungan (in the manner of a lancaran in manyura,
//! not a named piece), the kendhang's pattern, the bonang's part, and the sections' tempi.

use serde::{Deserialize, Serialize};

/// Beats in a gongan.
pub const GONGAN: i64 = 16;

/// Which player's instrument: the four seats round the phone (`Seats::facing(4)`'s order: bottom, right,
/// top, left).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    /// The saron barung: the balungan.
    Saron,
    /// The kendhang: the drummer, who leads.
    Kendhang,
    /// The gong ageng and the kempul, hung in their frame.
    Gong,
    /// The kenong and the kethuk, in their frame.
    Kenong,
}

pub const PARTS: [Part; 4] = [Part::Saron, Part::Kendhang, Part::Gong, Part::Kenong];

impl Part {
    pub fn index(self) -> usize {
        match self {
            Part::Saron => 0,
            Part::Kendhang => 1,
            Part::Gong => 2,
            Part::Kenong => 3,
        }
    }
}

/// The kendhang's strokes (the drummer's syllables): dhah (both heads), tak (the small head slapped),
/// dhung (the big head open), ket (the small head damped: also the sound of a stroke that misses).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    Dhah,
    Tak,
    Dhung,
    Ket,
}

/// What sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Inst {
    /// slendro note 1, 2, 3, 5, 6 and its octave (-1, 0, 1) on each keyed instrument
    Saron(u8, i8),
    Demung(u8, i8),
    Peking(u8, i8),
    Bonang(u8, i8),
    Kethuk,
    Kenong(u8),
    Kempul(u8),
    Gong,
    Kendhang(Drum),
}

/// One stroke: where (beat position), whose part (None: the toy's own, never a seat's), what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub pos: f64,
    pub part: Option<Part>,
    pub inst: Inst,
}

/// The balungan, beat by beat (0 a rest), two gongan in turn. Kenong beats land on the gongan's
/// tones: A ends on 6, B on 2, the gong tones of manyura.
const MLAKU: [[u8; 16]; 2] = [
    [5, 3, 1, 2, 5, 3, 1, 2, 3, 5, 6, 3, 2, 3, 5, 6],
    [6, 5, 2, 3, 2, 1, 5, 6, 3, 2, 1, 6, 5, 3, 1, 2],
];
/// The same two gongan as irama lancar plays them: a note on every other beat.
const NIBANI: [[u8; 16]; 2] = [
    [0, 3, 0, 2, 0, 3, 0, 2, 0, 5, 0, 3, 0, 5, 0, 6],
    [0, 5, 0, 3, 0, 5, 0, 6, 0, 1, 0, 6, 0, 3, 0, 2],
];

/// The pace's density (Wikipedia, "Irama": the peking's notes a balungan beat).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Irama {
    Lancar,
    Tanggung,
}

impl Irama {
    pub fn peking(self) -> i64 {
        match self {
            Irama::Lancar => 1,
            Irama::Tanggung => 2,
        }
    }
}

/// A stretch of the piece: its irama and pace, for so many gongan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub irama: Irama,
    pub dur: f64,
    pub gongan: i64,
}

/// The pieces' shapes. Left alone, the gamelan plays round lancar and tanggung for ever; a match is one
/// performance: lancar, the kendhang slowing it to tanggung, then back up fast (seseg) to the end (suwuk).
pub const ALONE: [Section; 3] = [
    Section {
        irama: Irama::Lancar,
        dur: 0.5,
        gongan: 2,
    },
    Section {
        irama: Irama::Tanggung,
        dur: 0.92,
        gongan: 1,
    },
    Section {
        irama: Irama::Lancar,
        dur: 0.5,
        gongan: 1,
    },
];
pub const MATCH: [Section; 3] = [
    Section {
        irama: Irama::Lancar,
        dur: 0.5,
        gongan: 2,
    },
    Section {
        irama: Irama::Tanggung,
        dur: 0.9,
        gongan: 1,
    },
    Section {
        irama: Irama::Lancar,
        dur: 0.42,
        gongan: 2,
    },
];

/// Beats of rest before the kendhang's buka after an ending, and the buka's length.
const REST: f64 = 6.0;
const BUKA: i64 = 4;

/// Where in a gongan a beat is: 1 to 16.
pub fn keteg(n: i64) -> i64 {
    n.rem_euclid(GONGAN) + 1
}

/// The balungan note on beat `n` (0 a rest) in `irama`.
pub fn balungan(n: i64, irama: Irama) -> u8 {
    let g = n.div_euclid(GONGAN).rem_euclid(2) as usize;
    let k = n.rem_euclid(GONGAN) as usize;
    match irama {
        Irama::Lancar => NIBANI[g][k],
        Irama::Tanggung => MLAKU[g][k],
    }
}

/// The note the melody is heading for from beat `n`: the next sounding balungan note (the kenong and the
/// elaborating instruments play toward it).
pub fn heading(n: i64) -> u8 {
    (0..8)
        .map(|d| {
            MLAKU[(n + d).div_euclid(GONGAN).rem_euclid(2) as usize]
                [(n + d).rem_euclid(GONGAN) as usize]
        })
        .find(|&x| x != 0)
        .unwrap_or(6)
}

/// The kendhang's pattern in half beats from a kenongan's first beat (invented in a lancaran's manner); the
/// last kenongan before the gong closes on dhah with it.
fn drum_at(half: i64, last: bool) -> Option<Drum> {
    use Drum::*;
    if last {
        [
            Some(Dhung),
            None,
            Some(Tak),
            Some(Tak),
            Some(Dhung),
            Some(Dhung),
            Some(Dhah),
            None,
        ][half as usize]
    } else {
        [
            Some(Dhung),
            Some(Tak),
            None,
            Some(Tak),
            Some(Dhah),
            Some(Tak),
            Some(Dhung),
            Some(Tak),
        ][half as usize]
    }
}

/// The strokes of one quarter-beat grid point `q` (position q / 4) in `irama`, pushed onto `out`. Every
/// seat's strokes are named with their part; the rest are the toy's.
pub fn strokes_at(q: i64, irama: Irama, out: &mut Vec<Stroke>) {
    let pos = q as f64 / 4.0;
    let n = q.div_euclid(4);
    let sub = q.rem_euclid(4);
    let k = keteg(n);
    let mut put = |part: Option<Part>, inst: Inst| out.push(Stroke { pos, part, inst });
    if sub == 0 {
        // the colotomic frame
        if k % 2 == 1 {
            put(Some(Part::Kenong), Inst::Kethuk);
        }
        if k % 4 == 0 {
            put(Some(Part::Kenong), Inst::Kenong(heading(n)));
        }
        if k == 6 || k == 10 || k == 14 {
            put(Some(Part::Gong), Inst::Kempul(heading(n)));
        }
        if k == 16 {
            put(Some(Part::Gong), Inst::Gong);
        }
        let b = balungan(n, irama);
        if b != 0 {
            put(Some(Part::Saron), Inst::Saron(b, 0));
            put(None, Inst::Demung(b, 0));
        }
    }
    // the peking: one note a beat in lancar, two in tanggung, each the note the melody heads for, played
    // a beat ahead and twice (the way a peking anticipates)
    let per = irama.peking();
    if sub % (4 / per) == 0 {
        let ahead = heading(n + 1);
        put(None, Inst::Peking(ahead, 0));
    }
    // the bonang: the coming note's octave on the off-beats in lancar (gembyang), the two notes either side
    // of the coming one in turn in tanggung (in the manner of mipil)
    match irama {
        Irama::Lancar if sub == 2 => put(None, Inst::Bonang(heading(n + 1), 0)),
        Irama::Tanggung if sub % 2 == 0 => {
            let to = heading(n + 1);
            let note = if (q / 2) % 2 == 0 { below(to) } else { to };
            put(None, Inst::Bonang(note, 0));
        }
        _ => {}
    }
    // the kendhang, on half beats
    if sub % 2 == 0 {
        let first = n - (k - 1) % 4;
        let half = (n - first) * 2 + sub / 2;
        if let Some(d) = drum_at(half, k > 12) {
            put(Some(Part::Kendhang), Inst::Kendhang(d));
        }
    }
}

/// The slendro note below `n`.
fn below(n: u8) -> u8 {
    match n {
        1 => 6,
        2 => 1,
        3 => 2,
        5 => 3,
        _ => 5,
    }
}

/// The buka: the kendhang alone into the first gong (quarter grid point `q`, beats -BUKA..0).
fn buka_at(q: i64, out: &mut Vec<Stroke>) {
    let pos = q as f64 / 4.0;
    let half = q.div_euclid(2) + BUKA * 2;
    if q.rem_euclid(2) != 0 || half < 0 {
        return;
    }
    let d = match half {
        0 | 2 => Some(Drum::Tak),
        4 => Some(Drum::Dhung),
        5 => Some(Drum::Tak),
        6 => Some(Drum::Dhah),
        _ => None,
    };
    if let Some(d) = d {
        out.push(Stroke {
            pos,
            part: Some(Part::Kendhang),
            inst: Inst::Kendhang(d),
        });
    }
}

/// The piece being played: the clock, its plan, and where it is in it.
#[derive(Clone, Debug)]
pub struct Cycle {
    /// beats since the piece began (negative: resting, then the buka)
    pub beat: f64,
    /// seconds a beat now, and the pace it glides to
    pub dur: f64,
    target: f64,
    pub irama: Irama,
    plan: &'static [Section],
    /// the section being played, and the beat it began on
    pub section: usize,
    began: i64,
    /// the piece ends at the gong of beat `end` (a match's suwuk)
    pub end: Option<i64>,
    /// quarter-beat grid points told to the sound so far
    told: i64,
    /// switches: the kendhang changes irama (off: lancar throughout)
    pub irama_on: bool,
    /// the section changed at the last gong (for the match's rounds): which one ended
    pub ended: Vec<usize>,
}

impl Cycle {
    pub fn new() -> Cycle {
        Cycle {
            beat: 0.0,
            dur: ALONE[0].dur,
            target: ALONE[0].dur,
            irama: Irama::Lancar,
            plan: &ALONE,
            section: 0,
            began: 0,
            end: None,
            told: -1,
            irama_on: true,
            ended: Vec::new(),
        }
    }

    fn sec(&self) -> Section {
        let mut s = self.plan[self.section % self.plan.len()];
        if !self.irama_on {
            s.irama = Irama::Lancar;
            s.dur = s.dur.min(0.5);
        }
        s
    }

    /// The beat a section's last gong falls on.
    fn section_end(&self) -> i64 {
        self.began + self.sec().gongan * GONGAN - 1
    }

    /// A match begins: its plan from the next gongan on (what is playing goes on to its gong).
    pub fn play_match(&mut self) {
        let n = self.beat.floor() as i64;
        let next = (n.div_euclid(GONGAN) + 1) * GONGAN;
        self.plan = &MATCH;
        self.section = 0;
        // the gongan under way is the first section's first
        self.began = next - GONGAN;
        self.end = None;
        self.target = self.sec().dur;
        self.ended.clear();
    }

    /// The piece ends (suwuk) at the coming section's end, then rests and begins again alone.
    pub fn suwuk(&mut self) {
        self.end = Some(self.section_end());
    }

    /// Back to playing alone from the next gong.
    pub fn alone(&mut self) {
        if std::ptr::eq(self.plan, &ALONE[..]) {
            return;
        }
        let n = self.beat.floor() as i64;
        self.plan = &ALONE;
        self.section = 0;
        self.began = (n.div_euclid(GONGAN) + 1) * GONGAN - GONGAN;
        self.end = None;
    }

    /// The time (seconds from now) of beat position `pos`, at the pace now.
    pub fn when(&self, pos: f64) -> f64 {
        (pos - self.beat) * self.dur
    }

    /// The clock moves `dt` seconds; every stroke due within `ahead` seconds that hasn't been told is pushed
    /// onto `out` (each once, in order).
    pub fn run(&mut self, dt: f64, ahead: f64, out: &mut Vec<Stroke>) {
        let dt = dt.clamp(0.0, 0.25);
        // the pace: the kendhang slows or quickens it through the section's last kenongan, into the next
        let n = self.beat.floor() as i64;
        let into_last = n >= self.section_end() - 4;
        if into_last && self.end.is_none() {
            let next = self.plan[(self.section + 1) % self.plan.len()];
            self.target = if self.irama_on {
                next.dur
            } else {
                next.dur.min(0.5)
            };
        } else if let Some(e) = self.end {
            // the suwuk: the last gongan slows and the last kenongan broadens
            let left = (e as f64 - self.beat).max(0.0);
            self.target = self.sec().dur * if left < 4.0 { 1.6 } else { 1.15 };
        } else {
            self.target = self.sec().dur;
        }
        let k = 1.0 - (-dt / (1.2 * self.dur.max(0.2))).exp();
        self.dur += (self.target - self.dur) * k;
        self.dur = self.dur.clamp(0.25, 2.0);
        let before = self.beat;
        self.beat += dt / self.dur;
        self.cross(before);
        // tell the strokes now due
        let last = ((self.beat + ahead / self.dur) * 4.0).floor() as i64;
        let first = self.told + 1;
        // (after a jump of the clock, only the strokes still to come)
        let first = first.max((self.beat * 4.0).floor() as i64 - 1);
        for q in first..=last.min(first + 64) {
            self.strokes_of(q, out);
            self.told = q;
        }
    }

    /// The strokes of grid point `q` as the piece stands (the rest and the buka before beat 0, nothing past
    /// the end's gong).
    fn strokes_of(&self, q: i64, out: &mut Vec<Stroke>) {
        let n = q.div_euclid(4);
        if n < 0 {
            buka_at(q, out);
            if q == -4 {
                // the buka lands on the gong that opens the piece
                out.push(Stroke {
                    pos: -1.0,
                    part: Some(Part::Gong),
                    inst: Inst::Gong,
                });
            }
            return;
        }
        if let Some(e) = self.end {
            if n > e {
                return;
            }
        }
        let irama = self.irama_of(n);
        let before = out.len();
        strokes_at(q, irama, out);
        if let Some(e) = self.end {
            // the last stroke is the gong, the kenong and the saron: nothing after it on the beat
            if n == e && q.rem_euclid(4) != 0 {
                out.truncate(before);
            }
        }
    }

    /// The irama beat `n` is played in: a section's own from its first gong.
    fn irama_of(&self, n: i64) -> Irama {
        if n >= self.began {
            self.sec().irama
        } else {
            self.irama
        }
    }

    /// The clock crossed from `before` to `self.beat`: gongs end sections.
    fn cross(&mut self, before: f64) {
        let (a, b) = (before.floor() as i64, self.beat.floor() as i64);
        for n in (a + 1)..=b {
            if n == 0 && before < 0.0 {
                self.began = 0;
            }
            if let Some(e) = self.end {
                if n == e + 1 {
                    // the piece has ended: rest, then the buka, then begin again alone
                    self.ended.push(self.section);
                    self.plan = &ALONE;
                    self.section = 0;
                    self.end = None;
                    self.beat -= (e + 1) as f64 + REST + BUKA as f64;
                    self.told = (self.beat * 4.0).floor() as i64;
                    self.began = 0;
                    self.irama = Irama::Lancar;
                    self.dur = ALONE[0].dur;
                    return;
                }
            }
            if n == self.section_end() + 1 {
                self.ended.push(self.section);
                self.section += 1;
                self.began = n;
                if std::ptr::eq(self.plan, &ALONE[..]) {
                    self.section %= ALONE.len();
                }
            }
            if n >= self.began && keteg(n) == 1 {
                self.irama = self.sec().irama;
            }
        }
    }

    /// The beat as a gongan's fraction (0 at its start, 1 at its gong), for the wheel.
    pub fn round(&self) -> f64 {
        (self.beat + 1.0).rem_euclid(GONGAN as f64) / GONGAN as f64
    }

    /// Whether the gamelan is resting (after an ending, before the buka).
    pub fn resting(&self) -> bool {
        self.beat < -(BUKA as f64)
    }

    /// The strokes of `part` after position `from`, up to and with `to` (for judging a seat's touches).
    pub fn part_between(&self, part: Part, from: f64, to: f64, out: &mut Vec<Stroke>) {
        let (a, b) = ((from * 4.0).floor() as i64 + 1, (to * 4.0).floor() as i64);
        let start = out.len();
        for q in a..=b.min(a + 64) {
            self.strokes_of(q, out);
        }
        let mut i = start;
        while i < out.len() {
            if out[i].part == Some(part) {
                i += 1;
            } else {
                out.swap_remove(i);
            }
        }
        out[start..].sort_by(|x, y| x.pos.total_cmp(&y.pos));
    }
}

impl Default for Cycle {
    fn default() -> Cycle {
        Cycle::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_is_a_lancaran() {
        // TWTN TPTN TPTN TPTG
        let mut out = Vec::new();
        let mut frame = String::new();
        for n in 0..16 {
            out.clear();
            strokes_at(n * 4, Irama::Lancar, &mut out);
            let has = |f: &dyn Fn(&Inst) -> bool| out.iter().any(|s| f(&s.inst));
            let c = if has(&|i| *i == Inst::Gong) {
                'G'
            } else if has(&|i| matches!(i, Inst::Kenong(_))) {
                'N'
            } else if has(&|i| matches!(i, Inst::Kempul(_))) {
                'P'
            } else if has(&|i| *i == Inst::Kethuk) {
                'T'
            } else {
                'W'
            };
            frame.push(c);
        }
        assert_eq!(frame, "TWTNTPTNTPTNTPTG");
    }

    #[test]
    fn kenong_beats_hold_the_gong_tones() {
        assert_eq!(MLAKU[0][15], 6);
        assert_eq!(MLAKU[1][15], 2);
        for g in 0..2 {
            for k in [3, 7, 11, 15] {
                assert_eq!(MLAKU[g][k], NIBANI[g][k], "kenong beat {k} of gongan {g}");
            }
        }
    }

    #[test]
    fn a_match_slows_to_tanggung_and_ends() {
        let mut c = Cycle::new();
        let mut out = Vec::new();
        c.play_match();
        let mut saw_tanggung = false;
        let mut t = 0.0;
        while t < 120.0 && c.ended.len() < 3 {
            c.run(1.0 / 60.0, 0.1, &mut out);
            saw_tanggung |= c.irama == Irama::Tanggung;
            if c.section == 2 && c.end.is_none() {
                c.suwuk();
            }
            t += 1.0 / 60.0;
        }
        assert!(saw_tanggung);
        assert_eq!(c.ended.len(), 3, "{t}");
        assert!(t < 60.0, "a match lasts under a minute: {t}");
    }

    #[test]
    fn every_stroke_is_told_once_in_order() {
        let mut c = Cycle::new();
        let mut out = Vec::new();
        for _ in 0..3000 {
            c.run(1.0 / 60.0, 0.1, &mut out);
        }
        let gongs = out.iter().filter(|s| s.inst == Inst::Gong).count();
        assert!(gongs >= 3);
        for w in out.windows(2) {
            assert!(w[1].pos >= w[0].pos);
        }
    }
}
