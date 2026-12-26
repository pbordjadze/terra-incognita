// The film, as a picture house showed it: the exposure (`tex`: the set and puppets as they stood under the
// lamps) recorded on a 1910 negative, printed, tinted, and projected. What comes from the process:
//   the negative: an emulsion that sees blue and green but hardly red (the chestnut beetles and the red
//     sealing wax go nearly black, the sky goes pale), its S-shaped curve, its grain
//   the camera: cranked by hand a frame at a time, so each exposure is a little lighter or darker
//     (film.y), and each frame sits a little differently in the gate (film.zw); the image is soft
//   the print: new grain and new dirt each frame (film.x), black specks of dust, a hair now and then,
//     scratches that run down the reel for a while; then the dye bath: the whole print tinted, the
//     lights coloured, the blacks still black
//   the projector: its lamp's hot centre and dark corners
// look.x: 1 for Reduce Motion (the gate holds still, no flicker).

fn tinted(lum: f32) -> vec3<f32> {
  // the blue of a night scene's dye in the clear parts, the silver's warm black where the image is dense
  let dye = vec3<f32>(0.58, 0.74, 1.0);
  let silver = pow(vec3<f32>(lum), vec3<f32>(0.82, 1.0, 1.25));
  return dye * silver;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.size.xy;
  let ppp = max(u.size.w, 1.0);
  let still = u.look.x;
  let e = u.film.x;
  let px = i.pos.xy + u.film.zw * (1.0 - still);
  // the lens and the print soften it a little
  let o = 0.7 * ppp;
  var c = textureSample(tex, samp, (px + vec2<f32>(o, 0.3 * o)) / size).rgb;
  c = c + textureSample(tex, samp, (px + vec2<f32>(-o, -0.3 * o)) / size).rgb;
  c = c + textureSample(tex, samp, (px + vec2<f32>(0.3 * o, -o)) / size).rgb;
  c = c + textureSample(tex, samp, (px + vec2<f32>(-0.3 * o, o)) / size).rgb;
  c = c * 0.25;
  // what the emulsion sees: blue and green, hardly red
  var lum = dot(c, vec3<f32>(0.05, 0.4, 0.55)) * 1.75;
  lum = lum * mix(u.film.y, 1.0, still);
  // the negative's and the print's curves together
  lum = clamp(lum, 0.0, 1.6);
  lum = 1.0 - exp(-1.55 * lum);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.6);

  // grain: clumps of silver, new every frame, strongest in the middle greys
  let cell = floor(i.pos.xy / (1.25 * ppp));
  let seed = select(e, 7.0, still > 0.5);
  let gr = hash2(cell + vec2<f32>(seed * 7.13, seed * 3.31)) + hash2(cell * 1.71 + vec2<f32>(seed * 1.9, 4.0)) - 1.0;
  lum = lum + gr * 0.07 * (0.3 + 2.2 * lum * (1.0 - lum));

  let uv = i.pos.xy / size;
  if (still < 0.5) {
    // dust on the print: black specks, a few a frame
    for (var k = 0; k < 3; k = k + 1) {
      let fk = f32(k);
      let on = select(0.0, 1.0, hash2(vec2<f32>(e * 0.37, fk * 13.1)) > 0.55);
      let at = vec2<f32>(hash2(vec2<f32>(e, fk + 2.0)), hash2(vec2<f32>(fk + 4.0, e))) * size;
      let rad = (1.0 + 3.0 * hash2(vec2<f32>(e, fk * 7.0))) * ppp;
      let d = length((i.pos.xy - at) * vec2<f32>(1.0, 0.7 + 0.6 * hash2(vec2<f32>(fk, e)))) / rad;
      lum = mix(lum, lum * 0.15, on * clamp(1.4 - d, 0.0, 1.0));
    }
    // scratches down the reel: bright where the emulsion is gone, each lasting a second or two
    for (var k = 0; k < 2; k = k + 1) {
      let fk = f32(k);
      let run = floor(e / (18.0 + 9.0 * fk));
      let live = select(0.0, 1.0, hash2(vec2<f32>(run, fk * 5.0)) > 0.75);
      let x0 = hash2(vec2<f32>(run, 9.0 + fk)) * size.x + sin(uv.y * 3.0 + run) * 6.0 * ppp;
      let x = x0 + (hash2(vec2<f32>(e, fk)) - 0.5) * 1.5 * ppp;
      let s = clamp(1.0 - abs(i.pos.x - x) / (0.6 * ppp), 0.0, 1.0);
      let broken = step(0.25, noise2(vec2<f32>(uv.y * 14.0, e * 0.3 + fk)));
      lum = mix(lum, 0.9, s * live * broken * 0.45);
    }
    // a hair caught in the gate, at the frame's edge, for some frames
    let hk = floor(e / 11.0);
    let hon = select(0.0, 1.0, hash2(vec2<f32>(hk, 3.1)) > 0.86);
    let side = select(0.0, 1.0, hash2(vec2<f32>(hk, 6.1)) > 0.5);
    let inx = mix(uv.x, 1.0 - uv.x, side);
    let y0 = 0.2 + 0.6 * hash2(vec2<f32>(hk, 1.3));
    let hy = uv.y - y0 - 0.04 * sin(inx * 35.0 + hk) - 0.3 * inx * inx;
    let hair = clamp(1.0 - abs(hy) * size.y / (0.8 * ppp), 0.0, 1.0) * select(0.0, 1.0, inx < 0.12);
    lum = mix(lum, lum * 0.1, hair * hon);
  }

  // the projector's lamp: a hot centre, dark corners
  let q = (uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, size.y / size.x * 0.55);
  let vig = dot(q, q);
  lum = lum * (1.08 - 0.9 * vig);
  lum = clamp(lum, 0.0, 1.0);
  let col = tinted(lum) * 1.02 + vec3<f32>(0.006, 0.006, 0.01);
  return vec4<f32>(col, 1.0);
}
