// The set behind the cel, as Max Fleischer's patent of 1936 (US 2,054,414) builds it: background drawings,
// each on its own card, stood in grooves on a platform at distances that give the perspective; the platform
// pivots a step each frame, so near cards cross the camera's field faster than far ones and the sky slowest;
// background lamps through coloured light wheels light the cards' fronts, so the same drawings show dusk,
// moonlight and dawn. Each card is painted in gouache, casts the lamps' shadow on the card behind it, and
// shows its cut edge where the light catches it.
//
// p0: the platform's turn (set units at the nearest card), the night (0 dusk .. 1 late; past 1 the day),
//     the drawing (for the paint's grain), pixels a point.
// p1: the camera: how close (1: the whole set), the middle it looks at (x, y in set units), the horizon's y.
// Set units: the frame's height is 1 (y down), x about its middle.

fn fbm(p: vec2<f32>) -> f32 {
  return noise2(p) * 0.55 + noise2(p * 2.1 + 3.7) * 0.3 + noise2(p * 4.3 + 9.1) * 0.15;
}

// the gouache: a little mottling and the brush's direction
fn paint(c: vec3<f32>, q: vec2<f32>, streak: vec2<f32>) -> vec3<f32> {
  let m = (noise2(q * 70.0) - 0.5) * 0.07 + (noise2(q * streak) - 0.5) * 0.08;
  return c * (1.0 + m);
}

// the light wheels' colour through the night (background lamps)
fn wheel(n: f32) -> vec3<f32> {
  let dusk = vec3<f32>(1.05, 0.96, 0.98);
  let moon = vec3<f32>(0.88, 0.98, 1.22);
  let late = vec3<f32>(0.74, 0.84, 1.10);
  let dawn = vec3<f32>(1.30, 1.0, 1.04);
  let day = vec3<f32>(1.9, 1.8, 1.6);
  if (n < 1.0) {
    let a = smoothstep(0.0, 0.16, n);
    let b = smoothstep(0.6, 1.0, n);
    return mix(mix(dusk, moon, a), late, b);
  }
  let d = n - 1.0; // the day, 0..~0.06
  let k = clamp(d / 0.057, 0.0, 1.0);
  if (k < 0.3) { return mix(late, dawn, k / 0.3); }
  if (k < 0.6) { return mix(dawn, day, (k - 0.3) / 0.3); }
  return mix(day, dusk, (k - 0.6) / 0.4);
}

fn sky(q: vec2<f32>, hz: f32) -> vec3<f32> {
  let t = clamp(q.y / hz, 0.0, 1.0);
  var c = mix(vec3<f32>(0.035, 0.05, 0.15), vec3<f32>(0.17, 0.25, 0.37), pow(t, 1.5));
  c = paint(c, q, vec2<f32>(6.0, 60.0));
  // the moon, painted on the sky card, with an airbrushed halo
  let m = vec2<f32>(-0.50, hz * 0.30);
  let d = length(q - m);
  c = c + vec3<f32>(0.45, 0.55, 0.70) * 0.30 * exp(-d / 0.09) + vec3<f32>(0.2, 0.26, 0.36) * 0.25 * exp(-d / 0.35);
  let disc = 1.0 - smoothstep(0.050, 0.053, d);
  let face = vec3<f32>(0.99, 0.97, 0.86) * (0.92 + 0.08 * noise2(q * 90.0)) - vec3<f32>(0.10, 0.10, 0.06) * step(0.62, noise2((q - m) * 40.0 + 2.0));
  c = mix(c, face, disc);
  // stars: dots of paint, a few big
  let g = 0.032;
  let cell = floor(q / g);
  let h = hash2(cell);
  if (h > 0.72 && q.y < hz - 0.05) {
    let o = (cell + vec2<f32>(hash2(cell + 1.3), hash2(cell + 7.1))) * g;
    let r = 0.0012 + 0.0028 * pow(hash2(cell + 4.0), 3.0);
    let s = 1.0 - smoothstep(r * 0.6, r, length(q - o));
    c = mix(c, vec3<f32>(0.95, 0.93, 0.82), s * (0.5 + 0.5 * hash2(cell + 2.0)));
  }
  return c;
}

// Walnut Hill across the meadow, with a hall and its tower and a few lit windows
fn hill(q: vec2<f32>, hz: f32) -> f32 {
  let top = hz - 0.035 - 0.065 * exp(-((q.x - 0.18) / 0.36) * ((q.x - 0.18) / 0.36)) - 0.006 * fbm(vec2<f32>(q.x * 9.0, 1.0));
  var m = step(top, q.y);
  // the hall (after Ballou Hall, Tufts' first, on the hilltop): a long block, a low hipped roof, a cupola
  let hx = 0.16;
  let ht = top + 0.004;
  let hall = step(abs(q.x - hx), 0.085) * step(ht - 0.040, q.y);
  let roof = step(abs(q.x - hx), 0.088 - (ht - 0.040 - q.y) * 3.0) * step(ht - 0.052, q.y);
  let cup = step(abs(q.x - hx), 0.010) * step(ht - 0.068, q.y);
  let dome = step(length((q - vec2<f32>(hx, ht - 0.068)) / vec2<f32>(1.0, 0.8)), 0.011);
  m = max(m, max(max(hall, roof), max(cup, dome)));
  return m;
}

fn trees(q: vec2<f32>, hz: f32) -> f32 {
  let w = 0.095;
  let cell = floor(q.x / w);
  var m = step(hz - 0.012 + 0.006 * noise2(vec2<f32>(q.x * 30.0, 0.0)), q.y);
  for (var i = -1; i <= 1; i = i + 1) {
    let c = cell + f32(i);
    if (hash2(vec2<f32>(c, 5.0)) < 0.25) { continue; }
    let cx = (c + 0.3 + 0.4 * hash2(vec2<f32>(c, 1.0))) * w;
    let r = 0.03 + 0.04 * hash2(vec2<f32>(c, 2.0));
    let cy = hz - 0.01 - r * 0.8;
    let p = (q - vec2<f32>(cx, cy)) / vec2<f32>(1.15, 1.0);
    let edge = r * (0.88 + 0.12 * noise2(p * 60.0 / r * 0.02 + c));
    m = max(m, 1.0 - step(edge, length(p)));
    // the trunk
    m = max(m, step(abs(q.x - cx), 0.004) * step(cy, q.y));
  }
  return m;
}

fn meadow_top(x: f32, hz: f32) -> f32 {
  return hz + 0.012 + 0.010 * sin(x * 4.3 + 1.0) + 0.004 * noise2(vec2<f32>(x * 40.0, 3.0));
}

fn meadow(q: vec2<f32>, hz: f32) -> f32 {
  var m = step(meadow_top(q.x, hz), q.y);
  // tufts of tall grass along its far edge, blade by blade
  let w = 0.006;
  let cell = floor(q.x / w);
  let tuft = noise2(vec2<f32>(q.x * 14.0, 7.0));
  let ht = 0.004 + 0.022 * tuft * tuft * hash2(vec2<f32>(cell, 4.0));
  let bx = abs(fract(q.x / w) - 0.5) * 2.0;
  let top = meadow_top(q.x, hz);
  m = max(m, step(top - ht * (1.0 - bx * bx), q.y));
  return m;
}

fn shrubs(q: vec2<f32>) -> f32 {
  // shrubbery and vines at the field's edge: mounds of leaf clumps, higher toward the sides
  let side = smoothstep(0.15, 0.95, abs(q.x));
  var m = step(1.06 - 0.30 * side, q.y);
  let w = 0.055;
  let cell = floor(q.x / w);
  for (var i = -1; i <= 1; i = i + 1) {
    let c = cell + f32(i);
    let cx = (c + 0.5) * w;
    let sd = smoothstep(0.15, 0.95, abs(cx));
    let r = (0.035 + 0.03 * hash2(vec2<f32>(c, 6.0))) * (0.6 + 0.8 * sd);
    let cy = 1.02 - 0.30 * sd + 0.02 - r * 0.3;
    let d = length(q - vec2<f32>(cx, cy));
    let edge = r * (0.92 + 0.08 * sin(atan2(q.y - cy, q.x - cx) * 9.0 + c));
    m = max(m, 1.0 - step(edge, d));
  }
  return m;
}

struct Card { c: vec3<f32>, m: f32 };

fn card_at(k: i32, q: vec2<f32>, hz: f32) -> f32 {
  if (k == 0) { return hill(q, hz); }
  if (k == 1) { return trees(q, hz); }
  if (k == 2) { return meadow(q, hz); }
  return shrubs(q);
}

fn colour_of(k: i32, q: vec2<f32>, hz: f32) -> vec3<f32> {
  if (k == 0) {
    var c = paint(vec3<f32>(0.10, 0.11, 0.22), q, vec2<f32>(10.0, 80.0));
    // its windows, a few lit: three storeys of seven, regular as the building is
    let top = hz - 0.035 - 0.065 * exp(-0.0031);
    let wx = (q.x - 0.16 + 0.075) / 0.150 * 9.0;
    let wy = (q.y - (top + 0.004 - 0.036)) / 0.030 * 3.0;
    if (wx > 0.0 && wx < 9.0 && wy > 0.0 && wy < 3.0) {
      let cellw = floor(vec2<f32>(wx, wy));
      let f = fract(vec2<f32>(wx, wy));
      let lit = step(0.55, hash2(cellw + 11.0));
      let pane = step(0.3, f.x) * step(f.x, 0.7) * step(0.25, f.y) * step(f.y, 0.8);
      c = mix(c, vec3<f32>(1.0, 0.80, 0.45), pane * lit);
    }
    return c;
  }
  if (k == 1) {
    return paint(vec3<f32>(0.055, 0.10, 0.12), q, vec2<f32>(40.0, 40.0));
  }
  if (k == 2) {
    let t = clamp((q.y - hz) / (1.0 - hz), 0.0, 1.0);
    // the meadow airbrushed from moonlit grey-green at its far edge to dark at the front
    var c = mix(vec3<f32>(0.15, 0.24, 0.22), vec3<f32>(0.025, 0.06, 0.06), pow(t, 0.55));
    // rolling swells of the field airbrushed in, and the brush's short upward strokes of grass
    c = c * (0.88 + 0.24 * noise2(vec2<f32>(q.x * 6.0, q.y * 28.0)));
    let blades = noise2(vec2<f32>(q.x * 240.0, q.y * 70.0));
    c = c * (0.9 + 0.18 * blades);
    // the moon's light along the top of the grass
    if (q.y < meadow_top(q.x, hz) + 0.003) { c = vec3<f32>(0.24, 0.34, 0.30) * (0.8 + 0.4 * noise2(q * 300.0)); }
    return paint(c, q, vec2<f32>(200.0, 10.0));
  }
  var c = paint(vec3<f32>(0.035, 0.08, 0.065), q, vec2<f32>(50.0, 50.0));
  // the leaves painted in: darker hollows, moonlit tops (lighter where the clump faces up)
  let lv = noise2(q * 90.0);
  c = c * (0.65 + 0.7 * lv * lv);
  let rim = 1.0 - shrubs(q + vec2<f32>(0.0, -0.006));
  c = c + vec3<f32>(0.10, 0.16, 0.14) * rim;
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let pan = u.p0.x;
  let n = u.p0.y;
  let zoom = max(u.p1.x, 0.1);
  let hz = u.p1.w;
  let q0 = (px - u.size * 0.5) / (u.size.y * zoom) + vec2<f32>(u.p1.y, u.p1.z);
  // how fast each card crosses the field: the sky slowest, the nearest fastest (the pivot is behind)
  let speed = array<f32, 4>(0.16, 0.32, 0.55, 0.85);
  let lamp = wheel(n);
  var c = sky(q0 + vec2<f32>(pan * 0.06, 0.0), hz) * lamp;
  // the background lamps stand high to the left: each card's shadow falls on the one behind, down and right
  let shadow = vec2<f32>(0.010, 0.006);
  for (var k = 0; k < 4; k = k + 1) {
    let q = q0 + vec2<f32>(pan * speed[k], 0.0);
    let m = card_at(k, q, hz);
    let ms = card_at(k, q - shadow * (1.0 + f32(k) * 0.5), hz);
    if (m < 0.5) {
      c = c * (1.0 - 0.42 * ms);
      continue;
    }
    var col = colour_of(k, q, hz);
    // the card's cut edge, catching the lamps where it faces them
    let e = card_at(k, q + vec2<f32>(-0.0018, -0.0025), hz);
    col = col + vec3<f32>(0.20, 0.22, 0.26) * (1.0 - e) * (0.6 + 0.4 * f32(k == 0 || k == 1));
    // the far cards a little out of focus and in the haze
    let haze = vec3<f32>(0.16, 0.22, 0.32) * (0.30 - 0.09 * f32(k));
    col = col * (0.85 + 0.15 * f32(k)) + max(haze, vec3<f32>(0.0));
    c = col * lamp;
  }
  // the lamps' pool: brightest up left, falling away
  let pool = 1.0 - 0.22 * length((px / u.size - vec2<f32>(0.3, 0.25)) * vec2<f32>(1.0, 0.8));
  c = c * pool;
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
