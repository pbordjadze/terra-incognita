// The painting on the back of the glass: each corner where it lies (px), how early it was laid (its depth:
// the first laid is nearest the glass, so a later coat shows only where nothing was laid before), its flat
// colour. Colours are opaque, as the enamel is.
struct U { size: vec2<f32>, _pad: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) color: vec4<f32> };
@vertex fn vs_main(@location(0) pos: vec2<f32>, @location(1) order: vec2<f32>, @location(2) color: vec4<f32>) -> VO {
  var o: VO;
  let ndc = vec2<f32>(pos.x / u.size.x * 2.0 - 1.0, 1.0 - pos.y / u.size.y * 2.0);
  o.pos = vec4<f32>(ndc, order.x, 1.0);
  o.color = color;
  return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> { return vec4<f32>(i.color.rgb, 1.0); }
