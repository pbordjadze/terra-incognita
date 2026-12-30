// The salt pan, as the table under the camera (camera.rs): a crust of salt broken into polygons whose rims
// stand a little proud, each crystal catching the lamp, and the grid the experimenters painted on it to
// trace the ants' paths (2 m squares, painted by hand). In world metres: `world` from the backdrop's
// camera (u.center, u.scale = sheet pixels a metre).
//
// u.p0 = (sun x, sun y, px a point, still 0/1).

fn cell(p: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(hash2(p), hash2(p + vec2<f32>(17.3, 5.1)));
}

// distance to the nearest polygon rim (Voronoi edge), metres in cell units
fn rims(p: vec2<f32>) -> vec2<f32> {
  let i = floor(p);
  let f = fract(p);
  var best = 9.0;
  var second = 9.0;
  var id = 0.0;
  for (var y = -1; y <= 1; y = y + 1) {
    for (var x = -1; x <= 1; x = x + 1) {
      let g = vec2<f32>(f32(x), f32(y));
      let o = 0.15 + 0.7 * cell(i + g);
      let d = length(g + o - f);
      if (d < best) { second = best; best = d; id = hash2(i + g + 3.7); }
      else if (d < second) { second = d; }
    }
  }
  return vec2<f32>(second - best, id);
}

fn paint_line(w: f32, pxm: f32) -> f32 {
  // a painted line every 2 m, about 3 cm wide, never thinner than a pixel
  let d = abs(w - 2.0 * round(w * 0.5));
  let half = max(0.016, 0.7 / pxm);
  return 1.0 - smoothstep(half * 0.6, half * 1.3, d);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let pxm = max(u.scale, 0.5);
  let sun = u.p0.xy;
  // the crust: polygons a metre or two across, their rims low ridges, uneven, lit on the lamp's side
  let q = world * 0.62 + vec2<f32>(noise2(world * 0.9), noise2(world * 0.9 + 7.0)) * 0.35;
  let r1 = rims(q);
  let wide = 0.05 + 0.07 * noise2(world * 2.3);
  let ridge = 1.0 - smoothstep(0.0, wide, r1.x);
  let e = 0.05;
  let qx = (world + vec2<f32>(e, 0.0)) * 0.62 + vec2<f32>(noise2((world + vec2<f32>(e, 0.0)) * 0.9), noise2((world + vec2<f32>(e, 0.0)) * 0.9 + 7.0)) * 0.35;
  let qy = (world + vec2<f32>(0.0, e)) * 0.62 + vec2<f32>(noise2((world + vec2<f32>(0.0, e)) * 0.9), noise2((world + vec2<f32>(0.0, e)) * 0.9 + 7.0)) * 0.35;
  let gx = rims(qx).x - r1.x;
  let gy = rims(qy).x - r1.x;
  let lit = clamp(-(gx * sun.x + gy * sun.y) * 30.0, -1.0, 1.0) * (1.0 - smoothstep(0.0, wide * 2.0, r1.x));
  var lum = 0.9 + 0.025 * (r1.y - 0.5) + 0.035 * ridge + 0.05 * lit;
  // damper, greyer patches, and the crystals' grain, a few catching the lamp
  let fine = clamp(pxm / 60.0, 0.0, 1.0);
  lum = lum - 0.07 * smoothstep(0.55, 0.85, noise2(world * 0.23 + 3.0));
  lum = lum + (noise2(world * 40.0) - 0.5) * 0.07 * fine + (noise2(world * 6.0) - 0.5) * 0.04;
  let spark = step(0.988, hash2(floor(px / max(u.p0.z, 1.0))));
  lum = lum + spark * 0.07 * fine;
  // the grid, painted by hand: it wanders a little and the paint is thin in places
  let wob = vec2<f32>(noise2(world.yx * 0.7) - 0.5, noise2(world * 0.7 + 4.0) - 0.5) * 0.04;
  let thin = 0.5 + 0.5 * noise2(world * 3.0);
  let grid = max(paint_line(world.x + wob.x, pxm), paint_line(world.y + wob.y, pxm)) * thin;
  lum = mix(lum, 0.5, grid * 0.7);
  return vec4<f32>(lum, lum * 0.985, lum * 0.95, 1.0);
}
