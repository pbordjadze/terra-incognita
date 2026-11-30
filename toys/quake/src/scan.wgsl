// The Rutt/Etra scan processor (scan.rs), in three passes. `lines`: the input camera's video along each
// scan line of the display's raster, summed in the vertical deflection chain with the waveforms (the
// quake); per line and sample, the deflection and the beam's intensity. `beam`: the display tube, each
// pixel lit by the deflected lines that pass near it, on a phosphor that keeps a little of the last frame.
// `rescan`: the camera pointed at the tube, its blur and halo and its own raster, through the colorizer's
// keyed levels. One uniform for all three.

struct U {
  screen: vec4<f32>,   // width px, height px, px a point, seconds
  raster: vec4<f32>,   // line spacing px, lines, samples a line, depth (px for a full signal)
  view: vec4<f32>,     // centre km east, km north (of the origin), km a px, black level
  sheet: vec4<f32>,    // the sheet's west km, north km, width km, height km
  spot: vec4<f32>,     // a finger's place km east, km north, how strongly it is keyed in, the alert's glow
  on: vec4<f32>,       // soft ground, the P wave, reduced motion, the phosphor's persistence this frame
  ev: array<vec4<f32>, 8>,   // each quake: seconds since it began (< 0: none), how long its tear runs, depth km, -
  evp: array<vec4<f32>, 8>,  // each quake's epicentre km east, km north, and its fault's way (a unit vector)
  alert: vec4<f32>,          // the alert: its quake's slot (< 0: none), the magnitude estimated, its glow, -
};
@group(0) @binding(0) var<uniform> u: U;

struct VO { @builtin(position) pos: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); return o;
}
fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }

// how far a deflection may go down (-) and up (+), in line spacings beyond the depth: the packing's range
// (a great quake's swing reaches 6.5 line spacings: lines.wgsl)
const BELOW: f32 = 7.0;
const ABOVE: f32 = 7.0;
fn d_range() -> vec2<f32> {
  return vec2<f32>(-BELOW * u.raster.x, u.raster.w + ABOVE * u.raster.x);
}
