// The moving sea: sixteen drawings of the waves, made once and cycled for ever under the cels, as John
// Fitzsimmons drew "a sequence of waves, sixteen frames to be cycled over McCay's drawings". Each drawing is a
// net of scalloped crest lines in perspective, rows of arcs that shrink and crowd toward the horizon; through the
// cycle each arc rises and falls in its own time and its cusps sway, so the sixteenth leads back into the first.
// One pass draws four of them, one in each channel (`u.film.z`: which four). t0 is the coast's cut.

const ROW: f32 = 80.0;   // km between rows of crests
const ARC: f32 = 190.0;  // km an arc spans

fn crest(p: vec2<f32>, ph: f32, px: vec2<f32>) -> f32 {
  let level = normalize(vec2<f32>(u.fwd.x, u.fwd.y));
  let side = vec2<f32>(level.y, -level.x);
  let rel = p - u.eye.xy;
  let a = dot(rel, level);
  let b = dot(rel, side);
  let r = floor(a / ROW);
  let ry = a - r * ROW;
  let rr = hash2(vec2<f32>(r, 3.1));
  let shift = (rr + select(0.0, 0.5, fract(r * 0.5) > 0.25)) * ARC
            + 0.07 * ARC * sin(6.2831853 * (ph + rr));
  // cells of uneven width, their cusps meeting on the row's line so each crest runs on unbroken
  let cx = (b + shift) / ARC + 0.35 * (noise2(vec2<f32>(b / ARC * 0.6, r * 1.3)) - 0.5) * 2.0;
  let c = floor(cx);
  let fx = cx - c;
  let rc = hash2(vec2<f32>(r, c));
  let amp = ROW * 0.75 * (0.35 + 0.65 * (0.5 + 0.5 * sin(6.2831853 * (ph + rc))));
  let base = ROW * 0.12;
  let arch = pow(sin(3.14159265 * fx), 0.75);
  let g = ry - (base + amp * arch);
  // the line, a steady width on screen, thinning into the distance
  // (the slope worked out, not fwidth(g), which leaps where one row hands over to the next)
  let sn = max(sin(3.14159265 * fx), 0.02);
  let slope = min(0.75 * pow(sn, -0.25) * 3.14159265 * abs(cos(3.14159265 * fx)), 8.0);
  let fw = max(fwidth(a) + amp * slope * fwidth(b) / ARC, 1e-4);
  let near = clamp(1.0 - (px.y - u.cam.w) / (u.cam.z - u.cam.w), 0.0, 1.0);
  let half_w = u.film.w * mix(0.55, 0.28, near);
  let line = 1.0 - smoothstep(half_w - 0.6, half_w + 0.6, abs(g) / fw);
  // drawn by hand: now and then an arc left out
  let kept = step(0.06, hash2(vec2<f32>(c * 1.7, r * 2.3)));
  let open = 1.0;
  // where the rows crowd closer than a few pixels they would only make grey: they fade
  let rows_px = ROW / max(fwidth(a), 1e-4);
  let fade = smoothstep(3.0, 9.0, rows_px);
  return line * open * kept * fade;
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
    let ph = (k0 + f32(c)) / 16.0;
    out[c] = crest(h.xy, ph, px) * sea;
  }
  return out * step(0.0, h.w);
}
