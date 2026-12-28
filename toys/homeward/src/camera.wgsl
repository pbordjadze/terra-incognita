// The projector (camera.rs): the frame as the camera took it on black-and-white reversal film, an
// amateur's, a frame at a time under a lamp. `tex` is the table as photographed. Each frame its own
// exposure (the lamp and the shutter are never quite the same twice), its own grain, its place in the gate
// (the weave), the soft edge of a cheap lens, the lamp's hot middle, and now and then a speck of dust.
//
// u.p0 = (exposure, weave x px, weave y px, frame seed); u.p1 = (px a point, still 0/1, dust, 0).

fn lum_at(uv: vec2<f32>) -> f32 {
  let c = textureSampleLevel(tex, samp, uv, 0.0).rgb;
  return dot(c, vec3<f32>(0.3, 0.59, 0.11));
}

fn speck(px: vec2<f32>, seed: f32, ppp: f32, amount: f32) -> f32 {
  let cell = 150.0 * ppp;
  let c = floor(px / cell);
  let k = hash2(c + seed * 1.37);
  if (k > amount) { return 0.0; }
  let at = (c + vec2<f32>(hash2(c + seed + 5.1), hash2(c + seed + 9.7))) * cell;
  let r = (0.7 + 1.6 * hash2(c + seed + 2.2)) * ppp;
  if (hash2(c + seed + 7.7) < 0.2) {
    let t = (px - at) / (16.0 * ppp);
    let curve = abs(t.y - 0.35 * sin(t.x * 2.3)) * 16.0 * ppp;
    return (1.0 - smoothstep(0.35 * ppp, 0.9 * ppp, curve)) * step(abs(t.x), 1.5) * 0.85;
  }
  return 1.0 - smoothstep(r * 0.6, r, length(px - at));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let exposure = u.p0.x;
  let seed = u.p0.w;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let uv = (px + u.p0.yz) / u.size;
  // the lens: a little soft
  let o = 0.9 * ppp / u.size;
  var l = lum_at(uv) * 0.52;
  l = l + 0.12 * (lum_at(uv + vec2<f32>(o.x, 0.0)) + lum_at(uv - vec2<f32>(o.x, 0.0)));
  l = l + 0.12 * (lum_at(uv + vec2<f32>(0.0, o.y)) + lum_at(uv - vec2<f32>(0.0, o.y)));
  // reversal film's curve: the whites burn a little, the blacks go deep
  var v = clamp((l - 0.06) * 1.12 * exposure, 0.0, 1.2);
  v = v * v * (3.0 - 2.0 * min(v, 1.0)) * 0.5 + v * 0.5;
  // the lamp: brightest in the middle, falling to the corners
  let c = px / u.size - 0.5;
  v = v * (1.03 - 0.55 * dot(c, c)) * (0.97 + 0.05 * c.x);
  // the grain of this frame
  let g = hash2(floor(px / (1.3 * ppp)) + vec2<f32>(seed * 17.0, seed * 3.0)) - 0.5;
  v = v + g * 0.08 * (0.3 + v) * (1.0 - 0.7 * still);
  v = v - speck(px, seed, ppp, u.p1.z) * 0.55 * (0.3 + v);
  v = clamp(v, 0.0, 1.1);
  // black and white, a breath warm under the projector's lamp
  let col = vec3<f32>(v, v * 0.97, v * 0.9);
  return vec4<f32>(col / (1.0 + 0.12 * col), 1.0);
}
