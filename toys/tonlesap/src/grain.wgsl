// The plate's colour screen, made once a plate: potato-starch grains dyed orange-red, green and violet, mixed
// and dusted on the glass, rolled flat so each presses against its neighbours, the last gaps stopped with
// lampblack. Some clumping of one colour is inevitable, and the clumps are what the eye sees.
// Each screen pixel gets the grain it lies in: the way to the grain's middle (px, packed), its dye and a
// small difference in how deeply it took the dye, and whether it is lampblack between grains.

struct G {
  // screen px wide, high, a grain's size (px), the plate's number
  a: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: G;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7)) + g.a.w * 17.31) * 43758.5453); }
fn n2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), w.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), w.x), w.y);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let c = g.a.z;
  let p = i.uv * g.a.xy / c;
  let cell = floor(p);
  var d1 = 9.0;
  var d2 = 9.0;
  var best = vec2<f32>(0.0);
  var id = vec2<f32>(0.0);
  for (var y = -1; y <= 1; y = y + 1) {
    for (var x = -1; x <= 1; x = x + 1) {
      let n = cell + vec2<f32>(f32(x), f32(y));
      // grains graded but not equal: some larger, pressed into polygons by the rolling
      let m = n + vec2<f32>(0.5) + 0.8 * (vec2<f32>(h2(n), h2(n + 31.7)) - 0.5);
      let w = 0.8 + 0.4 * h2(n + 7.3);
      let d = length(p - m) / w;
      if (d < d1) { d2 = d1; d1 = d; best = m; id = n; } else if (d < d2) { d2 = d; }
    }
  }
  // lampblack in the narrow gaps between pressed grains
  let gap = select(1.0, 0.0, d2 - d1 < 0.13);
  // the dyes in three equal parts, but mixing and dusting are never perfect: grains of one colour gather in
  // clumps a few grains across, and the clumps are what the eye sees (each dye has its own slow field of
  // where it gathered; a grain takes the dye whose field is strongest there, give or take its own chance)
  let q = id * 0.24;
  // the mix was never even over the whole plate: here the dyes are well shuffled, there they lie in patches
  // (a grain's own chance against its dye's gathering)
  let shuffled = mix(0.5, 1.0, n2(id * 0.025 + 3.0));
  let fo = n2(q) + 0.5 * n2(q * 2.1 + 5.0);
  let fg = n2(q + 17.0) + 0.5 * n2(q * 2.1 + 23.0);
  let fv = n2(q + 41.0) + 0.5 * n2(q * 2.1 + 59.0);
  let jo = fo + shuffled * h2(id + 3.3);
  let jg = fg + shuffled * h2(id + 4.4);
  let jv = fv + shuffled * h2(id + 5.5);
  let dye = select(select(2.0, 1.0, jg >= jv), 0.0, jo >= jg && jo >= jv);
  let deep = h2(id + 71.0);
  let off = (best - p) * c / (4.0 * c) + 0.5;
  return vec4<f32>(off, (dye + 0.1 + 0.8 * deep) / 3.0, gap);
}
