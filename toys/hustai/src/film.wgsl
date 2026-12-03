// The camera that photographs the set, one exposure a drawing: a lens focused on the herd (a tabletop
// set is small, so near and far fall soft), the print's grain, each exposure a little brighter or darker
// than the last (a lamp, an aperture set by hand), the picture shifting a hair in the gate, and the
// colour of a print of the early 1960s.
// p0: registration x, y (px), the frame's number, the drawing's number; p1: flicker, ppp, still, focus.

fn grainAt(px: vec2<f32>, frame: f32) -> f32 {
  let g = floor(px / max(u.p1.y * 0.9, 1.0));
  return hash2(g + vec2(frame * 17.31, frame * 3.7)) - 0.5;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let q = px + u.p0.xy;
  let uv = q / size;
  let c0 = textureSampleLevel(tex, samp, uv, 0.0);
  // depth of field: the blur grows with the distance from the focus (alpha holds depth / 100 m)
  let coc = clamp(abs(c0.a - u.p1.w) * 22.0 - 0.12, 0.0, 3.0) * u.p1.y / size.x * 2.0;
  var acc = c0.rgb;
  var wsum = 1.0;
  for (var k = 0; k < 8; k++) {
    let a = f32(k) * 2.39996;
    let r = sqrt((f32(k) + 0.5) / 8.0);
    let o = vec2<f32>(cos(a), sin(a) * size.x / size.y) * r * coc;
    acc += textureSampleLevel(tex, samp, uv + o, 0.0).rgb;
    wsum += 1.0;
  }
  var c = acc / wsum;
  // the print: blacks lifted a little, the highlights rolled off, a warm cast in the light
  c = c * u.p1.x;
  c = c / (1.0 + c * 0.35) * 1.2;
  let l = dot(c, vec3(0.3, 0.59, 0.11));
  c = mix(vec3(l), c, 0.86);
  c = c * vec3(1.03, 0.99, 0.92) + vec3(0.025, 0.02, 0.03);
  // grain, stronger in the mid tones
  let still = u.p1.z;
  let frame = select(u.p0.z, 0.0, still > 0.5);
  let g = grainAt(px, frame) + grainAt(px * 0.5, frame + 0.5) * 0.7;
  c += g * 0.07 * (0.3 + l * (1.0 - l) * 2.0);
  // a speck of dust now and then, for one frame
  let dust = hash2(vec2(frame, 7.0));
  if (dust > 0.93 && still < 0.5) {
    let at = vec2<f32>(hash2(vec2(frame, 1.0)), hash2(vec2(frame, 2.0))) * size;
    let dd = length(px - at) / u.p1.y;
    c *= mix(1.0, 0.3, smoothstep(2.6, 1.2, dd));
  }
  // the lens' falloff at the corners
  let v = (px / size - 0.5) * vec2(1.0, size.y / size.x * 0.6);
  c *= 1.0 - dot(v, v) * 0.55;
  return vec4<f32>(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
