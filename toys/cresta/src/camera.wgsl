// The light table under the camera, as Gisèle and Nag Ansorge worked (Étagnières, near Lausanne, from
// 1964): black quartz sand, sieved very fine, the grain used for enamels, on a sheet of glass lit from
// below; between each exposure she moved its lines and masses with a brush, and he framed and shot it a
// frame at a time. Tinted sand where the drawing needs a colour. What comes from the process, not a filter:
//   `tex`: the drawing, as the light that comes through the sand (white: bare glass; black: the sand at
//     its deepest; a colour: tinted sand). Its depth is -ln of that, the sand's own law of light.
//   grains: every exposure the sand lies anew (p0.z, the exposure), grain by grain, in clumps; where the
//     brush swept, its hairs leave fine parallel ridges, here along the run toward its vanishing point
//     (p0.xy) and level across the sky above the horizon (p1.y)
//   strays: a few grains always left, most where the sand lies, few on the swept glass
//   the lamp: brightest under the middle of the table
//   the film: the stock's curve, its grain new each frame, the light's flicker (p1.z)
//   speed (p1.w, 0..1): the faster the ride, the longer the brush's strokes along the run, as she would
//     drag the sand out toward the vanishing point to make it rush
// p0.w: pixels a point; p1.x: 1 for Reduce Motion (the sand holds still between exposures), plus 2 for
// the drawing alone, before the camera (CRESTA_RAW).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p0.w, 1.0);
  let raw = step(1.5, u.p1.x);
  let still = u.p1.x - 2.0 * raw;
  let speed = clamp(u.p1.w, 0.0, 1.0);
  let e = u.p0.z * (1.0 - still);
  // the sand never lies quite where it lay the exposure before: edges pushed again by the brush
  let boil = (vec2<f32>(noise2(px / (38.0 * ppp) + e * 1.7), noise2(px / (38.0 * ppp) + e * 2.3 + 9.0)) - 0.5)
    * 4.0 * ppp * (1.0 - still);
  let q = px + boil;
  let t = textureSampleLevel(tex, samp, q / u.size, 0.0).rgb;
  if (raw > 0.5) { return vec4<f32>(t, 1.0); }
  let depth = -log(max(t, vec3<f32>(0.025)));
  // the brush's hairs: along the run below the horizon, level across the sky above it
  let v = q - u.p0.xy;
  let a = atan2(v.x, max(v.y, 1.0));
  let along = noise2(vec2<f32>(a * (340.0 + 260.0 * speed), length(v) / ((26.0 + 90.0 * speed) * ppp)) + e * 0.31);
  let level = noise2(vec2<f32>(q.x / (70.0 * ppp), q.y / (1.7 * ppp)) + e * 0.27);
  let below = smoothstep(u.p1.y - 6.0 * ppp, u.p1.y + 6.0 * ppp, q.y);
  let hairs = mix(level, along, below);
  // grain by grain, in clumps
  let cell = floor(q / (0.7 * ppp));
  let grain = hash2(cell + vec2<f32>(e * 3.1, e * 1.3));
  // a stray grain: round, about a point across, here and there on the glass
  let sc = q / (2.2 * ppp);
  let sid = floor(sc);
  let sr = length(fract(sc) - vec2<f32>(0.5)) * 2.0;
  let clump = noise2(q / (12.0 * ppp) + e * 0.5) * 0.5 + noise2(q / (46.0 * ppp)) * 0.5;
  let deep = 0.6 + 0.5 * speed * below;
  let m = (0.62 + 0.76 * clump) * (0.7 + 0.6 * grain) * (1.0 - deep * 0.5 + deep * hairs);
  // a film of sand the sweep left on the bare glass, thicker in the hairs' ridges, and its strays
  let swept = 0.035 * hairs * hairs + 0.02 * clump;
  // strays gather where sand lies (the banks' films, the edges of the masses, the clumps), and are rare on
  // the glass the brush swept bare
  let sandy = smoothstep(0.06, 0.7, (depth.x + depth.y + depth.z) / 3.0) * (0.55 + 0.45 * clump);
  let few = mix(0.9993, 0.9955, sandy);
  let stray = step(few, hash2(sid * 1.37 + vec2<f32>(e * 0.7, 5.0))) * (1.0 - smoothstep(0.5, 0.9, sr)) * 1.6;
  let d = depth * m + vec3<f32>(swept + stray);
  var light = exp(-d);
  // the lamp under the glass
  let r = (px / u.size - vec2<f32>(0.5, 0.48)) * vec2<f32>(0.9, 1.0);
  let lamp = 1.0 - 0.32 * dot(r, r) * 2.0;
  light = light * lamp * u.p1.z;
  // the colour stock's curve and its grain
  let film = smoothstep(vec3<f32>(0.0), vec3<f32>(1.0), pow(clamp(light, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(0.85)));
  let fg = (hash2(floor(px / (1.4 * ppp)) + vec2<f32>(u.p0.z * 0.37, 1.0)) - 0.5) * 0.035 * (1.0 - 0.5 * still);
  let warm = vec3<f32>(1.0, 0.975, 0.93);
  return vec4<f32>(clamp(film * warm + vec3<f32>(fg) + vec3<f32>(0.012, 0.01, 0.008), vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
