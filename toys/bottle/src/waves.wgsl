// The moving sea: sixteen drawings of the waves, made once and cycled for ever under the cels, as John
// Fitzsimmons drew "a sequence of waves, sixteen frames to be cycled over McCay's drawings". The film's sea, seen
// frame by frame (SOURCES.md), is no pattern: it is a loose net of long pen lines laid across the water in two
// slanting families that cross at a shallow angle, each line wandering, swelling and thinning as the pen's
// pressure changes, broken where the pen lifted, flattening and crowding toward the horizon. Through the cycle
// each line rolls along its length and sways across it, and each drawing is drawn again by hand, so the lines
// boil a little between drawings; the sixteenth leads back into the first. One pass draws four of them, one in
// each channel (`u.film.z`: which four). t0 is the coast's cut.

const GAP: f32 = 80.0;    // km between the lines of a family
const SLANT: f32 = 0.28;  // radians each family slants from the level

// One family's line nearest p (rel: km from the eye, b across the view, a along it), as ink (0..1).
fn family(b: f32, a: f32, sgn: f32, ph: f32, drawing: f32, px: vec2<f32>) -> f32 {
  let cs = cos(SLANT);
  let sn = sin(SLANT) * sgn;
  let along = b * cs + a * sn;
  let across = -b * sn + a * cs;
  let k0 = floor(across / GAP);
  let tau = 6.2831853;
  var best = 1e9;
  var bk = 0.0;
  for (var j = -2; j <= 2; j++) {
    let k = k0 + f32(j);
    let rk = hash2(vec2<f32>(k, sgn * 7.0 + 3.0));
    // the line's own wander, its roll through the cycle, and this drawing's hand
    let m = GAP * 0.16 * sin(along / 150.0 + rk * tau + tau * ph)
          + GAP * 0.07 * sin(along / 55.0 + rk * 17.0 - tau * ph * 2.0)
          + GAP * 0.70 * (noise2(vec2<f32>(along / 600.0, k * 1.7 + sgn)) - 0.5)
          + GAP * 0.09 * sin(tau * ph + rk * 11.0)
          + GAP * 0.05 * (noise2(vec2<f32>(along / 70.0 + drawing * 5.3, k * 2.9)) - 0.5);
    let d = across - (k * GAP + m);
    if (abs(d) < abs(best)) { best = d; bk = k; }
  }
  // the pen: its pressure along the line, where it lifted, how dark the ink lay
  let press = noise2(vec2<f32>(along / 140.0 + drawing * 0.37, bk * 3.3 + sgn * 5.0));
  let lift = noise2(vec2<f32>(along / 330.0 + bk * 4.1, sgn * 9.0 + drawing * 0.11));
  let kept = smoothstep(0.28, 0.36, lift);
  let fw = max(fwidth(across), 1e-4);
  let near = clamp(1.0 - (px.y - u.cam.w) / (u.cam.z - u.cam.w), 0.0, 1.0);
  let half_w = u.film.w * mix(0.2, 0.75, press) * mix(1.0, 0.45, near);
  let line = 1.0 - smoothstep(half_w - 0.6, half_w + 0.6, abs(best) / fw);
  let dark = mix(0.45, 0.9, hash2(vec2<f32>(bk, sgn + 21.0)));
  // where the lines crowd closer than a few pixels they would only make grey: they fade
  let fade = smoothstep(3.5, 10.0, GAP / fw);
  return line * kept * dark * fade;
}

fn net(p: vec2<f32>, ph: f32, drawing: f32, px: vec2<f32>) -> f32 {
  let level = normalize(vec2<f32>(u.fwd.x, u.fwd.y));
  let side = vec2<f32>(level.y, -level.x);
  let rel = p - u.eye.xy;
  let a = dot(rel, level);
  let b = dot(rel, side);
  let one = family(b, a, 1.0, ph, drawing, px);
  let two = family(b, a, -1.0, ph + 0.37, drawing, px);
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
