// The camera under the trick table, and the print. The sheet (`tex`) is what lies on and over the tracing
// paper: its alpha how much of the lamp's light each thing stops, its colour the light that glass and water
// gather and throw onto the paper. What comes from the process, not a filter:
//   the paper: tracing paper on the glass, lit from above: its fibres and cloud, brightest under the lamp,
//     which is moved by hand between exposures (p1.xy, in the screen's share)
//   the camera: lying under the glass, looking up, a frame at a time: each exposure a little lighter or
//     darker (p1.z, which also carries the fade between scenes: the lamp turned down and up again), the film
//     sitting a little differently in the gate (p0.xy, px)
//   the print: a 35 mm positive of 1930: its curve, its grain new each frame (p0.z: the frame), dust and
//     a scratch that runs a few frames down the print
// p0.w: the sheet's seed; p1.w: pixels a point, negative for Reduce Motion (no weave, no flicker).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(abs(u.p1.w), 1.0);
  let still = select(0.0, 1.0, u.p1.w < 0.0);
  let e = u.p0.z;
  let q = px + u.p0.xy * (1.0 - still);
  let s = textureSample(tex, samp, clamp(q / size, vec2<f32>(0.0), vec2<f32>(1.0)));
  let stop = clamp(s.a, 0.0, 1.0);
  let gathered = max(s.g, 0.0);

  // the tracing paper: long fibres and a soft cloud, fixed to the sheet
  let tp = q / ppp;
  let sd = u.p0.w;
  let fibre = noise2(tp * vec2<f32>(0.9, 0.12) + vec2<f32>(sd * 3.0, 1.0)) * 0.6
            + noise2(tp * vec2<f32>(0.25, 0.04) + vec2<f32>(7.0, sd)) * 0.4;
  let cloud = noise2(tp * 0.018 + vec2<f32>(sd * 0.1, 3.0)) * 0.6 + noise2(tp * 0.05 + vec2<f32>(1.0, 9.0)) * 0.4;
  let paper = 0.9 + (fibre - 0.5) * 0.05 + (cloud - 0.5) * 0.08;

  // the lamp over it: a pool of light where it hangs, falling off toward the corners
  let uv = px / size;
  let lamp = u.p1.xy;
  let d = (uv - lamp) * vec2<f32>(size.x / size.y, 1.0);
  let pool = 0.56 + 0.5 / (1.0 + 3.2 * dot(d, d));

  // what the camera sees: the paper's light less what is stopped, plus what the water gathers
  var lum = paper * pool * (1.0 - 0.94 * stop) + gathered * pool * 0.9;

  // the exposure and the stock: a soft shoulder for the brightest light, deep but not crushed blacks
  lum = lum * u.p1.z;
  lum = lum / (1.0 + 0.35 * lum);
  lum = clamp(lum * 1.18, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.5);

  // grain: new each frame, strongest in the greys
  let cell = floor(px / (1.2 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.06 * (0.3 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dust on the print: a dark speck now and then
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.5 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let dd = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    lum = mix(lum, lum * 0.2, on * clamp(1.5 - dd, 0.0, 1.0));
  }
  // a scratch down the print, for a few frames at a time, somewhere new each time
  let sk = floor(e / 11.0);
  let s_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 2.7)) > 0.72) * (1.0 - still);
  let sx = (0.08 + 0.84 * hash2(vec2<f32>(sk, 8.3))) * size.x + sin(uv.y * 6.0 + sk) * 3.0 * ppp;
  let scratch = clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0);
  lum = mix(lum, min(lum + 0.35, 1.0), scratch * s_on * 0.6);

  // the lens: darker at the corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.25;
  lum = lum * (1.0 - 0.38 * vig * vig * vig);
  let col = vec3<f32>(lum * 1.0, lum * 0.985, lum * 0.95) + vec3<f32>(0.01, 0.01, 0.012);
  return vec4<f32>(col, 1.0);
}
