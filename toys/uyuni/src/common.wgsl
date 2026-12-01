// What both passes read: the uniform, and the full-screen triangle.

struct U {
  cam: vec4<f32>,      // x, z (metres), yaw (radians), eye height (metres)
  view: vec4<f32>,     // tan of half the vertical field, width / height, pitch (radians), time (s, wrapped: water.rs)
  fb: vec4<f32>,       // the frame buffer's picture elements across and lines down, the screen's pixels
  sun: vec4<f32>,      // toward the sun (unit), the painted sphere's drift (radians)
  water: vec4<f32>,    // level over the crust (m), the squall's sky 0..1, mirror rule 0/1, wind 0..1
  wind: vec4<f32>,     // the gusts' drift (m, x and z, wrapped: water.rs), 0, rain 0..1
  film: vec4<f32>,     // the red and blue exposures' registration error (picture elements)
  film2: vec4<f32>,    // the frame's number (for the grain), the ridge's height (m), the crust's side (m), 0
  comps: array<vec4<f32>, 8>,   // a ring's wave trains: k (rad/m), omega (rad/s), group speed (m/s), weight
  waves: array<vec4<f32>, 16>,  // the wind's waves: kx, kz (rad/m), omega, slope
  rings: array<vec4<f32>, 32>,  // x, z, age (s), slope (below 0 a raindrop's ring, above a step's)
  prints: array<vec4<f32>, 12>, // x, z, turn (radians), age (s; below 0 none)
};
@group(0) @binding(0) var<uniform> u: U;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
// value noise repeating every 64 cells each way (water.rs GUST_PERIOD counts on it)
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  let a = i - 64.0 * floor(i / 64.0);
  let b = a + 1.0 - 64.0 * floor((a + 1.0) / 64.0);
  return mix(mix(hash2(a), hash2(vec2(b.x, a.y)), w.x), mix(hash2(vec2(a.x, b.y)), hash2(b), w.x), w.y);
}
