//! The slides, painted on glass (`glass.rs`) into one atlas: the evening sky and the far Harz (a long
//! panoramic glass, slid slowly as the walker goes), the summit's granite (a second glass slid faster
//! in the same lantern), the walker as a lever slide (body, an arm, a leg, each on its own glass,
//! turned on pivots), the fantascope's field (clear glass lightly glazed, the sunlit cloud), and the
//! glory, painted ring by ring from its true colours (`glory_table.rs`).

use crate::glass::*;
use crate::glory_table::{ANGLE_MAX, GLORY, N};

pub const ATLAS: [usize; 2] = [2048, 832];
pub const SKY: Region = Region {
    x: 1024,
    y: 0,
    w: 1024,
    h: 320,
};
pub const ROCK: Region = Region {
    x: 0,
    y: 0,
    w: 1024,
    h: 256,
};
pub const BODY: Region = Region {
    x: 0,
    y: 320,
    w: 256,
    h: 512,
};
/// Two arms side by side: the left (no staff), the right (holding the staff).
pub const ARM: Region = Region {
    x: 256,
    y: 320,
    w: 256,
    h: 512,
};
pub const LEG: Region = Region {
    x: 512,
    y: 320,
    w: 128,
    h: 256,
};
pub const FIELD: Region = Region {
    x: 640,
    y: 320,
    w: 256,
    h: 256,
};
pub const GLORYR: Region = Region {
    x: 1152,
    y: 320,
    w: 512,
    h: 512,
};
/// The scene lantern's mat: a glass over the whole screen, black but for a brushed oval window.
pub const MAT: Region = Region {
    x: 1664,
    y: 320,
    w: 256,
    h: 512,
};

/// The sky glass spans this many degrees of azimuth either side, and of elevation above and below.
pub const SKY_AZ: f32 = 40.0;
pub const SKY_EL: f32 = 26.0;
/// The rock glass spans this many metres of ridge either side, and the screen from this fraction of
/// its height to the bottom.
pub const ROCK_M: f32 = 9.5;
pub const ROCK_TOP: f32 = 0.6;

/// The walker's lever slide, in walker heights (feet at 0, hat's top at 1, x right as seen from behind).
pub const SHOULDER: [f32; 2] = [0.094, 0.775];
pub const HIP: [f32; 2] = [0.04, 0.47];
/// The pieces' glasses: body x in ±0.25, y 0..1; an arm x in ±0.125, y from 0.05 down to -0.95 (the
/// shoulder at 0); a leg x in ±0.125, y 0 down to -0.5 (the hip at 0).
pub const ARM_Y: [f32; 2] = [0.05, -0.95];
pub const LEG_Y: [f32; 2] = [0.0, -0.5];

/// Every slide is painted about this many texels at a time (a few milliseconds on a phone).
pub const SLICE_PX: usize = 16_384;

pub fn jobs() -> Vec<(Region, u8)> {
    vec![
        (SKY, 0),
        (ROCK, 1),
        (BODY, 2),
        (ARM, 3),
        (LEG, 4),
        (FIELD, 5),
        (GLORYR, 6),
        (MAT, 7),
    ]
}

/// Paints `rows` of slide `which` into the atlas.
pub fn paint(atlas: &mut Atlas, r: Region, which: u8, rows: std::ops::Range<usize>) {
    let f: &dyn Fn(f32, f32) -> [f32; 4] = match which {
        0 => &sky,
        1 => &rock,
        2 => &body,
        3 => &arm,
        4 => &leg,
        5 => &field,
        6 => &glory,
        _ => &mat,
    };
    atlas.paint_rows(r, rows, f);
}

/// The far side of the summit at sunset: looking east, away from the sun. Overhead the evening's blue;
/// low down the rose band of the antitwilight arch (the Belt of Venus), and under it the Earth's own
/// shadow, grey-blue, on the horizon; below, the sea of cloud's far reach, the Harz's last hilltops
/// standing out of it, dark with spruce.
fn sky(u: f32, v: f32) -> [f32; 4] {
    let az = (u * 2.0 - 1.0) * SKY_AZ;
    let el = (1.0 - v * 2.0) * SKY_EL;
    let (x, y) = (u * 2048.0, v * 640.0);
    // high up the glass is all opaque ground (see the brushed black below): nothing to paint
    if el > 11.6 {
        return [0.0; 4];
    }
    let mut p = Plate::clear();
    // below the far cloud's top the sky is never seen: black glass there
    if el < -1.3 {
        p.black(1.0);
    } else {
        dusk(&mut p, az, el, x, y);
    }
    // the cloud sea's far reach and the valley under it, all below the horizon
    if el < 0.2 {
        cloud_sea(&mut p, az, el, x, y);
    }
    if el > -1.9 && el < 1.6 {
        hills(&mut p, az, el, x, y);
    }
    p.rgba()
}

/// The evening sky over the far side: blue overhead, the antitwilight arch, the Earth's shadow, and
/// above them the glass's opaque ground.
fn dusk(p: &mut Plate, az: f32, el: f32, x: f32, y: f32) {
    let streak = bristles(x, y, 0.03, 6.0, 11) * 0.1;
    // the sky's glazes, laid in long horizontal strokes
    let blue = 0.5 + smooth(5.0, 14.0, el) * 0.6 + smooth(10.0, 20.0, el) * 0.7;
    p.glaze(PRUSSIAN, blue * (1.0 + streak));
    p.glaze(BISTRE, 0.35 + smooth(8.0, 20.0, el) * 0.4);
    p.glaze(INDIGO, smooth(12.0, 20.0, el) * 1.4);
    // the antitwilight arch, rose, laid over the blue a little above the horizon
    let belt = smooth(1.6, 4.0, el) * (1.0 - smooth(6.5, 11.0, el));
    p.glaze(MADDER, belt * (0.5 + streak * 0.6));
    p.glaze(GAMBOGE, belt * 0.15);
    // under it the Earth's shadow, a dull grey-blue
    let shadow = smooth(-0.3, 0.6, el) * (1.0 - smooth(1.4, 3.0, el));
    p.glaze(INDIGO, shadow * 0.7);
    p.glaze(BISTRE, shadow * 0.5);
    // the sky is dim beside the sunlit cloud: a thin black over all of it
    p.black(0.5);
    // above the dusk band the glass is the opaque ground, laid with a brush: only the picture shows
    let ground = 5.0
        + (noise(az * 0.12, 0.5, 19) - 0.5) * 4.0
        + (noise(az * 0.6, el * 0.3, 20) - 0.5) * 2.5
        + bristles(x, y, 0.05, 3.0, 21) * 1.2;
    p.black(smooth(ground - 4.0, ground + 2.0, el));
}

/// The cloud sea's far reach and, below its ragged near edge, the valley.
fn cloud_sea(p: &mut Plate, az: f32, el: f32, x: f32, y: f32) {
    // catching the last light: pale, painted thin; its top is not a ruled line but low billows along
    // the horizon, lit on their tops
    let edge =
        -0.35 + (noise(az * 0.35, 4.0, 15) - 0.5) * 0.6 + (noise(az * 1.3, 5.0, 16) - 0.5) * 0.2;
    p.black(smooth(edge, edge - 0.5, el));
    // and its near edge, where it falls away into the valley, is ragged too
    let lo = -4.8 + (noise(az * 0.4, 7.0, 18) - 0.5) * 2.0 + (noise(az * 1.7, 8.0, 22) - 0.5) * 0.6;
    let far = smooth(edge, edge - 0.35, el) * smooth(lo - 0.9, lo + 0.4, el);
    if far > 0.0 {
        let ripple =
            (noise(az * 1.6, el * 4.0, 15) - 0.5) * 0.6 + bristles(x, y, 0.0, 3.0, 17) * 0.15;
        let crown = smooth(edge - 0.9, edge - 0.1, el);
        let mut c = Plate::clear();
        c.glaze(GAMBOGE, 0.3 + ripple * 0.3 - crown * 0.1)
            .glaze(MADDER, 0.32 + ripple * 0.2)
            .glaze(INDIGO, 0.1 - ripple * 0.1 + smooth(-1.0, -4.0, el) * 0.3);
        c.black(0.38 - crown * 0.08 + 0.35 * smooth(-1.0, -4.5, el));
        for k in 0..3 {
            p.t[k] = p.t[k] * (1.0 - far) + c.t[k] * far;
        }
    }
    // the valley below the cloud, seen only when the cloud is gone: spruce-dark slopes falling away,
    // a few windows lit down in the dusk
    let valley = smooth(lo + 0.6, lo - 0.6, el);
    if valley > 0.0 {
        let mut d = Plate::clear();
        let trees = (noise(az * 9.0, el * 6.0, 81) - 0.5) * 0.8
            + (noise(az * 2.0, el * 1.5, 83) - 0.5) * 0.8;
        d.glaze(INDIGO, 2.2 + trees)
            .glaze(VERDIGRIS, 0.9)
            .glaze(BISTRE, 1.2 + trees * 0.5);
        d.black(0.75 + 0.2 * smooth(-5.0, -16.0, el));
        let (cx, cy) = ((az * 2.0).floor(), (el * 2.0).floor());
        let h = hash(cx as i32, cy as i32, 85);
        if h > 0.985 && el < -7.0 && el > -15.0 {
            let fx = az * 2.0 - cx - 0.5;
            let fy = el * 2.0 - cy - 0.5;
            let lamp = smooth(0.12, 0.03, (fx * fx + fy * fy).sqrt());
            for k in 0..3 {
                d.t[k] += GAMBOGE[k] * lamp * 0.6;
            }
        }
        for k in 0..3 {
            p.t[k] = p.t[k] * (1.0 - valley) + d.t[k] * valley;
        }
    }
}

/// The Harz's last tops standing out of the cloud.
fn hills(p: &mut Plate, az: f32, el: f32, x: f32, y: f32) {
    // the hilltops: low humps above the cloud, spruce along their crests
    let mut hill = -9.0f32;
    // the Harz's tops are long and rounded, not peaks: low swells, the highest barely a degree up
    for (c, w, h) in [
        (-30.0, 9.0, 0.5),
        (-14.0, 11.0, 1.0),
        (2.0, 6.0, 0.3),
        (16.0, 10.0, 0.8),
        (32.0, 8.0, 0.45),
    ] {
        let d = (az - c) / w;
        if d.abs() < 1.0 {
            let lumpy = 1.0 + (noise(az * 0.7, c, 3) - 0.5) * 0.3;
            hill = hill.max(-1.6 + (h + 0.9) * lumpy * (1.0 - d * d).sqrt());
        }
    }
    let teeth =
        (noise(az * 4.0, 0.0, 5) - 0.4).max(0.0) * 0.35 + (noise(az * 11.0, 1.0, 6) - 0.5) * 0.08;
    let crest = hill + teeth * smooth(-2.0, -1.5, hill);
    // the hills sink into the valley's dark below the cloud's far surface
    let in_hill = inside(el - crest, 0.12) * (1.0 - smooth(-1.0, -1.9, el));
    let lit = smooth(0.35, 0.0, crest - el) * 0.6;
    let mut h = Plate::clear();
    h.glaze(INDIGO, 2.2 - lit + bristles(x, y, 1.4, 2.0, 7) * 0.3);
    h.glaze(BISTRE, 1.4);
    h.glaze(VERDIGRIS, 0.6);
    h.glaze(GAMBOGE, lit * 0.6);
    h.black(smooth(-2.2, -3.4, el));
    for c in 0..3 {
        p.t[c] = p.t[c] * (1.0 - in_hill) + h.t[c] * in_hill;
    }
}

/// The ridge-top at `x` m along it (screen fraction of the height): woolsack granite, rounded blocks.
pub fn rock_top(x: f32) -> f32 {
    crate::stage::ground(x) - 0.006
}

/// One woolsack block of the ridge: its middle and half sizes (metres along, metres down the screen).
struct Blob {
    bx: f32,
    rx: f32,
    ry: f32,
    cy: f32,
    k: i32,
}

/// The blocks, three rows of them, nearer ones bigger, laid once (a pixel then looks only at its own).
fn rock_blobs() -> &'static [Vec<Blob>; 3] {
    static BLOBS: std::sync::OnceLock<[Vec<Blob>; 3]> = std::sync::OnceLock::new();
    BLOBS.get_or_init(|| {
        std::array::from_fn(|row| {
            let (rx0, ry0, drop) = [(0.42, 0.17, 0.0), (0.8, 0.3, 0.42), (1.4, 0.5, 1.2)][row];
            let mut out = Vec::new();
            let mut k = 0i32;
            let mut bx = -ROCK_M - 1.5 + hash(row as i32, 9, 5) * 0.6;
            while bx < ROCK_M + 1.5 {
                let h = |n: i32| hash(k * 7 + row as i32, n, 3);
                let rx = rx0 * (0.75 + 0.5 * h(1));
                let ry = ry0 * (0.75 + 0.45 * h(2));
                let cy = rock_top(bx) * 8.7 + drop + ry * 0.92 + 0.06 * h(3);
                out.push(Blob { bx, rx, ry, cy, k });
                bx += rx * (1.45 + 0.5 * h(4));
                k += 1;
            }
            out
        })
    })
}

/// The summit's granite in the near ground: rounded blocks (the Brocken granite's woolsack weathering)
/// in rows, nearer ones bigger, each glazed thin where the low sun behind the onlooker falls full on it and
/// thick toward its turned edges; bilberry and dwarf spruce between.
fn rock(u: f32, v: f32) -> [f32; 4] {
    let xm = (u * 2.0 - 1.0) * ROCK_M;
    let fy = ROCK_TOP + v * (1.0 - ROCK_TOP);
    let (x, y) = (u * 2048.0, v * 512.0);
    // metres down the screen (a screen fraction is about 8.7 m of ground at the walker)
    let ym = fy * 8.7;
    let mut best: Option<([f32; 2], f32, f32)> = None;
    for (row, blobs) in rock_blobs().iter().enumerate() {
        for b in blobs {
            if (xm - b.bx).abs() > b.rx * 1.4 || (ym - b.cy).abs() > b.ry * 1.4 {
                continue;
            }
            let q = [(xm - b.bx) / b.rx, (ym - b.cy) / b.ry];
            let ang = q[1].atan2(q[0]);
            let lump = 1.0 + (noise(ang * 1.3 + b.k as f32, row as f32, 23) - 0.5) * 0.35;
            let r = (q[0] * q[0] + q[1] * q[1]).sqrt() / lump;
            // a woolsack: rounder on top, flattened where it sits
            let r = if q[1] > 0.0 { r.max(q[1] * 1.15) } else { r };
            if r < 1.0 + 0.02 / b.ry {
                best = Some((q, r, row as f32));
            }
        }
    }
    let ground = smooth(rock_top(xm) + 0.004, rock_top(xm) + 0.012, fy);
    let mut p = Plate::clear();
    let Some((q, r, row)) = best else {
        let tree = spruce(xm, fy);
        let ground_t = ground * (1.0 - tree);
        // between the blocks: peat and bilberry, dark
        p.glaze(BISTRE, 2.6 * ground_t + 1.5 * tree)
            .glaze(VERDIGRIS, 1.2 * ground_t)
            .glaze(INDIGO, 1.2 + tree);
        p.black(0.35 + 0.4 * smooth(0.0, 0.15, fy - rock_top(xm)));
        p.black(smooth(0.8, 0.95, fy) * 0.9);
        let a = ground.max(tree);
        for c in 0..3 {
            p.t[c] *= a;
        }
        p.mass(a);
        return p.rgba();
    };
    let edge = inside(r - 1.0, 0.1);
    // the light falls on the block from the onlooker's side, a little from above: full on its face,
    // most on its upper shoulder
    let face = (1.0 - r * r).max(0.0).sqrt();
    let shoulder = smooth(0.2, -0.6, q[1]) * face;
    let light = (0.45 * face + 0.55 * shoulder).clamp(0.0, 1.0);
    let grain = bristles(x, y, 0.3 + q[0] * 0.6, 1.8, 13 + row as u32) * 0.3
        + (noise(x * 0.09, y * 0.09, 17) - 0.5) * 0.5;
    let thick = 0.6 + (1.0 - light) * 2.2 + grain + row * 0.4;
    p.glaze(INDIGO, thick * 0.55);
    p.glaze(SIENNA, thick * 0.12 + 0.1);
    p.glaze(BISTRE, thick * 0.45);
    p.glaze(MADDER, 0.1);
    // lichen in pale patches, the sunlit top scraped thin with a breath of gamboge
    let lichen = (noise(x * 0.04, y * 0.06, 29) - 0.66).max(0.0) * 3.0 * light;
    p.glaze(VERDIGRIS, lichen * 0.5);
    for c in 0..3 {
        p.t[c] += (GAMBOGE[c] * 0.92 - p.t[c]) * shoulder * shoulder * 0.45;
    }
    // the cracks of the joints, and the dark where blocks meet
    if (noise(x * 0.03, y * 0.08, 21) - 0.5).abs() < 0.02 {
        p.black(0.75);
    }
    p.black(smooth(0.7, 1.02, r) * 0.6);
    p.black(row * 0.3);
    // the opaque ground: the near rocks sink into the hall's black
    p.black(smooth(0.8, 0.95, fy) * 0.9);
    let a = edge.max(ground);
    for c in 0..3 {
        p.t[c] *= edge + (1.0 - edge) * 0.08 * ground;
    }
    p.mass(a);
    p.rgba()
}

/// Dwarf spruce on the ridge-top (coverage 0..1): narrow dark cones, ragged, at a few places.
fn spruce(xm: f32, fy: f32) -> f32 {
    let mut m = 0.0f32;
    for (k, x0) in [-7.6f32, -5.9, -3.3, 2.6, 4.4, 6.9, 8.6].iter().enumerate() {
        let h = 0.05 + 0.06 * hash(k as i32, 5, 9);
        let base = rock_top(*x0) + 0.01;
        let rel = (base - fy) / h;
        if !(0.0..=1.0).contains(&rel) {
            continue;
        }
        let half = (1.0 - rel) * h * 2.2 * (0.8 + 0.5 * noise(fy * 900.0, *x0, 17));
        let ragged = half * (0.7 + 0.6 * noise(fy * 260.0, *x0 * 3.0, 19));
        m = m.max(inside((xm - x0).abs() - ragged, 0.03));
    }
    m
}

/// The walker's body glass: hat, head with its queue, the greatcoat; the arms and legs are glasses of
/// their own. Seen from behind, lit flat by the low sun behind the onlooker.
fn body(u: f32, v: f32) -> [f32; 4] {
    let q = [(u * 2.0 - 1.0) * 0.25, 1.0 - v];
    let (x, y) = (u * 256.0, v * 512.0);
    let mut p = Plate::clear();
    p.black(1.0);
    // the coat, drawn freehand: rounded shoulders, skirts flaring to a hem that dips behind, the
    // brush's edge never quite straight
    let wob = (noise(x * 0.09, y * 0.05, 44) - 0.5) * 0.008;
    let drop = ((0.8 - q[1]) / 0.55).clamp(0.0, 1.0);
    let half = 0.072 + 0.06 * drop * drop.sqrt();
    let hem = 0.215 + 0.022 * (q[0] / half.max(1e-3)).powi(2);
    let skirts = inside(q[0].abs() - half + wob, 0.006)
        * inside(hem - q[1] + wob, 0.006)
        * inside(q[1] - 0.8, 0.01);
    let shoulders = inside(
        capsule(q, [-0.052, 0.778], [0.052, 0.778], 0.036) + wob,
        0.006,
    );
    let coat = skirts.max(shoulders);
    let hat_brim = inside(blob(q, [0.0, 0.925], [0.088, 0.016]), 0.005);
    let hat_crown = inside(rbox(q, [0.0, 0.962], [0.052, 0.038], 0.02), 0.005);
    let head = inside(blob(q, [0.0, 0.885], [0.047, 0.052]), 0.005);
    let queue = inside(capsule(q, [0.0, 0.86], [0.0, 0.8], 0.011), 0.004);
    let collar = inside(blob(q, [0.0, 0.835], [0.07, 0.03]), 0.005);
    let a = coat
        .max(hat_brim)
        .max(hat_crown)
        .max(head)
        .max(queue)
        .max(collar);
    if a <= 0.0 {
        return p.rgba();
    }
    let mut g = Plate::clear();
    let streak = bristles(x, y, 1.57, 1.1, 41) * 0.55 + (noise(x * 0.05, y * 0.02, 42) - 0.5) * 0.5;
    // the greatcoat: copper green over bistre, thin where the light falls full, thick at its turned edges
    let edge = smooth(0.4, 1.0, q[0].abs() / half.max(1e-3));
    let fold = (((q[0] * 70.0 + q[1] * 6.0).sin() * 0.5 + 0.5).powi(6)) * smooth(0.55, 0.3, q[1]);
    let vent = smooth(0.006, 0.0, q[0].abs()) * smooth(0.45, 0.4, q[1]);
    // the low sun behind the onlooker lights his back best at the shoulders; the skirts fall into shade
    let shade = smooth(0.78, 0.25, q[1]) + smooth(-0.6, 0.9, q[0] / half.max(1e-3)) * 0.6;
    let coat_t = 0.8 + edge * 2.0 + fold * 1.2 + vent * 2.0 + streak + shade * 0.9;
    g.glaze(VERDIGRIS, coat_t * coat * 0.8);
    g.glaze(BISTRE, (1.3 + edge + shade * 0.5) * coat);
    g.glaze(INDIGO, (0.45 + edge * 0.7 + shade * 0.4) * coat);
    // a lighter collar turned up, the hair and its queue tied with a dark ribbon, the hat
    g.glaze(VERDIGRIS, collar * 1.2)
        .glaze(BISTRE, collar * 1.8)
        .glaze(INDIGO, collar * 0.8);
    let hair = head.max(queue) * (1.0 - hat_brim);
    g.glaze(BISTRE, hair * (2.6 + streak))
        .glaze(INDIGO, hair * 0.9);
    g.black(hair * 0.5);
    let hat = hat_brim.max(hat_crown);
    let band = inside((q[1] - 0.935).abs() - 0.006, 0.003) * hat_crown;
    g.glaze(INDIGO, hat * (2.8 + streak))
        .glaze(BISTRE, hat * 2.0);
    g.black(band * 0.6);
    let lit_rim = smooth(0.9, 0.96, q[1]) * hat_crown;
    for c in 0..3 {
        g.t[c] += (GAMBOGE[c] * 0.08 - g.t[c]) * lit_rim * 0.2;
    }
    g.mass(a);
    for c in 0..3 {
        g.t[c] *= a;
    }
    g.rgba()
}

/// The arms, each on its own glass, hanging from the shoulder at (0, 0): the sleeve and the hand; the
/// right arm (the glass's right half) holds the walking staff.
fn arm(u: f32, v: f32) -> [f32; 4] {
    let right = u >= 0.5;
    let uu = if right { u * 2.0 - 1.0 } else { u * 2.0 };
    let q = [
        (uu * 2.0 - 1.0) * 0.125,
        ARM_Y[0] + (ARM_Y[1] - ARM_Y[0]) * v,
    ];
    let (x, y) = (u * 256.0, v * 512.0);
    let wob = (noise(x * 0.1, y * 0.06, 45) - 0.5) * 0.007;
    let sleeve = inside(
        capsule(
            q,
            [0.0, -0.01],
            [0.006, -0.33],
            0.03 - 0.008 * smooth(0.0, -0.33, q[1]),
        ) + wob,
        0.004,
    );
    let hand = inside(blob(q, [0.008, -0.36], [0.018, 0.026]), 0.004);
    let staff = if right {
        inside(capsule(q, [0.018, -0.25], [0.03, -0.86], 0.0085), 0.003)
    } else {
        0.0
    };
    let a = sleeve.max(hand).max(staff);
    let mut g = Plate::clear();
    if a <= 0.0 {
        g.black(1.0);
        return g.rgba();
    }
    let streak = bristles(x, y, 1.57, 1.0, 43) * 0.5;
    let edge = smooth(0.012, 0.036, q[0].abs());
    g.glaze(VERDIGRIS, sleeve * (1.1 + edge * 1.6 + streak) * 0.8);
    g.glaze(BISTRE, sleeve * (1.7 + edge));
    g.glaze(INDIGO, sleeve * (0.35 + edge * 0.6));
    let cuff = inside((q[1] + 0.325).abs() - 0.012, 0.004) * sleeve;
    g.glaze(BISTRE, cuff * 0.8);
    // gloved: dark leather
    g.glaze(BISTRE, hand * (1.0 - sleeve) * 3.0)
        .glaze(INDIGO, hand * (1.0 - sleeve) * 0.6);
    let wood = staff * (1.0 - hand) * (1.0 - sleeve);
    g.glaze(BISTRE, wood * (2.4 + streak))
        .glaze(SIENNA, wood * 0.6)
        .glaze(INDIGO, wood * 0.4);
    g.mass(a);
    for c in 0..3 {
        g.t[c] *= a;
    }
    g.rgba()
}

/// A leg on its own glass, from the hip at (0, 0): buff breeches, then the boot.
fn leg(u: f32, v: f32) -> [f32; 4] {
    let q = [
        (u * 2.0 - 1.0) * 0.125,
        LEG_Y[0] + (LEG_Y[1] - LEG_Y[0]) * v,
    ];
    let (x, y) = (u * 128.0, v * 256.0);
    let thigh = inside(
        capsule(
            q,
            [0.0, -0.02],
            [0.004, -0.24],
            0.034 - 0.01 * smooth(0.0, -0.24, q[1]),
        ),
        0.004,
    );
    let boot = inside(capsule(q, [0.004, -0.22], [0.0, -0.44], 0.026), 0.004);
    let foot = inside(blob(q, [0.0, -0.455], [0.04, 0.02]), 0.004);
    let b = boot.max(foot);
    let a = thigh.max(b);
    let mut g = Plate::clear();
    if a <= 0.0 {
        g.black(1.0);
        return g.rgba();
    }
    let streak = bristles(x, y, 1.57, 1.4, 47) * 0.3;
    g.glaze(GAMBOGE, thigh * 0.6)
        .glaze(SIENNA, thigh * (0.6 + streak))
        .glaze(BISTRE, thigh * (1.2 + streak))
        .glaze(INDIGO, thigh * 0.4);
    g.glaze(BISTRE, b * (2.4 + streak)).glaze(INDIGO, b * 0.8);
    g.mass(a);
    for c in 0..3 {
        g.t[c] *= a;
    }
    g.rgba()
}

/// The fantascope's field: clear glass, warmed with a breath of gamboge laid in round strokes, to an
/// opaque edge (the lantern's beam), black beyond.
fn field(u: f32, v: f32) -> [f32; 4] {
    let q = [u * 2.0 - 1.0, v * 2.0 - 1.0];
    let r = (q[0] * q[0] + q[1] * q[1]).sqrt();
    let (x, y) = (u * 512.0, v * 512.0);
    let ang = q[1].atan2(q[0]) + 1.57;
    let mut p = Plate::clear();
    p.glaze(GAMBOGE, 0.14 + bristles(x, y, ang, 3.0, 51) * 0.06);
    p.glaze(MADDER, 0.06);
    // the beam's edge: the condenser's light falling away, then the lantern's black
    p.black(smooth(0.35, 0.99, r) * 0.85 + smooth(0.9, 0.99, r) * 0.15);
    p.mass(1.0 - smooth(0.9, 0.99, r));
    p.rgba()
}

/// The glory slide: rings painted from Mie theory's colours for droplets of R0 µm (`glory_table.rs`),
/// the excess over plain cloud only, laid round in circular strokes; black beyond ANGLE_MAX degrees.
fn glory(u: f32, v: f32) -> [f32; 4] {
    let q = [u * 2.0 - 1.0, v * 2.0 - 1.0];
    let r = (q[0] * q[0] + q[1] * q[1]).sqrt();
    let (x, y) = (u * 512.0, v * 512.0);
    let ang = q[1].atan2(q[0]) + 1.57;
    // a hand's wobble in each ring's radius
    let wob = 1.0 + (noise(ang * 3.0, r * 6.0, 61) - 0.5) * 0.02;
    let deg = r * wob * ANGLE_MAX;
    let fi = (deg / ANGLE_MAX * (N - 1) as f32).clamp(0.0, (N - 1) as f32);
    let (i0, f) = (fi.floor() as usize, fi.fract());
    let i1 = (i0 + 1).min(N - 1);
    let streak = 1.0 + bristles(x, y, ang, 2.0, 63) * 0.12;
    let mut p = Plate::clear();
    for c in 0..3 {
        let g = GLORY[1][i0][c] + (GLORY[1][i1][c] - GLORY[1][i0][c]) * f;
        p.t[c] = ((g - 1.0) * 0.16 * streak).clamp(0.0, 1.0);
    }
    p.black(smooth(0.9, 1.0, r));
    p.mass(1.0);
    p.rgba()
}

/// The mat over the scene: lamp black laid round an oval window with a broad soft brush, so the
/// summit floats in the dark as Robertson's figures did ("the grounds entirely opaque").
fn mat(u: f32, v: f32) -> [f32; 4] {
    let (x, y) = (u * 256.0, v * 512.0);
    let q = [(u - 0.5) / 0.56, (v - 0.47) / 0.53];
    let a = q[1].atan2(q[0]);
    let r = (q[0] * q[0] + q[1] * q[1]).sqrt() * (1.0 + (noise(a * 2.0, 0.0, 71) - 0.5) * 0.12);
    let mut p = Plate::clear();
    p.black(smooth(
        0.7,
        1.0,
        r + bristles(x, y, a + 1.57, 3.0, 73) * 0.012,
    ));
    p.mass(1.0);
    p.rgba()
}
