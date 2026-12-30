// The camera and the projector: the inked sheet (`tex`: its alpha the ink) photographed one drawing at a
// time, as McCay's drawings were at Vitagraph, and the print projected. What comes from the process:
//   the paper: rice paper, thin and translucent, its long fibres lying through it, mounted on card, so the
//     card's grey shows faintly through it; ink lies black on it and feathers a hair along the fibres
//   the registration: each sheet is laid to its corner crosses, so it hardly moves (p0.xy: a residual
//     shift in px, p0.z: a turn), and each is its own sheet of paper (p1.x: its seed)
//   the light: arc lamps over the copy stand, whose flicker spoiled the first shoot; a little is kept, each
//     exposure (p0.w) a touch lighter or darker than the last (p1.y)
//   the film: an orthochromatic negative printed to a positive, its curve hard, its grain new each frame,
//     a speck of dirt now and then, a scratch that runs a few frames
//   the projector: its lamp's fall-off at the corners
// p1.z: pixels a point; p1.w: 1 for Reduce Motion (the camera holds still: no flicker, no dirt).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let c = size * 0.5;
  let q = px - c;
  let r = u.p0.z;
  let cs = cos(r);
  let sn = sin(r);
  let qs = vec2<f32>(cs * q.x + sn * q.y, -sn * q.x + cs * q.y) + c - u.p0.xy;
  let sd = u.p1.x;
  let tp = qs / ppp;

  // ink, feathered a little along the paper's fibres (which run across the sheet)
  let fib = noise2(tp * vec2<f32>(0.05, 0.7) + vec2<f32>(sd * 3.0, sd));
  let off = vec2<f32>((fib - 0.5) * 0.9 * ppp, 0.0);
  let ink = max(textureSample(tex, samp, qs / size).a, 0.85 * textureSample(tex, samp, (qs + off) / size).a);

  // the paper: translucent, its fibres light and dark, the card's grey behind it in cloudy patches
  let long = noise2(tp * vec2<f32>(0.03, 0.45) + vec2<f32>(sd * 9.0, 0.0));
  let cloud = noise2(tp * 0.02 + vec2<f32>(sd * 2.0, sd * 5.0));
  let paper = 0.93 + (long - 0.5) * 0.03 - cloud * 0.04;
  var lum = paper * (1.0 - 0.94 * ink);

  // the copy stand's lamps: a broad pool, a little brighter at the middle
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, 0.6));
  lum = lum * (1.0 - 0.22 * pool * pool);

  // the exposure (arc flicker) and the print's hard curve
  lum = clamp(lum * u.p1.y, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.7);

  // grain: new each frame, strongest in the greys
  let cell = floor(px / (1.1 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.3 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dirt on the print: a white speck (dust on the negative prints white) or a dark one, now and then
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.5 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.85) * (1.0 - still);
    let tone = select(0.15, 1.0, i == 0);
    lum = mix(lum, tone, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // a scratch down the print for a stretch of frames
  let sk = floor(e / 14.0);
  let scr_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 8.1)) > 0.8) * (1.0 - still);
  let sx = (0.1 + 0.8 * hash2(vec2<f32>(sk, 2.7))) * size.x + sin(uv.y * 9.0 + sk) * 2.0 * ppp;
  let scr = clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0);
  lum = mix(lum, min(lum + 0.25, 1.0), scr * scr_on);

  // the projector
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.75)) * 1.3;
  lum = lum * (1.0 - 0.3 * vig * vig * vig);
  let col = vec3<f32>(lum, lum * 0.98, lum * 0.94) + vec3<f32>(0.015, 0.014, 0.013);
  return vec4<f32>(col, 1.0);
}
