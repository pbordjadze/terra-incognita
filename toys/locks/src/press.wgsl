// The press: the cut-outs (cut.wgsl) printed as an Épinal sheet. First the key block: a black line
// wherever one piece meets another, and the marks cut inside each, pulled on the hand press a little
// uneven. Then the four stencils, one colour each (red, blue, yellow, brown), every one laid a little off
// the key block and brushed through with a round brush, so the colour stops at the stencil's knife edge,
// not at the line, and pools and thins under the brush. Where two colours overlap they mix (blue over
// yellow, the greens). Night lays a dark wash over it all but the lamps.
// The sheet's pixel holds: r = material / 15, g = shade, b = piece (hashed), a = cut marks.
// p0, p1: each stencil's offset in pixels (red, blue, yellow, brown); u.scale is points to pixels;
// u.center.x the night.

fn sheet(px: vec2<f32>) -> vec4<f32> { return textureSampleLevel(tex, samp, px / u.size, 0.0); }

fn mat_of(v: vec4<f32>) -> i32 { return i32(round(v.r * 15.0)); }

// how much of each colour (red, blue, yellow, brown) the material takes, by its shade
fn plates(m: i32, sh: f32) -> vec4<f32> {
  switch m {
    case 1: { return vec4<f32>(0.0, 0.5 * sh, 0.0, 0.0); }
    case 2: { return vec4<f32>(0.0, 0.62 * sh, 0.72, 0.0); }
    case 3: { return vec4<f32>(0.0, 0.0, 0.28 * sh, 0.18 * sh); }
    case 4: { return vec4<f32>(0.0, 0.08, 0.3, 0.55 * sh); }
    case 5: { return vec4<f32>(0.0, 0.25 + 0.7 * sh, 0.0, 0.0); }
    case 6: { return vec4<f32>(0.0, 0.18, 0.0, 0.0); }
    case 7: { return vec4<f32>(0.0, 0.0, 0.3, 0.85 * sh); }
    case 8: { return vec4<f32>(0.92 * sh, 0.0, 0.05, 0.0); }
    case 9: { return vec4<f32>(0.0, 0.0, 0.92 * sh, 0.0); }
    case 10: { return vec4<f32>(0.0, 0.05, 0.45, 0.75 * sh); }
    case 11: { return vec4<f32>(0.0, 0.8 * sh, 0.9, 0.08); }
    case 12: { return vec4<f32>(0.0, 0.0, 0.5 * sh, 0.6); }
    case 13: { return vec4<f32>(0.3 * (1.0 - sh), 0.0, 1.0, 0.0); }
    case 14: { return vec4<f32>(0.3 * sh, 0.0, 1.0, 0.0); }
    case 15: { return vec4<f32>(0.0, 0.3, 0.0, 0.25); }
    default: { return vec4<f32>(0.0); }
  }
}

fn plate_at(px: vec2<f32>, off: vec2<f32>, k: f32) -> vec4<f32> {
  // the stencil's knife edge wanders a little from the key block's
  let w = vec2<f32>(noise2(px * 0.011 / k + 3.0), noise2(px * 0.011 / k + 9.0)) - 0.5;
  let v = sheet(px + off + w * 1.6 * k);
  return plates(mat_of(v), v.g);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = max(u.scale, 1.0);
  let here = sheet(px);
  let m = mat_of(here);
  // the key block: an edge wherever the piece changes, a line about a point and a half wide
  let w = 1.15 * k;
  var edge = 0.0;
  for (var i = 0; i < 4; i = i + 1) {
    let a = f32(i) * 1.5707963 + 0.4;
    let o = sheet(px + vec2<f32>(cos(a), sin(a)) * w);
    if (mat_of(o) != m || abs(o.b - here.b) > 0.02) { edge = 1.0; }
  }
  var ink = max(edge, here.a);
  // the block pulled by hand: ink thinner in places, the paper's tooth showing through
  let tooth = noise2(px * 0.45 / k);
  let pull = 0.82 + 0.25 * noise2(px * 0.004 / k + 17.0);
  ink = clamp(ink * pull - step(0.86, tooth) * 0.5, 0.0, 1.0);
  // the paper
  let fibre = noise2(px * vec2<f32>(0.6, 0.08) / k) * 0.5 + noise2(px * 0.2 / k) * 0.5;
  var c = vec3<f32>(0.955, 0.925, 0.835) * (0.965 + 0.05 * fibre);
  // the stencils, each from its own place, brushed through
  let red = plate_at(px, vec2<f32>(u.p0.x, u.p0.y), k).x;
  let blue = plate_at(px, vec2<f32>(u.p0.z, u.p0.w), k).y;
  let yellow = plate_at(px, vec2<f32>(u.p1.x, u.p1.y), k).z;
  let brown = plate_at(px, vec2<f32>(u.p1.z, u.p1.w), k).w;
  // a round brush dabbed through the stencil: swirls of more and less
  let q = px / k;
  let swirl = noise2(q * 0.09 + vec2<f32>(noise2(q * 0.03) * 3.0, 0.0));
  let dab = 0.72 + 0.38 * swirl + 0.08 * noise2(q * 0.7);
  let RED = vec3<f32>(0.84, 0.17, 0.14);
  let BLUE = vec3<f32>(0.17, 0.33, 0.63);
  let YELLOW = vec3<f32>(0.98, 0.79, 0.2);
  let BROWN = vec3<f32>(0.56, 0.33, 0.16);
  c = c * mix(vec3<f32>(1.0), YELLOW, clamp(yellow * dab, 0.0, 1.0));
  c = c * mix(vec3<f32>(1.0), BLUE, clamp(blue * (dab * 0.95 + 0.05), 0.0, 1.0));
  c = c * mix(vec3<f32>(1.0), BROWN, clamp(brown * dab, 0.0, 1.0));
  c = c * mix(vec3<f32>(1.0), RED, clamp(red * dab, 0.0, 1.0));
  c = mix(c, vec3<f32>(0.1, 0.085, 0.08), ink);
  // night: a dark blue wash brushed over the sheet, the lamps left bright
  let night = u.center.x;
  let lamp = select(0.0, 1.0, m == 14);
  c = c * mix(vec3<f32>(1.0), vec3<f32>(0.3, 0.36, 0.56) * (0.9 + 0.15 * swirl), night * (1.0 - lamp));
  return vec4<f32>(c, 1.0);
}
