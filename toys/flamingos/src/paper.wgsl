// The paper and its washes drying (`tex`: the washes laid this drawing, each pixel the most pigment any
// brushful left there, as absorbance at a quarter scale). What comes from the process, not a filter:
//   the rim: a wash dries from its edge, and the water running out to the edge carries pigment with it,
//     so every pool of colour dries darker at its rim (the pigment here against its own neighbourhood);
//   the tooth: a heavy cold-pressed sheet, its pits holding more pigment than its peaks (granulation);
//   the flow: a wash is never quite even, a little more pigment where the brush was fuller;
//   the sheet: each drawing a new sheet (p0.x its seed), its tooth its own.
// p0.y: pixels a point.

fn absorb(uv: vec2<f32>) -> vec3<f32> {
  return textureSampleLevel(tex, samp, uv, 0.0).rgb * 4.0;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.y, 1.0);
  let sd = u.p0.x;
  // the wash's edge: water creeps along the paper's fibres, so no rim is a clean curve
  let tp0 = px / ppp;
  let warp = vec2<f32>(noise2(tp0 * 0.11 + vec2<f32>(sd * 3.1, 1.0)) - 0.5, noise2(tp0 * 0.11 + vec2<f32>(7.0, sd * 2.3)) - 0.5) * 3.2
           + vec2<f32>(noise2(tp0 * 0.45 + vec2<f32>(sd, 3.0)) - 0.5, noise2(tp0 * 0.45 + vec2<f32>(5.0, sd)) - 0.5) * 1.2;
  let uv = (px + warp * ppp) / size;
  let a = absorb(uv);
  // the rim: the pigment against its neighbours a few points off
  var near = vec3<f32>(0.0);
  for (var i = 0; i < 8; i = i + 1) {
    let ang = f32(i) * 0.785398 + 0.3;
    let d = vec2<f32>(cos(ang), sin(ang)) * 3.2 * ppp / size;
    near = near + absorb(uv + d);
  }
  near = near / 8.0;
  let rim = max(a - near, vec3<f32>(0.0));
  // the paper's tooth (fixed to this sheet) and the wash's flow
  let tp = px / ppp;
  let tooth = noise2(tp * 0.9 + vec2<f32>(sd * 13.0, sd * 7.0)) * 0.6
            + noise2(tp * 0.31 + vec2<f32>(sd * 3.0, sd * 17.0)) * 0.4;
  let flow = noise2(tp * 0.035 + vec2<f32>(sd * 1.7, 4.0)) - 0.5;
  let pig = a * (1.0 + 0.18 * flow) * (0.72 + 0.56 * (1.0 - tooth)) + rim * 2.2;
  // the paper itself, warm white, its tooth catching the light
  let paper = vec3<f32>(0.985, 0.976, 0.952) * (0.985 + 0.03 * tooth);
  let col = paper * exp(-pig);
  return vec4<f32>(col, 1.0);
}
