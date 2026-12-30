// The rostrum camera's colour 16 mm, printed (`cine.rs`). Each exposure of the table is seen through a lens
// a touch soft, under the rostrum's two lamps (one over each player's half: the side to move has its
// lamp full up, the other's turned down), then printed: the colour stock's curve (its shoulder, a warm
// fog in the shadows), grain new every exposure, the lamps falling off to the corners, the frame weaving
// in the gate, the lamps' slight flicker, dust now and then.
// p.a: the weave (x, y px), the flicker, and whether to hold still (1: Reduce Motion: no weave, no new
// grain). p.b: White's lamp, Black's (0 down to 1 up), the board's middle (px). p.c: the way to White's
// edge on the screen, the board's half side (px).

fn speck(fc: vec2<f32>, k: f32, scale: f32, d: f32) -> f32 {
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.3);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.size;
  let r = (0.7 + 2.0 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length((fc - c) * vec2<f32>(1.0, 0.6 + 0.8 * hash(vec2<f32>(k, d))));
  return on * (1.0 - smoothstep(r * 0.5, r, e));
}

// one lamp's pool of light, centred over a player's half and reaching past the board's middle
fn pool(fc: vec2<f32>, toward: f32) -> f32 {
  let half = max(p.c.z, 1.0);
  let centre = p.b.zw + p.c.xy * toward * half * 1.05;
  let r = length(fc - centre) / (half * 1.75);
  return exp(-r * r);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let scale = p.size.x / 400.0;
  let at = fc.xy + p.a.xy;
  let uv = at / p.size;
  let e = vec2<f32>(1.0, 1.0) / p.size;
  // the lens: a touch soft
  let s = textureSample(src, lin, uv).rgb;
  let n = textureSample(src, lin, uv + vec2<f32>(e.x, 0.0)).rgb
        + textureSample(src, lin, uv - vec2<f32>(e.x, 0.0)).rgb
        + textureSample(src, lin, uv + vec2<f32>(0.0, e.y)).rgb
        + textureSample(src, lin, uv - vec2<f32>(0.0, e.y)).rgb;
  var c = 0.72 * s + 0.07 * n;
  // the lamps: a dim cool fill everywhere, each player's lamp a warm pool over their half
  let lw = p.b.x * pool(fc.xy, 1.0);
  let lb = p.b.y * pool(fc.xy, -1.0);
  let lit = clamp(lw + lb, 0.0, 1.0);
  let fill = vec3<f32>(0.58, 0.61, 0.70);
  let lamp = vec3<f32>(0.47, 0.42, 0.29);
  c = c * (fill + lamp * lit);
  c = c * (1.0 + p.a.z);
  // the stock: a little more colour, a soft shoulder in the lights, a warm brown fog under the shadows
  let y = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  c = mix(vec3<f32>(y), c, 1.12);
  let sc = c * c * (3.0 - 2.0 * c);
  c = mix(c, sc, 0.35);
  c = vec3<f32>(0.045, 0.03, 0.025) + c * vec3<f32>(0.95, 0.93, 0.9);
  let r = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - 0.3 * dot(r, r));
  // grain: new each exposure (held while still), strongest in the mid-tones, its dyes a little apart
  let d = select(p.drawing, 1.0, p.a.w > 0.5);
  let gq = floor(fc.xy / max(1.0, scale * 0.5));
  let g = hash(gq + vec2<f32>(d * 1.37, d * 0.71)) + hash(gq * 1.7 + d) - 1.0;
  let gc = hash(gq * 2.3 + vec2<f32>(d, 4.0)) - 0.5;
  let v = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  let amt = 0.03 + 0.1 * v * (1.0 - v);
  c = c + vec3<f32>(g + gc * 0.4, g, g - gc * 0.4) * amt;
  var white = 0.0;
  var black = 0.0;
  for (var k = 0; k < 3; k++) {
    white = max(white, speck(fc.xy, f32(k), scale, d));
    black = max(black, speck(fc.xy, f32(k) + 20.0, scale * 0.8, d));
  }
  c = mix(c, vec3<f32>(0.95, 0.93, 0.86), white * 0.6);
  c = mix(c, vec3<f32>(0.08, 0.05, 0.04), black * 0.7);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
