// The blackboard under the camera, and the print projected. Sverre Halvorsen drew his lightning sketches
// in chalk on a blackboard and filmed them as they grew, wiping and redrawing what moved (Fram Film,
// Kristiania, 1913). What here comes from that process, not a filter:
//   the board (`board`: the scenery and the tally, chalked once a go; `smear`: what moves, wiped with a
//     cloth and chalked again each drawing, so each leaves a ghost) is slate, matt and a little uneven,
//     grey where earlier goes were wiped off it
//   chalk catches only on the board's tooth: a light stroke is broken dots, a pressed one nearly solid
//   the camera: a hand-cranked camera, so each frame is a little lighter or darker than the last and
//     sits a little differently in the gate; orthochromatic negative, printed: chalk white, slate black
//   the print: its grain new each frame, dirt and a scratch now and then, the projector's hot middle
// u.p0: weave x, y (px), frame number, flicker; u.p1: pixels a point, still (Reduce Motion), seed, -

struct U { size: vec2<f32>, time: f32, _a: f32, p0: vec4<f32>, p1: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var board: texture_2d<f32>;
@group(0) @binding(2) var smear: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.size;
  let px = i.uv * size;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let e = u.p0.z;
  let q = px + u.p0.xy * (1.0 - still);
  let uv = q / size;
  let b = textureSample(board, samp, uv).r;
  let m = textureSample(smear, samp, uv).r;
  let chalk = 1.0 - (1.0 - b) * (1.0 - m);

  // the board's tooth (fixed to the board, not the frame): fine grit, and a coarser unevenness
  let tp = q / ppp;
  let grit = noise2(tp * 1.9) * 0.6 + noise2(tp * 0.7 + vec2<f32>(7.0, 3.0)) * 0.4;
  let dep = smoothstep(0.0, 1.0, clamp(chalk * (0.55 + 0.9 * grit) * 1.25 - 0.08, 0.0, 1.0));

  // the slate: near black, mottled where it has been wiped before
  let mottle = noise2(tp * 0.018 + vec2<f32>(3.0, 1.0)) * 0.6 + noise2(tp * 0.06) * 0.4;
  var lum = 0.075 + 0.05 * mottle;
  // chalk dust lies faintly round every stroke
  let dust = clamp(chalk * 3.0, 0.0, 1.0) * 0.05;
  lum = lum + dust + dep * (0.86 - lum);

  // the hand-cranked camera's exposure, frame by frame
  lum = clamp(lum * u.p0.w, 0.0, 1.0);
  // the print's grain, new each frame
  let cell = floor(px / (1.2 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.035 * (1.0 - 0.6 * still);
  // a scratch down the print for a few frames, now and then; a speck of dirt
  let sk = floor(e / 7.0);
  let sx = hash2(vec2<f32>(sk, 2.7)) * size.x;
  let scratch = select(0.0, 1.0, hash2(vec2<f32>(sk, 9.1)) > 0.86) * (1.0 - still);
  lum = lum + scratch * 0.16 * clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0);
  let at = vec2<f32>(hash2(vec2<f32>(e, 2.0)), hash2(vec2<f32>(4.0, e))) * size;
  let speck = select(0.0, 1.0, hash2(vec2<f32>(e * 0.37, 1.0)) > 0.8) * (1.0 - still);
  lum = mix(lum, 0.9, speck * clamp(1.5 - length(px - at) / (2.0 * ppp), 0.0, 1.0));

  // the projector's hot middle
  let c = i.uv - vec2<f32>(0.5, 0.48);
  let vig = length(c * vec2<f32>(1.0, 0.7)) * 1.4;
  lum = lum * (1.06 - 0.38 * vig * vig);
  let col = vec3<f32>(lum * 1.0, lum * 0.975, lum * 0.93) + vec3<f32>(0.004, 0.006, 0.01);
  return vec4<f32>(col, 1.0);
}
