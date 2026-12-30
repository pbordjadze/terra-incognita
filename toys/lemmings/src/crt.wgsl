// The television: the decoder's RGB drawn by three beams on a shadow-mask tube, a line at a time. `tex` is
// the page as the decoder put it out (480 half-dots across, 20 lines a row). Its lines show as lines, each
// beam's spot fatter where it is brighter; the video's limited bandwidth softens the edges along a line, and
// the colour a little more than the brightness; the mask's triads of phosphor; a glow in the glass round
// what is bright; the tube's corners darker. p0: the page's left, top, width and height (pixels);
// p1: x the page's lines, y pixels a point, z the lines the texture holds.

fn page(rx: f32, line: f32) -> vec3<f32> {
  let size = vec2<f32>(480.0, u.p1.z);
  return textureSampleLevel(tex, samp, vec2<f32>(rx, line + 0.5) / size, 0.0).rgb;
}

fn luma(c: vec3<f32>) -> f32 {
  return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let q = (px - u.p0.xy) / u.p0.zw;
  let lines = u.p1.x;
  let k = max(u.p1.y, 1.0);
  // the whole tube, the page and the black around it
  let rx = q.x * 480.0;
  let ry = q.y * lines;
  let line = clamp(floor(ry), 0.0, lines - 1.0);
  let inside = select(0.0, 1.0, q.x >= 0.0 && q.x <= 1.0 && q.y >= 0.0 && q.y <= 1.0);
  // along the line: the luminance's band, then the colour's narrower band
  let c0 = page(rx, line);
  let near = (page(rx - 0.7, line) + page(rx + 0.7, line)) * 0.5;
  let wide = (page(rx - 1.6, line) + page(rx + 1.6, line)) * 0.5;
  let soft = c0 * 0.6 + near * 0.4;
  let chroma = mix(soft - vec3<f32>(luma(soft)), wide - vec3<f32>(luma(wide)), 0.45);
  var c = vec3<f32>(luma(soft)) + chroma;
  // the beam's spot across the line: brighter, fatter
  let fy = fract(ry) - 0.5;
  let sigma = mix(0.26, 0.40, clamp(luma(c), 0.0, 1.0));
  let spot = exp(-(fy * fy) / (2.0 * sigma * sigma));
  c = c * mix(0.62, 1.12, spot);
  // the glow in the glass round bright things (lines above and below, further along)
  var glow = vec3<f32>(0.0);
  for (var j = -2; j <= 2; j = j + 1) {
    let l = clamp(line + f32(j) * 2.0, 0.0, lines - 1.0);
    glow = glow + page(rx - 3.0, l) + page(rx + 3.0, l);
  }
  c = c + glow * 0.018;
  // the shadow mask: red, green and blue phosphor in turn across the glass
  let triad = i32(floor(px.x / max(k * 0.6, 1.0))) % 3;
  var mask = vec3<f32>(0.86);
  if (triad == 0) { mask.r = 1.06; } else if (triad == 1) { mask.g = 1.06; } else { mask.b = 1.06; }
  c = c * mask;
  // the tube: its black is never quite black, its corners fall away
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.8);
  c = (c * inside + vec3<f32>(0.018, 0.02, 0.024)) * (1.0 - dot(v, v) * 0.42);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
