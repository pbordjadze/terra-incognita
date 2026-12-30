// What every pass on the set shares: the camera, the clock and the studio's light, and the water's colour.
struct U {
  size: vec2<f32>, k: f32, yc: f32,
  cx: f32, cy: f32, t: f32, tilt: f32,
  // the ball: tightness, boil, its centre's depth, its radius
  ball: vec4<f32>,
  // reduce motion, the film frame, the slap's flash on the water, -
  misc: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

const NEAR: f32 = -14.0;
const LENS: f32 = 90.0;

fn hash21(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), w.x), mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p0: vec2<f32>) -> f32 {
  var p = p0; var a = 0.5; var s = 0.0;
  for (var i = 0; i < 4; i++) { s += a * vnoise(p); p = p * 2.03 + vec2(7.1, 3.3); a *= 0.5; }
  return s;
}

// view (across, up, into) to world height
fn world_y(v: vec3<f32>) -> f32 { return v.y * cos(u.tilt) - v.z * sin(u.tilt); }
fn world_z(v: vec3<f32>) -> f32 { return v.y * sin(u.tilt) + v.z * cos(u.tilt); }

// The studio's ripple light: a lamp shone down through a tray of moving water, its bright net on what is
// below it, fading with depth.
fn ripple(xz: vec2<f32>, y: f32) -> f32 {
  let t = u.t * 0.6;
  let p = xz * 0.33;
  let a = vnoise(p + vec2(t, t * 0.7));
  let b = vnoise(p * 1.7 - vec2(t * 0.8, -t * 0.5) + 3.0);
  let n = abs(a - b);
  let net = pow(1.0 - clamp(n * 3.2, 0.0, 1.0), 4.0);
  return net * exp(min(y, 0.0) * 0.09);
}

// The water lit blue-green from above, darker with depth.
fn water(y: f32) -> vec3<f32> {
  let d = clamp(-y, 0.0, 60.0);
  let top = vec3<f32>(0.16, 0.36, 0.42);
  let mid = vec3<f32>(0.045, 0.14, 0.2);
  let deep = vec3<f32>(0.008, 0.025, 0.045);
  return mix(mix(top, mid, smoothstep(0.0, 14.0, d)), deep, smoothstep(12.0, 46.0, d));
}

// How far the water's haze has taken a thing at height y, d into the scene.
fn haze(y: f32, d: f32) -> f32 {
  if (y > 0.0) { return 0.0; }
  let through = max(d - NEAR, 0.0);
  return 1.0 - exp(-through * 0.026 - (-y) * 0.012);
}

fn to_screen(c: vec3<f32>) -> vec4<f32> {
  // stored as the eye sees it, for the film to print
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

fn depth01(d: f32) -> f32 { return clamp((d + 100.0) / 260.0, 0.0, 1.0); }
