// The overhead projector's throw onto the wall: the stage as composed (`tex`) through the Fresnel lens and the
// head's lens, so its colours part a little at the edges, the lens's rings faintly in the light, the clock
// glass's round rim cutting the corners; specks on the stage glass; the wall's plaster under it all.
// p0: pixels a point, motion (0/1), the image's breath (0..1), spare.

fn sq(x: f32) -> f32 {
  return x * x;
}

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
  // the clock glass's rim: its round edge cuts the throw's corners. Inside, the light falls off a little
  // toward it and the liquids climb the glass in a dark meniscus; the thick edge itself catches the lamp in
  // a bright line, its colours parted; outside, the bare wall, lit only by the lamp's spill.
  let hs = u.size * 0.5;
  let q = abs(px - hs) / vec2<f32>(hs.x * 1.03, hs.y - 12.0 * k);
  let e = pow(pow(q.x, 7.0) + pow(q.y, 7.0), 1.0 / 7.0);
  let inside = (1.0 - e) * hs.y / k;
  col = col * mix(0.72, 1.0, smoothstep(0.0, 70.0, inside));
  col = col * (1.0 - 0.55 * exp(-sq((inside - 5.0) / 3.5)));
  let ring = exp(-sq((inside - 1.2) / 1.1));
  col = col + vec3<f32>(0.95, 0.75, 0.55) * ring * 0.55 + vec3<f32>(0.25, 0.35, 0.9) * exp(-sq((inside - 2.6) / 0.9)) * 0.25;
  let bare = vec3<f32>(0.05, 0.04, 0.035) * (1.0 + 0.6 * exp(min(inside, 0.0) / 14.0));
  col = mix(bare, col, smoothstep(-0.8, 0.8, inside));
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
