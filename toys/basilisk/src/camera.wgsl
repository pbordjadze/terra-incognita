// The stage and the camera: the pieces of card (`tex`, premultiplied, alpha where card is) stand in front
// of a white paper sweep under the studio's lamps, photographed one exposure at a time on 35 mm colour
// negative and printed, as Laverde's films of 1979 were. What comes from the process, not a filter:
//   the sweep: white paper curving away behind, a little warmer and darker where the lamps don't reach;
//     the card throws a soft shadow on it, down and to the right, from the key lamp up on the left
//   the card: its own fibres under the light, each piece a flat colour as it was cut
//   the exposures: the camera stopped by hand a frame at a time, so each frame's exposure differs a hair
//     (p1.y) and the film sits a little differently in the gate (p0.xy)
//   the print: Eastmancolor's warmth, its grain new in every frame, its corners falling off
// p0.w: the exposure; p1.x: the set's seed; p1.z: pixels a point; p1.w: 1 for Reduce Motion.

fn card_at(q: vec2<f32>) -> vec4<f32> {
  return textureSample(tex, samp, q / u.size);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let still = u.p1.w;
  let e = u.p0.w;
  let q = px + u.p0.xy * (1.0 - still);
  let c = card_at(q);

  // the lamps' shadow of the card on the sweep: soft, down and to the right
  let off = vec2<f32>(4.0, 6.0) * ppp;
  let b = 3.0 * ppp;
  var sh = card_at(q - off).a * 0.4;
  sh = sh + card_at(q - off + vec2<f32>(b, 0.0)).a * 0.15;
  sh = sh + card_at(q - off - vec2<f32>(b, 0.0)).a * 0.15;
  sh = sh + card_at(q - off + vec2<f32>(0.0, b)).a * 0.15;
  sh = sh + card_at(q - off - vec2<f32>(0.0, b)).a * 0.15;

  // the sweep under the key lamp
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.3, 0.25)) * vec2<f32>(1.0, 0.7));
  let tp = q / ppp;
  let fibre = (noise2(tp * vec2<f32>(0.9, 0.12) + vec2<f32>(u.p1.x, 0.0)) - 0.5) * 0.03;
  let paper = vec3<f32>(0.965, 0.95, 0.915) * (1.0 - 0.16 * pool * pool) + fibre;
  var col = paper * (1.0 - 0.3 * sh);

  // the card over it: flat colour with its own tooth
  let tooth = 0.95 + 0.07 * noise2(tp * 0.7 + vec2<f32>(7.0, u.p1.x)) + 0.03 * (noise2(tp * 2.3) - 0.5);
  col = col * (1.0 - c.a) + c.rgb * tooth * (1.0 - 0.1 * pool);

  // the exposure, and the print's warmth: blacks lifted, the blues a touch toward cyan, reds warm
  col = col * u.p1.y;
  col = vec3<f32>(col.r * 1.02 + 0.015, col.g * 0.99 + 0.012, col.b * 0.94 + 0.02);
  col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
  col = mix(col, col * col * (3.0 - 2.0 * col), 0.25);

  // grain: new each frame, a little in every colour
  let cell = floor(px / (1.1 * ppp));
  let g = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  col = col + vec3<f32>(g * 0.03, g * 0.028, g * 0.034) * (1.0 - 0.6 * still);

  // the print's corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.25;
  col = col * (1.0 - 0.28 * vig * vig * vig);
  return vec4<f32>(col, 1.0);
}
