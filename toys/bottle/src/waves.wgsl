// The moving sea: sixteen drawings of the waves, made once and cycled for ever under the cels, as John
// Fitzsimmons drew "a sequence of waves, sixteen frames to be cycled over McCay's drawings". The film's sea, seen
// frame by frame (SOURCES.md), is no pattern: it is a loose net of long pen lines laid across the water in two
// slanting families that cross at a shallow angle, each line wandering, swelling and thinning as the pen's
// pressure changes, broken where the pen lifted, flattening and crowding toward the horizon. Through the cycle
// each line rolls along its length and sways across it, and each drawing is drawn again by hand, so the lines
// boil a little between drawings; the sixteenth leads back into the first. One pass draws four of them, one in
// each channel (`u.film.z`: which four). t0 is the coast's cut.

fn net(p: vec2<f32>, ph: f32, drawing: f32, px: vec2<f32>) -> f32 {
  let level = normalize(vec2<f32>(u.fwd.x, u.fwd.y));
  let side = vec2<f32>(level.y, -level.x);
  let rel = p - u.eye.xy;
  let a = dot(rel, level);
  let b = dot(rel, side);
  let near = clamp(1.0 - (px.y - u.cam.w) / (u.cam.z - u.cam.w), 0.0, 1.0);
  let pen = mix(1.0, 0.45, near);
  let one = family(b, a, 1.0, ph, drawing, pen, 0.0);
  let two = family(b, a, -1.0, ph + 0.37, drawing, pen, 0.0);
  return max(one, two * 0.85);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.cam.yz;
  let h = hit(px);
  let ll = lonlat(h.xy);
  let uv = coast_uv(ll);
  var sea = 1.0;
  if (all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0))) {
    let d = shore_of(textureSampleLevel(t0, samp, uv, 0.0));
    sea = 1.0 - smoothstep(-1.5, 0.0, d);
  }
  let k0 = u.film.z * 4.0;
  var out = vec4<f32>(0.0);
  for (var c = 0; c < 4; c++) {
    let drawing = k0 + f32(c);
    out[c] = net(h.xy, drawing / 16.0, drawing, px) * sea;
  }
  return out * step(0.0, h.w);
}
