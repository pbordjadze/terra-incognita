//! The cards' lettering, as a title card's letterer did it: lowercase drawn with one round brush, each
//! letter a few strokes (lines and arcs) on a grid where the x-height is 1, ascenders 1.45, descenders -0.5.

use toy_kit::paint::Painter;

/// A stroke's points, in the letter's own units (y up from the baseline).
type Stroke = Vec<[f32; 2]>;

fn seg(a: [f32; 2], b: [f32; 2]) -> Stroke {
    vec![a, b]
}

/// An elliptical arc from `a0` to `a1` degrees (0 right, counter-clockwise).
fn arc(c: [f32; 2], r: [f32; 2], a0: f32, a1: f32) -> Stroke {
    let n = (((a1 - a0).abs() / 15.0).ceil() as usize).max(2);
    (0..=n)
        .map(|k| {
            let a = (a0 + (a1 - a0) * k as f32 / n as f32).to_radians();
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

fn bowl(cx: f32) -> Stroke {
    arc([cx, 0.5], [0.42, 0.5], 0.0, 360.0)
}

fn dot(x: f32, y: f32) -> Stroke {
    vec![[x, y], [x, y]]
}

/// A smooth curve through points (Catmull-Rom, four steps a span).
fn curve(p: &[[f32; 2]]) -> Stroke {
    let mut out = Vec::new();
    for i in 0..p.len().saturating_sub(1) {
        let p0 = p[i.saturating_sub(1)];
        let (p1, p2) = (p[i], p[i + 1]);
        let p3 = p[(i + 2).min(p.len() - 1)];
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (-a + c) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
    }
    out.extend(p.last());
    out
}

/// A letter: its advance and its strokes.
fn glyph(c: char) -> (f32, Vec<Stroke>) {
    match c {
        'a'..='g' => first(c),
        'h'..='o' | 'ñ' => second(c),
        'p'..='z' => third(c),
        _ => marks(c),
    }
}

/// a to g.
fn first(c: char) -> (f32, Vec<Stroke>) {
    match c {
        'a' => (1.05, vec![bowl(0.45), seg([0.87, 1.0], [0.87, 0.0])]),
        'b' => (1.05, vec![seg([0.1, 1.45], [0.1, 0.0]), bowl(0.52)]),
        'c' => (0.95, vec![arc([0.5, 0.5], [0.42, 0.5], 40.0, 320.0)]),
        'd' => (1.05, vec![bowl(0.45), seg([0.87, 1.45], [0.87, 0.0])]),
        'e' => (
            0.98,
            vec![
                seg([0.08, 0.5], [0.9, 0.5]),
                arc([0.49, 0.5], [0.41, 0.5], 0.0, 315.0),
            ],
        ),
        'f' => (
            0.7,
            vec![
                curve(&[
                    [0.72, 1.36],
                    [0.5, 1.45],
                    [0.32, 1.3],
                    [0.3, 1.0],
                    [0.3, 0.0],
                ]),
                seg([0.05, 0.95], [0.62, 0.95]),
            ],
        ),
        'g' => (
            1.05,
            vec![
                bowl(0.45),
                curve(&[
                    [0.87, 1.0],
                    [0.87, -0.15],
                    [0.7, -0.45],
                    [0.35, -0.48],
                    [0.12, -0.32],
                ]),
            ],
        ),
        _ => (0.45, vec![]),
    }
}

/// h to o.
fn second(c: char) -> (f32, Vec<Stroke>) {
    match c {
        'h' => (
            0.95,
            vec![
                seg([0.1, 1.45], [0.1, 0.0]),
                arc([0.45, 0.6], [0.35, 0.4], 180.0, 0.0),
                seg([0.8, 0.6], [0.8, 0.0]),
            ],
        ),
        'i' => (0.34, vec![seg([0.15, 1.0], [0.15, 0.0]), dot(0.15, 1.36)]),
        'j' => (
            0.5,
            vec![
                curve(&[[0.32, 1.0], [0.32, -0.25], [0.15, -0.45], [-0.05, -0.38]]),
                dot(0.32, 1.36),
            ],
        ),
        'k' => (
            0.88,
            vec![
                seg([0.1, 1.45], [0.1, 0.0]),
                seg([0.75, 1.0], [0.1, 0.38]),
                seg([0.33, 0.6], [0.8, 0.0]),
            ],
        ),
        'l' => (0.34, vec![seg([0.15, 1.45], [0.15, 0.0])]),
        'm' => (
            1.36,
            vec![
                seg([0.1, 1.0], [0.1, 0.0]),
                arc([0.38, 0.65], [0.28, 0.35], 180.0, 0.0),
                seg([0.66, 0.65], [0.66, 0.0]),
                arc([0.94, 0.65], [0.28, 0.35], 180.0, 0.0),
                seg([1.22, 0.65], [1.22, 0.0]),
            ],
        ),
        'n' | 'ñ' => {
            let mut s = vec![
                seg([0.1, 1.0], [0.1, 0.0]),
                arc([0.45, 0.6], [0.35, 0.4], 180.0, 0.0),
                seg([0.8, 0.6], [0.8, 0.0]),
            ];
            if c == 'ñ' {
                s.push(curve(&[
                    [0.12, 1.22],
                    [0.3, 1.38],
                    [0.55, 1.24],
                    [0.78, 1.4],
                ]));
            }
            (0.95, s)
        }
        'o' => (1.0, vec![arc([0.5, 0.5], [0.42, 0.5], 0.0, 360.0)]),
        _ => (0.45, vec![]),
    }
}

/// p to z.
fn third(c: char) -> (f32, Vec<Stroke>) {
    match c {
        'p' => (1.05, vec![seg([0.1, 1.0], [0.1, -0.5]), bowl(0.52)]),
        'q' => (1.05, vec![bowl(0.45), seg([0.87, 1.0], [0.87, -0.5])]),
        'r' => (
            0.66,
            vec![
                seg([0.1, 1.0], [0.1, 0.0]),
                arc([0.45, 0.6], [0.35, 0.4], 180.0, 55.0),
            ],
        ),
        's' => (
            0.86,
            vec![curve(&[
                [0.76, 0.86],
                [0.55, 1.0],
                [0.28, 0.98],
                [0.12, 0.8],
                [0.2, 0.6],
                [0.45, 0.5],
                [0.7, 0.4],
                [0.78, 0.2],
                [0.6, 0.02],
                [0.3, 0.0],
                [0.08, 0.14],
            ])],
        ),
        't' => (
            0.68,
            vec![
                curve(&[[0.3, 1.36], [0.3, 0.25], [0.4, 0.03], [0.62, 0.04]]),
                seg([0.05, 1.0], [0.62, 1.0]),
            ],
        ),
        'u' => (
            0.95,
            vec![
                seg([0.1, 1.0], [0.1, 0.4]),
                arc([0.45, 0.4], [0.35, 0.4], 180.0, 360.0),
                seg([0.8, 1.0], [0.8, 0.0]),
            ],
        ),
        'v' => (0.9, vec![vec![[0.05, 1.0], [0.45, 0.0], [0.85, 1.0]]]),
        'w' => (
            1.22,
            vec![vec![
                [0.05, 1.0],
                [0.33, 0.0],
                [0.61, 0.8],
                [0.89, 0.0],
                [1.17, 1.0],
            ]],
        ),
        'x' => (
            0.85,
            vec![seg([0.06, 1.0], [0.8, 0.0]), seg([0.8, 1.0], [0.06, 0.0])],
        ),
        'y' => (
            0.9,
            vec![
                seg([0.05, 1.0], [0.46, 0.05]),
                vec![[0.85, 1.0], [0.36, -0.3], [0.1, -0.45]],
            ],
        ),
        'z' => (
            0.9,
            vec![vec![[0.08, 1.0], [0.8, 1.0], [0.08, 0.0], [0.84, 0.0]]],
        ),
        _ => (0.45, vec![]),
    }
}

/// The accented vowels and the stops.
fn marks(c: char) -> (f32, Vec<Stroke>) {
    let acute = |x: f32| seg([x - 0.08, 1.2], [x + 0.14, 1.48]);
    match c {
        'á' | 'é' | 'ó' | 'ú' => {
            let base = match c {
                'á' => 'a',
                'é' => 'e',
                'ó' => 'o',
                _ => 'u',
            };
            let (w, mut s) = glyph(base);
            let x = if base == 'a' { 0.45 } else { w * 0.48 };
            s.push(acute(x));
            (w, s)
        }
        'í' => (0.4, vec![seg([0.15, 1.0], [0.15, 0.0]), acute(0.17)]),
        ',' => (0.32, vec![seg([0.16, 0.08], [0.04, -0.22])]),
        '.' => (0.32, vec![dot(0.14, 0.04)]),
        ':' => (0.34, vec![dot(0.15, 0.04), dot(0.15, 0.8)]),
        _ => (0.45, vec![]),
    }
}

/// Letter spacing, in x-heights.
const GAP: f32 = 0.2;

/// How wide `s` is, lettered `size` pixels to the x-height.
pub fn width(s: &str, size: f32) -> f32 {
    let w: f32 = s.chars().map(|c| glyph(c).0 + GAP).sum();
    (w - GAP).max(0.0) * size
}

/// How a line is lettered: its x-height and brush (px), its ink, and a lean (italic, x per unit of y).
#[derive(Clone, Copy)]
pub struct Pen {
    pub size: f32,
    pub brush: f32,
    pub ink: [f32; 4],
    pub lean: f32,
}

/// Letters `s` with its baseline's centre at `at` (pixels).
pub fn centred(p: &mut Painter, s: &str, at: [f32; 2], pen: Pen) {
    let x0 = at[0] - width(s, pen.size) * 0.5;
    let mut x = x0;
    for c in s.chars() {
        let (w, strokes) = glyph(c);
        for st in &strokes {
            let px = |q: [f32; 2]| {
                [
                    x + (q[0] + q[1] * pen.lean) * pen.size,
                    at[1] - q[1] * pen.size,
                ]
            };
            for k in 0..st.len().saturating_sub(1) {
                p.line(px(st[k]), px(st[k + 1]), pen.brush, 0.9, pen.ink);
            }
            if st.len() == 2 && st[0] == st[1] {
                p.disc(px(st[0]), pen.brush * 1.25, 0.9, pen.ink);
            }
        }
        x += (w + GAP) * pen.size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_letter_is_drawn() {
        for w in crate::words::WORDS {
            for c in w.es.chars().chain(w.en.chars()) {
                if c != ' ' {
                    assert!(!glyph(c).1.is_empty(), "no letter for {c:?} in {}", w.es);
                }
            }
        }
        assert!(width("cabra", 10.0) > width("sí", 10.0));
    }
}
