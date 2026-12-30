//! The room a card's words take as they wrap (steam press access 5): the frames set them in the system's text,
//! which the kit can't measure, so Terra counts their rows itself, in Inter's widths (`tools/kit/shell_text.py`'s
//! stand-in for SF, wider than Roboto) with a margin, at the largest of the three frames' sizes and line heights.
//! The card is laid out for the longest of every toy's words, so it doesn't change height from one light to the next.

use std::cell::Cell;
use std::sync::OnceLock;

/// Inter's advance widths, thousandths of an em, for ' ' to '~' (Regular, then SemiBold).
const REGULAR: [u16; 95] = [
    281, 288, 466, 633, 642, 982, 644, 300, 365, 365, 501, 662, 288, 460, 288, 360, 631, 407, 610,
    618, 646, 608, 620, 566, 619, 620, 288, 302, 662, 662, 662, 511, 966, 690, 654, 730, 722, 601,
    590, 746, 743, 269, 571, 672, 565, 903, 753, 765, 639, 765, 644, 642, 646, 744, 690, 985, 682,
    679, 629, 365, 360, 365, 471, 456, 323, 562, 612, 571, 612, 583, 370, 613, 591, 242, 242, 549,
    242, 876, 591, 600, 612, 612, 376, 528, 327, 591, 562, 818, 546, 562, 552, 426, 333, 426, 662,
];
const SEMIBOLD: [u16; 95] = [
    252, 321, 523, 644, 650, 1004, 663, 326, 373, 373, 540, 673, 319, 465, 319, 379, 660, 423, 623,
    636, 666, 629, 640, 576, 640, 640, 319, 329, 673, 673, 673, 543, 999, 728, 659, 737, 722, 605,
    588, 749, 746, 277, 580, 703, 565, 922, 759, 769, 645, 773, 652, 650, 660, 736, 728, 1020, 720,
    713, 652, 373, 379, 373, 481, 469, 351, 574, 624, 583, 624, 591, 389, 625, 612, 262, 262, 569,
    262, 900, 612, 609, 624, 624, 397, 549, 353, 612, 587, 839, 569, 588, 566, 455, 359, 455, 673,
];
/// Widths measured in Inter, set in the platforms' own faces: SF is near it, a desktop browser's may be wider.
const MARGIN: f64 = 1.03;

/// The heading (the toy's name) and the two lines under it, points at the default text size, and the space
/// between the heading and the place: the largest of the frames' (the web's `#label .h` 1.25rem at 1.3, `.s`
/// .9375rem at 1.35; the iPhone's title 3 and subheadline, 25 and 20 a line with 2 between; Android's title medium
/// and body medium). One point between: the iPhone's 2 less the point its heading's line is shorter than the web's.
const HEAD: (f64, f64) = (20.0, 26.0);
const LINE: (f64, f64) = (15.0, 20.25);
const GAP: f64 = 1.0;

/// One character's width, ems (an accented letter as its letter; anything else as wide as an `m` and a bit).
fn em(c: char, bold: bool) -> f64 {
    let c = match c {
        'á' | 'à' | 'â' | 'ä' | 'ā' | 'å' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
        'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'ø' | 'ō' | 'ő' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ű' => 'u',
        'ʻ' | '’' | '‘' => '\'',
        c => c,
    };
    let table = if bold { &SEMIBOLD } else { &REGULAR };
    match (c as u32)
        .checked_sub(32)
        .and_then(|i| table.get(i as usize))
    {
        Some(&w) => f64::from(w) / 1000.0,
        None => 0.95,
    }
}

/// The rows `text` wraps to in `width` points at `size` points (a word wider than a row breaks inside it).
pub fn rows(text: &str, width: f64, size: f64, bold: bool) -> usize {
    let wide = |s: &str| s.chars().map(|c| em(c, bold)).sum::<f64>() * size * MARGIN;
    let space = wide(" ");
    let width = width.max(1.0);
    let (mut rows, mut row) = (1, 0.0);
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let w = wide(word);
        if row > 0.0 && row + space + w <= width {
            row += space + w;
        } else {
            if row > 0.0 {
                rows += 1;
            }
            // (a word longer than a row: the frames break it, its rows all full but the last)
            let full = ((w / width).ceil() as usize).max(1) - 1;
            rows += full;
            row = w - full as f64 * width;
        }
    }
    rows
}

/// The height one card's words take in `width` points at the reader's text size `text` (1 the default).
pub fn height(words: [&str; 3], width: f64, text: f64) -> f64 {
    // (the frames cap the text at 1.7; a size past any frame's, or none, is taken as the largest)
    let s = if text.is_finite() {
        text.clamp(1.0, 1.7)
    } else {
        1.7
    };
    rows(words[0], width, HEAD.0 * s, true) as f64 * HEAD.1 * s
        + GAP
        + (rows(words[1], width, LINE.0 * s, false) + rows(words[2], width, LINE.0 * s, false))
            as f64
            * LINE.1
            * s
}

/// Every toy's words (name, place, line), once: in every wing of the museum (`halls::words`).
fn all() -> &'static [[&'static str; 3]] {
    static ALL: OnceLock<Vec<[&'static str; 3]>> = OnceLock::new();
    ALL.get_or_init(|| {
        crate::doors::doors()
            .iter()
            .flat_map(|d| {
                let m = (d.museum)();
                toy_kit::info::Kind::ALL.map(|k| crate::halls::words(d, &m, k))
            })
            .collect()
    })
}

thread_local! {
    /// The last width and size asked, and their answer: the card is laid out several times a frame.
    static LAST: Cell<(f64, f64, f64)> = const { Cell::new((f64::NAN, f64::NAN, 0.0)) };
}

/// The height the longest of every toy's words takes in `width` points at text size `text`.
pub fn need(width: f64, text: f64) -> f64 {
    let (w, t, h) = LAST.with(Cell::get);
    if w == width && t == text {
        return h;
    }
    let h = all()
        .iter()
        .map(|&words| height(words, width, text))
        .fold(0.0, f64::max);
    LAST.with(|c| c.set((width, text, h)));
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_wrap_as_a_frame_wraps() {
        assert_eq!(rows("", 100.0, 15.0, false), 1);
        assert_eq!(rows("Elkmont", 300.0, 20.0, true), 1);
        // ("Fireflies that flash together, all at once." is about 290 points of Inter at 15)
        assert_eq!(
            rows(
                "Fireflies that flash together, all at once.",
                400.0,
                15.0,
                false
            ),
            1
        );
        assert_eq!(
            rows(
                "Fireflies that flash together, all at once.",
                200.0,
                15.0,
                false
            ),
            2
        );
        assert_eq!(
            rows(
                "Fireflies that flash together, all at once.",
                100.0,
                15.0,
                false
            ),
            4
        );
        // a word wider than the row takes rows of its own
        assert_eq!(rows("Saltstraumen", 40.0, 20.0, true), 4);
        assert!(rows("x y z", f64::NAN, 15.0, false) >= 1);
    }

    #[test]
    fn at_the_default_size_the_words_need_what_the_card_always_gave_them() {
        // (the card's 88 points held every toy's words upright at the default size: walkthrough 2's measure)
        let h = need(307.0, 1.0);
        assert!((80.0..=92.0).contains(&h), "{h}");
        // and larger text needs more than its share: lines wrap
        assert!(need(307.0, 1.7) > 1.7 * h + 20.0, "{}", need(307.0, 1.7));
    }
}
