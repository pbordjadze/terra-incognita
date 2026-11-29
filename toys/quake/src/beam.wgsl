// beam: the display tube. Each pixel sums the deflected scan lines that pass near it (no line hides
// another: they are traces of light), each line's brightness its beam's intensity, thinner and dimmer
// where it is steep (the beam crosses that stretch faster: the uncompensated tube), over what the
// phosphor still holds of the last frame.
@group(0) @binding(1) var lines: texture_2d<f32>;
@group(0) @binding(2) var prev: texture_2d<f32>;

fn deflection(i: i32, j: i32) -> vec2<f32> {
  let n = i32(u.raster.z);
  let t = textureLoad(lines, vec2<i32>(clamp(i, 0, n - 1), j), 0);
  let r = d_range();
  let d = r.x + (t.r * 255.0 * 256.0 + t.g * 255.0) / 65535.0 * (r.y - r.x);
  return vec2<f32>(d, t.b * 2.0);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let sp = u.raster.x;
  let ppp = u.screen.z;
  let lines_n = i32(u.raster.y);
  let n = u.raster.z;
  // the sample under this pixel, and the fraction toward the next
  let fx = fc.x / u.screen.x * n - 0.5;
  let i0 = i32(floor(fx));
  let f = fx - floor(fx);
  let px_a_sample = u.screen.x / n;
  // the lines that may pass here: from a little above this row to those a full deflection below
  let j_lo = i32(floor(fc.y / sp - 0.5 - BELOW));
  let j_hi = i32(ceil((fc.y + u.raster.w) / sp + ABOVE));
  let w_core = 0.45 * ppp;
  var e = 0.0;
  for (var j = max(j_lo, 0); j <= min(j_hi, lines_n - 1); j++) {
    let a = deflection(i0, j);
    let b = deflection(i0 + 1, j);
    let base = (f32(j) + 0.5) * sp;
    let y = base - mix(a.x, b.x, f);
    let z = mix(a.y, b.y, f);
    let slope = (b.x - a.x) / px_a_sample;
    let stretch = sqrt(1.0 + slope * slope);
    let dist = abs(fc.y - y) / stretch;
    let core = exp(-0.5 * dist * dist / (w_core * w_core));
    e += z * core / stretch;
  }
  let p = textureLoad(prev, vec2<i32>(fc.xy), 0).r;
  // the phosphor's afterglow: what was lit, a fraction of it, less a little (an 8-bit tube never quite clears)
  let keep = max(p * u.on.w - 0.004, 0.0);
  return vec4<f32>(clamp(e * 0.75 + keep, 0.0, 1.0), 0.0, 0.0, 1.0);
}
