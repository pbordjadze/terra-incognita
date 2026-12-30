// The pieces on the black card, as Eggeling and Niemeyer cut them: white paper (matte, its fibre showing
// under the stand's lamps), tin foil (crumpled a little, so its facets each catch the lamps or don't, and a
// piece laid again catches them a little differently), grey paper (the clouds), and the card itself.

struct U { size: vec2<f32>, ppp: f32, exposure: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) paint: vec4<f32>,
  @location(3) more: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) @interpolate(flat) paint: vec4<f32>,
  @location(2) @interpolate(flat) more: vec4<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.paint = v.paint;
  o.more = v.more;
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
fn sq(x: f32) -> f32 { return x * x; }

// paper's fibre: long faint streaks along the sheet and a fine tooth
fn fibre(q: vec2<f32>, seed: f32) -> f32 {
  let streak = vnoise(vec2<f32>(q.x * 0.04, q.y * 0.6) + seed);
  let tooth = vnoise(q * 1.1 + seed * 3.0);
  return (streak - 0.5) * 0.07 + (tooth - 0.5) * 0.05;
}

// crumpled foil: cells a few points across, each a facet tilted its own way; the lamps are high on the
// left, and the stand's lamp moves a hair between exposures as the foil is laid again
fn foil(q: vec2<f32>, seed: f32, lamp: f32) -> f32 {
  let s = q / 5.5;
  let i = floor(s);
  let f = fract(s);
  var best = 9.0;
  var cell = vec2<f32>(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let g = vec2<f32>(f32(x), f32(y));
      let o = vec2<f32>(h2(i + g + seed), h2(i + g + seed + 7.3));
      let d = length(g + o - f);
      if (d < best) { best = d; cell = i + g; }
    }
  }
  let tilt = vec2<f32>(h2(cell + seed * 1.9), h2(cell + seed * 2.7)) - 0.5;
  let n = normalize(vec3<f32>(tilt * 1.3, 1.0));
  let l = normalize(vec3<f32>(-0.35 + lamp, -0.5, 1.0));
  let spec = sq(sq(sq(max(dot(n, l), 0.0))));
  return 0.42 + 0.5 * spec + 0.1 * (h2(cell + seed) - 0.5);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / max(u.ppp, 0.5);
  let seed = i.more.z;
  let kind = i32(i.paint.w + 0.5);
  let lamp = (h2(vec2<f32>(u.exposure, seed)) - 0.5) * 0.04;
  var c = i.paint.rgb;
  if (kind == 0) {
    c = c * (1.0 + fibre(q, seed));
  } else if (kind == 1) {
    c = c * foil(q, seed, lamp);
  } else if (kind == 2) {
    c = c * (1.0 + 1.4 * fibre(q, seed));
  } else {
    // the black card: almost no light comes back, but its tooth and a few fibres do
    let tooth = vnoise(q * 0.9 + seed) * 0.012 + vnoise(q * vec2<f32>(0.02, 0.3) + seed) * 0.01;
    c = vec3<f32>(0.022 + tooth);
  }
  let al = clamp(i.more.w, 0.0, 1.0);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * al, al);
}
