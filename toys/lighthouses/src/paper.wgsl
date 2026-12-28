// The stand under the camera: gouache-painted sheets, cut and laid in order, tissue over them, and the
// lamps' light. Each piece's paint moves with it (`sheet`); a fan's `edge` runs from 1 at its middle to 0
// at its rim, where a tissue tears and a light fades. Output is premultiplied: a light is added (alpha 0).

struct U { size: vec2<f32>, ppp: f32, drawing: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) colour: vec4<f32>,
  @location(3) look: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) colour: vec4<f32>,
  @location(2) @interpolate(flat) look: vec3<f32>,
  @location(3) edge: f32,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.colour = v.colour;
  o.look = v.look.xyz;
  o.edge = v.look.w;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let s = f * f * (3.0 - 2.0 * f);
  let a = h2(i);
  let b = h2(i + vec2<f32>(1.0, 0.0));
  let c = h2(i + vec2<f32>(0.0, 1.0));
  let d = h2(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}
fn fbm(q: vec2<f32>) -> f32 {
  return 0.55 * vnoise(q) + 0.3 * vnoise(q * 2.13 + 5.1) + 0.15 * vnoise(q * 4.7 + 1.3);
}

// gouache laid with a flat brush: strokes along `dir`, a little thicker paint at each stroke's edge
fn brushed(q: vec2<f32>, seed: f32, along: f32, across: f32) -> f32 {
  let s = vec2<f32>(q.x / along, q.y / across);
  let n = vnoise(s + seed) - 0.5;
  let fine = vnoise(vec2<f32>(q.x * 0.35, q.y * 1.7) + seed * 3.0) - 0.5;
  return n * 0.09 + fine * 0.035;
}

// the paper's tooth, the same under every paint
fn tooth(q: vec2<f32>) -> f32 { return (vnoise(q * 1.3) - 0.5) * 0.035 + (h2(floor(q * 1.7)) - 0.5) * 0.02; }

// courses of cut stone: a row a few points high, joints staggered row by row
fn stone(q: vec2<f32>, seed: f32) -> f32 {
  let row = floor(q.y / 5.0);
  let yy = abs(fract(q.y / 5.0) - 0.5) * 5.0;
  let xx = abs(fract((q.x + row * 3.7 + seed) / 8.5) - 0.5) * 8.5;
  let joint = max(1.0 - smoothstep(0.25, 0.75, 2.5 - yy), 1.0 - smoothstep(0.25, 0.75, 4.25 - xx));
  let block = (h2(vec2<f32>(row, floor((q.x + row * 3.7 + seed) / 8.5))) - 0.5) * 0.08;
  return block - joint * 0.12;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  let fc = i.pos.xy / u.ppp;
  let kind = i32(i.look.x + 0.5);
  let paint = i.look.y;
  let seed = i.look.z;
  var rgb = i.colour.rgb;
  var a = i.colour.a;
  // the camera's grain, new each drawing
  let grain = (h2(floor(i.pos.xy / max(1.0, u.ppp * 0.7)) + fract(u.drawing * 0.618) * 31.0) - 0.5) * 0.035;
  if (kind == 1) {
    return vec4<f32>(rgb * a, a);
  }
  if (kind == 3) {
    let e = clamp(i.edge, 0.0, 1.0);
    let f = e * e * (0.35 + 0.65 * e);
    return vec4<f32>(rgb * a * f, 0.0);
  }
  if (kind == 2) {
    // torn tissue: ragged at the rim, fibres in it, thinner here and there
    let e = clamp(i.edge, 0.0, 1.0);
    let tear = 0.1 + 0.3 * fbm(q * 0.045 + seed);
    let torn = smoothstep(tear, tear + 0.05, e);
    let fibre = vnoise(vec2<f32>(q.x * 0.6, q.y * 0.08) + seed) * vnoise(q * 0.21 + seed * 2.0);
    let thin = 0.75 + 0.35 * fbm(q * 0.02 + seed * 1.7) + 0.25 * fibre;
    let k = a * torn * thin;
    return vec4<f32>((rgb + grain) * k, k);
  }
  var shade = tooth(q) + grain;
  if (kind == 0) {
    shade += brushed(q, seed, 22.0, 6.0) * paint;
  } else if (kind == 4) {
    shade += stone(q, seed) * paint + brushed(q, seed, 9.0, 20.0) * 0.6;
  } else if (kind == 5) {
    shade += brushed(fc + vec2<f32>(seed * 17.0, 0.0), seed, 40.0, 2.2) * 1.4 * paint;
  } else if (kind == 6) {
    shade += brushed(fc, seed, 55.0, 14.0) * 0.6 * paint;
  }
  rgb = clamp(rgb * (1.0 + shade * 1.6) + shade * 0.12, vec3<f32>(0.0), vec3<f32>(1.0));
  return vec4<f32>(rgb * a, a);
}
