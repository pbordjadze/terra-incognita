// The small pieces, each a quad, drawn in pen and ink: herring as quick strokes of the pen, their backs
// inked and their sides left as paper where they turn to the light; bubbles as pen circles; gulls on the water
// and in the air; spray as drawn drops; and the marks a cartoonist draws for what just happened: a burst of
// strokes round an orca that flashed its belly, a jagged star where a tail struck (filled the striker's way),
// and the arrow inked over this phone's own orca.

struct VI {
  @location(0) at: vec4<f32>,
  @location(1) k: vec4<f32>,
  @location(2) col: vec4<f32>,
  @location(3) x: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) k: vec4<f32>,
  @location(2) @interpolate(flat) col: vec4<f32>,
  @location(3) @interpolate(flat) x: vec4<f32>,
  @location(4) @interpolate(flat) half: vec2<f32>,
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, v: VI) -> VO {
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  // a fish's quad is turned to its heading; padded a pixel so its edge can soften
  let pad = vec2<f32>(1.5, 1.5);
  let h = v.at.zw + pad;
  let ca = cos(v.k.x); let sa = sin(v.k.x);
  let o2 = vec2<f32>(c.x * h.x * ca - c.y * h.y * sa, c.x * h.x * sa + c.y * h.y * ca);
  let px = v.at.xy + o2;
  var o: VO;
  o.pos = vec4<f32>(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, v.k.z, 1.0);
  o.uv = c * h;
  o.k = v.k; o.col = v.col; o.x = v.x; o.half = v.at.zw;
  return o;
}

fn fish(i: VO) -> vec4<f32> {
  let L = max(i.half.x, 1.0);
  let H = max(i.half.y, 0.6);
  let x = i.uv.x / L; // -1 tail .. 1 head
  let yy = i.uv.y / H;
  let w = 0.9 * pow(max(1.0 - x * x, 0.0), 0.6);
  var inside = abs(yy) - w;
  if (x < -0.72) {
    let f = (-0.72 - x) / 0.28;
    inside = abs(abs(yy) - f * 0.85) - 0.25;
  }
  let y = i.x.w;
  let lw = 0.8 * pt();
  let edge = inside * H;
  if (edge > lw) { discard; }
  // the outline and the back inked; the side paper, all of it when it turns to the light
  var ink = 1.0 - smoothstep(lw * 0.3, lw, abs(edge + lw * 0.3));
  let back = select(0.0, 1.0, yy * i.x.z < 0.0);
  ink = max(ink, back * 0.85 * (1.0 - i.k.w));
  // too small to draw an outline: a single flick of the pen
  if (L < 3.5 * pt()) { ink = mix(0.95, 0.15, i.k.w); }
  ink *= mix(1.0, 0.75, smoothstep(6.0, 30.0, -y)) * i.x.y;
  if (ink < 0.08 && edge > -lw) { discard; }
  return vec4<f32>(inked(ink), 1.0);
}

fn gull(i: VO, flying: bool) -> vec4<f32> {
  let R = max(i.half.x, 1.0);
  var p = i.uv / R;
  p.x *= i.k.w;
  let lw = 0.9 * pt() / R;
  var ink = 0.0;
  var a = 0.0;
  if (flying) {
    // a gull on the wing: two curved strokes, black tips
    let flap = i.x.z * 0.5;
    let wing = abs(p.y + 0.1 - (abs(p.x) * (0.5 + flap) - abs(p.x) * abs(p.x) * 0.6)) - 0.03 * (1.0 - abs(p.x));
    a = step(wing, lw) * step(abs(p.x), 1.0);
    ink = 1.0;
  } else {
    // sitting on the water: the body's outline, its back ruled grey, black wing tips, the head
    let body = length(vec2<f32>(p.x * 0.9, (p.y - 0.1) * 2.2)) - 0.5;
    let head = length(vec2<f32>(p.x - 0.42, p.y + 0.28)) - 0.17;
    let d = min(body, head);
    a = step(d, lw);
    ink = 1.0 - smoothstep(-lw * 1.6, -lw * 0.4, d) * (1.0 - step(0.0, d));
    if (d < -lw) { ink = 0.0; }
    if (p.y < 0.05 && p.x < 0.25 && p.x > -0.5 && d < 0.0) { ink = max(ink, hatch(i.uv, 0.0, 2.0 * pt(), 0.5, 1.0)); }
    if (p.x < -0.42 && p.y < 0.1 && d < 0.0) { ink = 1.0; }
  }
  if (a < 0.5) { discard; }
  return vec4<f32>(inked(ink), 1.0);
}

@fragment fn fs_opaque(i: VO) -> @location(0) vec4<f32> {
  let kind = i.k.y;
  if (kind < 0.5) { return fish(i); }
  return gull(i, kind > 4.5);
}

// A mark going: the pen's ink doesn't fade to grey, so it goes as the drawings leave it out, a few of its
// pen's widths at a time (1 kept, 0 gone), never a see-through grey.
fn fading(i: VO, a: f32) -> f32 {
  let c = floor(i.uv / (1.6 * pt()));
  return step(hash21(c + i.col.b * 17.0 + 3.0), a);
}

// how far p is from the segment a..b
fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let ab = b - a;
  let h = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  return length(p - a - ab * h);
}

// ink (0..1) laid over with coverage a, premultiplied
fn laid(ink: f32, a: f32) -> vec4<f32> {
  let c = inked(ink);
  let aa = clamp(a, 0.0, 1.0);
  return vec4<f32>(c * aa, aa);
}

@fragment fn fs_air(i: VO) -> @location(0) vec4<f32> {
  let kind = i.k.y;
  let R = max(i.half.x, 0.8);
  let rp = length(i.uv);
  let r = rp / R;
  let lw = 0.8 * pt();
  let ang = atan2(i.uv.y, i.uv.x);
  if (kind > 7.5) {
    // the arrow over your own: one stroke of the pen bowed a little, and its head in two strokes, the
    // nib pressed harder at the tip, the paper scraped clean round it; drawn new each frame, so it wavers as the line does
    let H = i.half.y;
    let q = i.uv;
    let bow = (0.1 + 0.08 * i.col.r) * H * sin((q.y / H + 1.0) * 1.57);
    let shaft = abs(q.x - bow) + max(abs(q.y) - H * 0.98, 0.0);
    let tip = vec2<f32>(0.0, H);
    let wing = vec2<f32>(0.42 * H, -0.5 * H);
    let hl = seg(q, tip, tip + wing);
    let hr = seg(q, tip, tip + vec2<f32>(-wing.x * 0.9, wing.y * 1.05));
    let w = lw * mix(1.3, 2.2, smoothstep(-H, H, q.y));
    let d = min(shaft - w, min(hl, hr) - lw * 1.9);
    // the paper scraped clean round its strokes, so it reads over the ball's hatching
    let keep = fading(i, i.col.a);
    let pen = 1.0 - smoothstep(-0.5, 0.5, d);
    let a = (1.0 - smoothstep(-0.5, 0.5, d - 2.2 * lw)) * keep;
    if (a < 0.01) { discard; }
    return laid(pen, a);
  }
  if (kind > 6.5) {
    // a drop of a blow: a short stroke of the pen along its flight
    let w = max(i.half.y, 0.5 * pt());
    let d = length(vec2<f32>(max(abs(i.uv.x) - max(i.half.x - w, 0.0), 0.0), i.uv.y)) - w;
    let a = (1.0 - smoothstep(-0.5, 0.5, d)) * fading(i, i.col.a);
    if (a < 0.01) { discard; }
    return laid(1.0, a);
  }
  if (kind < 3.5) {
    // a bubble, or a drop of spray: a circle drawn with the pen, the paper inside it clean, a nick of
    // paper left in its ring where the light catches it, and in a bubble a crescent of shadow hatched in
    // its lower side; as it bursts or falls the pen draws less of the ring (only ink and paper, no grey)
    let bubble = kind < 1.5;
    let rr = R * select(0.8, 0.82, bubble);
    let w = lw * 1.25;
    let ring = 1.0 - smoothstep(w * 0.45, w, abs(rp - rr));
    let nick = step(0.35, abs(ang + 2.2));
    let dash = step(1.0 - i.col.a, fract(ang * 0.95 + i.col.r * 7.0));
    let pen = ring * nick * dash;
    let inside = step(rp, rr) * step(0.5, i.col.a);
    var shade = 0.0;
    if (bubble) {
      let cres = step(R * 0.5, length(i.uv + vec2<f32>(R * 0.2, R * 0.25))) * step(0.0, i.uv.y);
      shade = hatch(i.uv, 0.8, 1.8 * pt(), 0.7, 3.0) * cres * inside;
    }
    let a = max(pen, inside);
    if (a < 0.5) { discard; }
    return laid(max(pen, shade), 1.0);
  }
  if (kind < 4.5) {
    // the flash: short strokes standing out round where it happened, as a cartoonist marks a gleam
    let n = 11.0;
    let k = fract(ang / 6.2832 * n + 0.5 * i.col.r) - 0.5;
    let dash = 1.0 - smoothstep(lw * 0.5, lw * 1.2, abs(k) * rp * 6.2832 / n);
    let grow = i.col.g;
    let band = step(0.55 + 0.25 * grow, r) * (1.0 - step(0.8 + 0.2 * grow, r));
    let a = dash * band * fading(i, i.col.a);
    return laid(1.0, a);
  }
  // the slap: a jagged star, filled the striker's way, outlined heavy
  let pts = 9.0;
  let spike = abs(fract(ang / 6.2832 * pts + i.col.g) - 0.5) * 2.0;
  let edge = R * mix(1.0, 0.52, spike);
  let d = rp - edge;
  if (d > lw * 1.6) { discard; }
  var ink = fill(i.col.r, i.uv, i.col.b, 1.0);
  ink = max(ink, 1.0 - smoothstep(lw * 0.6, lw * 1.6, abs(d + lw * 0.6)));
  let a = (1.0 - step(lw * 1.6, d)) * fading(i, i.col.a);
  return laid(ink, a);
}
