// The animation stand, shot frame by frame. Everything is cut paper on card, photographed from above under
// two lamps: a slate-blue sky card; the singers' harmonics as Voinov's paper combs, cream strips whose teeth
// are cut to the wave, fanned up from the first singer's head and hung on thread, photographed one frame at a
// time; the steppe in warm card, the Yenisei a pale ribbon, a yurt, a horse, two singers in black paper on a
// felt rug, a cotton thread from each singer's mouth to the strip he sings. Voinov's films were black and
// white; the print here keeps the papers' own faded colours, as the tinted and toned prints of the time did.
// Down the left runs the print's own sound track, the very sound you hear as a variable-area wiggle.
//
// u.p0 = (frame number, still, horizon (fraction of height), sky top)
// u.p1 = (lungs A, lungs B, heard A, heard B)
// the field's row 0: the track's widths for this frame; row 1: the combs' levels (dB) at k·F0/2 for
// k = 0..33, cell 40 the loudest comb's k, 44 whether the folds ring, 45.. and 50.. the singers' poses
// (lib.rs `fill`), 55 the drone's strength, 56.. and 59.. each singer's finger on the ground (x, y, how
// loud), 64 + k how much of comb k is the second singer's.

const PI: f32 = 3.14159265;

fn sq(x: f32) -> f32 { return x * x; }

fn cell(i: f32) -> f32 { return fld(vec2<f32>(i + 0.5, 1.5)).x; }

fn sd_circle(p: vec2<f32>, c: vec2<f32>, r: f32) -> f32 { return length(p - c) - r; }

fn sd_ellipse(p: vec2<f32>, c: vec2<f32>, r: vec2<f32>) -> f32 {
  let q = (p - c) / r;
  return (length(q) - 1.0) * min(r.x, r.y);
}

fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-8), 0.0, 1.0);
  return length(pa - ba * h) - r;
}

fn sd_box(p: vec2<f32>, c: vec2<f32>, b: vec2<f32>) -> f32 {
  let d = abs(p - c) - b;
  return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

fn sd_tri(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> f32 {
  let e0 = b - a; let e1 = c - b; let e2 = a - c;
  let v0 = p - a; let v1 = p - b; let v2 = p - c;
  let pq0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
  let pq1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
  let pq2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
  let s = sign(e0.x * e2.y - e0.y * e2.x);
  let d = min(min(vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x)),
                  vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x))),
                  vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x)));
  return -sqrt(d.x) * sign(d.y);
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
  let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
  return mix(b, a, h) - k * h * (1.0 - h);
}

fn rot(p: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a); let s = sin(a);
  return vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
}

fn fbm(x: f32) -> f32 {
  return 0.5 * noise2(vec2<f32>(x, 0.3)) + 0.3 * noise2(vec2<f32>(x * 2.3, 1.7)) + 0.2 * noise2(vec2<f32>(x * 5.1, 4.1));
}

// a scissor-cut edge: the outline wanders by a fibre's width, the same every frame for the same piece
fn cut(p: vec2<f32>, d: f32, seed: f32) -> f32 {
  return d + 0.0011 * (noise2(p * 420.0 + seed) - 0.5);
}

// paper under the lamps: its fibres and a little unevenness of tone
fn paper(p: vec2<f32>, seed: f32) -> f32 {
  return 0.035 * (noise2(p * 900.0 + seed) - 0.5) + 0.03 * (noise2(p * 70.0 + seed * 3.1) - 0.5);
}

// the sheet under the lens: its tone (0 black .. 1 white) and how warm the paper is there (0 the slate-blue
// sky card, 1 cream cartridge paper); the print shows both (`print_rgb`)
struct Sheet { col: f32, warm: f32, px: f32 };

// lays a cut piece of tone `tone` and warmth `warm` over the sheet
fn layw(s: Sheet, p: vec2<f32>, d: f32, tone: f32, warm: f32, seed: f32) -> Sheet {
  var o = s;
  let a = 1.0 - smoothstep(-o.px, o.px, d);
  o.col = mix(o.col, tone * (1.0 + paper(p, seed) * 2.0), a);
  o.warm = mix(o.warm, warm, a);
  return o;
}

// a piece of the stand's ordinary card, a middling warm
fn lay(s: Sheet, p: vec2<f32>, d: f32, tone: f32, seed: f32) -> Sheet {
  return layw(s, p, d, tone, 0.6, seed);
}

// the small shadow a lifted piece throws under the lamps
fn shade(s: Sheet, d: f32) -> Sheet {
  var o = s;
  o.col *= 1.0 - 0.22 * (1.0 - smoothstep(0.0, 0.004, d));
  return o;
}

// A comb: rung `y0`, `n` teeth to a unit of width, teeth `h` high, sliding with the paper's phase; the strip
// hangs between its ends, sagging `sag` at its middle and lifted by the wind's slow wave `wave`.
// `square` cuts the teeth as square battlements instead of points (the second singer's strips).
fn comb_d(p: vec2<f32>, y0: f32, th: f32, n: f32, h: f32, phase: f32, x0: f32, x1: f32, rough: f32, sag: f32, wave: vec2<f32>, square: f32) -> f32 {
  let u = clamp((p.x - x0) / max(x1 - x0, 1e-4) * 2.0 - 1.0, -1.0, 1.0);
  let y = y0 + sag * (1.0 - u * u) + wave.x * sin(p.x * 9.0 + wave.y);
  let w0 = 0.5 - 0.5 * cos(2.0 * PI * (p.x * n + phase));
  let w = mix(w0, smoothstep(0.4, 0.6, w0), square);
  let ragged = rough * (noise2(vec2<f32>(p.x * n * 3.0 + phase * 7.0, y0 * 50.0)) - 0.3);
  let top = y - h * clamp(w + ragged, 0.0, 1.0);
  let body = max(top - p.y, p.y - (y + th));
  let ends = max(x0 - p.x, p.x - x1);
  return max(body, ends);
}

// each strip's own chances, from the golden ratio and its kin (exact in f32 on every GPU, as a sine hash
// of a whole number is not)
fn chance(k: f32, a: f32, b: f32) -> f32 { return fract(k * a + b); }

// where strip `k` is pinned: the fan centred near the singer's head, spreading with height
fn strip_ends(k: i32, fx0: f32, fx1: f32, mouth: f32) -> vec2<f32> {
  let fk = f32(k);
  let up = (fk * 0.5 - 2.5) / 13.0;
  let thin = (k % 2) == 1;
  let half = (fx1 - fx0) * (0.2 + 0.32 * up + 0.12 * (chance(fk, 0.414214, 0.17) - 0.5)) * select(1.0, 0.8, thin);
  let cx = mouth + (fx1 - fx0) * (0.1 * (chance(fk, 0.618034, 0.31) - 0.5) + 0.18 * up * chance(fk, 0.732051, 0.53));
  return vec2<f32>(max(cx - half, fx0), min(cx + half, fx1));
}

// The comb for half-harmonic `k`: laid by hand, as long as the sound has spread at its height. They fan up
// from the first singer's head, short just over him and wider higher up, each strip its own length, a
// little askew, sagging between its pins, some cut in two; the quiet ones grey into the sky card and the
// ones that ring are bright cream with tall teeth.
fn comb(s0: Sheet, p: vec2<f32>, k: i32, fx0: f32, fx1: f32, top: f32, bottom: f32, mouth: f32) -> Sheet {
  var s = s0;
  let span = (bottom - top) / 13.0;
  let n = f32(k) * 0.5;
  let y0 = bottom - (n - 2.5) * span;
  if (abs(p.y - y0) > span * 1.6) { return s; }
  let db = cell(f32(k));
  var a = clamp((db + 50.0) / 40.0, 0.0, 1.0);
  // Voinov: the quietest tooth still 5 mm of a 4 cm blank
  if (db > -62.0) { a = max(a, 0.125); }
  let thin = (k % 2) == 1;
  if (thin && a < 0.13) { return s; }
  let th = select(0.30, 0.15, thin) * span;
  // the loud teeth stand up past the rung above
  let h = span * select(0.2 * a + 0.95 * a * a, 0.34 * a, thin);
  let fk = f32(k);
  // how much of the strip is the second singer's: his low growl laid as fewer, wider blocks
  let sec = smoothstep(0.45, 0.7, cell(64.0 + fk));
  let teeth = n * 7.0 * mix(1.0, 0.45, sec);
  let hs = h * mix(1.0, 0.7, sec);
  let voiced = cell(44.0);
  let rough = (1.0 - voiced) * 0.7;
  // a quiet strip is thin tissue that belongs to the sky, half see-through, trembling with the drone;
  // only the ones that ring are solid card
  // (his strips need more sound to stand solid, so his growl stacks fewer rows)
  let quiet = 1.0 - smoothstep(mix(0.15, 0.3, sec), mix(0.5, 0.66, sec), a);
  let th_q = th * mix(1.0, 0.45, quiet);
  let tremble = quiet * cell(55.0) * span * 0.035;
  // the second singer's strips are cut square, so his part reads apart from the first's
  let square = sec * (1.0 - quiet);
  let r1 = chance(fk, 0.618034, 0.31) - 0.5;
  let r3 = chance(fk, 0.732051, 0.53);
  let ends = strip_ends(k, fx0, fx1, mouth);
  let a0 = ends.x;
  let a1 = ends.y;
  let sag = span * (0.12 + 0.18 * r3) * (a1 - a0) / (fx1 - fx0);
  let wave = vec2<f32>(span * 0.05, u.time * (0.5 + 0.3 * r3) + fk * 1.7);
  let shiver = tremble * sin(p.x * 47.0 + u.time * 11.0 + fk * 2.3);
  let pk = vec2<f32>(p.x, p.y + (p.x - a0) * r1 * 0.02 - shiver);
  var d = comb_d(pk, y0, th_q, teeth, hs, u.time * 0.018 * teeth, a0, a1, rough, sag, wave, square);
  var ds = comb_d(pk - vec2<f32>(0.0025, 0.002), y0, th_q, teeth, hs, u.time * 0.018 * teeth, a0, a1, rough, sag, wave, square);
  // one strip in four is two pieces, a gap where the scissors went through
  if (fract(fk * 0.236068 + 0.4) > 0.75) {
    let gx = mix(a0, a1, 0.3 + 0.4 * fract(fk * 0.316625));
    let gap = 0.008 + 0.012 * r3 - abs(p.x - gx);
    d = max(d, gap);
    ds = max(ds, gap);
  }
  d = cut(p, d, fk);
  // tissue throws next to no shadow
  s = shade(s, ds + quiet * 0.004);
  let tone0 = select(mix(0.7, 0.97, a), mix(0.68, 0.88, a), thin);
  // and cut from his own paper: a darker madder-red card (warmth 2), beside the first one's cream
  let tone = tone0 * mix(1.0, 0.8, square);
  var o = layw(s, p, d, tone, mix(0.45 + 0.55 * a, 2.0, square), fk * 1.7);
  let see = mix(1.0, 0.38, quiet);
  o.col = mix(s.col, o.col, see);
  o.warm = mix(s.warm, o.warm, see);
  return o;
}

// the combs: harmonics 3..15 of the drone on full rungs, the undertone's own between them on half rungs;
// the loudest laid last, on top, so its teeth stand clear of the strip above
fn combs(s0: Sheet, p: vec2<f32>, x0: f32, x1: f32, top: f32, bottom: f32, mouth: f32) -> Sheet {
  var s = s0;
  let loud = i32(cell(40.0) + 0.5);
  // the half rungs first, so the drone's own combs lie over them
  for (var j = 0; j < 27; j = j + 1) {
    let k = select(6 + (j - 14) * 2, 5 + j * 2, j < 14);
    if (k == loud) { continue; }
    s = comb(s, p, k, x0, x1, top, bottom, mouth);
  }
  if (loud >= 5) { s = comb(s, p, loud, x0, x1, top, bottom, mouth); }
  return s;
}

// one singer, seated cross-legged in profile facing left, at `o` (the seat), `k` tall; pose cells from `c`
fn singer(s0: Sheet, p: vec2<f32>, o: vec2<f32>, k: f32, c: f32, lungs: f32) -> Sheet {
  var s = s0;
  let open = cell(c);
  let lift = cell(c + 1.0);
  let lean = cell(c + 2.0);
  let q = (p - o) / k;
  // the body leans in for kargyraa, about the seat, and sways a little as he sings
  let heard = select(u.p1.z, u.p1.w, c > 47.0);
  let qb = rot(q, lean * 0.16 + heard * 0.05 * sin(u.time * 1.3 + c));
  let chest = 1.0 + 0.1 * lungs;
  // the folded legs and the knee in front
  var d = sd_ellipse(qb, vec2<f32>(-0.03, -0.055), vec2<f32>(0.3, 0.1));
  d = smin(d, sd_circle(qb, vec2<f32>(-0.26, -0.08), 0.075), 0.04);
  // the robe: a flared skirt and the chest above it, fuller with breath
  let skirt = sd_tri(qb, vec2<f32>(-0.2, -0.04), vec2<f32>(0.2, -0.04), vec2<f32>(0.04, -0.42));
  let torso = smin(skirt, sd_ellipse(qb, vec2<f32>(0.03, -0.33), vec2<f32>(0.14 * chest, 0.2)), 0.06);
  d = smin(d, torso, 0.04);
  // the neck, and the head turned about it: lifted for sygyt
  d = smin(d, sd_seg(qb, vec2<f32>(0.01, -0.5), vec2<f32>(-0.01, -0.6), 0.04), 0.02);
  let hq = rot(qb - vec2<f32>(0.0, -0.58), lift * 0.55) + vec2<f32>(0.0, -0.58);
  var head = sd_circle(hq, vec2<f32>(-0.015, -0.665), 0.088);
  head = smin(head, sd_ellipse(hq, vec2<f32>(-0.065, -0.605), vec2<f32>(0.05, 0.034)), 0.02);
  head = min(head, sd_tri(hq, vec2<f32>(-0.09, -0.7), vec2<f32>(-0.135, -0.65), vec2<f32>(-0.09, -0.64)));
  // the mouth: a notch in the profile, as open as the vowel
  let mouth = sd_tri(hq, vec2<f32>(-0.07, -0.618), vec2<f32>(-0.14, -0.622 - 0.05 * open), vec2<f32>(-0.14, -0.61 + 0.016 * open));
  head = max(head, -mouth);
  // the peaked felt hat, its brim and its tassel
  let hat = sd_tri(hq, vec2<f32>(-0.1, -0.72), vec2<f32>(0.085, -0.725), vec2<f32>(0.05, -0.85));
  head = min(head, smin(hat, sd_ellipse(hq, vec2<f32>(-0.01, -0.72), vec2<f32>(0.115, 0.024)), 0.01));
  d = min(d, head);
  d = cut(p, d * k, c);
  s = shade(s, d - 0.003);
  s = lay(s, p, d, 0.06, c * 3.3);
  // the white sash and the robe's edge, cut from white paper and laid on
  // the near arm, a separate piece laid over the robe, its hand on the knee
  let arm = min(sd_seg(qb, vec2<f32>(-0.01, -0.47), vec2<f32>(-0.1, -0.27), 0.045),
                sd_seg(qb, vec2<f32>(-0.1, -0.27), vec2<f32>(-0.27, -0.13), 0.038));
  s = lay(s, p, cut(p, arm * k - 0.0012, c + 5.0), 0.3, c);
  s = lay(s, p, cut(p, arm * k, c + 5.0), 0.07, c + 1.0);
  let sash = max(sd_box(qb, vec2<f32>(0.02, -0.2), vec2<f32>(0.25, 0.022)), torso);
  s = layw(s, p, cut(p, sash * k, c + 9.0), 0.86, 1.0, c);
  let collar = max(sd_seg(qb, vec2<f32>(-0.06, -0.5), vec2<f32>(-0.03, -0.24), 0.012), torso);
  s = lay(s, p, collar * k, 0.7, c);
  let tassel = sd_circle(hq, vec2<f32>(0.05, -0.855), 0.022);
  s = layw(s, p, tassel * k, 0.86, 1.0, c);
  return s;
}

fn horse(s0: Sheet, p: vec2<f32>, o: vec2<f32>, k: f32) -> Sheet {
  var s = s0;
  let q = (p - o) / k;
  let graze = 0.5 + 0.5 * sin(u.time * 0.21);
  // barrel, chest and quarters
  var d = sd_ellipse(q, vec2<f32>(0.0, -0.6), vec2<f32>(0.36, 0.15));
  d = smin(d, sd_circle(q, vec2<f32>(-0.3, -0.6), 0.15), 0.08);
  d = smin(d, sd_circle(q, vec2<f32>(0.3, -0.64), 0.16), 0.08);
  // the neck down to the grass, tapering to the head
  let poll = vec2<f32>(-0.62, -0.32 - 0.3 * (1.0 - graze));
  d = smin(d, sd_seg(q, vec2<f32>(-0.36, -0.66), poll, 0.085), 0.06);
  let hd = rot(q - poll, -0.9 + 0.5 * (1.0 - graze));
  d = smin(d, sd_ellipse(hd, vec2<f32>(0.0, 0.1), vec2<f32>(0.06, 0.15)), 0.03);
  d = min(d, sd_tri(q, poll + vec2<f32>(0.0, -0.02), poll + vec2<f32>(0.06, -0.04), poll + vec2<f32>(0.04, -0.13)));
  // the legs, a little apart, with their hocks and knees
  for (var i = 0; i < 4; i = i + 1) {
    let x = select(-0.3, 0.3, i >= 2) + select(0.0, 0.07, (i % 2) == 1);
    let bend = select(0.03, -0.04, i >= 2);
    d = smin(d, sd_seg(q, vec2<f32>(x, -0.55), vec2<f32>(x + bend, -0.25), 0.045), 0.03);
    d = min(d, sd_seg(q, vec2<f32>(x + bend, -0.25), vec2<f32>(x - 0.01, -0.02), 0.03));
  }
  // the tail, and the mane along the neck
  d = smin(d, sd_seg(q, vec2<f32>(0.44, -0.7), vec2<f32>(0.52, -0.25), 0.045), 0.03);
  d = min(d, sd_seg(q, vec2<f32>(-0.33, -0.78), poll + vec2<f32>(0.05, -0.05), 0.035));
  d = cut(p, d * k, 31.0);
  s = shade(s, d - 0.002);
  return lay(s, p, d, 0.07, 31.0);
}

fn yurt(s0: Sheet, p: vec2<f32>, o: vec2<f32>, k: f32) -> Sheet {
  var s = s0;
  let q = (p - o) / k;
  var d = sd_box(q, vec2<f32>(0.0, -0.18), vec2<f32>(0.42, 0.18));
  d = min(d, max(sd_ellipse(q, vec2<f32>(0.0, -0.36), vec2<f32>(0.46, 0.3)), q.y + 0.36));
  d = cut(p, d * k, 41.0);
  s = shade(s, d - 0.0015);
  s = layw(s, p, d, 0.88, 1.0, 41.0);
  let door = sd_box(q, vec2<f32>(-0.05, -0.1), vec2<f32>(0.07, 0.1)) * k;
  s = lay(s, p, door, 0.12, 42.0);
  let band = max(abs(q.y + 0.3) - 0.025, abs(q.x) - 0.42) * k;
  s = lay(s, p, band, 0.3, 43.0);
  // smoke from the crown, a thread of cotton wool
  let sm = vec2<f32>(q.x - 0.05 * sin(q.y * 5.0 + u.time * 0.6), q.y);
  let smoke = max(abs(sm.x) - 0.02 - 0.01 * (-q.y - 0.66), max(q.y + 0.66, -q.y - 1.6)) * k;
  s.col = mix(s.col, 0.8, 0.35 * (1.0 - smoothstep(-s.px * 3.0, s.px * 3.0, smoke)));
  return s;
}

fn ground(s0: Sheet, p: vec2<f32>, hz: f32, x0: f32, w: f32) -> Sheet {
  var s = s0;
  // the Sayan far off, two cuts of pale card
  let far = hz - 0.035 - 0.03 * fbm((p.x - x0) * 7.0 + 3.0);
  s = layw(s, p, cut(p, far - p.y, 51.0), 0.66, 0.2, 51.0);
  let mid = hz - 0.012 - 0.02 * fbm((p.x - x0) * 4.0 + 9.0);
  s = shade(s, mid - p.y + 0.003);
  s = layw(s, p, cut(p, mid - p.y, 52.0), 0.5, 0.45, 52.0);
  // the steppe
  let near = hz + 0.004 * sin(p.x * 9.0);
  s = layw(s, p, cut(p, near - p.y, 53.0), 0.42, 0.95, 53.0);
  // the Yenisei, a white ribbon coming from the hills
  let depth = clamp((p.y - hz) / (1.0 - hz), 0.0, 1.0);
  let xc = x0 + w * (0.34 - 0.3 * pow(depth, 0.8) + 0.03 * sin(depth * 14.0));
  let hw = 0.002 + 0.09 * pow(depth, 1.4);
  let river = max(abs(p.x - xc) - hw, hz + 0.002 - p.y);
  s = layw(s, p, cut(p, river, 54.0), 0.82, 0.1, 54.0);
  // a nearer swell of ground the singers sit on
  let hill = 0.86 - 0.05 * sq(sin((p.x - x0) / w * 2.6 + 0.4)) - 0.01 * fbm(p.x * 13.0);
  s = shade(s, hill - p.y + 0.004);
  s = layw(s, p, cut(p, hill - p.y, 55.0), 0.52, 1.0, 55.0);
  return s;
}

// cut-paper clouds on the sky card, pushed a little each frame
fn clouds(s0: Sheet, p: vec2<f32>, x0: f32, w: f32, hz: f32) -> Sheet {
  var s = s0;
  for (var i = 0; i < 3; i = i + 1) {
    let fi = f32(i);
    let speed = 0.0016 + 0.0007 * fi;
    let cx = x0 + fract(0.2 + fi * 0.37 + u.time * speed) * (w + 0.5) - 0.25;
    let cy = 0.12 + fi * 0.19;
    let q = p - vec2<f32>(cx, cy);
    var d = sd_ellipse(q, vec2<f32>(0.0, 0.0), vec2<f32>(0.11, 0.022));
    d = smin(d, sd_circle(q, vec2<f32>(-0.04, -0.018), 0.028), 0.02);
    d = smin(d, sd_circle(q, vec2<f32>(0.03, -0.022), 0.035), 0.02);
    d = max(d, q.y - 0.012);
    d = cut(p, d, 80.0 + fi);
    s = shade(s, d - 0.002);
    s = layw(s, p, d, 0.7, 0.55, 80.0 + fi);
  }
  return s;
}

// A cotton thread from a singer's mouth (laid over him) up to the strip he is singing, as the stand's pieces hang on thread;
// it shows only while he sings, and stirs in the wind.
fn thread(s0: Sheet, p: vec2<f32>, m0: vec2<f32>, c: f32, fx0: f32, fx1: f32, top: f32, bottom: f32, mouth: f32) -> Sheet {
  let k = i32(cell(c) + 0.5);
  let amp = cell(c + 1.0);
  if (k < 5 || amp < 0.03) { return s0; }
  let span = (bottom - top) / 13.0;
  let y0 = bottom - (f32(k) * 0.5 - 2.5) * span + select(0.3, 0.15, (k % 2) == 1) * span;
  let ends = strip_ends(k, fx0, fx1, mouth);
  let to = vec2<f32>(clamp(m0.x - 0.03, ends.x + 0.01, ends.y - 0.01), y0 + 0.006);
  let ba = to - m0;
  let h = clamp(dot(p - m0, ba) / dot(ba, ba), 0.0, 1.0);
  let bow = vec2<f32>(0.012 * sin(PI * h) * (0.6 + 0.4 * sin(u.time * 0.7 + c)), 0.0);
  let d = length(p - m0 - ba * h - bow) - 0.0017;
  var o = s0;
  let a = (1.0 - smoothstep(-o.px, o.px, d)) * clamp(amp * 3.0, 0.0, 1.0) * 0.9;
  o.col = mix(o.col, 0.93, a);
  o.warm = mix(o.warm, 1.0, a);
  return o;
}

fn rug(s0: Sheet, p: vec2<f32>, c: vec2<f32>, w: f32) -> Sheet {
  var s = s0;
  let d = sd_box(p, c, vec2<f32>(w, 0.012)) - 0.003;
  s = shade(s, d - 0.002);
  s = layw(s, p, cut(p, d, 61.0), 0.6, 1.0, 61.0);
  // the felt's border and its horn scrolls, cut in dark felt
  let inner = abs(sd_box(p, c, vec2<f32>(w - 0.012, 0.006))) - 0.0016;
  s = lay(s, p, inner, 0.22, 62.0);
  let scroll = abs(length(vec2<f32>(fract((p.x - c.x) / 0.022) - 0.5, (p.y - c.y) / 0.022 * 2.2)) - 0.25) - 0.06;
  s = lay(s, p, max(scroll * 0.022, sd_box(p, c, vec2<f32>(w - 0.02, 0.004))), 0.3, 63.0);
  return s;
}

fn track(px: vec2<f32>, tw: f32) -> f32 {
  let y = px.y / u.size.y;
  let i = clamp(y * u.grid.x, 0.0, u.grid.x - 1.0);
  let wd = fld(vec2<f32>(i + 0.5, 0.5)).x;
  let c = tw * 0.52;
  let inner = tw * 0.36;
  let x = abs(px.x - c) / inner;
  let clear = 1.0 - smoothstep(wd - 0.02, wd + 0.02, x);
  var t = mix(0.05, 0.9, clear);
  // the border between the track and the picture: an unexposed hairline
  t = mix(t, 0.12, smoothstep(tw * 0.9, tw * 0.95, px.x));
  return t;
}

// The print, toned: the cards and papers keep their own colours, faded, as a tinted print of the time keeps
// them; slate-blue card at warmth 0, cream cartridge paper at 1, the second singer's madder-red card at 2, the
// blacks a warm brown-black.
fn print_rgb(v: f32, warm: f32) -> vec3<f32> {
  let cool = vec3<f32>(0.84, 0.91, 1.02);
  let hot = vec3<f32>(1.06, 0.97, 0.79);
  let red = vec3<f32>(1.16, 0.74, 0.58);
  let tint = select(mix(hot, red, clamp(warm - 1.0, 0.0, 1.0)), mix(cool, hot, clamp(warm, 0.0, 1.0)), warm <= 1.0);
  let c = v * tint;
  // the shadows warm toward sepia, the whites never quite paper-white
  let dark = vec3<f32>(0.07, 0.05, 0.035) * (1.0 - v);
  return clamp(c + dark, vec3<f32>(0.0), vec3<f32>(0.985, 0.965, 0.92));
}

// A finger held on the ground: the steppe hums under it, rings of cotton thread spreading over the card at
// kargyraa's pulse, laid flat in the ground's perspective, and the card pressed a little round the finger.
fn hum(s0: Sheet, p: vec2<f32>, c: f32) -> Sheet {
  let amp = cell(c + 2.0);
  if (amp < 0.02) { return s0; }
  let at = vec2<f32>(cell(c), cell(c + 1.0));
  let q = (p - at) * vec2<f32>(1.0, 2.6);
  let r = length(q);
  if (r > 0.16) { return s0; }
  var o = shade(s0, r - 0.02);
  for (var i = 0; i < 3; i = i + 1) {
    let g = fract(u.time * 0.9 + f32(i) / 3.0);
    let ri = 0.025 + 0.13 * g;
    let d = abs(r - ri) - 0.0016;
    let a = (1.0 - smoothstep(-o.px, o.px, d)) * clamp(amp * 1.6, 0.0, 1.0) * (1.0 - g) * 0.85;
    o.col = mix(o.col, 0.93, a);
    o.warm = mix(o.warm, 1.0, a);
  }
  return o;
}

fn backdrop(px0: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let frame = u.p0.x;
  let still = u.p0.y;
  // the gate's weave: the whole frame shifts a hair, a new way each frame
  let weave = (1.0 - still) * vec2<f32>(hash2(vec2<f32>(frame, 1.3)) - 0.5, hash2(vec2<f32>(frame, 7.1)) - 0.5) * 1.2;
  let px = px0 + weave;
  let hpx = u.size.y;
  let p = px / hpx;
  let tw = max(u.size.x * 0.09, 18.0);
  let x0 = (tw * 1.05) / hpx;
  let x1 = u.size.x / hpx;
  let w = x1 - x0;
  var col = 0.0;
  var warm = 0.5;
  if (px.x < tw) {
    col = track(px, tw);
  } else {
    let hz = u.p0.z;
    let top = u.p0.w;
    var s = Sheet(0.58, 0.12, 1.0 / hpx);
    // the sky card, brighter where the lamps meet
    s.col = 0.6 + 0.06 * (1.0 - length((p - vec2<f32>(x0 + w * 0.5, 0.3)) * vec2<f32>(1.2, 1.0))) + paper(p, 0.0);
    s = clouds(s, p, x0, w, hz);
    s = combs(s, p, x0 + 0.018, x1 - 0.018, top, hz - 0.07, x0 + w * 0.37);
    s = ground(s, p, hz, x0, w);
    s = yurt(s, p, vec2<f32>(x0 + w * 0.14, hz + 0.045), 0.05);
    s = horse(s, p, vec2<f32>(x0 + w * 0.86, hz + 0.075), 0.075);
    s = hum(s, p, 56.0);
    s = hum(s, p, 59.0);
    s = rug(s, p, vec2<f32>(x0 + w * 0.58, 0.945), w * 0.4);
    s = singer(s, p, vec2<f32>(x0 + w * 0.8, 0.94), 0.15, 50.0, u.p1.y);
    s = singer(s, p, vec2<f32>(x0 + w * 0.4, 0.955), 0.23, 45.0, u.p1.x);
    s = thread(s, p, vec2<f32>(x0 + w * 0.8 - 0.15 * 0.14, 0.94 - 0.15 * 0.62), 53.0, x0 + 0.018, x1 - 0.018, top, hz - 0.07, x0 + w * 0.37);
    s = thread(s, p, vec2<f32>(x0 + w * 0.4 - 0.23 * 0.14, 0.955 - 0.23 * 0.62), 48.0, x0 + 0.018, x1 - 0.018, top, hz - 0.07, x0 + w * 0.37);
    // grass at the foot of the frame, a new cut-out every other frame as the wind leans it
    let lean_g = 0.004 * sin(floor(u.time * 12.0) * 0.4) * (0.5 + 0.5 * sin(u.time * 0.11));
    let gx = p.x + lean_g * (0.985 - p.y) * 60.0;
    let g = 0.985 - 0.02 * pow(noise2(vec2<f32>(gx * 140.0, 2.0)), 3.0) * 1.5 - 0.006 * noise2(vec2<f32>(gx * 31.0, 5.0));
    s = layw(s, p, cut(p, g - p.y, 71.0), 0.16, 0.8, 71.0);
    col = s.col;
    warm = s.warm;
  }
  // the lens and the print: a soft vignette, the frame's flicker (small: no flash), its grain, a speck
  let v = length((px0 / u.size - 0.5) * vec2<f32>(0.9, 1.1));
  col *= 1.0 - 0.28 * sq(v);
  col *= 1.0 + (1.0 - still) * 0.012 * (hash2(vec2<f32>(frame, 3.3)) - 0.5);
  let gr = hash2(floor(px0 * 0.7) + vec2<f32>(frame * 13.1, frame * 7.7)) - 0.5;
  col += gr * 0.07 * (0.35 + col * (1.0 - col) * 2.0);
  let speck = hash2(vec2<f32>(frame, 11.0));
  if (speck > 0.93 && still < 0.5) {
    let sc = vec2<f32>(hash2(vec2<f32>(frame, 12.0)), hash2(vec2<f32>(frame, 13.0))) * u.size;
    col *= 0.4 + 0.6 * smoothstep(1.0, 3.0, length(px0 - sc));
  }
  col = clamp(col, 0.0, 1.0);
  return vec4<f32>(print_rgb(col, warm), 1.0);
}
