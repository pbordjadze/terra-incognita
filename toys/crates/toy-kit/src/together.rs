//! Playing together on separate phones (Dec 28, 2026): a toy that says `Toy::together` can be played by a
//! few friends at once, each on their own phone or browser, joined by a short code or a link with the code
//! in it. No accounts, no names, no chat, no strangers: whoever has the code is in, up to the toy's `most`.
//!
//! The wire is the frame's (a WebSocket on every platform) and the relay's (`tools/together/`): the kit
//! only says what to open, what to send and when to close (`Op`, as `chrome::Out::Together`), and reads
//! what the relay sends back (`Wire`, handed in as `chrome::In::Together(Ask::Got)`). The relay keeps
//! nothing: it numbers who is in a room (seats from 0, the lowest free one), tells everyone who is here, and
//! passes each message to the others with its sender's seat. A room is a toy and a code, and lives while
//! someone is in it.
//!
//! A toy reads `ctx.together` (`Line`): `state`, `me`, `here`, `keeper`, `take` (messages from the
//! others), `take_news` (who came and went) and `send`. Messages are the toy's own text (JSON is usual), at
//! most `MOST_TEXT` bytes; send a few a second, not one a frame (a touch as it happens, and the shared
//! world now and then from the `keeper`, the lowest seat here). A toy is good alone too, and goes on when a
//! friend drops out: nothing here waits for anyone.
//!
//! Relay to frame, one JSON text each: `{"you":1,"here":[0,1]}` (you are seat 1 of those here), then
//! `{"here":[0,1,2]}` whenever that changes, `{"from":0,"m":"<text>"}` for each message, `{"full":true}` (the
//! room has its `most` already: the relay closes). Frame to relay: the toy's text, as it is.
//!
//! **World mode** (`Together::world`, Dec 29, 2026): a toy everyone who has it open shares at once, strangers
//! too. No menu and no code: while the toy is open the line joins the room `world-<id>` by itself
//! (`/v1/world-<id>?most=<n>`, up to `WORLD_MOST` seats), and leaves when it closes. A lost line tries again
//! quietly; a refusal (the room full, or past the relay's budget for the day) or a line that can't be found
//! leaves the toy alone, without a word, until it is opened again. The frame shows no control for it, only
//! a quiet count of the real others here (`chrome::Chrome::world`, "3 others here", none when there are
//! none). The same calls as with friends (`me`, `here`, `keeper`, `send`, `take`), a toy reaching them through
//! `Mailbox` if it holds its line apart from `Ctx`. Sends are paced here as the relay paces them
//! (`WORLD_RATE`, `WORLD_BURST`: past them a send is dropped), so a toy should send its part when it changes
//! and a "still here" every few seconds, and its keeper the shared world a couple of times a second at most.
//! The relay keeps nothing (`tools/together/`): when the last one leaves, the world ends.
//!
//! The line is off unless the kit is built with its `world` feature (`WORLD`): no shipping build has it, so a
//! world toy plays alone, opening nothing, until the owner turns it on. The headless check turns it on for a
//! plan with a `friend` or `world` strangers, and for chaos (`Line::allow_world`).

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// A code's letters: consonants only, none that reads as another (no vowels, so no words; no Y).
pub const ALPHABET: &[u8; 20] = b"BCDFGHJKLMNPQRSTVWXZ";
/// A code's length: 20⁴ = 160 000 rooms a toy, typed in a few seconds.
pub const CODE_LEN: usize = 4;
/// The longest message a toy may send (bytes): longer ones are dropped, as the relay drops them.
pub const MOST_TEXT: usize = 1024;
/// Messages kept for the toy between its updates (the oldest go first).
const INBOX: usize = 256;
/// Sends kept for the frame between its reads (the oldest go first).
const OUTBOX: usize = 64;
/// How long a lost line waits before it tries the room again (seconds), and how many times.
const RETRY: f64 = 2.0;
const TRIES: u32 = 7;
/// How often an open line pings the relay (seconds): a seat not heard from for 30 s is given to the next
/// phone that finds the room full (`tools/together/room.mjs`, STALE), so a phone that lost its socket without
/// a close (a tunnel, a phone asleep) gets back in when it tries again.
pub const PING: f64 = 10.0;
/// What a ping says, and the relay's answer (never passed on, never a toy's text).
pub const PING_TEXT: &str = "ping";
/// How long a join from a link waits for its toy to open (seconds).
const PENDING: f64 = 30.0;
/// The most a toy can be played by at once.
pub const MOST: u8 = 8;

#[path = "together_world.rs"]
mod world;
pub use world::{others_words, Mailbox, WORLD, WORLD_BURST, WORLD_MOST, WORLD_PING, WORLD_RATE};

/// What a toy that can be played together says (`Toy::together`): its id (the room's first half, so a
/// code is one toy's) and how many may play at once (2 to `MOST`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Together {
    pub game: String,
    pub most: u8,
    /// Everyone who has the toy open is in one room, by themselves (world mode, the module's head).
    #[serde(default)]
    pub world: bool,
}

impl Together {
    /// `game` must be the toy's own id: a shared link (`#<game>/<code>`) opens the toy by it.
    pub fn new(game: &str, most: u8) -> Together {
        Together {
            game: game.to_ascii_lowercase(),
            most: most.clamp(2, MOST),
            world: false,
        }
    }

    /// A toy everyone shares at once (world mode): `game` its id, `most` the most seats its room takes
    /// (2 to `WORLD_MOST`; the first one in sets it).
    pub fn world(game: &str, most: u8) -> Together {
        Together {
            game: game.to_ascii_lowercase(),
            most: most.clamp(2, WORLD_MOST),
            world: true,
        }
    }
}

/// Where the line is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Playing alone: no room.
    #[default]
    Alone,
    /// The room asked for, not yet answered.
    Opening,
    /// In the room (`me`, `here`).
    Open,
    /// The line dropped: trying again, now and then (the code kept).
    Lost,
    /// The room was full, or the code no good: alone again, the code kept to show why.
    Full,
}

/// A message from someone else in the room: their seat and the toy's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Msg {
    pub from: u8,
    pub text: String,
}

/// Who came and went (`Line::take_news`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// The room took you in, as this seat.
    Joined(u8),
    /// Someone came in.
    Came(u8),
    /// Someone left (or their line dropped).
    Went(u8),
    /// You are alone again (left, lost or refused).
    Parted,
}

/// What the kit asks of the frame's socket (`chrome::Out::Together`).
/// As JSON, `{"op": "open", "path": ..}`, `{"op": "send", "text": ..}`, `{"op": "close"}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Op {
    /// Open a socket to the relay at this path (`/v1/<game>/<code>?most=<n>`), closing any other first.
    Open { path: String },
    /// Send this text on the open socket.
    Send { text: String },
    /// Close the socket.
    Close,
}

/// What the reader asked in the frame's controls, or what the frame's socket says
/// (`chrome::In::Together`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ask {
    /// "Play together": a new room, its code made here.
    Start,
    /// "Join": the room with this code (a link's, or typed).
    Join(String),
    /// "Leave": alone again.
    Leave,
    /// The socket is open.
    Opened,
    /// One text from the relay.
    Got(String),
    /// The socket closed, or never opened.
    Closed,
}

/// What the relay sends (the module's head).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Wire {
    pub you: Option<u8>,
    pub here: Option<Vec<u8>>,
    pub from: Option<u8>,
    pub m: Option<String>,
    pub full: bool,
}

/// What the frame shows of it (`chrome::Chrome::together`): the toy can be played by `most`; the line's
/// state, its code, and how many are here (you too).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Shown {
    pub game: String,
    pub most: u8,
    pub state: State,
    pub code: Option<String>,
    pub here: usize,
}

/// The line to the others (`Ctx::together`).
#[derive(Debug, Default)]
pub struct Line {
    game: Option<String>,
    code: Option<String>,
    state: State,
    me: Option<u8>,
    here: Vec<u8>,
    inbox: VecDeque<Msg>,
    news: Vec<News>,
    /// The toy's sends, before the host hands them to the frame.
    sent: VecDeque<String>,
    ops: Vec<Op>,
    /// A join waiting for its toy (a link opens the toy and asks at once): the code and when asked.
    pending: Option<(String, f64)>,
    /// When the line was lost, and the tries since.
    lost_at: Option<f64>,
    tries: u32,
    now: f64,
    /// How many the room takes (the toy's `most`, sent with the room's path).
    most: u8,
    /// Codes made here: a seed for the next, the bits of every frame's time added in (a device's frame times
    /// vary in their low bits, so two phones don't make the same code).
    made: u64,
    /// When this line last spoke to the relay (a ping is due `PING` after).
    spoke: f64,
    /// The room is a world's (`Together::world`).
    world: bool,
    /// World mode allowed in a build without the `world` feature (`allow_world`: the checks).
    world_allowed: bool,
    /// The sends a world line may still make now, and when that was counted (`WORLD_RATE`).
    tokens: f64,
    tokens_at: f64,
}

impl Line {
    // ---- the toy's side

    pub fn state(&self) -> State {
        self.state
    }

    /// Whether anyone else is here now.
    pub fn with_friends(&self) -> bool {
        self.state == State::Open && self.here.len() > 1
    }

    /// Your seat in the room, while in one.
    pub fn me(&self) -> Option<u8> {
        (self.state == State::Open).then_some(self.me).flatten()
    }

    /// The seats here now, yours too, lowest first (empty when alone).
    pub fn here(&self) -> &[u8] {
        if self.state == State::Open {
            &self.here
        } else {
            &[]
        }
    }

    /// The others here now.
    pub fn friends(&self) -> impl Iterator<Item = u8> + '_ {
        let me = self.me();
        self.here().iter().copied().filter(move |s| Some(*s) != me)
    }

    /// Whether you keep the shared world: alone, or the lowest seat here. One keeper at a time sends what
    /// everyone should agree on (where the ship is, the round's score); when they leave, the next is.
    pub fn keeper(&self) -> bool {
        match self.me() {
            Some(me) => self.here.first().is_none_or(|lo| *lo >= me),
            None => true,
        }
    }

    /// The room's code, while there is one.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// Sends `text` to everyone else here (dropped when alone, or past `MOST_TEXT`).
    pub fn send(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.state != State::Open || text.len() > MOST_TEXT || text.is_empty() {
            return;
        }
        if self.world && !self.paced() {
            return;
        }
        if self.sent.len() >= OUTBOX {
            self.sent.pop_front();
        }
        self.sent.push_back(text);
    }

    /// The messages from the others since the last call, oldest first.
    pub fn take(&mut self) -> Vec<Msg> {
        self.inbox.drain(..).collect()
    }

    /// Who came and went since the last call.
    pub fn take_news(&mut self) -> Vec<News> {
        std::mem::take(&mut self.news)
    }

    // ---- the host's side

    /// What the frame shows, for a toy that can be played together.
    pub fn shown(&self, t: &Together) -> Shown {
        Shown {
            game: t.game.clone(),
            most: t.most,
            state: self.state,
            code: self.code.clone(),
            here: self.here().len().max(1),
        }
    }

    /// The reader's ask or the socket's word, for the toy `t` (None: the toy open now can't be played
    /// together, so only a link's join is kept, for the toy it opens).
    pub fn ask(&mut self, a: Ask, t: Option<&Together>) {
        // (a world toy has no controls: the line comes and goes with the toy)
        if t.is_some_and(|t| t.world) && matches!(a, Ask::Start | Ask::Join(_) | Ask::Leave) {
            return;
        }
        match (a, t) {
            (Ask::Start, Some(t)) => {
                let code = self.make_code();
                self.open(t, code);
            }
            (Ask::Join(code), t) => {
                let Some(code) = clean(&code) else {
                    // (a code no game can have: said as a full room's is, "full, or its code is wrong")
                    if t.is_some() && matches!(self.state, State::Alone | State::Lost | State::Full)
                    {
                        self.leave();
                        self.state = State::Full;
                    }
                    return;
                };
                match t {
                    Some(t) => self.open(t, code),
                    None => self.pending = Some((code, self.now)),
                }
            }
            (Ask::Leave, _) => self.leave(),
            (Ask::Opened, _) => {}
            (Ask::Got(raw), _) => self.got(&raw),
            (Ask::Closed, _) => self.closed(),
            (Ask::Start, None) => {}
        }
    }

    /// Time to `now` for the toy open now (`t`: None if it can't be played together, or none is open): a
    /// waiting join opens, a lost line tries again, and a line whose toy has gone is closed.
    pub fn tick(&mut self, now: f64, t: Option<&Together>) {
        if now.is_finite() {
            self.now = now;
            self.made = self.made.wrapping_add(now.to_bits());
        }
        match t {
            None => {
                if self.state != State::Alone {
                    self.leave();
                }
            }
            Some(t) => {
                if self.game.as_deref().is_some_and(|g| g != t.game) {
                    self.leave();
                }
                if let Some((code, _)) = self.pending.take().filter(|_| !t.world) {
                    self.open(t, code);
                }
                if t.world && self.state == State::Alone && self.world_on() {
                    self.open_world(t);
                }
                self.most = t.most;
            }
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|(_, at)| self.now - at > PENDING || self.now < *at)
        {
            self.pending = None;
        }
        self.retry();
        let ping = if self.world { WORLD_PING } else { PING };
        if self.state == State::Open && (self.now - self.spoke > ping || self.now < self.spoke) {
            self.spoke = self.now;
            self.ops.push(Op::Send {
                text: PING_TEXT.into(),
            });
        }
    }

    /// A lost line, after a wait that grows with each try: the room again, or alone after `TRIES`.
    fn retry(&mut self) {
        let (State::Lost, Some(at)) = (self.state, self.lost_at) else {
            return;
        };
        if self.now - at > RETRY * (1 + self.tries) as f64 || self.now < at {
            self.tries += 1;
            if self.tries > TRIES {
                if self.world {
                    self.give_up();
                } else {
                    self.leave();
                }
            } else if let Some(p) = self.room_path() {
                self.state = State::Opening;
                self.lost_at = None;
                self.ops.push(Op::Open { path: p });
            }
        }
    }

    /// What the frame's socket should do since the last call: the toy's sends last.
    pub fn take_ops(&mut self) -> Vec<Op> {
        let mut ops = std::mem::take(&mut self.ops);
        if self.state == State::Open {
            if !self.sent.is_empty() {
                self.spoke = self.now;
            }
            ops.extend(self.sent.drain(..).map(|text| Op::Send { text }));
        } else {
            self.sent.clear();
        }
        ops
    }

    /// Hands what this line holds for a toy to `inner`, the line a host's held toy sees (Terra's room), and
    /// takes back what that toy sent: a host calls it before and after the toy's own calls.
    pub fn lend(&mut self, inner: &mut Line) {
        for text in inner.sent.drain(..) {
            self.send(text);
        }
        inner.state = self.state;
        inner.code.clone_from(&self.code);
        inner.game.clone_from(&self.game);
        inner.me = self.me;
        inner.here.clone_from(&self.here);
        inner.inbox.extend(self.inbox.drain(..));
        while inner.inbox.len() > INBOX {
            inner.inbox.pop_front();
        }
        inner.news.append(&mut self.news);
        if inner.news.len() > INBOX {
            inner.news.drain(..inner.news.len() - INBOX);
        }
    }

    fn open(&mut self, t: &Together, code: String) {
        if self.state != State::Alone {
            self.leave();
        }
        self.world = false;
        self.most = t.most;
        self.ops.push(Op::Open {
            path: path(&t.game, &code, t.most),
        });
        self.game = Some(t.game.clone());
        self.code = Some(code);
        self.state = State::Opening;
        self.tries = 0;
        self.lost_at = None;
    }

    fn leave(&mut self) {
        if !matches!(self.state, State::Alone | State::Full) {
            self.ops.push(Op::Close);
        }
        if self.state == State::Open {
            self.news.push(News::Parted);
        }
        self.state = State::Alone;
        self.code = None;
        self.game = None;
        self.world = false;
        self.part();
    }

    /// Everyone else gone from your side (a leave, a drop, a refusal).
    fn part(&mut self) {
        self.me = None;
        self.here.clear();
        self.inbox.clear();
        self.sent.clear();
        self.lost_at = None;
    }

    fn closed(&mut self) {
        match self.state {
            State::Open | State::Opening => {
                if self.state == State::Open {
                    self.news.push(News::Parted);
                }
                self.part();
                self.state = State::Lost;
                self.lost_at = Some(self.now);
            }
            State::Alone | State::Lost | State::Full => {}
        }
    }

    fn got(&mut self, raw: &str) {
        if !matches!(self.state, State::Open | State::Opening) {
            return;
        }
        let Ok(w) = serde_json::from_str::<Wire>(raw) else {
            return;
        };
        if w.full {
            self.refused();
            return;
        }
        if let Some(you) = w.you.filter(|s| *s < self.seats()) {
            let was = self.state == State::Open;
            self.me = Some(you);
            self.state = State::Open;
            self.tries = 0;
            self.spoke = self.now;
            if !was {
                self.news.push(News::Joined(you));
            }
        }
        if let Some(here) = w.here.filter(|_| self.state == State::Open) {
            self.seen(here);
        }
        if let (Some(from), Some(text)) = (w.from, w.m) {
            // (a relay from before pings passes them on: they are no one's text)
            if self.state == State::Open
                && Some(from) != self.me
                && text.len() <= MOST_TEXT
                && text != PING_TEXT
            {
                if self.inbox.len() >= INBOX {
                    self.inbox.pop_front();
                }
                self.inbox.push_back(Msg { from, text });
            }
        }
        if self.news.len() > INBOX {
            self.news.drain(..self.news.len() - INBOX);
        }
    }

    /// The room said it is full: a refusal while coming back after a drop is tried again, since the old
    /// socket may hold the seat until the relay finds it quiet.
    fn refused(&mut self) {
        self.ops.push(Op::Close);
        self.part();
        if self.tries > 0 && self.tries <= TRIES {
            self.state = State::Lost;
            self.lost_at = Some(self.now);
        } else {
            // (a world's game is kept, so the line stays alone while its toy is open and joins again after)
            self.state = State::Full;
        }
    }

    /// Who the room says is here: the news of who came and went.
    fn seen(&mut self, mut here: Vec<u8>) {
        let seats = self.seats();
        here.retain(|s| *s < seats);
        here.sort_unstable();
        here.dedup();
        if let Some(me) = self.me {
            if !here.contains(&me) {
                here.push(me);
                here.sort_unstable();
            }
        }
        for s in &here {
            if !self.here.contains(s) && Some(*s) != self.me {
                self.news.push(News::Came(*s));
            }
        }
        for s in &self.here {
            if !here.contains(s) {
                self.news.push(News::Went(*s));
            }
        }
        self.here = here;
    }

    /// A code nobody chose: four of `ALPHABET`, from this line's clock and count (a splitmix64 step).
    fn make_code(&mut self) -> String {
        self.made = self.made.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.made;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (0..CODE_LEN)
            .map(|i| ALPHABET[((z >> (i * 8)) % ALPHABET.len() as u64) as usize] as char)
            .collect()
    }
}

/// A code as a reader typed or a link gave it: its letters upper-cased, anything else dropped; None unless
/// that leaves exactly `CODE_LEN` of `ALPHABET`.
pub fn clean(code: &str) -> Option<String> {
    let c: String = code
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (c.len() == CODE_LEN && c.bytes().all(|b| ALPHABET.contains(&b))).then_some(c)
}

/// The relay's path for a room, with how many it takes (the first in sets it; 2 to `MOST`).
pub fn path(game: &str, code: &str, most: u8) -> String {
    let game = clean_game(game);
    format!("/v1/{game}/{code}?most={}", most.clamp(2, MOST))
}

/// A game's id as the relay takes it: `[a-z0-9-]`, 32 at most.
fn clean_game(game: &str) -> String {
    game.chars()
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
        .take(32)
        .collect()
}

#[path = "together_relay.rs"]
pub mod relay;

#[cfg(test)]
#[path = "together_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "together_world_tests.rs"]
mod world_tests;
