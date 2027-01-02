// The rostrum camera over the table: the painted background on the bottom, the held cel (the tiles at
// rest, the chalk) on it and the action cel (the players, a tile on its way) on top, under the glass; each
// cel a little grey, its pegs never quite in the same place twice, a speck of dust; the paint's grain on the
// background and the flat colour's unevenness on the cels. Then the print: grain each frame, the lights'
// flicker when the voltage dips, their fall-off at the corners.

struct U {
  size: vec2<f32>, ppp: f32, srgb: f32,
  jit_h: vec2<f32>, jit_a: vec2<f32>,
  // exposure, frame, drawing, still
  print: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var bg: texture_2d<f32>;
@group(0) @binding(2) var held: texture_2d<f32>;
@group(0) @binding(3) var act: texture_2d<f32>;
@group(0) @binding(4) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn lin(c: vec3<f32>) -> vec3<f32> {
  return select(c / 12.92, pow((c + vec3(0.055)) / 1.055, vec3(2.4)), c > vec3(0.04045));
}

// one cel over what is under it: the acetate's own grey over everything, the cel's paint over that
fn cel(under: vec3<f32>, c: vec4<f32>, px: vec2<f32>, seed: f32) -> vec3<f32> {
  var col = under * vec3<f32>(0.976, 0.978, 0.984);
  // flat paint laid with a brush behind the line: a faint unevenness in the colour, never in the ink
  let lum = dot(c.rgb, vec3(0.3, 0.59, 0.11)) / max(c.a, 1e-3);
  let streak = noise2(vec2(px.x * 0.018 + px.y * 0.006, px.y * 0.05) / u.ppp + vec2(seed * 0.0)) - 0.5;
  let paint = c.rgb * (1.0 + select(0.0, streak * 0.05, lum > 0.28));
  col = paint + col * (1.0 - c.a);
  return col;
}

fn dust(px: vec2<f32>, seed: f32) -> f32 {
  let cell = floor(px / (3.0 * u.ppp));
  let h = hash2(cell + vec2(seed * 13.7, seed * 7.1));
  return select(1.0, 0.55, h > 0.99985);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let still = u.print.w;
  // the painted background: the paper's tooth under the paint
  var col = textureSample(bg, samp, i.uv).rgb;
  let tooth = noise2(px / (1.6 * u.ppp)) - 0.5;
  let wash = noise2(px / (60.0 * u.ppp)) - 0.5;
  col = col * (1.0 + tooth * 0.07 + wash * 0.06);
  let h = textureSample(held, samp, i.uv + u.jit_h / u.size);
  col = cel(col, h, px, 1.0);
  let a = textureSample(act, samp, i.uv + u.jit_a / u.size);
  col = cel(col, a, px, 2.0);
  col = col * dust(px, u.print.z) * dust(px + vec2(911.0), 3.0);
  // the print
  let frame = u.print.y * (1.0 - still);
  let grain = hash2(floor(px / (1.4 * u.ppp)) + vec2(frame * 1.37, frame * 0.71)) - 0.5;
  col = col * (1.0 + grain * 0.06);
  let d = (i.uv - vec2(0.5)) * vec2(1.0, u.size.y / max(u.size.x, 1.0)) ;
  let fall = 1.0 - 0.07 * dot(d, d);
  col = col * u.print.x * fall;
  // the print's colour: blacks lifted a little, warmed
  col = col * 0.95 + vec3<f32>(0.03, 0.02, 0.012);
  col = clamp(col, vec3(0.0), vec3(1.0));
  if (u.srgb > 0.5) { col = lin(col); }
  return vec4<f32>(col, 1.0);
}
