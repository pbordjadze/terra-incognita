// The figures cut for the sheet (with cut.wgsl, which they're appended to): the lock keeper, the herons,
// the barques, the keepers' gauge drawn large in its own circle as an engineer's plate draws a detail,
// and the ring a finger leaves. Each is cut as the Épinal block cut figures: a few big flat pieces, each
// its own stencil's colour, a key line wherever two pieces meet (press.wgsl draws it from the pieces).

// the lock keeper: blue smock, red cap, his back to the beam's end; while a boat waits on his gate he
// waves his free arm over his head for the reader's finger. k: his scale (about 1.3 units tall at 2.1)
fn keeper(h: ptr<function, Hit>, p: vec2<f32>, foot: vec2<f32>, k: f32, px: f32, t: f32, open: f32) {
  let q = (p - foot) / k;
  if (abs(q.x) > 0.32 || q.y < -0.03 || q.y > 0.78) { return; }
  let pk = px / k;
  let push = 0.06 * (1.0 - open);
  let sway = 0.015 * sin(t * 3.0);
  // clogs and trousers
  let legs = min(segd(q, vec2<f32>(-0.05, 0.02), vec2<f32>(-0.02, 0.22)), segd(q, vec2<f32>(0.06, 0.02), vec2<f32>(0.03, 0.22)));
  if (legs < 0.036) { put(h, WOOD, 0.95, 110.0, 0.0); }
  if (q.y < 0.035 && (abs(q.x + 0.06) < 0.05 || abs(q.x - 0.07) < 0.05)) { put(h, MUDM, 1.0, 110.5, 0.0); }
  // the smock, wide at the hem, its folds cut
  let sh = vec2<f32>(push + sway, 0.46);
  let body = segd(q, vec2<f32>(0.0, 0.24), sh);
  let hem = 0.085 + 0.04 * clamp((0.36 - q.y) / 0.14, 0.0, 1.0);
  if (body < hem) { put(h, WATER, 1.0, 111.0, rep(q.x - q.y * 0.2, 0.06, 0.006, pk) * 0.5 * step(q.y, 0.4)); }
  // one arm back on the beam, the other waving
  let arm1 = segd(q, sh + vec2<f32>(0.03, -0.03), vec2<f32>(0.2, 0.4));
  if (arm1 < 0.032) { put(h, WATER, 1.0, 112.0, 0.0); }
  let wave = (1.0 - open) * sin(t * 6.0);
  let hand = sh + vec2<f32>(-0.13 + 0.07 * wave, 0.25);
  let arm2 = segd(q, sh + vec2<f32>(-0.03, -0.02), hand);
  if (arm2 < 0.032) { put(h, WATER, 1.0, 112.5, 0.0); }
  if (length(q - hand) < 0.035) { put(h, PAPER, 0.0, 113.5, 0.0); }
  // his face, his moustache, the red bonnet
  let hc = sh + vec2<f32>(-0.01, 0.1);
  let hd = length(q - hc);
  if (hd < 0.065) { put(h, PAPER, 0.0, 113.0, step(abs(q.y - hc.y + 0.02), 0.008) * step(abs(q.x - hc.x + 0.02), 0.03)); }
  let cap = length((q - hc - vec2<f32>(0.0, 0.045)) * vec2<f32>(1.0, 1.5));
  if (cap < 0.075 && q.y > hc.y + 0.03) { put(h, HULL, 1.0, 114.0, 0.0); }
}

// a grey heron as the sheets cut birds: blue-grey back and wing, a white neck, the black plume, a yellow
// bill, long legs; walking (`stride`) or standing. Foot at b, k its scale, face +1 right
fn heron(h: ptr<function, Hit>, p: vec2<f32>, b: vec2<f32>, k: f32, face: f32, px: f32, t: f32) {
  let q = (p - b) / k * vec2<f32>(face, 1.0);
  if (abs(q.x) > 0.75 || q.y < -0.05 || q.y > 1.6) { return; }
  let pk = px / k;
  let s = 0.07 * sin(t * 2.4);
  // long legs, the near one stepping
  let leg = min(segd(q, vec2<f32>(-0.08 + s, 0.0), vec2<f32>(-0.04, 0.58)), segd(q, vec2<f32>(0.08 - s, 0.0), vec2<f32>(0.02, 0.58)));
  if (leg < 0.035) { put(h, WOOD, 0.95, 120.0, 0.0); }
  // the back, grey, hatched as the block cut grey; the tail dropping behind
  let c = q - vec2<f32>(-0.04, 0.74);
  let rot = vec2<f32>(c.x * 0.94 + c.y * 0.34, -c.x * 0.34 + c.y * 0.94);
  let body = length(rot * vec2<f32>(1.0 / 0.36, 1.0 / 0.19));
  if (body < 1.0) { put(h, WATER, 0.3, 121.0, rep(q.x + q.y, 0.07, 0.01, pk) * 0.5); }
  // the folded wing over it, slate blue, its long quills black at the tail
  let wing = length((rot - vec2<f32>(-0.06, 0.03)) * vec2<f32>(1.0 / 0.3, 1.0 / 0.12));
  if (wing < 1.0) {
    let quill = step(rot.x, -0.2);
    put(h, select(WATER, HULL, quill > 0.5), select(1.0, 0.0, quill > 0.5), 121.5, quill);
  }
  // the neck, white and long, its black streak down the front
  let n0 = vec2<f32>(0.2, 0.8);
  let n1 = vec2<f32>(0.24, 1.3);
  let neck = segd(q, n0, n1);
  if (neck < 0.075) { put(h, PAPER, 0.0, 122.0, band(segd(q, n0 + vec2<f32>(0.05, 0.0), n1 + vec2<f32>(0.05, 0.0)), 0.012, pk) * step(q.x, 0.29)); }
  let head = length((q - vec2<f32>(0.25, 1.36)) * vec2<f32>(1.0, 1.25));
  if (head < 0.085) { put(h, PAPER, 0.0, 122.5, 0.0); }
  // the dagger bill and the black plume back from the eye
  let bill = segd(q, vec2<f32>(0.3, 1.36), vec2<f32>(0.66, 1.3));
  if (bill < 0.034 - 0.05 * max(q.x - 0.3, 0.0)) { put(h, SUN, 0.35, 123.0, 0.0); }
  if (segd(q, vec2<f32>(0.24, 1.42), vec2<f32>(-0.1, 1.46)) < 0.026) { put(h, HULL, 0.0, 124.0, 1.0); }
  if (length(q - vec2<f32>(0.28, 1.38)) < 0.02) { put(h, HULL, 0.0, 125.0, 1.0); }
}

// a heron in flight, neck drawn in and legs trailing, its wings beating slow: the mud's warning
fn heron_flying(h: ptr<function, Hit>, p: vec2<f32>, b: vec2<f32>, k: f32, face: f32, px: f32, t: f32) {
  let q = (p - b) / k * vec2<f32>(face, 1.0);
  if (abs(q.x) > 0.9 || abs(q.y) > 0.8) { return; }
  let beat = sin(t * 3.2);
  let body = length((q - vec2<f32>(0.0, 0.0)) * vec2<f32>(1.0, 3.0));
  if (body < 0.3) { put(h, WATER, 0.3, 126.0, 0.0); }
  let head = length(q - vec2<f32>(0.33, 0.04));
  if (head < 0.07) { put(h, PAPER, 0.0, 126.5, 0.0); }
  if (segd(q, vec2<f32>(0.38, 0.04), vec2<f32>(0.6, 0.0)) < 0.022) { put(h, SUN, 0.4, 126.7, 0.0); }
  if (segd(q, vec2<f32>(-0.28, -0.02), vec2<f32>(-0.75, -0.06)) < 0.02) { put(h, WOOD, 0.95, 126.8, 0.0); }
  // the near wing, broad, its tip black, beating
  let tip = vec2<f32>(-0.1, 0.62 * beat);
  let wd = segd(q, vec2<f32>(0.02, 0.0), tip);
  if (wd < 0.13 - 0.06 * clamp(length(q) / 0.6, 0.0, 1.0)) {
    put(h, select(SKY, HULL, length(q - tip) < 0.16), select(1.0, 0.0, length(q - tip) < 0.16), 127.0, select(0.0, 1.0, length(q - tip) < 0.16));
  }
}

// ---- the gauge, drawn large ----

// the detail circle, up in the sky over the long pound, and the scale it's drawn at (units a metre)
const GC: vec2<f32> = vec2<f32>(3.15, 8.75);
const GR: f32 = 1.42;
const GK: f32 = 3.0;
// the level at its middle: a lockful and a half below the mud at its foot, six and a half above at its top
const GMID: f32 = 20.82;
const FILLM: f32 = 0.11198;

// the keepers' staff on the long pound's wall at the top gate, drawn large: one bold mark a lockful, its
// foot red below the mud line. Each lockful drawn into the flight takes the water down a mark.
fn gauge(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let d = length(p - GC);
  // the leader from the circle down to the staff it draws, as plates point a detail at its place
  let foot = vec2<f32>(xg(8.0) + 0.17, ys(RISE + 1.6));
  let lead = GC + normalize(foot - GC) * (GR + 0.1);
  if (d > GR + 0.1) {
    let ld = segd(p, lead, foot);
    if (ld < 0.02 && p.y > foot.y) { (*h).ink = max((*h).ink, band(ld, 0.014, px)); }
    if (length(p - foot) < 0.05) { put(h, HULL, 1.0, 159.0, band(length(p - foot) - 0.05, 0.012, px)); }
    return;
  }
  // the frame: a double ring, paper between
  if (d > GR) {
    put(h, PAPER, 0.0, 150.0, band(d - GR, 0.03, px) + band(d - GR - 0.1, 0.014, px));
    return;
  }
  let lv = C[52].x + 20.55;
  let z = GMID + (p.y - GC.y) / GK;
  let u = (z - 20.55) / FILLM;
  let lap = 0.012 * sin(p.x * 11.0 + t * 2.4) + 0.008 * sin(p.x * 23.0 - t * 3.1);
  let wet = z < lv + lap;
  // the wall the staff is fixed to, its courses, and the sky over the water
  let wall = p.x > GC.x + 0.48;
  let staffx = abs(p.x - GC.x - 0.18);
  if (wall) {
    let course = floor(z / 0.12);
    put(h, STONE, select(0.55, 0.9, wet), 151.0, rep(z, 0.12, 0.008, px / GK) * 0.8 + rep(p.x + course * 0.23, 0.42, 0.01, px) * 0.7 + band(p.x - GC.x - 0.48, 0.012, px));
  } else if (z < 20.55 - 0.04) {
    // the mud under the mud line, cracked where the water has left it
    let g = floor(p * vec2<f32>(5.0, 9.0));
    let fr = fract(p * vec2<f32>(5.0, 9.0) + 0.3 * vec2<f32>(hash2(g), hash2(g + 1.7)));
    let crack = select(0.0, max(band(fr.x - 0.5, 0.03, px * 5.0), band(fr.y - 0.5, 0.04, px * 9.0)) * 0.8, !wet);
    put(h, MUDM, 0.9, 157.0, crack + band(z - 20.51, 0.012, px / GK));
  } else if (wet) {
    let below = lv - z;
    let row = floor(below * 12.0);
    let dash = step(0.55, noise2(vec2<f32>(p.x * 5.0 + t * 0.5 * sin(row * 1.7 + 0.4), row)));
    let rip = band(fract(below * 12.0) - 0.5, 0.05, px * 12.0 / GK) * dash;
    put(h, WATER, 0.55 + 0.25 * clamp(below * 2.0, 0.0, 1.0), 152.0, rip * 0.6);
  } else {
    put(h, SKY, 0.25, 153.0, rep(p.y, 0.11, 0.006, px) * 0.25);
  }
  // the staff, standing proud of the wall: white board, a bold E each lockful, red below the mud
  if (staffx < 0.34 && z < 20.55 + 7.2 * FILLM) {
    let left = p.x - (GC.x - 0.16);
    var ink = band(staffx - 0.34, 0.016, px);
    let f = fract(u);
    let bar = step(f, 0.3) * step(left, 0.5);
    let half_ = step(abs(f - 0.65), 0.09) * step(left, 0.28);
    let spine = step(left, 0.12);
    ink = max(ink, max(max(bar, half_), spine) * step(0.0, u));
    if (u < 0.0) { put(h, HULL, 1.0, 154.0, ink); }
    else { put(h, PAPER, 0.0, 155.0, ink); }
  }
  // the pound in its mud: a heron walks in over it, drawn large with the staff
  let herons = C[49].y;
  if (herons > 0.0 && p.x < GC.x - 0.17) {
    let hb = vec2<f32>(GC.x - mix(2.0, 0.82, herons), GC.y - (GMID - 20.51) * GK);
    heron(h, p, hb, 0.92, 1.0, px, t * min(herons * 3.0, 1.0) + 2.0 * herons);
  }
  // the waterline itself, inked hard
  if (!wall) { (*h).ink = max((*h).ink, band(z - lv - lap, 0.012, px / GK)); }
}

// ---- a finger's answer ----

// where a finger came down: a gate's keeper answers with a glint; anywhere else, the rings of a drop
fn touch_ring(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  let tc = C[51];
  let age = tc.z;
  if (age > 0.9) { return; }
  let q = p - tc.xy;
  let d = length(q);
  if (d > 1.2) { return; }
  let a = age / 0.9;
  let r1 = 0.14 + 0.95 * sqrt(a);
  let w = 0.035 * (1.0 - a) + 0.01;
  let ang = atan2(q.y, q.x);
  let cut = step(0.25, fract(ang * 9.0 / (2.0 * PI) + age));
  let ring = max(band(d - r1, w, px), band(d - r1 * 0.55, w * 0.8, px) * step(0.1, a)) * cut;
  (*h).ink = max((*h).ink, ring);
  if (tc.w > 0.5 && age < 0.45) {
    // the glint: a gold star where the gear was taken
    let ray = band(fract(ang * 8.0 / (2.0 * PI)) - 0.5, 0.18, 0.06);
    if (d < 0.1 + 0.25 * (1.0 - age / 0.45) * ray) { put(h, LAMP, 0.6, 158.0, band(d - 0.1, 0.012, px)); }
  }
}

// ---- the boats ----

// a barque in side view, its middle on the waterline at the origin, bow toward +x; s its units' scale
fn barque(h: ptr<function, Hit>, p0: vec2<f32>, base: vec2<f32>, k: f32, dir: f32, tilt: f32, look: f32,
          lamp: f32, pc: f32, px: f32, zwy: f32) {
  var p = (p0 - base) / k;
  p.x = p.x * dir;
  let ct = cos(tilt); let st = sin(tilt);
  p = vec2<f32>(ct * p.x - st * p.y, st * p.x + ct * p.y);
  let pxk = px / k;
  if (abs(p.x) > 0.6 || p.y < -0.4 || p.y > 1.15) { return; }
  let L = 0.37;
  let ax = abs(p.x) / L;
  let deck = 0.19 + 0.07 * pow(ax, 4.0);
  let keel = -KEEL * (1.0 - pow(ax, 3.0));
  let in_hull = ax < 1.0 && p.y < deck && p.y > keel;
  let wet = p0.y < zwy;
  if (in_hull) {
    let edge = band(p.y - deck, 0.012, pxk) + band(p.y - keel, 0.012, pxk) + band(ax - 1.0, 0.03, pxk / L);
    let planks = rep(p.y, 0.065, 0.005, pxk) * 0.6;
    if (wet) {
      // below the waterline, seen through the cut water
      put(h, HULL, 0.45, pc, edge + planks * 0.6 + rep(p.y - p.x * 0.3, 0.05, 0.006, pxk) * 0.5);
    } else {
      let stripe = step(abs(p.y - 0.12), 0.028);
      put(h, select(HULL, SAIL, stripe > 0.5), 0.9, pc + 0.1, edge + planks * (1.0 - stripe));
    }
  }
  // the cabin at the stern, its window
  if (p.x > -0.3 && p.x < -0.08 && p.y >= deck - 0.005 && p.y < 0.35) {
    let win = step(abs(p.x + 0.19), 0.04) * step(abs(p.y - 0.28), 0.03);
    let lit = lamp * win;
    if (lit > 0.3) { put(h, LAMP, 1.0, pc + 0.2, 0.0); }
    else { put(h, SAIL, 0.75, pc + 0.2, win + band(p.y - 0.35, 0.012, pxk)); }
  }
  if (p.x > -0.32 && p.x < -0.06 && p.y >= 0.35 && p.y < 0.38) { put(h, HULL, 1.0, pc + 0.25, 0.0); }
  // the rudder and the tiller at the stern
  if (segd(p, vec2<f32>(-0.39, 0.2), vec2<f32>(-0.45, -0.12)) < 0.02) { put(h, WOOD, 0.9, pc + 0.3, 0.0); }
  // the mast, the lateen yard with its sail furled along it, the pennant
  let mb = vec2<f32>(0.08, deck);
  let mt = vec2<f32>(0.08 + 0.01 * sin(look * 6.0), 0.95);
  if (segd(p, mb, mt) < 0.016) { put(h, WOOD, 0.9, pc + 0.4, 1.0); }
  let y0 = vec2<f32>(-0.25, 0.42);
  let y1 = vec2<f32>(0.42, 0.98);
  let dy = segd(p, y0, y1);
  if (dy < 0.03) { put(h, SAIL, 0.85, pc + 0.5, rep(dot(p - y0, vec2<f32>(0.73, 0.68)), 0.06, 0.006, pxk) * 0.8); }
  let fl = p - mt;
  let wave = 0.02 * sin(fl.x * 25.0 + look * 20.0);
  if (fl.x < 0.0 && fl.x > -0.2 && abs(fl.y - wave + 0.03) < 0.035 * (1.0 + fl.x / 0.2)) { put(h, HULL, 1.0, pc + 0.6, 0.0); }
  // the bargee at the tiller
  let mq = p - vec2<f32>(-0.36, deck);
  if (segd(mq, vec2<f32>(0.0, 0.0), vec2<f32>(0.0, 0.13)) < 0.025) { put(h, SKY, 1.0, pc + 0.7, 0.0); }
  if (length(mq - vec2<f32>(0.0, 0.17)) < 0.03) { put(h, PAPER, 0.0, pc + 0.75, 1.0); }
  if (length((mq - vec2<f32>(0.0, 0.2)) * vec2<f32>(1.0, 1.6)) < 0.032 && mq.y > 0.195) { put(h, HULL, 1.0, pc + 0.8, 0.0); }
  // a lantern at night, on the mast
  if (lamp > 0.05) {
    let lq = p - vec2<f32>(0.08, 0.55);
    let lr = length(lq);
    if (lr < 0.04) { put(h, LAMP, 1.0, pc + 0.9, band(lr - 0.04, 0.008, pxk)); }
    else if (lr < 0.04 + 0.18 * lamp && fract(atan2(lq.y, lq.x) * 1.6) < 0.25) { put(h, LAMP, 0.35 * lamp, pc + 0.95, 0.0); }
  }
}
