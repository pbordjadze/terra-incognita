// The camera and the print: the ink drawing (`tex`: ink black or the paper's white, its alpha where the pen
// or brush has been) on a sheet of white paper under the animation camera, photographed a frame at a time
// on 35 mm black-and-white negative, printed and projected in a cinema. What comes from the process, not a
// filter:
//   the sheet: each drawing a new sheet on the pegs, so it sits a hair differently under the lens (p0.xy:
//     shift in px, p0.z: turn); its own paper (p1.x: its seed), the ink soaking a little into the fibres
//   the lamps: two lamps over the table, a pool of light fading to the corners
//   the camera: an exposure a frame (p0.w), each a little lighter or darker than the last (p1.y)
//   the print: a positive struck from the negative, its contrast steep, its grain new in every frame; a
//     scratch down the emulsion that runs for a while, white; dust, dark, now and then
//   the projector: its arc's fall-off to the corners, the gate's rounded corners
// p1.z: pixels a point; p1.w: 1 for Reduce Motion (the camera holds still: no weave, no flicker).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 0.8 * ppp * (1.0 - still);
  let c = size * 0.5;
  let q = px + weave - c;
  let r = u.p0.z;
  let cs = cos(r);
  let sn = sin(r);
  let qs = vec2<f32>(cs * q.x + sn * q.y, -sn * q.x + cs * q.y) + c - u.p0.xy;
  let ink = textureSample(tex, samp, qs / size);

  // the paper: smooth cartridge, its fibres faint, fixed to this sheet
  let sd = u.p1.x;
  let tp = qs / ppp;
  let fibre = (noise2(tp * vec2<f32>(0.07, 0.8) + vec2<f32>(sd * 9.0, 0.0)) - 0.5) * 0.03
            + (noise2(tp * 0.6 + vec2<f32>(sd * 3.0, sd)) - 0.5) * 0.025;
  let paper = 0.93 + fibre;
  // ink on it: what the pen or brush laid (black, or white paint over what is under), soaking in at its edge
  let soak = clamp(ink.a * (1.0 + 0.25 * (noise2(tp * 1.3 + vec2<f32>(sd, 2.0)) - 0.5)), 0.0, 1.0);
  let laid = select(ink.r / max(ink.a, 0.001), 0.0, ink.a < 0.001);
  var lum = mix(paper, laid * paper + 0.03, soak);

  // the lamps over the table
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.5, 0.47)) * vec2<f32>(1.0, 0.6));
  lum = lum * (1.0 - 0.22 * pool * pool);

  // the exposure, then the print's steep curve
  lum = clamp(lum * u.p1.y, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.7);

  // grain: silver clumps, new each frame, strongest in the middle greys
  let cell = floor(px / (1.25 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.06 * (0.3 + 2.2 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // a scratch down the print's emulsion: white, a few seconds long, wandering a little as the film runs
  let sk = floor(e / 70.0);
  let scratch_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 8.3)) > 0.45) * (1.0 - still);
  let sx = (0.12 + 0.76 * hash2(vec2<f32>(sk, 2.9))) * size.x + sin(e * 0.21 + sk) * 2.0 * ppp;
  let scratch = clamp(1.0 - abs(px.x - sx) / (0.45 * ppp), 0.0, 1.0) * (0.6 + 0.4 * noise2(vec2<f32>(px.y * 0.02, e)));
  lum = mix(lum, 1.0, scratch * scratch_on * 0.5);

  // dust on the film: a dark speck in some frames
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.6 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    lum = mix(lum, lum * 0.2, on * clamp(1.5 - d, 0.0, 1.0));
  }

  // the projector: fall-off to the corners, the gate's rounded corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.72)) * 1.3;
  lum = lum * (1.0 - 0.3 * vig * vig * vig);
  let cr = 14.0 * ppp;
  let inner = clamp(px, vec2<f32>(cr), size - vec2<f32>(cr));
  let corner = clamp(length(px - inner) - cr + 1.0, 0.0, 1.0);
  lum = mix(lum, 0.02, corner);
  // a silver print, faintly cool
  let col = vec3<f32>(lum * 0.985, lum * 0.99, lum) + vec3<f32>(0.01, 0.01, 0.012);
  return vec4<f32>(col, 1.0);
}
