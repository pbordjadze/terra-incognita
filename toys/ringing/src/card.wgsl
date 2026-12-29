// The cut-outs' card: each piece's ink and watercolour as Firmin painted them, on white card. Watercolour
// is not a flat colour: the pigment settles into the card's tooth (granulation), the wash dries darker at
// its edges and where it pooled, a wetter wash blooms with pale backruns and leaves tide lines, and the
// brush leaves its strokes. Ink is a dense brown-black with a faint sheen. All of it moves with its piece.

struct U { size: vec2<f32>, ppp: f32, spare: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) color: vec4<f32>,
  @location(3) look: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) @interpolate(flat) color: vec4<f32>,
  @location(2) @interpolate(flat) look: vec4<f32>,
  @location(3) screen: vec2<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.color = v.color;
  o.look = v.look;
  o.screen = v.pos;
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
fn fbm(q: vec2<f32>) -> f32 {
  return 0.5 * vnoise(q) + 0.3 * vnoise(q * 2.1 + 3.7) + 0.2 * vnoise(q * 4.3 + 9.1);
}

// a watercolour wash of pigment `c` over card, at card point `q` (points), wetness `wet`, seed `s`
fn wash(c: vec3<f32>, q: vec2<f32>, wet: f32, s: f32) -> vec3<f32> {
  // how much pigment lies here: pooled, bloomed and settled
  let pool = fbm(q * 0.018 + s * 7.0);
  var dens = 0.78 + 0.42 * (pool - 0.5);
  // backruns: a wetter wash pushed pigment out of pale blooms and left a dark tide line round each
  let bloom = fbm(q * 0.035 + s * 3.1 + 11.0);
  let edge = 1.0 - smoothstep(0.0, 0.035, abs(bloom - 0.58));
  dens = dens - wet * 0.32 * smoothstep(0.58, 0.7, bloom) + wet * 0.3 * edge;
  // the brush's strokes, a faint banding along one direction
  let stroke = vnoise(vec2<f32>(q.x * 0.05 + q.y * 0.012, q.y * 0.4) + s);
  dens = dens + (stroke - 0.5) * 0.12;
  // granulation: pigment settled in the card's tooth
  let tooth = vnoise(q * 0.9 + s * 13.0) * 0.6 + vnoise(q * 2.3 + s) * 0.4;
  dens = dens + (tooth - 0.5) * 0.22;
  dens = clamp(dens, 0.2, 1.3);
  // watercolour is transparent: the card shows through, the colour multiplying over it
  let card = vec3<f32>(0.965, 0.948, 0.9);
  let absorb = vec3<f32>(1.0) - c;
  return card * (vec3<f32>(1.0) - absorb * dens);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / max(u.ppp, 1.0);
  let sp = i.screen / max(u.ppp, 1.0);
  let kind = i32(i.look.x + 0.5);
  let s = i.look.y;
  let wet = i.look.z;
  let a = clamp(i.color.a, 0.0, 1.0);
  var col = i.color.rgb;
  if (kind == 1) {
    // ink: dense, a little uneven where the pen ran dry
    col = col + vec3<f32>(0.05) * vnoise(q * 0.6 + s);
  } else if (kind == 2) {
    // a shadow on the stand: soft-edged only in that its own darkness varies
    return vec4<f32>(vec3<f32>(0.03, 0.02, 0.02) * a, a * (0.85 + 0.15 * vnoise(sp * 0.2)));
  } else if (kind == 3) {
    let t = 0.97 - 0.05 * vnoise(q * 1.3 + s);
    col = vec3<f32>(t, t * 0.985, t * 0.95);
  } else if (kind == 4) {
    // a sally: bands of red, white and blue wool across it, each tuft fuzzed
    let fuzz = vnoise(q * vec2<f32>(0.6, 1.8) + s) - 0.5;
    let band = fract(q.x / 7.0 + fuzz * 0.18);
    // the band's: red, white and blue; a ringer's (wet 1): their colour, white and its darker shade
    var wool = col;
    if (band > 0.36 && band < 0.62) { wool = vec3<f32>(0.93, 0.91, 0.85); }
    if (band >= 0.62 && band < 0.86) { wool = mix(vec3<f32>(0.14, 0.22, 0.52), col * 0.55, wet); }
    col = wash(wool, q, 0.25, s);
    col = col * (0.88 + 0.18 * vnoise(q * vec2<f32>(1.6, 0.5) + s * 2.0));
    return vec4<f32>(col * a, a);
  } else if (kind == 5) {
    // boards: the grain painted along each board in a darker wash
    let g = vnoise(vec2<f32>(q.x * 0.02, q.y * 0.45 + s * 5.0));
    let ring = smoothstep(0.55, 0.62, fract(g * 6.0 + q.x * 0.004));
    col = wash(col * (0.92 + 0.12 * g) - vec3<f32>(0.07) * ring, q, wet, s);
    return vec4<f32>(col * a, a);
  } else if (kind == 6) {
    // gold paint: a flat ochre that lifts to a warm shine where its flakes face the lamps
    let flake = h2(floor(q * 0.9) + s);
    let shine = smoothstep(0.8, 0.98, flake) * 0.35 + vnoise(q * 0.15 + s) * 0.15;
    col = col * (0.85 + shine) + vec3<f32>(0.12, 0.09, 0.02) * shine;
    return vec4<f32>(col * a, a);
  } else if (kind == 7) {
    // rope: hemp strands twisting along it, a darker line between each
    let tw = fract((q.x + q.y * 1.6) / 4.5);
    let strand = smoothstep(0.0, 0.25, tw) * (1.0 - smoothstep(0.75, 1.0, tw));
    col = wash(col * (0.7 + 0.35 * strand), q, 0.15, s);
    return vec4<f32>(col * a, a);
  } else if (kind == 8) {
    // lime-wash on stone: the coursing showing through faintly, the wash patchy
    let course = abs(fract(q.y / 22.0) - 0.5);
    let joint = 1.0 - smoothstep(0.0, 0.05, course);
    let blot = fbm(q * 0.01 + s);
    col = wash(col - vec3<f32>(0.06, 0.055, 0.05) * joint - vec3<f32>(0.05) * blot, q, wet, s);
    return vec4<f32>(col * a, a);
  } else if (kind == 9) {
    // the window: leaded quarries of pale glass, the sky through them
    let d = abs(fract((q.x + q.y) / 18.0) - 0.5) + 0.0;
    let e = abs(fract((q.x - q.y) / 18.0) - 0.5);
    let lead = 1.0 - smoothstep(0.0, 0.04, min(d, e));
    col = mix(wash(col, q, 0.6, s), vec3<f32>(0.16, 0.15, 0.14), lead * 0.85);
    return vec4<f32>(col * a, a);
  }
  if (kind == 0) {
    col = wash(col, q, wet, s);
  }
  return vec4<f32>(col * a, a);
}
