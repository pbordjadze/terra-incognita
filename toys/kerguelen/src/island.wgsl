// The main island on the drawing, from its finer map (half a km a cell, `island.bin`): one flat wash of
// orange, its specks left out, the fjords and the Golfe du Morbihan cut into it. Its coast is inked over it
// as one line (`drawing.rs`). Laid over the sheet (premultiplied); clear outside the island's box.
//
// The field (half a km a cell): x how much of the cell is land (0..1).
// p0: the drawing's number, pixels a point, the cell's size (km). p1: the box on the map (km: x0, y0, x1, y1).

fn land_at(km: vec2<f32>) -> f32 {
  let c = clamp((km - u.p1.xy) / u.p0.z, vec2<f32>(0.5), u.grid - vec2<f32>(0.5));
  return fld(c).x;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let inside = step(u.p1.x, world.x) * step(world.x, u.p1.z) * step(u.p1.y, world.y) * step(world.y, u.p1.w);
  let f = land_at(world);
  let w = fwidth(f);
  let fill = smoothstep(0.5 - w, 0.5 + w, f) * inside;
  let c = vec3<f32>(0.92, 0.42, 0.16) * vec3<f32>(1.0, 0.975, 0.92);
  return vec4<f32>(c * fill, fill);
}
