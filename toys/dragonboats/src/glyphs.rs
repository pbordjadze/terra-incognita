//! Words for the phones, cut in hide: capitals drawn as strokes on a grid four wide and six tall, each
//! stroke cut as a thin strip (`hide.rs`, a polyline's distance), so a word on the gauze is a strip of
//! dark hide letters like the figures' own lines. The kit draws no text in a toy, so the toy cuts its own.

use crate::hide::{Shape, Shapes, BREAK};

/// Each glyph's strokes: points `x,y` (y up) joined, strokes split by `|`.
const STROKES: &[(char, &str)] = &[
    ('A', "0,0 0,4 1,5.5 2,6 3,5.5 4,4 4,0|0,3 4,3"),
    (
        'B',
        "0,0 0,6 3,6 4,5.2 4,3.8 3,3 0,3|3,3 4,2.2 4,0.8 3,0 0,0",
    ),
    ('C', "4,5 3,6 1,6 0,5 0,1 1,0 3,0 4,1"),
    ('D', "0,0 0,6 2.5,6 4,4.5 4,1.5 2.5,0 0,0"),
    ('E', "4,6 0,6 0,0 4,0|0,3 3,3"),
    ('F', "4,6 0,6 0,0|0,3 3,3"),
    ('G', "4,5 3,6 1,6 0,5 0,1 1,0 3,0 4,1 4,2.8 2.2,2.8"),
    ('H', "0,0 0,6|4,0 4,6|0,3 4,3"),
    ('I', "1,6 3,6|2,6 2,0|1,0 3,0"),
    ('J', "4,6 4,1 3,0 1,0 0,1"),
    ('K', "0,0 0,6|4,6 0,2.4|1.3,3.4 4,0"),
    ('L', "0,6 0,0 4,0"),
    ('M', "0,0 0,6 2,3 4,6 4,0"),
    ('N', "0,0 0,6 4,0 4,6"),
    ('O', "1,0 0,1 0,5 1,6 3,6 4,5 4,1 3,0 1,0"),
    ('P', "0,0 0,6 3,6 4,5 4,3.8 3,2.8 0,2.8"),
    ('Q', "1,0 0,1 0,5 1,6 3,6 4,5 4,1 3,0 1,0|2.5,1.5 4.2,-0.4"),
    ('R', "0,0 0,6 3,6 4,5 4,3.8 3,2.8 0,2.8|2,2.8 4,0"),
    ('S', "4,5 3,6 1,6 0,5 0,4 1,3.1 3,2.9 4,2 4,1 3,0 1,0 0,1"),
    ('T', "0,6 4,6|2,6 2,0"),
    ('U', "0,6 0,1 1,0 3,0 4,1 4,6"),
    ('V', "0,6 2,0 4,6"),
    ('W', "0,6 1,0 2,3.5 3,0 4,6"),
    ('X', "0,0 4,6|0,6 4,0"),
    ('Y', "0,6 2,3 4,6|2,3 2,0"),
    ('Z', "0,6 4,6 0,0 4,0"),
    ('0', "1,0 0,1 0,5 1,6 3,6 4,5 4,1 3,0 1,0"),
    ('1', "1,5 2.2,6 2.2,0|1,0 3.4,0"),
    ('2', "0,5 1,6 3,6 4,5 4,4 0,0 4,0"),
    ('3', "0,5 1,6 3,6 4,5 4,4 3,3 1.5,3|3,3 4,2 4,1 3,0 1,0 0,1"),
    ('4', "3,0 3,6 0,1.8 4,1.8"),
    ('5', "4,6 0.4,6 0,3.4 3,3.6 4,2.6 4,1 3,0 1,0 0,1"),
    ('6', "3.6,6 1.5,6 0,4 0,1 1,0 3,0 4,1 4,2.4 3,3.4 0,3"),
    ('7', "0,6 4,6 1.5,0"),
    (
        '8',
        "1,3 0,4 0,5 1,6 3,6 4,5 4,4 3,3 1,3 0,2 0,1 1,0 3,0 4,1 4,2 3,3",
    ),
    ('9', "4,3 1,3 0,4 0,5 1,6 3,6 4,5 4,1 3,0 1,0"),
    ('.', "1.6,0 2.4,0"),
    ('-', "0.6,3 3.4,3"),
];

fn strokes(c: char) -> &'static str {
    STROKES
        .iter()
        .find(|(k, _)| *k == c)
        .map(|(_, v)| *v)
        .unwrap_or("")
}

/// The glyphs' shapes, cut once.
pub struct Glyphs {
    shapes: Vec<(char, Shape)>,
}

/// A letter's advance and its height, in grid units.
pub const ADVANCE: f32 = 5.6;
pub const TALL: f32 = 6.0;

impl Glyphs {
    pub fn cut(s: &mut Shapes) -> Glyphs {
        let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-";
        let shapes = chars
            .chars()
            .map(|c| {
                let mut pts = Vec::new();
                for (k, stroke) in strokes(c).split('|').enumerate() {
                    if k > 0 {
                        pts.push(BREAK);
                    }
                    for xy in stroke.split_whitespace() {
                        let mut it = xy.split(',').filter_map(|v| v.parse::<f32>().ok());
                        if let (Some(x), Some(y)) = (it.next(), it.next()) {
                            pts.push([x, y]);
                        }
                    }
                }
                (c, s.strokes(&pts))
            })
            .collect();
        Glyphs { shapes }
    }

    pub fn get(&self, c: char) -> Option<Shape> {
        self.shapes.iter().find(|(g, _)| *g == c).map(|(_, s)| *s)
    }

    /// The width of `text` in grid units.
    pub fn width(text: &str) -> f32 {
        let n = text.chars().count() as f32;
        (n * ADVANCE - (ADVANCE - 4.0)).max(0.0)
    }
}
