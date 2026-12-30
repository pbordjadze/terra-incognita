// The colourist's dye, painted onto a white sheet the size of the frame (then multiplied over the print): transparent, streaked along the brush, pooling
// darker at the wash's edge where the brush stopped and the dye dried, feathered at its very rim.

struct U { size: vec2<f32>, ppp: f32, frame: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) q: vec2<f32>,
  @location(2) col: vec4<f32>,
  @location(3) s: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) edge: f32,
  @location(2) @interpolate(flat) col: vec3<f32>,
  @location(3) @interpolate(flat) s: vec4<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.q = v.q;
  o.edge = v.col.w;
  o.col = v.col.rgb;
  o.s = v.s;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let s = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2<f32>(1.0, 0.0)), s.x), mix(h2(i + vec2<f32>(0.0, 1.0)), h2(i + vec2<f32>(1.0, 1.0)), s.x), s.y);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let d = vec2<f32>(cos(i.s.z), sin(i.s.z));
  let n = vec2<f32>(-d.y, d.x);
  let q = i.q / u.ppp;
  // the bristles' streaks run along the stroke
  let streak = vnoise(vec2<f32>(dot(q, n) * 0.12, dot(q, d) * 0.01 + i.s.x));
  let blot = vnoise(q * 0.012 + i.s.x * 5.0 + u.frame * 0.37);
  var a = i.s.y * (0.66 + 0.12 * streak + 0.3 * blot);
  // dried darker where the brush stopped, then thin at the very rim
  a = a * (1.0 + 0.4 * smoothstep(0.7, 0.93, i.edge));
  a = a * (1.0 - smoothstep(0.93, 1.0, i.edge) * 0.7);
  let k = clamp(a, 0.0, 1.0);
  return vec4<f32>(i.col * k, k);
}
