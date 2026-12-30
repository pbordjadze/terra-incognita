//! The carved calabash stamps, each a symbol cut in relief on a piece of gourd (its face about −1..1).
//! The symbols are those of the oldest surviving adinkra cloth, printed at Kumase by 1817 and in the British
//! Museum since 1818 (nsroma, the stars; dono ntoasuo, the double dono drums; small diamonds), with
//! adinkrahene, the "chief" of the symbols, and mate masie, wisdom, from Cooper Hewitt's account; and the
//! seed, the board's own nicker. Cut here from discs, rings and bars, as a carver's gouge leaves them; how
//! each looks is our carving, after the published pictures (SOURCES.md).

use crate::print::Cut;

/// A nicker seed: a fat oval, its scar (hilum) a little cut at one end.
pub const SEED: &[Cut] = &[
    Cut::Bar([-0.28, 0.0], [0.28, 0.0], 0.72),
    Cut::Hole([0.62, 0.05], 0.13),
];

/// Small diamond: four short bars.
pub const DIAMOND: &[Cut] = &[
    Cut::Bar([0.0, 0.9], [0.9, 0.0], 0.16),
    Cut::Bar([0.9, 0.0], [0.0, -0.9], 0.16),
    Cut::Bar([0.0, -0.9], [-0.9, 0.0], 0.16),
    Cut::Bar([-0.9, 0.0], [0.0, 0.9], 0.16),
    Cut::Disc([0.0, 0.0], 0.2),
];

/// Adinkrahene: three rings, one in another.
pub const ADINKRAHENE: &[Cut] = &[
    Cut::Ring([0.0, 0.0], 0.86, 0.15),
    Cut::Ring([0.0, 0.0], 0.55, 0.14),
    Cut::Ring([0.0, 0.0], 0.24, 0.13),
];

/// Nsroma, the star: a round heart with eight points.
pub fn nsroma(out: &mut Vec<Cut>) {
    out.push(Cut::Disc([0.0, 0.0], 0.32));
    out.push(Cut::Hole([0.0, 0.0], 0.12));
    for k in 0..8 {
        let a = k as f64 * std::f64::consts::TAU / 8.0;
        let (c, s) = (a.cos(), a.sin());
        out.push(Cut::Bar([0.42 * c, 0.42 * s], [0.9 * c, 0.9 * s], 0.11));
    }
}

/// Dono ntoasuo, the double dono drum: two hourglass drums side by side, their heads bars, their waists
/// laced.
pub fn dono_ntoasuo(out: &mut Vec<Cut>) {
    for x in [-0.45, 0.45] {
        out.push(Cut::Bar([x - 0.36, 0.82], [x + 0.36, 0.82], 0.1));
        out.push(Cut::Bar([x - 0.36, -0.82], [x + 0.36, -0.82], 0.1));
        out.push(Cut::Bar([x - 0.34, 0.76], [x - 0.07, 0.0], 0.09));
        out.push(Cut::Bar([x + 0.34, 0.76], [x + 0.07, 0.0], 0.09));
        out.push(Cut::Bar([x - 0.07, 0.0], [x - 0.34, -0.76], 0.09));
        out.push(Cut::Bar([x + 0.07, 0.0], [x + 0.34, -0.76], 0.09));
        out.push(Cut::Bar([x - 0.12, 0.0], [x + 0.12, 0.0], 0.08));
    }
}

/// Mate masie, "what I hear, I keep": four linked rounds, two over two.
pub fn mate_masie(out: &mut Vec<Cut>) {
    for (x, y) in [(-0.45, 0.45), (0.45, 0.45), (-0.45, -0.45), (0.45, -0.45)] {
        out.push(Cut::Ring([x, y], 0.38, 0.16));
        out.push(Cut::Disc([x * 0.55, y * 0.55], 0.1));
    }
}

/// The symbol of a decorative square of the cloth, by its kind (0 nsroma, 1 dono ntoasuo, 2 diamond).
pub fn filler(kind: u8, out: &mut Vec<Cut>) {
    match kind % 3 {
        0 => nsroma(out),
        1 => dono_ntoasuo(out),
        _ => out.extend_from_slice(DIAMOND),
    }
}

/// A numeral, carved for printing a count: digit `n`'s strokes as bars (face about −0.55..0.55 across,
/// −0.9..0.9 up), as a carver cuts a figure in a block, the curves in short straight cuts.
pub fn digit(n: u8, out: &mut Vec<Cut>) {
    const W: f64 = 0.12;
    let mut line = |pts: &[[f64; 2]]| {
        for w in pts.windows(2) {
            out.push(Cut::Bar(w[0], w[1], W));
        }
    };
    let oval = |cx: f64, cy: f64, rx: f64, ry: f64| -> Vec<[f64; 2]> {
        (0..=14)
            .map(|k| {
                let a = k as f64 * std::f64::consts::TAU / 14.0;
                [cx + rx * a.cos(), cy + ry * a.sin()]
            })
            .collect()
    };
    match n % 10 {
        0 => line(&oval(0.0, 0.0, 0.48, 0.86)),
        1 => {
            line(&[[-0.28, 0.6], [0.02, 0.9], [0.02, -0.9]]);
            line(&[[-0.3, -0.9], [0.34, -0.9]]);
        }
        2 => line(&[
            [-0.48, 0.52],
            [-0.32, 0.8],
            [0.0, 0.9],
            [0.32, 0.8],
            [0.48, 0.52],
            [0.42, 0.18],
            [-0.5, -0.9],
            [0.52, -0.9],
        ]),
        3 => {
            line(&[
                [-0.48, 0.72],
                [-0.2, 0.9],
                [0.26, 0.88],
                [0.46, 0.66],
                [0.44, 0.32],
                [0.18, 0.06],
                [-0.12, 0.06],
            ]);
            line(&[
                [0.18, 0.06],
                [0.48, -0.22],
                [0.48, -0.62],
                [0.26, -0.88],
                [-0.2, -0.9],
                [-0.5, -0.7],
            ]);
        }
        4 => {
            line(&[[0.24, -0.9], [0.24, 0.9], [-0.54, -0.34], [0.58, -0.34]]);
        }
        5 => line(&[
            [0.48, 0.9],
            [-0.38, 0.9],
            [-0.44, 0.1],
            [0.0, 0.2],
            [0.34, 0.1],
            [0.5, -0.22],
            [0.48, -0.6],
            [0.26, -0.88],
            [-0.12, -0.9],
            [-0.5, -0.7],
        ]),
        6 => {
            line(&[
                [0.42, 0.84],
                [0.04, 0.9],
                [-0.32, 0.68],
                [-0.48, 0.2],
                [-0.46, -0.4],
            ]);
            line(&oval(0.0, -0.42, 0.46, 0.48));
        }
        7 => line(&[[-0.5, 0.9], [0.54, 0.9], [-0.06, -0.9]]),
        8 => {
            line(&oval(0.0, 0.48, 0.36, 0.4));
            line(&oval(0.0, -0.44, 0.46, 0.46));
        }
        _ => {
            line(&[
                [-0.42, -0.84],
                [-0.04, -0.9],
                [0.32, -0.68],
                [0.48, -0.2],
                [0.46, 0.4],
            ]);
            line(&oval(0.0, 0.42, 0.46, 0.48));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_numeral_is_carved_inside_its_block() {
        for n in 0..10 {
            let mut cuts = Vec::new();
            digit(n, &mut cuts);
            assert!(cuts.len() >= 2, "{n}");
            for c in cuts {
                if let Cut::Bar(a, b, _) = c {
                    for q in [a, b] {
                        assert!(q[0].abs() <= 0.6 && q[1].abs() <= 0.92, "{n} {q:?}");
                    }
                }
            }
        }
    }
}
