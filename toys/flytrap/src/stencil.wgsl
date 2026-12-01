// The frame at full size: the positive (its focus, grain, flicker and the gate's weave), then each
// colour's stencil laid on it a little out of register and its dye washed through, then the print's dirt.
// Pathécolor's stencils were cut frame by frame by women tracing an enlarged projection with a pantograph's
// stylus, one stencil a colour, and the dyes brushed through by a velvet band: flat colour, sharp-edged,
// the edges wandering a little from frame to frame because every frame's stencil was a new cut.

struct U {
  size: vec4<f32>,
  cam: vec4<f32>,
  eye: vec4<f32>,
  right: vec4<f32>,
  up: vec4<f32>,
  fwd: vec4<f32>,
  film: vec4<f32>,
  reg: array<vec4<f32>, 3>,
  dens: vec4<f32>,
  dens2: vec4<f32>,
  misc: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(1) @binding(0) var print: texture_2d<f32>;
@group(1) @binding(1) var mask0: texture_2d<f32>;
@group(1) @binding(2) var mask1: texture_2d<f32>;
@group(1) @binding(3) var lin: sampler;

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn h21(p: vec2<f32>) -> f32 {
  var q = fract(p * vec2<f32>(123.34, 456.21));
  q = q + dot(q, q + 45.32);
  return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = h21(i);
  let b = h21(i + vec2<f32>(1.0, 0.0));
  let c = h21(i + vec2<f32>(0.0, 1.0));
  let d = h21(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

@fragment fn fs_blit(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  return textureLoad(print, vec2<i32>(fc.xy), 0);
}

// The dyes as they transmit: Pathé's palette was soft, an acid dye through a stencil, never saturated.
fn dye_color(k: i32) -> vec3<f32> {
  if (k == 0) { return vec3<f32>(0.93, 0.34, 0.38); } // carmine: the traps' insides
  if (k == 1) { return vec3<f32>(0.6, 0.82, 0.46); }  // green: leaves, grass, crowns
  if (k == 2) { return vec3<f32>(0.6, 0.76, 0.97); }  // blue: the sky
  if (k == 3) { return vec3<f32>(1.0, 0.87, 0.42); }  // yellow: the pitchers, the flowers' hearts
  if (k == 4) { return vec3<f32>(0.9, 0.6, 0.36); }   // amber: the insects, the probe's holder
  return vec3<f32>(1.0, 0.8, 0.22);                    // gold: the count
}

fn reg(k: i32) -> vec2<f32> {
  let v = u.reg[k / 2];
  if (k % 2 == 0) { return v.xy; }
  return v.zw;
}

fn dens(k: i32) -> f32 {
  if (k < 4) { return u.dens[k]; }
  return u.dens2[k - 4];
}

// A stencil's coverage at pixel `p`: the cut follows the half-size coverage, simplified (a soft sample
// thresholded), wandering a pixel or two as a hand traced it, this frame's cut.
fn stencil(k: i32, p: vec2<f32>, frame: f32) -> f32 {
  let ppp = u.misc.x;
  let seed = f32(k) * 17.3 + frame * 3.71;
  let wob = vec2<f32>(vnoise(p * 0.022 / ppp + vec2<f32>(seed, 0.0)), vnoise(p * 0.022 / ppp + vec2<f32>(0.0, seed + 5.0))) - 0.5;
  let q = p + reg(k) * ppp + wob * 2.6 * ppp;
  let uv = q / u.size.xy;
  // four samples half a texel apart: the stencil follows a smooth contour, not the half-size grid
  let e = 0.5 / u.size.zw;
  var c = 0.0;
  for (var i = 0; i < 4; i = i + 1) {
    let o = vec2<f32>(select(-e.x, e.x, (i & 1) == 1), select(-e.y, e.y, (i & 2) == 2));
    if (k < 4) {
      c = c + textureSampleLevel(mask0, lin, uv + o, 0.0)[k];
    } else {
      c = c + textureSampleLevel(mask1, lin, uv + o, 0.0)[k - 4];
    }
  }
  return smoothstep(0.42, 0.58, c * 0.25);
}

@fragment fn fs_comp(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let frame = u.film.x;
  let ppp = u.misc.x;
  // the gate weaves: the whole picture shifts a little, frame by frame
  let p = fc.xy + u.film.zw * ppp;
  let uv = p / u.size.xy;
  // the lens's shallow focus: a disc of samples as wide as the depth is out of focus
  let c0 = textureSampleLevel(print, lin, uv, 0.0);
  let focus = u.dens2.w / 100.0;
  let coc = clamp(abs(1.0 - focus / max(c0.g, 0.01)) * 20.0 * ppp, 0.0, 26.0 * ppp);
  var lum = c0.r;
  if (coc > 0.8) {
    var acc = c0.r;
    var wsum = 1.0;
    for (var i = 0; i < 12; i = i + 1) {
      let a = f32(i) * 2.39996 + frame * 0.0;
      let r = coc * sqrt((f32(i) + 0.5) / 12.0);
      let o = vec2<f32>(cos(a), sin(a)) * r;
      let s = textureSampleLevel(print, lin, (p + o) / u.size.xy, 0.0);
      // a sharper thing in front doesn't smear into the blur behind it
      let sc = clamp(abs(1.0 - focus / max(s.g, 0.01)) * 20.0 * ppp, 0.0, 26.0 * ppp);
      let w = clamp(sc - r + 1.0, 0.0, 1.0);
      acc = acc + s.r * w;
      wsum = wsum + w;
    }
    lum = acc / wsum;
  }
  // the exposure flickers frame to frame; the stock's toe and shoulder
  lum = lum * u.film.y;
  lum = clamp(lum, 0.0, 1.2);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.45);
  // grain, finer in the lights, coarser in the mid greys, new every frame
  let gp = floor(p / (1.3 * ppp));
  let grain = h21(gp + vec2<f32>(frame * 7.13, frame * 3.17)) - 0.5;
  lum = lum + grain * 0.11 * (1.0 - abs(2.0 * lum - 1.0) * 0.6);
  // the lens falls off at the corners
  let cv = (fc.xy / u.size.xy - 0.5) * vec2<f32>(1.0, 0.75);
  lum = lum * (1.0 - 0.55 * dot(cv, cv) * 1.6);
  // dust on the print: dark specks and the odd hair, a different few each frame
  let cell = floor(fc.xy / (48.0 * ppp));
  let hs = h21(cell + frame * 1.37);
  if (hs > 0.993) {
    let ctr = (cell + vec2<f32>(h21(cell + 3.1 + frame), h21(cell + 7.7 + frame))) * 48.0 * ppp;
    let r = (1.0 + 3.0 * h21(cell + frame * 0.3)) * ppp;
    let dd = length(fc.xy - ctr);
    lum = mix(lum, select(0.04, 0.98, h21(cell + 11.0) > 0.92), 1.0 - smoothstep(r * 0.6, r, dd));
  }
  // a scratch down the emulsion, lasting a few seconds, wandering
  let sx = u.size.x * (0.2 + 0.6 * vnoise(vec2<f32>(floor(frame / 90.0), 2.0))) + 4.0 * ppp * sin(frame * 0.3);
  // (now and then, and broken where the emulsion held; it cuts the dye too, so it is laid on last)
  let broken = smoothstep(0.35, 0.5, vnoise(vec2<f32>(fc.y / (70.0 * ppp), frame * 0.7)));
  let scr = (1.0 - smoothstep(0.3 * ppp, 0.9 * ppp, abs(fc.x - sx)))
    * step(0.7, vnoise(vec2<f32>(floor(frame / 90.0), 9.0))) * broken;
  // the print: silver in a slightly warm base
  var col = mix(vec3<f32>(0.05, 0.045, 0.04), vec3<f32>(0.97, 0.95, 0.9), clamp(lum, 0.0, 1.0));
  // the dyes, each through its own stencil, the velvet's streaks running down the film
  for (var k = 0; k < 6; k = k + 1) {
    let m = stencil(k, p, frame);
    if (m > 0.001) {
      let streak = 0.9 + 0.1 * vnoise(vec2<f32>(fc.x / (6.0 * ppp) + f32(k) * 9.0, frame * 0.05));
      let a = m * dens(k) * streak;
      col = col * mix(vec3<f32>(1.0), dye_color(k), a);
    }
  }
  col = mix(col, vec3<f32>(0.93, 0.92, 0.88), scr * 0.45);
  col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
  if (u.dens2.z > 0.5) {
    col = pow(col, vec3<f32>(2.2));
  }
  return vec4<f32>(col, 1.0);
}
