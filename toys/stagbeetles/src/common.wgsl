// What every pass of the toy shares: the uniforms, the one picture a pass reads, hashes and noise, the
// camera's rays, the lamp, and the branch (mirroring wood.rs's `branch`).

struct U {
  // the target (px), pixels a centimetre, pixels a point
  size: vec4<f32>,
  // the wood's origin on the screen (px), cos and sin of the camera's elevation
  cam: vec4<f32>,
  // toward the lamp
  light: vec4<f32>,
  // the exposure's number, its exposure (1 normal), the print's weave in the gate (px)
  film: vec4<f32>,
  // 1 for Reduce Motion, the clock (s), the sap's x (cm), the first row of the band being drawn
  look: vec4<f32>,
  // the band's last row; the rest free
  more: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn noise3(p: vec3<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), w.x), w.y);
  let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), w.x), w.y);
  return mix(a, b, w.z);
}
fn fbm2(p: vec2<f32>) -> f32 {
  var s = 0.0; var a = 0.5; var q = p;
  for (var k = 0; k < 4; k = k + 1) { s = s + a * noise2(q); q = q * 2.03 + vec2<f32>(5.2, 1.3); a = a * 0.5; }
  return s;
}

// The camera looks along +y and down; a pixel's ray starts well in front of the set.
fn view_dir() -> vec3<f32> { return vec3<f32>(0.0, u.cam.z, -u.cam.w); }
fn ray_o(px: vec2<f32>) -> vec3<f32> {
  let x = (px.x - u.cam.x) / u.size.z;
  let up = (u.cam.y - px.y) / u.size.z;
  return vec3<f32>(x, 0.0, 0.0) + vec3<f32>(0.0, u.cam.w, u.cam.z) * up - view_dir() * 300.0;
}

fn branch_zc(x: f32) -> f32 { return -0.06 * x + 0.45 * sin(0.21 * x + 0.5) - 3.02; }
fn branch_r(x: f32) -> f32 { return 6.4 + 0.25 * sin(0.13 * x + 1.1); }

// Where the ray from `ro` meets the branch: (t, y, z, 1) or w = 0 for a miss.
fn hit_branch(ro: vec3<f32>) -> vec4<f32> {
  let d = view_dir();
  let zc = branch_zc(ro.x);
  let r = branch_r(ro.x);
  let oc = vec2<f32>(ro.y, ro.z - zc);
  let b = dot(oc, d.yz);
  let c = dot(oc, oc) - r * r;
  let h = b * b - c;
  if (h < 0.0) { return vec4<f32>(0.0); }
  let t = -b - sqrt(h);
  let p = ro + d * t;
  return vec4<f32>(t, p.y, p.z, 1.0);
}

// The stage lamps' pool: brightest round the sap, falling off to the edges of the set.
fn pool(p: vec3<f32>) -> f32 {
  let d = vec2<f32>(p.x - u.look.z + 0.5, p.z - 4.5);
  return 0.55 + 0.75 * exp(-dot(d, d) / (2.0 * 8.0 * 8.0));
}

@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
