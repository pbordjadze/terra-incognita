// The printing: the page pulled from three carved blocks, one after another, on a sheet of washi, as
// Hokusai's books were (the key block's sumi lines, then a grey and a pale flesh tint, the Hokusai Manga's
// three colours). `tex` holds the blocks: r the key block, g the grey, b the flesh (how much of the block
// is left standing where its colour lands). What comes from the process, not a filter:
//   the cut: the knife leaves a crisp edge, never a soft one, a little ragged along the grain
//   the registration: the sheet is laid on each block against its kento marks by hand, so each tint lands
//     a little off the key block (p0.xy grey, p0.zw flesh, px)
//   the inking: water-based colour brushed on the block, the wood's grain showing in the flats, and
//     the pigment speckled where it sat thin (goma-zuri); sumi is denser and evener
//   the baren: rubbed by hand in circles, so the pressure, and the colour, wanders across the sheet
//   the paper: kozo washi, warm white, its long fibres faint
// The colours lie on the paper as water-based pigments do, each laid over the last (multiplied).
// p1.x: this impression's seed; p1.y: pixels a point; p1.z: 1 for Reduce Motion.

fn grain(q: vec2<f32>, seed: f32) -> f32 {
  // the block's wood: rings along the plank (its long side down the page), wavering
  let w = q.x * 0.11 + noise2(q * vec2<f32>(0.004, 0.02) + vec2<f32>(seed, 0.0)) * 9.0;
  return 0.5 + 0.5 * sin(w * 6.2831);
}

fn cut(c: f32, q: vec2<f32>, seed: f32) -> f32 {
  // the knife's edge: crisp, a little ragged
  let rag = (noise2(q * 0.35 + vec2<f32>(seed * 3.0, 1.0)) - 0.5) * 0.18;
  return smoothstep(0.34 + rag, 0.5 + rag, c);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.y, 1.0);
  let seed = u.p1.x;
  let q = px / ppp;
  let still = u.p1.z;

  // the blocks, each where the sheet met it
  let kc = textureSample(tex, samp, px / size).r;
  let gc = textureSample(tex, samp, (px - u.p0.xy * (1.0 - still)) / size).g;
  let fc = textureSample(tex, samp, (px - u.p0.zw * (1.0 - still)) / size).b;

  // the baren's pressure, wandering in slow circles over the sheet
  let baren = 0.86 + 0.14 * noise2(q * 0.018 + vec2<f32>(seed * 0.7, 2.0));
  // the pigment sitting thin: speckled
  let speck = noise2(q * 0.9 + vec2<f32>(seed * 11.0, 5.0));
  let speck2 = noise2(q * 2.3 + vec2<f32>(3.0, seed * 7.0));

  let k = cut(kc, q, seed) * (0.9 + 0.1 * baren) * (0.93 + 0.07 * speck2);
  let g = cut(gc, q, seed + 1.0) * clamp(gc * 1.6, 0.0, 1.0)
        * (0.72 + 0.16 * grain(q, seed) + 0.12 * speck) * baren;
  let f = cut(fc, q, seed + 2.0) * clamp(fc * 1.4, 0.0, 1.0)
        * (0.8 + 0.1 * grain(q + vec2<f32>(40.0, 0.0), seed + 3.0) + 0.1 * speck2) * baren;

  // the washi: warm, its fibres long and faint
  let fib = noise2(q * vec2<f32>(0.6, 0.06) + vec2<f32>(seed * 0.0, 7.0)) * 0.6
          + noise2(q * vec2<f32>(0.07, 0.7) + vec2<f32>(3.0, 1.0)) * 0.4;
  let tone = noise2(q * 0.01 + vec2<f32>(1.0, 4.0));
  var paper = vec3<f32>(0.945, 0.915, 0.845) * (0.985 + 0.03 * fib) - vec3<f32>(0.0, 0.01, 0.025) * tone;

  let grey = vec3<f32>(0.66, 0.66, 0.64);
  let flesh = vec3<f32>(0.95, 0.80, 0.68);
  let sumi = vec3<f32>(0.11, 0.10, 0.10);
  var col = paper;
  col = col * mix(vec3<f32>(1.0), flesh, f);
  col = col * mix(vec3<f32>(1.0), grey, g);
  col = mix(col, sumi * (0.9 + 0.2 * fib), k);
  return vec4<f32>(col, 1.0);
}
