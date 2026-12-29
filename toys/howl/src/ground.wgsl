// The ground, painted once in gouache and crayon on paper (the first of the film's layers, under the
// palm wax): the August night over the lake at Algonquin. Its numbers are layout.rs's.
// u.p0: shore, near, rx0, rx1 · u.p1: rbase, rh, wolf, wide · u.p2: moon x, y, r, far x · u.p3: far y,
// mode (0 the lake, 1 a phone's own), unit (px a 1080th of the picture's height), _

struct G { size: vec2<f32>, time: f32, _a: f32, p0: vec4<f32>, p1: vec4<f32>, p2: vec4<f32>, p3: vec4<f32> };
@group(0) @binding(0) var<uniform> u: G;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const PI: f32 = 3.14159265;

fn ridge_top(x: f32) -> f32 {
  let uu = (x - u.p0.z) / (u.p0.w - u.p0.z);
  if (uu < 0.0 || uu > 1.0) { return 1e9; }
  let h = pow(1.0 - uu, 0.55) * (0.75 + 0.25 * sin(PI * uu * 1.3)) + 0.025 * sin(13.0 * uu) * (1.0 - uu);
  return u.p1.x - u.p1.y * h;
}

// The far hills' line (y) at x: two ranges, the further higher and paler.
fn hill(x: f32, k: f32, far: f32) -> f32 {
  let w = u.size.x;
  let a = fbm1(x / w * (2.2 + far) + far * 7.0);
  return u.p0.x - k * (0.025 + 0.05 * a + 0.018 * sin(x / w * 5.0 + far * 3.0) + far * 0.025);
}

fn fbm1(x: f32) -> f32 {
  var s = 0.0; var a = 0.5; var f = x;
  for (var i = 0; i < 4; i = i + 1) { s = s + a * noise2(vec2(f, 3.1 * f32(i))); f = f * 2.03; a = a * 0.5; }
  return s;
}

// The treeline on the nearer hills: spruce, narrow and tiered, with now and then a tall pine. 1 inside.
fn trees(p: vec2<f32>, base: f32, k: f32) -> f32 {
  let tw = 0.010 * k;
  let i0 = floor(p.x / tw);
  var m = 0.0;
  for (var j = -2; j <= 2; j = j + 1) {
    let i = i0 + f32(j);
    let c = (i + 0.3 + 0.4 * hash2(vec2(i, 3.0))) * tw;
    // stands of taller and shorter spruce, and now and then one over the rest
    let stand = noise2(vec2(i * 0.11, 5.0));
    let tall = select(1.0, 1.6, hash2(vec2(i, 7.0)) > 0.93);
    let ht = (0.012 + 0.03 * stand + 0.012 * hash2(vec2(i, 11.0))) * k * tall;
    let foot = base + 0.004 * k;
    let tip = foot - ht;
    if (p.y < tip || p.y > foot) { continue; }
    let d = (p.y - tip) / ht;
    // tiers of drooping branches, narrowing up to a thin spire
    let tier = 0.55 + 0.45 * abs(sin(d * ht / (0.0055 * k) * PI));
    let half = tw * 0.66 * pow(d, 0.9) * tier + 0.0007 * k;
    if (abs(p.x - c) < half) { m = 1.0; }
  }
  return m;
}

// Crayon over gouache: a waxy stick dragged in strokes (angle `a`), catching on the paper's tooth.
fn crayon(p: vec2<f32>, a: f32, scale: f32) -> f32 {
  let d = vec2(cos(a), sin(a));
  let n = vec2(-d.y, d.x);
  let along = dot(p, d) / (scale * 9.0);
  let across = dot(p, n) / scale;
  let line = fract(across + 0.6 * noise2(vec2(along * 0.4, floor(across) * 1.7)));
  let stroke = smoothstep(0.55, 0.8, noise2(vec2(along, floor(across) * 3.3)));
  let tooth = smoothstep(0.35, 0.75, noise2(p * 0.45));
  return smoothstep(0.32, 0.0, abs(line - 0.5) - 0.18) * stroke * tooth;
}

fn stars(p: vec2<f32>, k: f32) -> f32 {
  let cell = 0.024 * k;
  let c = floor(p / cell);
  var s = 0.0;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let q = c + vec2(f32(i), f32(j));
      let h = hash2(q);
      if (h < 0.45) { continue; }
      let at = (q + vec2(hash2(q + 3.1), hash2(q + 7.7))) * cell;
      let r = (0.0007 + 0.0018 * pow(hash2(q + 1.3), 3.0)) * k;
      let d = length(p - at) / r;
      s = s + exp(-d * d * 1.3) * (0.4 + 0.6 * h);
    }
  }
  return s;
}

fn sky(p: vec2<f32>, k: f32) -> vec3<f32> {
  let shore = u.p0.x;
  let t = clamp(p.y / shore, 0.0, 1.0);
  var c = mix(vec3(0.030, 0.045, 0.105), vec3(0.085, 0.13, 0.20), pow(t, 1.5));
  // the last of the dusk low in the west, the left
  c = c + vec3(0.03, 0.07, 0.07) * pow(t, 4.0) * clamp(1.2 - p.x / u.size.x * 1.6, 0.0, 1.0);
  // the moon's glow
  let dm = length(p - u.p2.xy) / u.p2.z;
  c = c + vec3(0.36, 0.33, 0.24) * (exp(-dm * 0.55) * 0.18 + exp(-dm * 0.11) * 0.08);
  // the Milky Way, a dry-brushed band rising out of the south-west
  let a = normalize(vec2(1.0, -0.55));
  let o = vec2(0.10 * u.size.x, shore);
  let q = p - o;
  let band = abs(dot(q, vec2(-a.y, a.x))) / (0.11 * k);
  let lane = smoothstep(0.35, 0.7, noise2(q / (0.03 * k)) * 0.7 + noise2(q / (0.008 * k)) * 0.3);
  let mw = exp(-band * band) * (0.6 + 0.4 * lane) * smoothstep(0.0, 0.25 * k, dot(q, a));
  c = c + vec3(0.07, 0.075, 0.09) * mw * (1.0 - smoothstep(0.0, 2.5, dm * 0.1));
  // crayon strokes in the sky's blues, more where the wash is lighter
  c = c + vec3(0.025, 0.04, 0.07) * crayon(p, -0.32, 0.0042 * k) * (0.5 + t);
  let st = stars(p, k) * (1.0 - smoothstep(0.0, 6.0, 1.0 / max(dm * 0.15, 0.01))) * (1.0 + mw * 1.5);
  c = c + vec3(0.85, 0.85, 0.75) * min(st, 1.0) * smoothstep(1.0, 0.75, t);
  // the moon itself, painted flat in Naples yellow with its seas a little greyer
  if (dm < 1.0) {
    let seas = smoothstep(0.45, 0.7, noise2((p - u.p2.xy) / (u.p2.z * 0.45)));
    c = mix(vec3(0.96, 0.92, 0.74), vec3(0.80, 0.78, 0.66), seas * 0.6) * (0.96 + 0.04 * smoothstep(1.0, 0.8, dm));
  }
  return c;
}

fn lake(p: vec2<f32>, k: f32) -> vec3<f32> {
  let shore = u.p0.x;
  let near = u.p0.y;
  let depth = (p.y - shore) / max(near - shore, 1.0);
  // the sky mirrored, darker, broken into horizontal strokes
  let wob = (noise2(vec2(p.x / (0.05 * k), p.y / (0.004 * k))) - 0.5) * 0.012 * k;
  let m = vec2(p.x + wob, 2.0 * shore - p.y);
  var c = sky(m, k) * 0.55 + vec3(0.005, 0.012, 0.025);
  // the far shore's dark mirrored
  let h1 = hill(m.x, k, 0.0);
  if (m.y > h1 - 0.03 * k && trees(m, h1, k) > 0.5 || m.y > h1) { c = c * 0.35; }
  let streak = noise2(vec2(p.x / (0.12 * k), p.y / (0.0025 * k)));
  c = c * (0.85 + 0.3 * streak);
  // the moon's road under it, a soft column the glints are painted into
  let mx = (p.x - u.p2.x) / (u.p2.z * (2.2 + 4.0 * depth));
  c = c + vec3(0.11, 0.10, 0.07) * exp(-mx * mx) * (0.5 + 0.5 * streak) * (1.0 - depth * 0.6);
  c = c * (1.0 - 0.35 * depth);
  return c;
}

fn granite(p: vec2<f32>, top: f32, k: f32) -> vec3<f32> {
  let d = (p.y - top) / (0.03 * k);
  var c = vec3(0.060, 0.058, 0.066) + vec3(0.03) * noise2(p / (0.02 * k));
  // the moon catching the ridge's back, crayoned
  c = c + vec3(0.13, 0.13, 0.15) * exp(-d * 2.2) * (0.4 + 0.6 * crayon(p, 0.15, 0.003 * k));
  // its cracks
  let cr = abs(noise2(p / vec2(0.06 * k, 0.012 * k)) - 0.5);
  c = c * (0.75 + 0.25 * smoothstep(0.0, 0.05, cr));
  return c;
}

fn scene(p: vec2<f32>) -> vec3<f32> {
  let k = u.size.y;
  let shore = u.p0.x;
  let near = u.p0.y;
  var c = sky(p, k);
  let h2 = hill(p.x, k, 1.0);
  let h1 = hill(p.x, k, 0.0);
  if (p.y > h2) { c = mix(c, vec3(0.075, 0.10, 0.145), 0.85); }
  if (p.y > h1 || trees(p, h1, k) > 0.5) { c = vec3(0.028, 0.038, 0.055) + vec3(0.01) * noise2(p / (0.01 * k)); }
  if (p.y > shore) { c = lake(p, k); }
  // the ridge, and its dark mirrored under it
  let top = ridge_top(p.x);
  let foot = u.p1.x;
  if (p.y > top && p.y < foot) { c = granite(p, top, k); }
  let mt = ridge_top(p.x + (noise2(vec2(p.y * 0.2, 1.0)) - 0.5) * 0.004 * k);
  if (p.y >= foot && p.y < 2.0 * foot - mt && p.y < near) { c = c * (0.6 + 0.15 * noise2(vec2(p.x / (0.08 * k), p.y / (0.003 * k)))); }
  // a few spruce behind the pack at the ridge's high end
  let rt = ridge_top(p.x);
  if (rt < 1e8 && (p.x - u.p0.z) / (u.p0.w - u.p0.z) < 0.22 && trees(p, rt + 0.006 * k, k * 1.25) > 0.5 && p.y < foot) {
    c = vec3(0.022, 0.03, 0.036);
  }
  // the road's edge where the crowd stands
  if (p.y > near) {
    // the road's gravel shoulder, grey in the moonlight, darker toward us
    let g = crayon(p, -1.2, 0.0025 * k);
    let d = (p.y - near) / max(u.size.y - near, 1.0);
    c = (vec3(0.070, 0.075, 0.088) + vec3(0.03, 0.03, 0.025) * g) * (1.0 - 0.45 * d);
  }
  return crowd(p, c);
}

fn smin(a: f32, b: f32, r: f32) -> f32 {
  let h = clamp(0.5 + 0.5 * (b - a) / r, 0.0, 1.0);
  return mix(b, a, h) - r * h * (1.0 - h);
}

fn rbox(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
  let q = abs(p) - half + vec2(r);
  return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// One onlooker, backs to us (y down from the crown `y`): its outline's distance, and the head's alone.
fn person(p: vec2<f32>, x: f32, y: f32, r: f32, f: f32) -> vec2<f32> {
  let lean = (hash2(vec2(f, 3.0)) - 0.5) * 0.5 * r;
  let hc = vec2(x + lean, y + 0.8 * r);
  var head = length((p - hc) * vec2(1.0, 0.88)) - 0.8 * r;
  let kind = hash2(vec2(f, 5.5));
  if (kind > 0.8) {
    // a cap, its brim to one side
    head = min(head, rbox(p - hc - vec2(0.45 * r, -0.45 * r), vec2(0.65 * r, 0.12 * r), 0.1 * r));
  } else if (kind < 0.14) {
    // a hood
    head = min(head, length((p - hc - vec2(0.0, 0.35 * r)) * vec2(1.0, 0.8)) - 0.95 * r);
  }
  let wide = 1.45 + 0.35 * hash2(vec2(f, 7.0));
  let body = rbox(p - vec2(x, y + 4.4 * r), vec2(wide * r, 2.6 * r), 1.1 * r);
  return vec2(smin(head, body, 0.45 * r), head);
}

fn capsule(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h) - r;
}

// The naturalist at the water's edge in the moon's road, head tipped back, hands cupped at the mouth (the
// same figure scene.rs sends their howl from: keep the two in step).
fn naturalist_sd(p: vec2<f32>, x: f32, y: f32, r: f32) -> f32 {
  let head = length(p - vec2(x + 0.25 * r, y - 0.35 * r)) - 0.78 * r;
  let body = rbox(p - vec2(x, y + 4.0 * r), vec2(1.2 * r, 2.6 * r), 0.9 * r);
  let mouth = vec2(x + 1.15 * r, y - 0.55 * r);
  var d = smin(head, body, 0.4 * r);
  for (var s = -1.0; s <= 1.0; s = s + 2.0) {
    let sh = vec2(x + s * 0.9 * r, y + 1.9 * r);
    let el = vec2(x + s * 0.6 * r + 1.0 * r, y + 1.2 * r);
    d = smin(d, min(capsule(p, sh, el, 0.36 * r), capsule(p, el, mouth, 0.3 * r)), 0.15 * r);
  }
  return d;
}

fn naturalist(p: vec2<f32>, under: vec3<f32>, x: f32, k: f32) -> vec3<f32> {
  let y = u.p0.y - 0.035 * k;
  let r = 0.026 * k;
  let d = naturalist_sd(p, x, y, r);
  let lit = smoothstep(-1.0, 1.0, naturalist_sd(p + vec2(0.10 * r, -0.12 * r), x, y, r)) * 0.22;
  let body = vec3(0.026, 0.027, 0.032) * (0.85 + 0.3 * noise2(p / (0.02 * k)));
  return mix(under, body + vec3(0.40, 0.42, 0.50) * lit, smoothstep(1.0, -1.0, d));
}

// The crowd on the road's edge, two rows, painted once into the ground as a dark gouache shape: one mass
// of shoulders with heads above it, the moon catching the crowns; a gap where the naturalist stands.
fn crowd(p: vec2<f32>, under: vec3<f32>) -> vec3<f32> {
  let near = u.p0.y;
  let k = min(u.size.y, u.size.x * 1.7);
  if (p.y < near - 0.06 * k) { return under; }
  let wide = u.p1.w > 0.5;
  let gap = u.p2.x - select(0.12 * u.size.x, 0.07 * u.size.x, wide);
  var c = naturalist(p, under, gap, k);
  for (var row = 0; row < 2; row = row + 1) {
    let fr = f32(row);
    let r = select(0.026, 0.036, row == 1) * k;
    let step = 3.1 * r;
    let base = near + select(0.03, 0.10, row == 1) * k - 1.2 * r;
    let i0 = floor(p.x / step - 0.5 * fr);
    var d = 1e9;
    var hd = 1e9;
    var lit_side = 1e9;
    for (var j = -1; j <= 1; j = j + 1) {
      let i = i0 + f32(j);
      let f = i + 100.0 * fr;
      let x = (i + 0.5 * fr + 0.25 + 0.5 * hash2(vec2(f, 1.0))) * step;
      if (row == 0 && abs(x - gap) < 0.045 * k) { continue; }
      let tall = 0.88 + 0.24 * hash2(vec2(f, 0.3));
      let e = person(p, x, base - (tall - 1.0) * 2.0 * r, r, f);
      d = min(d, e.x);
      hd = min(hd, e.y);
      // (the same shape a little toward the moon, high on the right: what it leaves uncovered is lit)
      lit_side = min(lit_side, person(p + vec2(0.10 * r, -0.12 * r), x, base - (tall - 1.0) * 2.0 * r, r, f).x);
    }
    let inside = smoothstep(1.0, -1.0, d);
    let dark = select(vec3(0.020, 0.021, 0.026), vec3(0.009, 0.009, 0.011), row == 1);
    let tex = dark * (0.8 + 0.4 * noise2(p / (0.02 * k)));
    // the moon (high, to the right) on the crowns and shoulders' edges toward it
    let head_near = smoothstep(0.6 * r, 0.0, hd + 0.3 * r);
    let lit = smoothstep(-1.0, 1.0, lit_side) * select(0.16, 0.09, row == 1) * (0.4 + 0.6 * head_near);
    c = mix(c, tex + vec3(0.40, 0.42, 0.50) * lit, inside);
  }
  return c;
}

// A phone's own ground: the same night, mostly sky, the treeline low.
fn pad(p: vec2<f32>) -> vec3<f32> {
  let k = u.size.x * 1.6;
  let line = u.size.y * 0.80;
  let t = clamp(p.y / line, 0.0, 1.0);
  var c = mix(vec3(0.028, 0.040, 0.095), vec3(0.08, 0.12, 0.19), pow(t, 1.4));
  c = c + vec3(0.025, 0.04, 0.07) * crayon(p, -0.32, 0.0042 * k) * (0.5 + t);
  c = c + vec3(0.85, 0.85, 0.75) * min(stars(p, k), 1.0) * smoothstep(1.0, 0.8, t);
  let h = line - u.size.y * (0.01 + 0.025 * fbm1(p.x / u.size.x * 2.0));
  if (p.y > h || trees(p, h, k) > 0.5) { c = vec3(0.028, 0.038, 0.055); }
  if (p.y > u.size.y * 0.845) {
    let depth = (p.y - u.size.y * 0.845) / (u.size.y * 0.155);
    c = vec3(0.04, 0.06, 0.10) * (1.0 - 0.5 * depth) * (0.85 + 0.3 * noise2(vec2(p.x / (0.1 * k), p.y / (0.003 * k))));
  }
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = i.uv * u.size;
  var c = select(scene(p), pad(p), u.p3.y > 0.5);
  // gouache on paper: the wash a little uneven, the paper's grain under it
  c = c * (0.94 + 0.12 * noise2(p / (0.004 * u.size.y)) * noise2(p / (0.05 * u.size.y)));
  c = c + vec3(0.012) * (hash2(floor(p)) - 0.5);
  return vec4(max(c, vec3(0.0)), 1.0);
}
