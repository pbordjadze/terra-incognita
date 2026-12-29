// The film: what lay on the strip (`tex`, its red channel how much of the lamp's light each thing kept
// off the emulsion) exposed under a bare lamp for a second or two, developed and projected. What comes
// from the process, not a filter:
//   the lamp: one bulb over the table, so the light falls off from its foot (u.p1.x, u.p1.y in px)
//     toward the strip's ends, as the cube of the cosine over the square of the distance
//   the exposure: the light switched on by hand for "a second or two", never quite the same, so each
//     frame is a little denser or thinner than the last (u.p0.z)
//   the negative: the emulsion's curve, a little fog where no light fell, grain new in every frame,
//     densest where the silver is half made
//   the strips: cut short and joined in haste (at the first showing the joins gave way), so now and
//     then the picture jumps in the gate and a join runs through (u.p0.xy: the gate's slip in px,
//     u.p1.w: a join in this frame, 0..1 down the frame, or -1)
//   the projector: a short scratch now and then, dust, and the lamp's fall-off
// u.p0.w: the frame's number; u.p1.z: pixels a point (and its sign: below zero, Reduce Motion).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(abs(u.p1.z), 1.0);
  let still = select(0.0, 1.0, u.p1.z < 0.0);
  let e = u.p0.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 1.2 * ppp * (1.0 - still);
  let q = px + weave + u.p0.xy;
  // what lay on the film here: the frame repeats past the gate's slip, as a strip does
  let qq = vec2<f32>(q.x, q.y - floor(q.y / size.y) * size.y);
  let kept = textureSample(tex, samp, qq / size).r;

  // the lamp over the table
  let lamp = vec2<f32>(u.p1.x, u.p1.y);
  let hgt = size.y * 0.75;
  let d = length(qq - lamp);
  let c = hgt / sqrt(hgt * hgt + d * d);
  let fall = c * c * c;
  let light = (1.0 - kept) * fall * u.p0.z;

  // the negative's density: fog where nothing fell, rising to its shoulder where the lamp fell full
  var dens = 0.08 + 2.4 * (1.0 - exp(-1.6 * light));
  // grain: clumps of silver, new each frame, strongest in the half-made greys
  let cell = floor(px / (1.1 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.37 + vec2<f32>(e * 1.9, 2.0)) - 1.0;
  let mid = clamp(dens / 2.6, 0.0, 1.0);
  dens = dens + gr * 0.22 * (0.25 + 3.0 * mid * (1.0 - mid)) * (1.0 - 0.6 * still);

  // projected: what the silver lets through
  var lum = pow(10.0, -dens) / pow(10.0, -0.08);

  // the frame line, where the gate slipped past it
  let fy = q.y / size.y;
  let edge = abs(fy - floor(fy + 0.5)) * size.y;
  let bar = select(0.0, 1.0, abs(u.p0.y) > 0.5) * (1.0 - smoothstep(4.0 * ppp, 9.0 * ppp, edge));
  lum = mix(lum, 0.0, bar);
  // a join: the cement's edge across the frame, a strip of light where the two films overlap badly
  if (u.p1.w >= 0.0) {
    let jy = u.p1.w * size.y;
    let jd = abs(px.y - jy);
    lum = mix(lum, 0.85, (1.0 - smoothstep(1.0 * ppp, 2.5 * ppp, jd)) * 0.8);
    lum = mix(lum, lum * 0.6 + 0.12, (1.0 - smoothstep(2.5 * ppp, 7.0 * ppp, jd)) * 0.5);
  }
  // a scratch: short, slanted, gone the next frame or two, now and then (the strips were handled wet and dry
  // on a darkroom table, not run for years through projectors)
  let sk = floor(e / 2.0);
  let s_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 4.4)) > 0.9) * (1.0 - still);
  let s_at = vec2<f32>(hash2(vec2<f32>(sk, 1.1)), 0.1 + 0.8 * hash2(vec2<f32>(sk, 2.2))) * size;
  let s_len = (0.03 + 0.06 * hash2(vec2<f32>(sk, 3.3))) * size.y;
  let s_dir = normalize(vec2<f32>(hash2(vec2<f32>(sk, 5.5)) - 0.5, 2.0));
  let s_rel = px - s_at;
  let s_along = dot(s_rel, s_dir);
  let s_off = abs(s_rel.x * s_dir.y - s_rel.y * s_dir.x);
  let s_in = step(0.0, s_along) * step(s_along, s_len);
  let s_line = (1.0 - smoothstep(0.4 * ppp, 1.2 * ppp, s_off)) * s_in;
  lum = mix(lum, 0.8, s_line * s_on * 0.7);
  // dust on the print: dark specks, a frame or two each
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (0.8 + 2.2 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let dd = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.7) * (1.0 - still);
    lum = mix(lum, lum * 0.15, on * clamp(1.5 - dd, 0.0, 1.0));
  }

  // the projector's lamp: brightest in the middle, a little warm
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.25;
  lum = lum * (1.0 - 0.4 * vig * vig * vig);
  lum = clamp(lum, 0.0, 1.0);
  let col = vec3<f32>(lum, lum * 0.975, lum * 0.93) + vec3<f32>(0.008, 0.008, 0.01);
  return vec4<f32>(col, 1.0);
}
