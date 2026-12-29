//! Gifts: something one reader makes in a toy and leaves for a friend, who finds it later (a bottle thrown into
//! the sea, a stone on a cairn). The whole gift rides in the link the frame shares, after the toy's id:
//!
//! ```text
//! https://paulbordjadze.com/terraforma/#bottle/~AQIDBAU…
//! ```
//!
//! so nothing is stored anywhere and no one need be there at the same time. A browser never sends what follows
//! `#` to the server: the gift goes from one reader's share sheet to the friend's screen and nowhere else.
//!
//! - A toy makes one (`Toy::take_share`, asked once a frame): `Share { toy, bytes, words }`, its own few bytes
//!   (at most `MOST` before packing). The kit packs them (a version byte, the bytes, a 16-bit check, in
//!   base64url) and the frame shows its share sheet with the link (`chrome::Out::Share`).
//! - A friend opens the link: the frame hands it over (`chrome::In::Gift { link }`); the kit unpacks it and the
//!   toy gets the bytes (`Toy::received`), or nothing if the link was cut or changed. Terra opens the toy named
//!   first and hands the gift on once that toy is ready. A link is anyone's to write: a toy checks every byte
//!   it reads (finite numbers, ranges, lengths) and never panics on one.
//! - Time is the gift's other half: a toy keeps the sending time in its bytes and reads the time now from
//!   `now()`, the wall clock (in the headless check a fixed day, moved on by a plan's `"days_later"`, so a
//!   plan's frames are the same on every run).
//!
//! The check: a plan's `{"t": 9, "gift": "last"}` hands the toy the last link it shared this run (or a link
//! written out); every share is logged to `<out>/shares.txt`. The monkey hands it cut, changed and junk links.

/// Where a gift's link opens: Terra on the web, which every phone and computer can open.
pub const BASE: &str = "https://paulbordjadze.com/terraforma/";

/// The most bytes a toy's gift may hold (the link stays under about 1,500 characters, which every messaging
/// app carries whole).
pub const MOST: usize = 1000;

const VERSION: u8 = 1;

/// A gift a toy asks the frame to share.
#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    /// The toy's id, as Terra's light has it (doors.rs).
    pub toy: String,
    /// The gift, in the toy's own few bytes (at most `MOST`).
    pub bytes: Vec<u8>,
    /// A few words for the share sheet's message (no reader's text: the toy's own).
    pub words: String,
}

impl Share {
    /// The part after `#`: `<toy>/~<packed>`. None if the gift is too big.
    pub fn link(&self) -> Option<String> {
        (self.bytes.len() <= MOST && valid_id(&self.toy))
            .then(|| format!("{}/~{}", self.toy, pack(&self.bytes)))
    }
}

/// A gift opened from a link.
#[derive(Clone, Debug, PartialEq)]
pub struct Gift {
    pub toy: String,
    pub bytes: Vec<u8>,
}

/// Reads a link's part after `#` (`bottle/~AQID…`, or a whole URL), or None if it holds no gift, or one cut
/// or changed on the way.
pub fn open(link: &str) -> Option<Gift> {
    let hash = link.rsplit_once('#').map_or(link, |(_, h)| h);
    let (toy, packed) = hash.split_once("/~")?;
    if !valid_id(toy) {
        return None;
    }
    Some(Gift {
        toy: toy.to_owned(),
        bytes: unpack(packed)?,
    })
}

/// A toy id as Terra's lights have them: a few lowercase letters and digits.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 24
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// The bytes as a link carries them: a version byte, the bytes, a 16-bit check, in base64url without padding.
pub fn pack(bytes: &[u8]) -> String {
    let mut all = Vec::with_capacity(bytes.len() + 3);
    all.push(VERSION);
    all.extend_from_slice(bytes);
    let c = check(&all);
    all.extend_from_slice(&c.to_be_bytes());
    encode(&all)
}

/// The bytes back from `pack`, or None if they were cut, changed, too many or of another version.
pub fn unpack(s: &str) -> Option<Vec<u8>> {
    // (a share sheet or a chat app may add a full stop, a space or a line's end after the link)
    let s = s.trim_end_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    if s.len() > (MOST + 3).div_ceil(3) * 4 {
        return None;
    }
    let all = decode(s)?;
    if all.len() < 3 || all[0] != VERSION {
        return None;
    }
    let (body, c) = all.split_at(all.len() - 2);
    (check(body).to_be_bytes() == [c[0], c[1]]).then(|| body[1..].to_vec())
}

/// FNV-1a, folded to 16 bits: enough to tell a cut or changed link from a whole one.
fn check(bytes: &[u8]) -> u16 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    ((h >> 16) ^ (h & 0xffff)) as u16
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.len();
        let v = (chunk[0] as u32) << 16
            | (chunk.get(1).copied().unwrap_or(0) as u32) << 8
            | chunk.get(2).copied().unwrap_or(0) as u32;
        for i in 0..=n {
            s.push(ALPHABET[(v >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    s
}

fn decode(s: &str) -> Option<Vec<u8>> {
    let value = |c: u8| ALPHABET.iter().position(|&a| a == c).map(|i| i as u32);
    let b = s.as_bytes();
    if b.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() * 3 / 4);
    for chunk in b.chunks(4) {
        let mut v = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            v |= value(c)? << (18 - 6 * i);
        }
        for i in 0..chunk.len() - 1 {
            out.push((v >> (16 - 8 * i)) as u8);
        }
    }
    Some(out)
}

/// The day the headless check plays on (2026-12-28, noon UTC), so a plan's frames are the same on every run.
pub const CHECK_DAY: f64 = 1_798_459_200.0;

thread_local! {
    // (a thread's own: `check play-all -j N` plays plans side by side, each on a thread of its own)
    static LATER: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// Seconds since 1970 now, for a gift's time: the wall clock, or in the headless check `CHECK_DAY` and the days a
/// plan has moved on (`set_days_later`). A clock set wrong is the reader's: a toy keeps what it reads in range.
pub fn now() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    if crate::clock::is_check() {
        return CHECK_DAY + LATER.with(|l| l.get()) * 86_400.0;
    }
    crate::wall_clock()
}

/// Moves the headless check's day on (a plan's `"days_later"`), counted from `CHECK_DAY`.
pub fn set_days_later(days: f64) {
    let d = if days.is_finite() {
        days.clamp(0.0, 36_500.0)
    } else {
        0.0
    };
    LATER.with(|l| l.set(d));
}

// ---- the check's side: what a toy shared, and a plan's friend opening it
#[cfg(not(target_arch = "wasm32"))]
pub use check_side::*;

#[cfg(not(target_arch = "wasm32"))]
mod check_side {
    use super::BASE;

    thread_local! {
        /// Every gift's link the toy shared this run (`Toy::take_share`), for a plan's `"gift": "last"` and
        /// `shares.txt`: a thread's own, as the day is.
        static SHARES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// A gift was shared (`chrome::Host::take_events`).
    pub(crate) fn shared(link: &str) {
        // (only a check keeps them: on a phone the link went to the share sheet)
        if !crate::clock::is_check() {
            return;
        }
        SHARES.with_borrow_mut(|s| {
            s.push(link.to_owned());
            // (a monkey shares as often as it likes: keep the last few)
            if s.len() > 64 {
                s.remove(0);
            }
        });
    }

    /// A run's start: the check's own day, nothing shared.
    pub(crate) fn forget_shares() {
        super::set_days_later(0.0);
        SHARES.with_borrow_mut(Vec::clear);
    }

    /// The last gift's link shared this run.
    pub fn last_share() -> Option<String> {
        SHARES.with_borrow(|s| s.last().cloned())
    }

    /// What the toy shared in a plan, as `<out>/shares.txt` (a link a line), and a line of the log saying so.
    pub(crate) fn write_shares(out: &std::path::Path, log: &mut dyn std::io::Write) {
        let shares = SHARES.with_borrow(Vec::clone);
        if shares.is_empty() {
            return;
        }
        let p = out.join("shares.txt");
        let text: String = shares.iter().map(|l| format!("{BASE}#{l}\n")).collect();
        match std::fs::write(&p, text) {
            Ok(()) => writeln!(log, "shares {} ({})", p.display(), shares.len()),
            Err(e) => writeln!(log, "shares {}: {e}", p.display()),
        }
        .ok();
    }

    /// A plan's `days_later` and `gift`: the day moved on, then a friend's link opened, or the last one the toy
    /// shared (`"last"`).
    pub(crate) fn play<T: crate::Toy>(
        host: &mut crate::Host<T>,
        e: &crate::check::Event,
    ) -> anyhow::Result<()> {
        if let Some(days) = e.days_later {
            super::set_days_later(days);
        }
        let Some(link) = e.gift.clone() else {
            return Ok(());
        };
        let link = match link.as_str() {
            "last" => last_share().ok_or_else(|| {
                anyhow::anyhow!(
                    "event at t={}: gift \"last\": the toy shared nothing yet",
                    e.t
                )
            })?,
            _ => link,
        };
        host.gift(&link);
        Ok(())
    }
}

/// Little-endian writing and reading for a toy's gift bytes, which a toy reads back however they came: every
/// read past the end is None.
#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.0.push(v);
        self
    }
    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    /// A number in `lo..hi` kept to 16 bits (out of range: clamped; not a number: `lo`).
    pub fn unit(&mut self, v: f64, lo: f64, hi: f64) -> &mut Self {
        let f = if v.is_finite() {
            ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.u16((f * 65_535.0).round() as u16)
    }
}

/// Reads what a `Writer` wrote.
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, at: 0 }
    }
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let b = self.bytes.get(self.at..self.at + N)?;
        self.at += N;
        b.try_into().ok()
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    pub fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    pub fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    /// A number `Writer::unit` wrote, in `lo..hi`.
    pub fn unit(&mut self, lo: f64, hi: f64) -> Option<f64> {
        self.u16().map(|v| lo + (hi - lo) * v as f64 / 65_535.0)
    }
    /// The bytes not yet read.
    pub fn left(&self) -> usize {
        self.bytes.len() - self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gift_comes_back_whole_and_a_changed_one_not_at_all() {
        for n in [0usize, 1, 2, 3, 4, 5, 64, MOST] {
            let bytes: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            let s = Share {
                toy: "bottle".into(),
                bytes: bytes.clone(),
                words: String::new(),
            };
            let link = s.link().unwrap();
            let url = format!("{BASE}#{link}");
            assert!(url.len() < 1500, "{}", url.len());
            assert_eq!(
                open(&link),
                Some(Gift {
                    toy: "bottle".into(),
                    bytes: bytes.clone()
                })
            );
            assert_eq!(
                open(&format!("{url}.")).map(|g| g.bytes),
                Some(bytes.clone())
            );
            // cut, or a letter changed
            let packed = link.split_once("/~").unwrap().1;
            if packed.len() > 4 {
                assert_eq!(unpack(&packed[..packed.len() - 4]), None);
            }
            let mut changed = packed.as_bytes().to_vec();
            changed[1] = if changed[1] == b'A' { b'B' } else { b'A' };
            assert_eq!(unpack(std::str::from_utf8(&changed).unwrap()), None);
        }
        assert!(Share {
            toy: "bottle".into(),
            bytes: vec![0; MOST + 1],
            words: String::new()
        }
        .link()
        .is_none());
        for junk in [
            "",
            "bottle",
            "bottle/~",
            "bottle/~!!!!",
            "BOTTLE/~AQID",
            "/~AQID",
            "a/b/~é",
            "bottle/kmrt",
        ] {
            assert_eq!(open(junk), None, "{junk}");
        }
    }

    #[test]
    fn a_reader_reads_what_a_writer_wrote_and_nothing_past_it() {
        let mut w = Writer::default();
        w.u8(7)
            .u16(300)
            .u32(70_000)
            .unit(0.25, 0.0, 1.0)
            .unit(f64::NAN, -1.0, 1.0);
        let mut r = Reader::new(&w.0);
        assert_eq!(r.u8(), Some(7));
        assert_eq!(r.u16(), Some(300));
        assert_eq!(r.u32(), Some(70_000));
        assert!((r.unit(0.0, 1.0).unwrap() - 0.25).abs() < 1e-4);
        assert_eq!(r.unit(-1.0, 1.0), Some(-1.0));
        assert_eq!(r.u8(), None);
        assert_eq!(r.left(), 0);
    }
}
