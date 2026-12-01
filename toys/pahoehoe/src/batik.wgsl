// One frame of batiked film, projected (`batik.rs`). Harry Smith's process for Nos. 2 and 3, as he told
// P. Adams Sitney: gummed dots on clear 35 mm film, a colour sprayed over, the strip greased with Vaseline,
// the dots lifted and a second colour sprayed, so one colour sits inside each shape and another outside it,
// "multiplied with different colors"; dyes and spray paint on the bare base. Sitney saw in the result "the
// vibrancy of directly applied color with its frame-by-frame fluctuations", "an absence of color at the
// points where the circles meet the base", and "a discreet amount of flaking" (SOURCES.md).
//
// So each pixel is: the projector's light through the clear base, through whichever dye's spray reached it
// (its droplets, its pooling, its unevenness: a mouth atomizer's), with a hairline of bare base where two
// stencils met, now and then a flake gone, the grease's smear where steam is, and the projection's grain,
// dust and flicker. Every frame is sprayed anew.

struct U {
  size: vec2<f32>,
  frame: f32,
  ppp: f32,
  off: vec2<f32>,
  flicker: f32,
  calm: f32,
  pal: array<vec4<f32>, 16>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var stencil: texture_2d<f32>;
@group(0) @binding(2) var steam: texture_2d<f32>;
@group(0) @binding(3) var lin: sampler;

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

fn load(q: vec2<i32>) -> vec4<f32> {
  let m = vec2<i32>(u.size) - vec2<i32>(1, 1);
  return textureLoad(stencil, clamp(q, vec2<i32>(0, 0), m), 0);
}
fn dye_of(c: vec4<f32>) -> i32 { return i32(round(c.r * 15.0)); }
fn lin3(c: vec3<f32>) -> vec3<f32> { return c * c; }

// How much of a dye's spray lands: dark dyes were sprayed thick, the light ones thin.
fn density(d: i32) -> f32 {
  if (d <= 4) { return 0.965; }
  if (d == 10) { return 0.55; }
  if (d == 13) { return 0.8; }
  if (d >= 11) { return 0.94; }
  return 0.9;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  // a pixel's scale: the film's details are sized in points, as the phone shows them
  let k = max(u.ppp, 1.0) / 3.0;
  let fr = u.frame;
  // the stencils' edges: cut by hand with scissors and laid with a damp gummed edge, never true, and
  // laid anew each frame (a warp of a pixel or two, new every frame)
  let wseed = vec2<f32>(fr * 3.17, fr * 5.31);
  let warp = vec2<f32>(noise2(px / (7.0 * k) + wseed) - 0.5, noise2(px / (7.0 * k) - wseed + 19.0) - 0.5) * 3.4 * k
    + vec2<f32>(noise2(px / (26.0 * k) + wseed * 0.5) - 0.5, noise2(px / (26.0 * k) - wseed * 0.5 + 7.0) - 0.5) * 3.0 * k;
  let q = vec2<i32>(floor(px + u.off + warp));
  let c = load(q);
  let d = dye_of(c);
  let id = c.g;
  let lamp = vec3<f32>(1.0, 0.955, 0.86);

  // seams: where this stencil meets another, the base shows bare (a hairline; darker between two crusts);
  // further in, the dye pooled against the stencil's edge (a tide line)
  let r = i32(round(1.0 * k + 0.4));
  let r2 = i32(round(4.5 * k + 0.5));
  var seam = 0.0;
  var edge = 0.0;
  var other_hot = false;
  var offs = array<vec2<i32>, 4>(vec2(1, 0), vec2(-1, 0), vec2(0, 1), vec2(0, -1));
  let hot = d >= 5 && d <= 10;
  for (var j = 0; j < 4; j = j + 1) {
    let n = load(q + offs[j] * r);
    if (abs(n.r - c.r) > 0.03 || abs(n.g - c.g) > 0.004) {
      let n_hot = dye_of(n) >= 5 && dye_of(n) <= 10;
      // two glowing inlays butt against each other, dye to dye: the bare base shows where a glowing
      // inlay meets the ground or the crust, at the flow's edge, not between its own heats
      seam = seam + select(0.25, 0.0, hot && n_hot);
      if (n_hot) { other_hot = true; }
    }
    let m = load(q + offs[j] * r2);
    if (abs(m.r - c.r) > 0.03 || abs(m.g - c.g) > 0.004) {
      edge = edge + 0.25;
    }
  }
  // the bare hairline is where the spray didn't reach: it comes and goes along the edge
  seam = seam * smoothstep(0.15, 0.6, noise2(px / (22.0 * k) + wseed * 1.7)) * 0.9;

  // the spray: droplets, laid fresh each frame and each dye apart
  let seed = vec2<f32>(fr * 17.31 + f32(d) * 3.7, fr * 9.13 - f32(d) * 5.1);
  let drops = noise2((px + seed * 37.0) / (3.2 * k)) * 0.5 + noise2((px - seed * 23.0) / (1.3 * k)) * 0.3 + hash2(floor(px / k) + seed) * 0.2;
  // the atomizer's unevenness across a stencil, and from one stencil to the next
  let even = noise2((px + seed * 91.0) / (60.0 * k)) * 0.5 + id * 0.5;
  let dens = clamp(density(d) + (even - 0.5) * 0.12, 0.0, 1.0);
  let cov = smoothstep(1.0 - dens - 0.12, 1.0 - dens + 0.12, drops);
  let dye = lin3(u.pal[d].rgb);
  var col = mix(lamp, dye * lamp, cov);
  // pooled spray: darker where droplets ran together
  let pool = smoothstep(0.62, 0.95, noise2((px + seed * 13.0) / (7.0 * k)));
  col = col * mix(1.0, mix(0.72, 0.88, f32(hot)), pool * cov);
  // the dye's tide line against the resist
  col = col * mix(1.0, 0.8, clamp(edge, 0.0, 1.0) * cov * f32(hot));
  // the atomizer's clouds: a mottle of heavier and lighter spray
  let cloud = noise2((px + seed * 53.0) / (18.0 * k));
  col = mix(col, col * mix(0.82, 1.12, cloud), cov);

  // the seam's bare base: bright between glowing stencils, a dark grey line between two crusts
  let s = clamp(seam, 0.0, 1.0);
  if (hot || other_hot) {
    col = mix(col, lamp * 0.85, s * 0.65);
  } else if (d != 11 && d != 12) {
    col = mix(col, lamp * 0.13, s * 0.55);
  } else {
    col = mix(col, col * 1.25, s * 0.4);
  }

  // flaking: now and then the paint lifts off a small stencil and the base shows
  let fl = noise2(px / (4.0 * k) + vec2<f32>(fr * 13.7, fr * 7.3));
  if (hot && fl > 0.91) {
    col = mix(col, lamp * 0.9, smoothstep(0.91, 0.96, fl) * 0.75);
  }

  // the grease's smear where steam is: Vaseline scraped across the frame, milky and streaked
  let st = textureSampleLevel(steam, lin, i.uv, 0.0).r;
  let ang = vec2<f32>(0.94, -0.34);
  let along = dot(px, ang);
  let across = dot(px, vec2<f32>(-ang.y, ang.x));
  let streak = noise2(vec2<f32>((along + fr * 3.0 * k) / (90.0 * k), across / (3.0 * k)));
  // the grease was laid by finger in wisps, not as a cloud: it breaks up, and drifts with the wind
  // (the wind's 24 points a second is a point a frame, three of `k`'s pixels: the wisps ride it)
  let wisp = noise2(px / (38.0 * k) + vec2<f32>(fr * 0.079, fr * -0.013)) * 0.65 + noise2(px / (13.0 * k) + vec2<f32>(fr * 0.23, fr * -0.04)) * 0.35;
  let smear = clamp(st * (0.15 + 0.7 * streak) * smoothstep(0.35, 0.8, wisp + st * 0.2) * 1.7, 0.0, 0.66);
  col = mix(col, lamp * mix(0.62, 0.86, streak), smear);

  // the projection: the lamp's hot centre, its flicker, the grain, and dust on the print
  let cv = (i.uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, u.size.y / u.size.x * 0.55);
  col = col * (1.04 - dot(cv, cv) * 0.55) * u.flicker;
  let grain = hash2(floor(px / (1.3 * k)) + vec2<f32>(fr * 3.1, fr * 1.7)) - 0.5;
  col = col * (1.0 + grain * 0.07);
  let cell = floor(px / (90.0 * k));
  let h = hash2(cell + vec2<f32>(fr * 0.71, fr * 1.33));
  if (h > 0.985 * (1.0 + 0.01 * u.calm)) {
    let ctr = (cell + vec2<f32>(hash2(cell + fr), hash2(cell - fr))) * 90.0 * k;
    let dd = length(px - ctr) / k;
    col = col * mix(0.15, 1.0, smoothstep(0.6, 2.2, dd));
  }
  return vec4<f32>(sqrt(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}
