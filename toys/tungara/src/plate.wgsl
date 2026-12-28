// The plate developed and printed (plate.rs): the last K flashes' exposures added, each a Kth of the
// light; the film's shoulder; its grain, finer than the exposures; the lens's fall-off at the corners; the
// dawn's first light in the sky behind the bank; a black-and-white print.

struct U {
  size: vec2<f32>,
  k: f32,
  _p: f32,
  grain: f32,
  dawn: f32,
  still: f32,
  ppp: f32,
  sky: f32,
  _a: f32,
  _b: f32,
  _c: f32,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var e0: texture_2d<f32>;
@group(0) @binding(2) var e1: texture_2d<f32>;
@group(0) @binding(3) var e2: texture_2d<f32>;
@group(0) @binding(4) var e3: texture_2d<f32>;
@group(0) @binding(5) var e4: texture_2d<f32>;
@group(0) @binding(6) var e5: texture_2d<f32>;
@group(0) @binding(7) var s: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

fn grey(c: vec4<f32>) -> f32 { return dot(c.rgb, vec3<f32>(0.3333, 0.3334, 0.3333)); }

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let uv = i.uv;
  var e = grey(textureSample(e0, s, uv)) + grey(textureSample(e1, s, uv)) + grey(textureSample(e2, s, uv))
        + grey(textureSample(e3, s, uv)) + grey(textureSample(e4, s, uv)) + grey(textureSample(e5, s, uv));
  e = e / u.k;
  // the dawn behind the bank: no flash's light, the sky itself, rising from the horizon
  let up = clamp((u.sky - uv.y) / max(u.sky, 0.01), 0.0, 1.0);
  e = e + u.dawn * (0.08 + 0.32 * (1.0 - up) * (1.0 - up)) * step(uv.y, u.sky + 0.01);
  // the film: density rises with exposure and saturates (the shoulder)
  var d = 1.0 - exp(-2.4 * e);
  // grain: clumps a little coarser than a point, new each frame of the film
  let px = uv * u.size / max(u.ppp * 0.9, 1.0);
  let g = hash(floor(px) + vec2<f32>(u.grain * 17.0, u.grain * 3.0)) - 0.5;
  let g2 = hash(floor(px * 0.5) + vec2<f32>(u.grain * 5.0, 9.0)) - 0.5;
  d = d + (g * 0.05 + g2 * 0.035) * (0.25 + 2.2 * d * (1.0 - d));
  // the lens: the corners a little darker
  let c = uv - vec2<f32>(0.5, 0.48);
  d = d * (1.0 - 0.55 * dot(c, c));
  // the print: a deep black, the whites just short of the paper's
  var v = clamp(d, 0.0, 1.0);
  v = 0.012 + 0.95 * pow(v, 1.08);
  let tone = vec3<f32>(v * 1.0, v * 0.992, v * 0.975);
  return vec4<f32>(tone, 1.0);
}
