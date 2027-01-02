//! Played round one big screen (Dec 28, 2026; `Together::room`): one device (a TV's or a laptop's browser,
//! an iPad) shows the game to the room, and everyone else plays on their own phone, joined by pointing its
//! camera at the code the screen shows. Nothing to install: the code is a link to Terraforma on the web,
//! `#<toy>/<code>`, which opens the toy and joins the room as a pad.
//!
//! The relay (`tools/together/room.mjs`) knows which seat is the screen (it asked with `&screen=1`): it tells
//! everyone with `"screen": <seat>` (-1 while the screen is away), passes what a pad sends to the screen only
//! and what the screen sends to every pad. A pad hears only the screen. A room without a screen (a friends'
//! game) is as it always was. Pads come and go as they like; the screen keeps the game (`Line::keeper`), and
//! a screen whose line drops comes back as the screen (the newest device to ask to be the screen is it; an
//! earlier one still in the room plays as a pad).
//!
//! A toy reads `ctx.together.role()` (`Screen`, `Pad` or `Alone`) and draws the pad's own view on a pad: the
//! controller in the hand, something you feel and hear while your eyes are on the screen. The screen's
//! frame shows the code and its QR in its panel (`Shown::join`), and a toy may draw the QR into its own
//! scene too (`Join::qr`), so whoever walks in mid-game can join.

use super::MOST_ROOM;
use serde::Serialize;

/// Where a phone joins: Terraforma on the web.
pub const JOIN_AT: &str = "https://paulbordjadze.com/terraforma/";

/// The relay's path for a room, with how many it takes, and whether this device is its big screen.
pub fn path(game: &str, code: &str, most: u8, screen: bool) -> String {
    let game = clean_game(game);
    let most = most.clamp(2, MOST_ROOM);
    if screen {
        format!("/v1/{game}/{code}?most={most}&screen=1")
    } else {
        format!("/v1/{game}/{code}?most={most}")
    }
}

fn clean_game(game: &str) -> String {
    game.chars()
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
        .take(32)
        .collect()
}

/// What the screen shows so a phone can join: the link, the code, and the link as a QR code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Join {
    /// The link a phone opens (`JOIN_AT#<toy>/<code>`).
    pub url: String,
    pub code: String,
    /// The QR code's modules, a row a string, `1` dark and `0` light, square, without its quiet zone
    /// (leave four modules light all round it).
    pub qr: Vec<String>,
}

impl Join {
    /// Whether this is the join link for `game`'s room `code`.
    pub fn is_for(&self, game: &str, code: &str) -> bool {
        self.code == code && self.url == format!("{JOIN_AT}#{}/{code}", clean_game(game))
    }

    pub fn new(game: &str, code: &str) -> Option<Join> {
        let code = super::clean(code)?;
        let url = format!("{JOIN_AT}#{}/{code}", clean_game(game));
        let q = qrcodegen::QrCode::encode_text(&url, qrcodegen::QrCodeEcc::Medium).ok()?;
        let n = q.size();
        let qr = (0..n)
            .map(|y| {
                (0..n)
                    .map(|x| if q.get_module(x, y) { '1' } else { '0' })
                    .collect()
            })
            .collect();
        Some(Join { url, code, qr })
    }

    /// The QR code's side, in modules (without the quiet zone).
    pub fn side(&self) -> usize {
        self.qr.len()
    }

    /// Whether the module at (`x`, `y`) is dark (outside the code: light, the quiet zone).
    pub fn dark(&self, x: i32, y: i32) -> bool {
        usize::try_from(y)
            .ok()
            .zip(usize::try_from(x).ok())
            .and_then(|(y, x)| self.qr.get(y)?.as_bytes().get(x).copied())
            == Some(b'1')
    }
}
