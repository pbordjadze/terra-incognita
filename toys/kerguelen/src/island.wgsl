// The main island on the drawing, from its finer map (half a km a cell, `island.bin`): moor and rock in one
// flat wash of ochre, and the coast in the same ink and weight as the bloom's edges, the fjords and the
// Golfe du Morbihan cut into it. Laid over the sheet (premultiplied); clear outside the island's box.
//
// The field (half a km a cell): x how much of the cell is land (0..1).
// p0: the drawing's number, pixels a point, the cell's size (km). p1: the box on the map (km: x0, y0, x1, y1).

fn land_at(km: vec2<f32>) -> f32 {
  let c = clamp((km - u.p1.xy) / u.p0.z, vec2<f32>(0.5), u.grid - vec2<f32>(0.5));
  return fld(c).x;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.x;
  let k = u.p0.y;
  let s1 = vec2<f32>(fract(d * 0.6180339) * 97.0, fract(d * 0.4142135) * 89.0);
  // the pen's hand and the brush's, each wandering a little, new each drawing (km)
  let pen = vec2<f32>(noise2(world / 9.0 + s1) - 0.5, noise2(world / 9.0 + s1 + vec2<f32>(31.0, 7.0)) - 0.5) * 0.9;
  let brush = vec2<f32>(noise2(world / 14.0 - s1) - 0.5, noise2(world / 14.0 - s1 + vec2<f32>(13.0, 3.0)) - 0.5) * 1.4;
  let fl = land_at(world + pen);
  let fb = land_at(world + brush);
  let w_l = fwidth(fl);
  let w_b = fwidth(fb);
  let inside = step(u.p1.x, world.x) * step(world.x, u.p1.z) * step(u.p1.y, world.y) * step(world.y, u.p1.w);

  let fill = smoothstep(0.5 - w_b, 0.5 + w_b, fb);
  let weight = (0.85 + 0.5 * noise2(world / 6.0 + s1.yx)) * k;
  let dl = abs(fl - 0.5) / max(w_l, 1e-5);
  let line = 1.0 - smoothstep(1.2 * weight * 0.55, 1.2 * weight * 1.25, dl);
  let ochre = vec3<f32>(0.80, 0.60, 0.33) * vec3<f32>(1.0, 0.975, 0.92);
  let ink = vec3<f32>(0.07, 0.06, 0.07);
  let c = mix(ochre, ink, line);
  let a = max(fill, line) * inside;
  return vec4<f32>(c * a, a);
}
