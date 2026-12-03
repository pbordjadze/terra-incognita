// The press: one drawing of a zoetrope strip, printed from the block and coloured by hand, as the strips of
// the 1860s were ("woodcut paper; coloured by hand", V&A). First the block prints its black line: the
// figures' contours, the feathers, hatching for shade and the engraver's ruled sky; then the colourist lays
// transparent washes over it with a brush, a little off the line, each drawing of the thirteen a little
// differently, pooling darker at a wash's edge. The blue of the feet is left to the drum (`drum.wgsl`): the
// press writes where it goes in the alpha, so a fed bird's feet are coloured afresh without printing again.
//
// A drawing's units: its height 1, its width 0.8, y up. `u.v[0]` is the cell on the strip in pixels;
// `u.v[1..4]` the scene; then two birds of 14 vec4s each (pose.rs, `Bird::of`).

struct P { v: array<vec4<f32>, 32> };
@group(0) @binding(0) var<uniform> u: P;

struct VO { @builtin(position) pos: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); return o;
}

const CW: f32 = 0.8;
const GROUND: f32 = 0.20;
const WATER: f32 = 0.36;

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 { return 0.5 * noise2(p) + 0.3 * noise2(p * 2.1 + 7.3) + 0.2 * noise2(p * 4.3 + 1.7); }

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
  // (distance to the segment, how far along it)
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-8), 0.0, 1.0);
  return vec2(length(pa - ba * h), h);
}
fn cap(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r0: f32, r1: f32) -> f32 {
  let s = seg(p, a, b); return s.x - mix(r0, r1, s.y);
}
fn rot(p: vec2<f32>, a: f32) -> vec2<f32> { let c = cos(a); let s = sin(a); return vec2(c * p.x + s * p.y, -s * p.x + c * p.y); }
// an ellipse's local frame (x along its axis, both scaled to its axes) and a distance-like value
fn ell_local(p: vec2<f32>, c: vec2<f32>, ax: vec2<f32>, a: f32) -> vec2<f32> { return rot(p - c, a) / ax; }
fn ell(p: vec2<f32>, c: vec2<f32>, ax: vec2<f32>, a: f32) -> f32 {
  return (length(ell_local(p, c, ax, a)) - 1.0) * min(ax.x, ax.y);
}
fn line(d: f32, w: f32, px: f32) -> f32 { return 1.0 - smoothstep(w - px * 0.5, w + px * 0.5, abs(d)); }
fn fill(d: f32, px: f32) -> f32 { return 1.0 - smoothstep(-px * 0.5, px * 0.5, d); }

// One bird's parts at p: the silhouette, the wing, the feet and legs, the bill, the head-and-neck, the tail.
struct Parts { all: f32, body: f32, wing: f32, feet: f32, bill: f32, head: f32, tail: f32, eye: f32 };

fn bv(b: i32, i: i32) -> vec4<f32> { return u.v[4 + b * 14 + i]; }

// A wing seen from the side, from its root at the shoulder to its tip: the leading edge swelling to the
// wrist and running straight to the tip, the trailing edge cut into the tips of its flight feathers.
// Returns (distance, along 0 root to 1 tip, across: 1 at the leading edge, -1 at the trailing).
fn wing_at(p: vec2<f32>, root: vec2<f32>, tip: vec2<f32>, chord: f32, face: f32) -> vec3<f32> {
  let L = max(length(tip - root), 1e-4);
  let ax = (tip - root) / L;
  let n = select(vec2(-ax.y, ax.x), vec2(ax.y, -ax.x), face > 0.0);
  let q = p - root;
  let x = dot(q, ax) / L;
  let y = dot(q, n);
  let xc = clamp(x, 0.0, 1.0);
  let lead = chord * 0.62 * select((1.0 - xc) / 0.72, sqrt(xc / 0.28), xc < 0.28) + chord * 0.12;
  let saw = fract(xc * 9.0);
  let trail = chord * 0.42 * pow(1.0 - xc, 0.8) - chord * 0.16 * saw * smoothstep(0.15, 0.3, xc) + 0.002;
  var d = max(y - lead, -y - trail);
  d = max(d, max(-x * L, (x - 1.0) * L));
  let across = select(y / max(trail, 1e-4), y / max(lead, 1e-4), y > 0.0);
  return vec3(d, xc, clamp(across, -1.0, 1.0));
}

// The near wing, and raised in display the far one beside it, a little further back (x: distance to either;
// y, z: the near wing's along and across; w: 1 where only the far wing is).
fn wings(p: vec2<f32>, b: i32) -> vec4<f32> {
  let v5 = bv(b, 5); let v6 = bv(b, 6); let raise = bv(b, 13).x;
  let near = wing_at(p, v5.xy, v5.zw, v6.x, v6.w);
  if (raise < 0.25) { return vec4(near, 0.0); }
  let L = length(v5.zw - v5.xy);
  let ax = (v5.zw - v5.xy) / max(L, 1e-4);
  let n = select(vec2(-ax.y, ax.x), vec2(ax.y, -ax.x), v6.w > 0.0);
  let a = 0.32 * smoothstep(0.25, 0.9, raise);
  let root2 = v5.xy - n * v6.x * 0.2;
  let tip2 = root2 + (ax * cos(a) - n * sin(a)) * L * 0.92;
  let far = wing_at(p, root2, tip2, v6.x * 0.9, v6.w);
  if (near.x <= 0.0 || near.x < far.x) { return vec4(near, 0.0); }
  return vec4(far, 1.0);
}

fn parts(p: vec2<f32>, b: i32) -> Parts {
  var o: Parts;
  let v0 = bv(b, 0); let v1 = bv(b, 1); let v2 = bv(b, 2); let v3 = bv(b, 3); let v4 = bv(b, 4);
  let v6 = bv(b, 6); let v7 = bv(b, 7);
  o.body = ell(p, v0.xy, v0.zw, v1.x);
  let neck = cap(p, v2.xy, v2.zw, v3.x, v3.x * 0.85);
  let head = length(p - v3.yz) - v1.y;
  o.head = min(neck, head);
  o.bill = cap(p, v4.xy, v4.zw, v3.w, v3.w * 0.15);
  o.wing = wings(p, b).x;
  o.tail = cap(p, v7.xy, v7.zw, v6.y, v6.y * 0.15);
  o.eye = length(p - v1.zw) - v1.y * 0.30;
  var feet = 1.0;
  for (var l = 0; l < 2; l++) {
    let a = bv(b, 8 + 2 * l); let t = bv(b, 9 + 2 * l);
    let leg = cap(p, a.xy, a.zw, v3.x * 0.32, v3.x * 0.26);
    let foot = select(1.0, cap(p, a.zw, t.xy, t.z * 0.25, t.z), t.z > 0.0);
    feet = min(feet, min(leg, foot));
  }
  o.feet = feet;
  o.all = min(min(min(o.body, o.head), min(o.bill, o.wing)), min(o.tail, o.feet));
  return o;
}

// The block's line for a bird: its contour, the wing's edge and its feathers, hatching under the body, the
// streaks of the head, the bill's line, the eye, the toes.
fn bird_ink(p: vec2<f32>, b: i32, px: f32) -> f32 {
  let o = parts(p, b);
  if (o.all > 0.02) { return 0.0; }
  let w = px * 0.75;
  var ink = line(o.all, w * 1.3, px);
  let v0 = bv(b, 0); let v1 = bv(b, 1); let v6 = bv(b, 6);
  // the wing's edge where it lies over the body, and its feathers: primaries along it, coverts as scallops
  if (o.wing < 0.002) {
    let wg = wings(p, b);
    ink = max(ink, line(o.wing, w, px));
    // where the near wing lies over the far one, its edge
    if (wg.w < 0.5) { ink = max(ink, line(wg.x, w, px)); }
    let along = wg.y;
    let across = wg.z;
    // the flight feathers: lines from the trailing edge's notches running out toward the tip
    let tip = smoothstep(0.25, 0.4, along);
    let fl = abs(fract(along * 9.0 + (1.0 - across) * 0.9) - 0.5) * 2.0;
    ink = max(ink, tip * (1.0 - smoothstep(0.08, 0.2, fl)) * step(across, 0.55) * step(o.wing, -px));
    // the coverts: rows of scallops over the wing's fore part
    let sc = vec2(along * 13.0, across * 2.5);
    let cell = fract(sc) - vec2(0.5, 0.15);
    let arc = abs(length(cell) - 0.45);
    let fore = smoothstep(0.2, 0.6, across) + (1.0 - smoothstep(0.2, 0.35, along));
    ink = max(ink, clamp(fore, 0.0, 1.0) * (1.0 - smoothstep(0.03, 0.09, arc)) * step(o.wing, -px * 1.5) * 0.8);
    // the far wing in shadow: hatched
    if (wg.w > 0.5) { ink = max(ink, 0.5 * (1.0 - smoothstep(0.2, 0.5, abs(fract((p.x + p.y) * 230.0) - 0.5) * 2.0))); }
  }
  // hatching under the body: diagonal strokes thickening toward the belly's shadow
  if (o.body < 0.0 && o.wing > 0.0) {
    let q = ell_local(p, v0.xy, v0.zw, v1.x);
    let shade = clamp(-q.y - 0.05, 0.0, 1.0);
    let h = abs(fract((p.x * v6.w + p.y) * 160.0) - 0.5) * 2.0;
    ink = max(ink, (1.0 - smoothstep(shade * 0.55, shade * 0.55 + 0.25, h)) * shade);
  }
  // the head and neck: short streaks
  if (o.head < 0.0 && o.bill > 0.0) {
    let g = p * vec2(140.0, 60.0);
    let r = hash2(floor(g) + f32(b) * 17.0);
    let f = fract(g);
    ink = max(ink, step(0.72, r) * (1.0 - smoothstep(0.12, 0.3, abs(f.x - 0.5))) * step(0.2, f.y) * step(f.y, 0.8) * 0.8);
  }
  // the bill's line, the eye's ring and its pupil, the tail's feathers
  ink = max(ink, line(o.bill, w, px));
  ink = max(ink, line(o.eye, w * 0.8, px));
  ink = max(ink, fill(length(p - v1.zw) - v1.y * 0.12, px));
  if (o.tail < 0.0) { ink = max(ink, 0.6 * (1.0 - smoothstep(0.15, 0.35, abs(fract(seg(p, bv(b, 7).xy, bv(b, 7).zw).x * 260.0) - 0.5) * 2.0))); }
  // the toes: three lines over each web
  if (o.feet < 0.0) {
    for (var l = 0; l < 2; l++) {
      let a = bv(b, 8 + 2 * l); let t = bv(b, 9 + 2 * l);
      if (t.z <= 0.0) { continue; }
      let ax = normalize(t.xy - a.zw + vec2(1e-5, 0.0));
      let nx = vec2(-ax.y, ax.x);
      for (var k = -1; k <= 1; k++) {
        let end = t.xy + nx * t.z * 0.85 * f32(k);
        ink = max(ink, line(seg(p, a.zw, end).x, w * 0.7, px) * 0.9);
      }
    }
  }
  return ink;
}

// Each of the colourist's washes on a bird: (colour as a filter, how much) at a point a little off the line.
fn bird_wash(p: vec2<f32>, b: i32, px: f32) -> vec4<f32> {
  let o = parts(p, b);
  if (o.all > 0.0) { return vec4(1.0, 1.0, 1.0, 0.0); }
  let v0 = bv(b, 0); let v1 = bv(b, 1);
  let q = ell_local(p, v0.xy, v0.zw, v1.x);
  // brown on the wing, the back and the tail; a pale cinnamon on the head and neck; blue-grey on the bill;
  // yellow in the eye; the belly left white paper
  var c = vec4(1.0, 1.0, 1.0, 0.0);
  if (o.head < 0.0) { c = vec4(0.93, 0.83, 0.70, 1.0); }
  if (o.body < 0.0 && q.y > 0.35) { c = vec4(0.60, 0.44, 0.30, 1.0); }
  if (o.wing < 0.0) { c = select(vec4(0.52, 0.37, 0.24, 1.0), vec4(0.44, 0.31, 0.21, 1.0), wings(p, b).w > 0.5); }
  if (o.tail < 0.0) { c = vec4(0.40, 0.30, 0.22, 1.0); }
  if (o.bill < 0.0) { c = vec4(0.55, 0.62, 0.70, 1.0); }
  if (o.eye < 0.0) { c = vec4(1.0, 0.86, 0.25, 1.0); }
  return c;
}

// The ground of North Seymour (uplifted lava, low): its stony edge, boulders, a palo santo's bare branches.
fn shore_ink(p: vec2<f32>, px: f32, seed: f32) -> f32 {
  var ink = 0.0;
  let edge = GROUND + 0.012 * (fbm(vec2(p.x * 14.0, 1.0)) - 0.5) + 0.004;
  ink = max(ink, line(p.y - edge, px * 0.9, px));
  if (p.y < edge) {
    // the lava's rubble: short broken strokes, closer toward the foot of the picture
    let g = vec2(p.x * 90.0, p.y * 140.0);
    let r = hash2(floor(g));
    let dens = mix(0.55, 0.85, clamp((edge - p.y) / edge, 0.0, 1.0));
    let f = fract(g);
    ink = max(ink, step(1.0 - dens * 0.6, r) * (1.0 - smoothstep(0.1, 0.25, abs(f.y - 0.5))) * step(0.15, f.x) * step(f.x, 0.85));
  }
  // boulders
  for (var k = 0; k < 2; k++) {
    let c = vec2(0.40 + 0.33 * f32(k), GROUND - 0.06 - 0.05 * f32(k));
    let ax = vec2(0.05 - 0.012 * f32(k), 0.03);
    let wob = 0.006 * (noise2(vec2(atan2(p.y - c.y, p.x - c.x) * 2.0, f32(k) * 7.0)) - 0.5);
    let d = ell(p, c, ax, 0.12) + wob;
    ink = max(ink, line(d, px * 0.9, px));
    if (d < 0.0 && p.y < c.y) { ink = max(ink, 1.0 - smoothstep(0.2, 0.45, abs(fract((p.x - p.y) * 190.0) - 0.5) * 2.0)); }
  }
  // the palo santo at the left: a trunk and its forked bare branches
  let base = vec2(0.035, GROUND + 0.005);
  var t = seg(p, base, base + vec2(0.012, 0.22)).x - 0.006;
  t = min(t, seg(p, base + vec2(0.006, 0.12), base + vec2(0.07, 0.25)).x - 0.003);
  t = min(t, seg(p, base + vec2(0.01, 0.17), base + vec2(-0.03, 0.29)).x - 0.0025);
  t = min(t, seg(p, base + vec2(0.04, 0.19), base + vec2(0.05, 0.31)).x - 0.002);
  t = min(t, seg(p, base + vec2(0.012, 0.22), base + vec2(0.02, 0.33)).x - 0.002);
  ink = max(ink, fill(t, px));
  return ink;
}

// The sky ruled with the engraver's lines, heavier toward the top; the sea's horizontal lines; Daphne
// Major on the horizon; a frigatebird crossing, a little further on in each drawing.
fn sky_sea_ink(p: vec2<f32>, px: f32, horizon: f32, frame: f32) -> f32 {
  var ink = 0.0;
  if (p.y > horizon) {
    let k = clamp((p.y - horizon) / (1.0 - horizon), 0.0, 1.0);
    let rule = abs(fract(p.y * 110.0) - 0.5) * 2.0;
    ink = (1.0 - smoothstep(k * 0.32, k * 0.32 + 0.14, rule)) * smoothstep(0.15, 0.7, k) * 0.75;
    // the island: a low flat-topped cone on the horizon
    let ix = (p.x - 0.62) / 0.11;
    let top = horizon + 0.035 * clamp(1.0 - pow(abs(ix), 3.0), 0.0, 1.0) * step(abs(ix), 1.0);
    if (p.y < top) { ink = max(ink, 0.7 * (1.0 - smoothstep(0.3, 0.6, abs(fract((p.x + p.y) * 210.0) - 0.5) * 2.0))); }
    ink = max(ink, line(p.y - top, px * 0.6, px) * step(abs(ix), 1.0));
    // a frigatebird, long bent wings and a forked tail
    let fx = fract(frame / 13.0 + 0.1) * 1.1 - 0.15;
    let f = vec2(fx, 0.86 + 0.02 * sin(frame * 0.48));
    let flap = 0.004 * sin(frame * 1.4);
    var d = seg(p, f + vec2(-0.05, 0.012 + flap), f + vec2(-0.018, -0.002)).x;
    d = min(d, seg(p, f + vec2(-0.018, -0.002), f).x);
    d = min(d, seg(p, f, f + vec2(0.02, 0.0)).x);
    d = min(d, seg(p, f + vec2(0.02, 0.0), f + vec2(0.055, 0.014 + flap)).x);
    ink = max(ink, fill(d - 0.0018, px));
  } else {
    let k = clamp((horizon - p.y) / 0.2, 0.0, 1.0);
    let wave = p.y + 0.002 * sin(p.x * 120.0 + p.y * 300.0);
    let rule = abs(fract(wave * mix(150.0, 70.0, k)) - 0.5) * 2.0;
    ink = (1.0 - smoothstep(0.12, 0.3, rule)) * 0.55 * step(0.5, noise2(vec2(p.x * 30.0, wave * mix(150.0, 70.0, k))));
  }
  ink = max(ink, line(p.y - horizon, px * 0.6, px));
  return ink;
}

fn bird_visible(p: vec2<f32>, sea: bool) -> bool { return !sea || p.y > WATER - 0.004; }

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let cell = u.v[0];
  let uv = (i.pos.xy - cell.xy) / cell.zw;
  let p = vec2(uv.x * CW, 1.0 - uv.y);
  let px = 1.0 / cell.w;
  let scene = u.v[1];
  let sea = scene.x > 0.5;
  let frame = scene.y;
  let seed = scene.w;
  // the colourist's hand: each drawing's washes a little off the line, their edges wavering
  let off = (vec2(hash2(vec2(frame, seed)), hash2(vec2(seed, frame + 3.0))) - 0.5) * 0.012;
  let pw = p + off + (vec2(noise2(p * 40.0 + frame), noise2(p * 40.0 + 11.0 + frame)) - 0.5) * 0.006;
  let horizon = select(0.42, 0.56, sea);

  // the block's black line
  var ink = 0.0;
  if (sea || p.y > GROUND + 0.006) { ink = sky_sea_ink(p, px, horizon, frame); }
  if (!sea) { ink = max(ink * step(GROUND + 0.006, p.y), shore_ink(p, px, seed)); }
  // the twig on the ground, and the splash with the shoal's glints under it
  let tw = u.v[2];
  if (tw.z > 0.0) { ink = max(ink, fill(seg(p, tw.xy, tw.zw).x - 0.0025, px)); }
  let sp = u.v[3];
  var spray = 1.0;
  if (sea && sp.z > 0.0) {
    // the splash: a crown of spray thrown up and out, drops at its ends, a white column in its middle
    let rise = sp.z;
    let h = 0.05 + 0.13 * rise;
    let up = clamp((p.y - WATER) / h, 0.0, 1.0);
    spray = max(abs(p.x - sp.x) - 0.022 * (1.0 - up) * rise, max(WATER - p.y, p.y - WATER - h));
    var crown = 1.0;
    for (var k = 0; k < 7; k++) {
      let a = 0.45 + f32(k) * 0.37;
      let tip = vec2(sp.x + cos(a) * (0.03 + 0.06 * (1.0 - rise)), WATER + sin(a) * h * 0.8);
      crown = min(crown, seg(p, vec2(sp.x + cos(a) * 0.01, WATER), tip).x - 0.0015);
      crown = min(crown, length(p - tip - vec2(cos(a), sin(a)) * 0.012) - 0.0035);
    }
    spray = min(spray, crown);
    ink = max(ink * step(0.0, spray), max(line(spray, px * 0.8, px), fill(crown, px) * 0.85));
  }
  if (sea) {
    // the shoal: little fish dashes under the surface
    let g = (p - vec2(0.25, 0.1)) * vec2(60.0, 120.0);
    let r = hash2(floor(g));
    let f = fract(g);
    let inside = smoothstep(0.24, 0.1, length((p - vec2(0.42, 0.24)) * vec2(1.0, 2.6)));
    ink = max(ink, step(0.6, r) * inside * (1.0 - smoothstep(0.15, 0.3, abs(f.y - 0.5))) * step(0.2, f.x) * step(f.x, 0.7));
  }
  // the birds (her behind him), each white within its contour
  var feet = 0.0;
  var wash = vec3(1.0);
  for (var b = 1; b >= 0; b--) {
    if (!bird_visible(p, sea)) { continue; }
    let o = parts(p, b);
    if (o.all < 0.0) { ink = 0.0; }
    ink = max(ink, bird_ink(p, b, px));
  }
  // the washes, laid after the print, off its line
  let ground_edge = GROUND + 0.012 * (fbm(vec2(pw.x * 14.0, 1.0)) - 0.5);
  let hz = horizon + 0.003;
  let grain = 0.85 + 0.3 * fbm(pw * 90.0 + seed);
  if (pw.y > hz) {
    // the sky's wash, thinning toward the horizon and stopping short of it
    let k = smoothstep(0.02, 0.25, pw.y - hz) * (0.8 + 0.4 * fbm(pw * 6.0 + seed));
    wash = mix(vec3(1.0), vec3(0.70, 0.84, 0.95), clamp(k, 0.0, 1.0));
    let ix = (pw.x - 0.62) / 0.11;
    if (abs(ix) < 1.0 && pw.y < hz + 0.035 * (1.0 - pow(abs(ix), 3.0))) { wash = vec3(0.72, 0.74, 0.80); }
  } else if (sea || pw.y > ground_edge) {
    wash = mix(vec3(0.55, 0.75, 0.80), vec3(0.42, 0.62, 0.72), smoothstep(hz, hz - 0.2, pw.y));
  } else {
    wash = mix(vec3(0.78, 0.66, 0.52), vec3(0.62, 0.52, 0.44), fbm(pw * 18.0));
  }
  if (!sea) {
    let base = vec2(0.035, GROUND + 0.005);
    if (seg(pw, base, base + vec2(0.012, 0.22)).x < 0.008) { wash = vec3(0.78, 0.78, 0.74); }
  }
  if (sea && spray < 0.0) { wash = vec3(1.0); }
  for (var b = 1; b >= 0; b--) {
    if (!bird_visible(pw, sea)) { continue; }
    let o = parts(pw, b);
    if (o.all < 0.0) {
      let c = bird_wash(pw, b, px);
      wash = mix(vec3(1.0), c.rgb, c.a);
      // the feet's place: the drum colours it by how well fed each bird is
      feet = select(0.0, select(0.5, 1.0, b == 0), o.feet < 0.0 && o.wing > 0.0);
      // a wash pools darker at its edge
      let rim = smoothstep(-0.004, 0.0, max(o.wing, -0.01) * step(o.wing, 0.0) + select(0.0, o.all, o.wing > 0.0));
      wash = wash * mix(1.0, 0.92, rim * c.a);
    }
  }
  if (!sea && seg(pw, tw.xy, tw.zw).x < 0.004 && tw.z > 0.0) { wash = vec3(0.70, 0.58, 0.42); }
  wash = mix(vec3(1.0), wash, clamp(grain, 0.0, 1.2));
  let paper = vec3(0.96, 0.93, 0.85) * (0.97 + 0.03 * noise2(p * 300.0));
  let col = paper * wash * (1.0 - 0.9 * clamp(ink, 0.0, 1.0));
  return vec4(col, feet);
}
