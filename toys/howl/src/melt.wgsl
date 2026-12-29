// The heat gun between two frames: the last frame's wax figures softened, run a little and mostly lifted
// off, so the next can be painted where they were (what's left shows as the ghost of the last frame).
struct M { size: vec2<f32>, frame: f32, keep: f32 };
@group(0) @binding(0) var<uniform> u: M;
@group(0) @binding(1) var last: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let t = 1.0 / u.size;
  // where the molten wax runs this frame: a slow field, never the same twice
  let f = vec2(noise2(px / 23.0 + vec2(u.frame * 0.37, 0.0)), noise2(px / 23.0 + vec2(5.1, u.frame * 0.29))) - 0.5;
  let uv = i.uv + f * t * 0.9;
  let c = textureSampleLevel(last, samp, uv, 0.0) * 0.4
    + (textureSampleLevel(last, samp, uv + vec2(t.x * 1.5, 0.0), 0.0)
     + textureSampleLevel(last, samp, uv - vec2(t.x * 1.5, 0.0), 0.0)
     + textureSampleLevel(last, samp, uv + vec2(0.0, t.y * 1.5), 0.0)
     + textureSampleLevel(last, samp, uv - vec2(0.0, t.y * 1.5), 0.0)) * 0.15;
  var o = c * u.keep;
  // a film too thin to see is lifted off with the rest
  if (o.a < 0.015) { o = vec4(0.0); }
  return o;
}
