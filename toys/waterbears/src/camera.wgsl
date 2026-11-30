// The rostrum camera and the print (camera.rs). `tex` is the sheet as drawn: black Indian ink on white
// cartoon paper. Lye shot each drawing on its own frame, turning the crank by hand, so "some are
// overexposed, some are underexposed" (his words); the film shows his drawings white on black. Here the
// sheet is photographed as a negative: where ink was, light; where bare paper, black, with a ghost of the
// paper's fibres (each drawing a new sheet, so its own fibres). Then the frame's exposure, the light
// halating round the brightest lines in the emulsion, the grain of that frame, the gate's weave, a speck
// of dust now and then, and the uneven light of the rostrum's lamps.
//
// u.p0 = (exposure, weave x px, weave y px, frame seed); u.p1 = (fog, px a point, still 0/1, dust).

fn ink_at(uv: vec2<f32>) -> f32 {
  let c = textureSampleLevel(tex, samp, uv, 0.0).rgb;
  // the paper is a warm white (about 0.9); the ink about 0.03
  return clamp(1.0 - dot(c, vec3<f32>(0.3, 0.59, 0.11)) / 0.9, 0.0, 1.0);
}

fn fibres(px: vec2<f32>, seed: f32, ppp: f32) -> f32 {
  // paper fibres: long thin streaks in no one direction, this sheet's own
  let a = hash2(vec2<f32>(seed, 3.1)) * 3.14159;
  let r = mat2x2<f32>(cos(a), -sin(a), sin(a), cos(a));
  let q = r * px / ppp;
  let n1 = noise2(q * vec2<f32>(0.08, 0.9) + seed * 7.3);
  let n2 = noise2(q * vec2<f32>(0.9, 0.11) + seed * 2.9);
  return (n1 * n2 - 0.25) * 2.0;
}

fn dust(px: vec2<f32>, seed: f32, ppp: f32, amount: f32) -> f32 {
  let cell = 140.0 * ppp;
  let c = floor(px / cell);
  let k = hash2(c + seed * 1.37);
  if (k > amount) { return 0.0; }
  let at = (c + vec2<f32>(hash2(c + seed + 5.1), hash2(c + seed + 9.7))) * cell;
  let r = (0.6 + 1.8 * hash2(c + seed + 2.2)) * ppp;
  let d = length(px - at);
  // a fleck of dust (dark) or, now and then, a hair (a thin dark curve)
  if (hash2(c + seed + 7.7) < 0.15) {
    let t = (px - at) / (14.0 * ppp);
    let curve = abs(t.y - 0.4 * sin(t.x * 2.0)) * 14.0 * ppp;
    return (1.0 - smoothstep(0.4 * ppp, 1.0 * ppp, curve)) * step(abs(t.x), 1.6) * 0.8;
  }
  return 1.0 - smoothstep(r * 0.6, r, d);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let exposure = u.p0.x;
  let seed = u.p0.w;
  let fog = u.p1.x;
  let ppp = max(u.p1.y, 1.0);
  let still = u.p1.z;
  let uv = (px + u.p0.yz) / u.size;
  let a = ink_at(uv);
  // halation: light spreading under the emulsion round the bright lines
  var halo = 0.0;
  let r = 2.6 * ppp;
  for (var i = 0; i < 8; i = i + 1) {
    let t = f32(i) * 0.785398;
    halo = halo + ink_at(uv + vec2<f32>(cos(t), sin(t)) * r / u.size);
  }
  halo = halo / 8.0;
  var lum = exposure * (pow(a, 0.8) * 0.92 + 0.22 * halo);
  lum = lum + fog + fibres(px, seed, ppp) * 0.012 * (1.0 - a);
  // the grain of this frame of film
  let g = hash2(floor(px / (1.2 * ppp)) + vec2<f32>(seed * 17.0, seed * 3.0)) - 0.5;
  lum = lum + g * 0.075 * (0.25 + lum) * (1.0 - 0.6 * still);
  // the lamps: a little brighter toward one side and the middle, darker in the corners
  let c = px / u.size - 0.5;
  lum = lum * (1.0 - 0.32 * dot(c, c)) * (0.96 + 0.06 * c.x);
  lum = lum - dust(px, seed, ppp, u.p1.w) * 0.6 * (0.3 + lum);
  lum = clamp(lum, 0.0, 1.2);
  // nitrate's black and white, a breath warm
  let col = vec3<f32>(lum, lum * 0.985, lum * 0.95);
  return vec4<f32>(col / (1.0 + 0.15 * col), 1.0);
}
