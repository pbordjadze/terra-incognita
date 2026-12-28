// The toy's uniform and the camera (view.rs): eye, forward, right and up on the Mercator chart (km), the focal
// length, the screen and the horizon; the coast's cut (lon, lat of its corner, its size in pixels of geo.png);
// the film's numbers (`u.film`: seconds, frame, the waves' drawing, points to a pixel); the card (`u.card`: its
// centre and half size in pixels; `u.card2`: how open, motion on, the paper's own seed).
struct U {
  eye: vec4<f32>, fwd: vec4<f32>, right: vec4<f32>, up: vec4<f32>,
  cam: vec4<f32>,
  coast: vec4<f32>,
  film: vec4<f32>,
  card: vec4<f32>,
  card2: vec4<f32>,
  spare0: vec4<f32>, spare1: vec4<f32>, spare2: vec4<f32>,
  spare3: vec4<f32>, spare4: vec4<f32>, spare5: vec4<f32>, spare6: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const R_EARTH: f32 = 6371.0;
const GEO_PX: f32 = 0.087890625; // degrees a pixel of geo.png (360 / 4096)

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5; var s = 0.0; var q = p;
  for (var i = 0; i < 5; i++) { s += a * noise2(q); q = q * 2.03 + vec2(17.0, 9.0); a *= 0.5; }
  return s;
}

// The ray through a pixel.
fn ray(px: vec2<f32>) -> vec3<f32> {
  let c = px - u.cam.yz * 0.5;
  return u.fwd.xyz * u.cam.x + u.right.xyz * c.x - u.up.xyz * c.y;
}
// Where the ray meets the chart (km), with its depth along the view in .z; .w < 0 for the sky.
fn hit(px: vec2<f32>) -> vec4<f32> {
  let d = ray(px);
  if (d.z >= -1e-4 * u.cam.x) { return vec4<f32>(0.0, 0.0, 1e9, -1.0); }
  let k = -u.eye.z / d.z;
  let p = u.eye.xyz + d * k;
  return vec4<f32>(p.xy, dot(p - u.eye.xyz, u.fwd.xyz), 1.0);
}
fn lonlat(c: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(degrees(c.x / R_EARTH), degrees(2.0 * atan(exp(c.y / R_EARTH)) - 1.5707963));
}
// The coast's texture coordinates for a place.
fn coast_uv(ll: vec2<f32>) -> vec2<f32> {
  return vec2<f32>((ll.x - u.coast.x) / GEO_PX / u.coast.z, (u.coast.y - ll.y) / GEO_PX / u.coast.w);
}
// The coast's signed distance (pixels of geo.png, land positive) from its texture's two channels.
fn shore_of(c: vec4<f32>) -> f32 {
  let fine = (c.r * 255.0 - 128.0) / 8.0;
  let coarse = (c.g * 255.0 - 128.0) * 2.0;
  return select(coarse, fine, abs(fine) < 15.5);
}
