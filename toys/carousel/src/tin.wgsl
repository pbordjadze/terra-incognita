// The small pieces, each a quad: tin herring cut from foil and bent (bright only when their flat side
// turns to the lamp), glass beads for bubbles, card gulls, cotton spray, and the soft pools of a gel lamp.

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

fn tint(c: vec3<f32>, y: f32, depth: f32) -> vec3<f32> {
  // depth back to view metres, for the haze
  let d = depth * 260.0 - 100.0;
  return mix(c, water(y), haze(y, d));
}

fn fish(i: VO) -> vec4<f32> {
  let L = max(i.half.x, 1.0);
  let H = max(i.half.y, 0.6);
  let x = i.uv.x / L; // -1 tail .. 1 head
  let yy = i.uv.y / H;
  // the body: a long leaf; the tail a fork
  let w = 0.9 * pow(max(1.0 - x * x, 0.0), 0.6);
  var inside = abs(yy) - w;
  if (x < -0.72) {
    let f = (-0.72 - x) / 0.28;
    inside = min(abs(abs(yy) - f * 0.9) - 0.22, 0.0) + max(-0.72 - x - 0.3, 0.0) * 4.0;
    inside = abs(abs(yy) - f * 0.85) - 0.25;
  }
  let edge = clamp(0.5 - inside * H, 0.0, 1.0);
  if (edge <= 0.02) { discard; }
  // tin: grey, its back blue-green, and the lamp's flash across it as it turns
  let back = select(0.0, 1.0, yy * i.x.z < 0.0);
  var c = mix(vec3<f32>(0.62, 0.65, 0.66), vec3<f32>(0.25, 0.38, 0.4), back * 0.7);
  c *= 0.55 + 0.45 * i.x.x;
  let glint = i.k.w;
  c += vec3<f32>(1.0, 0.97, 0.88) * glint * (0.9 + 0.6 * (1.0 - abs(yy)));
  // under the water: lit by the studio's blue-green, and hazed
  let y = i.x.w;
  let under = smoothstep(0.0, 2.0, -y);
  c *= mix(vec3<f32>(1.0), vec3<f32>(0.62, 0.86, 0.9) * (0.55 + 0.45 * exp(y * 0.04)), under);
  c = tint(c, y, i.k.z);
  let a = edge * i.x.y;
  if (a < 0.5) { discard; }
  return to_screen(c);
}

fn gull(i: VO, flying: bool) -> vec4<f32> {
  let R = max(i.half.x, 1.0);
  var p = i.uv / R;
  p.x *= i.k.w;
  var a = 0.0;
  var c = vec3<f32>(0.92, 0.91, 0.86);
  if (flying) {
    // a card gull with its wings out, flapped on its pin
    let flap = i.x.z * 0.5;
    let wing = abs(p.y + 0.1 - (abs(p.x) * (0.5 + flap) - abs(p.x) * abs(p.x) * 0.6)) - 0.09 * (1.0 - abs(p.x));
    a = max(a, step(wing, 0.0) * step(abs(p.x), 1.0));
    if (abs(p.x) > 0.8) { c = vec3<f32>(0.12, 0.12, 0.13); }
  } else {
    // sitting on the water: a body, a grey back, a head
    let body = length(vec2<f32>(p.x * 0.9, (p.y - 0.1) * 2.2)) - 0.5;
    let head = length(vec2<f32>(p.x - 0.42, p.y + 0.28)) - 0.17;
    a = step(min(body, head), 0.0);
    if (p.y < 0.05 && p.x < 0.25 && p.x > -0.5) { c = vec3<f32>(0.6, 0.62, 0.66); }
    if (p.x < -0.42 && p.y < 0.1) { c = vec3<f32>(0.1, 0.1, 0.11); }
  }
  if (a < 0.5) { discard; }
  // lit by the sky's last light
  c *= vec3<f32>(0.85, 0.82, 0.92);
  return to_screen(c);
}

@fragment fn fs_opaque(i: VO) -> @location(0) vec4<f32> {
  let kind = i.k.y;
  if (kind < 0.5) { return fish(i); }
  return gull(i, kind > 4.5);
}

@fragment fn fs_air(i: VO) -> @location(0) vec4<f32> {
  let kind = i.k.y;
  let R = max(i.half.x, 0.8);
  let r = length(i.uv) / R;
  if (kind < 1.5) {
    // a glass bead: a bright rim, a highlight up to the left, clear in the middle
    let rim = smoothstep(0.62, 0.95, r) * (1.0 - smoothstep(0.95, 1.1, r));
    let hl = 1.0 - smoothstep(0.0, 0.28, length(i.uv / R - vec2<f32>(-0.35, -0.35)));
    let a = (rim * 0.75 + hl * 0.9) * i.col.a;
    let c = mix(vec3<f32>(0.75, 0.92, 0.95), i.col.rgb, 0.35) * a;
    return vec4<f32>(c * 0.9, a * 0.85);
  }
  if (kind < 3.5) {
    // spray: a soft cotton blob
    let a = (1.0 - smoothstep(0.3, 1.0, r)) * i.col.a * 0.9;
    return vec4<f32>(i.col.rgb * a, a);
  }
  // a gel lamp's pool: light added, no cover
  let g = exp(-r * r * 3.0) * (1.0 - smoothstep(0.85, 1.0, r));
  return vec4<f32>(i.col.rgb * g, 0.0);
}
