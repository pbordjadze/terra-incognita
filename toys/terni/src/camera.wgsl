// The rostrum and the 16 mm camera, as the Cerchio brothers describe their field: one drawing of the
// setting on paper under the lens, and over it a sheet of tracing paper ("carta da lucido", which they chose
// because it is cheap and easy to draw and colour on, though less clear than the professionals' celluloid,
// "like a thin frosted glass") carrying the moving parts, a new sheet for each picture. Shot a frame at a
// time on black-and-white 16 mm and projected. What comes from the process, not a filter:
//   tex.r: the ground drawing's graphite (where the tracing sheet's own marks don't cover it)
//   tex.g: the tracing sheet's graphite
//   tex.b: where the tracing sheet lies close over a moving part, its frost showing (`Pencil::frost`)
//   the ground paper's tooth: fixed, the one drawing for the whole scene (p1.y its seed)
//   the tracing paper: a milky veil over everything beneath it, its fibres different on every sheet (p0.y),
//     its graphite lying on a smoother, frosted surface
//   the film: a frame's exposure a little off the last (p0.z), the stock's curve, its grain new each frame
//     (p0.x), the gate's weave, the projector's fall-off at the corners
// p0.w: pixels a point; p1.x: 1 for Reduce Motion (no weave, no flicker, the grain stilled).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.w, 1.0);
  let e = u.p0.x;
  let still = u.p1.x;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * 0.8 * ppp * (1.0 - still);
  let qs = px + weave;
  let s = textureSample(tex, samp, qs / size);
  let g_ground = s.r;
  let g_trace = s.g;

  // the ground paper's tooth: graphite catches on its peaks
  let tp = qs / ppp;
  let gs = u.p1.y;
  let tooth = noise2(qs * 0.6 + vec2<f32>(gs * 17.0, gs * 3.0)) * 0.45
            + noise2(tp * 0.7 + vec2<f32>(gs * 5.0, gs * 11.0)) * 0.35
            + noise2(tp * 0.12 + vec2<f32>(gs, gs * 2.0)) * 0.2;
  // graphite rides the paper's peaks: a light stroke only catches the highest, a hard one fills the valleys
  let dep_g = clamp(g_ground * (0.1 + 1.7 * tooth * tooth) + g_ground * g_ground * 0.35, 0.0, 1.0);
  var lum = 0.97 - 0.8 * dep_g;

  // the tracing sheet over it: a milky veil, a little uneven, with its own fibres
  let ts = u.p0.y;
  let fib = noise2(tp * vec2<f32>(0.05, 0.6) + vec2<f32>(ts * 13.0, ts * 7.0)) * 0.6
          + noise2(tp * 0.22 + vec2<f32>(ts * 3.0, ts * 19.0)) * 0.4;
  let veil = 0.07 + 0.04 * (fib - 0.5);
  lum = mix(lum, 0.93, veil);
  // where the sheet lies close over a moving part (tex.b): its frost shows as a milky patch, grey with the
  // graphite the hand rubbed into it, and the patch's edge a fine darker line
  let fr = clamp(s.b, 0.0, 1.0);
  let smear = noise2(tp * 0.35 + vec2<f32>(ts * 7.0, ts * 2.0));
  lum = mix(lum, 0.95, 0.38 * fr);
  lum = lum * (1.0 - 0.07 * fr * smear);
  let rim = clamp(1.0 - abs(fr - 0.45) * 3.2, 0.0, 1.0);
  lum = lum * (1.0 - 0.22 * rim * rim);
  // its graphite lies on the frosted face, a smoother tooth than the paper's
  let tt = noise2(qs * 0.7 + vec2<f32>(ts * 5.0, ts)) * 0.6 + noise2(tp * 0.5 + vec2<f32>(ts, ts * 3.0)) * 0.4;
  let dep_t = clamp(g_trace * (0.35 + 1.1 * tt) + g_trace * g_trace * 0.2, 0.0, 1.0);
  lum = lum * (1.0 - 0.86 * dep_t);

  // the lamps over the rostrum: a broad pool, the corners a little darker
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 0.7));
  lum = lum * (1.0 - 0.22 * pool * pool);

  // the exposure and the stock
  lum = clamp(lum * u.p0.z, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.5);

  // grain: clumps of silver, new each frame, strongest in the greys
  let cell = floor(px / (1.2 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.05 * (0.35 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.7 * still);

  // a speck of dust in the gate now and then
  let h = hash2(vec2<f32>(e * 0.37, 2.1));
  let at = vec2<f32>(hash2(vec2<f32>(e, 3.0)), hash2(vec2<f32>(4.0, e))) * size;
  let d = length(px - at) / ((1.5 + 2.0 * hash2(vec2<f32>(e, 9.0))) * ppp);
  let on = select(0.0, 1.0, h > 0.85) * (1.0 - still);
  lum = mix(lum, lum * 0.3, on * clamp(1.5 - d, 0.0, 1.0));

  // the projector
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.3;
  lum = lum * (1.0 - 0.3 * vig * vig * vig);
  // a black-and-white print under a tungsten lamp: barely warm
  let col = vec3<f32>(lum, lum * 0.98, lum * 0.94) + vec3<f32>(0.012, 0.012, 0.012);
  return vec4<f32>(col, 1.0);
}
