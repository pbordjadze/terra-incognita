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
