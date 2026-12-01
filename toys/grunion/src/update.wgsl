// The hand between two exposures (sheet.rs): charcoal on where the drawing darkens, the eraser where it
// has grown lighter since the last exposure (never clean: a ghost stays, smeared round the stroke), and
// the slow fade of everything else.
struct H { seed: f32, ghost: f32, accept: f32, relax: f32 };
@group(0) @binding(0) var<uniform> h: H;
@group(0) @binding(1) var sheet: texture_2d<f32>;
@group(0) @binding(2) var want: texture_2d<f32>;
@group(0) @binding(3) var was: texture_2d<f32>;

fn at(t: texture_2d<f32>, p: vec2<i32>) -> vec3<f32> {
  let d = vec2<i32>(textureDimensions(t)) - 1;
  return textureLoad(t, clamp(p, vec2<i32>(0), d), 0).xyz;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let ip = vec2<i32>(i.pos.xy);
  let px = i.pos.xy;
  let c = at(sheet, ip);
  let w = at(want, ip);
  let wp = at(was, ip);
  let r = hash2(px + vec2<f32>(h.seed * 13.17, h.seed * 7.71));
  let tt = tooth(px);
  // charcoal catches the tooth's peaks first, then fills
  let take = clamp(h.accept * (0.45 + 0.8 * tt) + 0.25 * (r - 0.5), 0.05, 1.0);
  let drawn = c + (w - c) * take;
  // the eraser: lifts most of it, and drags a little of what it lifted round the stroke
  let round = (at(sheet, ip + vec2<i32>(2, 0)) + at(sheet, ip - vec2<i32>(2, 0)) + at(sheet, ip + vec2<i32>(0, 2)) + at(sheet, ip - vec2<i32>(0, 2))) * 0.25;
  let g = clamp(h.ghost + 0.2 * (r - 0.5), 0.05, 0.9);
  let rubbed = w + (mix(c, round, 0.35) - w) * vec3<f32>(g, g * 1.25, g * 1.25);
  let faded = w + (c - w) * h.relax;
  var o = c;
  for (var k = 0; k < 3; k = k + 1) {
    if (w[k] > c[k] + 0.012) {
      o[k] = drawn[k];
    } else if (w[k] < wp[k] - 0.02 && c[k] > w[k]) {
      o[k] = rubbed[k];
    } else if (c[k] > w[k]) {
      o[k] = faded[k];
    }
  }
  // charcoal laid over pastel buries it
  let buried = clamp((o.x - c.x) * 1.6, 0.0, 1.0);
  o.y = o.y * (1.0 - buried);
  o.z = o.z * (1.0 - buried);
  return vec4<f32>(clamp(o, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
