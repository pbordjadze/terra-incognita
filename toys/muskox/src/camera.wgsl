// The camera and the print: the set as 35 mm colour film saw it, a frame at a time at 24 a second. The
// lens a little soft, the lamps' highlights haloed warm in the emulsion, the print's blacks lifted and its
// colours warm, the grain in clumps new each frame and coarser in the shadows, the gate's weave and now and
// then a jump at a splice, the lamps' flicker, dust and a hair on the print, a scratch running down a reel,
// the corners darker.
//
// p0: x the frame's number, y its flicker, z the exposure (a splice dips it, the payoff opens it), w still
// p1: x pixels a point

fn grab(uv: vec2<f32>) -> vec3<f32> { return textureSampleLevel(tex, samp, uv, 0.0).rgb; }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let fr = u.p0.x;
  let moving = 1.0 - u.p0.w;
  // the gate's weave: the frame sits a little differently each time
  let drift = vec2<f32>(sin(fr * 0.07) + 0.5 * sin(fr * 0.23), 0.6 * sin(fr * 0.05 + 1.0));
  let shake = vec2<f32>(hash2(vec2<f32>(fr, 3.1)), hash2(vec2<f32>(fr, 7.7))) - 0.5;
  let jump = step(0.985, hash2(vec2<f32>(floor(fr / 3.0), 1.3))) * 2.5;
  let weave = (shake * 1.1 + drift * 0.6 + vec2<f32>(0.0, jump)) * u.p1.x * moving;
  let uv = (px + weave) / u.size;
  let o = u.p1.x / u.size;
  var c = grab(uv) * 0.5 + (grab(uv + vec2<f32>(o.x, 0.0)) + grab(uv - vec2<f32>(o.x, 0.0)) + grab(uv + vec2<f32>(0.0, o.y)) + grab(uv - vec2<f32>(0.0, o.y))) * 0.125;
  // halation: the brightest light spreads in the emulsion, warm
  var glow = vec3<f32>(0.0);
  for (var i = 0; i < 6; i = i + 1) {
    let a = f32(i) * 1.047 + 0.3;
    let s = grab(uv + vec2<f32>(cos(a), sin(a)) * o * 7.0);
    glow = glow + max(s - vec3<f32>(0.82), vec3<f32>(0.0));
  }
  c = c + glow * vec3<f32>(0.5, 0.28, 0.16) * 0.35;
  c = c * u.p0.z * u.p0.y;
  // the print: a soft toe, warm, the greens held back
  let luma = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  c = mix(vec3<f32>(luma), c, 0.9);
  c = c * vec3<f32>(1.03, 1.0, 0.94);
  c = c / (1.0 + 0.18 * c);
  c = vec3<f32>(0.035, 0.03, 0.04) + c * 0.98;
  // grain: the emulsion's clumps, two sizes, new each frame, coarser and stronger in the shadows
  let pt = max(u.p1.x, 1.0);
  let o1 = vec2<f32>(fr * 13.7, fr * 3.3);
  let g1 = noise2(px / (1.1 * pt) + o1) - 0.5;
  let g2 = noise2(px / (2.6 * pt) + o1 * 1.7 + vec2<f32>(5.0)) - 0.5;
  let g3 = hash2(floor(px / (0.7 * pt)) + o1) - 0.5;
  let g = 0.55 * g1 + 0.35 * g2 + 0.25 * g3;
  c = c + vec3<f32>(g * 1.05, g, g * 0.92) * (0.13 - 0.07 * luma) * (0.4 + 0.6 * moving);
  // dust on the print: a few dark specks a frame, now and then a hair caught in the gate
  for (var i = 0; i < 3; i = i + 1) {
    let k = vec2<f32>(fr, f32(i) * 17.0);
    let at = vec2<f32>(hash2(k), hash2(k + vec2<f32>(4.1, 2.2))) * u.size;
    let r = (0.8 + 2.2 * hash2(k + vec2<f32>(9.0, 1.0))) * pt;
    let on = step(0.45, hash2(k + vec2<f32>(3.3, 7.1))) * moving;
    c = c * (1.0 - on * 0.75 * (1.0 - smoothstep(r * 0.5, r, length(px - at))));
  }
  let hk = floor(fr / 9.0);
  let hair_on = step(0.8, hash2(vec2<f32>(hk, 5.5))) * moving;
  let hc = vec2<f32>(hash2(vec2<f32>(hk, 1.1)), hash2(vec2<f32>(hk, 2.2))) * u.size;
  let hq = px - hc;
  let hcurve = hq.y - 0.004 * hq.x * hq.x / pt + 12.0 * pt * sin(hq.x / (40.0 * pt));
  let hair = (1.0 - smoothstep(0.4 * pt, 1.1 * pt, abs(hcurve))) * (1.0 - smoothstep(30.0 * pt, 60.0 * pt, abs(hq.x)));
  c = c * (1.0 - 0.6 * hair * hair_on);
  // a scratch down the reel: a thin pale line that wanders a little, for a few seconds at a time
  let sk = floor(fr / 70.0);
  let sc_on = step(0.5, hash2(vec2<f32>(sk, 8.8))) * moving;
  let sx = hash2(vec2<f32>(sk, 3.7)) * u.size.x + 3.0 * pt * sin(px.y / (200.0 * pt) + fr * 0.3);
  c = c + vec3<f32>(0.09) * sc_on * (1.0 - smoothstep(0.3 * pt, 0.9 * pt, abs(px.x - sx)));
  // the corners
  let q = px / u.size - vec2<f32>(0.5);
  c = c * (1.0 - 0.55 * dot(q * vec2<f32>(1.1, 0.8), q * vec2<f32>(1.1, 0.8)));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
