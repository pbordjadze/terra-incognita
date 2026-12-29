// The camera and the print: the set photographed one exposure at a time by an Ernemann studio camera
// converted to single frames, on black-and-white 35 mm negative, and seen as a projected positive print.
// What comes from the process, not a filter:
//   each exposure (`tex`) is one photograph of the set, held for two frames of 24 (on twos);
//   the camera's lamps were switched on for each exposure, so one is a touch brighter than the next (p1.y);
//   the film sits a little differently in the gate each frame (weave), and the projector's too;
//   the negative's grain is new in every frame, strongest in the middle greys; dust on the negative
//   prints white, a scratch along the reel runs for a few frames;
//   the projector's lamp falls off toward the corners.
// p0.x: this frame's number; p1.y: the exposure; p1.z: px a point; p1.w: 1 for Reduce Motion.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.x;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * vec2<f32>(0.7, 1.1) * ppp * (1.0 - still);
  let q = px + weave;
  var lum = textureSample(tex, samp, q / size).r;
  // the exposure, and the negative's and print's curves: a long toe in the blacks, a gentle shoulder
  lum = clamp(lum * u.p1.y, 0.0, 1.2);
  lum = lum / (1.0 + 0.25 * lum);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.35);
  // grain: clumps of silver, new each frame
  let cell = floor(px / (1.3 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.3 + 2.2 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);
  // dust on the negative: a white speck in some frames
  let uv = px / size;
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.2 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.86) * (1.0 - still);
    lum = mix(lum, 0.92, on * clamp(1.5 - d, 0.0, 1.0) * 0.7);
  }
  // a fine scratch down the reel for a few frames, now and then
  let sk = floor(e / 11.0);
  let sc_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 2.3)) > 0.93) * (1.0 - still);
  let sx = hash2(vec2<f32>(sk, 8.9)) * size.x + sin(uv.y * 9.0 + sk) * 2.0 * ppp;
  let sc = clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0);
  lum = mix(lum, lum + 0.07, sc * sc_on);
  // the projector
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.35;
  lum = lum * (1.0 - 0.36 * vig * vig * vig);
  // a nitrate print's cool-neutral silver on a faintly warm base
  let col = vec3<f32>(lum * 0.99, lum * 0.985, lum * 0.97) + vec3<f32>(0.014, 0.013, 0.012);
  return vec4<f32>(col, 1.0);
}
