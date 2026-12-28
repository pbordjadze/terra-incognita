// The folio: the painted layer (`tex`, premultiplied) laid on a sheet of polished paper as the 1315 copy's
// painter laid opaque watercolour on his. What comes from the material, not a filter:
//   the paper: laid paper of the period, sized and burnished, warm cream, with its long fibres and the
//     faint chain lines of the mould it was made on, a little darker toward the edges where hands held it
//   the pigments: opaque, sitting on the paper's surface; mineral blue (lapis) is ground coarse, so its
//     grains show; every colour gathers a little darker at its edges where the brush stopped
//   the gold: leaf and shell gold catch the light as the reader's lamp (or the phone) moves
//   age: a scatter of foxing, the soft brown spots old paper takes
// p0: x pixels a point, y night (0..1), z the time (s), w 1 for Reduce Motion

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.x, 1.0);
  let uv = px / size;
  let paint = textureSample(tex, samp, uv);
  let o = vec2<f32>(2.0 * ppp, 0.0) / size;
  let o2 = vec2<f32>(0.0, 2.0 * ppp) / size;
  let around = (textureSample(tex, samp, uv + o).a + textureSample(tex, samp, uv - o).a
    + textureSample(tex, samp, uv + o2).a + textureSample(tex, samp, uv - o2).a) * 0.25;

  // the sheet
  let pt = px / ppp;
  let fibre = noise2(pt * vec2<f32>(0.06, 0.7)) * 0.6 + noise2(pt * vec2<f32>(0.5, 0.11) + 7.0) * 0.4;
  let chain = 0.5 + 0.5 * cos(pt.x * 6.2831 / 26.0);
  let tooth = noise2(pt * 1.3);
  var paper = vec3<f32>(0.875, 0.8, 0.66) * (0.975 + 0.035 * fibre - 0.012 * chain * chain * chain * chain);
  paper = paper * (0.985 + 0.015 * tooth);
  // the leaf's old stains: broad, soft tide marks of a darker buff
  let stain = noise2(pt * 0.012 + vec2<f32>(4.0, 1.0)) * 0.7 + noise2(pt * 0.035) * 0.3;
  paper = paper * (1.0 - 0.09 * smoothstep(0.45, 0.85, stain));
  let edge = length((uv - 0.5) * vec2<f32>(1.0, 0.55)) * 1.6;
  paper = paper * (1.0 - 0.1 * edge * edge * edge);
  // foxing
  for (var i = 0; i < 5; i = i + 1) {
    let c = vec2<f32>(hash2(vec2<f32>(f32(i), 3.7)), hash2(vec2<f32>(5.1, f32(i)))) * size;
    let r = (6.0 + 22.0 * hash2(vec2<f32>(f32(i), 9.9))) * ppp;
    let d = length(px - c) / r;
    paper = mix(paper, paper * vec3<f32>(0.9, 0.82, 0.7), 0.25 * clamp(1.0 - d, 0.0, 1.0) * noise2(px / (3.0 * ppp) + f32(i)));
  }

  // the pigment, opaque over the paper
  let a = clamp(paint.a, 0.0, 1.0);
  var col = paint.rgb;
  if (a > 0.001) {
    let straight = paint.rgb / max(a, 0.001);
    // coarse-ground blue: its grains
    let blue = clamp((straight.b - straight.r) * 2.5, 0.0, 1.0);
    let grain = hash2(floor(px / (1.1 * ppp))) * 0.6 + noise2(pt * 0.9) * 0.4;
    var s = straight * (1.0 - blue * 0.16 * (grain - 0.4));
    // a colour gathered at its edge where the brush stopped
    let rim = clamp((a - around) * 3.0, 0.0, 1.0) * clamp(a * 1.2, 0.0, 1.0);
    s = s * (1.0 - 0.28 * rim);
    // the surface of the paint: laid by hand, never quite even, a little of the paper's tooth showing
    let mottle = noise2(pt * 0.09 + vec2<f32>(3.1, 7.7)) * 0.6 + noise2(pt * 0.31) * 0.4;
    s = s * (0.93 + 0.12 * mottle) * (0.97 + 0.05 * tooth);
    // where the brush ran thin, the paper's own cream comes through
    let thin = clamp((noise2(pt * 0.6 + 11.0) - 0.78) * 4.0, 0.0, 1.0) * (1.0 - blue);
    s = mix(s, paper, 0.3 * thin);
    // gold: a warm yellow, ochre-brown in the shadow of the lamp, bright where it faces it
    let gd = length(straight - vec3<f32>(0.79, 0.6, 0.24));
    let gold = clamp(1.0 - gd * 6.0, 0.0, 1.0);
    let lamp = 0.5 + 0.5 * sin(px.x / ppp * 0.023 + px.y / ppp * 0.017 + u.p0.z * 0.5 * (1.0 - u.p0.w));
    s = s + gold * vec3<f32>(0.22, 0.17, 0.06) * (lamp * lamp - 0.3);
    col = s * a;
  }
  var outc = paper * (1.0 - a) + col;
  // light added on the layer (gold catching the light) comes over everything
  let night = u.p0.y;
  // a night folio is read by lamplight: the page a little dimmer and cooler away from the lamp
  let lampd = length((uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, 0.7));
  outc = outc * mix(vec3<f32>(1.0), vec3<f32>(0.8, 0.82, 0.9) * (1.0 - 0.35 * lampd), night);
  return vec4<f32>(clamp(outc, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
