// The cut-outs: every piece of the construction as it lies on the sheet now, drawn back to front (the sky,
// the long pound and its plane trees, the lawn, the eight chambers from the top down, the basin and the
// bank). Each pixel says which piece it shows and what it's made of, for the press (press.wgsl), which
// pulls the key line from the pieces' edges and lays each stencil's colour by the material:
//   r = material / 15, g = shade (how much colour the stencil brush leaves), b = piece / 15,
//   a = the woodblock's own marks cut inside a piece (joints, planks, ripples, hatching).
// The projection is view.rs's: (x, s, z) metres to (x XS, Y0 + s KA + z KZ) sheet units, y up.

const XS: f32 = 0.55;
const KA: f32 = 0.0354;
const KZ: f32 = 0.177;
const Y0: f32 = -7.4;
const STEP: f32 = 2.6875;
const RISE: f32 = 21.5;
const PITCH: f32 = 37.5;
const FB: f32 = 0.55;
const LH: f32 = 15.25;
const POUND_D: f32 = 52.0;
const MUD: f32 = 20.55;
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
fn yof(s: f32, z: f32) -> f32 { return Y0 + s * KA + z * KZ; }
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
// a gouge's wobble along a cut line, so the block's lines are cut, not ruled
fn wob(v: f32) -> f32 { return (noise2(vec2<f32>(v * 3.1, 7.3)) - 0.5); }

// a chamber's half width (m) at s along it, -1 outside it
fn chw(r: f32, s: f32) -> f32 {
  let s0 = PITCH * (r - 1.0); let s1 = PITCH * r;
  if (s < s0 || s > s1) { return -1.0; }
  let sg = (s - (s0 + PITCH * 0.5)) / LH;
  return 3.0 + 2.5 * max(0.0, 1.0 - sg * sg);
}
// its walls' outer edge: wider at the gate heads
fn cwo(r: f32, s: f32) -> f32 {
  return 6.6;
}

fn sky(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  let sun = cell(0.0, 3.0).w;
  let horizon = 8.95;
  // the sky's wash, heavier overhead
  put(h, SKY, clamp((p.y - horizon) / 1.9, 0.15, 1.0), 1.0, 0.0);
  // scalloped clouds, cut round in the block
  for (var i = 0; i < 3; i = i + 1) {
    let fi = f32(i);
    let c = vec2<f32>(-3.6 + fi * 3.4 + 0.9 * sin(fi * 2.1), 10.0 + 0.35 * cos(fi * 1.7));
    let q = (p - c) * vec2<f32>(0.55, 1.4);
    let a = atan2(q.y, q.x);
    let rr = 0.55 + 0.09 * abs(sin(a * 4.0 + fi));
    let d = length(q) - rr;
    if (d < 0.0 && q.y > -0.28) {
      put(h, PAPER, 0.0, 2.0 + fi, rep(q.y, 0.14, 0.012, px) * step(0.0, -q.y) * 0.0);
    }
  }
  // the sun crossing as the day goes
  let su = clamp(sun, 0.0, 1.2);
  let sc = vec2<f32>(-4.2 + 8.4 * su, horizon + 0.25 + 1.35 * sin(PI * clamp(su, 0.0, 1.0)) - max(su - 1.0, 0.0) * 6.0);
  let ds = length(p - sc);
  if (ds < 1.0 && p.y > horizon) {
    let a = atan2(p.y - sc.y, p.x - sc.x);
    let ray = band(fract(a * 16.0 / (2.0 * PI) + 0.25) - 0.5, 0.18, 0.05) * step(0.48, ds) * step(ds, 0.6 + 0.3 * abs(sin(a * 8.0)));
    if (ds < 0.42) { put(h, SUN, 0.9, 5.0, 0.0); }
    else if (ray > 0.5) { put(h, SUN, 0.6, 5.0, 0.0); }
  }
  // the Montagne Noire far off, where the water comes from
  let hill = horizon + 0.28 + 0.18 * sin(p.x * 0.7 + 1.0) + 0.1 * sin(p.x * 1.9) - 0.12 * abs(p.x) * 0.1;
  if (p.y < hill && p.y > horizon - 0.2) {
    put(h, SKY, 0.85, 6.0, rep(p.y - p.x * 0.35, 0.09, 0.012, px) * 0.6);
  }
}

// the pound's depth into the picture: metres along to the drawing's along (perspective) and back
fn se_of(s: f32) -> f32 { return 300.0 + POUND_D * (1.0 - exp(-(s - 300.0) / POUND_D)); }
fn pf(se: f32) -> f32 { return max(1.0 - 0.82 * (se - 300.0) / POUND_D, 0.1); }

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
  let e = length(c * vec2<f32>(0.85, 1.05));
  if (e < rr) {
    // the leaves cut as little crescents
    let g = c * 5.0;
    let lc = fract(g) - 0.5;
    let leaf = band(length(lc + vec2<f32>(0.0, 0.18)) - 0.32, 0.05, px * 5.0 / k) * step(lc.y, 0.05) * step(0.3, noise2(floor(g) + pc));
    let shade = 0.65 + 0.35 * step(0.0, -c.x - c.y * 0.6);
    put(h, TREE, shade, pc, leaf * 0.9);
  }
}

fn heron(h: ptr<function, Hit>, p: vec2<f32>, b: vec2<f32>, k: f32, face: f32, px: f32) {
  let q = (p - b) / k * vec2<f32>(face, 1.0);
  var ink = 0.0;
  ink = max(ink, band(segd(q, vec2<f32>(-0.08, 0.0), vec2<f32>(-0.05, 0.45)), 0.02, px / k));
  ink = max(ink, band(segd(q, vec2<f32>(0.06, 0.0), vec2<f32>(0.0, 0.45)), 0.02, px / k));
  let body = length((q - vec2<f32>(-0.05, 0.62)) * vec2<f32>(1.0, 1.9)) < 0.27;
  let neck = segd(q, vec2<f32>(0.12, 0.7), vec2<f32>(0.2, 1.0)) < 0.045 || segd(q, vec2<f32>(0.2, 1.0), vec2<f32>(0.14, 1.12)) < 0.05;
  let beak = segd(q, vec2<f32>(0.16, 1.13), vec2<f32>(0.42, 1.08)) < 0.025;
  if (body || neck || beak) { put(h, HERON, 0.6, 14.0, rep(q.y - q.x, 0.06, 0.008, px / k) * 0.5); }
  else if (ink > 0.5) { put(h, HERON, 0.0, 14.0, 1.0); }
}

// a barque: its base (where its middle meets the water) at the origin of q, sheet units shrunk by k
// (the pound's distance); dir +1 going up (its stern and rudder toward us), -1 coming down (its bow)
fn barque(h: ptr<function, Hit>, p0: vec2<f32>, base: vec2<f32>, k: f32, dir: f32, tilt: f32, look: f32,
          lamp: f32, pc: f32, px: f32) {
  var p = (p0 - base) / k;
  let ct = cos(tilt); let st = sin(tilt);
  p = vec2<f32>(ct * p.x + st * p.y, -st * p.x + ct * p.y);
  let pxk = px / k;
  if (abs(p.x) > 2.2 || p.y < -0.6 || p.y > 3.0) { return; }
  let xm = p.x / XS;
  let FR = 2.0;
  // the deck (planks across), then the near hull side below it
  let sd = (p.y - FR * KZ) / KA;
  let sw = p.y / KA;
  let hb = 2.3;
  let lens = 1.0 - (sd / 10.0) * (sd / 10.0);
  let deck = lens > 0.0 && abs(xm) < hb * sqrt(max(lens, 0.0));
  let smid = clamp(0.0, sd, sw);
  let lens2 = 1.0 - (smid / 10.0) * (smid / 10.0);
  let side = lens2 > 0.0 && abs(xm) < hb * sqrt(max(lens2, 0.0)) && sd < 0.0;
  let rim = band(abs(xm) - hb * sqrt(max(lens, 0.0)), 0.09, pxk / XS);
  if (side) {
    let snear = -10.0 * sqrt(max(1.0 - (xm / hb) * (xm / hb), 0.0));
    let zf = (p.y - snear * KA) / KZ;
    let stripe = step(abs(zf - 1.35), 0.22);
    put(h, select(HULL, SAIL, stripe > 0.5), select(0.8, 0.9, stripe > 0.5), pc, band(zf - 1.1, 0.05, pxk / KZ) + band(zf - 1.6, 0.05, pxk / KZ));
  }
  if (deck) {
    put(h, WOOD, 0.35, pc + 0.5, rep(sd, 2.0, 0.08, pxk / KA) * 0.6 + rim);
  }
  // the cabin at the stern: its roof, its face toward us if the stern is near
  let cs0 = select(4.0, -9.0, dir > 0.0);
  let cs1 = cs0 + 5.0;
  let CH = 1.7;
  let sr = (p.y - (FR + CH) * KZ) / KA;
  if (abs(xm) < 1.5 && sr > cs0 && sr < cs1) {
    put(h, HULL, 0.95, pc + 0.2, rep(xm, 0.5, 0.05, pxk / XS) * 0.7);
  } else {
    let zf = (p.y - cs0 * KA) / KZ;
    if (abs(xm) < 1.5 && zf > FR && zf < FR + CH && sd > cs0 - 2.0) {
      let window = step(abs(xm - 0.6), 0.3) * step(abs(zf - FR - 0.95), 0.35);
      put(h, SAIL, 0.7, pc + 0.3, band(abs(xm) - 1.5, 0.08, pxk / XS) + window * 0.85);
    }
  }
  // the rudder at the stern, or the stem post at the bow
  let nearz = -10.0 * KA;
  if (dir > 0.0) {
    if (abs(p.x) < 0.07 && p.y > nearz - 0.08 && p.y < nearz + FR * KZ + 0.25) { put(h, WOOD, 0.9, pc + 0.6, 0.0); }
  } else {
    if (abs(p.x) < 0.05 && p.y > nearz && p.y < nearz + FR * KZ + 0.32) { put(h, WOOD, 0.9, pc + 0.6, 0.7); }
  }
  // the mast, the lateen yard with its sail furled along it, the pennant
  let mb = vec2<f32>(0.0, 2.0 * dir * KA + FR * KZ);
  let mt = mb + vec2<f32>(0.03 * sin(look * 6.0), 2.1);
  let yd0 = mb + vec2<f32>(-1.2, 0.55);
  let yd1 = mb + vec2<f32>(0.95, 2.25);
  let dm = segd(p, mb, mt);
  let dy = segd(p, yd0, yd1);
  if (dy < 0.085) { put(h, SAIL, 0.85, pc + 0.7, rep(dot(p - yd0, vec2<f32>(0.78, 0.62)), 0.16, 0.012, pxk) * 0.8); }
  if (dm < 0.04) { put(h, WOOD, 0.9, pc + 0.8, 1.0); }
  let fl = p - mt;
  let wave = 0.04 * sin(fl.x * 9.0 + look * 20.0);
  if (fl.x > 0.0 && fl.x < 0.55 && abs(fl.y - wave + 0.08) < 0.09 * (1.0 - fl.x / 0.55)) {
    put(h, select(SAIL, HULL, dir > 0.0), 1.0, pc + 0.9, 0.0);
  }
  // the bargee at the stern, red cap
  let man = select(vec2<f32>(0.7, 0.0), vec2<f32>(-0.6, 0.0), dir > 0.0) + vec2<f32>(0.0, (select(6.0, -7.5, dir > 0.0)) * KA + FR * KZ);
  let mq = p - man;
  if (abs(mq.x) < 0.07 && mq.y > 0.0 && mq.y < 0.3) { put(h, SKY, 1.0, pc + 0.4, 0.3); }
  if (length(mq - vec2<f32>(0.0, 0.36)) < 0.07) { put(h, PAPER, 0.0, pc + 0.45, 0.0); }
  if (length((mq - vec2<f32>(0.0, 0.43)) * vec2<f32>(1.0, 1.6)) < 0.075 && mq.y > 0.4) { put(h, HULL, 1.0, pc + 0.46, 0.0); }
  // a lantern at night
  if (lamp > 0.05) {
    let lq = p - (mb + vec2<f32>(0.0, 1.0));
    let lr = length(lq * vec2<f32>(1.0, 0.8));
    if (lr < 0.11) { put(h, LAMP, 1.0, pc + 0.95, band(lr - 0.11, 0.015, pxk)); }
    else if (lr < 0.11 + 0.4 * lamp) { if (fract(atan2(lq.y, lq.x) * 2.0) < 0.22) { put(h, LAMP, 0.35 * lamp, pc + 0.96, 0.0); } }
  }
}

// every boat in region `r`, drawn at its place (the pound's in its perspective)
fn boats_in(h: ptr<function, Hit>, p: vec2<f32>, r: f32, px: f32, t: f32) {
  for (var i = 0; i < 8; i = i + 1) {
    let a = cell(f32(2 * i), 2.0);
    let b = cell(f32(2 * i + 1), 2.0);
    if (a.z == 0.0 || a.w <= 0.0) { continue; }
    let s = a.x;
    var reg = 0.0;
    if (s >= 0.0) { reg = min(floor(s / PITCH) + 1.0, 9.0); }
    if (reg != r) { continue; }
    // seen as it fades: the stencil laid in a broken dither, as a cut piece slid in
    if (hash2(floor(p * 40.0)) > a.w) { continue; }
    let rock = 0.02 * sin(t * 1.3 + b.y * 9.0) * (1.0 - cell(0.0, 3.0).z);
    var base = vec2<f32>(0.0, yof(s, a.y));
    var k = 1.0;
    if (r == 9.0) {
      let se = se_of(s);
      k = pf(se);
      base = vec2<f32>(0.0, Y0 + se * KA + a.y * KZ);
    }
    barque(h, p, base, k, a.z, b.x + rock, b.y, b.z, 7.0 + f32(i), px);
  }
}

// the rows of plane trees along the towpaths, far to near
fn pound_trees(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  for (var i = 8; i >= 0; i = i - 1) {
    let st = 304.0 + 15.0 * f32(i);
    let sp = se_of(st);
    let k = pf(sp);
    let foot = Y0 + sp * KA + (RISE + 0.8) * KZ;
    for (var side = -1.0; side <= 1.0; side = side + 2.0) {
      let b = vec2<f32>(side * 10.2 * XS * k, foot);
      if (abs(p.x - b.x) < 2.2 * k && p.y > foot - 0.1 && p.y < foot + 4.4 * k) {
        tree(h, p, b, 1.35 * k, 30.0 + f32(i) + side * 0.25, px);
      }
    }
  }
}

fn pound(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let m = cell(0.0, 3.0);
  let z9 = m.x;
  let feed = m.y;
  if (p.y < yof(300.0, RISE - 2.0)) { return; }
  if (p.y > 9.2) { pound_trees(h, p, px); boats_in(h, p, 9.0, px, t); return; }
  // the bank, found where the pixel meets it (two passes: its height depends on how far out)
  var zb = RISE + 0.3;
  var se = 300.0; var f = 1.0; var xm = 0.0;
  for (var i = 0; i < 3; i = i + 1) {
    se = (p.y - Y0 - zb * KZ) / KA;
    f = pf(max(se, 300.0));
    xm = abs(p.x) / (XS * f);
    zb = clamp(RISE - 2.2 + (xm - 1.0) / 3.0, RISE - 2.2, RISE + 0.8);
  }
  if (se >= 300.0 && se < 300.0 + POUND_D) {
    if (xm < 10.0) {
      let wet = zb < RISE - 0.08;
      // the mud the water left: cracked as it dries
      let crack = step(0.82, noise2(vec2<f32>(xm * 1.7, se * 0.4))) * step(abs(fract(xm * 0.9 + se * 0.13) - 0.5), 0.04);
      put(h, select(GRASS, MUDM, wet), select(0.7, 0.85, wet), 20.0, select(rep(xm * 2.0 + se * 0.3, 1.3, 0.05, px / (XS * f)) * 0.35, crack + rep(zb, 0.112, 0.008, px / KZ) * 0.35, wet));
      // the stone steps down the left bank: the water against them
      let s_real = 300.0 - POUND_D * log(max(1.0 - (se - 300.0) / POUND_D, 0.01));
      if (p.x < 0.0 && s_real > 300.5 && s_real < 309.0 && xm > 3.0) {
        let tread = rep(zb, 0.224, 0.018, px / (KZ));
        put(h, STONE, 0.4, 21.0, tread);
      }
    } else {
      put(h, GRASS, 0.55, 22.0, rep(se + xm * 0.2, 2.2, 0.06, 0.08) * step(0.6, noise2(vec2<f32>(xm, se) * 2.0)) * 0.6);
    }
  }
  // the water at its level, its half width wider the fuller it is
  let sew = (p.y - Y0 - z9 * KZ) / KA;
  if (sew >= 300.0 && sew < 300.0 + POUND_D) {
    let fw = pf(sew);
    let xw = abs(p.x) / (XS * fw);
    let hw = 1.0 + 3.0 * (z9 - (RISE - 2.2));
    if (xw < hw) {
      // ripples coming down from the mountain's end, drifting toward us while it feeds
      let rip = rep(sew - t * 2.5 * feed + 0.6 * sin(p.x * 3.0 / fw), 2.6, 0.12, px / KA) * step(0.45, noise2(vec2<f32>(p.x * 2.0 / fw, floor((sew - t * 2.5 * feed) / 2.6))));
      put(h, WATER, 0.75, 23.0, rip * 0.85 + band(xw - hw, 0.12, px / (XS * fw)));
    }
  }
  pound_trees(h, p, px);
  boats_in(h, p, 9.0, px, t);
  // herons in the mud when it runs low
  let herons = cell(1.0, 3.0).y;
  if (herons > 0.0) {
    let k = pf(se_of(306.0));
    let zm = RISE - 1.0;
    let foot = Y0 + se_of(306.0) * KA + zm * KZ;
    heron(h, p, vec2<f32>(-(4.6 + 1.5 * (1.0 - herons)) * XS * k, foot), 1.4 * k, 1.0, px);
    heron(h, p, vec2<f32>((4.4 + 2.0 * (1.0 - herons)) * XS * k, foot + 0.06), 1.3 * k, -1.0, px);
  }
}

fn lawn(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  // the slope beside the flight, rising from the basin's quay to the pound's
  let s = (p.y - Y0 - 0.6 * KZ) / (KA + KZ * RISE / 300.0);
  if (s < -3.0 || s > 300.5) { return; }
  let tuft = fract(vec2<f32>(p.x * 2.3, s * 0.21)) - 0.5;
  let cut = band(tuft.x + tuft.y * 0.6, 0.05, px * 2.3) * step(abs(tuft.y), 0.25) * step(0.62, noise2(floor(vec2<f32>(p.x * 2.3, s * 0.21)) + 3.0));
  put(h, GRASS, 0.6 + 0.2 * noise2(vec2<f32>(p.x, s * 0.05)), 40.0, cut * 0.8);
}

// a chamber's far end: the riser of the next chamber's walls, and gate r's leaves with their beams and
// paddle gear; jets where the paddles are up and the water runs in from above
fn gate_face(h: ptr<function, Hit>, p: vec2<f32>, r: f32, zr: f32, zc: f32, ztop: f32, px: f32, t: f32) {
  let s1 = PITCH * r;
  let g = cell(r, 1.0);
  let rods = g.x; let open = g.y; let q = g.z;
  let x = p.x / XS;
  let zf = (p.y - Y0 - s1 * KA) / KZ;
  let ax = abs(x);
  let pxz = px / KZ; let pxx = px / XS;
  if (zf > zr && zf < ztop + 0.05 && ax < 6.6) {
    if (ax >= 3.0 && zf > zc) {
      // the riser: courses of stone
      put(h, FACE, 0.6, 50.0 + r, rep(zf, 0.55, 0.035, pxz) * 0.8 + rep(x + floor(zf / 0.55) * 0.9, 1.8, 0.04, pxx) * 0.7 + band(zf - ztop, 0.06, pxz));
    }
    if (ax < 3.0) {
      // the leaves swing back into their recesses as they open: a leaf's face from its hinge
      let reach = 3.0 * cos(open * PI * 0.5);
      if (ax > 3.0 - reach) {
        let plank = rep(zf, 0.7, 0.04, pxz) * 0.8 + band(x, 0.05, pxx) * (1.0 - step(0.02, open)) + band(ax - (3.0 - reach), 0.07, pxx);
        let hole = step(abs(ax - 1.5), 0.45) * step(abs(zf - (hstep(r - 1.0) + 1.4)), 0.35) * step(0.05, rods);
        put(h, WOOD, 0.8, 60.0 + r, plank + hole * 0.9);
      } else if (zf > zc) {
        // open: the passage's walls beyond
        put(h, FACE, 0.75, 50.0 + r, rep(zf, 0.55, 0.035, pxz) * 0.6);
      }
    }
  }
  // the balance beams on the gate's top, swung back as it opens, and the paddle racks
  for (var side = -1.0; side <= 1.0; side = side + 2.0) {
    let a = vec2<f32>(side * 0.4 * XS, yof(s1, ztop + 0.25 + 0.12 * g.w * max(sin(t * 3.0 + side), 0.0)));
    let ang = mix(0.35, 1.3, open);
    let b = a + vec2<f32>(side * 5.2 * XS * cos(ang), -0.12 - 0.5 * sin(ang));
    let a2 = vec2<f32>(side * (0.4 + 2.6 * (1.0 - cos(open * PI * 0.5))) * XS, a.y);
    let b2 = a2 + (b - a);
    let d = segd(p, a2, b2);
    if (d < 0.07) { put(h, select(WOOD, HULL, g.w > 0.5), 0.95, 70.0 + r, band(d - 0.07, 0.025, px)); }
    // the rack rises as the paddle is wound up
    let rx = side * 1.5 * XS;
    let ry0 = yof(s1, ztop) + 0.02;
    let ry1 = ry0 + 0.18 + 0.32 * rods;
    if (abs(p.x - rx) < 0.035 && p.y > ry0 && p.y < ry1 && open < 0.5) {
      put(h, WOOD, 0.4, 72.0 + r, rep(p.y, 0.05, 0.008, px) * 0.8);
    }
    if (abs(p.x - rx - side * 0.06) < 0.07 && abs(p.y - ry0 - 0.09) < 0.06 && open < 0.5) {
      put(h, FACE, 1.0, 73.0 + r, 0.3);
    }
  }
  // jets: water from above shooting out of the paddle holes into this chamber
  if (q > 0.02) {
    let zj = hstep(r - 1.0) + 1.4;
    let head = max(cell(r + 1.0, 0.0).x - zj, 0.0);
    let reach_j = 2.0 + 2.2 * sqrt(head);
    for (var side = -1.0; side <= 1.0; side = side + 2.0) {
      // the jet's arc, in metres along back from the gate and its fall
      let x0 = side * 1.5;
      if (zj > zr + 0.1) {
        for (var k = 0; k < 6; k = k + 1) {
          let u = f32(k) / 5.0;
          let sj = s1 - reach_j * u;
          let fall = (zj - zr) * u * u;
          let c = vec2<f32>((x0 + side * u * 0.7) * XS, yof(sj, zj - fall));
          let w = (0.12 + 0.12 * u) * min(q * 1.5, 1.0) + 0.04;
          if (length((p - c) * vec2<f32>(1.0, 1.4)) < w) {
            put(h, FOAM, 0.4, 80.0 + r, rep(p.y + t * 1.5 - p.x, 0.08, 0.01, px) * 0.7);
          }
        }
      }
    }
  }
}

fn chamber(h: ptr<function, Hit>, p: vec2<f32>, r: f32, px: f32, t: f32) {
  let s0 = PITCH * (r - 1.0); let s1 = PITCH * r;
  let zr = cell(r, 0.0).x;
  let spill_above = cell(r + 1.0, 0.0).y;
  let spill = cell(r, 0.0).y;
  let zc = hstep(r) + FB;
  var ztop = hstep(r + 1.0) + FB;
  if (r >= 8.0) { ztop = RISE + 0.8; }
  // is this pixel anywhere near this chamber? (its boats' masts reach higher: they're drawn anyway)
  if (p.y < yof(s0, zr) - 0.3 || p.y > yof(s1, ztop) + 0.8) { boats_in(h, p, r, px, t); return; }
  let x = p.x / XS; let ax = abs(x);
  let pxx = px / XS; let pxa = px / KA;
  gate_face(h, p, r, zr, zc, ztop, px, t);
  // the coping plane: where the pixel lies at the walls' top
  let sc = (p.y - Y0 - zc * KZ) / KA;
  let sw = (p.y - Y0 - zr * KZ) / KA;
  let lower_open = cell(r - 1.0, 1.0).y;
  let reach = 3.0 * (1.0 - cos(lower_open * PI * 0.5));
  if (sc >= s0 && sc <= s1 && ax < cwo(r, sc)) {
    let w = chw(r, sc);
    if (ax < w) {
      // looking in: the water, or the far wall above it
      let ww = chw(r, sw);
      if (sw <= s1 && ww > 0.0 && ax < ww) {
        water(h, p, r, sw, ax, ww, zr, px, t);
      } else if (ax >= 3.0) {
        // the oval's far inner wall: courses, the stone darker and wet below the full mark
        let sf = (s0 + PITCH * 0.5) + LH * sqrt(max(1.0 - (ax - 3.0) / 2.5, 0.0));
        let zf = (p.y - Y0 - sf * KA) / KZ;
        let wet = step(zf, hstep(r));
        put(h, FACE, 0.45 + 0.35 * wet, 90.0 + r, rep(zf, 0.55, 0.035, px / KZ) * 0.75 + rep(x * 0.7 + floor(zf / 0.55) * 0.5, 1.4, 0.04, pxx) * 0.5 * (1.0 - wet));
      }
    } else {
      // the coping stones round the top
      var ink = band(ax - w, 0.08, pxx) + band(ax - cwo(r, sc), 0.08, pxx) * 0.8;
      ink = ink + rep(sc + wob(ax) * 0.6, 2.4, 0.09, pxa) * 0.7;
      put(h, STONE, 0.3, 100.0 + r, ink);
      // water over the walls: a sheet across the near coping
      if (spill > 0.02 && sc < s0 + 6.0) {
        put(h, FOAM, 0.5, 102.0 + r, rep(sc - t * 9.0, 1.4, 0.2, pxa) * 0.6);
      }
    }
  } else if (sc < s0 && lower_open > 0.05 && ax < reach) {
    // through the open lower gate: the water runs on under it
    let ww = chw(r, sw);
    if (sw >= s0 - 3.0 && sw <= s1 && ww > 0.0 && ax < ww) { water(h, p, r, sw, ax, ww, zr, px, t); }
  }
  // the water from the chamber above, run over its walls, falling down this step
  if (spill_above > 0.01) {
    let zf = (p.y - Y0 - s1 * KA) / KZ;
    let zt = hstep(r + 1.0) + FB;
    let width = 6.6 + 0.3 * sin(zf * 3.0 + t * 2.0);
    if (zf > zr - 0.1 && zf < zt + 0.15 && ax < width) {
      let fall = fract(zf * 0.45 + t * 1.3 + 0.5 * noise2(vec2<f32>(x * 0.9, 0.0)));
      let streak = step(0.5, fract(x * 0.6 + 0.2 * sin(zf * 1.3)));
      let foot = zf < zr + 0.5;
      put(h, select(WATER, FOAM, fall > 0.5 || foot), 0.55, 110.0 + r, band(fall - 0.5, 0.05, px / KZ * 0.45) * streak * 0.8 + band(ax - width, 0.06, pxx));
    }
  }
  boats_in(h, p, r, px, t);
}

fn water(h: ptr<function, Hit>, p: vec2<f32>, r: f32, sw: f32, ax: f32, ww: f32, zr: f32, px: f32, t: f32) {
  let s1 = PITCH * r; let s0 = PITCH * (r - 1.0);
  let qin = cell(r, 1.0).z;
  let qout = cell(r - 1.0, 1.0).z;
  // ripples cut as short dashes, more and quicker where the water is stirred
  let stir = clamp(abs(qin) + abs(qout) * 0.5 + cell(r, 0.0).y + cell(r + 1.0, 0.0).y, 0.0, 1.5);
  let row = floor(sw / 2.2);
  let dash = step(0.5 - 0.25 * stir, noise2(vec2<f32>(p.x * 3.0 + t * 0.4 * stir * sin(row), row)));
  let rip = rep(sw + 0.3 * sin(p.x * 5.0 + row), 2.2, 0.1, px / KA) * dash;
  var ink = rip * 0.8 + band(ax - ww, 0.08, px / XS);
  var m = WATER;
  // boils where the jets go in under water, by the upper gate (or the lower, when it runs up)
  let zj = hstep(r - 1.0) + 1.4;
  if (qin > 0.02 && zj <= zr + 0.1) {
    for (var side = -1.0; side <= 1.0; side = side + 2.0) {
      let c = vec2<f32>(side * 1.5, s1 - 4.0);
      let d = length(vec2<f32>((p.x / XS - c.x) * 0.9, (sw - c.y) * 0.35));
      let rr = 0.6 + 1.6 * min(qin, 1.0);
      if (d < rr) { m = FOAM; ink = rep(d - t * 1.2, 0.35, 0.05, px / XS) * 0.8; }
    }
  }
  if (qout < -0.02) {
    let d = length(vec2<f32>(p.x / XS * 0.9, (sw - (s0 + 4.0)) * 0.35));
    if (d < 0.6 + 1.8 * min(-qout, 1.0)) { m = FOAM; ink = rep(d - t * 1.2, 0.35, 0.05, px / XS) * 0.8; }
  }
  put(h, m, 0.8 - 0.25 * step(sw, s0 + 2.0), 120.0 + r, ink);
}

fn basin(h: ptr<function, Hit>, p: vec2<f32>, px: f32, t: f32) {
  let sw = (p.y - Y0) / KA;
  if (p.y > yof(0.0, hstep(1.0) + FB + 0.3)) { boats_in(h, p, 0.0, px, t); return; }
  // the quay's face either side of chamber 1's gate (the gate itself is in gate_face)
  if (sw < 0.0) {
    let rip = rep(sw + 0.4 * sin(p.x * 2.5), 3.0, 0.15, px / KA) * step(0.5, noise2(vec2<f32>(p.x * 2.0 + t * 0.15, floor(sw / 3.0))));
    put(h, WATER, 0.7, 130.0, rip * 0.8);
  }
  gate_face(h, p, 0.0, 0.0, 0.6, hstep(1.0) + FB, px, t);
  if (abs(p.x / XS) >= 6.6) {
    let zf = (p.y - Y0) / KZ;
    if (zf > 0.0 && zf < 0.6) { put(h, FACE, 0.6, 131.0, rep(zf, 0.3, 0.03, px / KZ) * 0.7); }
  }
  if (cell(1.0, 0.0).y > 0.01) {
    let zf = (p.y - Y0) / KZ;
    let x = p.x / XS;
    if (zf > -0.1 && zf < hstep(1.0) + FB + 0.15 && abs(x) < 6.6) {
      let fall = fract(zf * 0.45 + t * 1.3 + 0.5 * noise2(vec2<f32>(x * 0.9, 0.0)));
      put(h, select(WATER, FOAM, fall > 0.5 || zf < 0.5), 0.55, 132.0, band(fall - 0.5, 0.05, px / KZ * 0.45) * 0.8);
    }
  }
  boats_in(h, p, 0.0, px, t);
  // the near bank, its reeds and the stone the days are cut in
  let bank = yof(-64.0, 0.6) + 0.12 * sin(p.x * 1.3) + 0.05 * sin(p.x * 4.1);
  if (p.y < bank) {
    put(h, GRASS, 0.75, 140.0, band(p.y - bank, 0.03, px) + rep(p.x * 1.7 + p.y * 0.5, 0.45, 0.03, px * 1.7) * step(0.6, noise2(p * 3.0)) * 0.7);
    tally(h, p, px);
  } else {
    // reeds at the water's edge on the left: blades leaning, a bulrush head on some
    let rx = fract(p.x * 3.3) - 0.5;
    let id = floor(p.x * 3.3);
    let top = 0.35 + 0.6 * noise2(vec2<f32>(id, 1.0));
    let lean = (p.y - bank) * (0.25 * sin(id * 1.7));
    if (p.x < -2.6 && abs(rx + lean) < 0.035 * (1.0 - (p.y - bank) / top) + 0.008 && p.y < bank + top) { put(h, GRASS, 0.95, 141.0, 0.0); }
    if (p.x < -2.6 && noise2(vec2<f32>(id, 4.0)) > 0.5 && length(vec2<f32>(rx + top * 0.25 * sin(id * 1.7), (p.y - bank - top + 0.08) * 0.45)) < 0.05) { put(h, BARK, 1.0, 142.0, 0.0); }
    tally(h, p, px);
  }
}

// the bollard on the bank with a notch cut for every day's boats all through
fn tally(h: ptr<function, Hit>, p: vec2<f32>, px: f32) {
  let c = vec2<f32>(3.6, -10.05);
  let q = p - c;
  let top = 0.62;
  let inside = abs(q.x) < 0.36 && q.y > -0.55 && (q.y < top - 0.2 || length(vec2<f32>(q.x, q.y - (top - 0.2))) < 0.36);
  if (!inside) { return; }
  let wins = cell(1.0, 3.0).z;
  var ink = band(abs(q.x) - 0.36, 0.025, px) * step(q.y, top - 0.2);
  ink = max(ink, band(length(vec2<f32>(q.x, q.y - (top - 0.2))) - 0.36, 0.025, px) * step(top - 0.2, q.y));
  ink = max(ink, band(q.y + 0.47, 0.02, px) * 0.6);
  for (var i = 0; i < 15; i = i + 1) {
    let fi = f32(i);
    if (fi >= wins) { break; }
    let grp = floor(fi / 5.0); let k = fi - grp * 5.0;
    let x0 = -0.2 + k * 0.11;
    let y0 = 0.2 - grp * 0.26;
    // cut deep enough to read across the canal: four strokes and a fifth across them
    if (k < 4.0) {
      ink = max(ink, band(segd(q, vec2<f32>(x0, y0 - 0.1), vec2<f32>(x0 + 0.015, y0 + 0.1)), 0.03, px));
    } else {
      ink = max(ink, band(segd(q, vec2<f32>(-0.27, y0 - 0.07), vec2<f32>(0.17, y0 + 0.08)), 0.028, px));
    }
  }
  put(h, STONE, 0.55 - 0.25 * step(0.0, q.x), 150.0, ink);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let p = vec2<f32>(world.x, -world.y);
  load();
  let t = cell(1.0, 3.0).w;
  let pxu = 1.0 / u.scale;
  var h: Hit;
  h.mat = PAPER; h.shade = 0.0; h.piece = 0.0; h.ink = 0.0;
  sky(&h, p, pxu);
  pound(&h, p, pxu, t);
  lawn(&h, p, pxu);
  for (var r = 8; r >= 1; r = r - 1) {
    chamber(&h, p, f32(r), pxu, t);
  }
  basin(&h, p, pxu, t);
  return vec4<f32>(h.mat / 15.0, clamp(h.shade, 0.0, 1.0), fract(h.piece * 0.618034 + 0.05), clamp(h.ink, 0.0, 1.0));
}
