// The cards laid on the table: each a quad of its cell on the sheet of cut cards (R the drawing's grey,
// G the card, where the scissors left it). A card's shadow is the same quad offset under the lamps, its
// card blurred a little and darkened.
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var sheet: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

struct V { @location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) k: vec4<f32> };
struct O { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) k: vec4<f32> };

@vertex fn vs_main(v: V) -> O {
  var o: O;
  o.p = vec4<f32>(v.pos.x / u.size.x * 2.0 - 1.0, 1.0 - v.pos.y / u.size.y * 2.0, 0.0, 1.0);
  o.uv = v.uv;
  o.k = v.k;
  return o;
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  // (every sample taken before any branch: the same in every fragment)
  let b = i.k.w;
  let c = textureSample(sheet, smp, i.uv);
  let s1 = textureSample(sheet, smp, i.uv + vec2<f32>(b, 0.0)).g;
  let s2 = textureSample(sheet, smp, i.uv - vec2<f32>(b, 0.0)).g;
  let s3 = textureSample(sheet, smp, i.uv + vec2<f32>(0.0, b)).g;
  let s4 = textureSample(sheet, smp, i.uv - vec2<f32>(0.0, b)).g;
  let shadow = (c.g * 2.0 + s1 + s2 + s3 + s4) / 6.0;
  if (i.k.x > 0.5) {
    return vec4<f32>(0.0, 0.0, 0.0, shadow * i.k.y);
  }
  let g = c.r * i.k.z;
  let a = c.g * i.k.y;
  return vec4<f32>(g * a, g * a, g * a, a);
}
