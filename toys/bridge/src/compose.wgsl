// The picture: a harmonograph on its mahogany table under a lamp, seen from above.
//   the sheet pinned at the top, the bridge drawn on it in iron-gall ink (`scene`: its alpha the ink),
//     fading out toward its foot as a pen sketch does
//   the brass table, moved by the bridge's pendulum, and the card clipped to it with two springs
//   the card's ink (`ink`: its alpha), laid by the glass pen and kept; ink that has settled into the
//     card pools darker at the line's edges, as a glass pen's line dries
//   the pen's long rod from its pendulum off to the right, and the glass pen at its end
struct U {
  // size, time, px a point
  a: vec4<f32>,
  // the sheet: x0, y0, x1, y1
  sheet: vec4<f32>,
  // the card now: centre, half size
  card: vec4<f32>,
  // the brass table now: centre, half size
  brass: vec4<f32>,
  // the nib (x, y), pen lifted 0..1, the ink's shift (the card's travel since it was laid)
  pen: vec4<f32>,
  // the card's ink (rgb), the drawing's fade line
  ink: vec4<f32>,
  // the rod's pivot (x, y), the figure's radius, the card's seed
  rod: vec4<f32>,
  // reduce motion, the ink layer's own y shift, spare
  more: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var inkt: texture_2d<f32>;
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

// signed distance to a rectangle (centre, half size), rounded by r
fn rect(p: vec2<f32>, c: vec2<f32>, h: vec2<f32>, r: f32) -> f32 {
  let q = abs(p - c) - h + vec2<f32>(r, r);
  return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let ab = b - a;
  let h = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  return length(p - a - ab * h);
}

// paper's tooth at p (in points), seeded
fn tooth(tp: vec2<f32>, sd: f32) -> f32 {
  return noise2(tp * 1.3 + vec2<f32>(sd * 17.0, sd * 3.0)) * 0.55
       + noise2(tp * 0.45 + vec2<f32>(sd * 5.0, sd * 11.0)) * 0.3
       + noise2(tp * 0.1 + vec2<f32>(sd, sd * 2.0)) * 0.15;
}

// coverage of a shape whose signed distance is d, over a pixel
fn cover(d: f32, px: f32) -> f32 { return clamp(0.5 - d / px, 0.0, 1.0); }

// ink of alpha `a` as it settles into paper: the line's edges pool a little darker, its middle is
// thinner; the paper's tooth breaks it a little
fn settle(a: f32, edge: f32, t: f32) -> f32 {
  return clamp(a * (0.78 + 0.35 * t) + edge * 0.9, 0.0, 1.0);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.a.xy;
  let ppp = max(u.a.w, 1.0);
  let px = i.uv * size;
  let tp = px / ppp;
  let one = ppp * 0.7;

  // the mahogany: long grain along the table, figured here and there, French-polished
  let gx = tp * vec2<f32>(0.012, 0.16);
  let grain = noise2(gx + vec2<f32>(noise2(tp * 0.02) * 3.0, 0.0)) * 0.6 + noise2(gx * vec2<f32>(3.0, 2.5)) * 0.4;
  var col = mix(vec3<f32>(0.20, 0.085, 0.045), vec3<f32>(0.34, 0.15, 0.075), grain);
  col = col * (0.85 + 0.25 * noise2(tp * vec2<f32>(0.004, 0.05)));

  // shadows the sheet and the card cast on the wood (the lamp is above and a little to the left)
  let sh = u.sheet;
  let sc = vec2<f32>((sh.x + sh.z) * 0.5, (sh.y + sh.w) * 0.5);
  let shh = vec2<f32>((sh.z - sh.x) * 0.5, (sh.w - sh.y) * 0.5);
  let ds = rect(px - vec2<f32>(6.0, 9.0) * ppp, sc, shh, 2.0 * ppp);
  col = col * (1.0 - 0.45 * clamp(1.0 - ds / (14.0 * ppp), 0.0, 1.0) * select(1.0, 0.0, ds > 14.0 * ppp));
  let dbs = rect(px - vec2<f32>(5.0, 8.0) * ppp, u.brass.xy, u.brass.zw, 4.0 * ppp);
  col = col * (1.0 - 0.5 * clamp(1.0 - dbs / (12.0 * ppp), 0.0, 1.0));

  // the sheet with the bridge drawn on it
  let dsh = rect(px, sc, shh, 1.5 * ppp);
  let t1 = tooth(tp, 3.0);
  let paper = vec3<f32>(0.945, 0.905, 0.815) * (0.97 + 0.05 * t1);
  let s = textureSample(scene, samp, px / size).a;
  // the sketch fades out above the sheet's foot, as a pen sketch is left unfinished there
  let fade = clamp((u.ink.w - px.y) / (size.x * 0.1), 0.0, 1.0);
  let sa = settle(s, 0.0, t1) * fade;
  let sepia = vec3<f32>(0.16, 0.10, 0.065);
  let sheet_col = mix(paper, sepia, sa);
  col = mix(col, sheet_col, cover(dsh, one));
  // brass pins at its top corners
  for (var k = 0; k < 2; k = k + 1) {
    let pin = vec2<f32>(select(sh.x + 14.0 * ppp, sh.z - 14.0 * ppp, k == 1), sh.y + 14.0 * ppp);
    let dp = length(px - pin) - 4.0 * ppp;
    let lit = clamp(1.0 - length(px - pin + vec2<f32>(1.5, 1.5) * ppp) / (4.0 * ppp), 0.0, 1.0);
    col = mix(col, vec3<f32>(0.55, 0.42, 0.18) + vec3<f32>(0.4, 0.33, 0.2) * lit, cover(dp, one));
  }

  // the brass table: brushed, its edge bevelled
  let db = rect(px, u.brass.xy, u.brass.zw, 4.0 * ppp);
  let brush = noise2((px - u.brass.xy) / ppp * vec2<f32>(0.03, 1.4));
  var brass = vec3<f32>(0.60, 0.46, 0.21) * (0.86 + 0.22 * brush);
  brass = brass + vec3<f32>(0.25, 0.2, 0.1) * clamp(1.0 + db / (3.0 * ppp), 0.0, 1.0) * select(0.0, 1.0, db > -3.0 * ppp);
  col = mix(col, brass, cover(db, one));

  // the card on it, and the figure's ink
  let dc = rect(px, u.card.xy, u.card.zw, 1.0 * ppp);
  let sd = u.rod.w;
  let t2 = tooth(tp - vec2<f32>(u.card.x, 0.0) / ppp, sd);
  var card = vec3<f32>(0.975, 0.96, 0.925) * (0.965 + 0.05 * t2);
  let iq = (px - vec2<f32>(u.pen.w, 0.0)) / size;
  let e = vec2<f32>(1.3 * ppp, 1.3 * ppp) / size;
  let a0 = textureSample(inkt, samp, iq).a;
  let ab = 0.25 * (textureSample(inkt, samp, iq + vec2<f32>(e.x, 0.0)).a + textureSample(inkt, samp, iq - vec2<f32>(e.x, 0.0)).a
                 + textureSample(inkt, samp, iq + vec2<f32>(0.0, e.y)).a + textureSample(inkt, samp, iq - vec2<f32>(0.0, e.y)).a);
  let edge = clamp(a0 - ab, 0.0, 1.0);
  let ia = settle(a0, edge, t2);
  card = mix(card, u.ink.rgb * (1.0 - 0.35 * edge), ia);
  col = mix(col, card, cover(dc, one));

  // the two springs that clip the card down, at its top and bottom
  for (var k = 0; k < 2; k = k + 1) {
    let y = select(u.card.y - u.card.w, u.card.y + u.card.w, k == 1);
    let dsp = rect(px, vec2<f32>(u.card.x, y), vec2<f32>(u.card.z * 0.55, 3.2 * ppp), 1.5 * ppp);
    let shine = 0.75 + 0.35 * clamp(1.0 - abs(px.y - y + 1.0 * ppp) / (2.0 * ppp), 0.0, 1.0);
    col = mix(col, vec3<f32>(0.66, 0.54, 0.30) * shine, cover(dsp, one));
  }

  // the pen's rod and the glass pen: its shadow first (further when it is lifted), then itself
  let nib = u.pen.xy;
  let lift = u.pen.z;
  let off = vec2<f32>(4.0, 6.0) * ppp * (1.0 + 2.5 * lift);
  let piv = u.rod.xy;
  // the rod's shadow stops at the collar: the fine glass pen casts almost none
  let dr_sh = seg(px - off, piv, nib + normalize(piv - nib) * 12.0 * ppp) - 3.0 * ppp;
  col = col * (1.0 - 0.35 * clamp(1.0 - dr_sh / (6.0 * ppp), 0.0, 1.0));
  let dr = seg(px, piv, nib + normalize(piv - nib) * 14.0 * ppp) - 2.6 * ppp;
  let along = clamp(abs(dot(normalize(vec2<f32>(nib.y - piv.y, piv.x - nib.x)), px - nib)) / (2.6 * ppp), 0.0, 1.0);
  let rod = vec3<f32>(0.10, 0.06, 0.035) + vec3<f32>(0.22, 0.15, 0.09) * (1.0 - along) * (1.0 - along);
  col = mix(col, rod, cover(dr, one));
  // the glass pen: a clear tube tapering from the collar to its fine point, a bright edge on each
  // side and the ink a thread down its bore; clear glass lets the card show through it
  let up = normalize(piv - nib);
  let tip = nib + up * 0.6 * ppp;
  let head = nib + up * 9.0 * ppp;
  let t = clamp(dot(px - tip, up) / (8.4 * ppp), 0.0, 1.0);
  let rad = mix(0.7, 2.4, t) * ppp;
  let dgl = seg(px, tip, head) - rad;
  let across = abs(dot(vec2<f32>(up.y, -up.x), px - tip)) / max(rad, 0.01);
  let sheen = smoothstep(0.55, 0.95, across);
  let bore = clamp(1.0 - across / 0.4, 0.0, 1.0);
  var glass = mix(col, vec3<f32>(0.96, 0.97, 1.0), 0.18 + 0.5 * sheen);
  glass = mix(glass, u.ink.rgb, bore * 0.85);
  col = mix(col, glass, cover(dgl, one));

  // the collar that holds the pen
  let dcol = length(px - (nib + normalize(piv - nib) * 12.0 * ppp)) - 4.5 * ppp;
  col = mix(col, vec3<f32>(0.58, 0.45, 0.2), cover(dcol, one));

  // the lamp: warm in the middle, falling off to the corners
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.45, 0.45)) * vec2<f32>(1.0, 0.55));
  col = col * (1.08 - 0.42 * pool * pool);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
