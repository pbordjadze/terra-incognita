//! The instruments, each upright for its player at its edge of the pane, and its musician on the far side
//! facing them. Marks are laid in the glass painter's order (`scene.rs`, `pane.rs`).

use crate::pane::Brush;
use crate::scene::{
    answer, beater, musician, reach, shoulders, smudge, sorot, stepped_disc, Look, Piece, BRONZE,
    GOLD, INK, RED, WHITE, WOOD,
};

/// A key of the saron: a bronze bar seen from above, its two pins, struck lighter.
fn key(b: &mut Brush, x: f32, y: f32, w: f32, h: f32, p: &Piece, col: [f32; 3]) {
    let lift = if p.struck() > 0.3 { 0 } else { 1 };
    // the pins (laid first: they're on top of the bar)
    b.paint(INK);
    b.disc([x + w * 0.5, y + h * 0.14], w * 0.08);
    b.disc([x + w * 0.5, y + h * 0.86], w * 0.08);
    b.paint(GOLD[0]);
    b.disc([x + w * 0.5, y + h * 0.14], w * 0.13);
    b.disc([x + w * 0.5, y + h * 0.86], w * 0.13);
    // a key still ringing: short strokes of gold either side, fading as it dies away
    if !p.dead && p.since < 2.4 {
        let u = 1.0 - p.since / 2.4;
        b.paint(GOLD[0]);
        for side in [-1.0f32, 1.0] {
            let cx = x + w * 0.5 + side * w * 0.72;
            b.line(
                [cx, y + h * 0.35],
                [cx + side * w * 0.1, y + h * 0.65],
                1.2 + 1.8 * u,
            );
        }
    }
    // a dead stroke leaves its smudge a moment
    smudge(b, [x + w * 0.5, y + h * 0.5], w * 0.62, p, col);
    // outline, then the gradation's steps from the middle out (the bar's camber)
    b.paint(INK);
    b.frame_rect(x, y, w, h, 1.6);
    let steps = [BRONZE[0], BRONZE[1], BRONZE[2]];
    for (i, _) in steps.iter().enumerate() {
        b.paint(steps[(i + lift).min(2)]);
        let inset = w * 0.28 * (1.0 - (i + 1) as f32 / 3.0);
        b.rect(x + inset, y, w - inset * 2.0, h);
    }
}

/// Where a musician's beater goes, whoever plays the seat: to the piece just struck (for a fifth of a
/// second, down on it: the stroke seen), else to the one to come, raised as it nears. Its index among
/// `pieces`, and how raised (0 down, 1 up).
fn aim(pieces: &[&Piece]) -> (usize, f32) {
    let mut hit: Option<(usize, f32)> = None;
    for (i, p) in pieces.iter().enumerate() {
        if p.since < 0.2 && hit.is_none_or(|(_, s)| p.since < s) {
            hit = Some((i, p.since));
        }
    }
    if let Some((i, _)) = hit {
        return (i, 0.0);
    }
    let mut next = (0, 0.0);
    for (i, p) in pieces.iter().enumerate() {
        if p.lit > next.1 {
            next = (i, p.lit);
        }
    }
    next
}

/// The saron: seven keys over its carved trough, the mallet over the key it strikes.
pub fn saron(b: &mut Brush, size: [f32; 2], keys: &[Piece; 7], mallet: (usize, f32), look: &Look) {
    let [w, d] = size;
    let left = w * 0.08;
    let span = w * 0.84;
    let kw = span / 7.0;
    let top = d * 0.86;
    // the mallet: its head and handle, raised before a stroke, down on the key just struck
    let (mk, lift) = match aim(&keys.each_ref()) {
        (k, _) if keys[k].since < 0.2 => (k, 0.0),
        _ => mallet,
    };
    let mx = left + kw * (mk as f32 + 0.5);
    let my = d * 0.5 + lift * d * 0.16;
    let head = [mx, my + d * 0.03];
    b.paint(WOOD[0]);
    b.ellipse(head, kw * 0.3, d * 0.038, 0.25);
    b.paint(INK);
    b.ellipse(head, kw * 0.36, d * 0.052, 0.25);
    let grip = [mx + kw * 0.9, my + d * 0.3];
    b.paint(WOOD[1]);
    b.line([mx + kw * 0.2, my], grip, 3.2);
    b.paint(INK);
    b.line([mx + kw * 0.2, my], grip, 5.6);
    // the keys, lower notes longer
    for (i, p) in keys.iter().enumerate() {
        let len = d * (0.42 - 0.025 * i as f32);
        let x = left + kw * i as f32 + kw * 0.08;
        let y = top - len - (d * 0.42 - len) * 0.5;
        let c = [x + kw * 0.42, y + len * 0.5];
        key(b, x, y, kw * 0.84, len, p, look.ink());
        // a dead stroke shows on the key as its smudge alone: rays round a long key would lie over its neighbours
        if !p.dead {
            answer(b, c, len * 0.55, p, 0.0, look.ink());
        }
        sorot(b, c, kw * 0.55, p.lit, i as f32, look.ink());
    }
    trough(b, left - w * 0.03, d * 0.12, span + w * 0.06, d * 0.3);
    let s = d * 0.52;
    let base = [w * 0.5, d * 0.97];
    // the left hand damps the key struck before, the right holds the mallet (the player's own strokes too)
    let damp = left + kw * ((mk as f32 - 0.5).max(0.5));
    let hands = [[damp, top - d * 0.02], grip];
    musician(b, base, s, hands, look);
}

/// A carved trough or frame (rancakan): vermilion, gold carving in a band, outlined.
fn trough(b: &mut Brush, x: f32, y: f32, w: f32, h: f32) {
    // the carving: gold curls along the band (circles in steps), laid before the red behind them
    let n = ((w / h) * 2.2) as usize;
    for k in 0..n {
        let cx = x + w * (k as f32 + 0.5) / n as f32;
        let cy = y + h * 0.52;
        b.paint(INK);
        b.ring([cx, cy], h * 0.2, 1.4);
        b.paint(GOLD[0]);
        b.disc([cx - h * 0.05, cy + h * 0.05], h * 0.07);
        b.paint(GOLD[2]);
        b.disc([cx, cy], h * 0.2);
    }
    b.paint(INK);
    b.frame_rect(x, y, w, h, 2.0);
    b.line([x, y + h * 0.18], [x + w, y + h * 0.18], 1.4);
    b.line([x, y + h * 0.86], [x + w, y + h * 0.86], 1.4);
    b.paint(GOLD[1]);
    b.rect(x, y + h * 0.86, w, h * 0.14);
    b.paint(RED[0]);
    b.rect(x, y + h * 0.55, w, h * 0.31);
    b.paint(RED[1]);
    b.rect(x, y + h * 0.18, w, h * 0.37);
    b.paint(RED[2]);
    b.rect(x, y, w, h * 0.18);
    // its feet
    b.paint(INK);
    b.rect(x + w * 0.04, y - h * 0.25, w * 0.06, h * 0.25);
    b.rect(x + w * 0.9, y - h * 0.25, w * 0.06, h * 0.25);
}

/// A bossed gong seen face on: its boss, its face in rings of steps, its rim.
pub fn gong_face(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, beat: f32, col: [f32; 3]) {
    // (beat 0: the halves in tune, no ombak)
    let lift = if p.struck() > 0.3 { 0 } else { 1 };
    // the boss, its highlight first
    b.paint(WHITE);
    b.disc([c[0] - r * 0.07, c[1] + r * 0.07], r * 0.05);
    b.paint(INK);
    b.outline(c, r * 0.22, r * 0.22, 1.8);
    stepped_disc(b, c, r * 0.22, &BRONZE[..3], lift);
    smudge(b, c, r * 0.5, p, col);
    // the face, a ring of a lighter step, and the rim
    b.paint(INK);
    b.ring(c, r * 0.62, 1.2);
    b.outline(c, r, r, 2.2);
    b.paint(GOLD[0]);
    b.ring(c, r * 0.9, r * 0.04);
    let face = [BRONZE[1 + lift.min(1)], BRONZE[2], BRONZE[3]];
    for (i, col) in face.iter().enumerate() {
        b.paint(*col);
        b.disc(c, r * (0.62 + 0.19 * i as f32));
    }
    answer(b, c, r, p, beat, col);
}

/// The gong frame (gayor): the gong ageng in the middle, two kempul either side, hung by cords from a
/// carved crossbar on two posts.
pub fn gongs(
    b: &mut Brush,
    size: [f32; 2],
    gong: &Piece,
    kempul: &[Piece; 2],
    ombak: bool,
    look: &Look,
) {
    let on = if ombak { 1.0 } else { 0.0 };
    let [w, d] = size;
    let bar = d * 0.9;
    let gc = [w * 0.5, d * 0.47];
    let gr = d * 0.34;
    let kc = [[w * 0.2, d * 0.58], [w * 0.8, d * 0.58]];
    let kr = d * 0.15;
    // the cords
    b.paint(INK);
    for c in [gc, kc[0], kc[1]] {
        let r = if c == gc { gr } else { kr };
        b.line(
            [c[0] - r * 0.3, c[1] + r * 0.95],
            [c[0] - r * 0.15, bar],
            1.6,
        );
        b.line(
            [c[0] + r * 0.3, c[1] + r * 0.95],
            [c[0] + r * 0.15, bar],
            1.6,
        );
    }
    let ink = look.ink();
    gong_face(b, gc, gr, gong, 1.3 * on, ink);
    for (i, p) in kempul.iter().enumerate() {
        gong_face(b, kc[i], kr, p, 2.2 * on, ink);
    }
    sorot(b, gc, gr, gong.lit, 0.0, ink);
    for (i, p) in kempul.iter().enumerate() {
        sorot(b, kc[i], kr, p.lit, 0.4, ink);
    }
    // the crossbar with its curled ends, and the posts
    b.paint(INK);
    b.frame_rect(w * 0.04, bar - d * 0.03, w * 0.92, d * 0.075, 2.0);
    for x in [w * 0.04, w * 0.96] {
        b.ring([x, bar + d * 0.005], d * 0.06, 2.0);
    }
    b.paint(GOLD[1]);
    for x in [w * 0.04, w * 0.96] {
        b.disc([x, bar + d * 0.005], d * 0.06);
    }
    b.paint(GOLD[0]);
    b.rect(w * 0.04, bar + d * 0.02, w * 0.92, d * 0.025);
    b.paint(RED[1]);
    b.rect(w * 0.04, bar - d * 0.03, w * 0.92, d * 0.075);
    for x in [w * 0.06, w * 0.94] {
        b.paint(INK);
        b.frame_rect(x - w * 0.018, d * 0.05, w * 0.036, bar - d * 0.08, 1.8);
        b.paint(RED[2]);
        b.rect(x - w * 0.018, d * 0.05, w * 0.036, bar - d * 0.08);
    }
    let s = d * 0.42;
    let base = [w * 0.66, d * 1.02];
    // the padded beater pointed at whichever is next, raised as its moment comes, down on the one just
    // struck (the player's own strokes too); the arm short, so it stays on the musician's side of the bar
    let (k, lift) = aim(&[gong, &kempul[0], &kempul[1]]);
    let to = [gc, kc[0], kc[1]][k];
    let sh = shoulders(base, s);
    let hand = reach(sh[1], to, s * (0.42 - 0.14 * lift));
    beater(b, hand, to, s * 0.3);
    let hands = [[base[0] - s * 0.25, base[1] + s * 0.1], hand];
    musician(b, base, s, hands, look);
}

/// A kenong (or the kethuk): a kettle gong sitting on crossed cords in its box, its boss up.
fn kettle(b: &mut Brush, c: [f32; 2], r: f32, p: &Piece, beat: f32, col: [f32; 3]) {
    let lift = if p.struck() > 0.3 { 0 } else { 1 };
    // the boss on top, then the shoulder, then the body
    b.paint(WHITE);
    b.disc([c[0] - r * 0.12, c[1] + r * 0.62], r * 0.07);
    b.paint(INK);
    b.outline([c[0], c[1] + r * 0.55], r * 0.3, r * 0.2, 1.6);
    b.paint(BRONZE[lift]);
    b.ellipse([c[0], c[1] + r * 0.55], r * 0.3, r * 0.2, 0.0);
    smudge(b, [c[0], c[1] + r * 0.3], r * 0.5, p, col);
    b.paint(INK);
    b.outline([c[0], c[1] + r * 0.32], r * 0.95, r * 0.36, 2.0);
    b.paint(BRONZE[lift + 1]);
    b.ellipse([c[0], c[1] + r * 0.32], r * 0.95, r * 0.36, 0.0);
    b.paint(INK);
    b.outline(c, r, r * 0.55, 2.0);
    b.paint(BRONZE[2]);
    b.ellipse([c[0], c[1] - r * 0.12], r * 0.8, r * 0.36, 0.0);
    b.paint(BRONZE[3]);
    b.ellipse(c, r, r * 0.55, 0.0);
    answer(b, [c[0], c[1] + r * 0.2], r, p, beat, col);
}

/// The kenong's frame: five kenong in a row and the small kethuk at the end, in their carved box.
pub fn kenongs(
    b: &mut Brush,
    size: [f32; 2],
    kenong: &[Piece; 5],
    kethuk: &Piece,
    ombak: bool,
    look: &Look,
) {
    let beat = if ombak { 3.1 } else { 0.0 };
    let ink = look.ink();
    let [w, d] = size;
    let r = (w * 0.068).min(d * 0.2);
    let y = d * 0.4;
    for (i, p) in kenong.iter().enumerate() {
        let c = [w * (0.13 + 0.135 * i as f32), y];
        sorot(b, [c[0], c[1] + r * 0.3], r * 1.05, p.lit, i as f32, ink);
        kettle(b, c, r, p, beat, ink);
    }
    let kc = [w * 0.86, y - r * 0.25];
    sorot(b, [kc[0], kc[1] + r * 0.2], r * 0.72, kethuk.lit, 2.0, ink);
    kettle(b, kc, r * 0.62, kethuk, 0.0, ink);
    trough(b, w * 0.04, d * 0.06, w * 0.92, y - d * 0.09);
    let s = d * 0.4;
    let base = [w * 0.86, d * 0.5];
    // two short beaters: one at the kenong to come, one at the kethuk, raised as each comes and down on
    // the one just struck (the player's own strokes too)
    let (k, lit) = aim(&kenong.each_ref());
    let to = [w * (0.13 + 0.135 * k as f32), y + r * 0.6];
    let tk = [kc[0], kc[1] + r * 0.4];
    let sh = shoulders(base, s);
    let left = reach(sh[0], to, s * (0.42 - 0.14 * lit));
    let right = reach(sh[1], tk, s * (0.36 - 0.14 * aim(&[kethuk]).1));
    beater(b, left, to, s * 0.26);
    beater(b, right, tk, s * 0.2);
    let hands = [left, right];
    musician(b, base, s, hands, look);
}

/// The kendhang lying on its stand: the big head on the left, the small one on the right, its lacing.
pub fn kendhang(b: &mut Brush, size: [f32; 2], heads: &[Piece; 2], look: &Look) {
    let [w, d] = size;
    let y = d * 0.36;
    let (x0, x1) = (w * 0.2, w * 0.7);
    let (r0, r1) = (d * 0.24, d * 0.18);
    // the heads, face on (a little turned toward the player)
    for (i, (x, r)) in [(x0, r0), (x1, r1)].into_iter().enumerate() {
        let p = &heads[i];
        let lift = if p.struck() > 0.3 { 0 } else { 1 };
        sorot(b, [x, y], r * 1.05, p.lit, i as f32, look.ink());
        b.paint(INK);
        b.outline([x, y], r * 0.34, r, 2.0);
        smudge(b, [x, y], r * 0.42, p, look.ink());
        b.paint([WHITE, [0.92, 0.84, 0.66], [0.78, 0.68, 0.5]][lift]);
        b.ellipse([x, y], r * 0.2, r * 0.7, 0.0);
        b.paint([0.85, 0.75, 0.56]);
        b.ellipse([x, y], r * 0.34, r, 0.0);
        answer(b, [x, y], r, p, 0.0, look.ink());
    }
    // the lacing: Vs of hide from head to head
    b.paint(INK);
    let n = 7;
    for k in 0..n {
        let u = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
        b.line(
            [x0, y + u * r0 * 0.9],
            [(x0 + x1) * 0.5, y + u * (r0 + r1) * 0.42],
            1.3,
        );
        b.line(
            [x1, y + u * r1 * 0.9],
            [(x0 + x1) * 0.5, y + u * (r0 + r1) * 0.42],
            1.3,
        );
    }
    b.paint(WHITE);
    for k in 0..n {
        let u = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
        b.line(
            [x0, y + u * r0 * 0.9],
            [(x0 + x1) * 0.5, y + u * (r0 + r1) * 0.42],
            2.8,
        );
    }
    // the barrel: wider toward the big head, in steps of wood
    let body = |b: &mut Brush, s: f32| {
        b.poly(&[
            [x0, y - r0 * s],
            [(x0 + x1) * 0.45, y - (r0 * 1.12) * s],
            [x1, y - r1 * s],
            [x1, y + r1 * s],
            [(x0 + x1) * 0.45, y + (r0 * 1.12) * s],
            [x0, y + r0 * s],
        ]);
    };
    for (i, s) in [0.45, 0.78, 1.0].iter().enumerate() {
        b.paint(WOOD[i]);
        body(b, *s);
    }
    b.paint(INK);
    body(b, 1.06);
    let kx = w * 0.87;
    drum_stand(b, size, (x0, x1), y);
    let s = d * 0.4;
    let base = [w * 0.9, d * 0.56];
    // the hands toward the small head and the ketipung beside it, lifted as a stroke comes and down as
    // it lands (the player's own strokes too); the arms short, so they never lie across the drum
    let sh = shoulders(base, s);
    let hands = [
        reach(
            sh[0],
            [x1 + r1 * 0.3, y + r1 * 0.2],
            s * (0.44 - 0.12 * aim(&[&heads[1]]).1),
        ),
        reach(
            sh[1],
            [kx, y * 0.8 + d * 0.12],
            s * (0.44 - 0.12 * aim(&[&heads[0]]).1),
        ),
    ];
    musician(b, base, s, hands, look);
}

/// The kendhang's stand, and the ketipung, the small drum beside it.
fn drum_stand(b: &mut Brush, size: [f32; 2], (x0, x1): (f32, f32), y: f32) {
    let [w, d] = size;
    // the stand
    b.paint(RED[1]);
    b.rect(x0 - w * 0.02, d * 0.04, w * 0.03, y - d * 0.06);
    b.rect(x1 - w * 0.01, d * 0.04, w * 0.03, y - d * 0.06);
    b.rect(w * 0.1, d * 0.03, w * 0.72, d * 0.05);
    b.paint(INK);
    b.rect(
        x0 - w * 0.02 - 1.5,
        d * 0.04,
        w * 0.03 + 3.0,
        y - d * 0.06 + 1.5,
    );
    b.rect(
        x1 - w * 0.01 - 1.5,
        d * 0.04,
        w * 0.03 + 3.0,
        y - d * 0.06 + 1.5,
    );
    b.rect(
        w * 0.1 - 1.5,
        d * 0.03 - 1.5,
        w * 0.72 + 3.0,
        d * 0.05 + 3.0,
    );
    // the ketipung, the small drum beside it
    let kx = w * 0.87;
    b.paint(INK);
    b.outline([kx, y * 0.8], d * 0.04, d * 0.1, 1.6);
    b.paint([0.85, 0.75, 0.56]);
    b.ellipse([kx, y * 0.8], d * 0.04, d * 0.1, 0.0);
    b.paint(WOOD[1]);
    b.rect(kx, y * 0.8 - d * 0.1, w * 0.06, d * 0.2);
    b.paint(INK);
    b.rect(
        kx - 1.5,
        y * 0.8 - d * 0.1 - 1.5,
        w * 0.06 + 3.0,
        d * 0.2 + 3.0,
    );
}
