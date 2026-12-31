// The camera and the print: the card on the stand (`tex`) shot a frame at a time on a 16 mm Bolex and seen
// as a colour print of the 1970s was seen on television. What comes from the process, not a filter:
//   the stand: two lamps over it, a warm pool of light falling off to the corners
//   the camera: the frame sits a little differently in the gate each exposure (p0.xy, px), and the lamps
//     and the clicked shutter give each exposure its own brightness (p0.z)
//   the lens: a little soft, a touch of glow round the brightest card
//   the stock: colour film's S curve and its dye clouds, new in every exposure (p0.w), strongest in the
//     mid-tones; the blacks a little lifted and warm, the colours a little muted
//   the print: dust on it now and then
// p1.x: pixels a point; p1.y: 1 for Reduce Motion (no weave, flicker or grain change).

fn sat(c: vec3<f32>, k: f32) -> vec3<f32> {
  let l = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  return mix(vec3<f32>(l), c, k);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let e = select(u.p0.w, 0.0, still > 0.5);
  let q = px + u.p0.xy;
  let uv = q / size;
  // the lens: the card read a little soft
  let o = 0.8 * ppp / size;
  var c = textureSample(tex, samp, uv).rgb * 0.6;
  c = c + 0.1 * (textureSample(tex, samp, uv + vec2<f32>(o.x, 0.0)).rgb
               + textureSample(tex, samp, uv - vec2<f32>(o.x, 0.0)).rgb
               + textureSample(tex, samp, uv + vec2<f32>(0.0, o.y)).rgb
               + textureSample(tex, samp, uv - vec2<f32>(0.0, o.y)).rgb);

  // the lamps over the stand: a warm pool, a little off centre
  let r = (px / size - vec2<f32>(0.48, 0.45)) * vec2<f32>(1.0, size.y / size.x * 0.55);
  let lamp = 1.04 - 0.38 * dot(r, r);
  c = c * lamp * vec3<f32>(1.03, 1.0, 0.94) * u.p0.z;

  // the stock's curve, its muted colour and warm lifted blacks
  c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.2));
  let s = c * c * (3.0 - 2.0 * min(c, vec3<f32>(1.0)));
  c = mix(c, s, 0.45);
  c = sat(c, 0.86);
  c = vec3<f32>(0.035, 0.028, 0.03) + c * vec3<f32>(0.95, 0.94, 0.9);

  // dye clouds: grain a pixel or two across, new each exposure, each layer its own
  let cell = floor(px / (1.1 * ppp));
  let g = vec3<f32>(
    hash2(cell + vec2<f32>(e * 7.13, e * 3.31)),
    hash2(cell * 1.31 + vec2<f32>(e * 1.9, 4.0)),
    hash2(cell * 0.77 + vec2<f32>(5.0, e * 2.7))
  ) - 0.5;
  let lum = dot(c, vec3<f32>(0.33));
  c = c + (g * 0.6 + vec3<f32>(g.x + g.y + g.z) * 0.25) * 0.075 * (0.3 + 2.2 * lum * (1.0 - lum));

  // dust on the print: a dark speck in some exposures
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.2 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    c = mix(c, c * 0.3, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // the screen's corners
  let v = length((px / size - 0.5) * vec2<f32>(1.0, 0.8)) * 1.25;
  c = c * (1.0 - 0.3 * v * v * v);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
