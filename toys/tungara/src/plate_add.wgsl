// One flash added to the plate (plate.rs): the exposure's grey, blended in at the blend constant's share
// (the plate's older images keep the rest).

@group(0) @binding(0) var ex: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let c = textureSample(ex, s, i.uv);
  let g = dot(c.rgb, vec3<f32>(0.3333, 0.3334, 0.3333));
  return vec4<f32>(g, 0.0, 0.0, 1.0);
}
