//! The postcard (painting-company row 351): touched, a light raises a card from the foot of the screen with its
//! toy already going in it, the toy's name, its place and one line under the picture; touched, the card grows
//! until its picture is the glass and the toy is the whole screen. Coming back, the toy shrinks into its card
//! again, and the card stays up until the reader touches the Earth elsewhere or swipes it away. This file is
//! the card's shape at every step; `veil.rs` draws it, the kit's shell sets its words (`Toy::label`).

use crate::veil::Lay;

/// Seconds for a card to rise (or fall away).
pub const RISE: f64 = 0.28;
/// Seconds for a card to grow to the glass, and to shrink back: about what the iPhone's own app opening and
/// closing take, and quick at the start, so the toy answers the touch (0.55 s, eased in and out, read as slow
/// on a phone: every toy's wait to open was 505 to 537 ms in the play data, Dec 31 2026).
pub const GROW: f64 = 0.32;
pub const SHRINK: f64 = 0.26;
/// The least time between two cards rising or changing toys (a new toy's, or one put away and touched again):
/// a card is a large patch of the screen changing at once, its dark glass over the bright Earth and a dark
/// toy's picture after a bright one's, so lights hopped faster than this flashed past WCAG 2.3.1's three a
/// second (access 4: Marsh and Calving touched three times a second, four flashes a second, with the card
/// falling halfway and rising again at each). A light touched sooner still rings at once; its card comes when
/// the time is up (`Terra::raise_card`), the last one touched if several.
pub const RAISE_GAP: f64 = 0.4;

/// The card's shape at rest, in points (left, top, right, bottom): the card, its picture, and the box its
/// words go in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub card: [f64; 4],
    pub pic: [f64; 4],
    pub words: [f64; 4],
}

/// Points kept clear at the top of the screen for the frame's marks (back, ⓘ), and at the foot for the
/// Earth mark and the home indicator.
const TOP: f64 = 64.0;
const FOOT: f64 = 64.0;
/// The least open Earth (points) kept above a card over it, for the chosen light.
const OPEN: f64 = 110.0;
/// The narrowest card that still reads as a postcard over the Earth; below it, on a short wide screen (a
/// phone on its side), the card stands beside the Earth instead.
const NARROWEST: f64 = 280.0;

/// The card on a screen of `points`: at most 400 points wide, its picture three fifths as tall as it is wide;
/// its words' box as tall as the reader's text size needs (`text`, against the default: `Ctx::text_scale`),
/// the card rising to hold it. Centred, its foot `FOOT` above the screen's, and never taller than the room
/// under the marks less `OPEN` for the Earth above it; where that room is too short for a card `NARROWEST`
/// wide and the screen is wide (a phone on its side), it stands at the right, from under the ⓘ mark to near
/// the foot, and the Earth is open beside it.
///
/// The words get the rows they wrap to (`card_words`: the longest of every toy's, at that width and size), and the
/// picture gives up height to them: over the Earth, down to what keeps `OPEN_PART` of it open above the card and the
/// chosen light clear of it; beside it, once the card has widened (to `BESIDE_MOST` of the screen), down to what keeps
/// the card under the marks; never past a `STRIP` (steam press access 5: at the largest text the words of most toys
/// ran past the card's foot on every phone).
pub fn shape(points: [f64; 2], text: f64) -> Shape {
    let [w, h] = points;
    let pad = 10.0;
    // the words' room before they wrap, which sets the card as it always was
    let base = 20.0 + 88.0 * text.max(1.0);
    // the widest card whose height fits between `top` and `foot`
    let fits = |top: f64, foot: f64| ((h - top - foot - pad - base) / 0.6).floor();
    let beside = w > h && fits(TOP + OPEN, FOOT) < NARROWEST;
    let words_h = |cw: f64| base.max(20.0 + crate::card_words::need(cw - 36.0, text));
    let (cw, x0, y1, top) = if beside {
        let mut cw = fits(TOP, 16.0).min(w * 0.45 - 16.0).clamp(160.0, 400.0);
        // wider until the words and a picture three tenths of it fit, as far as the Earth beside it allows
        let most = (w * BESIDE_MOST - 60.0).clamp(cw, 400.0);
        let room = h - 16.0 - TOP - pad;
        while cw < most && words_h(cw) + (cw * 0.3).round() > room {
            cw = (cw + 8.0).min(most);
        }
        // (60: clear of a notch or island on that side)
        (cw, w - 60.0 - cw, h - 16.0, TOP)
    } else {
        let cw = (w - 32.0).min(400.0).min(fits(TOP + OPEN, FOOT)).max(160.0);
        // (a short screen narrows the card for its words' room: where they need more, the picture gives way instead,
        // so the card is never narrowed past a postcard's width for them)
        let cw = if words_h(cw) > base {
            cw.max((w - 32.0).min(NARROWEST))
        } else {
            cw
        };
        // (`open` leaves 60 points at the top and 40 above the card; and the chosen light, brought up as far as the
        // whole Earth lets it, 0.85 of its radius from the middle (`atlas::within`, the kit's `View::layout`), stays
        // clear above it: 36 points, as Waitomo's, at 38° S, comes up only to 18 short of that)
        let reach = h / 2.0 - 0.85 * (w.min(h) / 2.0 - 14.0).max(40.0) + 36.0;
        (cw, (w - cw) / 2.0, h - FOOT, (100.0 + OPEN_PART).max(reach))
    };
    let words_h = words_h(cw);
    // the card as it would be with its words' old room: what they need more takes the room above it, down to `top`
    // over the Earth (never lower than it was) or to the marks beside it, then the picture's height
    let pic0 = (cw * 0.6).round();
    let was = y1 - (pad + pic0 + base);
    let limit = if beside { TOP } else { top.min(was) };
    let pic_h = pic0
        .min((y1 - limit - pad - words_h).floor())
        .max(STRIP.min(pic0));
    // never above the marks: on a short screen at the largest text the words are given what is left (and on a
    // screen too small for a card under them, the card keeps the right way up)
    let y0 = (y1 - (pad + pic_h + words_h)).max(TOP.min(y1 - (pad + pic_h + 20.0)));
    let foot = (y1 - 8.0).max(y0 + pad + pic_h + 12.0);
    Shape {
        card: [x0, y0, x0 + cw, y1.max(foot + 8.0)],
        pic: [x0 + pad, y0 + pad, x0 + cw - pad, y0 + pad + pic_h],
        words: [x0 + 18.0, y0 + pad + pic_h + 12.0, x0 + cw - 18.0, foot],
    }
}

/// The least open part of the Earth (`open`) kept over a card whose words have taken room from its picture.
const OPEN_PART: f64 = 100.0;
/// The widest a card beside the Earth grows for its words, a share of the screen less its 60-point edge.
const BESIDE_MOST: f64 = 0.55;
/// The least picture: a strip of the toy (a short screen at the largest text).
const STRIP: f64 = 36.0;

/// The open part of the Earth while a card is up (left, top, right, bottom, in points): above the card, or
/// beside it on a phone on its side; and the spot in it where the chosen light is brought.
pub fn open(points: [f64; 2], text: f64) -> ([f64; 4], [f64; 2]) {
    let [w, h] = points;
    let c = shape(points, text).card;
    // (over the card on any screen it is centred on; beside it where it stands at the right)
    if (c[0] + c[2] - w).abs() < 1.0 {
        (
            [40.0, 60.0, w - 40.0, c[1] - 40.0],
            [w / 2.0, (c[1] * 0.55).max(80.0)],
        )
    } else {
        ([40.0, 60.0, c[0] - 30.0, h - 60.0], [c[0] / 2.0, h * 0.45])
    }
}

pub fn ease(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Quick at the start and settling at the end (a cubic ease-out, near the iPhone's own spring), for a
/// motion that answers a touch.
pub fn ease_out(u: f64) -> f64 {
    1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(3)
}

/// The `u` at which `ease_out` is `y`.
pub fn ease_out_at(y: f64) -> f64 {
    1.0 - (1.0 - y.clamp(0.0, 1.0)).cbrt()
}

fn mix(a: [f64; 4], b: [f64; 4], t: f64) -> [f64; 4] {
    [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Where in a toy's own frame its card's picture centres (fractions of the frame), where what it is lies in
/// its first frame: Frost's ice grows from the window's foot, the starlings' flock is high in the sky. The
/// middle for every other; a new toy needs nothing here.
pub fn focus(id: &str) -> [f64; 2] {
    match id {
        "frost" => [0.5, 0.78],
        "murmuration" => [0.55, 0.36],
        "fireflies" => [0.5, 0.5],
        "strokkur" => [0.5, 0.66],
        "lanterns" => [0.5, 0.74],
        _ => [0.5, 0.5],
    }
}

/// The card drawn: `rise` (0 below the screen .. 1 at rest), `g` (0 a card .. 1 the glass), `alpha`; on a screen
/// of `points` at `ppp` pixels a point; `at` the toy's `focus`.
pub fn lay(
    points: [f64; 2],
    text: f64,
    ppp: f64,
    at: [f64; 2],
    rise: f64,
    g: f64,
    alpha: f64,
) -> Lay {
    let [w, h] = points;
    let s = shape(points, text);
    let dy = (1.0 - ease(rise)) * (h - s.card[1] + 24.0);
    let down = |r: [f64; 4]| [r[0], r[1] + dy, r[2], r[3] + dy];
    let full = [0.0, 0.0, w, h];
    // (`g` comes eased: `Terra::growth`)
    let e = g;
    let card = mix(down(s.card), full, e);
    let pic = mix(down(s.pic), full, e);
    // the frame covers the picture (no edge of it ever shows), its point `at` at the picture's middle, kept
    // inside the frame; at the glass, the frame itself
    let (pw, ph) = (pic[2] - pic[0], pic[3] - pic[1]);
    let scale = (pw / w).max(ph / h).clamp(1e-3, 1.0);
    let (hw, hh) = (pw / 2.0 / scale, ph / 2.0 / scale);
    let fx = (at[0] * w).clamp(hw.min(w / 2.0), (w - hw).max(w / 2.0));
    let fy = (at[1] * h).clamp(hh.min(h / 2.0), (h - hh).max(h / 2.0));
    let px = |r: [f64; 4]| r.map(|v| (v * ppp) as f32);
    Lay {
        card: px(card),
        pic: px(pic),
        radius: (22.0 * (1.0 - e) * ppp) as f32,
        pic_radius: (14.0 * (1.0 - e) * ppp) as f32,
        focus: [(fx * ppp) as f32, (fy * ppp) as f32],
        scale: scale as f32,
        paper: (1.0 - e) as f32,
        alpha: alpha as f32,
    }
}

/// Whether a point (points) is on the card at rest.
pub fn on_card(points: [f64; 2], text: f64, p: [f64; 2]) -> bool {
    let c = shape(points, text).card;
    p[0] >= c[0] && p[0] <= c[2] && p[1] >= c[1] && p[1] <= c[3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_sits_above_the_marks_and_grows_to_the_glass() {
        let pts = [390.0, 844.0];
        let s = shape(pts, 1.0);
        assert!(s.card[3] <= 844.0 - 60.0 && s.card[0] >= 16.0 && s.card[2] <= 390.0 - 16.0);
        assert!(s.pic[3] < s.words[1] && s.words[3] <= s.card[3]);
        let at_rest = lay(pts, 1.0, 3.0, [0.5, 0.5], 1.0, 0.0, 1.0);
        assert_eq!(at_rest.card[1], (s.card[1] * 3.0) as f32);
        // the picture is covered: the frame shown smaller than the glass
        assert!(at_rest.scale < 1.0);
        let glass = lay(pts, 1.0, 3.0, [0.5, 0.8], 1.0, 1.0, 1.0);
        assert_eq!(glass.card, [0.0, 0.0, 1170.0, 2532.0]);
        assert_eq!(glass.pic, glass.card);
        assert_eq!(glass.scale, 1.0);
        // the frame's middle at the glass's: the toy's own frame, unscaled and unmoved
        assert_eq!(glass.focus, [585.0, 1266.0]);
        assert_eq!(glass.paper, 0.0);
        // risen from below the screen
        let below = lay(pts, 1.0, 3.0, [0.5, 0.5], 0.0, 0.0, 1.0);
        assert!(below.card[1] >= 2532.0);
    }

    /// Phones upright and on their side, small and large, an iPad both ways, a laptop's window.
    const SCREENS: [[f64; 2]; 17] = [
        [375.0, 667.0],
        [360.0, 640.0],
        [390.0, 844.0],
        [440.0, 956.0],
        [667.0, 375.0],
        [640.0, 360.0],
        [844.0, 390.0],
        [932.0, 430.0],
        [1024.0, 1366.0],
        [1366.0, 1024.0],
        [1440.0, 900.0],
        // short windows (a browser's, an old SE), upright and on their side (the fresh reviewer's)
        [320.0, 568.0],
        [390.0, 500.0],
        [412.0, 450.0],
        [450.0, 412.0],
        [1280.0, 600.0],
        [800.0, 600.0],
    ];

    #[test]
    fn every_toys_words_fit_its_card_at_every_text_size() {
        // (steam press access 5: at the largest text the words of 31 of the 50 toys ran past the card's foot on an
        // iPhone SE, all 50 on a phone on its side; measured in Inter at the frames' sizes, tools/kit/shell_text.py)
        for pts in SCREENS {
            for text in [1.0, 1.2, 1.4, 1.7] {
                let s = shape(pts, text);
                let what = format!("{pts:?} at {text}: {s:?}");
                let (w, h) = (s.words[2] - s.words[0], s.words[3] - s.words[1]);
                let need = crate::card_words::need(w, text);
                // on the screen, under the marks, the right way up, a picture and words in order
                assert!(
                    s.card[1] >= TOP - 1e-9 && s.card[3] <= pts[1] - 16.0,
                    "{what}"
                );
                assert!(s.card[0] >= 16.0 && s.card[2] <= pts[0] - 16.0, "{what}");
                assert!(
                    s.pic[3] - s.pic[1] >= STRIP && s.pic[3] < s.words[1],
                    "{what}"
                );
                // (a screen 450 points tall or less, past the default size, can't hold the longest words under the
                // marks: filed for Paul, steam press LOG; there the card reaches the marks with a strip of picture)
                if pts[1] <= 450.0 && text > 1.1 && h < need - 1e-9 {
                    assert!(s.card[1] <= TOP + 1.0, "{what}");
                    assert_eq!(s.pic[3] - s.pic[1], STRIP, "{what}");
                    continue;
                }
                assert!(
                    h >= need - 1e-9,
                    "{what}: words {w} wide, {h} tall, need {need}"
                );
            }
        }
    }

    #[test]
    fn at_the_default_size_an_upright_card_is_as_it_was() {
        // (its words had room for every toy's at the default size, so nothing gives way: main's shape before
        // access 5, its upright branch)
        for pts in SCREENS.into_iter().chain([[300.0, 410.0], [500.0, 600.0]]) {
            let [w, h] = pts;
            let fits = ((h - TOP - OPEN - FOOT - 10.0 - 108.0) / 0.6).floor();
            if w > h && fits < NARROWEST {
                continue;
            }
            let cw = (w - 32.0).min(400.0).min(fits).max(160.0);
            let pic = (cw * 0.6).round();
            let y0 = h - FOOT - (10.0 + pic + 108.0);
            // (where the words wrap past the old room even at the default size, a narrow card, they get it)
            if crate::card_words::need(cw - 36.0, 1.0) > 88.0 {
                continue;
            }
            let s = shape(pts, 1.0);
            assert_eq!(
                s.card,
                [(w - cw) / 2.0, y0, (w + cw) / 2.0, h - FOOT],
                "{pts:?}"
            );
            assert_eq!(s.pic[3] - s.pic[1], pic, "{pts:?}");
        }
    }

    #[test]
    fn larger_text_raises_the_card_and_the_picture_gives_way_last() {
        let pts = [393.0, 852.0];
        let (a, b) = (shape(pts, 1.0), shape(pts, 1.7));
        // the foot stays, the card rises, the words get the room
        assert_eq!(a.card[3], b.card[3]);
        assert!(b.card[1] < a.card[1]);
        assert!((b.words[3] - b.words[1]) - (a.words[3] - a.words[1]) > 100.0);
        // the picture gives up height only where the Earth above would be lost: on a tall phone a little, on an SE
        // more, never past a strip, and never the card's width
        let tall = b.pic[3] - b.pic[1];
        assert!(tall >= 0.5 * (b.pic[2] - b.pic[0]), "{b:?}");
        let se = shape([375.0, 667.0], 1.7);
        assert!(se.pic[3] - se.pic[1] < tall && se.pic[3] - se.pic[1] >= STRIP);
        assert_eq!(
            se.card[2] - se.card[0],
            shape([375.0, 667.0], 1.0).card[2] - shape([375.0, 667.0], 1.0).card[0]
        );
        // on its side the card widens for its words instead, the Earth still beside it
        let (a, b) = (shape([844.0, 390.0], 1.0), shape([844.0, 390.0], 1.7));
        assert!(b.card[2] - b.card[0] > a.card[2] - a.card[0]);
        assert!(b.card[0] >= 844.0 * (1.0 - BESIDE_MOST));
    }

    #[test]
    fn the_card_fits_every_screen_and_leaves_the_earth_open() {
        // phones upright and on their side, a small phone, an iPad both ways
        let screens = [
            [390.0, 844.0],
            [375.0, 667.0],
            [667.0, 375.0],
            [932.0, 430.0],
            [844.0, 390.0],
            [1024.0, 1366.0],
            [1366.0, 1024.0],
        ];
        for pts in screens {
            for text in [1.0, 1.7] {
                let s = shape(pts, text);
                let c = s.card;
                let what = format!("{pts:?} at text {text}: {c:?}");
                // on the screen, under the marks, above the foot
                assert!(c[0] >= 16.0 && c[2] <= pts[0] - 16.0, "{what}");
                assert!(c[1] >= TOP && c[3] <= pts[1] - 16.0, "{what}");
                assert!(s.pic[3] < s.words[1] && s.words[3] <= c[3], "{what}");
                // the spot for the chosen light is in the open, off the card
                let (r, at) = open(pts, text);
                assert!(
                    r[2] - r[0] > 100.0 && r[3] - r[1] > 100.0,
                    "{what}: open {r:?}"
                );
                assert!(
                    at[0] > r[0] && at[0] < r[2] && at[1] > r[1] && at[1] < r[3],
                    "{what}: {at:?}"
                );
                assert!(!on_card(pts, text, at), "{what}: {at:?}");
            }
        }
        // a phone on its side: the card beside the Earth; upright and the iPad: over it, centred
        assert!(shape([667.0, 375.0], 1.0).card[0] > 667.0 / 2.0 - 40.0);
        let up = shape([1366.0, 1024.0], 1.0).card;
        assert_eq!(up[0] + up[2], 1366.0);
    }
}
