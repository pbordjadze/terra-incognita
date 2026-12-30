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
// the village's bank across the water
const FAR: f32 = 85.0;
const BANK: f32 = 3.0;
const FLOOR: f32 = 10.5;
const NONE: f32 = 1.0e9;
// the year's high water at the village (metres), marked on the stilts
const HIGH_WATER: f32 = 8.9;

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
  var c = mix(vec3<f32>(0.84, 0.86, 0.88), mix(vec3<f32>(0.36, 0.55, 0.95), vec3<f32>(0.5, 0.5, 0.92), wet), sqrt(a));
  // the monsoon's towering clouds, lit white on their tops and grey beneath; the dry season's thin haze;
  // they drift slowly
  let p = vec2<f32>(u / max(up + 0.06, 0.06) * 0.35 + s.a.z * 0.004, 1.0 / (up + 0.08));
  let f = fbm(p * vec2<f32>(1.0, 0.45));
  let cloud = smoothstep(0.44 - 0.12 * wet, 0.7, f);
  let top = fbm(p * vec2<f32>(1.0, 0.45) + vec2<f32>(0.0, 0.18));
  let lit = mix(0.72, 1.12, smoothstep(-0.1, 0.12, f - top + 0.05)) * (0.9 + 0.2 * fbm(p * 2.0 + 3.0));
  c = mix(c, vec3<f32>(1.0, 0.97, 0.9) * lit, cloud * (0.4 + 0.55 * wet));
  return c * 1.12;
}

// --- the far bank, a flat cut-out at FAR --------------------------------------------------------------
fn bank_top(x: f32) -> f32 { return BANK + 0.4 * n1(x * 0.15) - 0.25 * n1(x * 0.6); }

fn far_bank(x: f32, e: f32) -> vec4<f32> {
  let top = bank_top(x);
  var c = vec4<f32>(0.0);
  // the mud face of the bank, banded by the year's old waterlines
  if (e < top) {
    let band = 0.5 + 0.5 * sin(e * 6.0 + n1(x * 0.3) * 2.0);
    c = vec4<f32>(mix(vec3<f32>(0.5, 0.4, 0.28), vec3<f32>(0.4, 0.33, 0.24), band) * (0.85 + 0.2 * n1(x * 1.3)) * select(1.0, 0.6, e < HIGH_WATER), 1.0);
  }
  // downstream, a gap in the trees: the land runs flat to Phnom Penh, and the palace's spire stands there
  let gap = smoothstep(9.2, 9.8, x) * (1.0 - smoothstep(12.0, 12.6, x));
  // farther off, a second line of trees, paler in the haze, its top uneven with crowns and palms
  let far_top = top + (9.0 + 4.0 * fbm(vec2<f32>(x * 0.06, 7.0)) + 1.5 * crown(fract(x * 0.22 + n1(x * 0.07)) * 2.0 - 1.0)) * (1.0 - gap);
  if (e < far_top && e > top - 0.2) {
    let leaf = n2(vec2<f32>(x, e) * 0.5);
    let rim = smoothstep(far_top - 0.9, far_top - 0.1, e) * step(0.5, n1(x * 0.4));
    c = vec4<f32>(mix(vec3<f32>(0.24, 0.4, 0.2), vec3<f32>(0.4, 0.55, 0.28), leaf) * (0.75 + 0.2 * (e - top) / 12.0 + 0.5 * rim), 1.0);
  }
  // the trees along it: round crowns on short trunks, a green mass lit from above
  let cell = floor(x / 7.0);
  let tx = (cell + 0.5 + 0.4 * (h1(cell) - 0.5)) * 7.0;
  let th = 8.0 + 6.0 * h1(cell + 3.1);
  let r = 3.0 + 3.0 * h1(cell + 7.7);
  let cy = top + th;
  let d = length(vec2<f32>((x - tx) / (r * 1.25), (e - cy) / r));
  let mass = top + (6.0 + 5.0 * fbm(vec2<f32>(x * 0.12, 1.0))) * (1.0 - gap);
  let edge = 0.25 * (n2(vec2<f32>(x, e) * 0.7) - 0.5) + 0.12 * (n2(vec2<f32>(x, e) * 2.3) - 0.5);
  let crown = fract(x * 0.36 + 2.0 * n1(x * 0.11)) * 2.0 - 1.0;
  let bumps = (1.5 + 0.8 * h1(floor(x * 0.36 + 2.0 * n1(x * 0.11)))) * sqrt(max(0.0, 1.0 - crown * crown)) - 1.0;
  if ((d < 1.0 + edge && abs(tx - 10.9) > 2.6) || (e < mass + bumps * (1.0 - gap) + 0.3 * edge && e > top - 0.2)) {
    // leaves in clumps, each clump lit on its upper side and dark beneath
    let cp = vec2<f32>(x, e) * 0.8;
    let clumps = n2(cp);
    let under = n2(cp + vec2<f32>(0.0, 0.45));
    let lit = clamp(0.55 + 1.6 * (clumps - under), 0.25, 1.2);
    let high = clamp((e - top) / (th + r), 0.0, 1.0);
    let shade = (0.45 + 0.5 * high) * lit;
    c = vec4<f32>(mix(vec3<f32>(0.12, 0.26, 0.1), vec3<f32>(0.36, 0.52, 0.16), clumps) * shade, 1.0);
  }
  if (abs(tx - 10.9) > 2.6 && abs(x - tx) < 0.25 && e > top - 0.5 && e < cy - r * 0.7) {
    c = vec4<f32>(0.22, 0.18, 0.14, 1.0);
  }
  // coconut palms, tall over the rest: a leaning trunk and a crown of arching fronds
  let pc = floor(x / 9.0);
  for (var k = -1; k <= 1; k = k + 1) {
    let ci = pc + f32(k);
    if (h1(ci + 2.0) > 0.3 && abs(ci * 9.0 + 4.5 - 10.9) > 4.0) {
      let px = (ci + 0.5 + 0.5 * (h1(ci + 11.0) - 0.5)) * 9.0;
      c = over(c, palm(x, e, px, top, 13.0 + 6.0 * h1(ci + 5.0), (h1(ci + 8.0) - 0.5) * 2.0, h1(ci)));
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
  let haze = mix(0.1, 0.05, s.river.z);
  return vec4<f32>(mix(c.rgb, vec3<f32>(0.8, 0.82, 0.83), haze), c.a);
}

// A coconut palm at `px` from the ground at `base`, `height` tall, leaning `lean` (-1..1).
fn palm(x: f32, e: f32, px: f32, base: f32, height: f32, lean: f32, seed: f32) -> vec4<f32> {
  let crown = vec2<f32>(px + lean * height * 0.16, base + height);
  let q = vec2<f32>(x, e) - crown;
  if (abs(q.x) > 6.5 || q.y > 3.5 || q.y < -height - 1.0) { return vec4<f32>(0.0); }
  var c = vec4<f32>(0.0);
  // the trunk, curving, thinning, ringed with old leaf scars, lit on its left
  let k = clamp((e - base) / height, 0.0, 1.0);
  let tx = px + lean * height * 0.16 * k * k;
  let tw = 0.26 - 0.1 * k;
  let across = (x - tx) / tw;
  if (e > base - 0.3 && e < crown.y && abs(across) < 1.0) {
    let round = sqrt(1.0 - across * across);
    let ring = select(1.0, 0.78, fract(e * 2.2 + seed * 7.0) < 0.14);
    c = vec4<f32>(vec3<f32>(0.5, 0.42, 0.32) * (0.45 + 0.6 * round * (0.8 - 0.4 * across)) * ring, 1.0);
  }
  // the fronds: each leaves the crown and arches out and down, its leaflets hanging from the midrib
  let r = length(q);
  if (r < 6.2) {
    // each palm its own: how many fronds, how far they droop, one broken and hanging
    let fronds = 7 + i32(h1(seed * 17.0) * 4.0);
    let nf = f32(fronds);
    for (var i = 0; i < fronds; i = i + 1) {
      let fi = f32(i);
      let th = mix(-0.6 + 0.3 * h1(seed * 5.0), 3.7 - 0.3 * h1(seed * 6.0), (fi + 0.6 * h1(seed * 9.0 + fi)) / (nf - 0.5));
      let len = 4.2 + 1.6 * h1(seed * 13.0 + fi);
      let dir = vec2<f32>(cos(th), sin(th));
      let sl = clamp(dot(q, dir) / len, 0.0, 1.0);
      let broken = select(1.0, 3.5, h1(seed * 21.0 + fi) > 0.88);
      let droop = (1.6 + 1.4 * h1(seed * 2.0)) * (0.6 + 0.6 * abs(dir.x)) * broken;
      let on = dir * sl * len - vec2<f32>(0.0, droop * sl * sl);
      let off = q - on;
      let d = length(off);
      let w = 0.75 * sin(3.1416 * min(sl * 1.15, 1.0)) * (0.55 + 0.45 * sl);
      if (sl > 0.02 && d < w) {
        // leaflets hanging from the midrib: fine, slanting back, ragged at their tips
        let comb = fract(sl * len * 9.0 - d * 3.0 + 0.3 * n1(sl * 40.0 + fi));
        if (comb < 0.8 - 0.4 * (d / w) || d < 0.08) {
          let lit = 0.55 + 0.5 * clamp(off.y / w + 0.4, 0.0, 1.0) + 0.15 * sin(fi * 2.1);
          let dry = step(0.86, h1(seed * 3.0 + fi));
          c = vec4<f32>(mix(vec3<f32>(0.26, 0.48, 0.14), vec3<f32>(0.6, 0.5, 0.26), dry) * lit, 1.0);
        }
      }
    }
    // the nuts in a cluster under the crown
    if (length(q - vec2<f32>(0.1, -0.5)) < 0.55 && n2(q * 6.0) > 0.45) {
      c = vec4<f32>(0.34, 0.36, 0.12, 1.0);
    }
  }
  return c;
}

// The palace in Phnom Penh, a few kilometres downstream across flat land: the Throne Hall's tiered roofs
// and its spire, a small gold shape on the horizon through the gap in the trees. `u` across, `up` above the
// horizon (slopes).
fn palace(u: f32, up: f32) -> vec4<f32> {
  if (up > 0.045) { return vec4<f32>(0.0); }
  let x = (u - 0.193) * 1100.0;
  // the land: rice fields and far trees, flat to the city
  let land = -0.008 + 0.002 * n1(u * 900.0);
  var c = vec4<f32>(0.0);
  if (up < land + 0.004) { c = vec4<f32>(0.42, 0.5, 0.32, 1.0); }
  if (up < land) { c = vec4<f32>(0.5, 0.52, 0.36, 1.0); }
  // tiered roofs, steep, each tier narrower, with the horns at their gable ends
  let e = (up - land) * 1100.0;
  if (abs(x) > 40.0) { return c; }
  for (var i = 0; i < 3; i = i + 1) {
    let fi = f32(i);
    let base = 4.0 + fi * 5.5;
    let half = 26.0 - fi * 7.0;
    if (e > base && e < base + 6.5 && abs(x) < half - (e - base) * 1.6) {
      c = vec4<f32>(select(vec3<f32>(0.85, 0.5, 0.2), vec3<f32>(0.35, 0.55, 0.3), fract(e * 0.4) < 0.25), 1.0);
    }
  }
  if (e > 0.0 && e < 4.0 && abs(x) < 22.0) { c = vec4<f32>(0.9, 0.86, 0.74, 1.0); }
  // the spire, tall and slender, gold and white
  if (e > 20.0 && e < 58.0 && abs(x) < 3.2 * (1.0 - (e - 20.0) / 38.0) + 0.3) {
    c = vec4<f32>(select(vec3<f32>(0.95, 0.88, 0.7), vec3<f32>(1.0, 0.76, 0.3), fract(e * 0.15) < 0.5), 1.0);
  }
  if (c.a > 0.5) {
    // two kilometres of wet air
    return vec4<f32>(mix(c.rgb, vec3<f32>(0.85, 0.86, 0.86), 0.22), 1.0);
  }
  return c;
}

// --- a stilt house, seen from the front -----------------------------------------------------------------
struct House { x0: f32, x1: f32, z: f32, floor: f32, base: f32, seed: f32 };

fn houses(i: i32) -> House {
  switch i {
    case 0: { return House(-14.0, -9.6, FAR, FLOOR - 0.5, BANK - 0.6, 0.13); }
    case 1: { return House(-6.0, 1.6, FAR, FLOOR + 0.4, BANK - 0.6, 0.41); }
    case 2: { return House(4.4, 8.6, FAR, FLOOR - 0.9, BANK - 0.6, 0.67); }
    default: { return House(12.0, 18.5, FAR, FLOOR + 0.2, BANK - 0.6, 0.89); }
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
  // each house its own: a hip of thatch, a gable end of woven palm facing the river, a lean-to of tin, a
  // tall thatch with a veranda roof below it
  let kind = i32(h.seed * 4.0);
  let eave = fl + 2.2 + 0.6 * h.seed;
  let ridge = eave + 1.8 + 1.6 * fract(h.seed * 3.7);
  var c = vec4<f32>(0.0);
  // the house's side, seen a little from the camera's place: the wall facing the middle of the view,
  // in shade, its planks upright, and the roof's hip over it
  let mid = 0.5 * (h.x0 + h.x1);
  let sw = 0.05 * abs(mid);
  let sx = select(h.x0 - x, x - h.x1, mid < 0.0) / max(sw, 1e-3);
  if (sx > 0.0 && sx < 1.0) {
    let rise = sx * 0.25;
    if (e > fl - 0.3 + rise && e < eave - rise * 0.5) {
      let plank = 0.85 + 0.15 * step(0.85, fract(sx * 5.0));
      c = vec4<f32>(vec3<f32>(0.34, 0.27, 0.2) * plank * (0.8 + 0.2 * (e - fl) / 2.5), 1.0);
    }
    if (e > h.base + rise && e < fl - 0.3 && fract(sx * 1.0 + 0.02) < 0.12) {
      c = vec4<f32>(0.22, 0.18, 0.14, 1.0);
    }
    if (e >= eave - 0.12 - rise * 0.5 && e < ridge - (ridge - eave) * sx * 0.9) {
      c = vec4<f32>(thatch(x * 0.6, e, h.seed) * 0.62, 1.0);
    }
  }
  // the stilts, a row of rough posts, and their cross-braces
  let posts = X * 6.0;
  let pd = abs(fract(posts + 0.5) - 0.5) * w / 6.0;
  if (X > -0.02 && X < 1.02 && e > h.base - 0.5 && e < fl) {
    let pw = 0.14 + 0.03 * n1(e * 3.0 + floor(posts));
    if (pd < pw) {
      // round posts, lit on the left, darker where the floods have soaked them
      let side = (fract(posts + 0.5) - 0.5) * w / 6.0 / pw;
      let round = sqrt(max(1.0 - side * side, 0.0)) * (0.85 - 0.35 * side);
      // below the year's high water the posts are soaked dark and slimed, a pale line of dried scum at
      // the mark: as the lake drains the dark band stands out above the falling water
      let soaked = select(1.05, 0.5, e < HIGH_WATER) * select(1.0, 1.9, abs(e - HIGH_WATER) < 0.12);
      c = vec4<f32>(vec3<f32>(0.46, 0.37, 0.27) * (0.35 + 0.75 * round) * soaked * (0.85 + 0.25 * n1(e * 2.0 + floor(posts) * 5.0)), 1.0);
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
  let up = clamp((e - eave) / (ridge - eave), 0.0, 1.0);
  if (e >= eave && e < ridge) {
    if (kind == 1) {
      // a gable end facing the river: a triangle of woven palm under two eaves of thatch
      let half = 0.62 * (1.0 - up);
      if (abs(X - 0.5) < half) {
        let rim = abs(X - 0.5) > half - 0.07;
        let weave = 0.85 + 0.15 * sin(x * 18.0) * sin(e * 18.0);
        c = vec4<f32>(select(vec3<f32>(0.66, 0.56, 0.4) * weave * 0.85, thatch(x, e, h.seed) * 0.8, rim), 1.0);
      }
    } else if (kind == 2) {
      // a lean-to of corrugated tin, sloping down toward the river's right, grey and bright
      let top = eave + (ridge - eave) * 0.55 * (1.0 - X);
      if (X > -0.06 && X < 1.06 && e < top) {
        let flute = 0.8 + 0.25 * abs(sin(x * 25.0));
        c = vec4<f32>(vec3<f32>(0.62, 0.62, 0.6) * flute * mix(0.85, 1.05, X), 1.0);
      }
    } else {
      // a hip of thatch, wider than the walls at the eaves, a ridge along the top
      let steep = select(0.42, 0.3, kind == 3);
      let over_ = 0.1 - steep * up;
      if (X > -over_ && X < 1.0 + over_) {
        let lit = select(0.78, 1.0, X < 0.5 + 0.3 * up - 0.15);
        c = vec4<f32>(thatch(x, e, h.seed) * lit * select(1.0, 0.7, e > ridge - 0.15), 1.0);
      }
    }
  }
  if (kind == 3 && e >= fl + 1.6 && e < fl + 2.0 && X > -0.12 && X < 1.12) {
    // the veranda's own low roof, a shadow under it
    c = vec4<f32>(thatch(x, e * 3.0, h.seed) * 0.75, 1.0);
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

// --- the water -----------------------------------------------------------------------------------------
// what the water mirrors along a reflected ray: elevation at distance z is t*z + 2W - eye
fn mirrored(u: f32, t: f32, zw: f32, level: f32) -> vec3<f32> {
  let eye = s.cam.x;
  let f = s.cam.z;
  for (var i = 0; i < BOATS; i = i + 1) {
    let b = s.things[CLUMPS + i];
    if (b.y > zw) {
      let c = sampan(b, u * b.y / f, t * b.y + 2.0 * level - eye, level);
      if (c.a > 0.5) { return c.rgb; }
    }
  }
  let fb = far_bank(u * FAR / f, t * FAR + 2.0 * level - eye);
  if (fb.a > 0.5) { return fb.rgb; }
  return over(vec4<f32>(sky(u, t), 1.0), palace(u, t)).rgb;
}

// The current's share at distance z (as `drift::current_at`: slower toward the banks).
fn profile(z: f32) -> f32 {
  return 0.55 + 0.45 * sin(3.1416 * clamp((z - 5.0) / 73.0, 0.0, 1.0));
}

fn water(u: f32, t: f32, zw: f32, level: f32) -> vec3<f32> {
  let x = u * zw / s.cam.z;
  let flow = -s.river.x; // the plate's x runs downstream
  let carried = s.things[23].y * profile(zw);
  // ripples carried by the current, stretched along it; they tilt the mirror
  let p = vec2<f32>((x - carried) * 0.6, zw * 2.2);
  let rip = fbm(p) - 0.5;
  let tilt = rip * (0.0015 + 0.003 * min(abs(flow), 1.5)) * (30.0 / (zw + 20.0));
  let refl = mirrored(u, max(t + tilt, 1e-4), zw, level);
  let wet = s.river.z;
  let body = mix(vec3<f32>(0.46, 0.4, 0.28), vec3<f32>(0.56, 0.42, 0.26), wet) * (0.9 + 0.2 * rip);
  // the nearer, the more you see into the silt; far off, all mirror
  let fres = 0.6 + 0.35 * smoothstep(6.0, 70.0, zw);
  var c = mix(body, refl, fres);
  // the current's lines: slicks drawn out along the flow, and lines of foam and chaff riding it, long and
  // thin, carried one way across the plate while the river runs backward and the other once it turns (on
  // the plate the latest light weighs most, so each fleck draws a tail behind it)
  let slick = n2(vec2<f32>((x - carried) * 0.25, zw * 1.3));
  c = c * (0.93 + 0.14 * slick);
  let fq = vec2<f32>((x - carried) * 0.9 / (1.0 + zw * 0.05), t * 150.0);
  let line = smoothstep(0.8, 0.9, n2(fq * vec2<f32>(0.35, 1.0)));
  let flecks = smoothstep(0.45, 0.7, n2(fq * vec2<f32>(2.2, 0.6) + 9.0));
  let foam = line * flecks * (1.0 - smoothstep(35.0, 60.0, zw));
  c = mix(c, vec3<f32>(1.1, 1.06, 0.98), foam * 0.8);
  // the sky caught on the ripples' backs, small and bright, carried on the current: on a long plate they
  // draw out into lines along it
  let gp = vec2<f32>((x - carried) * 1.6, zw * 3.0);
  let glint = smoothstep(0.86, 0.97, n2(gp)) * (0.5 + 0.5 * n2(gp * 0.21 + 4.0)) * smoothstep(14.0, 34.0, zw);
  c = c + vec3<f32>(1.1, 1.08, 1.0) * glint * (0.3 + 0.7 * fres) * (0.5 + 0.5 * min(abs(flow), 1.0));
  // single plants of water hyacinth scattered on the water, riding the current: something always moving
  let cs = vec2<f32>(1.7, 1.3);
  let gq = vec2<f32>(x - carried, zw) / cs;
  let gc = floor(gq);
  if (zw < 40.0 && h2(gc + 0.5) > 0.62) {
    let m = gc + 0.5 + 0.35 * (vec2<f32>(h2(gc + 1.7), h2(gc + 3.1)) - 0.5);
    let pq = (gq - m) * cs * vec2<f32>(1.0, 0.75);
    let rad = 0.32 + 0.3 * h2(gc + 9.0);
    let dp = length(pq);
    if (dp < rad * 1.3) { c = c * mix(0.78, 1.0, smoothstep(rad, rad * 1.3, dp)); }
    if (dp < rad * (0.8 + 0.3 * n2(pq * 9.0 + gc))) {
      let leaf = n2(pq * 10.0 + gc * 3.0);
      c = mix(vec3<f32>(0.18, 0.4, 0.1), vec3<f32>(0.46, 0.66, 0.2), leaf) * (0.65 + 0.6 * leaf);
      if (h2(gc + 4.2) > 0.4 && length(pq - vec2<f32>(0.05, 0.08)) < 0.11) { c = vec3<f32>(4.2, 3.6, 5.2); }
    }
  }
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
        // the hyacinth's pale spikes of flowers standing up from the middle: the brightest things on the
        // water, so a long plate draws each into a streak with a sharp head and a fading tail
        // (a point, small and catching the sun far brighter than the leaves)
        let head = vec2<f32>(0.15 * (r.w - 0.5), 0.0);
        if (length(q - head) < 0.13 + 0.05 * r.z) { c = vec3<f32>(4.2, 3.6, 5.2); }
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
  var c = over(vec4<f32>(sky(u, -t), 1.0), palace(u, -t)).rgb;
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
  // the tropics' colours are stronger than these paints: lift them together
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  return vec4<f32>(max(mix(vec3<f32>(lum), c, 1.85), vec3<f32>(0.0)), 1.0);
}


// a crown's rounded top over u in -1..1 (the square written as a product: pow is undefined below 0)
fn crown(u: f32) -> f32 {
  return sqrt(max(0.0, 1.0 - u * u));
}
