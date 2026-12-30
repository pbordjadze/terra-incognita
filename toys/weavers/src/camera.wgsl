// The stand camera over the drawtoon's sheet: cartridge paper under two fixed lamps, the colourists'
// sky wash laid on it (pale blue by day, the dusk's orange at the horizon, the night's indigo), the
// sheet's ink and wash on top, feathered a little into the paper's fibre and thinner on its tooth; then
// the print: the gate's small weave from frame to frame, the lamps' flicker, grain, a speck of dust.
//
// p0: frame number, day, dusk, night; p1: points per pixel, the horizon (px), the stand's zoom, the
// zoom's centre (px, y).

fn fibre(q: vec2<f32>, ppp: f32) -> f32 {
  return noise2(q / (1.3 * ppp)) * 0.45 + noise2(q / (4.5 * ppp)) * 0.35 + noise2(q / (19.0 * ppp)) * 0.2;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let frame = u.p0.x;
  let day = u.p0.y;
  let dusk = u.p0.z;
  let night = u.p0.w;
  let ppp = max(u.p1.x, 0.5);
  let horizon = u.p1.y;
  let zoom = max(u.p1.z, 1.0);
  let c = vec2<f32>(u.size.x * 0.5, u.p1.w);
  // the gate's weave: the whole frame shifts a little, frame to frame
  let weave = vec2<f32>(hash2(vec2<f32>(frame, 1.7)) - 0.5, hash2(vec2<f32>(frame, 9.3)) - 0.5) * 0.9 * ppp;
  let q = c + (px + weave - c) / zoom;
  let f = fibre(q, ppp);
  var paper = vec3<f32>(0.948, 0.918, 0.842) * (0.955 + 0.075 * f);
  // the two lamps over the stand: brighter left of centre and right of centre, falling off to the edges
  let uv = q / u.size;
  let l1 = exp(-dot(uv - vec2<f32>(0.3, 0.35), uv - vec2<f32>(0.3, 0.35)) * 2.2);
  let l2 = exp(-dot(uv - vec2<f32>(0.72, 0.6), uv - vec2<f32>(0.72, 0.6)) * 2.2);
  paper = paper * (0.9 + 0.07 * l1 + 0.07 * l2);
  // the sky wash: above the horizon, laid with a loaded brush (granulation, a wobbling lower edge)
  let gran = noise2(q / (2.2 * ppp)) * 0.6 + noise2(q / (11.0 * ppp)) * 0.4;
  let edge = horizon + (noise2(vec2<f32>(q.x / (30.0 * ppp), 3.0)) - 0.5) * 14.0 * ppp;
  let sky = smoothstep(edge + 6.0 * ppp, edge - 18.0 * ppp, q.y);
  let height = clamp((horizon - q.y) / max(horizon, 1.0), 0.0, 1.0);
  let blue = mix(vec3<f32>(0.86, 0.9, 0.94), vec3<f32>(0.66, 0.77, 0.9), height);
  paper = paper * mix(vec3<f32>(1.0), blue, sky * day * (0.75 + 0.25 * gran));
  let glow = exp(-height * 4.0) * sky;
  paper = paper * mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.7, 0.45), glow * dusk * (0.8 + 0.2 * gran));
  // the night: indigo over everything, deepest high in the sky
  let indigo = mix(vec3<f32>(0.33, 0.33, 0.42), mix(vec3<f32>(0.2, 0.23, 0.38), vec3<f32>(0.1, 0.12, 0.24), height), sky);
  paper = paper * mix(vec3<f32>(1.0), indigo, night * (0.9 + 0.1 * gran));
  // the sheet: ink and wash, its edges feathered into the fibre
  let o = (vec2<f32>(noise2(q * 0.22 / ppp), noise2(q * 0.22 / ppp + vec2<f32>(17.0, 3.0))) - 0.5) * 0.6 * ppp;
  let s = textureSample(tex, samp, (q + o) / u.size);
  let take = clamp(1.04 - 0.16 * f, 0.0, 1.0);
  // what is not light (the add shapes leave alpha untouched) sits on the paper
  let a = clamp(s.a * take, 0.0, 1.0);
  var col = s.rgb * mix(1.0, take, step(0.001, s.a)) + paper * (1.0 - a);
  // ink and wash are dimmed by the night's light too, less than the paper
  col = col * mix(vec3<f32>(1.0), vec3<f32>(0.7, 0.72, 0.85), night * a);
  // the print: flicker, grain, dust
  let flick = 1.0 + 0.025 * (hash2(vec2<f32>(frame, 4.4)) - 0.5);
  let grain = (hash2(floor(px / (1.5 * ppp)) + vec2<f32>(frame * 0.37, frame * 0.11)) - 0.5) * 0.045;
  col = col * flick + vec3<f32>(grain);
  let dust_at = vec2<f32>(hash2(vec2<f32>(frame, 2.0)), hash2(vec2<f32>(frame, 5.0))) * u.size;
  let dust = smoothstep(2.2 * ppp, 0.8 * ppp, length(px - dust_at)) * step(0.6, hash2(vec2<f32>(frame, 8.0)));
  col = mix(col, vec3<f32>(0.12, 0.1, 0.09), dust * 0.7);
  // the lens falls off at the corners
  let d = (px / u.size - 0.5) * vec2<f32>(1.0, u.size.y / max(u.size.x, 1.0) * 0.6);
  col = col * (1.0 - 0.22 * dot(d, d));
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
