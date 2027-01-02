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

const GAP: f32 = 80.0;    // km between the lines of a family
const SLANT: f32 = 0.28;  // radians each family slants from the level

// The sea's net of pen lines (waves.wgsl draws it on the chart, camera.wgsl at close scale).
// One family's line nearest p (rel: km from the eye, b across the view, a along it), as ink (0..1).
// `pen` scales the nib's weight (heavier near the viewer); `crisp` (0 or 1) ends each line where the lines crowd
// as a pen line ends, tapering at its own place, in place of fading them out together into a grey.
fn family(b: f32, a: f32, sgn: f32, ph: f32, drawing: f32, pen: f32, crisp: f32) -> f32 {
  let cs = cos(SLANT);
  let sn = sin(SLANT) * sgn;
  let along = b * cs + a * sn;
  let across = -b * sn + a * cs;
  let k0 = floor(across / GAP);
  let tau = 6.2831853;
  var best = 1e9;
  var bk = 0.0;
  for (var j = -2; j <= 2; j++) {
    let k = k0 + f32(j);
    let rk = hash2(vec2<f32>(k, sgn * 7.0 + 3.0));
    // the line's own wander, its roll through the cycle, and this drawing's hand
    let m = GAP * 0.16 * sin(along / 150.0 + rk * tau + tau * ph)
          + GAP * 0.07 * sin(along / 55.0 + rk * 17.0 - tau * ph * 2.0)
          + GAP * 0.70 * (noise2(vec2<f32>(along / 600.0, k * 1.7 + sgn)) - 0.5)
          + GAP * 0.09 * sin(tau * ph + rk * 11.0)
          + GAP * 0.05 * (noise2(vec2<f32>(along / 70.0 + drawing * 5.3, k * 2.9)) - 0.5);
    let d = across - (k * GAP + m);
    if (abs(d) < abs(best)) { best = d; bk = k; }
  }
  // the pen: its pressure along the line, where it lifted, how dark the ink lay
  let press = noise2(vec2<f32>(along / 140.0 + drawing * 0.37, bk * 3.3 + sgn * 5.0));
  let lift = noise2(vec2<f32>(along / 330.0 + bk * 4.1, sgn * 9.0 + drawing * 0.11));
  let kept = smoothstep(0.28, 0.36, lift);
  let fw = max(fwidth(across), 1e-4);
  // where the lines crowd closer than a few pixels they would only make grey: they fade, or, crisp, each line
  // stops at its own spacing, thinning to the lift over its last few pixels
  let spacing = GAP / fw;
  let stop = mix(7.0, 13.0, hash2(vec2<f32>(bk, sgn + 31.0)));
  let taper = smoothstep(stop, stop + 3.0, spacing);
  let fade = mix(smoothstep(3.5, 10.0, spacing), step(stop, spacing), crisp);
  let half_w = u.film.w * mix(0.2, 0.75, press) * pen * mix(1.0, mix(0.35, 1.0, taper), crisp);
  let line = 1.0 - smoothstep(half_w - 0.6, half_w + 0.6, abs(best) / fw);
  let dark = mix(0.45, 0.9, hash2(vec2<f32>(bk, sgn + 21.0)));
  return line * kept * dark * fade;
}
