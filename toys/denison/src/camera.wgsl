// The rostrum camera and the print: the board (`tex`: chalk laid as yellow, card and cotton as white, all
// premultiplied) under the camera, photographed one exposure at a time on 35 mm negative for the newsreel,
// printed, and projected at silent speed. What comes from the process, not a filter:
//   the board: black, rubbed grey where earlier drawings were wiped off; chalk catches on its grain, so a
//     chalk line breaks up where the grain is low (the card and cotton lie on top and don't)
//   the camera: hand-cranked a frame at a time, so each exposure (p0.w) is a little lighter or darker than
//     the last (p1.y), and the film sits a little differently in the gate (the weave)
//   the stock: orthochromatic negative printed to positive: contrasty, the blacks never quite black
//   the print: grain new in every frame; dirt on the negative prints white, on the print black; a scratch
//     down the print that stays for a while; the projector's fall-off at the corners
// p0.xy: unused; p0.z: unused; p1.z: pixels a point; p1.w: 1 for Reduce Motion (no weave, flicker or dirt).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 1.4 * ppp * (1.0 - still);
  let q = px + weave;
  let s = textureSample(tex, samp, q / size);

  // the board's grain, fixed: the chalk sits on its peaks
  let tp = q / ppp;
  let grain = noise2(tp * 1.3) * 0.5 + noise2(tp * 0.45 + vec2<f32>(7.0, 3.0)) * 0.3 + noise2(tp * 3.1) * 0.2;
  let chalky = clamp((s.r - s.b) / max(s.r, 1e-3), 0.0, 1.0);
  let grip = mix(1.0, 0.3 + 0.95 * smoothstep(0.15, 0.75, grain), chalky);
  let laid = clamp(s.a * grip, 0.0, 1.0);
  let light = clamp(s.r * grip, 0.0, 1.0);

  // the black board, rubbed: old chalk dust where it was wiped, in broad strokes of the duster
  let uv = px / size;
  let rub = noise2(vec2<f32>(uv.x * 2.2 + uv.y * 1.1, uv.y * 3.4 - uv.x * 0.6) * 1.6) * 0.65
          + noise2(uv * vec2<f32>(9.0, 5.0)) * 0.35;
  let slate = 0.07 + 0.075 * smoothstep(0.35, 0.95, rub) + 0.012 * (grain - 0.5);
  var lum = slate * (1.0 - laid) + light;

  // the exposure, and the stock's curve
  lum = clamp(lum * u.p1.y, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.6);
  lum = 0.03 + 0.95 * lum;

  // grain: new each frame, strongest in the middle greys
  let cell = floor(px / (1.3 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.06 * (0.3 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // dirt: on the negative it prints white, on the print black
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.6 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    let white = select(0.15, 0.92, hash2(vec2<f32>(e, f32(i) * 3.3)) > 0.5);
    lum = mix(lum, white, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // a scratch down the print: there for a run of frames, wandering a little across
  let sk = floor(e / 40.0);
  let sc_on = select(0.0, 1.0, hash2(vec2<f32>(sk, 9.1)) > 0.7) * (1.0 - still);
  let sx = (0.1 + 0.8 * hash2(vec2<f32>(sk, 2.2))) * size.x + sin(uv.y * 3.0 + sk) * 3.0 * ppp + (e - sk * 40.0) * 0.15 * ppp;
  let scr = clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0) * (0.6 + 0.4 * hash2(vec2<f32>(floor(px.y / (40.0 * ppp)), e)));
  lum = mix(lum, 0.75, scr * sc_on * 0.3);

  // the projector
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.3;
  lum = lum * (1.0 - 0.35 * vig * vig * vig);
  let col = vec3<f32>(lum, lum * 0.99, lum * 0.97);
  return vec4<f32>(col, 1.0);
}
