// The stand's camera and the print (toy_kit::film): each exposure of the stand is read as the grey the
// negative saw (one cell a pixel, or a little more on a very long screen) through a lens a little soft, then printed: a black-and-white
// positive's curve, its grain new every exposure, the lamps' fall-off to the corners, the frame
// weaving in the gate, the exposure flickering a little as a hand-set stand's did, dust on the negative
// (white) and on the print (black), now and then a scratch; then the print dyed, as silent prints were
// tinted by bathing them in a dye that colours the clear base and the light greys and leaves the black
// silver black: amber for day, blue for night.
// p.a: the weave (x, y px), the flicker, a scratch's x (px, below 0 none), plus 100000 for night.

@fragment fn fs_surface(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  // (a cell is a pixel unless the screen is so long the cells grew to fit: then read where it lies)
  let c = vec2<i32>(fc.xy * p.cell);
  let m = vec2<i32>(textureDimensions(src)) - 1;
  let s = textureLoad(src, clamp(c, vec2<i32>(0), m), 0).rgb;
  let n = textureLoad(src, clamp(c + vec2<i32>(1, 0), vec2<i32>(0), m), 0).rgb
        + textureLoad(src, clamp(c - vec2<i32>(1, 0), vec2<i32>(0), m), 0).rgb
        + textureLoad(src, clamp(c + vec2<i32>(0, 1), vec2<i32>(0), m), 0).rgb
        + textureLoad(src, clamp(c - vec2<i32>(0, 1), vec2<i32>(0), m), 0).rgb;
  let g = 0.6 * s + 0.1 * n;
  return vec4<f32>(dot(g, vec3<f32>(0.3333)), 0.0, 0.0, 1.0);
}

fn speck(fc: vec2<f32>, k: f32, scale: f32) -> f32 {
  let d = p.drawing;
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.45);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * p.size;
  let r = (0.8 + 2.6 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length((fc - c) * vec2<f32>(1.0, 0.7 + 0.6 * hash(vec2<f32>(k, d))));
  return on * (1.0 - smoothstep(r * 0.6, r, e));
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let scale = p.size.x / 400.0;
  let uv = (fc.xy + p.a.xy) / (p.grid * p.cell);
  var v = textureSample(src, lin, uv).r;
  // the print's curve: a toe in the shadows, a shoulder in the lights, the base's fog under all
  let s = v * v * (3.0 - 2.0 * v);
  v = 0.025 + 0.95 * mix(v, s, 0.8);
  v = v * (1.0 + p.a.z);
  let r = (fc.xy / p.size - 0.5) * vec2<f32>(1.0, 0.75);
  v = v * (1.0 - 0.32 * dot(r, r));
  // grain: clumps of silver a pixel or two across, new each exposure, strongest in the mid-greys
  let gq = floor(fc.xy / max(1.0, scale * 0.45));
  let g = hash(gq + vec2<f32>(p.drawing * 1.37, p.drawing * 0.71)) + hash(gq * 1.7 + p.drawing) - 1.0;
  v = v + g * (0.05 + 0.17 * v * (1.0 - v));
  // dust: white on the negative, black on the print
  var white = 0.0;
  var black = 0.0;
  for (var k = 0; k < 5; k++) {
    white = max(white, speck(fc.xy, f32(k), scale));
    black = max(black, speck(fc.xy, f32(k) + 20.0, scale * 0.8));
  }
  v = mix(v, 0.92, white * 0.8);
  v = mix(v, 0.05, black * 0.85);
  let night = step(50000.0, p.a.w);
  let sw = p.a.w - night * 100000.0;
  if (sw > 0.0) {
    let sx = sw + 1.5 * scale * sin(fc.y * 0.01 + p.drawing);
    let line = 1.0 - smoothstep(0.4 * scale, 0.9 * scale, abs(fc.x - sx));
    v = mix(v, 0.88, line * 0.4);
  }
  v = clamp(v, 0.0, 1.0);
  // the tint: the dye takes in the clear and the light, the silver stays dark
  let amber = vec3<f32>(1.0, 0.83, 0.56);
  let blue = vec3<f32>(0.52, 0.68, 0.98);
  let dye = mix(amber, blue, night);
  let col = v * mix(vec3<f32>(1.0), dye, 0.35 + 0.55 * v) * mix(1.0, 0.82, night);
  return vec4<f32>(col, 1.0);
}
