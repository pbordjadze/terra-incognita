// The camera over the animation table, and the projector. The sheet (`tex`) says what lies under the lens:
//   r: light through a cut in the black paper (the table is lit from below), more where cuts cross;
//   g: tin foil over the paper (how much covers it);   b: which piece of foil (each sits at its own angle).
// What comes from the process, not a filter:
//   the cuts: light through paper glows past its edge on the film (halation), whiter at the core;
//   the foil: tin foil pressed flat, lit by a lamp from the front, dark with a dull sheen that moves with it;
//   the paper: black card, its fibres just showing where the lamp catches them;
//   the camera: shot a frame at a time, so each exposure is a little lighter or darker (p0.y) and the
//     film sits a little differently in the gate (p0.x: the frame's number, for its weave and grain);
//   the film: black-and-white stock's curve, grain new every frame, a speck of dust now and then;
//   the projector: its lamp's warmth and the fall-off to the corners.
// p0.z: the lamp's angle (radians); p0.w: 1 for Reduce Motion (no weave, no flicker); p1.x: pixels a point.

fn sheet(q: vec2<f32>) -> vec4<f32> {
  return textureSample(tex, samp, q / u.size);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.x, 1.0);
  let e = u.p0.x;
  let still = u.p0.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 0.8 * ppp * (1.0 - still);
  let q = px + weave;
  let c = sheet(q);

  // light through the cuts, and its halation on the film: a few taps round it
  var halo = 0.0;
  for (var i = 0; i < 8; i = i + 1) {
    let a = f32(i) * 0.785398 + 0.3;
    let d = vec2<f32>(cos(a), sin(a));
    halo = halo + sheet(q + d * 3.0 * ppp).r + 0.6 * sheet(q + d * 7.5 * ppp).r;
  }
  halo = halo / 12.8;
  // foil lies on the paper over any cut: no light comes through it
  let cut = min(c.r, 1.0) * (1.0 - clamp(c.g, 0.0, 1.0));

  // the foil: the bamboo, laid back from the lamp and smoothed flat under the glass, so it is a dark
  // silver behind the cut wrens and the song: a little crumple, a dull sheen that moves as the lamp does
  let facet = c.b;
  let tp = q / ppp;
  let n1 = noise2(tp * 0.05 + vec2<f32>(facet * 61.0, facet * 17.0));
  let nx = (n1 - 0.5) * 0.5 + (facet - 0.25) * 0.6;
  let ny = (noise2(tp * 0.05 + vec2<f32>(7.0, facet * 41.0)) - 0.5) * 0.5;
  let nrm = normalize(vec3<f32>(nx, ny, 1.0));
  let lamp = normalize(vec3<f32>(cos(u.p0.z) * 0.6, -0.55 + sin(u.p0.z) * 0.2, 0.75));
  let diffuse = max(dot(nrm, lamp), 0.0);
  let hv = normalize(lamp + vec3<f32>(0.0, 0.0, 1.0));
  let glint = pow(max(dot(nrm, hv), 0.0), 10.0);
  let foil = 0.03 + 0.1 * diffuse + 0.08 * glint;

  // the black card, its fibres faintly
  let fibre = noise2(tp * vec2<f32>(0.06, 0.7)) * 0.012 + noise2(tp * 0.2) * 0.008;
  var lum = 0.018 + fibre;
  lum = mix(lum, foil, clamp(c.g, 0.0, 1.0));
  lum = lum * (1.0 - cut) + cut * 1.05;
  lum = lum + halo * 0.22 * (1.0 - cut) * (1.0 - 0.6 * clamp(c.g, 0.0, 1.0));

  // the exposure, the stock's curve
  lum = clamp(lum * u.p0.y, 0.0, 1.4);
  lum = lum / (1.0 + 0.35 * lum) * 1.3;

  // grain, new each frame
  let cell = floor(px / (1.2 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.035 * (0.25 + 1.5 * min(lum, 1.0)) * (1.0 - 0.6 * still);

  // dust on the film: a white speck now and then (dirt on a negative prints light)
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (0.8 + 1.8 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.86) * (1.0 - still);
    lum = mix(lum, max(lum, 0.6), on * clamp(1.5 - d, 0.0, 1.0));
  }

  // the projector
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.72)) * 1.35;
  lum = lum * (1.0 - 0.38 * vig * vig * vig);
  let col = vec3<f32>(lum, lum * 0.975, lum * 0.93) + vec3<f32>(0.006, 0.006, 0.007);
  return vec4<f32>(min(col, vec3<f32>(1.0)), 1.0);
}
