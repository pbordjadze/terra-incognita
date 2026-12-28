// The camera and the print, in two-colour Cinecolor: the painting and its cels were shot through a bipack
// (an orthochromatic negative in front, which saw only the blue and green light and passed the rest
// through its red-orange dye, and a panchromatic one behind, which so saw the red and orange), and
// printed on film coated both sides, each side's black-and-white positive toned: the red record's side
// blue-green, the blue-green record's side red-orange. Every colour on the screen is a mix of those two
// dyes over the lamp's white: oranges, salmons, browns and blues come through, a bright green comes out
// dark (Wikipedia, Cinecolor). The two records never lie exactly over each other (the bipack's focus and
// the print's two sides), so edges carry a faint fringe of one dye. Grain new each exposure, the lamp a
// little uneven to the corners, the frame weaving a hair in the gate, now and then dust.
// u.p0: the weave (x, y px), the fringe (px), the exposure. u.p1.x: the flicker.

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

fn speck(fc: vec2<f32>, k: f32, scale: f32, d: f32) -> f32 {
  let on = step(hash(vec2<f32>(d, k + 50.0)), 0.3);
  let c = vec2<f32>(hash(vec2<f32>(d, k)), hash(vec2<f32>(k, d + 3.0))) * u.size;
  let r = (0.8 + 2.2 * hash(vec2<f32>(d + k, 9.0))) * scale;
  let e = length(fc - c);
  return on * (1.0 - smoothstep(r * 0.6, r, e));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.w;
  let scale = u.size.x / 400.0;
  let uv = (px + u.p0.xy) / u.size;
  let f = vec2<f32>(u.p0.z, -0.6 * u.p0.z) / u.size;
  // the two records, each through its own film
  let front = textureSample(tex, samp, uv + f).rgb;
  let back = textureSample(tex, samp, uv - f).rgb;
  let rec_bg = 0.45 * front.g + 0.55 * front.b;
  let rec_r = 0.85 * back.r + 0.15 * back.g;
  // each positive's density (a print's curve: soft toe, firm shoulder)
  let dc = 2.6 * pow(clamp(1.0 - rec_r, 0.0, 1.0), 1.4);
  let dor = 2.3 * pow(clamp(1.0 - rec_bg, 0.0, 1.0), 1.4);
  // the dyes: blue-green takes the red away, red-orange the blue and most of the green
  let cyan = vec3<f32>(1.0, 0.45, 0.06);
  let orange = vec3<f32>(0.02, 0.7, 1.0);
  let lamp = vec3<f32>(1.0, 0.97, 0.90);
  var c = lamp * exp(-(dc * cyan + dor * orange));
  // grain: clumps of dye, new each exposure
  let gq = floor(px / max(1.0, scale * 0.5));
  let g = hash(gq + vec2<f32>(d * 1.37, d * 0.71)) + hash(gq * 1.7 + d) - 1.0;
  c = c * (1.0 + g * 0.07);
  // the lamp, a little uneven, and its flicker
  let r = (px / u.size - 0.5) * vec2<f32>(1.0, 0.75);
  c = c * (1.0 - 0.22 * dot(r, r)) * (1.0 + u.p1.x);
  // dust on the print
  var black = 0.0;
  for (var k = 0; k < 3; k++) {
    black = max(black, speck(px, f32(k), scale, d));
  }
  c = mix(c, vec3<f32>(0.08, 0.05, 0.04), black * 0.8);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
