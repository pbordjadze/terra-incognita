// The camera stand and the print. The sheet (`tex`) is one drawing as it lies under the lens: red the art
// (the gouache background with the cels laid over it), green the sunlight's matte, blue the glow in the air.
// What comes from the process, not a filter:
//   two exposures on one frame: the art under the stand's dim lamps (u.p1.x, the temple's own dark, with
//     the light bounced off the lit wall), then again through the matte with the lamps up (the burn-in:
//     the paint under the sun comes out bright, its own tones kept), and the gauze's glow over it
//   the stand: built by hand, so the whole set-up sits a little differently on the stand from drawing to
//     drawing (p0.xy, px) and the lamps flicker frame to frame (p0.w)
//   the print: black-and-white nitrate, its contrast, its grain new each frame, a white speck where dust lay
//     on the negative and a dark one on the print, a short broken scratch now and then
//   the iris: the round black mask a 1930s cartoon closed on its last scene and opened on its first (p1.y)
// p0.z: the frame number; p1.z: pixels a point; p1.w: 1 for Reduce Motion; center.x: a phone's flash.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.z;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 0.8 * ppp * (1.0 - still);
  let q = px + weave - u.p0.xy;
  let s = textureSample(tex, samp, clamp(q / size, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
  let art = s.r;
  let sun = s.g;
  let air = s.b;

  // the two exposures and the gauze
  let amb = u.p1.x;
  var lum = art * (amb + 1.15 * sun + 0.55 * u.center.x) + 0.6 * air;
  lum = lum * u.p0.w;

  // the print's curve: a long toe in the shadows, the highlights rolling off
  lum = 1.0 - exp(-1.35 * lum);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.45);

  // grain, new each frame, strongest in the middle greys
  let cell = floor(px / (1.25 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.4 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dust: on the negative it prints white, on the print it shows black
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.5 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still) * clamp(1.5 - d, 0.0, 1.0);
    lum = mix(lum, select(0.04, 0.95, i == 0), on * 0.8);
  }
  // a scratch on the reel now and then: a short broken run of it, flickering as the film runs past the gate
  let sk = floor(e / 48.0);
  let s_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 2.7)) > 0.78) * (1.0 - still);
  let sx = (0.06 + 0.88 * hash2(vec2<f32>(sk, 9.1))) * size.x + sin(px.y * 0.004) * 2.0 * ppp;
  let y0 = hash2(vec2<f32>(sk, 4.4)) * size.y * 0.85;
  let run = (0.06 + 0.16 * hash2(vec2<f32>(sk, 6.6))) * size.y;
  let inside = select(0.0, 1.0, px.y > y0 && px.y < y0 + run);
  let broken = select(0.0, 1.0, hash2(vec2<f32>(floor(px.y / (11.0 * ppp)), e)) > 0.4);
  let sc = clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0) * s_on * inside * broken;
  lum = mix(lum, lum * 0.55 + 0.4, sc * 0.45);

  // the projector's fall-off at the corners
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.35;
  lum = lum * (1.0 - 0.35 * vig * vig * vig);

  // the iris
  let c = px - size * 0.5;
  let reach = length(size * 0.5) * u.p1.y;
  let iris = clamp((reach - length(c)) / (2.0 * ppp), 0.0, 1.0);
  lum = lum * iris;

  let col = vec3<f32>(lum * 1.0, lum * 0.98, lum * 0.93) + vec3<f32>(0.01, 0.01, 0.012);
  return vec4<f32>(col, 1.0);
}
