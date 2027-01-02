// The gauze, lit from behind by oil lamps: what the room sees. The hides' layer (`tex`) is the light that
// passes the figures; the gauze spreads it a little, its threads show where it is brightest, and the lamps
// fall off toward the frame. p0: the flames' flicker, the warmth, points to pixels, a jolt of the screen.

fn lamp(uv: vec2<f32>, aspect: f32) -> f32 {
  // two lamps hung behind the screen, a little above its middle, and the light between them
  let a = (uv - vec2(0.3, 0.38)) * vec2(aspect, 1.0);
  let b = (uv - vec2(0.7, 0.38)) * vec2(aspect, 1.0);
  let s = 0.55 * aspect;
  let l = exp(-dot(a, a) / (s * s)) + exp(-dot(b, b) / (s * s));
  return 0.52 + 0.5 * l;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let uv = px / size;
  let aspect = size.x / size.y;
  let ppp = max(u.p0.z, 1.0);
  // the gauze spreads the light a hair: four taps a point apart
  let o = vec2(0.6 * ppp) / size;
  let jolt = vec2(0.0, u.p0.w) / size;
  let h = 0.4 * textureSample(tex, samp, uv + jolt).rgb
    + 0.15 * (textureSample(tex, samp, uv + jolt + vec2(o.x, 0.0)).rgb
    + textureSample(tex, samp, uv + jolt - vec2(o.x, 0.0)).rgb
    + textureSample(tex, samp, uv + jolt + vec2(0.0, o.y)).rgb
    + textureSample(tex, samp, uv + jolt - vec2(0.0, o.y)).rgb);
  // the threads: a plain weave, seen only where the light is strong
  let t = px / (1.6 * ppp);
  let weave = 0.5 + 0.5 * sin(t.x * 3.14159) * sin(t.y * 3.14159);
  let slub = noise2(px / (40.0 * ppp)) * 0.5 + noise2(px / (9.0 * ppp)) * 0.5;
  let cloth = 0.94 + 0.04 * weave + 0.05 * (slub - 0.5);
  // an oil flame's light: warm, a little warmer toward the frame where it is dimmer
  let l = lamp(uv, aspect) * (1.0 + u.p0.x);
  let warm = mix(vec3(1.0, 0.62, 0.3), vec3(1.0, 0.86, 0.62), clamp(l - 0.35, 0.0, 1.0));
  // the frame's shadow at the edges
  let e = min(min(uv.x, 1.0 - uv.x) * aspect, min(uv.y, 1.0 - uv.y));
  let frame = smoothstep(0.0, 0.09, e) * 0.85 + 0.15;
  var c = warm * l * cloth * frame * h * (0.92 + 0.1 * u.p0.y);
  c = c / (1.0 + 0.18 * c);
  return vec4(c + vec3(0.012, 0.008, 0.005), 1.0);
}
