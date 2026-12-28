// The paper pass (paper.rs): one exposure's wash and wax sheets laid on the paper. The plate (cel = 0)
// is the whole sheet: paper, the sky's wash and the night's ink, then what was painted; the cel (cel = 1)
// is only what was painted, over the plate.

struct U {
  size: vec2<f32>,
  boil: f32,
  dawn: f32,
  sun: vec2<f32>,
  ground: f32,
  ppp: f32,
  ink: f32,
  inversion: f32,
  cel: f32,
  pad0: f32,
  pad1: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var wash: texture_2d<f32>;
@group(0) @binding(2) var wax: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> VO {
  let p = vec2<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0);
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash(p: vec2<i32>) -> f32 {
  var x = bitcast<u32>(p.x) * 1664525u + bitcast<u32>(p.y) * 1013904223u;
  x = x ^ (x >> 16u);
  x = x * 0x7feb352du;
  x = x ^ (x >> 15u);
  x = x * 0x846ca68bu;
  x = x ^ (x >> 16u);
  return f32(x) / 4294967295.0;
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = vec2<i32>(floor(p));
  let f = fract(p);
  let s = f * f * (3.0 - 2.0 * f);
  let a = hash(i);
  let b = hash(i + vec2<i32>(1, 0));
  let c = hash(i + vec2<i32>(0, 1));
  let d = hash(i + vec2<i32>(1, 1));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// the sky's wash: indigo at the top before dawn going to a morning blue, rose to gold at the horizon,
// warmer near the sun, and a greyer haze under the inversion
fn sky(px: vec2<f32>) -> vec3<f32> {
  let y = clamp(px.y / u.ground, 0.0, 1.0);
  let top = mix(vec3<f32>(0.20, 0.22, 0.46), vec3<f32>(0.52, 0.68, 0.86), u.dawn);
  let low = mix(vec3<f32>(0.92, 0.56, 0.50), vec3<f32>(0.99, 0.86, 0.62), u.dawn);
  var c = mix(top, low, pow(y, 1.7));
  let d = length((px - u.sun) / u.size.x);
  c = mix(c, vec3<f32>(1.0, 0.80, 0.45), exp(-d * 3.2) * (0.35 + 0.4 * u.dawn));
  // the cold air under the inversion holds the valley's haze: a cooler, bluer wash with a darker lid
  // where the haze flattens against the warm air above
  let haze = smoothstep(u.inversion - 8.0 * u.ppp, u.inversion + 8.0 * u.ppp, px.y);
  let lid = exp(-abs(px.y - u.inversion - 6.0 * u.ppp) / (7.0 * u.ppp));
  c = mix(c, c * 0.5 + vec3<f32>(0.30, 0.40, 0.52), haze * 0.42);
  c = c * (1.0 - 0.12 * lid);
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let q = u.ppp;
  // the paper: its fibres and a slow cockle
  let fib = vnoise(px / (2.5 * q) * vec2<f32>(1.0, 0.3)) * 0.5 + vnoise(px / (16.0 * q)) * 0.5;
  let paper = vec3<f32>(0.965, 0.935, 0.865) * (0.95 + 0.07 * fib);
  let grain = hash(vec2<i32>(px));
  let bloom = vnoise(px / (34.0 * q) + vec2<f32>(7.0, 3.0));

  // what was painted: the wash, pooling darker at its edges (it dries to a rim)
  let w = textureSample(wash, samp, i.uv);
  let r = 3.0 * q / u.size;
  let around = (textureSample(wash, samp, i.uv + vec2<f32>(r.x, 0.0)).a
    + textureSample(wash, samp, i.uv - vec2<f32>(r.x, 0.0)).a
    + textureSample(wash, samp, i.uv + vec2<f32>(0.0, r.y)).a
    + textureSample(wash, samp, i.uv - vec2<f32>(0.0, r.y)).a) * 0.25;
  let edge = clamp((w.a - around) * 2.0, 0.0, 1.0);
  let pig = w.rgb / max(w.a, 0.001);
  let strength = clamp(w.a * (0.80 + 0.22 * bloom + 0.10 * grain) * (1.0 + 0.9 * edge), 0.0, 1.0);
  // a pigment laid on paper multiplies it: thin where the brush ran dry
  let painted = paper * mix(vec3<f32>(1.0), pig * (1.0 - 0.25 * edge), strength);

  // the wax: crayon catches only the tooth of the paper, more of it the harder it was pressed
  let k = textureSample(wax, samp, i.uv);
  let tooth = vnoise(px / (1.3 * q) + vec2<f32>(u.boil * 17.0, u.boil * 5.0)) * 0.6
    + vnoise(px / (4.0 * q) + vec2<f32>(u.boil * 3.0, 0.0)) * 0.4;
  let press = k.a;
  let cov = smoothstep(0.66 - 0.6 * press, 0.86 - 0.6 * press, tooth) * step(0.02, press);
  let crayon = k.rgb / max(k.a, 0.001);

  var col: vec3<f32>;
  if (u.cel < 0.5) {
    // the plate: paper, the sky's wash above the horizon and the field's below
    var base = paper;
    if (px.y < u.ground) {
      let s = 0.74 * (0.92 + 0.14 * bloom + 0.08 * grain);
      base = paper * mix(vec3<f32>(1.0), sky(px), s);
      // the night's black ink over the top of the sky, lifting as the dawn comes
      let y = px.y / u.ground;
      let ink = clamp(u.ink * pow(1.0 - y, 1.2) * (0.9 + 0.25 * bloom), 0.0, 1.0);
      base = base * mix(vec3<f32>(1.0), vec3<f32>(0.10, 0.11, 0.26), ink);
    } else {
      let g = mix(vec3<f32>(0.42, 0.40, 0.33), vec3<f32>(0.62, 0.58, 0.38), u.dawn);
      base = paper * mix(vec3<f32>(1.0), g, 0.8 * (0.85 + 0.3 * bloom));
    }
    col = mix(base, painted, strength);
  } else {
    // the cel: only what is painted on it, over the plate (premultiplied)
    let paint = paper * pig * (1.0 - 0.25 * edge);
    let a = cov + strength * (1.0 - cov);
    return vec4<f32>(crayon * cov + paint * strength * (1.0 - cov), a);
  }
  // the ink and the wash run off the wax: the crayon shows through, bright
  col = mix(col, crayon, cov);
  return vec4<f32>(col, 1.0);
}
