// The plate's emulsion, worked at the light's size (`plate.rs`). Under each grain the light passes the
// grain's dye, through the orange-yellow compensating filter, onto panchromatic silver bromide; the first
// development blackens the negative where it was exposed, and the reversal leaves silver where it was not.
// The silver depends only on the light and the dye, so it is worked here once a light pixel for each of the
// three dyes (r, g, b: orange-red, green, violet), and the plate (`plate.wgsl`) only looks it up per grain.

struct P {
  // screen px wide, high, a grain's size (px), the exposure's gain
  a: vec4<f32>,
  // the plate's number, 0, 0, 0
  b: vec4<f32>,
};
@group(0) @binding(0) var<uniform> pu: P;
@group(0) @binding(1) var light: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

// The band of the scene's light each dye passes to the emulsion (its absorption, sharper than its colour
// seen), weighted by the panchromatic emulsion's keenness, too keen on blue and held back by the
// compensating filter.
const ORANGE: vec3<f32> = vec3<f32>(0.9, 0.1, 0.02);
const GREEN: vec3<f32> = vec3<f32>(0.08, 1.0, 0.08);
const VIOLET: vec3<f32> = vec3<f32>(0.02, 0.08, 0.78);

fn silver(l: vec3<f32>, sens: vec3<f32>) -> f32 {
  let e = dot(l, sens) / dot(sens, vec3<f32>(1.0));
  // first development: the negative's density rises along its curve with the log of the exposure
  let logE = log2(max(e * pu.a.w, 1e-5));
  let neg = 1.0 / (1.0 + exp(-1.45 * (logE + 0.25)));
  // reversal: the silver left is what the first development did not take
  return pow(10.0, -2.0 * (1.0 - neg)) * 0.97 + 0.012;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let dims = vec2<f32>(textureDimensions(light));
  var l = textureLoad(light, vec2<i32>(i.pos.xy), 0).rgb;
  // the lens's fall-off toward the plate's corners
  let q = (i.uv - 0.5) * vec2<f32>(dims.x / dims.y, 1.0);
  l = l * (1.0 - 0.8 * dot(q, q));
  return vec4<f32>(silver(l, ORANGE), silver(l, GREEN), silver(l, VIOLET), 1.0);
}
