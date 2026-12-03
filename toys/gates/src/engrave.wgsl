// The pieces on the stand: pages of steel engravings, cut out and coloured by hand. An engraver made tone
// with lines alone, each line cut wider where the picture is darker and following the form it shades,
// crossed with a second set in the deepest shade; a plate's sky was ruled by machine in level lines, fading
// to bare paper overhead. Round each piece, the white margin the scissors left. Over the print, a watercolour wash, uneven, pooling a little, never quite filling the paper.

struct U { size: vec2<f32>, ppp: f32, drawing: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) wash: vec4<f32>,
  @location(3) look: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) wash: vec4<f32>,
  @location(2) tone: f32,
  @location(3) @interpolate(flat) look: vec4<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.wash = v.wash;
  o.tone = v.look.x;
  o.look = v.look;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let s = f * f * (3.0 - 2.0 * f);
  let a = h2(i);
  let b = h2(i + vec2<f32>(1.0, 0.0));
  let c = h2(i + vec2<f32>(0.0, 1.0));
  let d = h2(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// One set of engraved lines across `y` (points), `gap` apart, each as wide as `tone` asks, its edge
// antialiased over `aa` points. The burin's line swells and thins a little along its length.
fn lines(y: f32, gap: f32, tone: f32, aa: f32, swell: f32) -> f32 {
  let d = abs(fract(y / gap) - 0.5) * gap;
  let w = clamp(tone * (0.7 + 0.6 * swell), 0.0, 1.0) * gap;
  // where the tone is nothing the plate was left uncut: no hairline
  return (1.0 - smoothstep(w * 0.5 - aa * 0.5, w * 0.5 + aa * 0.5, d)) * smoothstep(0.0, 0.08, tone);
}

fn rot(q: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a);
  let s = sin(a);
  return vec2<f32>(c * q.x - s * q.y, s * q.x + c * q.y);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let kind = i32(i.look.y + 0.5);
  let seed = i.look.z;
  let tone = clamp(i.tone, 0.0, 1.0);
  let sw = vnoise(q * 0.09 + seed);
  // the burin's line bends slowly with the form, never wanders
  let wob = (vnoise(q * 0.012 + seed * 1.7) - 0.5) * 7.0 + (vnoise(q * 0.05 + seed) - 0.5) * 0.5;
  var ink = 0.0;
  var paper = vec3<f32>(0.955, 0.93, 0.86);
  if (kind == 0) {
    ink = 1.0;
  } else if (kind == 1) {
    // the ruled sky: level lines, slightly irregular where the ruling machine's diamond chattered
    ink = lines(q.y + wob * 0.06, 1.35, tone, aa, sw);
  } else if (kind == 2) {
    // hills: lines across the slope, crossed in the shade
    let a = rot(q, -0.3);
    ink = lines(a.y + wob, 1.4, tone * 0.85, aa, sw);
    let b = rot(q, 0.75);
    ink = max(ink, lines(b.y + wob * 0.5, 1.4, max(tone - 0.55, 0.0) * 1.6, aa, sw));
  } else if (kind == 3) {
    // a cloud: the sky's ruling run through it thinner, bending over its lobes, darker under it
    let bend = 2.0 * vnoise(q * vec2<f32>(0.02, 0.03) + seed);
    ink = lines(q.y + bend, 1.9, tone, aa, sw);
  } else if (kind == 4) {
    // the sun: rings in its disc, the plate's mid-tone ground left in its middle
    let r = length(q);
    ink = lines(r + wob * 0.3, 1.5, tone * smoothstep(0.0, 18.0, r), aa, sw);
  } else if (kind == 5) {
    ink = lines(q.y + wob * 0.2, 1.2, tone, aa, sw);
  } else if (kind == 6) {
    // cut stone: courses, then an upright hatch in its shade
    let course = lines(q.y + wob * 0.1, 5.0, 0.1 + tone * 0.1, aa, sw);
    let hatch = lines(q.x + 0.25 * q.y + wob * 0.2, 1.3, tone * 0.9, aa, sw);
    ink = max(course, hatch);
  } else if (kind == 7) {
    let g = floor(q / 2.4);
    let c = (g + 0.25 + 0.5 * vec2<f32>(h2(g + seed), h2(g + seed + 3.3))) * 2.4;
    let on = step(1.0 - tone, h2(g + seed * 2.0));
    ink = on * (1.0 - smoothstep(0.45, 0.45 + aa, length(q - c)));
    paper = vec3<f32>(0.99, 0.985, 0.97);
  } else if (kind == 11) {
    ink = 0.0;
  } else if (kind == 9) {
    // the margin of bare paper the scissors left
    ink = 0.0;
  } else if (kind == 10) {
    // land engraved along its skyline: q.y is the depth below the crest, so the lines follow it; the
    // gap opens a little down the slope, the tone is modelled in broad patches, crossed in the shade
    let depth = max(q.y, 0.0);
    let model = clamp(tone + 0.14 * (vnoise(vec2<f32>(q.x * 0.012, depth * 0.02) + seed) - 0.5), 0.0, 1.0);
    // each layer its own spacing, so near and far never beat together: the ridge finest, the near hills
    // wider, the rock in front widest (the page's seed tells them apart)
    let layer = select(select(2.0, 1.5, seed < 50.0), 1.0, seed < 8.0);
    let gap = (1.25 + 0.003 * depth) * layer;
    ink = lines(depth + wob * 0.08, gap, model, aa, sw);
    let b = rot(q, 0.95);
    ink = max(ink, lines(b.y + wob * 0.4, 1.3, max(model - 0.55, 0.0) * 1.6, aa, sw));
  } else {
    // foliage: short curls
    let g = floor(q / 3.2);
    let c = (g + 0.5) * 3.2;
    let d = abs(length(q - c) - 1.1 - 0.5 * h2(g + seed));
    ink = step(0.35, h2(g + seed + 1.0)) * (1.0 - smoothstep(0.35 * tone + 0.1, 0.35 * tone + 0.1 + aa, d));
    ink = max(ink, lines(rot(q, 0.9).y + wob, 1.4, tone * 0.7, aa, sw));
  }
  // the page: its fibre and foxing
  paper = paper * (0.975 + 0.05 * vnoise(q * 0.8 + seed)) - 0.02 * smoothstep(0.8, 0.95, vnoise(q * 0.01 + seed * 5.0));
  // the wash: watercolour laid unevenly, pooling into a slightly darker tide where it dried
  let blot = vnoise(q * 0.012 + seed * 2.3) * 0.7 + vnoise(q * 0.05 + seed) * 0.3;
  let tide = smoothstep(0.44, 0.5, blot) - smoothstep(0.5, 0.56, blot);
  var amount = clamp(i.wash.a * (0.8 + 0.35 * blot + 0.08 * tide), 0.0, 1.0);
  if (kind == 3) {
    // a cloud's paper is washed evenly: no pooling to read as an airbrush
    amount = i.wash.a;
  }
  var washed = paper * mix(vec3<f32>(1.0), i.wash.rgb, amount);
  if (kind == 9) {
    washed = paper * 1.02;
  }
  // the engraver's ink: a warm black, a little of the wash showing through it
  let inkc = vec3<f32>(0.11, 0.09, 0.08) * mix(vec3<f32>(1.0), i.wash.rgb, 0.35 * amount);
  let c = mix(washed, inkc, clamp(ink, 0.0, 1.0));
  let a = clamp(i.look.w, 0.0, 1.0);
  return vec4<f32>(c * a, a);
}
