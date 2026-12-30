// The board behind the bulls, in the painter's order (`enamel.wgsl` lays the bulls over it and the dots
// last): the sky's one flat tin, the grass at each player's end with its rows of dots, the acacia, and the
// boughs that crowd the sky between the two bulls (Tingatinga left no field empty: leaves laid one by one
// along each bough, each outlined in black, a lime vein down it; birds on the boughs; dots along the bark).
// Everything here is in one half's own frame (`q`, points, upright for its player), so the board turns
// about its middle like a playing card and both players see the same picture.

// A leaf: its distance (px) from base `at` pointing `ld`, `l` long and `w` wide (points), and its vein's.
fn leaf(q: vec2<f32>, at: vec2<f32>, ld: vec2<f32>, l: f32, w: f32, px: f32) -> vec2<f32> {
  let r = q - at;
  let u = dot(r, ld);
  let v = dot(r, vec2<f32>(-ld.y, ld.x));
  let t = clamp(u / l, 0.0, 1.0);
  // widest a third of the way out, drawn to a point at the tip
  let half_w = w * 0.5 * sin(3.14159 * pow(t, 0.75));
  let d = max(abs(v) - half_w, max(-u, u - l));
  let vein = max(abs(v) - 0.05 * w, max(0.12 * l - u, u - 0.85 * l));
  return vec2<f32>(d * px, vein * px);
}

// A bough from `a` to `b` (points), `r` thick at `a` tapering to two thirds, and its leaves, alternating
// sides, `l` long, every `gap`; `seed` picks each leaf's green.
fn bough(p0: Paint, q: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32, l: f32, px: f32, seed: f32) -> Paint {
  var p = p0;
  let sg = seg(q, a, b);
  if (sg.x > l * 1.15 + r) { return p; }
  let d = (sg.x - mix(r, r * 0.66, sg.y)) * px;
  p = lay(p, d - 1.6, TIN_BLACK, 0.8);
  p = lay(p, d, TIN_DARK, 0.8);
  let ab = b - a;
  let len = length(ab);
  let dir = ab / max(len, 1e-3);
  let nrm = vec2<f32>(-dir.y, dir.x);
  let gap = l * 0.5;
  let k0 = floor(dot(q - a, dir) / gap);
  for (var j = -1; j <= 1; j++) {
    let k = k0 + f32(j);
    if (k < 0.0 || (k + 0.5) * gap > len) { continue; }
    let side = select(-1.0, 1.0, fract(k * 0.5) < 0.25);
    let at = a + dir * (k + 0.5) * gap;
    let ld = normalize(dir * 0.6 + nrm * side * 0.8);
    let lv = leaf(q, at, ld, l, l * 0.42, px);
    let tone = hash2(vec2<f32>(k, seed));
    let tin = select(select(TIN_GRASS, TIN_LEAF, tone < 0.5), TIN_TEAL, tone > 0.86);
    p = lay(p, lv.x - 1.6, TIN_BLACK, 0.6);
    p = lay(p, lv.x, tin, 0.9);
    p = lay(p, max(lv.y, lv.x + 1.5), TIN_LIME, 0.4);
  }
  // white dots along the bark
  let dk = floor(dot(q - a, dir) / (r * 2.6));
  let dc = a + dir * (dk + 0.5) * r * 2.6;
  if ((dk + 0.5) * r * 2.6 < len) {
    p = lay(p, (length(q - dc) - r * 0.32) * px, TIN_WHITE, 0.4);
  }
  return p;
}

// A bird in its own frame (`bq`: x forward, y up, units of its size, its feet at 0): a roller of the Mara
// (teal, lilac-breasted) or a red one; its wing raised by `flap`. `pu`: px a unit.
fn bird(p0: Paint, bq: vec2<f32>, kind: f32, flap: f32, pu: f32) -> Paint {
  var p = p0;
  if (abs(bq.x) > 1.6 || bq.y < -0.3 || bq.y > 1.6) { return p; }
  let body = cone(bq, vec2<f32>(-0.18, 0.42), vec2<f32>(0.2, 0.42), 0.26, 0.22);
  let head = length(bq - vec2<f32>(0.4, 0.68)) - 0.17;
  let beak = cone(bq, vec2<f32>(0.52, 0.7), vec2<f32>(0.8, 0.64), 0.06, 0.012);
  let tail = cone(bq, vec2<f32>(-0.3, 0.38), vec2<f32>(-0.95, 0.1), 0.1, 0.07);
  let legs = min(cone(bq, vec2<f32>(0.0, 0.2), vec2<f32>(-0.04, 0.0), 0.03, 0.025), cone(bq, vec2<f32>(0.1, 0.2), vec2<f32>(0.12, 0.0), 0.03, 0.025));
  let wa = 0.25 + flap * 1.1;
  let wing = cone(bq, vec2<f32>(0.08, 0.5), vec2<f32>(0.08, 0.5) + vec2<f32>(-cos(wa), sin(wa)) * 0.55, 0.15, 0.06);
  let fig = min(min(min(body, head), min(beak, tail)), min(legs, wing));
  p = lay(p, fig * pu - 1.8, TIN_BLACK, 0.8);
  let red = kind > 0.5;
  p = lay(p, min(min(body, head), tail) * pu, select(TIN_TEAL, TIN_RED, red), 0.8);
  // the breast, then the wing laid over
  let breast = max(body, (bq.y - 0.4) * 2.0);
  p = lay(p, max(breast, -bq.x - 0.05) * pu, select(TIN_LILAC, TIN_ORANGE, red), 0.5);
  p = lay(p, wing * pu, select(TIN_INDIGO, TIN_BLACK, red), 0.6);
  p = lay(p, beak * pu, select(TIN_BLACK, TIN_YELLOW, red), 0.5);
  p = lay(p, legs * pu, TIN_BLACK, 0.5);
  let eye = length(bq - vec2<f32>(0.45, 0.72));
  p = lay(p, (eye - 0.065) * pu, TIN_WHITE, 0.4);
  p = lay(p, (eye - 0.035) * pu, TIN_BLACK, 0.4);
  return p;
}

// A half's two birds on its boughs: they jump and flap at a blow, and fly off when the match is won.
fn perched(p0: Paint, b: Bull, q: vec2<f32>, px: f32) -> Paint {
  var p = p0;
  let t = u.s[0].w;
  let motion = u.s[2].x;
  let since = u.s[2].w;
  let power = u.s[3].x;
  let won = u.s[1].y > 3.5;
  let gone = select(0.0, smoothstep(0.0, 0.6, u.s[1].w), won);
  let size = 0.075 * min(b.deep, b.across);
  let startle = exp(-since * 3.0) * clamp(power, 0.3, 1.5) * motion;
  for (var k = 0; k < 2; k++) {
    let fk = f32(k);
    let at = select(vec2<f32>(0.62 * b.across, 0.64 * b.deep), vec2<f32>(0.93 * b.across, 0.645 * b.deep), k == 1);
    let hop = abs(sin(since * (9.0 + fk * 2.0))) * startle * 1.4 + gone * 9.0;
    let flap = startle * (0.5 + 0.5 * sin(t * 38.0 + fk)) + gone * (0.5 + 0.5 * sin(t * 30.0 + fk));
    let face = select(-1.0, 1.0, k == 1);
    var bq = (q - at - vec2<f32>(0.0, 0.18 * size + hop * size)) / size;
    bq.x = bq.x * face;
    // a little bob of the head while it sits
    bq.y = bq.y + 0.03 * sin(t * 2.3 + fk * 2.0 + b.dark) * motion;
    p = bird(p, bq, fk, flap, size * px);
  }
  return p;
}

// The background in the half the pixel is in: the sky of the middle, the grass of the player's edge, an
// acacia, the boughs and their leaves, the painted dots.
fn ground(p0: Paint, b: Bull, q: vec2<f32>, px: f32) -> Paint {
  var p = p0;
  let horizon = b.ground + 0.11 * b.deep + 0.018 * b.deep * sin(q.x / b.across * 9.0 + b.dark * 3.0);
  // the sky's own rows of dots, sparse, laid before anything over it
  let sp = 0.06 * b.deep;
  let si = floor(q / sp);
  let sc = (si + 0.5 + (hash22(si + 7.0) - 0.5) * 0.4) * sp;
  if (hash2(si + 1.7) > 0.45) {
    p = lay(p, (length(q - sc) - 0.0045 * b.deep) * px, TIN_SKY_LOW, 0.3);
  }
  // the bush along the horizon: round shrubs shoulder to shoulder, dark, dotted
  let bw = 0.09 * b.across;
  let bk = floor(q.x / bw);
  var bush = 1e5;
  for (var j = -1; j <= 1; j++) {
    let k = bk + f32(j);
    let br = bw * (0.55 + 0.35 * hash2(vec2<f32>(k, 8.0 + b.dark)));
    bush = min(bush, length(q - vec2<f32>((k + 0.5) * bw, horizon + br * 0.15)) - br);
  }
  p = lay(p, bush * px - 1.6, TIN_BLACK, 0.6);
  p = lay(p, bush * px, select(TIN_LEAF, TIN_TEAL, hash2(vec2<f32>(bk, 3.0)) > 0.7), 0.8);
  if (bush < -0.01 * b.deep) {
    let bp = floor(q / (0.02 * b.deep));
    let bc = (bp + 0.5) * 0.02 * b.deep;
    p = lay(p, (length(q - bc) - 0.0035 * b.deep) * px, TIN_LIME, 0.4);
  }
  p = lay(p, (q.y - horizon) * px, TIN_GRASS, 1.0);
  // the lime band at the hooves
  let band = b.ground + 0.012 * b.deep * sin(q.x * 0.09 + 1.0);
  p = lay(p, (q.y - band) * px, TIN_LIME, 0.6);
  // the grass's dots, in rows, as the brush's end puts them
  let gp = vec2<f32>(q.x, q.y) / (0.028 * b.deep);
  let gi = floor(gp);
  let gc = (gi + 0.5 + (hash22(gi) - 0.5) * 0.5) * 0.028 * b.deep;
  let gd = (length(q - gc) - 0.0055 * b.deep) * px;
  let in_grass = step(q.y, horizon - 0.012 * b.deep) * step(band + 0.01 * b.deep, q.y);
  if (in_grass > 0.5 && hash2(gi + 3.1) > 0.35) {
    p = lay(p, gd, select(TIN_YELLOW, TIN_WHITE, hash2(gi + 9.3) > 0.7), 0.5);
  }
  // tufts of tall grass along the horizon, black blades
  let tk = floor(q.x / (0.05 * b.across));
  let tc = vec2<f32>((tk + 0.5) * 0.05 * b.across, horizon - 0.004 * b.deep);
  let tl = 0.035 * b.deep * (0.6 + 0.6 * hash2(vec2<f32>(tk, 4.0)));
  let blades = min(cone(q, tc, tc + vec2<f32>(-0.3, 1.0) * tl, 0.003 * b.deep, 0.0005 * b.deep),
                   cone(q, tc, tc + vec2<f32>(0.35, 0.9) * tl, 0.003 * b.deep, 0.0005 * b.deep));
  p = lay(p, blades * px, TIN_LEAF, 0.5);
  // the acacia, flat-topped, on the side of the board the bull's neck leaves open, and the boughs that
  // crowd the sky
  let A = b.across; let D = b.deep;
  let tx = A * 0.8;
  let trunk = cone(q, vec2<f32>(tx, horizon - 0.02 * D), vec2<f32>(tx - 0.02 * D, horizon + 0.3 * D), 0.013 * D, 0.007 * D);
  p = lay(p, trunk * px - 1.5, TIN_BLACK, 1.0);
  p = lay(p, trunk * px, TIN_DARK, 1.0);
  if (q.y > horizon) {
    let l = 0.095 * min(A, D);
    let r = 0.008 * D;
    let v1 = vec2<f32>(0.79 * A, 0.5 * D);
    let v2 = vec2<f32>(0.62 * A, 0.62 * D);
    let v3 = vec2<f32>(0.40 * A, 0.73 * D);
    let v4 = vec2<f32>(0.17 * A, 0.79 * D);
    p = bough(p, q, v1, v2, r, l, px, 1.0 + b.dark);
    p = bough(p, q, v2, v3, r * 0.8, l, px, 2.0 + b.dark);
    p = bough(p, q, v3, v4, r * 0.62, l * 0.9, px, 3.0 + b.dark);
    p = bough(p, q, v3, vec2<f32>(0.47 * A, 0.88 * D), r * 0.5, l * 0.85, px, 4.0 + b.dark);
    p = bough(p, q, v2, vec2<f32>(0.68 * A, 0.79 * D), r * 0.6, l * 0.9, px, 9.0 + b.dark);
    p = bough(p, q, vec2<f32>(0.68 * A, 0.79 * D), vec2<f32>(0.6 * A, 0.93 * D), r * 0.45, l * 0.8, px, 10.0 + b.dark);
    p = bough(p, q, v4, vec2<f32>(0.05 * A, 0.95 * D), r * 0.45, l * 0.85, px, 11.0 + b.dark);
    p = bough(p, q, vec2<f32>(1.02 * A, 0.86 * D), vec2<f32>(0.86 * A, 0.97 * D), r * 0.5, l * 0.85, px, 12.0 + b.dark);
    p = bough(p, q, vec2<f32>(-0.02 * A, 0.55 * D), vec2<f32>(0.14 * A, 0.63 * D), r * 0.8, l, px, 5.0 + b.dark);
    p = bough(p, q, vec2<f32>(0.14 * A, 0.63 * D), vec2<f32>(0.26 * A, 0.62 * D), r * 0.6, l * 0.9, px, 6.0 + b.dark);
    p = bough(p, q, vec2<f32>(0.83 * A, 0.52 * D), vec2<f32>(0.95 * A, 0.64 * D), r * 0.8, l, px, 7.0 + b.dark);
    p = bough(p, q, vec2<f32>(0.95 * A, 0.64 * D), vec2<f32>(1.03 * A, 0.79 * D), r * 0.6, l * 0.9, px, 8.0 + b.dark);
    p = perched(p, b, q, px);
  }
  // the acacia's crown laid over the boughs' roots: black under, the dark green, dotted lime
  let cr = (q - vec2<f32>(tx - 0.01 * D, horizon + 0.31 * D)) / vec2<f32>(0.13 * D, 0.038 * D);
  let crown = (length(cr) - 1.0) * 0.038 * D * px;
  p = lay(p, crown - 1.8, TIN_BLACK, 0.4);
  p = lay(p, crown, TIN_LEAF, 1.0);
  if (crown < -2.0) {
    let lp = q / (0.022 * D);
    let li = floor(lp);
    let lc = (li + 0.5) * 0.022 * D;
    p = lay(p, (length(q - lc) - 0.004 * D) * px, TIN_LIME, 0.5);
  }
  return p;
}

// The sun low in the near bull's sky, out of the necks' way (`Game::sun`): a flat disc, a ring of red dots
// round it (the match's winner's colours once it is won).
fn sun(p0: Paint, px: vec2<f32>, ppp: f32) -> Paint {
  var p = p0;
  let ctr = u.s[44].xy;
  let r = u.s[44].z;
  let rel = px - ctr;
  let d = length(rel);
  if (d > r * 1.6) { return p; }
  p = lay(p, d - r * 1.04, TIN_ORANGE, 1.0);
  p = lay(p, d - r, TIN_YELLOW, 0.8);
  var ring = TIN_RED;
  var ring2 = TIN_WHITE;
  if (u.s[1].y > 3.5 && u.s[1].z >= 0.0) {
    let cc = coat(u.s[1].z);
    ring = cc.spot;
    ring2 = cc.fill;
  }
  let a = atan2(rel.y, rel.x);
  let step_a = 6.2831853 / 22.0;
  let k = round(a / step_a) * step_a;
  let c = ctr + vec2<f32>(cos(k), sin(k)) * r * 1.22;
  p = lay(p, length(px - c) - r * 0.07, ring, 0.6);
  let k2 = round((a - step_a * 0.5) / step_a) * step_a + step_a * 0.5;
  let c2 = ctr + vec2<f32>(cos(k2), sin(k2)) * r * 1.42;
  p = lay(p, length(px - c2) - r * 0.04, ring2, 0.5);
  return p;
}

// The winner's grass flowers, opening one by one along its horizon while the win stands (two rows, and
// larger, for the match).
fn flowers(p0: Paint, b: Bull, q: vec2<f32>, px: f32, grown: f32, rows: f32) -> Paint {
  var p = p0;
  let gap = 0.075 * b.across;
  for (var row = 0; row < 2; row++) {
    let fr = f32(row);
    if (fr >= rows) { break; }
    let k = floor(q.x / gap - fr * 0.5);
    let order = hash2(vec2<f32>(k, 2.0 + fr));
    let r = (0.022 + 0.008 * fr) * b.deep * clamp(grown * 1.5 - order - fr * 0.3, 0.0, 1.0);
    if (r <= 0.0) { continue; }
    let x = (k + 0.5 + fr * 0.5) * gap;
    let c = vec2<f32>(x, b.ground + (0.04 + 0.05 * hash2(vec2<f32>(k, 5.0)) + fr * 0.1) * b.deep);
    let d = (length(q - c) - r) * px;
    p = lay(p, d - 1.5, TIN_BLACK, 0.6);
    p = lay(p, d, select(TIN_RED, TIN_PINK, row == 1), 0.8);
    p = lay(p, d + r * 0.55 * px, TIN_YELLOW, 0.6);
  }
  return p;
}

// Before a match, in each half, where its player's thumb goes: a thumbprint, its ridges whorled in black
// on the bull's own coat, pressed down again and again, each press throwing a ring of the bull's coloured
// dots out from it. Your thumb, here; your bull, your side.
fn cue(p0: Paint, b: Bull, px: vec2<f32>) -> Paint {
  var p = p0;
  let ppp = u.s[0].z;
  let t = u.s[0].w;
  let motion = u.s[2].x;
  let size = min(b.deep, b.across);
  // in points, in the seat's own frame: x across, y away from the player's edge
  let q = local(b, px) - local(b, b.cue);
  let reach = 0.16 * size;
  if (length(q) > reach * 1.15) { return p; }
  let cc = coat(b.dark);
  // the press: every 1.4 s the print sinks a little and a ring of dots leaves it
  let ph = fract(t / 1.4) * motion + (1.0 - motion) * 0.55;
  let press = 1.0 - 0.08 * motion * exp(-ph * 9.0) * sin(min(ph * 22.0, 3.14159));
  let w = 0.042 * size * press;
  let h = 0.056 * size * press;
  // the ripple of dots, outward from the print's edge, fading as it goes
  let ring = mix(1.25, 2.6, ph);
  let fade = 1.0 - smoothstep(0.55, 1.0, ph);
  let e = length(q / vec2<f32>(w, h));
  let a = atan2(q.y / h, q.x / w);
  let step_a = 6.2831853 / 14.0;
  let k = round(a / step_a) * step_a;
  let dc = vec2<f32>(cos(k) * w, sin(k) * h) * ring;
  let dr = 0.012 * size * (0.4 + 0.6 * fade);
  if (fade > 0.02) {
    let dd = length(q - dc) * ppp;
    p = lay(p, dd - (dr + 1.5) * ppp, TIN_BLACK, 0.6);
    p = lay(p, dd - dr * ppp, cc.spot, 0.6);
  }
  // the print: an oval of the coat's fill with a black edge, its ridges black loops round a whorl a
  // little toward the tip, broken where the ridges part
  let ed = (e - 1.0) * min(w, h) * ppp;
  p = lay(p, ed - 2.5 * ppp, TIN_BLACK, 0.8);
  p = lay(p, ed, cc.fill, 0.7);
  if (e < 1.0) {
    let qc = q - vec2<f32>(0.0, 0.18 * h);
    let er = length(qc / vec2<f32>(w * 0.8, h * 0.72));
    let ridge = abs(fract(er * 4.5 + 0.12 * sin(atan2(qc.y, qc.x) * 2.0)) - 0.5) / 4.5 * min(w, h);
    let gap = abs(qc.x) < 0.07 * w && qc.y < 0.0;
    if (!gap && er > 0.08) {
      p = lay(p, (ridge - 0.035 * min(w, h)) * ppp, cc.spot2, 0.4);
    }
  }
  return p;
}

// The match won: the birds of both halves come to circle the winner's head.
fn halo(p0: Paint, px: vec2<f32>) -> Paint {
  var p = p0;
  let w = u.s[1].z;
  if (u.s[1].y < 3.5 || w < 0.0) { return p; }
  let b = bull(i32(w));
  let ppp = u.s[0].z;
  let t = u.s[0].w;
  let e = smoothstep(0.2, 1.4, u.s[1].w);
  if (e <= 0.0) { return p; }
  let size = 0.09 * min(b.deep, b.across) * ppp;
  let up = normalize(b.ay);
  let right = normalize(b.ax);
  let rr = 0.24 * min(b.deep, b.across) * ppp * (1.0 + 3.0 * (1.0 - e));
  if (length(px - b.head) > rr * 1.5 + size * 2.0) { return p; }
  for (var k = 0; k < 6; k++) {
    let fk = f32(k);
    let ang = t * 1.2 + fk * 1.0472;
    let c = b.head + (right * cos(ang) + up * sin(ang) * 0.6) * rr;
    // facing the way it flies round
    let face = select(-1.0, 1.0, sin(ang) < 0.0);
    let rel = px - c;
    var bq = vec2<f32>(dot(rel, right) * face, dot(rel, up)) / size;
    bq.y = bq.y + 0.5;
    p = bird(p, bq, fract(fk * 0.5) * 2.0, 0.5 + 0.5 * sin(t * 26.0 + fk * 1.7), size);
  }
  return p;
}
