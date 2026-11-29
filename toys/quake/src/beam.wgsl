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
  let px_a_sample = u.screen.x / n;
  // the lines that may pass here: from a little above this row to those a full deflection below
  let j_lo = i32(floor(fc.y / sp - 0.5 - BELOW));
  let j_hi = i32(ceil((fc.y + u.raster.w) / sp + ABOVE));
  let w_core = 0.45 * ppp;
  var e = 0.0;
  for (var j = max(j_lo, 0); j <= min(j_hi, lines_n - 1); j++) {
    let base = (f32(j) + 0.5) * sp;
    // the line near here as three straight pieces between its samples: a steep stretch stays unbroken
    var pts: array<vec3<f32>, 4>;
    for (var m = 0; m < 4; m++) {
      let i = i0 - 1 + m;
      let d = deflection(i, j);
      pts[m] = vec3<f32>((f32(i) + 0.5) * px_a_sample, base - d.x, d.y);
    }
    var best = 1e9;
    var z = 0.0;
    var stretch = 1.0;
    for (var m = 0; m < 3; m++) {
      let a = pts[m].xy;
      let b = pts[m + 1].xy;
      let ab = b - a;
      let h = clamp(dot(fc.xy - a, ab) / max(dot(ab, ab), 1e-4), 0.0, 1.0);
      let q = fc.xy - (a + ab * h);
      let dd = dot(q, q);
      if (dd < best) {
        best = dd;
        z = mix(pts[m].z, pts[m + 1].z, h);
        stretch = length(ab) / max(abs(ab.x), 1e-3);
      }
    }
    let core = exp(-0.5 * best / (w_core * w_core));
    e += z * core / sqrt(stretch);
  }
  let p = textureLoad(prev, vec2<i32>(fc.xy), 0).r;
  // the phosphor's afterglow: what was lit, a fraction of it, less a little (an 8-bit tube never quite clears)
  let keep = max(p * u.on.w - 0.004, 0.0);
  return vec4<f32>(clamp(e * 0.75 + keep, 0.0, 1.0), 0.0, 0.0, 1.0);
}
