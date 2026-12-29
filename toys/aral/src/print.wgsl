// The print: each exposure of the stand as a colour print of the early sixties shows it. The frame weaves a
// little in the gate (u.p0.xy, px) and the lamps flicker (u.p0.z); the dyes' curve lifts the blacks and
// softens the whites, the colours a touch faded toward warm; grain is new every exposure (u.time), clumps of
// dye a pixel or two across, strongest in the mid-tones; the lamps fall off to the corners; dust on the print.
// u.p0.w: pixels a point.

fn grainy(q: vec2<f32>, e: f32) -> f32 {
  return hash2(q + vec2<f32>(e * 1.37, e * 0.71)) + hash2(q * 1.7 + e) - 1.0;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let e = u.time;
  let pt = max(u.p0.w, 1.0);
  let uv = (px + u.p0.xy) / u.size;
  var c = textureSampleLevel(tex, samp, uv, 0.0).rgb;
  // the print's curve: a toe in the shadows, a shoulder in the lights, the base's fog under all
  let s = c * c * (3.0 - 2.0 * c);
  c = 0.03 + 0.93 * mix(c, s, 0.45);
  // the dyes faded a little toward warm, the blues the most
  c = vec3<f32>(c.r * 1.02 + 0.01, c.g * 0.995, c.b * 0.95 + 0.012);
  c = c * (1.0 + u.p0.z);
  let r = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - 0.28 * dot(r, r));
  // grain
  let gq = floor(px / max(1.0, pt * 0.55));
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  let g = grainy(gq, e);
  c = c + vec3<f32>(g, g * 0.9 + 0.1 * grainy(gq + 31.0, e), g) * (0.025 + 0.08 * lum * (1.0 - lum));
  // dust on the print: a few dark specks, new each exposure
  var dust = 0.0;
  for (var k = 0; k < 3; k++) {
    let kk = f32(k);
    let on = step(hash2(vec2<f32>(e, kk + 50.0)), 0.4);
    let at = vec2<f32>(hash2(vec2<f32>(e, kk)), hash2(vec2<f32>(kk, e + 3.0))) * u.size;
    let rr = (0.6 + 1.6 * hash2(vec2<f32>(e + kk, 9.0))) * pt;
    dust = max(dust, on * (1.0 - smoothstep(rr * 0.5, rr, length(px - at))));
  }
  c = mix(c, vec3<f32>(0.08, 0.06, 0.05), dust * 0.8);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
