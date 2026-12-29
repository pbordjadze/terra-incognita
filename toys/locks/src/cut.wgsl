// The cut-outs: the staircase as an engineer's plate draws a lock, cut through along its length (a coupe),
// so every chamber's water stands at its true height beside the next: the basin low on the left, the
// eight chambers climbing to the right, the long pound at the top. Behind the cut, the far country: the
// plain, Béziers on its hill, the Montagne Noire where the water comes from and the sun crossing the sky.
// Each pixel says which piece it shows and what it's made of, for the press (press.wgsl), which pulls the
// key line from the pieces' edges and lays each stencil's colour by the material:
//   r = material / 15, g = shade (how much colour the stencil brush leaves), b = piece (hashed),
//   a = the woodblock's own marks cut inside a piece (joints, planks, ripples, hatching).
// The projection is view.rs's: s metres along the flight to x, z metres high to y (sheet units, y up).

const G0: f32 = -3.95;
const CW: f32 = 0.86;
const ZY0: f32 = -7.0;
const KZ: f32 = 0.56;
const STEP: f32 = 2.6875;
const RISE: f32 = 21.5;
const PITCH: f32 = 37.5;
const FB: f32 = 0.55;
const MUD: f32 = 20.55;
// the pound's bed as drawn: a laden barque's keel touches it when the pound sinks to its mud
const BED: f32 = 20.19;
const KEEL: f32 = 0.2;
// a gate's half thickness, the pound's and basin's surface seen running back (units)
const GW: f32 = 0.075;
const PL: f32 = 0.7;
const HORIZON: f32 = 6.3;
const PI: f32 = 3.14159265;

const PAPER: f32 = 0.0;
const SKY: f32 = 1.0;
const GRASS: f32 = 2.0;
const STONE: f32 = 3.0;
const FACE: f32 = 4.0;
const WATER: f32 = 5.0;
const FOAM: f32 = 6.0;
const WOOD: f32 = 7.0;
const HULL: f32 = 8.0;
const SAIL: f32 = 9.0;
const MUDM: f32 = 10.0;
const TREE: f32 = 11.0;
const BARK: f32 = 12.0;
const SUN: f32 = 13.0;
const LAMP: f32 = 14.0;
const HERON: f32 = 15.0;

struct Hit { mat: f32, shade: f32, piece: f32, ink: f32 };

fn put(h: ptr<function, Hit>, m: f32, sh: f32, pc: f32, ink: f32) {
  (*h).mat = m; (*h).shade = sh; (*h).piece = pc; (*h).ink = ink;
}

// the state, read once a pixel into private memory (rows: regions, gates, boats, the day)
var<private> C: array<vec4<f32>, 64>;
fn load() {
  for (var i = 0; i < 10; i = i + 1) { C[i] = fld(vec2<f32>(f32(i) + 0.5, 0.5)); }
  for (var i = 0; i < 9; i = i + 1) { C[16 + i] = fld(vec2<f32>(f32(i) + 0.5, 1.5)); }
  for (var i = 0; i < 16; i = i + 1) { C[32 + i] = fld(vec2<f32>(f32(i) + 0.5, 2.5)); }
  for (var i = 0; i < 3; i = i + 1) { C[48 + i] = fld(vec2<f32>(f32(i) + 0.5, 3.5)); }
}
fn cell(c: f32, r: f32) -> vec4<f32> {
  let i = clamp(i32(r) * 16 + i32(c), 0, 63);
  return C[i];
}
fn hstep(k: f32) -> f32 { return k * STEP; }
fn ys(z: f32) -> f32 { return ZY0 + z * KZ; }
fn zs(y: f32) -> f32 { return (y - ZY0) / KZ; }
fn xg(g: f32) -> f32 { return G0 + CW * g; }
// a region's floor and the top of its walls (m)
fn floorz(r: f32) -> f32 {
  if (r < 0.5) { return -2.5; }
  if (r > 8.5) { return BED; }
  return hstep(r - 1.0) - 2.6;
}
fn copz(r: f32) -> f32 {
  if (r < 0.5) { return 0.6; }
  if (r > 8.5) { return RISE + 0.8; }
  return hstep(r) + FB;
}
fn level(r: f32) -> f32 { return cell(r, 0.0).x; }
// a line `w` wide at distance d: 1 on it, 0 off, a pixel's softness
fn band(d: f32, w: f32, px: f32) -> f32 { return clamp((w - abs(d)) / px + 0.5, 0.0, 1.0); }
// a repeating cut every `period`, `w` wide
fn rep(v: f32, period: f32, w: f32, px: f32) -> f32 {
  let f = fract(v / period + 0.5) - 0.5;
  return band(f * period, w, px);
}
fn segd(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a; let ba = b - a;
  let t = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * t);
}

// where a boat s metres along sits across the sheet, and how far back its queue has it
fn depth_of(s: f32) -> f32 { return max(max((-17.0 - s) / 25.0, (s - 317.0) / 25.0), 0.0); }
fn bx(s: f32) -> f32 {
  let k = CW / PITCH;
  if (s < -17.0) { return G0 - 17.0 * k - 0.48 * depth_of(s); }
  if (s > 317.0) { return xg(8.0) + 17.0 * k + 0.4 * depth_of(s); }
  return G0 + s * k;
}

// ---- the far country ----

fn skyline(x: f32) -> f32 {
  // the plain to the left, Béziers' hill, the Montagne Noire rising to the right
  let hx = (x + 2.0) / 0.9;
  let hill = 0.5 * exp(-hx * hx);
  let mont = 0.75 * smoothstep(-0.5, 3.5, x) + 0.16 * sin(x * 1.7 + 0.6) * smoothstep(-0.5, 2.0, x);
  return HORIZON + 0.05 * sin(x * 3.1) + hill + mont;
}

fn sky(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let sun = cell(0.0, 3.0).w;
  let end = cell(2.0, 3.0);
  let night = cell(1.0, 3.0).x;
  // the sky's wash, heavier overhead
  put(h, SKY, clamp((p.y - HORIZON) / 2.6, 0.12, 1.0), 1.0, rep(p.y, 0.11, 0.006, px) * 0.25 * step(9.4, p.y));
  // the evening's glow along the hills as the sun goes down, cut as long bars
  let glow = smoothstep(0.72, 1.0, sun);
  if (glow > 0.0 && p.y < HORIZON + 0.2 + 2.0 * glow) {
    let v = (p.y - HORIZON) / (0.2 + 2.0 * glow);
    if (step(v, 0.75) + step(0.55, fract(p.y * 4.0 + 0.3 * sin(p.x))) * step(v, 1.0) > 0.5) {
      put(h, SUN, 0.2 * v, 3.0, 0.0);
    }
  }
  // scalloped clouds, cut round in the block
  for (var i = 0; i < 2; i = i + 1) {
    let fi = f32(i);
    let c = vec2<f32>(-3.0 + fi * 5.2 + 0.25 * sin(t * 0.03 + fi), 9.3 - fi * 0.9);
    let q = (p - c) * vec2<f32>(0.6, 1.5);
    let a = atan2(q.y, q.x);
    let rr = 0.5 + 0.09 * abs(sin(a * 4.0 + fi));
    if (length(q) < rr && q.y > -0.25) { put(h, PAPER, 0.0, 2.0 + fi, 0.0); }
  }
  // the sun: the day's clock, rising on the left and setting behind the Montagne Noire
  let su = clamp(sun, 0.0, 1.25);
  let sc = vec2<f32>(-4.3 + 5.5 * su, HORIZON + 0.3 + 3.4 * sin(PI * clamp(su, 0.0, 1.0)) - max(su - 1.0, 0.0) * 5.0);
  let ds = length(p - sc);
  if (ds < 1.0) {
    let a = atan2(p.y - sc.y, p.x - sc.x);
    let ray = band(fract(a * 16.0 / (2.0 * PI) + 0.25) - 0.5, 0.2, 0.05) * step(0.56, ds) * step(ds, 0.7 + 0.25 * abs(sin(a * 8.0)));
    let low = smoothstep(0.65, 1.0, su);
    if (ds < 0.5) { put(h, SUN, 0.95 - 0.8 * low, 5.0, band(ds - 0.5, 0.025, px)); }
    else if (ray > 0.5 && low < 0.9) { put(h, SUN, 0.75 - 0.6 * low, 5.0, 0.0); }
  }
  // stars once it's dark
  if (night > 0.45) {
    let g = floor(p * 2.2);
    let f = fract(p * 2.2) - 0.5;
    let r = hash2(g);
    if (r > 0.86 && p.y > HORIZON + 0.8) {
      let o = vec2<f32>(hash2(g + 3.1), hash2(g + 7.7)) * 0.5 - 0.25;
      let q = abs(f - o);
      if (min(q.x, q.y) < 0.02 && max(q.x, q.y) < 0.08 * smoothstep(0.45, 0.8, night)) { put(h, LAMP, 0.2, 4.0, 0.0); }
    }
  }
  // a won day: the fireworks the evening gives the boatmen, burst after burst over the hill
  if (end.x == 1.0) {
    for (var i = 0; i < 5; i = i + 1) {
      let fi = f32(i);
      let t0 = 0.6 + fi * 1.05;
      let age = end.y - t0;
      if (age < 0.0 || age > 2.4) { continue; }
      let c = vec2<f32>(-3.4 + fract(fi * 0.618 + 0.2) * 6.0, 8.0 + 1.9 * fract(fi * 0.37 + 0.5));
      let q = p - c;
      let rad = 1.5 * (1.0 - exp(-age * 2.6)) * (0.8 + 0.3 * fract(fi * 0.71));
      let d = length(q);
      let a = atan2(q.y, q.x) + fi;
      let spoke = band(fract(a * 11.0 / (2.0 * PI)) - 0.5, 0.24, 0.04);
      let fade = 1.0 - smoothstep(1.4, 2.4, age);
      // sparks strung along each spoke, dropping a little as they fall
      let spark = step(0.4, fract(d * 3.5 - age * 1.2));
      if (spoke > 0.5 && spark > 0.5 && d < rad && d > rad * (0.3 + 0.3 * smoothstep(0.0, 2.0, age)) && fade > hash2(floor(p * 30.0))) {
        if (i % 2 == 0) { put(h, HULL, 1.0, 6.0 + fi, 0.0); } else { put(h, LAMP, 0.1, 6.0 + fi, 0.0); }
      }
      if (d < 0.05 + 0.04 * (1.0 - fade)) { put(h, LAMP, 0.5, 6.0 + fi, 0.0); }
    }
  }
}

// a plane tree: its foot at b (sheet units), k its scale
fn tree(h: ptr<function, Hit>, p: vec2<f32>, b: vec2<f32>, k: f32, pc: f32, px: f32) {
  let q = (p - b) / k;
  let trunk = abs(q.x + 0.05 * sin(q.y * 2.0)) < 0.13 - 0.02 * q.y && q.y > 0.0 && q.y < 2.0;
  if (trunk) {
    // the plane's bark comes off in patches
    let spot = step(0.55, noise2(q * vec2<f32>(9.0, 4.0) + pc));
    put(h, BARK, 0.5 + 0.5 * spot, pc, band(abs(q.x) - 0.13 + 0.02 * q.y, 0.025, px / k));
  }
  let c = q - vec2<f32>(0.0, 2.35);
  let a = atan2(c.y, c.x);
  let rr = 1.0 + 0.1 * sin(a * 7.0 + pc) + 0.06 * sin(a * 13.0);
  if (length(c * vec2<f32>(0.85, 1.05)) < rr) {
    // the leaves cut as little crescents
    let g = c * 5.0;
    let lc = fract(g) - 0.5;
    let leaf = band(length(lc + vec2<f32>(0.0, 0.18)) - 0.32, 0.05, px * 5.0 / k) * step(lc.y, 0.05) * step(0.3, noise2(floor(g) + pc));
    let shade = 0.65 + 0.35 * step(0.0, -c.x - c.y * 0.6);
    put(h, TREE, shade, pc, leaf * 0.9);
  }
}

fn country(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let top = skyline(p.x);
  if (p.y > top) { sky(h, p, px, t); return; }
  // the Montagne Noire, blue with distance, hatched as the block cuts far hills
  if (p.x > -0.6 && p.y > HORIZON - 0.1 + 0.3 * smoothstep(0.0, 3.0, p.x)) {
    put(h, SKY, 0.8, 8.0, rep(p.y - p.x * 0.4, 0.1, 0.012, px) * 0.6);
    return;
  }
  // Béziers on its hill: the cathedral of Saint-Nazaire, its square tower over the roofs
  let cx = p.x + 2.0;
  let roofs = HORIZON + 0.36 + 0.1 * step(0.5, fract(cx * 3.0)) - 0.25 * cx * cx;
  let tower = abs(cx - 0.05) < 0.16 && p.y < HORIZON + 1.15 + 0.05 * step(0.5, fract(cx * 25.0));
  let nave = cx > 0.05 && cx < 0.6 && p.y < HORIZON + 0.82;
  if ((tower || nave) && p.y > HORIZON - 0.2) {
    let win = step(abs(fract(cx * 12.0) - 0.5), 0.12) * step(abs(p.y - HORIZON - 0.62), 0.06);
    put(h, STONE, 0.85, 9.0, win + rep(p.y, 0.12, 0.008, px) * 0.35);
    return;
  }
  if (abs(cx) < 1.1 && p.y < roofs && p.y > HORIZON - 0.3) {
    let row = floor((p.y - HORIZON) / 0.14);
    put(h, HULL, 0.35 + 0.15 * hash2(vec2<f32>(floor(cx * 6.0 + row * 0.5), row)), 10.0 + row, rep(cx * 6.0 + row * 0.5, 1.0, 0.03, px * 6.0) + rep(p.y - HORIZON, 0.14, 0.01, px));
    return;
  }
  // the plain running back to the river: strips of fields, narrower toward the hills, vines, stubble and
  // fallow, each field's rows cut its own way
  let d = max(HORIZON + 0.1 - p.y, 0.0);
  let strip_v = sqrt(d) * 2.2;
  let strip = floor(strip_v);
  let fx = p.x * (0.5 + 0.12 * strip) + hash2(vec2<f32>(strip, 1.0)) * 7.0;
  let field = floor(fx);
  let kind = hash2(vec2<f32>(field, strip));
  let pc = 11.0 + strip * 7.0 + field;
  let lean = (hash2(vec2<f32>(field, strip + 9.0)) - 0.5) * 1.2;
  let edge = max(band((fract(strip_v + 0.5) - 0.5) / (1.1 / max(sqrt(d), 0.3)), 0.008, px), band(fract(fx) - 0.5, 0.012, px * (0.5 + 0.12 * strip)));
  if (kind < 0.45) {
    // vines: short ticks in rows
    let rows = rep(p.x + lean * p.y, 0.09 + 0.02 * strip, 0.012, px) * step(0.5, fract(p.y * (4.0 + strip * 0.5)));
    put(h, GRASS, 0.35 + 0.04 * strip, pc, rows * 0.8 + edge * 0.7);
  } else if (kind < 0.75) {
    // stubble, hatched across
    put(h, STONE, 0.75, pc, rep(p.y + lean * p.x * 0.2, 0.05 + 0.01 * strip, 0.006, px) * 0.5 + edge * 0.7);
  } else {
    put(h, GRASS, 0.12, pc, edge * 0.7);
  }
}

// ---- the flight in section ----

// earth cut through: the section's diagonal hatching, with stones in it
fn earth(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  // the hill's beds, tilted a little: soil, then marl and limestone in bands
  let bed = p.y * 0.9 - p.x * 0.18 + 0.25 * sin(p.x * 0.7);
  let layer = floor(bed / 2.1);
  let kind = hash2(vec2<f32>(layer, 5.0));
  let hatch = rep(p.x + p.y, 0.16, 0.012, px);
  let g = floor(p * 3.0);
  let f = fract(p * 3.0) - 0.5;
  let stone = band(length(f * vec2<f32>(1.0, 1.6)) - 0.22, 0.03, px * 3.0) * step(0.8, hash2(g));
  let seam = band((fract(bed / 2.1 + 0.5) - 0.5) * 2.1, 0.015, px);
  if (kind < 0.4) { put(h, MUDM, 0.42, 20.0 + layer, max(hatch * 0.45, stone * 0.8) + seam); }
  else if (kind < 0.7) { put(h, STONE, 0.9, 20.0 + layer, rep(bed + 0.03 * sin(p.x * 9.0), 0.22, 0.008, px) * 0.4 + seam); }
  else { put(h, HERON, 0.5, 20.0 + layer, max(rep(p.x - p.y, 0.2, 0.01, px) * 0.4, stone) + seam); }
}

// the masonry the chambers are built of: ashlar courses
fn masonry(h: ptr<function, Hit>, p: vec2<f32>, z: f32, pc: f32, px: f32) {
  let course = floor(z / 0.6);
  put(h, STONE, 0.55, pc, rep(z, 0.6, 0.04, px / KZ) * 0.8 + rep(p.x + course * 0.17, 0.34, 0.012, px) * 0.8);
}

fn water(h: ptr<function, Hit>, p: vec2<f32>, z: f32, zw: f32, pc: f32, px: f32, t: f32, stir: f32) {
  let below = zw - z;
  // under the surface: the cut water, darker as it deepens; a few ripples cut as short dashes
  let row = floor(below / 0.9);
  let dash = step(0.55 - 0.3 * stir, noise2(vec2<f32>(p.x * 4.0 + t * 0.6 * stir * sin(row * 1.7), row)));
  let rip = rep(below + 0.15 * sin(p.x * 6.0 + row), 0.9, 0.05, px / KZ) * dash * step(0.3, below);
  put(h, WATER, clamp(0.5 + below * 0.09, 0.5, 1.0), pc, rip * 0.7 + band(below, 0.045, px / KZ));
}

// a chamber cut through: its floor, its water, the far wall above it and the marks of full and empty
fn chamber(h: ptr<function, Hit>, p: vec2<f32>, r: f32, px: f32, t: f32) {
  let z = zs(p.y);
  let zw = level(r);
  let fl = floorz(r);
  let cp = copz(r);
  if (z < fl - 0.7) { earth(h, p, px); return; }
  if (z < fl) { masonry(h, p, z, 30.0 + r, px); return; }
  let qin = cell(r, 1.0).z;
  let qout = cell(r - 1.0, 1.0).z;
  let stir = clamp(abs(qin) + abs(qout) * 0.5 + cell(r, 0.0).y + cell(r + 1.0, 0.0).y, 0.0, 1.5);
  if (z < zw) {
    water(h, p, z, zw, 40.0 + r, px, t, stir);
    if (z > cp) {
      // more than it can hold: the water heaped over the coping, white where it breaks
      let br = step(0.5, fract((p.x - t * 0.8) * 5.0 + z * 2.0));
      put(h, FOAM, 0.4, 41.0 + r, br * 0.6);
    }
    return;
  }
  if (z < cp) {
    // the far wall: dry stone above the full mark, wet and dark below it, the tide line cut
    let full = hstep(r);
    let wet = step(z, full);
    let course = floor(z / 0.6);
    put(h, select(FACE, HERON, wet > 0.5), 0.35, 50.0 + r + wet * 0.5, rep(z, 0.6, 0.03, px / KZ) * 0.7 + rep(p.x + course * 0.21, 0.4, 0.01, px) * 0.6);
    // the full mark: a cut line along the wall, the boatman's measure
    (*h).ink = max((*h).ink, band(z - full, 0.05, px / KZ) * step(0.5, fract(p.x * 7.0)));
    // the coping stone on top
    if (z > cp - 0.25) { put(h, STONE, 0.3, 52.0 + r, band(z - cp + 0.25, 0.03, px / KZ)); }
  }
}

fn basin(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let z = zs(p.y);
  if (z < -2.5 - 0.7) { earth(h, p, px); return; }
  if (z < -2.5) { masonry(h, p, z, 60.0, px); return; }
  if (z < 0.0) { water(h, p, z, 0.0, 61.0, px, t, 0.3); return; }
  // its surface running back toward the river, the queued boats on it
  let v = (p.y - ys(0.0)) / PL;
  if (v < 1.0) {
    let rip = rep(p.y + 0.02 * sin(p.x * 9.0), 0.07 + 0.05 * v, 0.006, px) * step(0.5, noise2(vec2<f32>(p.x * 3.0 + t * 0.2, floor(p.y / 0.06))));
    put(h, WATER, 0.45 - 0.2 * v, 62.0, rip * 0.7 + band(v, 0.03, px / PL));
    return;
  }
  // the far bank and its reeds
  if (v < 1.25) { put(h, GRASS, 0.75, 63.0, rep(p.x * 1.6, 0.13, 0.01, px * 1.6) * 0.6); }
  let rx = fract(p.x * 3.3) - 0.5;
  let id = floor(p.x * 3.3);
  let top = 0.3 + 0.5 * noise2(vec2<f32>(id, 1.0));
  let yb = ys(0.0) + PL;
  if (p.y > yb && p.y < yb + top && abs(rx + (p.y - yb) * 0.3 * sin(id * 1.7)) < 0.03) { put(h, GRASS, 0.95, 64.0, 0.0); }
}

// the long pound's surface at the top gate: its level, or its bed where a barque sits in the mud
fn pound_y() -> f32 { return max(ys(cell(0.0, 3.0).x), ys(BED) + KEEL); }
// the point the long pound runs back to, toward the Montagne Noire, and where its boats wait
const VP: vec2<f32> = vec2<f32>(4.2, 6.5);
const PFRONT: f32 = 3.75;
const PHALF: f32 = 1.3;

// the long pound: cut through at the top gate, then running back between its plane trees toward the
// mountain. Its water narrows between banks of mud as it's drawn down; the mountain's ripples come down it
fn pound(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let z = zs(p.y);
  let m = cell(0.0, 3.0);
  let z9 = m.x;
  let feed = m.y;
  let y0 = pound_y();
  if (z < BED - 0.7) { earth(h, p, px); return; }
  if (z < BED) { put(h, MUDM, 0.85, 70.0, rep(z, 0.18, 0.01, px / KZ) * 0.5); return; }
  if (p.y < y0) {
    if (z < z9) { water(h, p, z, z9, 71.0, px, t, feed * 0.3); }
    else { put(h, MUDM, 0.95, 70.5, rep(z, 0.08, 0.006, px / KZ) * 0.5); }
    return;
  }
  if (p.y >= VP.y) { return; }
  let v = (p.y - y0) / (VP.y - y0);
  let f = 1.0 - v;
  let cx = mix(PFRONT + 0.4, VP.x, v);
  let uu = (p.x - cx) / (PHALF * f);
  let au = abs(uu);
  let wf = clamp((z9 - MUD) / (RISE - MUD), 0.0, 1.0);
  let ww = 0.1 + 0.78 * wf;
  // the depth into the picture, for the ripples' and cracks' spacing
  let dd = 1.0 / max(f, 0.02);
  if (au < ww * (1.0 + 0.04 * sin(dd * 3.0))) {
    // ripples cut as short dashes, coming down from the mountain's end while it feeds
    let row = floor(dd * 3.0 + t * 0.6 * feed);
    let rip = band(fract(dd * 3.0 + t * 0.6 * feed) - 0.5, 0.06, px * 3.0 * dd * dd / (VP.y - y0)) * step(0.5, noise2(vec2<f32>(uu * 6.0, row)));
    put(h, WATER, 0.4 + 0.25 * v, 72.0, rip * 0.8 + band(v, 0.02, px / (VP.y - y0)));
  } else if (au < 1.0) {
    // the mud the water left, cracked as it dries
    let g = floor(vec2<f32>(uu * 7.0, dd * 4.0));
    let fr = fract(vec2<f32>(uu * 7.0, dd * 4.0) + 0.25 * vec2<f32>(hash2(g), hash2(g + 1.3)));
    let crack = max(band(fr.x - 0.5, 0.04, px * 7.0 / (PHALF * f)), band(fr.y - 0.5, 0.05, px * 4.0 * dd * dd / (VP.y - y0)));
    put(h, MUDM, 0.9, 73.0, crack * 0.75 * step(0.3, hash2(g + 5.0)) + band(au - ww, 0.012 * dd, px / (PHALF * f)) * 0.0);
  } else if (au < 1.08) {
    put(h, STONE, 0.5, 74.0, band(au - 1.0, 0.01, px / (PHALF * f)));
  } else {
    // the towpaths
    put(h, GRASS, 0.7, 75.0, rep(uu * 3.0 + dd, 0.9, 0.04, px * 3.0 / (PHALF * f)) * 0.4 * step(0.6, noise2(vec2<f32>(uu * 4.0, dd * 2.0))));
  }
}

// the plane trees along the long pound's towpaths, far to near
fn pound_trees(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  let y0 = pound_y();
  if (p.x < G0 + 4.0 * CW || p.y < y0) { return; }
  for (var i = 6; i >= 0; i = i - 1) {
    let v = 0.86 - 0.13 * f32(i);
    let f = 1.0 - v;
    let cx = mix(PFRONT + 0.4, VP.x, v);
    let y = y0 + v * (VP.y - y0);
    for (var side = -1.0; side <= 1.0; side = side + 2.0) {
      let b = vec2<f32>(cx + side * PHALF * f * 1.3, y);
      let k = 0.95 * f;
      if (abs(p.x - b.x) < 1.2 * k && p.y > y - 0.05 && p.y < y + 3.5 * k) {
        tree(h, p, b, k, 30.0 + f32(i) + side * 0.25, px);
      }
    }
  }
}

// the staff the keepers read the pound by, at the top gate: its foot painted red up to the mud line
fn staff(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  let x0 = xg(8.0) + 0.17;
  let dx = abs(p.x - x0);
  let z = zs(p.y);
  if (dx > 0.06 || z < BED || z > RISE + 1.6) { return; }
  let ink = band(dx - 0.06, 0.012, px) + rep(z, 0.25, 0.015, px / KZ) * step(dx, 0.025) * step(MUD, z);
  if (z < MUD + 0.05) { put(h, HULL, 0.95, 80.0, ink); }
  else { put(h, PAPER, 0.0, 81.0, ink); }
  if (z > RISE + 1.5) { put(h, WOOD, 0.9, 82.0, 0.0); }
}

// gate g between region g (below) and g + 1 (above): its sill, its leaves, the jets through its paddles,
// and water run over the walls of the chamber above falling down its face
fn gate(h: ptr<function, Hit>, p: vec2<f32>, g: f32, px: f32, t: f32) {
  let x0 = xg(g);
  let dx = p.x - x0;
  let z = zs(p.y);
  let gs = cell(g, 1.0);
  let open = gs.y;
  let q = gs.z;
  let zl = level(g);
  let zu = level(g + 1.0);
  let sill = floorz(g + 1.0);
  let top = copz(g + 1.0);
  // the leaves swing back into the walls as they open: seen from the side they thin to nothing
  let half = GW * (1.0 - open) + 0.012;
  if (abs(dx) < GW + 0.01) {
    if (z < sill && z > floorz(g) - 0.7) { masonry(h, p, z, 90.0 + g, px); }
    else if (z >= sill && z < top + 0.12) {
      if (abs(dx) < half) {
        let hole = step(abs(z - sill - 0.7), 0.25) * step(abs(dx), half * 0.6) * step(0.05, gs.x);
        put(h, WOOD, 0.85 - 0.4 * open, 91.0 + g, rep(z, 0.5, 0.03, px / KZ) * 0.8 + band(abs(dx) - half, 0.012, px) + hole);
      } else if (z < max(zl, zu)) {
        water(h, p, z, max(zl, zu), 40.0 + g, px, t, 0.5);
      }
    }
  }
  // the jets: water from above shooting out of the paddle holes, its reach growing with the head
  if (abs(q) > 0.02) {
    let side = -sign(q);
    let zj = sill + 0.7;
    let zfrom = select(zl, zu, q < 0.0);
    let zto = select(zu, zl, q < 0.0);
    let head = max(zfrom - zj, 0.0);
    let reach = 0.2 + 0.2 * sqrt(head);
    let ex = dx * side - GW;
    if (zj > zto + 0.05) {
      if (ex > 0.0 && ex < reach + 0.1) {
        let u = clamp(ex / reach, 0.0, 1.0);
        let yc = ys(zj) - (ys(zj) - ys(zto)) * u * u;
        let w = 0.03 + 0.06 * min(abs(q), 1.0) * (0.6 + 0.6 * u);
        if (abs(p.y - yc) < w && p.y > ys(zto) - 0.02) {
          put(h, FOAM, 0.35, 95.0 + g, rep(ex * 3.0 - t * 2.5 + p.y, 0.12, 0.02, px * 3.0) * 0.8);
        }
      }
      // where it lands: a boil on the lower water
      let lx = reach * side + x0 + side * GW;
      let b = length(vec2<f32>((p.x - lx) * 1.4, (p.y - ys(zto)) * 2.5));
      if (b < 0.22 + 0.2 * min(abs(q), 1.0) && p.y < ys(zto) + 0.08) {
        put(h, FOAM, 0.4, 96.0 + g, rep(b - t * 0.8, 0.09, 0.012, px) * 0.8);
      }
    } else if (ex > -0.02 && ex < 0.6) {
      // under water: the paddles' rush boils up through it
      let b = length(vec2<f32>((ex - 0.25) * 1.5, (p.y - ys(zto)) * 3.0));
      if (b < 0.2 + 0.25 * min(abs(q), 1.0) && p.y < ys(zto) + 0.06) {
        put(h, FOAM, 0.4, 96.0 + g, rep(b - t * 0.8, 0.09, 0.012, px) * 0.8);
      }
    }
  }
  // the chamber above running over its walls: a curtain falling down the gate's face to the water below
  let spill = cell(g + 1.0, 0.0).y;
  if (spill > 0.01 && g + 1.0 <= 8.0) {
    let w = 0.1 + 0.18 * min(spill, 1.0);
    let ex = -dx - GW;
    if (ex > -0.02 && ex < w && z < top + 0.15 && z > zl - 0.05) {
      let streak = noise2(vec2<f32>(p.x * 40.0, floor(p.y * 3.0 + t * 3.0)));
      let fall = fract(p.y * 3.0 + t * 3.0 + 2.0 * noise2(vec2<f32>(p.x * 30.0, 0.0)));
      put(h, select(FOAM, WATER, streak > 0.6), 0.3, 97.0 + g, band(fall - 0.5, 0.035, px * 3.0) * 0.7 * step(0.45, streak) + band(ex - w, 0.01, px));
    }
    if (abs(p.y - ys(zl)) < 0.07 && ex > -0.02 && ex < 0.35) { put(h, FOAM, 0.4, 98.0 + g, rep(p.x * 8.0 - t, 0.5, 0.1, px * 8.0)); }
  }
}

// above the coping: each gate's balance beam and paddle rack, and the keeper at the gate a boat waits at
fn gear(h: ptr<function, Hit>, p: vec2<f32>, g: f32, px: f32, t: f32) {
  let x0 = xg(g);
  let gs = cell(g, 1.0);
  let rods = gs.x; let open = gs.y; let waited = gs.w;
  let yt = ys(copz(g + 1.0)) + 0.12;
  // the beam over the coping of the chamber above; swung back with the gate it seems shorter
  let len = 0.62 * (1.0 - 0.55 * open);
  let nod = 0.05 * waited * max(sin(t * 3.0), 0.0) * (1.0 - open);
  let a = vec2<f32>(x0, yt + 0.06);
  let b = vec2<f32>(x0 + len, yt + 0.02 - nod);
  let d = segd(p, a, b);
  if (d < 0.045) { put(h, select(WOOD, HULL, waited > 0.5), 0.95, 100.0 + g, band(d - 0.045, 0.012, px)); }
  // the paddle rack rises as the paddle is wound up, the windlass on top
  let ry1 = yt + 0.18 + 0.32 * rods;
  if (abs(p.x - x0) < 0.022 && p.y > yt - 0.1 && p.y < ry1) { put(h, WOOD, 0.4, 102.0 + g, rep(p.y, 0.04, 0.006, px) * 0.8); }
  let cap = length(vec2<f32>(p.x - x0, (p.y - ry1) * 1.4));
  if (cap < 0.05) { put(h, FACE, 1.0, 103.0 + g, band(cap - 0.05, 0.01, px)); }
  if (waited > 0.5) { keeper(h, p, vec2<f32>(x0 + len + 0.06, yt - 0.12), px / 1.5, t, open); }
}

// the lock keeper: blue smock, red cap, his hands on the beam's end
fn keeper(h: ptr<function, Hit>, p: vec2<f32>, foot: vec2<f32>, px: f32, t: f32, open: f32) {
  let q = (p - foot) / 1.5;
  if (abs(q.x) > 0.3 || q.y < -0.02 || q.y > 0.62) { return; }
  let lean = 0.05 * (1.0 - open) + 0.02 * sin(t * 3.0);
  let legs = min(segd(q, vec2<f32>(-0.03, 0.0), vec2<f32>(0.0, 0.2)), segd(q, vec2<f32>(0.05, 0.0), vec2<f32>(0.02, 0.2)));
  if (legs < 0.022) { put(h, WOOD, 0.95, 110.0, 0.0); }
  let body = segd(q, vec2<f32>(0.01, 0.2), vec2<f32>(-lean, 0.42));
  if (body < 0.06) { put(h, SKY, 1.0, 111.0, rep(q.y, 0.06, 0.006, px) * 0.4); }
  let arm = segd(q, vec2<f32>(-lean, 0.38), vec2<f32>(-0.12, 0.3));
  if (arm < 0.02) { put(h, SKY, 1.0, 112.0, 0.0); }
  let head = length(q - vec2<f32>(-lean - 0.01, 0.48));
  if (head < 0.045) { put(h, PAPER, 0.0, 113.0, band(head - 0.045, 0.01, px)); }
  let cap = length((q - vec2<f32>(-lean, 0.525)) * vec2<f32>(1.0, 1.6));
  if (cap < 0.05 && q.y > 0.51) { put(h, HULL, 1.0, 114.0, 0.0); }
}

fn heron(h: ptr<function, Hit>, p: vec2<f32>, b: vec2<f32>, k: f32, face: f32, px: f32, t: f32) {
  let q = (p - b) / k * vec2<f32>(face, 1.0);
  if (abs(q.x) > 0.7 || q.y < -0.05 || q.y > 1.4) { return; }
  let step_ = 0.06 * sin(t * 2.0);
  let leg = min(segd(q, vec2<f32>(-0.05 + step_, 0.0), vec2<f32>(-0.05, 0.48)), segd(q, vec2<f32>(0.07 - step_, 0.0), vec2<f32>(0.0, 0.48)));
  if (leg < 0.022) { put(h, WOOD, 0.9, 120.0, 0.0); }
  let body = length((q - vec2<f32>(-0.08, 0.62)) * vec2<f32>(0.85, 1.8));
  let neck = min(segd(q, vec2<f32>(0.12, 0.7), vec2<f32>(0.22, 0.95)), segd(q, vec2<f32>(0.22, 0.95), vec2<f32>(0.14, 1.12)));
  let beak = segd(q, vec2<f32>(0.16, 1.14), vec2<f32>(0.46, 1.08));
  let tailfeathers = segd(q, vec2<f32>(-0.3, 0.6), vec2<f32>(-0.48, 0.48));
  if (body < 0.28 || neck < 0.045 || tailfeathers < 0.04) {
    put(h, HERON, 0.6, 121.0, rep(q.y - q.x * 0.6, 0.07, 0.008, px / k) * 0.6);
  }
  if (beak < 0.025) { put(h, SUN, 0.5, 122.0, 0.0); }
  // the black plume back from the eye
  if (segd(q, vec2<f32>(0.14, 1.15), vec2<f32>(-0.05, 1.2)) < 0.015) { put(h, HERON, 0.0, 123.0, 1.0); }
  if (length(q - vec2<f32>(0.18, 1.14)) < 0.02) { put(h, PAPER, 0.0, 124.0, 1.0); }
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

fn boats(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let still = cell(2.0, 3.0).z;
  for (var i = 0; i < 8; i = i + 1) {
    let a = cell(f32(2 * i), 2.0);
    let b = cell(f32(2 * i + 1), 2.0);
    if (a.z == 0.0 || a.w <= 0.0) { continue; }
    let s = a.x;
    let dep = depth_of(s);
    var k = pow(0.8, dep);
    var r = 0.0;
    if (s >= 0.0) { r = min(floor(s / PITCH) + 1.0, 9.0); }
    var wl = ys(a.y);
    var base = vec2<f32>(bx(s), wl + 0.16 * dep);
    if (s > 300.0) {
      // in the long pound: up to its waiting place, then back along it toward the mountain
      wl = pound_y();
      let fr = vec2<f32>(mix(xg(8.0), PFRONT, clamp((s - 300.0) / 17.0, 0.0, 1.0)), wl);
      let v = 0.3 * dep / (1.0 + 0.3 * dep);
      base = mix(fr, VP, v);
      k = 1.0 - v;
    }
    if (abs(p.x - base.x) > 0.7 * k) { continue; }
    if (p.y < base.y - 0.45 * k || p.y > base.y + 1.2 * k) { continue; }
    // seen as it fades: the stencil laid in a broken dither, as a cut piece slid in
    if (hash2(floor(p * 40.0)) > a.w) { continue; }
    let rock = 0.03 * sin(t * 1.3 + b.y * 9.0) * (1.0 - still) * step(b.x, 0.01);
    barque(h, p, base, k, a.z, b.x + rock, b.y, b.z, 130.0 + f32(i), px, select(wl, -100.0, dep > 0.05));
  }
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let p = vec2<f32>(world.x, -world.y);
  load();
  let t = cell(1.0, 3.0).w;
  let pxu = 1.0 / u.scale;
  var h: Hit;
  h.mat = PAPER; h.shade = 0.0; h.piece = 0.0; h.ink = 0.0;
  let z = zs(p.y);
  // the column this pixel's in: the basin, a chamber, or the long pound
  var r = 0.0;
  if (p.x >= G0) { r = min(floor((p.x - G0) / CW) + 1.0, 9.0); }
  let ground = copz(r);
  let yb = ys(ground) + select(0.0, PL + 0.18, r < 0.5);
  if (p.y > yb || (r < 0.5 && z > 0.0) || r > 8.5) { country(&h, p, pxu, t); }
  if (r > 8.5) { pound(&h, p, pxu, t); }
  pound_trees(&h, p, pxu);
  // the plane trees along the towpaths behind
  if (p.y > ys(copz(r)) - 0.1) {
    var tops = array<vec3<f32>, 3>(
      vec3<f32>(xg(5.5), ys(copz(6.0)), 0.75),
      vec3<f32>(xg(2.4), ys(copz(3.0)), 0.7),
      vec3<f32>(-4.7, ys(0.0) + PL + 0.25, 0.8));
    for (var i = 0; i < 3; i = i + 1) {
      let tb = tops[i];
      if (abs(p.x - tb.x) < 1.2 * tb.z && p.y > tb.y && p.y < tb.y + 3.6 * tb.z) {
        tree(&h, p, tb.xy, tb.z, 140.0 + f32(i), pxu);
      }
    }
  }
  if (r < 0.5) { basin(&h, p, pxu, t); }
  else if (r > 8.5) { }
  else if (z < copz(r) || z < level(r)) { chamber(&h, p, r, pxu, t); }
  // the gates near this pixel
  let gn = clamp(round((p.x - G0) / CW), 0.0, 8.0);
  if (abs(p.x - xg(gn)) < 0.8) {
    gate(&h, p, gn, pxu, t);
    if (gn > 0.5) { gate(&h, p, gn - 1.0, pxu, t); }
  }
  staff(&h, p, pxu);
  for (var g = 0; g < 9; g = g + 1) {
    let fg = f32(g);
    if (abs(p.x - xg(fg) - 0.3) < 0.75) { gear(&h, p, fg, pxu, t); }
  }
  boats(&h, p, pxu, t);
  // herons come to the mud when the pound runs low
  let herons = cell(1.0, 3.0).y;
  if (herons > 0.0) {
    // on the mud flats either side of what water is left, walking in from the banks
    let y0 = pound_y();
    let wf = clamp((cell(0.0, 3.0).x - MUD) / (RISE - MUD), 0.0, 1.0);
    let mid = 0.5 * (1.0 + 0.1 + 0.78 * wf);
    for (var i = 0; i < 2; i = i + 1) {
      let v = select(0.12, 0.32, i == 1);
      let side = select(1.0, -1.0, i == 1);
      let f = 1.0 - v;
      let cx = mix(PFRONT + 0.4, VP.x, v);
      let x = cx + side * PHALF * f * (mid + 0.9 * (1.0 - herons));
      heron(&h, p, vec2<f32>(x, y0 + v * (VP.y - y0)), 1.05 * f, -side, pxu, t + f32(i));
    }
  }
  return vec4<f32>(h.mat / 15.0, clamp(h.shade, 0.0, 1.0), fract(h.piece * 0.618034 + 0.05), clamp(h.ink, 0.0, 1.0));
}
