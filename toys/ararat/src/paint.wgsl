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

// The sky, three flat bands and a warm one at the horizon, their edges laid by a brush.
fn sky(px: vec2<f32>, z: f32, k: f32) -> vec3<f32> {
  let wob = (noise2(vec2<f32>(px.x / (30.0 * k), 0.5)) - 0.5) * 0.35;
  let zz = z + wob;
  var c = vec3<f32>(0.10, 0.17, 0.52);
  if (zz < 14.5) { c = vec3<f32>(0.13, 0.33, 0.70); }
  if (zz < 9.6) { c = vec3<f32>(0.20, 0.55, 0.78); }
  if (zz < 5.2) { c = vec3<f32>(0.50, 0.78, 0.80); }
  if (zz < 2.6) { c = vec3<f32>(0.98, 0.76, 0.55); }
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

// Yerevan below the Cascade: blocks of pink and apricot tuff with dark windows, poplars between, and the
// Cascade's balustrade along the bottom.
fn city(px: vec2<f32>, k: f32) -> vec4<f32> {
  let top = u.size.y * 0.865;
  let bw = 34.0 * k;
  let cell = floor(px.x / bw);
  let hh = hash2(vec2<f32>(cell, 3.0));
  let roof = top + (hh * 0.05 - 0.012) * u.size.y + floor(hash2(vec2<f32>(cell, 9.0)) * 3.0) * 6.0 * k;
  var c = vec4<f32>(0.0);
  if (px.y > roof) {
    let pick = floor(hash2(vec2<f32>(cell, 5.0)) * 4.0);
    var wall = vec3<f32>(0.90, 0.56, 0.55);
    if (pick == 1.0) { wall = vec3<f32>(0.95, 0.69, 0.57); }
    if (pick == 2.0) { wall = vec3<f32>(0.80, 0.47, 0.52); }
    if (pick == 3.0) { wall = vec3<f32>(0.97, 0.80, 0.62); }
    let w = fract(px / vec2<f32>(9.0 * k, 12.0 * k));
    let lx = px.x - cell * bw;
    if (w.x > 0.35 && w.x < 0.72 && w.y > 0.3 && w.y < 0.75 && px.y > roof + 6.0 * k && lx > 4.0 * k && lx < bw - 4.0 * k) {
      wall = vec3<f32>(0.30, 0.16, 0.30);
    }
    if (px.y < roof + 3.0 * k) { wall = vec3<f32>(0.85, 0.36, 0.25); }
    c = vec4<f32>(wall, 1.0);
  }
  // poplars: tall flat flames of dark green
  let pw = 53.0 * k;
  let pc = floor((px.x + 20.0 * k) / pw);
  if (hash2(vec2<f32>(pc, 1.0)) > 0.45) {
    let cx = (pc + 0.5) * pw - 20.0 * k + (hash2(vec2<f32>(pc, 2.0)) - 0.5) * 20.0 * k;
    let base = top + 0.06 * u.size.y;
    let ht = (0.07 + hash2(vec2<f32>(pc, 4.0)) * 0.04) * u.size.y;
    let v = (base - px.y) / ht;
    let half = 6.5 * k * sqrt(max(v * (1.0 - v), 0.0)) * 2.0;
    if (v > 0.0 && v < 1.0 && abs(px.x - cx) < half) { c = vec4<f32>(0.16, 0.36, 0.24, 1.0); }
  }
  // the balustrade
  let bal = u.size.y * 0.952;
  if (px.y > bal) {
    var stone = vec3<f32>(0.96, 0.88, 0.74);
    let bx = fract(px.x / (16.0 * k));
    let by = (px.y - bal) / (u.size.y - bal);
    if (by > 0.22 && by < 0.85 && abs(bx - 0.5) > 0.22 + 0.12 * sin(by * 3.14159)) { stone = vec3<f32>(0.42, 0.24, 0.30); }
    if (by < 0.16) { stone = vec3<f32>(0.99, 0.93, 0.80); }
    c = vec4<f32>(stone, 1.0);
  }
  return c;
}

// The plates in Sahakyants' colours, one flat gouache a plate, by the height its air came from.
fn plate(z0: f32) -> vec3<f32> {
  let i = i32(floor((z0 - 4.45) / 1.15 + 50.0)) % 5;
  if (i == 0) { return vec3<f32>(1.0, 0.96, 0.87); }
  if (i == 1) { return vec3<f32>(0.99, 0.71, 0.67); }
  if (i == 2) { return vec3<f32>(1.0, 0.90, 0.55); }
  if (i == 3) { return vec3<f32>(0.84, 0.75, 0.96); }
  return vec3<f32>(1.0, 0.81, 0.62);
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
    var pc = plate(f.g / max(f.a, 1e-3));
    // a second paint on each plate's underside, as a cel's shadow colour
    let below = fld(cell + vec2<f32>(0.0, 1.8));
    if (below.r < EDGE * 1.5) { pc = mix(pc, vec3<f32>(0.62, 0.50, 0.86), 0.42); }
    c = pc * (1.0 + (noise2(px / (22.0 * k) + vec2<f32>(d, 0.0)) - 0.5) * 0.04);
  }
  // the acetate's own faint cast over everything under it
  c = c * vec3<f32>(0.985, 0.98, 0.965);
  return vec4<f32>(c, 1.0);
}
