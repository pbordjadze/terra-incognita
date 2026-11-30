// Shared by the sheet's three passes (sheet.rs): the full-screen triangle and the hand's noise.
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
fn hash2(p: vec2<f32>) -> f32 {
  let q = fract(p * vec2<f32>(0.1031, 0.1030));
  let r = q + dot(q, q.yx + 33.33);
  return fract((r.x + r.y) * r.x);
}
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  return noise2(p) * 0.55 + noise2(p * 2.07 + 17.0) * 0.3 + noise2(p * 4.3 + 41.0) * 0.15;
}
// long marks of a stick of charcoal at angle `a`, `l` long and `w` wide (in the units of p)
fn strokes(p: vec2<f32>, a: f32, l: f32, w: f32) -> f32 {
  let c = cos(a); let s = sin(a);
  let q = vec2<f32>(c * p.x + s * p.y, -s * p.x + c * p.y);
  return noise2(vec2<f32>(q.x / l, q.y / w));
}
// the paper's tooth, fixed to the sheet: fine grain and a little fibre
fn tooth(px: vec2<f32>) -> f32 {
  return noise2(px * 0.61) * 0.55 + noise2(px * vec2<f32>(0.11, 0.33) + 5.0) * 0.25 + hash2(floor(px)) * 0.08 + 0.06;
}
