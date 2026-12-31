// Shared by every pass: the frame's numbers, noise, and the hill's outline (stones.rs's ground and core).

struct U {
  // the full target's size (px), and the pass's own
  full: vec2<f32>, res: vec2<f32>,
  // the world point at the centre (m), pixels a metre (at full size), the horizon's height (m), ppp
  view: vec4<f32>,
  // the sun's direction (x east across the picture, y up, z toward the camera) and its strength
  sun: vec4<f32>,
  // snow lying (m), rime on the windward faces (m), cloud on the summit 0..1, snow falling 0..1
  weather: vec4<f32>,
  // seconds, the gust now 0..1, how far the print has come up 0..1, the exposure's share this frame
  t: vec4<f32>,
  // the negative's seed, the exposure for the day's light (view.rs's meter), the wind's lean, the light's warmth
  print: vec4<f32>,
  // the arrow that passes the cairn on: its middle (px), how shown, its size (px)
  arrow: vec4<f32>,
  // the cairn's top (m), how far the wind has carried the clouds (m), spindrift 0..1, lichen shown 0..1
  more: vec4<f32>,
  // the stone in the hand: where its shadow falls on what is behind it (m), its reach (m), held 0..1
  hand: vec4<f32>,
  // the snow knocked off a stone's bed as it is set down: where (m), seconds since (below 0: none), its reach
  puff: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

const TAU: f32 = 6.2831853;

fn hash2(p: vec2<f32>) -> f32 {
  let q = fract(p * vec2<f32>(0.1031, 0.1030));
  let r = q + dot(q, q.yx + 33.33);
  return fract((r.x + r.y) * r.x);
}
fn noise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var q = p;
  for (var i = 0; i < 4; i++) {
    s += a * noise(q);
    q = q * 2.03 + vec2(1.7, 9.2);
    a *= 0.5;
  }
  return s;
}
// the distance to the nearest of a jittered grid's points, and that point's own random number
fn cells(p: vec2<f32>) -> vec2<f32> {
  let i = floor(p);
  var best = vec2<f32>(9.0, 0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = vec2<f32>(hash2(c), hash2(c + 17.3));
      let d = length(p - c - o);
      if (d < best.x) { best = vec2<f32>(d, hash2(c + 5.1)); }
    }
  }
  return best;
}

// a jittered grid's nearest two distances, and the nearest point's own random number: F2 - F1 makes the
// straight cracks between blocks
fn cells2(p: vec2<f32>) -> vec3<f32> {
  let i = floor(p);
  var f1 = 9.0;
  var f2 = 9.0;
  var id = 0.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = vec2<f32>(hash2(c), hash2(c + 17.3));
      let d = length(p - c - o);
      if (d < f1) { f2 = f1; f1 = d; id = hash2(c + 5.1); } else if (d < f2) { f2 = d; }
    }
  }
  return vec3<f32>(f1, f2, id);
}

// (stones.rs: ground and core_top)
fn ground(x: f32) -> f32 {
  let a = abs(x);
  return -0.018 * a * a - 0.012 * min(a * a * a, 60.0);
}
fn core_top(x: f32) -> f32 {
  let k = min(abs(x) / 0.98, 1.0);
  return 1.2 * pow(max(1.0 - k * k, 1e-6), 0.9);
}

// world (m) from a pass pixel, and back to clip space
fn world_of(px: vec2<f32>) -> vec2<f32> {
  let f = px * (u.full / u.res);
  return vec2<f32>(u.view.x + (f.x - 0.5 * u.full.x) / u.view.z, u.view.y - (f.y - 0.5 * u.full.y) / u.view.z);
}
fn clip_of(w: vec2<f32>) -> vec4<f32> {
  let f = vec2<f32>((w.x - u.view.x) * u.view.z + 0.5 * u.full.x, 0.5 * u.full.y - (w.y - u.view.y) * u.view.z);
  return vec4<f32>(f.x / u.full.x * 2.0 - 1.0, 1.0 - f.y / u.full.y * 2.0, 0.0, 1.0);
}

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}
