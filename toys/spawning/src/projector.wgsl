// The overhead projector's throw onto the wall: the stage as composed (`tex`) through the Fresnel lens and the
// head's lens, so its colours part a little at the edges, the lens's rings faintly in the light, the corners
// darker and browner; specks on the stage glass; the wall's plaster under it all.
// p0: pixels a point, motion (0/1), the image's breath (0..1), spare.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p0.x;
  let uv = px / u.size;
  let o = uv - vec2<f32>(0.5, 0.5);
  let aspect = u.size.y / u.size.x;
  let r = length(o * vec2<f32>(1.0, aspect * 0.6));
  let ca = 0.0035 * r;
  let cr = textureSampleLevel(tex, samp, vec2<f32>(0.5) + o * (1.0 + ca), 0.0).r;
  let cg = textureSampleLevel(tex, samp, uv, 0.0).g;
  let cb = textureSampleLevel(tex, samp, vec2<f32>(0.5) + o * (1.0 - ca), 0.0).b;
  var col = vec3<f32>(cr, cg, cb);
  // the Fresnel lens's grooves, seen faintly in the throw
  let rings = sin(length(o * u.size) / (2.2 * k) * 6.2832) * 0.5 + 0.5;
  col = col * (0.985 + 0.015 * rings);
  // the corners: the light falls off, warmer and browner
  let fall = 1.0 - smoothstep(0.25, 0.75, r);
  col = col * mix(vec3<f32>(0.55, 0.42, 0.32), vec3<f32>(1.0), fall);
  // specks of dust on the stage glass, soft (out of focus a little)
  let cell = floor(px / (90.0 * k));
  let h = hash2(cell + vec2<f32>(3.7, 1.9));
  if (h > 0.93) {
    let at = (cell + vec2<f32>(hash2(cell + 1.3), hash2(cell + 7.1))) * 90.0 * k;
    let q = length(px - at) / (k * (1.2 + 2.0 * hash2(cell + 4.4)));
    col = col * (1.0 - 0.35 * exp(-q * q));
  }
  // the wall
  let wall = noise2(px / (1.3 * k)) * 0.5 + noise2(px / (7.0 * k)) * 0.5;
  col = col * (0.965 + 0.05 * wall);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
