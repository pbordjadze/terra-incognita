// The cloth the poster is painted on, over everything painted (tex): flour sacks sewn together, their
// cotton weave under the paint, the paint's ridges catching the light where a stroke ends, the seam where
// two sacks were stitched, the creases where it was folded to go on the road (the paint cracked off along
// them), and one sack's printed mark coming through where the sky's paint is thin.
// u.p0: x the points' pixels, y the seam's height (fraction), z the fold across (fraction), w reduce motion.

fn lum(c: vec3<f32>) -> f32 { return dot(c, vec3<f32>(0.3, 0.55, 0.15)); }

fn paint_at(p: vec2<f32>) -> vec3<f32> {
  return textureSampleLevel(tex, samp, p / u.size, 0.0).rgb;
}

// The weave: a plain weave of cotton threads, each a little thicker or thinner than the next.
fn weave(px: vec2<f32>, ppp: f32) -> f32 {
  let per = 1.55 * ppp;
  let cell = floor(px / per);
  let f = fract(px / per);
  let over = (i32(cell.x) + i32(cell.y)) % 2 == 0;
  let tx = hash2(vec2<f32>(cell.x, 7.0)) * 0.35 + 0.65;
  let ty = hash2(vec2<f32>(11.0, cell.y)) * 0.35 + 0.65;
  // a warp thread's round across, a weft's
  let warp = sin(f.x * 3.14159) * tx;
  let weft = sin(f.y * 3.14159) * ty;
  let top = select(weft, warp, over);
  return 0.90 + 0.13 * top;
}

// A crease's cracks: the paint lost in flakes along a fold line `d` px away.
fn crack(px: vec2<f32>, d: f32, ppp: f32, along: f32) -> f32 {
  let band = 1.0 - smoothstep(0.5 * ppp, 2.5 * ppp, abs(d));
  let flakes = noise2(vec2<f32>(along / (2.2 * ppp), d / (1.4 * ppp)));
  let lost = smoothstep(0.72, 0.8, flakes) * band * 0.55;
  return lost;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = u.p0.x;
  var col = paint_at(px);
  // the paint's ridges: lit from the top left
  let o = vec2<f32>(1.2, 1.2) * ppp * 0.6;
  let e = lum(paint_at(px - o)) - lum(paint_at(px + o));
  col = col * (1.0 + clamp(e, -0.25, 0.25) * 0.55);
  // the cloth under it
  let wv = weave(px, ppp);
  col = col * mix(1.0, wv, 0.55);
  let cloth = vec3<f32>(0.86, 0.81, 0.69) * wv;
  // the seam: two sacks stitched across, the paint pooled darker along it, the stitches
  let seam_y = u.size.y * u.p0.y + sin(px.x / (60.0 * ppp)) * 1.5 * ppp;
  let ds = px.y - seam_y;
  let ridge = exp(-ds * ds / (2.0 * ppp * ppp));
  col = col * (1.0 - 0.12 * ridge) + vec3<f32>(0.03) * exp(-(ds + 2.5 * ppp) * (ds + 2.5 * ppp) / (1.2 * ppp * ppp));
  let st = fract(px.x / (4.5 * ppp));
  if (abs(ds) < 2.2 * ppp && st < 0.3) {
    col = col * (0.92 + 0.05 * hash2(floor(px / (4.5 * ppp))));
  }
  // the folds: one down the middle, one across the sky; their cracks show the cloth
  let fx = px.x - u.size.x * 0.37 - sin(px.y / (90.0 * ppp)) * 1.2 * ppp;
  let fy = px.y - u.size.y * u.p0.z;
  let lost = max(crack(px, fx, ppp, px.y), crack(px, fy, ppp, px.x));
  col = col * (1.0 - 0.06 * exp(-fx * fx / (2.0 * ppp * ppp)) - 0.05 * exp(-fy * fy / (2.0 * ppp * ppp)));
  col = mix(col, cloth, lost);
  // the sack's printed mark showing through the thin paint of the sky (a ring and three bars)
  let mc = vec2<f32>(u.size.x * 0.76, u.size.y * 0.075);
  let mr = u.size.x * 0.085;
  let dm = length(px - mc);
  let ring = 1.0 - smoothstep(1.2 * ppp, 2.4 * ppp, abs(dm - mr));
  let rel = (px - mc) / mr;
  let bars = step(abs(rel.x), 0.62) * (step(abs(rel.y - 0.0), 0.07) + step(abs(rel.y - 0.25), 0.06) + step(abs(rel.y + 0.25), 0.06));
  let ink = clamp(ring + bars, 0.0, 1.0) * (0.55 + 0.45 * noise2(px / (3.0 * ppp)));
  col = mix(col, col * vec3<f32>(0.80, 0.84, 1.05), ink * 0.35);
  // the sun's fading toward the edges, a little grime where it was handled
  let q = px / u.size;
  let edge = min(min(q.x, 1.0 - q.x), min(q.y, 1.0 - q.y));
  let fade = 1.0 - smoothstep(0.0, 0.06, edge);
  col = mix(col, vec3<f32>(lum(col)) * vec3<f32>(1.04, 0.98, 0.88), fade * 0.35);
  let grime = noise2(px / (70.0 * ppp)) * noise2(px / (17.0 * ppp));
  col = col * (1.0 - 0.07 * grime * fade);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
