// The rostrum camera over McLaren's pastel card. What comes from the process, not a filter:
//   the chain of mixes: two states of the one drawing, `a` fading out while `b` fades in (u.mix)
//   the card: pastel lies on the tooth of the card and skips its hollows, so a stroke breaks up where it
//     is thin; the tooth is the card's own and never moves
//   the lamps: two lamps over the rostrum table, a little warmer and brighter in the middle
//   the stock: a colour reversal stock's grain, new in every exposure, and the faint flicker of an
//     exposure that is a little more or less than the last
struct U { size: vec2<f32>, mix_: f32, frame: f32, flicker: f32, ppp: f32, still: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var sa: texture_2d<f32>;
@group(0) @binding(2) var sb: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

// the card: a toned pastel card, a dusk violet-grey (the paper a pastel is drawn on is chosen mid-tone, so
// the chalk's lights glow off it and its darks sink in)
const CARD: vec3<f32> = vec3<f32>(0.40, 0.35, 0.47);

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  // the card's tooth: pastel caught on its peaks, the hollows nearer the bare card, and every edge
  // broken by it (the pastel is pushed into the grain, never a clean line). The tooth nudges where the
  // chalk lies by a point or so, never smears it: one look into the drawing, not an average of several.
  let px = i.uv * u.size;
  let tp = px / max(u.ppp, 1.0);
  let px1 = 1.0 / u.size;
  let m = clamp(u.mix_, 0.0, 1.0);
  let disp = vec2<f32>(noise2(tp * 1.9) - 0.5, noise2(tp * 1.9 + vec2<f32>(31.0, 7.0)) - 0.5);
  let q = i.uv + disp * 1.6 * max(u.ppp, 1.0) * px1;
  var c = mix(textureSample(sa, samp, q).rgb, textureSample(sb, samp, q).rgb, m);
  let tooth = noise2(tp * 1.7) * 0.5 + noise2(tp * 0.6 + vec2<f32>(7.0, 3.0)) * 0.3 + noise2(tp * 0.13) * 0.2;
  let lay = c - CARD;
  let thick = clamp(max(max(abs(lay.r), abs(lay.g)), abs(lay.b)) * 2.2, 0.0, 1.0);
  let grip = mix(0.55 + 0.6 * tooth, 1.0, thick * thick);
  c = CARD + lay * grip;
  // the tooth's peaks catch the lamps a little where the chalk is thin
  c = c + vec3<f32>((tooth - 0.5) * 0.05 * (1.0 - thick));

  // the lamps
  let d = (i.uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(1.0, 0.7);
  let lamp = 1.06 - 0.45 * dot(d, d);
  c = c * lamp * vec3<f32>(1.02, 1.0, 0.96);

  // the stock: an exposure's flicker, its grain
  c = c * u.flicker;
  let cell = floor(px / (1.3 * max(u.ppp, 1.0)));
  let e = u.frame * (1.0 - u.still);
  let g = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 2.0)) - 1.0;
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c + vec3<f32>(g * 0.022 * (0.3 + 2.0 * l * (1.0 - l)));
  // colour reversal's shoulder: highlights roll off, blacks stay deep
  c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
  c = c * (1.18 - 0.18 * c);
  return vec4<f32>(c, 1.0);
}
