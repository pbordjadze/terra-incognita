// A drawn shape, as the film's cels and décors were made: traced in a strict clear line, then coloured flat.
// A liner (kind 1) is the line itself, even all along; a flat (0) or a dab (2) is a shape's colour, laid in
// one go, its gouache a breath uneven where k.z (the colourist's hand: 0 a cel's even colour, 1 a décor's
// gouache) says. Premultiplied out.
struct U { size: vec2<f32>, boil: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;
struct S {
  @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) w: vec2<f32>,
  @location(3) color: vec4<f32>, @location(4) k: vec4<f32>,
};
struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>, @location(1) len_w: vec4<f32>, @location(2) color: vec4<f32>, @location(3) k: vec4<f32>,
};

fn h1(x: f32) -> f32 { return fract(sin(x * 91.3458) * 47453.5453); }
fn n1(x: f32) -> f32 { let i = floor(x); let f = fract(x); return mix(h1(i), h1(i + 1.0), f * f * (3.0 - 2.0 * f)); }

@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let d = s.b - s.a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-3) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let wm = max(s.w.x, s.w.y);
  let reach = wm * 1.15 + 2.0;
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let along = select(-reach, len + reach, c.x > 0.0);
  let p = s.a + dir * along + nrm * reach * c.y;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.q = vec2<f32>(along, reach * c.y);
  o.len_w = vec4<f32>(len, s.w.x, s.w.y, 0.0);
  o.color = s.color;
  o.k = s.k;
  return o;
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let len = i.len_w.x;
  let t = clamp(i.q.x / max(len, 1e-3), 0.0, 1.0);
  let w = max(mix(i.len_w.y, i.len_w.z, t), 0.4);
  let seed = i.k.y;
  // every kind is a shape with one clean edge, as a drawing traced in a strict clear line and coloured
  // flat: a capsule from a to b, its half-width running from one end to the other
  let x = clamp(i.q.x, 0.0, len);
  var d = length(vec2<f32>(i.q.x - x, i.q.y));
  if (i.k.x > 1.5) {
    // a dab: an oval touch, a little longer than wide
    d = length(vec2<f32>((i.q.x - x) * 1.2, i.q.y));
  }
  let cov = 1.0 - smoothstep(w - 0.6, w + 0.6, d);
  var tone = 1.0;
  if (i.k.x < 0.5 || i.k.x > 1.5) {
    // a colourist's flat: the gouache laid in one go, a breath lighter or darker where the brush went,
    // a little deeper at the edge where the paint dried
    tone = 1.0 + (n1(i.q.x * 0.03 + seed) - 0.5) * 0.035 * i.k.z
         - 0.035 * i.k.z * smoothstep(w * 0.6, w, d);
  }
  let a = clamp(cov, 0.0, 1.0) * i.color.a;
  return vec4<f32>(clamp(i.color.rgb * tone, vec3<f32>(0.0), vec3<f32>(1.0)) * a, a);
}
