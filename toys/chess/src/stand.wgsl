// The cards laid on the table: each a quad of its cell on the sheet of cut cards (RGB the painting, A the
// card, where the scissors left it). A card's shadow is the same quad offset under the lamps, its card
// blurred and darkened. A card is board with a thickness: on the side away from the lamp its cut edge
// shows, the grey-brown core of the board under its white face.
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var sheet: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

struct V {
  @location(0) pos: vec2<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) k: vec4<f32>,
  @location(3) e: vec2<f32>,
};
struct O {
  @builtin(position) p: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) k: vec4<f32>,
  @location(2) e: vec2<f32>,
};

@vertex fn vs_main(v: V) -> O {
  var o: O;
  o.p = vec4<f32>(v.pos.x / u.size.x * 2.0 - 1.0, 1.0 - v.pos.y / u.size.y * 2.0, 0.0, 1.0);
  o.uv = v.uv;
  o.k = v.k;
  o.e = v.e;
  return o;
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  // (every sample taken before any branch: the same in every fragment)
  let b = i.k.w;
  let c = textureSample(sheet, smp, i.uv);
  let s1 = textureSample(sheet, smp, i.uv + vec2<f32>(b, 0.0)).a;
  let s2 = textureSample(sheet, smp, i.uv - vec2<f32>(b, 0.0)).a;
  let s3 = textureSample(sheet, smp, i.uv + vec2<f32>(0.0, b)).a;
  let s4 = textureSample(sheet, smp, i.uv - vec2<f32>(0.0, b)).a;
  // a little farther from the lamp: where the card ends there first, its cut edge shows (the side the
  // lamp leaves in shade)
  let face = textureSample(sheet, smp, i.uv - i.e).a;
  let shadow = (c.a * 2.0 + s1 + s2 + s3 + s4) / 6.0;
  if (i.k.x > 0.5) {
    // a warm, soft shadow (the lamps are tungsten): brown-black, not grey
    let a = shadow * i.k.y;
    return vec4<f32>(vec3<f32>(0.10, 0.06, 0.03) * a, a);
  }
  let a = c.a * i.k.y;
  let edge = clamp(c.a - face, 0.0, 1.0);
  let col = mix(c.rgb * i.k.z, vec3<f32>(0.50, 0.44, 0.37), edge);
  return vec4<f32>(col * a, a);
}
