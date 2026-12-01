// The raster on the glass: each raster pixel a block of screen pixels, unsmoothed, as a frame buffer of
// the period went to its monitor.

@group(0) @binding(0) var img: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let s = vec2<i32>(textureDimensions(img));
  let p = clamp(vec2<i32>(i.uv * vec2<f32>(s)), vec2<i32>(0), s - vec2<i32>(1));
  return vec4<f32>(textureLoad(img, p, 0).rgb, 1.0);
}
