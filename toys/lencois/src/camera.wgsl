// The camera and the print: the colour drawing (`tex`: the painted background with the cels over it)
// photographed a frame at a time on black-and-white 35 mm negative, printed, and the print projected. What
// comes from the process, not a filter:
//   the stock: panchromatic black-and-white, which records each paint by its own sensitivity to colour, not
//     by how bright the eye finds it (a little more to blue, a little less to red than the eye: the blue
//     sky comes out pale, the red clay dark); then the negative's and the print's curves
//   the stand: the cels lie pressed under glass on pegs over the background, so the drawing holds still;
//     the camera's lamps light the table a little unevenly, and a cel's glass catches a little of their light
//   the camera: each exposure (p0.w) a little lighter or darker than the last (p1.y), the film weaving a
//     little in the gate (the cels are registered on pegs; only the film moves)
//   the print: a release print of the 1950s, much run and much repaired, as the restored copies are: grain
//     new in every frame, dust, a scratch running down the reel for some seconds, splices that flash
// p0.xy: unused; p0.z: unused; p1.x: the drawing's number (for its cel's dust); p1.z: pixels a point;
// p1.w: 1 for Reduce Motion (no weave, no flicker, no dirt).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * vec2<f32>(0.6, 1.4) * ppp * (1.0 - still);
  let uv = (px + weave) / size;
  // the lens is a little soft at the corners
  let c = textureSample(tex, samp, uv).rgb;
  let c2 = (textureSample(tex, samp, uv + vec2<f32>(1.2, 0.0) * ppp / size).rgb
          + textureSample(tex, samp, uv - vec2<f32>(0.0, 1.2) * ppp / size).rgb) * 0.5;
  let soft = clamp(length(uv - 0.5) * 1.3 - 0.35, 0.0, 1.0);
  let col = mix(c, c2, soft * 0.6);

  // the stock's sensitivity to the paint's colour (panchromatic, under the copy stand's lamps)
  var lum = dot(col, vec3<f32>(0.30, 0.44, 0.26));

  // the table's light: brighter toward its middle; the glass's faint sheen across one corner
  let pool = length((uv - vec2<f32>(0.48, 0.45)) * vec2<f32>(1.0, 0.6));
  lum = lum * (1.0 - 0.22 * pool * pool);
  lum = lum + 0.025 * smoothstep(0.55, 0.0, length(uv - vec2<f32>(0.85, 0.12)));

  // the exposure, the negative and the print: a soft toe, a long straight line, a shoulder
  lum = clamp(lum * u.p1.y, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.65);
  lum = 0.03 + 0.95 * lum;

  // grain: silver clumps, new each frame, strongest in the middle greys
  let cell = floor(px / (1.25 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.06 * (0.3 + 2.2 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dust on the print: white specks (dirt on the negative prints white) and dark ones (on the print)
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 3.0 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length((px - at) * vec2<f32>(1.0, 0.7)) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    let white = select(0.0, 1.0, hash2(vec2<f32>(e, f32(i) * 3.3)) > 0.5);
    let speck = on * clamp(1.5 - d, 0.0, 1.0);
    lum = mix(lum, mix(lum * 0.2, 0.97, white), speck);
  }
  // a scratch down the reel: it stays for some seconds, wandering a little, then is gone
  let sk = floor(e / 72.0);
  let scratch_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 9.1)) > 0.45) * (1.0 - still);
  let sx = (0.1 + 0.8 * hash2(vec2<f32>(sk, 2.2))) * size.x + sin(e * 0.21 + sk) * 2.0 * ppp + (hash2(vec2<f32>(e, 0.5)) - 0.5) * ppp;
  let sw = abs(px.x - sx) / (0.5 * ppp);
  let broken = select(0.0, 1.0, noise2(vec2<f32>(px.y / (40.0 * ppp), e * 0.5)) > 0.25);
  lum = mix(lum, 0.92, scratch_on * broken * clamp(1.0 - sw, 0.0, 1.0) * 0.7);
  // a splice now and then: a frame a little lighter, a bar across the top
  let splice = select(0.0, 1.0, hash2(vec2<f32>(floor(e / 3.0), 7.7)) > 0.985) * (1.0 - still);
  lum = lum + splice * (0.06 + 0.3 * step(uv.y, 0.012));

  // the projector: its lamp and its fall-off at the corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.35;
  lum = lum * (1.0 - 0.36 * vig * vig * vig);
  lum = clamp(lum, 0.0, 1.0);
  let out = vec3<f32>(lum * 0.99, lum * 0.985, lum * 0.97) + vec3<f32>(0.008, 0.008, 0.01);
  return vec4<f32>(out, 1.0);
}
