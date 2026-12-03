// The washes on the back of the transparency (toy-kit field.rs prelude): what the lamp shines through.
// The output is how much of the lamp each pixel lets through (1: bare acetate, the lamp itself).
// p0: the rock's foot y px, its greatest height px, pixels a point, the drawing's number.
// p1: the three claypans' water (0..1), unused.
// The grid, a column a cell: the rock's wetness, its sheen, the rain falling, the cloud over it.

const X0: f32 = 0.03;
const X1: f32 = 0.97;

// rock::profile, the same loaf.
fn profile(x: f32) -> f32 {
  let u = (x - X0) / (X1 - X0) * 2.0 - 1.0;
  if (u < -1.0 || u > 1.0) { return 0.0; }
  let a = abs(u);
  var p = 5.0;
  if (u < 0.0) { p = 7.0; }
  let body = pow(max(1.0 - pow(max(a, 1e-6), p), 1e-6), 0.42);
  let tilt = 1.0 - 0.09 * u;
  let swell = 1.0 + 0.035 * sin(u * 9.3 + 0.7) + 0.02 * sin(u * 21.0);
  return clamp(body * tilt * swell, 0.0, 1.05);
}

// Smooth noise in octaves, each turned against the last, so no grid shows through.
fn fbm(p: vec2<f32>) -> f32 {
  var q = p;
  var a = 0.0;
  var amp = 0.5;
  for (var i = 0; i < 4; i = i + 1) {
    a = a + amp * noise2(q);
    q = vec2<f32>(0.8 * q.x - 0.6 * q.y, 0.6 * q.x + 0.8 * q.y) * 2.03 + vec2<f32>(1.7, 9.2);
    amp = amp * 0.5;
  }
  return a / 0.9375;
}

// Pigment settling in the paper's tooth: fine soft specks, darker where it pools.
fn granules(px: vec2<f32>, k: f32) -> f32 {
  let a = noise2(px / (1.6 * k));
  let b = noise2(vec2<f32>(0.8 * px.x - 0.6 * px.y, 0.6 * px.x + 0.8 * px.y) / (3.4 * k) + 31.0);
  return (a + b - 1.0);
}

// A brushed wash's unevenness: streaks along the brush's direction, pooling darker at its edges.
fn brush(px: vec2<f32>, k: f32, along: vec2<f32>, seed: f32) -> f32 {
  let a = noise2(px / (along * k) + vec2<f32>(seed, seed * 1.7));
  let b = noise2(px / (along * 0.23 * k) + vec2<f32>(seed * 3.1, 5.0));
  return (a - 0.5) * 0.16 + (b - 0.5) * 0.07;
}

fn pan_at(i: i32) -> vec3<f32> {
  if (i == 0) { return vec3<f32>(0.24, 0.34, 0.26); }
  if (i == 1) { return vec3<f32>(0.70, 0.62, 0.36); }
  return vec3<f32>(0.88, 0.18, 0.14);
}

// Inside a claypan's water: how far in (0 at its edge, 1 at its middle), or below 0 outside.
fn pan(px: vec2<f32>, i: i32, level: f32) -> f32 {
  let p = pan_at(i);
  let base = u.p0.x;
  let near = 0.45 + 0.75 * p.y;
  let a = p.z * u.size.x * 0.5 * (0.35 + 0.65 * sqrt(clamp(level, 0.0, 1.0)));
  let o = vec2<f32>(p.x * u.size.x, base + p.y * (u.size.y - base));
  let q = (px - o) / vec2<f32>(a, a * 0.2 * near);
  if (level < 0.02) { return -1.0; }
  return 1.0 - length(q);
}

fn sky(px: vec2<f32>, k: f32, c: vec4<f32>) -> vec3<f32> {
  let base = u.p0.x;
  let v = px.y / base;
  // a broad wash laid from the top, thinning toward the horizon, left unpainted in a few brush gaps
  var t = mix(vec3<f32>(0.56, 0.60, 0.78), vec3<f32>(0.98, 0.90, 0.78), smoothstep(0.1, 0.98, v));
  // the brush's broad diagonal sweeps, a second coat here and there
  let sweep = fbm(vec2<f32>((px.x + px.y * 0.6) / (120.0 * k), (px.y - px.x * 0.3) / (30.0 * k)));
  t = t * (1.0 - 0.10 * smoothstep(0.55, 0.8, sweep) * (1.0 - v));
  // the storm's grey over its clouds, and its rain a veil hanging to the ground
  t = t * (1.0 - 0.22 * c.w * smoothstep(0.0, 0.5, v));
  let veil = c.z * smoothstep(0.25, 0.55, v);
  let streak = noise2(vec2<f32>(px.x / (5.0 * k) - px.y / (28.0 * k), 0.0));
  t = t * (1.0 - veil * (0.20 + 0.10 * streak));
  t = t * (1.0 + 0.035 * granules(px, k));
  return t * (1.0 + brush(px, k, vec2<f32>(90.0, 18.0), 1.0));
}

fn rock(px: vec2<f32>, k: f32, c: vec4<f32>, h: f32) -> vec3<f32> {
  let dry = vec3<f32>(0.82, 0.38, 0.20);
  let wet = vec3<f32>(0.40, 0.12, 0.15);
  let black = vec3<f32>(0.17, 0.08, 0.10);
  // the wet comes down in streaks: its edge ragged, a stain soaking unevenly into the stone
  let stain = fbm(vec2<f32>(px.x / (5.0 * k), px.y / (40.0 * k)));
  let w = c.x + (stain - 0.5) * 0.35;
  var t = mix(dry, wet, smoothstep(0.08, 0.6, w));
  t = mix(t, black, smoothstep(0.7, 1.05, w) * 0.65);
  // a darker tide line where the wet gives out, as a drying wash leaves
  t = t * (1.0 - 0.18 * smoothstep(0.03, 0.1, w) * (1.0 - smoothstep(0.1, 0.2, w)));
  // dry, the face lighter high up where the evening sun holds; the paint pooled darker at the foot
  let up = clamp((u.p0.x - px.y) / max(h, 1.0), 0.0, 1.0);
  t = t * (0.86 + 0.2 * up * (1.0 - c.x));
  // the sheen: the wet paint wiped back in streaks down the face so the lamp shines through, silver
  let streaks = fbm(vec2<f32>(px.x / (9.0 * k), px.y / (90.0 * k)));
  let shine = c.y * smoothstep(0.55, 0.8, streaks);
  t = mix(t, vec3<f32>(0.72, 0.74, 0.82), shine * 0.45);
  t = t * (1.0 + 0.06 * granules(px, k));
  return t * (1.0 + brush(px, k, vec2<f32>(8.0, 70.0), 7.0));
}

fn ground(px: vec2<f32>, k: f32, c: vec4<f32>) -> vec3<f32> {
  let base = u.p0.x;
  let d = (px.y - base) / (u.size.y - base);
  var t = mix(vec3<f32>(0.86, 0.58, 0.42), vec3<f32>(0.92, 0.48, 0.27), smoothstep(0.0, 0.5, d));
  // spinifex: soft dabs of a dull green, smaller far off, each with the darker rim a drying wash leaves
  let s = fbm(px / (vec2<f32>(46.0, 13.0) * k * (0.4 + d)));
  let dab = smoothstep(0.58, 0.68, s);
  let rim = dab * (1.0 - smoothstep(0.68, 0.76, s));
  t = mix(t, vec3<f32>(0.74, 0.70, 0.46), dab * 0.5);
  t = t * (1.0 - 0.10 * rim);
  t = t * (1.0 + 0.07 * granules(px, k));
  // the far plain paler and cooler, as a quick second wash laid over the first
  t = mix(t, vec3<f32>(0.90, 0.72, 0.62), (1.0 - smoothstep(0.0, 0.25, d)) * 0.6);
  // the rain darkens the sand under it
  t = t * (1.0 - 0.18 * c.z);
  return t * (1.0 + brush(px, k, vec2<f32>(110.0, 12.0), 3.0));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p0.z;
  let base = u.p0.x;
  let tall = u.p0.y;
  let x = px.x / u.size.x;
  let c = fld(vec2<f32>(x * u.grid.x, 0.5));
  // on the rock the wet is read a little to either side, more the lower it runs: streaks with ragged,
  // spreading edges rather than a column cut straight down
  let down = clamp(1.0 - (base - px.y) / max(tall, 1.0), 0.0, 1.0);
  let jag = (fbm(vec2<f32>(px.y / (9.0 * k), px.x / (31.0 * k))) - 0.5) * (0.012 + 0.03 * down);
  let cr = fld(vec2<f32>((x + jag) * u.grid.x, 0.5));
  // the wash is laid a little off the pen line, as a quick brush lays it: its own wobbling edge
  let wob = (noise2(vec2<f32>(px.x / (22.0 * k), 4.0)) - 0.5) * 3.0 * k;
  let off = vec2<f32>(1.5 * k, 1.0 * k);
  let top = base - tall * profile((px.x - off.x) / u.size.x) + off.y + wob;
  var t: vec3<f32>;
  if (px.y < base + wob * 0.5) {
    if (px.y > top) {
      t = rock(px, k, cr, tall * profile(x));
    } else {
      t = sky(px, k, c);
    }
  } else {
    t = ground(px, k, c);
    for (var i = 0; i < 3; i = i + 1) {
      let lv = u.p1[i];
      let inside = pan(px + off, i, lv);
      if (inside > 0.0) {
        // the water: the sky above it, mirrored (a nearer pan shows higher, greyer sky), streaked level by
        // the wind on it, muddy toward its edge
        let d = (px.y - base) / (u.size.y - base);
        let mirror = vec2<f32>(px.x, base * (0.85 - 0.75 * d) + (inside - 0.5) * 30.0 * k);
        var water = sky(mirror, k, c) * 0.9;
        let ripple = noise2(vec2<f32>(px.x / (40.0 * k), px.y / (1.6 * k)));
        water = water * (0.93 + 0.12 * ripple);
        t = mix(t * 0.75, water, smoothstep(0.0, 0.3, inside));
      }
    }
  }
  return vec4<f32>(clamp(t, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
