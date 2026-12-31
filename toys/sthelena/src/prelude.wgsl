// What both of St Helena's passes share: the full-screen triangle and the painter's noise.
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}
// smoothstep that runs either way (Metal leaves a falling one undefined).
fn ss(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
fn hash2(p: vec2<f32>) -> f32 {
  let q = fract(p * vec2<f32>(0.1031, 0.1030));
  let r = q + dot(q, q.yx + 33.33);
  return fract((r.x + r.y) * r.x);
}
fn hash22(p: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(hash2(p), hash2(p + vec2<f32>(17.3, 41.9)));
}
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5;
  var s = 0.0;
  var q = p;
  for (var i = 0; i < 4; i = i + 1) {
    s = s + a * noise2(q);
    q = q * 2.03 + vec2<f32>(5.2, 1.3);
    a = a * 0.5;
  }
  return s;
}
// A brush's drag: noise long along the stroke `dir` and short across it, so a field of colour reads as
// strokes of a wide, worn brush.
fn bristle(p: vec2<f32>, dir: vec2<f32>, len: f32, wid: f32) -> f32 {
  let d = normalize(dir);
  let q = vec2<f32>(dot(p, d) / len, dot(p, vec2<f32>(-d.y, d.x)) / wid);
  return noise2(q) * 0.65 + noise2(q * vec2<f32>(0.5, 3.1) + 7.7) * 0.35;
}
