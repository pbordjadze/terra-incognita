//! The postcard (painting-company row 351): touched, a light raises a card from the foot of the screen with its
//! toy already going in it, the toy's name, its place and one line under the picture; touched, the card grows
//! until its picture is the glass and the toy is the whole screen. Coming back, the toy shrinks into its card
//! again, and the card stays up until the reader touches the Earth elsewhere or swipes it away. This file is
//! the card's shape at every step; `veil.rs` draws it, the kit's shell sets its words (`Toy::label`).

use crate::veil::Lay;

/// Seconds for a card to rise (or fall away).
pub const RISE: f64 = 0.38;
/// Seconds for a card to grow to the glass (or shrink back).
pub const GROW: f64 = 0.55;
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
/// the foot, and the Earth is open beside it, its words given two rows more (they wrap more there) and its picture
/// flatter to make room.
pub fn shape(points: [f64; 2], text: f64) -> Shape {
    let [w, h] = points;
    let pad = 10.0;
    let words_h = 20.0 + 88.0 * text.max(1.0);
    // the widest card whose height fits between `top` and `foot`
    let fits = |top: f64, foot: f64| ((h - top - foot - pad - words_h) / 0.6).floor();
    let beside = w > h && fits(TOP + OPEN, FOOT) < NARROWEST;
    let (cw, x0, y1) = if beside {
        let cw = fits(TOP, 16.0).min(w * 0.45 - 16.0).clamp(160.0, 400.0);
        // (60: clear of a notch or island on that side)
        (cw, w - 60.0 - cw, h - 16.0)
    } else {
        let cw = (w - 32.0).min(400.0).min(fits(TOP + OPEN, FOOT)).max(160.0);
        (cw, (w - cw) / 2.0, h - FOOT)
    };
    // beside the Earth the card is narrower than its words were set for, so they wrap more: two rows more for them
    // (the 50 doors' words need 108 points at 248 wide, 128 at 219: walkthrough 2), the picture flatter to make room
    // (the picture gives up at most a third of its height, so the card's height is the same as without)
    let (words_h, pic_h) = if beside {
        let give = (40.0 * text.max(1.0)).min((cw * 0.2).floor());
        (words_h + give, (cw * 0.6).round() - give)
    } else {
        (words_h, (cw * 0.6).round())
    };
    let y0 = y1 - (pad + pic_h + words_h);
    Shape {
        card: [x0, y0, x0 + cw, y1],
        pic: [x0 + pad, y0 + pad, x0 + cw - pad, y0 + pad + pic_h],
        words: [x0 + 18.0, y0 + pad + pic_h + 12.0, x0 + cw - 18.0, y1 - 8.0],
    }
}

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
    let e = ease(g);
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

    #[test]
    fn beside_the_earth_the_words_get_the_rows_they_wrap_to() {
        // a phone on its side: the card stands at the right, narrower than its words were set for upright; the
        // longest of the 50 doors' words (name, place, line) need 108 points at 248 wide and 128 at 219, measured
        for pts in [[667.0, 375.0], [844.0, 390.0], [932.0, 430.0]] {
            for text in [1.0, 1.7] {
                let s = shape(pts, text);
                assert!(
                    s.pic[3] - s.pic[1] >= 0.39 * (s.pic[2] - s.pic[0]),
                    "{pts:?} at {text}: {:?}",
                    s.pic
                );
                assert!(
                    s.card[3] - s.card[1] <= shape_upright_total(pts, text) + 0.5,
                    "{pts:?} at {text}"
                );
            }
            let s = shape(pts, 1.0);
            let (w, h) = (s.words[2] - s.words[0], s.words[3] - s.words[1]);
            let need = if w >= 300.0 {
                88.0
            } else if w >= 248.0 {
                108.0
            } else {
                128.0
            };
            assert!(h >= need, "{pts:?}: words {w} wide, {h} tall, need {need}");
            assert!(s.card[1] >= TOP, "{pts:?}: {:?}", s.card);
        }
        // a small phone on its side at the largest text: still a picture, never an upside-down one
        let s = shape([568.0, 320.0], 1.7);
        assert!(
            s.pic[3] - s.pic[1] > 0.0 && s.pic[3] < s.words[1],
            "{:?}",
            s
        );
    }

    /// The card's height as it was before its words got their rows: picture three fifths of its width, the words'
    /// default room.
    fn shape_upright_total(pts: [f64; 2], text: f64) -> f64 {
        let c = shape(pts, text).card;
        10.0 + ((c[2] - c[0]) * 0.6).round() + 20.0 + 88.0 * text.max(1.0)
    }

    #[test]
    fn larger_text_raises_the_card_and_keeps_the_picture() {
        let pts = [393.0, 852.0];
        let (a, b) = (shape(pts, 1.0), shape(pts, 1.7));
        // the foot stays, the card rises, the picture keeps its size, the words get the room
        assert_eq!(a.card[3], b.card[3]);
        assert!(b.card[1] < a.card[1]);
        assert_eq!(a.pic[3] - a.pic[1], b.pic[3] - b.pic[1]);
        assert!((b.words[3] - b.words[1]) - (a.words[3] - a.words[1]) > 60.0);
        // and still leaves the top of the Earth open
        assert!(b.card[1] > 852.0 * 0.4);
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
