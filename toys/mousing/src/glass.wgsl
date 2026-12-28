// The animation table and the camera over it: the wool (`tex`, premultiplied, its alpha the wool's
// cover) lies on a sheet of glass a little above a painted card, lit from above and to one side, and a
// camera looks straight down at it, a frame at a time, on colour negative. What comes from the process:
//   the card: under the glass, the snow (or the bare ground) painted on card, its fibres faintly mottled;
//     the wool on the glass above it throws a soft shadow on it, offset away from the lamp (the gap)
//   the wool: dense where it is thick, translucent at its loose fibres, which the side light catches
//   the glass: dust and a stray fibre that lie on it shot after shot, and the lamp's sheen in one corner
//   the camera: each frame its own exposure (p1.w), the film's grain new each frame, the gate's weave (p0.xy)
//   the light: p0.w, dimmed as the round's dusk comes, raised a touch at a catch
// p0.z: frame number; p1.x: pixels a point; p1.y: 1 snow, 0 bare ground; p1.z: 1 for Reduce Motion.

fn card(px: vec2<f32>, ppp: f32, snow: f32) -> vec3<f32> {
  let q = px / ppp;
  let m = noise2(q * 0.035) * 0.55 + noise2(q * 0.11 + vec2<f32>(7.0, 3.0)) * 0.3 + noise2(q * 0.6) * 0.15;
  let snowc = mix(vec3<f32>(0.80, 0.85, 0.93), vec3<f32>(0.95, 0.96, 0.98), m);
  let bare = mix(vec3<f32>(0.42, 0.36, 0.26), vec3<f32>(0.58, 0.5, 0.34), m);
  return mix(bare, snowc, snow);
}

fn wool_at(p: vec2<f32>) -> vec4<f32> {
  return textureSample(tex, samp, p / u.size);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.z;
  let frame = u.p0.z;
  let q = px + u.p0.xy;
  var col = card(q, ppp, u.p1.y);

  // the wool's shadow on the card, from a lamp above and to the upper left
  let off = vec2<f32>(2.2, 2.8) * ppp;
  var sh = 0.0;
  for (var i = 0; i < 5; i = i + 1) {
    let a = f32(i) * 1.2566;
    sh = sh + wool_at(q - off + vec2<f32>(cos(a), sin(a)) * 1.6 * ppp).a;
  }
  col = col * (1.0 - 0.2 * sh / 5.0);

  // the wool itself, and the side light through its loose fibres and on its lit edges
  let w = wool_at(q);
  col = col * (1.0 - w.a) + w.rgb;
  let lit = wool_at(q - vec2<f32>(1.0, 1.3) * ppp).a;
  let edge = clamp(w.a - lit, 0.0, 1.0);
  col = col + vec3<f32>(0.16, 0.14, 0.1) * edge;
  let wisp = w.a * (1.0 - w.a) * 4.0;
  col = col + vec3<f32>(0.05, 0.05, 0.045) * wisp;

  // dust on the glass: the same specks every frame
  let cell = floor(px / (26.0 * ppp));
  let h = hash2(cell + vec2<f32>(3.1, 9.7));
  if (h > 0.93) {
    let at = (cell + vec2<f32>(hash2(cell + 1.3), hash2(cell + 2.7))) * 26.0 * ppp;
    let d = length(px - at) / (0.9 * ppp);
    col = col * (1.0 - 0.18 * clamp(1.5 - d, 0.0, 1.0));
  }
  // the lamp's sheen on the glass, upper left
  let uv = px / size;
  let sheen = clamp(1.0 - length((uv - vec2<f32>(0.08, 0.04)) * vec2<f32>(1.0, 0.55)) * 3.2, 0.0, 1.0);
  col = col + vec3<f32>(0.05, 0.05, 0.05) * sheen * sheen;

  // the exposure, and the lamps' pool falling off to the corners
  let pool = length((uv - vec2<f32>(0.48, 0.46)) * vec2<f32>(1.0, 0.6));
  let light = u.p0.w * u.p1.w;
  col = col * light * (1.0 - 0.28 * pool * pool);
  // as the light goes, the picture goes blue
  let dusk = clamp(1.0 - u.p0.w, 0.0, 1.0);
  col = col * mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.62, 0.72, 1.0), dusk * 0.7);

  // colour negative printed: a soft shoulder, warm highlights, a little cyan in the shadows
  col = col / (1.0 + 0.35 * col);
  col = col * 1.3;
  let l = dot(col, vec3<f32>(0.3, 0.55, 0.15));
  col = col + vec3<f32>(0.025, 0.01, -0.02) * l - vec3<f32>(0.015, -0.005, -0.02) * (1.0 - l) * 0.5;

  // grain, new each frame
  let gcell = floor(px / (1.3 * ppp));
  let g = hash2(gcell + vec2<f32>(frame * 7.13, frame * 3.31)) + hash2(gcell * 1.7 + vec2<f32>(frame * 1.9, 0.0)) - 1.0;
  col = col + vec3<f32>(g * 0.035 * (1.0 - 0.6 * still));

  // the projector's vignette
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.25;
  col = col * (1.0 - 0.3 * vig * vig * vig);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
