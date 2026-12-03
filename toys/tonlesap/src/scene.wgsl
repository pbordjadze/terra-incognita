// The light in front of the lens: the Tonlé Sap from a platform on its bank, in linear light (no plate yet).
// Drawn each frame into the exposure (`plate.rs` blends it in with the shutter's share), so what moves
// smears and what stands still stays sharp. World in metres: x across (right is downstream), z away,
// elevations above the dry season's low water (`drift.rs`).

struct S {
  // scene px wide, high, time (s), plate width over height
  a: vec4<f32>,
  // the eye's elevation, the horizon (share of height from the top), focal length (plate heights), the water's level
  cam: vec4<f32>,
  // the current (m/s, + backward, which runs left), the year's day, the monsoon (0 dry .. 1 wet), the walker's place
  river: vec4<f32>,
  // the rafts (x, z, size, seed), the sampans (x, z, way * (1 + stroke), seed), the racing boat (x, z, length, on)
  things: array<vec4<f32>, 24>,
};
@group(0) @binding(0) var<uniform> s: S;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

const CLUMPS: i32 = 20;
const BOATS: i32 = 2;
const RACER: i32 = 22;
// the village's bank across the water, and the two mooring poles in front
const FAR: f32 = 85.0;
const BANK: f32 = 3.0;
const FLOOR: f32 = 10.5;
const NONE: f32 = 1.0e9;

fn h1(x: f32) -> f32 { return fract(sin(x * 127.1) * 43758.5453); }
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn n1(x: f32) -> f32 { let i = floor(x); let f = fract(x); return mix(h1(i), h1(i + 1.0), f * f * (3.0 - 2.0 * f)); }
fn n2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), w.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 { return 0.5 * n2(p) + 0.3 * n2(p * 2.03 + 7.1) + 0.2 * n2(p * 4.1 - 3.3); }

// What is hit: colour and whether anything is (a = 1).
fn over(base: vec4<f32>, top: vec4<f32>) -> vec4<f32> { return select(base, top, top.a > 0.5); }

// --- the sky -------------------------------------------------------------------------------------------
fn sky(u: f32, up: f32) -> vec3<f32> {
  // up: how far above the horizon, as a slope (elevation over distance)
  let wet = s.river.z;
  let a = clamp(up * 2.2, 0.0, 1.0);
  var c = mix(vec3<f32>(0.74, 0.82, 0.9), mix(vec3<f32>(0.36, 0.54, 0.88), vec3<f32>(0.55, 0.62, 0.74), wet), sqrt(a));
  // the monsoon's towering clouds, the dry season's thin haze; they drift slowly
  let p = vec2<f32>(u / max(up + 0.06, 0.06) * 0.35 + s.a.z * 0.004, 1.0 / (up + 0.08));
  let cloud = smoothstep(0.42 - 0.12 * wet, 0.75, fbm(p * vec2<f32>(1.0, 0.45)));
  let lit = 0.78 + 0.3 * fbm(p * 2.0 + 3.0);
  c = mix(c, vec3<f32>(0.95, 0.94, 0.9) * lit * mix(1.0, 0.82, wet), cloud * (0.45 + 0.5 * wet));
  return c * 1.05;
}

// --- the far bank, a flat cut-out at FAR --------------------------------------------------------------
fn bank_top(x: f32) -> f32 { return BANK + 0.4 * n1(x * 0.15) - 0.25 * n1(x * 0.6); }

fn far_bank(x: f32, e: f32) -> vec4<f32> {
  let top = bank_top(x);
  var c = vec4<f32>(0.0);
  // the mud face of the bank, banded by the year's old waterlines
  if (e < top) {
    let band = 0.5 + 0.5 * sin(e * 6.0 + n1(x * 0.3) * 2.0);
    c = vec4<f32>(mix(vec3<f32>(0.5, 0.4, 0.28), vec3<f32>(0.4, 0.33, 0.24), band) * (0.85 + 0.2 * n1(x * 1.3)), 1.0);
  }
  // the trees along it: round crowns on short trunks, a dark green mass
  let cell = floor(x / 7.0);
  let tx = (cell + 0.5 + 0.4 * (h1(cell) - 0.5)) * 7.0;
  let th = 8.0 + 6.0 * h1(cell + 3.1);
  let r = 3.0 + 3.0 * h1(cell + 7.7);
  let cy = top + th;
  let d = length(vec2<f32>((x - tx) / (r * 1.25), (e - cy) / r));
  let mass = top + 6.0 + 5.0 * fbm(vec2<f32>(x * 0.12, 1.0));
  if (d < 1.0 + 0.25 * (n2(vec2<f32>(x, e) * 0.7) - 0.5) || (e < mass && e > top - 0.2)) {
    let clumps = n2(vec2<f32>(x, e) * 1.3);
    let shade = 0.5 + 0.45 * clamp((e - top) / (th + r), 0.0, 1.0) + 0.45 * (clumps - 0.5);
    c = vec4<f32>(mix(vec3<f32>(0.17, 0.3, 0.12), vec3<f32>(0.32, 0.45, 0.17), clumps) * shade, 1.0);
  }
  if (abs(x - tx) < 0.25 && e > top - 0.5 && e < cy - r * 0.7) {
    c = vec4<f32>(0.22, 0.18, 0.14, 1.0);
  }
  // sugar palms, tall over the rest: a thin trunk and a ball of fans
  let pc = floor(x / 11.0);
  let px = (pc + 0.5 + 0.6 * (h1(pc + 11.0) - 0.5)) * 11.0;
  let ph = top + 15.0 + 4.0 * h1(pc + 5.0);
  if (h1(pc + 2.0) > 0.25) {
    if (abs(x - px) < 0.32 && e > top && e < ph) {
      c = vec4<f32>(0.26, 0.22, 0.17, 1.0);
    }
    let q = vec2<f32>(x - px, e - ph);
    let ang = atan2(q.y, q.x);
    let spikes = abs(sin(ang * 13.0 + h1(pc) * 6.0)) * 0.5 + abs(sin(ang * 31.0 + 1.7)) * 0.4;
    let fan = 1.9 + 1.1 * spikes + 0.4 * n1(ang * 5.0 + pc);
    let lq = length(q);
    if (lq < fan && q.y > -2.0) {
      let lit = 0.7 + 0.35 * clamp((q.y - q.x * 0.5 + 2.0) / 4.0, 0.0, 1.0) + 0.2 * (n2(q * 3.0) - 0.5);
      c = vec4<f32>(vec3<f32>(0.28, 0.42, 0.17) * lit, 1.0);
    }
    // the old fronds hanging dead under the crown
    if (lq < 2.3 && q.y < -0.6 && q.y > -2.6 && abs(q.x) < 1.2 && n2(q * 4.0) > 0.45) {
      c = vec4<f32>(0.46, 0.38, 0.25, 1.0);
    }
  }
  // the village: houses on tall stilts standing on the bank, in front of the trees
  for (var i = 0; i < 4; i = i + 1) {
    let h = houses(i);
    if (x > h.x0 - 1.0 && x < h.x1 + 1.0) {
      c = over(c, house(h, x, e, i == 1));
    }
  }
  // the haze over 260 m of wet air
  let haze = mix(0.1, 0.18, s.river.z);
  return vec4<f32>(mix(c.rgb, vec3<f32>(0.8, 0.82, 0.83), haze), c.a);
}

// --- a stilt house, seen from the front -----------------------------------------------------------------
struct House { x0: f32, x1: f32, z: f32, floor: f32, base: f32, seed: f32 };

fn houses(i: i32) -> House {
  switch i {
    case 0: { return House(-14.5, -9.0, FAR, FLOOR, BANK - 0.6, 0.13); }
    case 1: { return House(-5.5, 1.0, FAR, FLOOR + 0.3, BANK - 0.6, 0.41); }
    case 2: { return House(4.0, 9.5, FAR, FLOOR - 0.2, BANK - 0.6, 0.67); }
    default: { return House(12.5, 18.0, FAR, FLOOR, BANK - 0.6, 0.89); }
  }
}

fn thatch(x: f32, e: f32, seed: f32) -> vec3<f32> {
  let streak = n2(vec2<f32>(x * 9.0, e * 1.2 + seed * 40.0));
  let course = 0.5 + 0.5 * sin(e * 7.0);
  return vec3<f32>(0.55, 0.45, 0.3) * (0.7 + 0.25 * streak + 0.12 * course);
}

fn person(q: vec2<f32>, shirt: vec3<f32>) -> vec4<f32> {
  // q: metres from the feet; standing 1.6 m
  if (length(q - vec2<f32>(0.0, 1.47)) < 0.13) { return vec4<f32>(0.3, 0.21, 0.15, 1.0); }
  if (abs(q.x) < 0.2 - 0.04 * q.y && q.y > 0.75 && q.y < 1.36) { return vec4<f32>(shirt, 1.0); }
  if (abs(q.x) < 0.17 && q.y >= 0.0 && q.y <= 0.75) { return vec4<f32>(0.22, 0.2, 0.26, 1.0); }
  return vec4<f32>(0.0);
}

fn house(h: House, x: f32, e: f32, near: bool) -> vec4<f32> {
  let w = h.x1 - h.x0;
  let X = (x - h.x0) / w;
  let fl = h.floor;
  let eave = fl + 2.5;
  let ridge = fl + 5.0;
  var c = vec4<f32>(0.0);
  // the stilts, a row of rough posts, and their cross-braces
  let posts = X * 6.0;
  let pd = abs(fract(posts + 0.5) - 0.5) * w / 6.0;
  if (X > -0.02 && X < 1.02 && e > h.base - 0.5 && e < fl) {
    if (pd < 0.13 + 0.03 * n1(e * 3.0 + floor(posts))) {
      c = vec4<f32>(vec3<f32>(0.33, 0.27, 0.2) * (0.7 + 0.3 * n1(e * 2.0 + floor(posts) * 5.0)), 1.0);
    }
    let brace = abs(fract((e - h.base) / 3.0 + X * 2.0) - 0.5);
    if (brace < 0.015 && e > h.base + 0.5 && e < fl - 0.4) {
      c = vec4<f32>(0.3, 0.25, 0.19, 1.0);
    }
  }
  // the ladder down to the boat
  if (abs(X - 0.16) < 0.05 && e > h.base && e < fl) {
    let rung = fract(e * 3.0) < 0.18;
    if (abs(X - 0.16) > 0.038 || rung) { c = vec4<f32>(0.36, 0.3, 0.22, 1.0); }
  }
  // the floor's beam and the veranda's edge
  if (X > -0.04 && X < 1.04 && e >= fl - 0.3 && e < fl + 0.05) {
    c = vec4<f32>(0.24, 0.19, 0.14, 1.0);
  }
  // walls of plaited palm leaf, shaded under the eaves, with a dark door and a shutter open
  if (X > 0.04 && X < 0.96 && e >= fl + 0.05 && e < eave) {
    // some houses of plaited palm leaf, some of weathered planks
    let planks = h.seed > 0.5;
    let rib = select(0.85 + 0.15 * sin(x * 22.0) * sin(e * 20.0),
                     0.8 + 0.2 * n1(floor(x * 4.0) * 3.1 + h.seed * 20.0) - 0.15 * step(0.92, fract(x * 4.0)),
                     planks);
    let tone = select(vec3<f32>(0.62, 0.52, 0.37), vec3<f32>(0.46, 0.36, 0.26), planks);
    var wall = tone * rib * (0.75 + 0.25 * (e - fl) / 2.5);
    wall = wall * mix(1.0, 0.55, smoothstep(eave - 0.9, eave, e));
    let door = 0.3 + 0.3 * h.seed;
    if (abs(X - door) < 0.07 && e < fl + 1.9) { wall = wall * 0.35; }
    if (abs(X - door - 0.32) < 0.08 && e > fl + 0.9 && e < fl + 1.6) { wall = wall * 0.4; }
    // a cloth hung out on the rail to dry
    if (h.seed < 0.3 && X > 0.6 && X < 0.82 && e > fl + 0.3 && e < fl + 1.0) {
      wall = vec3<f32>(0.75, 0.32, 0.24) * (0.85 + 0.15 * sin(x * 30.0));
    }
    c = vec4<f32>(wall, 1.0);
  }
  // the veranda's rail along the front
  if (X > -0.02 && X < 1.02 && e > fl + 0.05 && e < fl + 0.9 && (abs(e - fl - 0.85) < 0.05 || fract(X * 14.0) < 0.12)) {
    c = vec4<f32>(0.3, 0.24, 0.17, 1.0);
  }
  // the thatched roof: a hip, wider than the walls at the eaves
  let over_ = 0.1 - 0.42 * clamp((e - eave) / (ridge - eave), 0.0, 1.0);
  if (e >= eave && e < ridge && X > -over_ && X < 1.0 + over_) {
    let lit = select(0.78, 1.0, X < 0.5 + 0.3 * (e - eave) / (ridge - eave) - 0.15);
    c = vec4<f32>(thatch(x, e, h.seed) * lit, 1.0);
  }
  if (e >= eave - 0.12 && e < eave && X > -0.1 && X < 1.1) {
    c = vec4<f32>(0.3, 0.24, 0.16, 1.0);
  }
  if (near) {
    // the man sitting still on the veranda's edge, legs hanging: he is sharp on every plate
    let m = vec2<f32>(x - (h.x0 + 0.64 * w), e - fl);
    if (length(m - vec2<f32>(0.0, 1.02)) < 0.13) { c = vec4<f32>(0.3, 0.21, 0.15, 1.0); }
    if (abs(m.x) < 0.2 && m.y > 0.4 && m.y < 0.9) { c = vec4<f32>(0.78, 0.76, 0.7, 1.0); }
    if (abs(m.x - 0.05) < 0.13 && m.y > -0.55 && m.y <= 0.4) { c = vec4<f32>(0.2, 0.18, 0.24, 1.0); }
    // the woman walking the veranda: on a long plate, a ghost
    let wx = h.x0 + (0.2 + 0.55 * s.river.w) * w;
    let p = person(vec2<f32>(x - wx, e - fl - 0.05), vec3<f32>(0.62, 0.22, 0.2));
    c = over(c, p);
  }
  return c;
}

// --- boats ---------------------------------------------------------------------------------------------
fn sampan(b: vec4<f32>, x: f32, e: f32, level: f32) -> vec4<f32> {
  let way = sign(b.z);
  let stroke = fract(abs(b.z));
  let lx = (x - b.x) * way;
  var c = vec4<f32>(0.0);
  let a = abs(lx) / 2.6;
  // a long low hull, its ends rising to points
  let keel = level - 0.05 + 0.35 * smoothstep(0.55, 1.0, a);
  let gunwale = level + 0.38 + 0.22 * a * a * a;
  if (a < 1.0 && e > keel && e < gunwale) {
    let strake = select(0.85, 1.15, e > gunwale - 0.1);
    c = vec4<f32>(vec3<f32>(0.4, 0.29, 0.18) * strake * (0.85 + 0.2 * n1(lx * 3.0 + b.w * 9.0)), 1.0);
  }
  // a passenger sitting low amidships under a hat, and the rower standing at the stern
  let pq = vec2<f32>(lx - 0.4, e - level - 0.38);
  if (length(pq - vec2<f32>(0.0, 0.62)) < 0.13 || (abs(pq.x) < 0.22 && pq.y > 0.0 && pq.y < 0.55)) {
    c = vec4<f32>(0.32, 0.3, 0.38, 1.0);
  }
  if (abs(pq.y - 0.8) < 0.05 && abs(pq.x) < 0.32) { c = vec4<f32>(0.66, 0.58, 0.4, 1.0); }
  let rx = -1.9;
  c = over(c, person(vec2<f32>(lx - rx, e - level - 0.35), vec3<f32>(0.8, 0.78, 0.72)));
  // the oar, pushed forward from the hands, its blade swinging through the stroke
  let swing = sin(6.2831 * stroke);
  let hand = vec2<f32>(rx + 0.3 + 0.3 * swing, level + 1.45);
  let blade = vec2<f32>(rx - 1.2 + 1.1 * swing, level - 0.1);
  let d = vec2<f32>(lx, e) - hand;
  let ab = blade - hand;
  let k = clamp(dot(d, ab) / dot(ab, ab), 0.0, 1.0);
  if (length(d - ab * k) < 0.045 && e > level) {
    c = vec4<f32>(0.34, 0.27, 0.18, 1.0);
  }
  return c;
}

fn racer(b: vec4<f32>, x: f32, e: f32, level: f32) -> vec4<f32> {
  if (b.w < 0.5) { return vec4<f32>(0.0); }
  let lx = x - b.x;
  let half = b.z * 0.5;
  var c = vec4<f32>(0.0);
  // a long dugout, its prow raised like a naga's head
  let rise = 0.7 * smoothstep(half - 3.0, half, lx);
  if (abs(lx) < half && e > level - 0.1 && e < level + 0.45 + rise) {
    let stripe = abs(e - level - 0.25) < 0.07;
    c = vec4<f32>(select(vec3<f32>(0.2, 0.14, 0.1), vec3<f32>(0.75, 0.55, 0.2), stripe), 1.0);
  }
  // forty paddlers kneeling in a row, in the pagoda's colours, digging together
  let seat = fract(lx / 0.6);
  let n = floor(lx / 0.6);
  let lean = 0.12 * sin(s.a.z * 7.0 - n * 0.1);
  let body = vec2<f32>(seat - 0.5 - lean * (e - level - 0.4), e - level - 0.4);
  if (abs(lx) < half - 2.0 && abs(body.x) < 0.11 && body.y > 0.0 && body.y < 0.6) {
    c = vec4<f32>(0.75, 0.2, 0.16, 1.0);
  }
  if (abs(lx) < half - 2.0 && length(body - vec2<f32>(0.0, 0.72)) < 0.11) {
    c = vec4<f32>(0.3, 0.21, 0.15, 1.0);
  }
  let dig = sin(s.a.z * 7.0 - n * 0.1);
  let pl = vec2<f32>(seat - 0.5 + 0.25 * dig, e - level - 0.5);
  if (abs(lx) < half - 2.0 && abs(pl.x + 0.3 * pl.y) < 0.05 && pl.y < 0.0 && pl.y > -0.6 && e > level) {
    c = vec4<f32>(0.4, 0.3, 0.2, 1.0);
  }
  return c;
}

// --- two mooring poles standing in the river, from the bed to over the floors -------------------------
fn poles(i: i32) -> vec2<f32> {
  if (i == 0) { return vec2<f32>(-1.7, 16.0); }
  return vec2<f32>(2.9, 27.0);
}

fn pole(p: vec2<f32>, x: f32, e: f32) -> vec4<f32> {
  let w = 0.16 - 0.015 * e / 12.0;
  if (abs(x - p.x - 0.03 * e) < w && e < 12.4 - 0.4 * h1(p.x)) {
    let lit = select(0.75, 1.0, x - p.x - 0.03 * e < 0.0);
    let ring = select(1.0, 0.7, fract(e * 0.8) < 0.06);
    return vec4<f32>(vec3<f32>(0.36, 0.29, 0.21) * lit * ring * (0.85 + 0.2 * n1(e * 4.0 + p.x)), 1.0);
  }
  return vec4<f32>(0.0);
}

// --- the water -----------------------------------------------------------------------------------------
// what the water mirrors along a reflected ray: elevation at distance z is t*z + 2W - eye
fn mirrored(u: f32, t: f32, zw: f32, level: f32) -> vec3<f32> {
  let eye = s.cam.x;
  let f = s.cam.z;
  for (var i = 0; i < 2; i = i + 1) {
    let pz = poles(i);
    if (pz.y > zw) {
      let pc = pole(pz, u * pz.y / f, t * pz.y + 2.0 * level - eye);
      if (pc.a > 0.5) { return pc.rgb; }
    }
  }
  for (var i = 0; i < BOATS; i = i + 1) {
    let b = s.things[CLUMPS + i];
    if (b.y > zw) {
      let c = sampan(b, u * b.y / f, t * b.y + 2.0 * level - eye, level);
      if (c.a > 0.5) { return c.rgb; }
    }
  }
  let fb = far_bank(u * FAR / f, t * FAR + 2.0 * level - eye);
  if (fb.a > 0.5) { return fb.rgb; }
  return sky(u, t);
}

fn water(u: f32, t: f32, zw: f32, level: f32) -> vec3<f32> {
  let x = u * zw / s.cam.z;
  let flow = -s.river.x; // the plate's x runs downstream
  // ripples carried by the current, stretched along it; they tilt the mirror
  let p = vec2<f32>((x - flow * s.a.z) * 0.6, zw * 2.2);
  let rip = fbm(p) - 0.5;
  let tilt = rip * (0.004 + 0.006 * min(abs(flow), 1.5)) * (30.0 / (zw + 20.0));
  let refl = mirrored(u, max(t + tilt, 1e-4), zw, level);
  let wet = s.river.z;
  let body = mix(vec3<f32>(0.36, 0.33, 0.25), vec3<f32>(0.47, 0.36, 0.24), wet) * (0.9 + 0.2 * rip);
  // the nearer, the more you see into the silt; far off, all mirror
  let fres = 0.3 + 0.55 * smoothstep(10.0, 80.0, zw);
  var c = mix(body, refl * 0.92, fres);
  // the current's lines: slicks and glints drawn out along the flow
  let slick = n2(vec2<f32>((x - flow * s.a.z * 1.0) * 0.25, zw * 1.3));
  c = c * (0.9 + 0.22 * slick);
  // the sky caught on the ripples' backs, small and bright, carried on the current: on a long plate they
  // draw out into lines along it
  let gp = vec2<f32>((x - flow * s.a.z) * 1.6, zw * 3.0);
  let glint = smoothstep(0.86, 0.97, n2(gp)) * (0.5 + 0.5 * n2(gp * 0.21 + 4.0)) * smoothstep(14.0, 34.0, zw);
  c = c + vec3<f32>(1.1, 1.08, 1.0) * glint * (0.3 + 0.7 * fres) * (0.5 + 0.5 * min(abs(flow), 1.0));
  // the rafts of floating plants, and the darker water just round them
  for (var i = 0; i < CLUMPS; i = i + 1) {
    let r = s.things[i];
    let q = vec2<f32>(x - r.x, (zw - r.y) * 0.8);
    let rad = 1.3 * r.z;
    let d = length(q);
    if (d < rad * 1.8) {
      let edge = rad * (0.75 + 0.6 * (n2(q * 0.9 + r.w * 50.0) - 0.3) + 0.25 * n2(q * 3.0 + r.w * 20.0));
      if (d < edge * 1.15) { c = c * mix(0.8, 1.0, smoothstep(edge, edge * 1.15, d)); }
      if (d < edge) {
        // rounded leaves catching the light, crowded together
        let leaf = n2(q * 5.0 + r.w * 30.0);
        let lit = 0.6 + 0.7 * leaf * leaf;
        c = mix(vec3<f32>(0.2, 0.4, 0.1), vec3<f32>(0.42, 0.6, 0.2), leaf) * lit;
        if (leaf > 0.9 && h1(floor(q.x * 4.0) + r.w * 7.0) > 0.6) { c = vec3<f32>(0.62, 0.52, 0.75); }
      }
    }
  }
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = s.a.xy;
  let px = i.uv * size;
  let u = (px.x - 0.5 * size.x) / size.y;
  let v = px.y / size.y;
  let eye = s.cam.x;
  let hor = s.cam.y;
  let f = s.cam.z;
  let level = s.cam.w;
  let t = (v - hor) / f;

  // the sky, then the village's bank against it
  var c = sky(u, -t);
  var zs = NONE;
  let fb = far_bank(u * FAR / f, eye - t * FAR);
  if (fb.a > 0.5) { c = fb.rgb; zs = FAR; }

  // the water, where the eye meets it before the bank
  if (t > 0.0) {
    let zw = (eye - level) / t;
    if (zw < FAR) {
      c = water(u, t, zw, level);
      zs = zw;
    }
  }

  // what stands in the water: each where it is nearer than what is behind it
  let r = s.things[RACER];
  if (r.y < zs) {
    let rc = racer(r, u * r.y / f, eye - t * r.y, level);
    if (rc.a > 0.5) { c = rc.rgb; zs = r.y; }
  }
  for (var b = 0; b < BOATS; b = b + 1) {
    let bt = s.things[CLUMPS + b];
    if (bt.y < zs) {
      let bc = sampan(bt, u * bt.y / f, eye - t * bt.y, level);
      if (bc.a > 0.5) { c = bc.rgb; zs = bt.y; }
    }
  }
  for (var k = 0; k < 2; k = k + 1) {
    let pz = poles(k);
    if (pz.y < zs) {
      let pc = pole(pz, u * pz.y / f, eye - t * pz.y);
      if (pc.a > 0.5) { c = pc.rgb; zs = pz.y; }
    }
  }
  // the tropics' colours are stronger than these paints: lift them together
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  return vec4<f32>(max(mix(vec3<f32>(lum), c, 1.7), vec3<f32>(0.0)), 1.0);
}
