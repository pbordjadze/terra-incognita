// The camera and the print: the painted background with its cels laid over it (`tex`), photographed a
// frame at a time on Dufaycolor, a colour film whose base carries a fine mosaic, the réseau: lines of red
// filter, and between them rows of green and blue squares, at right angles to the red. Each patch of the
// emulsion behind it saw only its own filter's colour, and the reversed film is projected back through the
// same mosaic, so the colour on the screen is made of those little patches. Here the projector's
// enlargement makes the mosaic just visible, as it is up close on a print (`p1.y`, how strongly). The
// mosaic absorbs most of the lamp's light, so the picture is a little dim and soft; the stand's frame
// weaves a little in the gate (`p0.xy`, px) and the lamp flickers (`p0.w`); the grain is new each frame
// (`p0.z`). `p1.x`: pixels a point; `p1.z`: 1 for Reduce Motion (no weave, no flicker, no new grain).

fn ss(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.z;
  let q = px + u.p0.xy * (1.0 - still);
  // the lens: a little softness
  let o = ppp * 0.45;
  var c = textureSample(tex, samp, q / size).rgb * 0.4;
  c = c + textureSample(tex, samp, (q + vec2<f32>(o, 0.0)) / size).rgb * 0.15;
  c = c + textureSample(tex, samp, (q - vec2<f32>(o, 0.0)) / size).rgb * 0.15;
  c = c + textureSample(tex, samp, (q + vec2<f32>(0.0, o)) / size).rgb * 0.15;
  c = c + textureSample(tex, samp, (q - vec2<f32>(0.0, o)) / size).rgb * 0.15;

  // the réseau, fixed to the film (so it weaves with the picture): a cell a little over a point
  let cell = ppp * 1.15;
  let g = q / cell;
  let fy = fract(g.y);
  let fx = fract(g.x * 0.5);
  var filt = vec3<f32>(0.0);
  if (fy < 0.34) {
    filt = vec3<f32>(1.0, 0.08, 0.06);
  } else if (fx < 0.5) {
    filt = vec3<f32>(0.08, 1.0, 0.12);
  } else {
    filt = vec3<f32>(0.06, 0.14, 1.0);
  }
  // the patch shows its own colour of the scene (three times, as the eye adds the three back up)
  let seen = c * filt * 2.6;
  // (the mosaic is shown only where it has pixels enough to be drawn: a small render would alias it)
  let k = u.p1.y * ss(2.0, 3.2, cell);
  c = mix(c, seen, k);
  // the dye's colours: a little warm and soft in the greens, the darks not quite black
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = mix(vec3<f32>(lum), c, 0.92);
  c = c * vec3<f32>(1.02, 0.99, 0.93) + vec3<f32>(0.025, 0.022, 0.03);
  // the grain, and the lamp through a dense mosaic
  let e = u.p0.z * (1.0 - still);
  let gr = hash2(floor(px / (ppp * 0.7)) + vec2<f32>(e * 7.1, e * 3.3)) - 0.5;
  c = c * (1.0 + gr * 0.07);
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 0.75));
  c = c * (1.0 - 0.32 * pool * pool) * (1.0 + (u.p0.w - 1.0) * (1.0 - still)) * 0.97;
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
