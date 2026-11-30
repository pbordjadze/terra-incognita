// The print as projected (film.rs): the drawing on its sheet (`tex`, the pen's ink, white where the ink
// is) photographed onto negative stock and that negative shown, so the paper comes out black and the ink
// white: Cohl's chalk on a blackboard. Per sheet: the paper's tooth (where the ink took and where it
// skipped) and the evenness of its lighting. Per frame of film (sixteen a second, each drawing twice):
// the grain, the gate's weave, the flicker of the exposure and the lamp, dust and a scratch.
//
// u.p0 = (weave x px, weave y px, flicker, frame seed)
// u.p1 = (sheet seed, scratch x 0..1 or <0 none, scratch strength, pixels a point)

fn grain_at(p: vec2<f32>, seed: f32) -> f32 {
  // silver grains: two octaves of value noise at about a pixel and three
  let a = hash2(floor(p * 0.85) + vec2<f32>(seed * 13.1, seed * 7.7));
  let b = noise2(p * 0.33 + vec2<f32>(seed * 3.3, seed * 1.9));
  return a * 0.55 + b * 0.45;
}

fn ink_at(uv: vec2<f32>) -> f32 {
  return textureSampleLevel(tex, samp, uv, 0.0).r;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.w, 1.0);
  let q = px + u.p0.xy;
  let uv = q / size;
  var ink = ink_at(uv);
  // the lens and the emulsion spread a bright line a little (halation)
  let r = 2.2 * ppp;
  var spread = 0.0;
  for (var k = 0; k < 8; k = k + 1) {
    let a = f32(k) * 0.7853982;
    spread = spread + ink_at(uv + vec2<f32>(cos(a), sin(a)) * r / size);
  }
  spread = spread / 8.0;
  // the paper's tooth: the pen's ink lies unevenly on it, so the line breaks up like chalk
  let tooth = noise2(q / ppp * 0.9 + vec2<f32>(u.p1.x * 31.0, u.p1.x * 17.0));
  let fine = hash2(floor(q / ppp * 2.2) + vec2<f32>(u.p1.x * 5.0, 3.0));
  let took = clamp(0.82 + 0.3 * tooth + 0.05 * (fine - 0.5), 0.0, 1.0);
  let line = ink * took;
  // the sheet as photographed: the lamps light it a little unevenly, sheet to sheet
  let c = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(size.x / size.y, 1.0);
  let lamp = 1.0 - 0.08 * dot(c, c) * 2.0 + 0.02 * (noise2(uv * 2.0 + vec2<f32>(u.p1.x, 0.0)) - 0.5);
  // exposure on the negative, and the negative projected: paper dense and black, ink clear and white
  let e = lamp * (1.0 - 0.94 * line);
  var b = pow(clamp(1.0 - e, 0.0, 1.0), 1.25) * 0.95 + 0.028;
  b = b + spread * 0.12;
  // the grain, thickest in the paper's black, and the frame's flicker
  let g = grain_at(q, u.p0.w) - 0.5;
  b = b * (1.0 + 0.32 * g) + 0.022 * g;
  b = b * u.p0.z;
  // dust on the negative prints white; a scratch runs down the film for a while
  let cell = floor(q / (34.0 * ppp));
  let d = hash2(cell + vec2<f32>(u.p0.w * 1.7, 9.0));
  if (d > 0.9975) {
    let centre = (cell + vec2<f32>(hash2(cell + 1.3), hash2(cell + 2.1))) * 34.0 * ppp;
    let rr = (0.6 + 1.6 * hash2(cell + 4.0)) * ppp;
    b = b + 0.55 * smoothstep(rr, rr * 0.4, length(q - centre));
  }
  if (u.p1.y >= 0.0) {
    let sx = u.p1.y * size.x + 1.5 * ppp * sin(px.y * 0.004 + u.p0.w);
    b = b + u.p1.z * smoothstep(0.9 * ppp, 0.0, abs(px.x - sx));
  }
  // the projector's light falls off toward the corners
  let v = 1.0 - 0.42 * dot(c, c) * 1.6;
  b = clamp(b * v, 0.0, 1.0);
  return vec4<f32>(b, b * 0.985, b * 0.95, 1.0);
}
