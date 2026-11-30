// The camera and the lab: the exposure the lens laid on the film (far_t, the cube root of light / ESCALE, and
// near_t, light / ESCALE, both in colour; lab.rs) is
// seen by a black-and-white stock, developed as a negative and printed as a positive, as Lichtspiel schwarz
// weiss grau (Moholy-Nagy, Berlin, 1930) was shot, black, white and grey.
//
// u.p0 = (film frame, reduce motion, the machine's weight, pixels a point); u.p1 and u.p2 the machine
// (`machine`). Within a frame nothing changes: the grain, the
// weave of the film in the gate and the shutter's flicker are each frame's own, at 24 frames a second.
//
// - The stock's colour sensitivity (SENS) is an early panchromatic film's, blue-heavy and weak in the red: a
//   reading, the film's stock is not recorded. A sodium lamp prints darker than a white one of the same power.
// - Halation: a bright point's light scatters in the emulsion and back off the film base into a soft ring.
// - The negative's density follows its characteristic (H and D) curve in log exposure, with its grain in that
//   density, coarsest where the negative is densest; the print is exposed through the negative and follows its
//   own curve, so the print's blacks and whites are the two curves' toes and shoulders.
// - Dirt on the negative prints white: now and then a speck.
// - The film is exposed twice: the second time on the Light Prop's machine, a plate turning in a searchlight
//   (`machine`), laid over the strait as Lichtspiel lays the Prop over itself.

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

// The Light Prop's machine, superimposed: the light a searchlight throws through a plate as it turns (its
// shadow and light laid on the night as the Prop threw them on its wall). The plate is a hexagonal ice crystal
// drawn as the Prop's perforated, polished disc: rings of holes, six ribs (a plate crystal's sector ridges, the
// Prop's rods) casting hard lines, and a rim that catches the light. It is tilted (squash) and spun.
// Returns the light thrown at q.
fn plate(q: vec2<f32>, c: vec2<f32>, rad: f32, ang: f32, squash: f32) -> f32 {
  var d = q - c;
  d.y = d.y / max(squash, 0.05);
  let cs = cos(ang);
  let sn = sin(ang);
  d = vec2<f32>(cs * d.x + sn * d.y, -sn * d.x + cs * d.y) / rad;
  let r = length(d);
  if (r > 1.25) { return 0.0; }
  let th = atan2(d.y, d.x);
  let sec = 1.0471976;
  let m = th - sec * floor(th / sec) - sec * 0.5;
  let hexr = 0.8660254 / cos(m);
  let rh = r / hexr;
  let aa = 1.4 / (rad * max(squash, 0.05));
  // the rim, polished, catches the light; outside it a faint spill of the searchlight
  let rim = 1.0 - smoothstep(0.006, 0.006 + aa, abs(rh - 1.0));
  var v = rim * (0.5 + 0.5 * max(d.x, 0.0)) + 0.05 * (1.0 - smoothstep(1.0, 1.25, rh));
  if (rh < 1.0) {
    // rings of perforations, each ring a little turned from the last
    var hole = 0.0;
    for (var k = 1; k <= 6; k++) {
      let rk = f32(k) * 0.14;
      let nk = f32(6 * k);
      let stp = 6.2831853 / nk;
      let off = f32(k) * 0.37;
      let i = round((th - off) / stp);
      let pc = rk * vec2<f32>(cos(i * stp + off), sin(i * stp + off));
      let hr = 0.022 + 0.004 * f32(k);
      hole = max(hole, 1.0 - smoothstep(hr - aa, hr + aa, length(d - pc)));
    }
    // the plate's face itself: a dim polish, brighter toward one side as the light rakes it
    // the searchlight behind it is hottest in the middle
    v += hole * (1.0 - 0.75 * r * r) + 0.03 * (0.6 + 0.4 * d.x);
    // its six ribs throw hard dark lines across it
    let rib = abs(sin(th * 3.0)) * r;
    v *= smoothstep(0.012, 0.012 + aa, rib);
    // and a ring groove part way out
    v *= smoothstep(0.008, 0.008 + aa, abs(rh - 0.58));
  }
  return v;
}

// The Prop's wire netting in a second, smaller spotlight turning the other way: a bright disc of light crossed
// by the netting's hard shadow lines.
fn netting(q: vec2<f32>, c: vec2<f32>, rad: f32, ang: f32) -> f32 {
  let d = q - c;
  let r = length(d) / rad;
  if (r > 1.1) { return 0.0; }
  let cs = cos(ang);
  let sn = sin(ang);
  let g = vec2<f32>(cs * d.x + sn * d.y, -sn * d.x + cs * d.y) / (rad * 0.11);
  let f = abs(fract(g) - 0.5);
  let aa = 1.4 / (rad * 0.11);
  let wire = smoothstep(0.06, 0.06 + aa, min(f.x, f.y));
  return (1.0 - smoothstep(0.97, 1.0, r)) * (0.1 + 0.12 * (1.0 - r)) * wire;
}

// u.p0.z is how strongly the machine is laid over the strait; u.p1 = (centre x, y in pixels, radius, spin);
// u.p2 = (squash, flare, negative, the netting's turn); u._q.x the horizon (pixels down).
fn machine_at(px: vec2<f32>) -> f32 {
  let c = u.p1.xy;
  let v = plate(px, c, u.p1.z, u.p1.w, u.p2.x);
  let c2 = c + vec2<f32>(-0.55, 0.42) * u.p1.z;
  let n = netting(px, c2, u.p1.z * 0.55, u.p2.w);
  return v * (0.3 + u.p2.y) + n;
}

// The machine over the strait, and in the sea under it, which gives it back broken by the swell as the
// Prop's lower plate "reflects the movements above".
fn machine(px: vec2<f32>) -> f32 {
  let w = u.p0.z;
  if (w < 0.002) { return 0.0; }
  let yh = u._q.x;
  if (px.y < yh) {
    return machine_at(px) * w * smoothstep(yh, yh - u.size.y * 0.12, px.y);
  }
  let below = px.y - yh;
  let wob = sin(px.y * 0.21 + u.p0.x * 0.9) * (2.0 + below * 0.04) * u.p0.w;
  let m = vec2<f32>(px.x + wob, yh - below * 3.2);
  return machine_at(m) * w * 0.22;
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
  let ex = (e + halo * 0.04) * ESCALE + vec3<f32>(machine(q));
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
