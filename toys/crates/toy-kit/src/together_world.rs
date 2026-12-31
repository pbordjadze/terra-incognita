//! World mode's part of the line (together.rs, its head): the room a world toy joins by itself, the pacing of
//! its sends, the count the frame shows, and `Mailbox`, the line as a toy holds it apart from `Ctx`.

use super::{path, Line, Msg, Op, State, Together, INBOX, OUTBOX};
use std::collections::VecDeque;

/// Whether this build may open a world's line at all: the kit's `world` feature, off in every shipping build
/// (a world toy plays alone there, opening nothing, until the owner says otherwise).
pub const WORLD: bool = cfg!(feature = "world");
/// The most seats a world's room takes (tools/together/room.mjs, WORLD_MOST).
pub const WORLD_MOST: u8 = 200;
/// The sends a world line makes a second, on average, and at once after a quiet spell: past them a send is
/// dropped here, as the relay would drop it (room.mjs, WORLD_SEAT_RATE and WORLD_SEAT_BURST, a little wider).
pub const WORLD_RATE: f64 = 4.0;
pub const WORLD_BURST: f64 = 8.0;
/// How often a quiet world line pings (seconds): rarer than with friends, since every word reaching the relay
/// counts against its day (room.mjs, WORLD_STALE is three of these).
pub const WORLD_PING: f64 = 20.0;

/// The frame's quiet count of the real others here: none when there are none.
pub fn others_words(others: usize) -> Option<String> {
    match others {
        0 => None,
        1 => Some("1 other here".into()),
        n => Some(format!("{n} others here")),
    }
}

/// The relay's path for a world's room.
pub(super) fn world_path(game: &str, most: u8) -> String {
    let game = super::clean_game(game);
    format!("/v1/world-{game}?most={}", most.clamp(2, WORLD_MOST))
}

impl Line {
    /// Lets this line open a world's room in a build without the `world` feature: the headless check's
    /// plans and chaos, and tests. No frame can ask it.
    pub fn allow_world(&mut self) {
        self.world_allowed = true;
    }

    /// How many others are here now (0 when alone).
    pub fn others(&self) -> usize {
        self.here().len().saturating_sub(1)
    }

    /// The frame's count, for a world toy (`chrome::Chrome::world`).
    pub fn world_words(&self) -> Option<String> {
        if self.world && self.state == State::Open {
            others_words(self.others())
        } else {
            None
        }
    }

    pub(super) fn world_on(&self) -> bool {
        WORLD || self.world_allowed
    }

    /// The seats a room of this kind has.
    pub(super) fn seats(&self) -> u8 {
        if self.world {
            WORLD_MOST
        } else {
            super::MOST
        }
    }

    /// The path to the room this line is in, or was.
    pub(super) fn room_path(&self) -> Option<String> {
        let g = self.game.as_deref()?;
        if self.world {
            Some(world_path(g, self.most))
        } else {
            self.code.as_deref().map(|c| path(g, c, self.most))
        }
    }

    pub(super) fn open_world(&mut self, t: &Together) {
        self.most = t.most;
        self.ops.push(Op::Open {
            path: world_path(&t.game, t.most),
        });
        self.game = Some(t.game.clone());
        self.code = None;
        self.world = true;
        self.state = State::Opening;
        self.tries = 0;
        self.lost_at = None;
        self.tokens = WORLD_BURST;
        self.tokens_at = self.now;
    }

    /// A world's line that couldn't come back: alone until its toy is opened again (its game kept, so the
    /// toy open now doesn't join again at once).
    pub(super) fn give_up(&mut self) {
        if !matches!(self.state, State::Alone | State::Full) {
            self.ops.push(Op::Close);
        }
        self.part();
        self.state = State::Full;
    }

    /// Whether a world's send may go now (`WORLD_RATE`, `WORLD_BURST`), taking it if so.
    pub(super) fn paced(&mut self) -> bool {
        let dt = self.now - self.tokens_at;
        if dt.is_finite() && dt > 0.0 {
            self.tokens = (self.tokens + dt * WORLD_RATE).min(WORLD_BURST);
        }
        self.tokens_at = self.now;
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

/// The line as a toy holds it when its parts can't reach `Ctx` (a box of its own behind a trait, made in
/// `Toy::new`): the toy calls `sync` with `ctx.together` once an update, before it reads; what it sent since
/// the last `sync` goes out then. Alone (no room, or the line off) it is seat 0 of one, the keeper, and its
/// sends go nowhere, so a toy written against it plays alone as it always did.
#[derive(Debug)]
pub struct Mailbox {
    me: u8,
    here: Vec<u8>,
    keeper: bool,
    inbox: VecDeque<Msg>,
    outbox: VecDeque<String>,
}

impl Default for Mailbox {
    fn default() -> Mailbox {
        Mailbox {
            me: 0,
            here: vec![0],
            keeper: true,
            inbox: VecDeque::new(),
            outbox: VecDeque::new(),
        }
    }
}

impl Mailbox {
    pub fn new() -> Mailbox {
        Mailbox::default()
    }

    /// What was sent goes to `line`; who is here and what came, from it.
    pub fn sync(&mut self, line: &mut Line) {
        for text in self.outbox.drain(..) {
            line.send(text);
        }
        if line.state() == State::Open {
            self.me = line.me().unwrap_or(0);
            self.here = line.here().to_vec();
            self.keeper = line.keeper();
            self.inbox.extend(line.take());
            while self.inbox.len() > INBOX {
                self.inbox.pop_front();
            }
        } else {
            *self = Mailbox::default();
            let _ = line.take();
        }
    }

    /// My seat (0 alone).
    pub fn me(&self) -> u32 {
        self.me as u32
    }

    /// The seats here, mine too, lowest first (`[0]` alone).
    pub fn here(&self) -> Vec<u32> {
        self.here.iter().map(|s| *s as u32).collect()
    }

    /// Whether I keep the shared world (alone, or the lowest seat here).
    pub fn keeper(&self) -> bool {
        self.keeper
    }

    /// How many others are here.
    pub fn others(&self) -> usize {
        self.here.len().saturating_sub(1)
    }

    /// Sent at the next `sync` (dropped alone, past `super::MOST_TEXT`, or past the line's pace).
    pub fn send(&mut self, text: String) {
        if self.outbox.len() >= OUTBOX {
            self.outbox.pop_front();
        }
        self.outbox.push_back(text);
    }

    /// The others' messages since the last call, oldest first: (their seat, the text).
    pub fn take(&mut self) -> Vec<(u32, String)> {
        self.inbox
            .drain(..)
            .map(|m| (m.from as u32, m.text))
            .collect()
    }
}
