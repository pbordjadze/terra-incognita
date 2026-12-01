// The camera and the lab: the exposure the lens laid on the film (far_t, the cube root of light / ESCALE, and
// near_t, light / ESCALE, both in colour; lab.rs) is
// seen by a black-and-white stock, developed as a negative and printed as a positive, as Lichtspiel schwarz
// weiss grau (Moholy-Nagy, Berlin, 1930) was shot, black, white and grey.
//
// u.p0 = (film frame, reduce motion, -, pixels a point); u.p2.z the negative. Within a frame nothing changes: the grain, the
// weave of the film in the gate and the shutter's flicker are each frame's own, at 24 frames a second.
//
// - The stock's colour sensitivity (SENS) is an early panchromatic film's, blue-heavy and weak in the red: a
//   reading, the film's stock is not recorded. A sodium lamp prints darker than a white one of the same power.
// - Halation: a bright point's light scatters in the emulsion and back off the film base into a soft ring.
// - The negative's density follows its characteristic (H and D) curve in log exposure, with its grain in that
//   density, coarsest where the negative is densest; the print is exposed through the negative and follows its
//   own curve, so the print's blacks and whites are the two curves' toes and shoulders.
// - Dirt on the negative prints white: now and then a speck.
// - A gust prints a few frames as the negative, as Lichtspiel has a brief negative passage.

const ESCALE: f32 = 4.0;
const SENS: vec3<f32> = vec3<f32>(0.22, 0.36, 0.42);

fn logistic(x: f32) -> f32 { return 1.0 / (1.0 + exp(-x)); }

fn take(q: vec2<f32>) -> vec3<f32> {
  let uv = q / u.size;
  let f = textureSampleLevel(far_t, samp, uv, 0.0).rgb;
  let n = textureSampleLevel(near_t, samp, uv, 0.0);
  // the boats' black shapes (the near layer's alpha) hide the far light behind them
  return f * f * f * (1.0 - n.a) + n.rgb;
}

// the light on the film at q
fn grab(q: vec2<f32>) -> vec3<f32> {
  return take(q);
}

fn develop(px: vec2<f32>) -> vec4<f32> {
  let k = u.p0.x;
  let moving = 1.0 - u.p0.y;
  let ppp = u.p0.w;
  // the film's weave in the gate: a jitter each frame and a slow drift
  let jit = vec2<f32>(hash2(vec2<f32>(k, 3.1)), hash2(vec2<f32>(k, 7.7))) - 0.5;
  let drift = vec2<f32>(sin(k * 0.13), sin(k * 0.071 + 1.0));
  let q = px + (jit * vec2<f32>(0.35, 0.7) + drift * vec2<f32>(0.25, 0.45)) * ppp * moving;
  let e = grab(q);
  var halo = vec3<f32>(0.0);
  for (var i = 0; i < 8; i++) {
    let ang = f32(i) * 0.7853982 + 0.39;
    let o = vec2<f32>(cos(ang), sin(ang)) * ppp;
    halo += grab(q + o * 3.0) * 0.6 + grab(q + o * 9.0) * 0.3;
  }
  let ex = (e + halo * 0.04) * ESCALE;
  let flicker = 1.0 + (hash2(vec2<f32>(k, 1.3)) - 0.5) * 0.07 * moving;
  let lum = dot(ex, SENS) * flicker;
  // the negative
  let le = log2(lum + 0.0006) * 0.30103;
  var dn = 0.14 + 1.85 * logistic((le + 1.15) * 2.2);
  // its grain: clumps of silver a pixel or two across, a fresh crop each frame
  let gs = max(ppp * 0.55, 1.0);
  let g1 = hash2(floor(px / gs) + vec2<f32>(k * 17.0, k * 31.0));
  let g2 = hash2(floor(px / (gs * 1.7) + 0.5) + vec2<f32>(k * 5.0, k * 11.0));
  dn += (g1 + g2 - 1.0) * 0.16 * sqrt(dn);
  // a speck of dirt on the negative now and then
  if (hash2(vec2<f32>(k, 5.5)) < 0.22) {
    let c = vec2<f32>(hash2(vec2<f32>(k, 8.1)), hash2(vec2<f32>(k, 9.2))) * u.size;
    let r = (1.0 + 2.5 * hash2(vec2<f32>(k, 4.4))) * ppp * 0.6;
    dn += 1.6 * (1.0 - smoothstep(r * 0.6, r, length(px - c)));
  }
  // the print, exposed through the negative
  let dp = 0.04 + 2.6 * logistic((1.1 - dn) * 3.8);
  var t = pow(10.0, -dp);
  // a gust's few frames printed as the negative, as Lichtspiel's brief negative passage
  t = mix(t, 1.0 - t * 0.9, step(0.5, u.p2.z));
  // the lens's fall-off toward the corners
  let r = (px - u.size * 0.5) / max(u.size.x, u.size.y);
  t *= 1.0 - 0.9 * dot(r, r);
  return vec4<f32>(vec3<f32>(t), 1.0);
}
