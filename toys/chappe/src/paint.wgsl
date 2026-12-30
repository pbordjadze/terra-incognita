// The cloth, painted once for a phone's view, as Daguerre describes his Diorama's painting (SOURCES.md):
//
// FRONT (the day): the drawing in lead pencil, then oil colours thinned with spirits laid on "like a
// watercolour": transparent washes only, no white anywhere, the cloth's own whiteness the only light; the
// darks laid at the first stroke. Written as the washes' transmission (rgb) and the pencil (a). Each part of
// the scene is washed only where it shows (the painter leaves the cloth bare for what stands in front).
//
// BACK (the second effect, the night): a coat of transparent Clichy white over everything, lighter along the
// selvedges; on it the forms modelled only in white and a little peach black, by how opaque the grey is; then
// glazed with the most transparent colours. Written as what the back lets through (rgb) and where a framed
// light behind falls (a: the windows' lamps).
//
// A pass writes one face: `BACK` is set before this source.

struct P {
  size: vec2<f32>,      // the cloth texture (px)
  screen: vec2<f32>,    // the screen it covers (px)
  frame: vec2<f32>,     // the portrait frame's left edge and width (screen px)
  seed: f32,
  horizon: f32,         // the skyline (screen px)
  slots: array<vec4<f32>, 5>,  // each station seen: pivot (screen px), px a metre, 1 if a station stands there
};
@group(0) @binding(0) var<uniform> u: P;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const MAST: f32 = 4.0;
const BODY_W: f32 = 3.2;
const BODY_H: f32 = 5.5;

// regions of the scene, nearest wins
const SKY: i32 = 0;
const FAR: i32 = 1;
const PLAIN: i32 = 2;
const HILL_R: i32 = 3;
const HILL_L: i32 = 4;
const STATION: i32 = 5;   // + slot
const MAST_ME: i32 = 10;
const PARAPET: i32 = 11;
const SCOPE: i32 = 12;

fn h21(p: vec2<f32>) -> f32 {
  let q = fract(p * vec2(0.1031, 0.1030));
  let r = q + dot(q, q.yx + 33.33);
  return fract((r.x + r.y) * r.x);
}
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2(1.0, 0.0)), w.x), mix(h21(i + vec2(0.0, 1.0)), h21(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5; var s = 0.0; var q = p;
  for (var i = 0; i < 5; i++) { s += a * vnoise(q); q = q * 2.03 + vec2(17.1, 3.7); a *= 0.5; }
  return s;
}

fn px() -> f32 { return u.screen.x / u.size.x; }

// one wash laid where `inside` (0..1, the brush's wet region) with its pigment pooled darker along the edge
// it dried to (`edge`: distance in px to that edge), and settled a little into the weave
fn wash(t: vec3<f32>, col: vec3<f32>, dens: f32, edge: f32, p: vec2<f32>) -> vec3<f32> {
  let pool = 1.0 + 0.6 * exp(-max(edge, 0.0) / (2.2 * px()));
  let g = 0.92 + 0.16 * vnoise(p / (1.3 * px()) + u.seed);
  let d = clamp(dens * pool * g, 0.0, 1.0);
  return t * mix(vec3(1.0), col, d);
}

fn pencil(sd: f32, p: vec2<f32>) -> f32 {
  let w = 0.9 * px();
  let tooth = 0.6 + 0.4 * vnoise(p / (0.8 * px()));
  return (1.0 - smoothstep(w * 0.4, w, abs(sd))) * tooth;
}

fn sd_box(p: vec2<f32>, c: vec2<f32>, half: vec2<f32>) -> f32 {
  let d = abs(p - c) - half;
  return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0);
}

// the skyline at x (screen px): a long low line of Artois hills, rising under each far station
fn skyline(x: f32) -> f32 {
  let fw = u.frame.y;
  let n = fbm(vec2(x / fw * 2.2 + u.seed, 3.0));
  var y = u.horizon - fw * (0.015 + 0.04 * n);
  for (var i = 3; i < 5; i++) {
    let s = u.slots[i];
    let dx = (x - s.x) / (fw * 0.14);
    y -= fw * 0.03 * exp(-dx * dx);
  }
  return y;
}

fn foot(s: vec4<f32>) -> f32 { return s.y + (MAST + BODY_H) * s.z; }

// the brow of the hill under a station beside (slots 1 and 2), and where its foot meets the nearer plain
fn hill_top(x: f32, i: i32) -> f32 {
  let s = u.slots[i];
  let fw = u.frame.y;
  let dx = (x - s.x) / (fw * 0.3);
  let shoulder = (fbm(vec2(x / fw * 4.0, f32(i) * 7.0 + u.seed)) - 0.5) * fw * 0.02;
  return foot(s) - fw * 0.004 + fw * 0.12 * (dx * dx) / (1.0 + 0.5 * dx * dx) + shoulder;
}
fn hill_foot(x: f32, i: i32) -> f32 {
  let s = u.slots[i];
  let fw = u.frame.y;
  return foot(s) + fw * 0.2 + (fbm(vec2(x / fw * 3.0, f32(i) * 3.0)) - 0.5) * fw * 0.03;
}

// a station on its hill: distance to its stone (body and roof), its mast, its window
fn station(p: vec2<f32>, s: vec4<f32>) -> vec3<f32> {
  let roof = s.y + MAST * s.z;
  let half = BODY_W * 0.5 * s.z;
  let body = sd_box(p, vec2(s.x, roof + BODY_H * 0.5 * s.z), vec2(half, BODY_H * 0.5 * s.z));
  let rise = 1.3 * s.z;
  let cap = max(abs(p.x - s.x) - half * 1.12 * clamp(1.0 - (roof - p.y) / rise, 0.0, 1.0), max(p.y - roof, roof - rise - p.y));
  let mast = sd_box(p, vec2(s.x, s.y + MAST * 0.5 * s.z), vec2(max(0.16 * s.z, 0.6 * px()), MAST * 0.5 * s.z));
  let win = sd_box(p, vec2(s.x + 0.6 * s.z, roof + 1.6 * s.z), vec2(0.35, 0.5) * s.z);
  return vec3(min(body, cap), mast, win);
}

fn me_mast(p: vec2<f32>) -> f32 {
  let me = u.slots[0];
  return sd_box(p, vec2(me.x, (me.y + u.screen.y) * 0.5), vec2(max(0.065 * me.z, 0.6 * px()), (u.screen.y - me.y) * 0.5 + 2.0));
}
fn parapet_top(x: f32) -> f32 {
  let fw = u.frame.y;
  return u.screen.y - fw * 0.12 + sin(x / fw * 2.0 + 1.0) * fw * 0.003;
}
fn scope(p: vec2<f32>) -> vec2<f32> {
  let fw = u.frame.y;
  let up = u.slots[1];
  let base = vec2(u.frame.x + fw * 0.6, u.screen.y - fw * 0.15);
  let dir = normalize(up.xy - base);
  let along = dot(p - base, dir);
  let across = abs(dot(p - base, vec2(-dir.y, dir.x)));
  let r = fw * (0.02 - along / fw * 0.022);
  return vec2(max(across - r, max(-along, along - fw * 0.3)), along);
}

// what is nearest at p, and its signed distance to its own edge (negative inside)
struct Hit { id: i32, sd: f32 };
fn region(p: vec2<f32>) -> Hit {
  let pt = parapet_top(p.x);
  if (p.y > pt) { return Hit(PARAPET, pt - p.y); }
  let mm = me_mast(p);
  if (mm < 0.0) { return Hit(MAST_ME, mm); }
  for (var i = 1; i < 5; i++) {
    let s = u.slots[i];
    if (s.w < 0.5) { continue; }
    let st = station(p, s);
    let d = min(st.x, st.y);
    if (d < 0.0) { return Hit(STATION + i, d); }
  }
  for (var i = 1; i < 3; i++) {
    if (u.slots[i].w < 0.5) { continue; }
    let top = hill_top(p.x, i);
    let ft = hill_foot(p.x, i);
    if (p.y > top && p.y < ft) { return Hit(select(HILL_L, HILL_R, i == 1), max(top - p.y, p.y - ft)); }
  }
  let sl = skyline(p.x);
  if (p.y < sl) { return Hit(SKY, p.y - sl); }
  let far_base = u.horizon + u.frame.y * 0.004;
  if (p.y < far_base) { return Hit(FAR, max(sl - p.y, p.y - far_base)); }
  return Hit(PLAIN, far_base - p.y);
}

// the cumulus of an August afternoon, in three rows going back: flat bases, heaped and billowed tops. How
// much cloth is left bare (cloud, softened at its edge as a wet wash runs), how much of its belly is shaded,
// and where the blue laid round it dried against it (its edge)
fn clouds(p: vec2<f32>) -> vec3<f32> {
  let fw = u.frame.y;
  var c = 0.0;
  var belly = 0.0;
  for (var r = 0; r < 3; r++) {
    let rf = f32(r);
    let base = u.horizon * (0.22 + 0.25 * rf);
    let tall = fw * (0.34 - 0.1 * rf);
    let x = p.x / fw * (1.3 + 0.8 * rf) + u.seed * 0.3 + rf * 5.1;
    // where along the row a cloud stands, and how high it heaps
    let mass = smoothstep(0.3, 0.5, fbm(vec2(x * 0.7, rf * 9.0)));
    let heap = tall * mass * (0.5 + 0.65 * fbm(vec2(x * 2.2, rf * 3.0 + 1.0)));
    // the billows: rounded heads along the top, the bigger the higher
    let bill = (fbm(p / (fw * (0.05 + 0.015 * rf)) + rf * 4.0) - 0.5) * heap * 0.9;
    let top = base - heap + bill;
    let bottom = base + (fbm(vec2(x * 3.0, rf)) - 0.5) * fw * 0.025 + (vnoise(vec2(p.x / (fw * 0.02), rf)) - 0.5) * fw * 0.008;
    let soft = fw * (0.006 + 0.01 * fbm(p / (fw * 0.03) + 2.0));
    let inside = smoothstep(top - soft, top + soft, p.y) * (1.0 - smoothstep(bottom - soft * 1.2, bottom + soft * 0.8, p.y)) * smoothstep(fw * 0.008, fw * 0.03, heap);
    c = max(c, inside);
    // the belly shaded from half way down, darker to the base, a little mottled
    let low = smoothstep(top + (bottom - top) * 0.35, bottom, p.y) * (0.75 + 0.5 * fbm(p / (fw * 0.04)));
    belly = max(belly, inside * low);
  }
  // the pooled edge only just outside the cloud, thin
  let edge = smoothstep(0.0, 0.25, c) * (1.0 - smoothstep(0.25, 0.5, c));
  return vec3(c, belly, edge);
}

struct Face { t: vec3<f32>, a: f32 };

fn paint_sky(p: vec2<f32>, sd: f32) -> vec3<f32> {
  let fw = u.frame.y;
  var t = vec3(1.0);
  let cl = clouds(p);
  let up = 1.0 - smoothstep(0.0, u.horizon * 0.95, p.y);
  // the blue laid round the clouds, heavier overhead, its pigment pooled where it dried against them
  let blue_d = (0.18 + 0.55 * up) * (1.0 - cl.x) * (1.0 + 0.45 * cl.z);
  t = wash(t, vec3(0.52, 0.68, 0.94), blue_d, 99.0, p);
  // the bellies glazed after, a warm grey, softened up into the white
  t = t * mix(vec3(1.0), vec3(0.76, 0.74, 0.82), cl.y * 0.8);
  // a warm haze laid low across the sky
  t = t * mix(vec3(1.0), vec3(1.0, 0.9, 0.78), 0.5 * smoothstep(u.horizon - fw * 0.45, u.horizon, p.y));
  return t;
}

fn paint_far(p: vec2<f32>, sd: f32) -> vec3<f32> {
  let fw = u.frame.y;
  var t = wash(vec3(1.0), vec3(0.7, 0.74, 0.86), 0.55, -sd, p);
  let woods = smoothstep(0.6, 0.68, fbm(vec2(p.x / fw * 26.0, 1.0)));
  t = t * mix(vec3(1.0), vec3(0.75, 0.8, 0.84), 0.6 * woods);
  return t;
}

fn paint_plain(p: vec2<f32>) -> vec3<f32> {
  let fw = u.frame.y;
  let depth = max(p.y - u.horizon + fw * 0.02, 1.0);
  // fields as strips running back to the skyline, cut across by lanes
  let lane = (p.x - (u.frame.x + fw * 0.55)) / depth;
  let row = log(depth / fw) * 5.0;
  let wob = (fbm(vec2(row * 0.4, 1.3)) - 0.5) * 1.6;
  let lx = lane * 1.2 + wob;
  let cell = vec2(floor(lx), floor(row + 0.3 * sin(lx * 1.7)));
  let pick = h21(cell + u.seed * 3.0);
  var fc = vec3(0.92, 0.78, 0.46);      // wheat standing
  if (pick > 0.78) { fc = vec3(0.86, 0.72, 0.56); }        // ploughed
  else if (pick > 0.52) { fc = vec3(0.74, 0.84, 0.54); }   // grass
  else if (pick > 0.3) { fc = vec3(0.96, 0.88, 0.64); }    // stubble
  let ex = 0.5 - abs(fract(lx) - 0.5);
  let ey = 0.5 - abs(fract(row + 0.3 * sin(lx * 1.7)) - 0.5);
  let edge = min(ex * depth / 1.2, ey * depth / 5.0);
  let near = smoothstep(0.0, fw * 0.6, depth);
  // the field below the station: stubble, the sheaves stood up in stooks in rows
  let near_field = depth > fw * 0.42 + (fbm(vec2(p.x / fw * 2.0, 5.0)) - 0.5) * fw * 0.08;
  if (near_field) {
    var t = wash(vec3(1.0), vec3(0.95, 0.86, 0.6), 0.5 + 0.15 * fbm(p / fw * 6.0), depth - fw * 0.42, p);
    let rows = (p.y - u.horizon) / fw * 9.0;
    let ry = fract(rows);
    let rx = fract(lane * 2.2 + floor(rows) * 0.37);
    let q = vec2((rx - 0.5) * depth / 2.2, (ry - 0.55) * fw / 9.0);
    let h = depth * 0.022;
    let st = max(abs(q.x) - h * 0.55 * clamp((q.y + h) / (2.0 * h), 0.15, 1.0), abs(q.y) - h);
    if (st < 0.0) {
      t = wash(t, vec3(0.86, 0.68, 0.4), 0.75, -st, p);
      t = t * mix(vec3(1.0), vec3(0.8, 0.74, 0.7), step(0.0, q.x) * 0.6);
    }
    // a stook's shadow on the stubble, away from the sun
    let sh = max(abs(q.x - h * 0.9) - h * 0.9, abs(q.y - h * 0.85) - h * 0.18);
    if (sh < 0.0 && st >= 0.0) { t = t * vec3(0.86, 0.84, 0.86); }
    return road(p, t, depth);
  }
  fc = mix(vec3(0.82, 0.84, 0.9), fc, 0.35 + 0.65 * near);
  var t = wash(vec3(1.0), fc, 0.4 + 0.12 * h21(cell + 7.0) + 0.18 * near, edge, p);
  // the stooks of the harvest in the stubble, in rows
  if (pick > 0.3 && pick <= 0.52 && near > 0.2) {
    let sp = vec2(fract(lx * 4.0), fract(row * 2.0 + 0.3 * sin(lx * 1.7) * 2.0));
    let q = (sp - vec2(0.5, 0.6)) * vec2(depth / 4.8, depth / 10.0);
    let h = depth * 0.02;
    let st = max(abs(q.x) - h * 0.6 * clamp((q.y + h) / (2.0 * h), 0.0, 1.0), abs(q.y) - h);
    t = wash(t, vec3(0.84, 0.66, 0.4), 0.75 * step(st, 0.0), -st, p);
  }
  // hedgerows along some edges, and trees dabbed along them
  let hedge = step(0.55, h21(cell + 3.0)) * (1.0 - smoothstep(0.0, 1.5 * px() + depth * 0.012, ey * depth / 5.0));
  t = wash(t, vec3(0.56, 0.66, 0.46), 0.7 * hedge, 99.0, p);
  let tree_n = fbm(p / (fw * 0.008 + depth * 0.018) + u.seed);
  let tree = step(0.68, tree_n) * step(0.6, h21(cell + 11.0)) * (1.0 - smoothstep(0.0, depth * 0.04, ey * depth / 5.0));
  t = wash(t, vec3(0.5, 0.6, 0.44), 0.8 * tree, (tree_n - 0.68) * depth * 0.5, p);
  // a village with its church, under the skyline left of the middle
  let vx = u.frame.x + fw * 0.4;
  let vy = u.horizon + fw * 0.03;
  let houses = sd_box(p, vec2(vx, vy), vec2(fw * 0.05, fw * 0.007)) + (vnoise(p / (fw * 0.006)) - 0.5) * fw * 0.006;
  let tower = sd_box(p, vec2(vx + fw * 0.018, vy - fw * 0.018), vec2(fw * 0.004, fw * 0.02));
  let v = min(houses, tower);
  if (v < 0.0) { t = wash(vec3(1.0), vec3(0.84, 0.7, 0.66), 0.65, -v, p); }
  return road(p, t, depth);
}

// a chalky track winding from the foreground to the village
fn road(p: vec2<f32>, t: vec3<f32>, depth: f32) -> vec3<f32> {
  let fw = u.frame.y;
  let k = depth / fw;
  let cx = u.frame.x + fw * (0.4 + 0.35 * k + 0.12 * sin(k * 7.0));
  let half = fw * 0.004 + depth * 0.035;
  let d = abs(p.x - cx) - half;
  if (d < 0.0) {
    var r = wash(vec3(1.0), vec3(0.94, 0.9, 0.82), 0.5, -d, p);
    // its ruts
    let rut = abs(abs(p.x - cx) - half * 0.5);
    if (rut < half * 0.07) { r = r * vec3(0.9, 0.86, 0.8); }
    return r;
  }
  return t;
}

fn paint_hill(p: vec2<f32>, i: i32, sd: f32) -> vec3<f32> {
  let fw = u.frame.y;
  let top = hill_top(p.x, i);
  var t = wash(vec3(1.0), vec3(0.7, 0.8, 0.5), 0.62, -sd, p);
  // its fields too, run over its slope in a few broad strips
  let strip = floor((p.y - top) / (fw * 0.035) + (p.x - u.slots[i].x) / fw * 1.4 * select(-1.0, 1.0, i == 1));
  t = t * mix(vec3(1.0), vec3(0.95, 0.85, 0.6), 0.45 * step(0.55, h21(vec2(strip, f32(i)))));
  // a belt of trees along its brow, the side away from the sun a cooler glaze
  let belt = smoothstep(0.55, 0.6, fbm(vec2(p.x / fw * 16.0, f32(i)) + vec2(0.0, (p.y - top) / fw * 8.0))) * (1.0 - smoothstep(fw * 0.01, fw * 0.035, p.y - top));
  t = wash(t, vec3(0.58, 0.68, 0.46), 0.75 * belt, 99.0, p);
  let s = u.slots[i];
  t = t * mix(vec3(1.0), vec3(0.85, 0.86, 0.94), 0.5 * smoothstep(s.x - fw * 0.05, s.x + fw * 0.25, p.x));
  return t;
}

fn paint_station(p: vec2<f32>, s: vec4<f32>, sd: f32) -> vec3<f32> {
  let st = station(p, s);
  if (st.y < 0.0 && st.x > 0.0) {
    return wash(vec3(1.0), vec3(0.6, 0.48, 0.4), 0.8, -st.y, p);
  }
  var t = wash(vec3(1.0), vec3(0.88, 0.82, 0.74), 0.6, -st.x, p);
  let roof = s.y + MAST * s.z;
  if (p.y < roof + 0.1 * s.z) { t = wash(vec3(1.0), vec3(0.62, 0.6, 0.7), 0.75, -st.x, p); }
  t = t * mix(vec3(1.0), vec3(0.8, 0.8, 0.88), 0.55 * step(s.x + 0.3 * s.z, p.x));
  if (st.z < 0.0) { t = wash(t, vec3(0.35, 0.33, 0.38), 0.7, -st.z, p); }
  return t;
}

fn paint_near(p: vec2<f32>, id: i32, sd: f32) -> vec3<f32> {
  let fw = u.frame.y;
  let me = u.slots[0];
  if (id == MAST_ME) {
    var t = wash(vec3(1.0), vec3(0.78, 0.62, 0.46), 0.75, -sd, p);
    let grain = vnoise(vec2((p.x - me.x) / me.z * 10.0, p.y / me.z * 0.5));
    t = t * mix(vec3(1.0), vec3(0.8, 0.7, 0.6), 0.5 * smoothstep(0.55, 0.85, grain));
    t = t * mix(vec3(1.0), vec3(0.72, 0.7, 0.78), 0.65 * smoothstep(me.x - 0.03 * me.z, me.x + 0.08 * me.z, p.x));
    // rungs nailed up it, the far side only
    let ry = fract((p.y - me.y) / (me.z * 0.6));
    if (ry < 0.08 && p.y > me.y + me.z) { t = t * vec3(0.78, 0.7, 0.64); }
    return t;
  }
  if (id == PARAPET) {
    let top = parapet_top(p.x);
    var t = wash(vec3(1.0), vec3(0.86, 0.8, 0.72), 0.7, top - p.y + fw * 0.02, p);
    // the coping, slate, along its top
    if (p.y < top + fw * 0.018) { t = wash(vec3(1.0), vec3(0.66, 0.66, 0.76), 0.8, p.y - top, p); }
    let rough = fbm(p / fw * 18.0);
    t = t * mix(vec3(1.0), vec3(0.84, 0.82, 0.86), 0.5 * smoothstep(0.45, 0.7, rough));
    return t;
  }
  // the telescope's tube: brass, banded, its eyepiece end toward the reader
  let sc = scope(p);
  var t = wash(vec3(1.0), vec3(0.88, 0.72, 0.42), 0.75, -sc.x, p);
  let band = abs(fract(sc.y / (fw * 0.06)) - 0.5);
  if (band < 0.06) { t = t * vec3(0.7, 0.6, 0.45); }
  return t;
}

fn front(p: vec2<f32>) -> Face {
  let hit = region(p);
  var t = vec3(1.0);
  switch hit.id {
    case 0: { t = paint_sky(p, hit.sd); }
    case 1: { t = paint_far(p, hit.sd); }
    case 2: { t = paint_plain(p); }
    case 3: { t = paint_hill(p, 1, hit.sd); }
    case 4: { t = paint_hill(p, 2, hit.sd); }
    case 6, 7, 8, 9: { t = paint_station(p, u.slots[hit.id - STATION], hit.sd); }
    default: { t = paint_near(p, hit.id, hit.sd); }
  }
  // the pencil drawing under it all: the skyline, the hills' brows, the stations, the near things
  var lead = pencil(hit.sd, p) * 0.7;
  if (hit.id == PLAIN || hit.id == SKY) { lead *= 0.5; }
  return Face(t, lead);
}

fn back(p: vec2<f32>) -> Face {
  let fw = u.frame.y;
  // the coat of Clichy white, laid lighter along the selvedges, which let less light through
  let width = fw * 0.55;
  let along = fract((p.x - u.frame.x) / width + 0.31);
  let selvedge = 1.0 - smoothstep(0.0, 0.03, min(along, 1.0 - along));
  let coat = 0.86 + 0.06 * selvedge;
  let hit = region(p);
  var grey = 0.96;   // dense: the land and everything on it
  var lamp = 0.0;
  if (hit.id == SKY) {
    // the night sky thin, deeper overhead; the moon's disc left almost bare, its halo thinner
    let moon_c = vec2(u.frame.x + fw * 0.72, u.screen.y * 0.12);
    let md = length(p - moon_c) - fw * 0.04;
    let halo = exp(-max(md, 0.0) / (fw * 0.14));
    grey = mix(0.55, 0.3, smoothstep(0.0, u.horizon, p.y)) * (1.0 - 0.45 * halo);
    // the night's own clouds, painted on this side in other places than the day's: long bars, their edges
    // left thin where the moon silvers them
    let q = p / fw;
    let n = fbm(q * vec2(1.3, 6.5) + vec2(3.1, u.seed * 0.21));
    let bars = smoothstep(0.5, 0.58, n) * smoothstep(0.06, 0.25, q.y) * (1.0 - smoothstep(0.9, 1.1, q.y));
    let rim = smoothstep(0.47, 0.52, n) * (1.0 - smoothstep(0.52, 0.56, n));
    grey = grey + 0.38 * bars - 0.3 * rim * halo;
    // the stars: the coat pricked through where the night is clear, so the light behind comes through as
    // points; none in the moon's halo or under the night's clouds
    let cell = floor(p / (fw * 0.032));
    if (h21(cell + vec2(u.seed, 7.0)) > 0.58 && p.y < u.horizon * 0.82 && md > fw * 0.07) {
      let j = vec2(h21(cell + 3.1), h21(cell + 9.7));
      let at = (cell + 0.2 + 0.6 * j) * fw * 0.032;
      let rad = max(0.9 * px(), fw * (0.0014 + 0.0022 * h21(cell + 5.3)));
      let star = 1.0 - smoothstep(rad * 0.45, rad, length(p - at));
      grey = mix(grey, 0.05, star * (1.0 - bars));
    }
    if (md < 0.0) { grey = 0.03; }
  } else if (hit.id == FAR) {
    grey = 0.78;
  } else if (hit.id == HILL_R || hit.id == HILL_L) {
    // the brows a shade thinner, where the moon catches them
    let i = select(2, 1, hit.id == HILL_R);
    grey = mix(0.82, 0.93, smoothstep(0.0, fw * 0.02, p.y - hill_top(p.x, i)));
  } else if (hit.id >= 6 && hit.id <= 9) {
    let s = u.slots[hit.id - STATION];
    let st = station(p, s);
    lamp = 1.0 - smoothstep(-0.6 * px(), 0.6 * px(), st.z);
    // the window's coat left thin, so the lamp behind it shows through
    grey = mix(0.98, 0.25, lamp);
  } else if (hit.id == PLAIN) {
    grey = 0.9;
    // the village's windows
    let vx = u.frame.x + fw * 0.4;
    let vy = u.horizon + fw * 0.03;
    let cell = floor((p - vec2(vx, vy)) / vec2(fw * 0.009, fw * 0.006));
    if (sd_box(p, vec2(vx, vy), vec2(fw * 0.045, fw * 0.005)) < 0.0 && h21(cell + u.seed) > 0.78) { lamp = 0.8; grey = 0.35; }
  } else {
    grey = 0.995;
  }
  var t = vec3(coat * (1.0 - grey));
  // the glazes: the night sky blue, deeper overhead; a cold green-grey over the land
  if (hit.id == SKY) {
    t = t * mix(vec3(0.62, 0.74, 1.0), vec3(0.9, 0.9, 1.0), smoothstep(0.0, u.horizon, p.y));
  } else {
    t = t * vec3(0.8, 0.86, 0.84);
  }
  return Face(t, lamp);
}

// four samples a texel (a rotated grid), so the painted edges are smooth: the painting is made once
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = i.uv * u.screen;
  let d = px();
  let offs = array<vec2<f32>, 4>(vec2(-0.125, -0.375), vec2(0.375, -0.125), vec2(0.125, 0.375), vec2(-0.375, 0.125));
  var acc = vec4(0.0);
  for (var k = 0; k < 4; k++) {
    let q = p + offs[k] * d;
    var f: Face;
    if (BACK) { f = back(q); } else { f = front(q); }
    acc += vec4<f32>(clamp(f.t, vec3(0.0), vec3(1.0)), clamp(f.a, 0.0, 1.0));
  }
  return acc * 0.25;
}
