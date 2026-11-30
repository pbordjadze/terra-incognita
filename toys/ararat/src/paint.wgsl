// The background board and the back of the cloud cel, painted in flat gouache (toy-kit field.rs prelude).
// p0: Masis' summit x px, px a km across, the heights' exaggeration, the plain's y px.
// p1: the drawing's number, pixels a point, the time the paint was laid, unused.
// The grid: r the cloud water (km of lift past condensing), g the streamline's height upwind (which plate).

const ZB: f32 = 0.85;
const ZG_HI: f32 = 13.0;
const ZG_LO: f32 = 1.0;
const EDGE: f32 = 0.02;

fn ground(s: f32) -> f32 {
  let m = (5.137 - ZB) / (1.0 + pow(abs(s / 6.2), 1.55));
  let k = (3.896 - ZB) / (1.0 + pow(abs((s - 13.0) / 3.4), 1.7));
  return ZB + max(m, k);
}

// A gouache wash's unevenness: a little lighter and darker in broad brush-shaped patches.
fn wash(px: vec2<f32>, k: f32) -> f32 {
  let a = noise2(px / (vec2<f32>(46.0, 14.0) * k));
  let b = noise2(px / (vec2<f32>(9.0, 3.0) * k) + vec2<f32>(7.1, 3.3));
  return 1.0 + (a - 0.5) * 0.05 + (b - 0.5) * 0.025;
}

// The sky, flat bands laid level with a broad brush: deep blue high up, cobalt where the plates stand,
// turquoise toward the mountain, warm at the horizon.
fn sky(px: vec2<f32>, z: f32, k: f32) -> vec3<f32> {
  let wob = (noise2(vec2<f32>(px.x / (90.0 * k), 0.5)) - 0.5) * 0.12;
  let zz = z + wob;
  var c = vec3<f32>(0.11, 0.19, 0.53);
  if (zz < 12.2) { c = vec3<f32>(0.15, 0.36, 0.72); }
  if (zz < 4.4) { c = vec3<f32>(0.36, 0.67, 0.78); }
  if (zz < 2.2) { c = vec3<f32>(0.97, 0.80, 0.62); }
  return c;
}

// The sun, low in the west: a flat disc and a ring drawn round it.
fn sun(px: vec2<f32>, c: vec3<f32>, k: f32) -> vec3<f32> {
  let o = vec2<f32>(u.size.x * 0.86, u.size.y * 0.115);
  let r = u.size.x * 0.075;
  let d = length(px - o);
  var out = c;
  if (abs(d - r * 1.45) < 1.4 * k) { out = vec3<f32>(0.99, 0.86, 0.45); }
  if (d < r) { out = vec3<f32>(1.0, 0.88, 0.38); }
  if (d < r * 0.62) { out = vec3<f32>(1.0, 0.95, 0.62); }
  return out;
}

// Ararat: violet rock, the snow above about 3.9 km cut into gullies, the flanks away from the sun in shade.
fn mountain(s: f32, z: f32, g: f32, px: vec2<f32>, k: f32) -> vec3<f32> {
  // the shade begins at a ridge running down and east from each summit, as a painter would place it
  var sp = 0.0;
  var hp = 5.137;
  if (s > 7.2) { sp = 13.0; hp = 3.896; }
  let ridge = sp + (hp - z) * (0.55 + 0.35 * noise2(vec2<f32>(z * 3.0, sp)));
  let shade = s > ridge;
  let gully = (noise2(vec2<f32>(s * 2.2, 0.0)) - 0.5) * 0.9 + sin(s * 5.3) * 0.18;
  let snow = z > 3.75 + gully && z > g - 1.6 + gully * 0.4;
  var c = vec3<f32>(0.50, 0.30, 0.52);
  if (shade) { c = vec3<f32>(0.33, 0.20, 0.42); }
  if (z < 1.5) { c = vec3<f32>(0.66, 0.50, 0.62); }
  if (snow) { c = select(vec3<f32>(0.98, 0.96, 0.92), vec3<f32>(0.60, 0.66, 0.92), shade); }
  // the painted edge of the silhouette
  let edge = (g - z) * u.p0.y * u.p0.z;
  if (edge < 1.8 * k) { c = vec3<f32>(0.24, 0.13, 0.33); }
  return c;
}

// The Ararat plain: flat stripes of field and orchard, narrowing toward the mountain.
fn plain(px: vec2<f32>, k: f32) -> vec3<f32> {
  let d = (px.y - u.p0.w) / (u.size.y * 0.07);
  let band = floor(sqrt(max(d, 0.0)) * 6.0 + (noise2(vec2<f32>(px.x / (60.0 * k), 2.0)) - 0.5) * 0.8);
  let m = fract(band * 0.37) * 3.0;
  if (m < 1.0) { return vec3<f32>(0.58, 0.66, 0.36); }
  if (m < 2.0) { return vec3<f32>(0.86, 0.68, 0.36); }
  return vec3<f32>(0.42, 0.55, 0.33);
}

// Yerevan's tuff: pink, apricot and rose stone.
fn tuff(i: f32) -> vec3<f32> {
  let pick = floor(hash2(vec2<f32>(i, 5.0)) * 4.0);
  if (pick == 1.0) { return vec3<f32>(0.95, 0.66, 0.55); }
  if (pick == 2.0) { return vec3<f32>(0.82, 0.48, 0.50); }
  if (pick == 3.0) { return vec3<f32>(0.97, 0.78, 0.62); }
  return vec3<f32>(0.90, 0.56, 0.54);
}

// An arched opening: inside when `q` (0..1 across, 0 at the top) falls in a round-topped window.
fn arch(q: vec2<f32>, w: f32) -> bool {
  let x = (q.x - 0.5) / (w * 0.5);
  if (abs(x) > 1.0 || q.y > 0.72) { return false; }
  let top = 0.18 + w * 0.5 * (1.0 - sqrt(max(1.0 - x * x, 0.0)));
  return q.y > top;
}

// The city below: tuff blocks with arcades of round-topped windows and round plane trees.
fn town(px: vec2<f32>, k: f32, top: f32) -> vec4<f32> {
  let bw = 46.0 * k;
  let cell = floor(px.x / bw);
  let roof = top + (hash2(vec2<f32>(cell, 3.0)) * 0.026 - 0.004) * u.size.y;
  var c = vec4<f32>(0.0);
  if (px.y > roof) {
    var wall = tuff(cell);
    let lx = px.x - cell * bw;
    let ww = 11.0 * k;
    let q = vec2<f32>(fract(lx / ww), fract((px.y - roof - 5.0 * k) / (17.0 * k)));
    if (lx > 4.0 * k && lx < bw - 4.0 * k && px.y > roof + 5.0 * k && arch(q, 0.52)) { wall = vec3<f32>(0.33, 0.17, 0.30); }
    if (px.y < roof + 3.0 * k) { wall = wall * 0.82; }
    c = vec4<f32>(wall, 1.0);
  }
  // plane trees: round dark crowns
  let tw = 38.0 * k;
  let tc = floor(px.x / tw);
  if (hash2(vec2<f32>(tc, 1.0)) > 0.5) {
    let o = vec2<f32>((tc + 0.3 + hash2(vec2<f32>(tc, 2.0)) * 0.4) * tw, top + 0.022 * u.size.y);
    let r = (8.0 + 6.0 * hash2(vec2<f32>(tc, 4.0))) * k;
    if (length((px - o) * vec2<f32>(1.0, 1.2)) < r) { c = vec4<f32>(0.20, 0.42, 0.27, 1.0); }
  }
  return c;
}

// The Cascade, from its top: its stair falling away toward the city, terraces and pools between the
// flights, and its arcaded tuff walls on either side.
fn cascade(px: vec2<f32>, k: f32, top: f32) -> vec4<f32> {
  if (px.y < top) { return vec4<f32>(0.0); }
  let v = (px.y - top) / (u.size.y - top);
  let depth = 1.0 / (v + 0.12);
  let half = mix(0.06, 0.30, v) * u.size.x;
  let wall = half * 1.55;
  let dx = abs(px.x - u.size.x * 0.5);
  if (dx < half) {
    let flight = floor(depth * 1.1);
    let step = fract(depth * 7.0);
    var c = vec3<f32>(0.98, 0.92, 0.80);
    if (step < 0.28) { c = vec3<f32>(0.80, 0.64, 0.58); }
    if (fract(depth * 1.1) < 0.2) {
      // a terrace and its pool
      c = vec3<f32>(0.93, 0.84, 0.72);
      if (dx < half * 0.55) { c = vec3<f32>(0.38, 0.72, 0.78); }
      if (abs(dx - half * 0.55) < 1.2 * k) { c = vec3<f32>(0.24, 0.13, 0.33); }
    }
    return vec4<f32>(c, 1.0);
  }
  if (dx < wall) {
    var c = vec3<f32>(0.93, 0.62, 0.55);
    let q = vec2<f32>(fract((dx - half) / (wall - half) * 2.0), fract(depth * 1.6));
    if (arch(vec2<f32>(q.x, 1.0 - q.y), 0.6)) { c = vec3<f32>(0.36, 0.18, 0.30); }
    if (dx - half < 2.0 * k) { c = vec3<f32>(0.74, 0.42, 0.44); }
    return vec4<f32>(c, 1.0);
  }
  // beyond its walls, the gardens' trees
  var c = vec3<f32>(0.20, 0.42, 0.27);
  let tc = floor(px / (34.0 * k));
  let o = (tc + 0.5 + (vec2<f32>(hash2(tc), hash2(tc + 7.0)) - 0.5) * 0.4) * 34.0 * k;
  if (length(px - o) < 13.0 * k) { c = vec3<f32>(0.28, 0.53, 0.31); }
  return vec4<f32>(c, 1.0);
}

fn city(px: vec2<f32>, k: f32) -> vec4<f32> {
  let c = cascade(px, k, u.size.y * 0.885);
  if (c.a > 0.5) { return c; }
  return town(px, k, u.size.y * 0.842);
}

// The plates: one cream paint for the lit cloud, and a second paint on each plate's underside, its colour
// by the height its air came from, as the low sun colours a stack from below.
fn under(z0: f32) -> vec3<f32> {
  let i = i32(floor((z0 - 3.7) / 1.5 + 50.0)) % 4;
  if (i == 0) { return vec3<f32>(0.98, 0.62, 0.62); }
  if (i == 1) { return vec3<f32>(0.99, 0.74, 0.50); }
  if (i == 2) { return vec3<f32>(0.80, 0.66, 0.95); }
  return vec3<f32>(1.0, 0.84, 0.48);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p1.y;
  let s = (u.p0.x - px.x) / u.p0.y;
  let z = ZB + (u.p0.w - px.y) / (u.p0.y * u.p0.z);
  let g = ground(s);
  var c = sun(px, sky(px, z, k), k);
  if (z < g && px.y < u.p0.w) { c = mountain(s, z, g, px, k); }
  if (px.y >= u.p0.w) { c = plain(px, k); }
  let town = city(px, k);
  c = mix(c, town.rgb, town.a);
  c = c * wash(px, k);
  // the back of the cloud cel: painted where the cloud is, a hair inside or past the inked line
  let cell = vec2<f32>(px.x / u.size.x * u.grid.x, (ZG_HI - z) / (ZG_HI - ZG_LO) * u.grid.y);
  let f = fld(cell);
  let d = u.p1.x;
  let slop = (noise2(px / (7.0 * k) + vec2<f32>(d * 3.1, d * 1.7)) - 0.5) * 0.012;
  let inside = cell.y > 0.5 && cell.y < u.grid.y - 0.5;
  if (inside && f.r > EDGE + slop && town.a < 0.5) {
    var pc = vec3<f32>(1.0, 0.97, 0.90);
    let below = fld(cell + vec2<f32>(0.0, 2.4));
    if (below.r < EDGE * 1.5) { pc = under(f.g / max(f.a, 1e-3)); }
    c = pc * (1.0 + (noise2(px / (22.0 * k) + vec2<f32>(d, 0.0)) - 0.5) * 0.04);
  }
  // the acetate's own faint cast over everything under it
  c = c * vec3<f32>(0.985, 0.98, 0.965);
  return vec4<f32>(c, 1.0);
}
