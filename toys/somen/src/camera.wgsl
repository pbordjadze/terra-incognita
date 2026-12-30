// The rostrum camera and the print: the cels on the painted ground photographed onto black-and-white
// panchromatic negative, printed, and projected (SOURCES.md). Colours become greys by the stock's own
// sensitivity (reds darker than the eye sees them, greens lighter than blues), through its curve (a toe in
// the shadows, a shoulder in the whites); the grain is new in each frame; the frame sits a little
// differently in the gate each time (weave); the exposure breathes a little; the lens darkens the corners;
// now and then a speck of dust on the print.
// p0: drawing, weave x (px), weave y (px), exposure; p1: grain, dust, 0, 0.

fn stock(c: vec3<f32>) -> f32 {
  // a 1940s panchromatic negative's response, drawn (no measured curve is quoted)
  return dot(c, vec3<f32>(0.24, 0.62, 0.14));
}

fn curve(x: f32) -> f32 {
  // the print's tone: toe and shoulder
  let s = clamp(x, 0.0, 1.0);
  let t = s * s * (3.0 - 2.0 * s);
  let t2 = t * t * (3.0 - 2.0 * t);
  return mix(t, t2, 0.35) * 0.95 + 0.025;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let uv = (px + u.p0.yz) / size;
  let c = textureSample(tex, samp, uv).rgb;
  // the lens: a little softness, as a 1940s rostrum lens at its stop
  let o = 0.6 / size;
  let soft = (textureSample(tex, samp, uv + vec2<f32>(o.x, 0.0)).rgb + textureSample(tex, samp, uv - vec2<f32>(o.x, 0.0)).rgb
    + textureSample(tex, samp, uv + vec2<f32>(0.0, o.y)).rgb + textureSample(tex, samp, uv - vec2<f32>(0.0, o.y)).rgb) * 0.25;
  let col = mix(c, soft, 0.5);
  // the halation and the lens's diffusion: the lights spread a glow into what is around them, as the
  // whites of Masaoka's prints bloom (light scattered in the lens and back off the film's base)
  var halo = 0.0;
  for (var i = 0; i < 12; i = i + 1) {
    let a = f32(i) * 0.5236 + 0.26;
    let r = select(3.5, 8.0, i % 2 == 1) * size.y / 1278.0;
    let q = uv + vec2<f32>(cos(a), sin(a)) * r / size;
    halo = halo + smoothstep(0.55, 1.0, stock(textureSample(tex, samp, q).rgb));
  }
  halo = halo / 12.0;
  let lum = stock(col);
  var g = curve((lum + halo * 0.22 * (1.0 - lum * 0.6)) * u.p0.w);
  // the grain: clumps a few pixels across, strongest in the mid greys
  let d = u.p0.x;
  let n = noise2(px * 0.9 + vec2<f32>(d * 17.3, d * 7.1)) - 0.5;
  let n2 = hash2(px + vec2<f32>(d * 3.7, d * 1.9)) - 0.5;
  g = g + (n * 0.7 + n2 * 0.3) * u.p1.x * (0.4 + 2.4 * g * (1.0 - g));
  // the corners
  let q = (px / size - 0.5) * vec2<f32>(1.0, size.y / max(size.x, 1.0) * 0.6);
  g = g * (1.0 - 0.32 * dot(q, q));
  // dust: a rare speck, a different one each frame
  let cell = floor(px / 46.0);
  let h = hash2(cell + vec2<f32>(d * 0.73, d * 1.31));
  if (h > 1.0 - u.p1.y) {
    let at = (cell + vec2<f32>(hash2(cell + d), hash2(cell - d))) * 46.0;
    let r = length(px - at);
    g = mix(g, 0.08, smoothstep(2.2, 1.0, r) * 0.8);
  }
  // the print's tone: a nitrate print's faintly warm black
  let tone = vec3<f32>(g * 1.0, g * 0.985, g * 0.955);
  return vec4<f32>(tone, 1.0);
}
