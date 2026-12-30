// The set as last photographed, laid under the cel (the cel is painted over it).
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  return vec4<f32>(textureSampleLevel(tex, samp, px / u.size, 0.0).rgb, 1.0);
}
