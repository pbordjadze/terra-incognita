// The cloth: cotton woven in narrow strips and sewn edge to edge, as adinkra cloth first was, and the badie
// dye soaked into it. The ink layer (`tex`) is not colour but what was laid on the cloth:
//   r: dye laid (the comb's lines and the stamps' prints), g: how wet it still is, b: a dry stamp's dent.
// What comes from the process, not a filter:
//   the weave: plain weave, warp over weft over warp, each thread its own thickness and whiteness; the dye
//     wicks a little along the threads and sits darker on their crowns, where the stamp touched;
//   the dye: bark boiled down to a thick brown paste, thin where a print is light (brown, the cloth showing
//     through) and nearly black where it is thick (Beer-Lambert, a different depth for red, green, blue);
//     wet, it is darker still, with a dull shine;
//   the stamp: calabash is not flat, so a print has small bare places where the gourd didn't meet the
//     cloth, different in every print (p0.y: this picture's number);
//   the strips: a seam every strip's width, its stitches showing;
//   the day: the cloth on a table in daylight, a little brighter toward the window.
// p0: x pixels a point, y this picture's seed, z 1 for Reduce Motion, w unused;
// p1: xy the board's across direction on the screen (unit), z the strip width (points), w the light.

fn sq(x: f32) -> f32 { return x * x; }

fn thread(q: vec2<f32>, seed: f32) -> vec3<f32> {
  // a thread a point and a half apart each way; which lies on top alternates like a chequer
  let pitch = 1.1;
  let cell = floor(q / pitch);
  let f = fract(q / pitch) - 0.5;
  let over = (i32(cell.x + cell.y) & 1) == 0;
  // the thread's round section: high in its middle
  let warp = 1.0 - 4.0 * f.x * f.x;
  let weft = 1.0 - 4.0 * f.y * f.y;
  // each thread its own slub and tone
  let wv = hash2(vec2<f32>(cell.x, 3.1)) * 0.5 + noise2(vec2<f32>(cell.x * 0.7, q.y * 0.05)) * 0.5;
  let fv = hash2(vec2<f32>(7.7, cell.y)) * 0.5 + noise2(vec2<f32>(q.x * 0.05, cell.y * 0.7)) * 0.5;
  var h: f32;
  var tone: f32;
  if over {
    h = warp;
    tone = wv;
  } else {
    h = weft;
    tone = fv;
  }
  return vec3<f32>(clamp(h, 0.0, 1.0), tone, select(0.0, 1.0, over));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p0.x, 1.0);
  let seed = u.p0.y;
  let across = u.p1.xy;
  let along = vec2<f32>(-across.y, across.x);
  let p = px / ppp;
  // the cloth's own frame: threads run across and along the board
  let q = vec2<f32>(dot(p, across), dot(p, along));
  let th = thread(q, seed);

  // the cotton: unbleached, warm, each thread a little different
  var cloth = vec3<f32>(0.905, 0.862, 0.774) * (0.95 + 0.05 * th.y) * (0.95 + 0.05 * th.x);

  // the strips sewn edge to edge: a ridge and its stitches
  let sw = max(u.p1.z, 40.0);
  let sx = fract(q.x / sw + 0.5) - 0.5;
  let seam = exp(-sq(sx * sw / 1.1));
  let stitch = step(0.5, fract(q.y / 6.0)) * exp(-sq(sx * sw / 0.7));
  cloth = cloth * (1.0 - 0.09 * seam) - vec3<f32>(0.06, 0.07, 0.08) * stitch;

  // the dye laid, wicked a little along the threads
  let uv = px / u.size;
  let dx = across * ppp * 0.7 / u.size;
  let dy = along * ppp * 0.7 / u.size;
  let c0 = textureSample(tex, samp, uv);
  let wick = (textureSample(tex, samp, uv + dx).r + textureSample(tex, samp, uv - dx).r
            + textureSample(tex, samp, uv + dy).r + textureSample(tex, samp, uv - dy).r) * 0.25;
  var dye = mix(c0.r, max(c0.r, wick), 0.55);
  let wet = c0.g;
  // the gourd's face didn't meet the cloth everywhere: small bare places, new in each print
  let pits = noise2(q * 0.9 + vec2<f32>(seed * 13.1, seed * 7.3));
  let blotch = noise2(q * 0.21 + vec2<f32>(seed * 3.7, seed));
  // pits where the gourd's face is low, and a broad unevenness of the dip
  dye = dye * smoothstep(0.08, 0.36, pits * 0.7 + blotch * 0.3 + 0.12 * dye) * (0.72 + 0.4 * blotch);
  // dye sits on the crowns of the threads, less in the hollows between
  dye = dye * (0.8 + 0.3 * th.x);
  // wet, a print holds more of its dye on the surface
  dye = dye * (1.0 + 0.25 * wet);

  // badie: thin, a warm brown; thick, nearly black
  let absorb = vec3<f32>(2.1, 2.9, 3.7);
  var col = cloth * exp(-absorb * dye * 1.25);
  // the wet paste's dull shine on the thread crowns
  col = col + vec3<f32>(0.05, 0.045, 0.04) * wet * th.x * smoothstep(0.2, 0.8, dye);

  // a dry stamp's dent: the threads pressed flat, catching the light on one side
  let e = c0.b;
  let l = (textureSample(tex, samp, uv - (dx + dy) * 1.6).b - textureSample(tex, samp, uv + (dx + dy) * 1.6).b);
  col = col * (1.0 - 0.07 * e) + vec3<f32>(0.11, 0.1, 0.085) * l;

  // daylight from the window side
  let lit = 0.94 + 0.08 * (1.0 - uv.y) - 0.06 * length(uv - vec2<f32>(0.5, 0.45));
  col = col * lit * u.p1.w;
  return vec4<f32>(col, 1.0);
}
