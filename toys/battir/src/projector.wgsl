// The lantern (toy-kit backdrop.rs prelude, `tex` the slides as glass.rs last laid them): two lanterns
// on one screen, the day plate in one, the night plate in the other, their light faded one into the other
// for a dissolving view (the two never quite in register). Each lamp a hot middle falling off through its
// condenser; the plate's grain and dust sit still, as they do on glass; the mask's arched opening is cut
// in black paper, a little unevenly by hand; the screen a stretched cloth.
// p0: the opening (x0, y0, x1, y1), px.
// p1: the day lantern's share of the light (the night's is the rest), the time, pixels a point, motion.

fn lamp(px: vec2<f32>, r0: vec4<f32>) -> f32 {
  let c = vec2<f32>((r0.x + r0.z) * 0.5, r0.y + (r0.w - r0.y) * 0.46);
  let q = (px - c) / vec2<f32>(r0.z - r0.x, (r0.w - r0.y) * 0.8);
  return 1.06 - 0.42 * dot(q, q);
}

// Whether px is inside the arched opening, softly (1 inside).
fn opening(px: vec2<f32>, r0: vec4<f32>, k: f32) -> f32 {
  let w = r0.z - r0.x;
  let cx = (r0.x + r0.z) * 0.5;
  let arch = w * 0.26;
  let x = clamp((px.x - cx) / (w * 0.5), -1.0, 1.0);
  let top = r0.y + arch * (1.0 - sqrt(max(1.0 - x * x, 0.0)));
  // the scissors' wander along the paper's edge
  let wob = (noise2(px / (9.0 * k)) - 0.5) * 0.9 * k;
  let d = min(min(px.x - r0.x, r0.z - px.x), min(px.y - top, r0.w - px.y)) + wob;
  return smoothstep(-0.8 * k, 0.8 * k, d);
}

fn plate(at: vec2<f32>, night: bool) -> vec3<f32> {
  let y = select(at.y * 0.5, 0.5 + at.y * 0.5, night);
  let a = clamp(vec2<f32>(at.x, y), vec2<f32>(0.0, select(0.0, 0.5, night) + 0.0005),
    vec2<f32>(1.0, select(0.5, 1.0, night) - 0.0005));
  return textureSampleLevel(tex, samp, a, 0.0).rgb;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let r0 = u.p0;
  let w_day = u.p1.x;
  let t = u.p1.y;
  let k = u.p1.z;
  let m = u.p1.w;
  let inside = opening(px, r0, k);
  let room = vec3<f32>(0.012, 0.010, 0.009);
  if (inside <= 0.0) {
    return vec4<f32>(room, 1.0);
  }
  let at = (px - r0.xy) / (r0.zw - r0.xy);
  // the projection lens and the print: soft by most of a point, as a contact print from a glass negative is
  let e = vec2<f32>(0.95 * k) / (r0.zw - r0.xy);
  var day = vec3<f32>(0.0);
  var night = vec3<f32>(0.0);
  // the second lantern sits a little off the first's register
  let off = vec2<f32>(1.6 * k, 1.1 * k) / (r0.zw - r0.xy);
  if (w_day > 0.001) {
    day = (plate(at + e, false) + plate(at - e, false) + plate(at + vec2<f32>(e.x, -e.y), false)
      + plate(at - vec2<f32>(e.x, -e.y), false)) * 0.2 + plate(at, false) * 0.2;
    // the highlights' halation: bright glass bleeds a little light into its surround
    let wide = (plate(at + 3.0 * e, false) + plate(at - 3.0 * e, false)) * 0.5;
    day = day + 0.12 * max(wide - vec3<f32>(0.7), vec3<f32>(0.0));
  }
  if (w_day < 0.999) {
    night = (plate(at + off + e, true) + plate(at + off - e, true)) * 0.5;
  }
  // the lamps: incandescent, warm; a hair of flicker in the mains
  let flick = 1.0 + 0.012 * m * sin(t * 37.0) * sin(t * 5.3);
  let warm = vec3<f32>(1.0, 0.93, 0.80);
  var c = (day * w_day + night * (1.0 - w_day)) * warm * lamp(px, r0) * flick;
  // the plate's own grain, fixed in the glass; strongest in the middle tones
  let g = noise2(px / (0.9 * k)) + noise2(px / (2.1 * k) + 17.0) - 1.0;
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c * (1.0 + 0.07 * g * (1.0 - abs(lum - 0.45) * 1.4));
  // dust on the cover glass: dark specks, the same all evening
  let cell = floor(px / (70.0 * k));
  let h = hash2(cell + vec2<f32>(3.1, 7.7));
  if (h > 0.955) {
    let o = (vec2<f32>(hash2(cell + 1.0), hash2(cell - 1.0)) + cell) * 70.0 * k;
    if (length(px - o) < (1.0 + 3.0 * hash2(cell * 1.7)) * k) { c = c * 0.22; }
  }
  // the screen's cloth
  let weave = 1.0 + 0.025 * (sin(px.x / k * 2.1) * sin(px.y / k * 2.1));
  c = c * weave;
  return vec4<f32>(mix(room, clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), inside), 1.0);
}
