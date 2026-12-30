// The press: the nine carved blocks (carve.wgsl) printed one after another onto a dampened sheet of
// washi, as an Osaka printer pulled a deluxe chūban. What comes from the process, not a filter:
//   registration: each block is laid on the paper by its kentō (the corner and side notches), never
//     quite exactly, so each prints a little off the key block's lines (u.reg; new at every impression)
//   the baren: ink is rubbed through from the back in circles, so flat colour lies a little unevenly
//   the baren's tooth: where it pressed lightly the paper stays bare in specks; a water colour pools a
//     hair darker at the edge of its block
//   the pigments: water colours that sink into the paper, so each laid over another darkens it
//   bokashi: the printer wipes the ground's ink off the block toward the middle before each pull, so it
//     is dark at both players' edges and fades toward the board (carved into the cuts: `Cut::fade`)
//   furikake: glue printed through the brass block, brass dust sifted onto it, pressed, the rest brushed
//     off: grains of tarnished brass, each catching the light its own way
//   karazuri: last, the emboss block printed with no ink at all, by pressure: the board's lacquered
//     lines are raised
// u.misc.z turns every grain's glint a little (the sheet tilted to the light); held still for Reduce Motion.

struct U {
  size: vec2<f32>,
  ppp: f32,
  seed: f32,
  // x, y: unused, z: the sheet's tilt to the light, w: unused
  misc: vec4<f32>,
  // the nine blocks' registration offsets, pixels, two to a vec4
  reg: array<vec4<f32>, 5>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var t0: texture_2d<f32>;
@group(0) @binding(2) var t1: texture_2d<f32>;
@group(0) @binding(3) var t2: texture_2d<f32>;
@group(0) @binding(4) var s: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

// a hash without trigonometry (cheap to build and to run)
fn hash(p: vec2<f32>) -> f32 {
  var q = fract(vec3(p.x, p.y, p.x) * 0.1031);
  q = q + dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

fn reg(b: i32) -> vec2<f32> {
  let v = u.reg[b / 2];
  return select(v.xy, v.zw, (b & 1) == 1);
}

// one block's ink density at this pixel: the block sampled where its kentō put it (one function per
// texture, so each call is a single sample and the shader stays small to compile)
fn at(px: vec2<f32>, b: i32) -> vec2<f32> {
  return (px - reg(b)) / u.size;
}
fn k0(px: vec2<f32>, b: i32) -> f32 {
  return clamp(textureSampleLevel(t0, s, at(px, b), 0.0)[b], 0.0, 1.0);
}
fn k1(px: vec2<f32>, b: i32) -> f32 {
  return clamp(textureSampleLevel(t1, s, at(px, b), 0.0)[b - 3], 0.0, 1.0);
}
fn k2(px: vec2<f32>, b: i32) -> f32 {
  return clamp(textureSampleLevel(t2, s, at(px, b), 0.0)[b - 6], 0.0, 1.0);
}

// the baren's tooth, found once for the pixel and shared by every block (each takes its own mix, so no two
// blocks rub alike): where the baren pressed lightly the paper's fibres stay bare in specks, fine as sand,
// and its slow circles leave the colour only a little more or less; no grain, no gradient
struct Rub { arcs: vec2<f32>, speck: vec2<f32> };

fn rub_at(p: vec2<f32>) -> Rub {
  let sd = u.seed * 0.37;
  var r: Rub;
  r.arcs = vec2(vnoise(p * 0.035 + vec2(sd, sd * 0.3)), vnoise(p * 0.08 + vec2(sd * 2.0, 1.0)));
  r.speck = vec2(vnoise(p * 1.7 + vec2(sd * 3.0, 7.0)), vnoise(p * 2.3 + vec2(11.0, sd)));
  return r;
}

// block b's ink d as the baren laid it (w, 0 to 1, the block's share of each field): a flat colour, the
// paper bare in a few specks where the baren skipped
fn rubbed(d: f32, r: Rub, w: f32) -> f32 {
  let arcs = mix(r.arcs.x, r.arcs.y, w);
  let speck = mix(r.speck.x, r.speck.y, w);
  return clamp(d * (0.975 + 0.025 * arcs) * (1.0 - 0.16 * smoothstep(0.74, 0.93, speck)), 0.0, 1.0);
}

// a wiped ground (bokashi): the baren's unevenness only
fn wiped(d: f32, r: Rub, w: f32) -> f32 {
  return clamp(d * (0.95 + 0.06 * mix(r.arcs.x, r.arcs.y, w)), 0.0, 1.0);
}

// where a flat colour stops the water colour pools as the paper drinks it: a darker hair inside the
// block's edge (how much more than its neighbours a pixel holds)
fn pool1(px: vec2<f32>, b: i32, e: f32) -> f32 {
  let d = k1(px, b);
  let n = k1(px + vec2(e, 0.0), b) + k1(px - vec2(e, 0.0), b) + k1(px + vec2(0.0, e), b) + k1(px - vec2(0.0, e), b);
  return clamp((d - n * 0.25) * 2.5, 0.0, 1.0);
}
fn pool2(px: vec2<f32>, b: i32, e: f32) -> f32 {
  let d = k2(px, b);
  let n = k2(px + vec2(e, 0.0), b) + k2(px - vec2(e, 0.0), b) + k2(px + vec2(0.0, e), b) + k2(px - vec2(0.0, e), b);
  return clamp((d - n * 0.25) * 2.5, 0.0, 1.0);
}

// a pigment laid over what is there: water colour, so it darkens what it covers
fn lay(c: vec3<f32>, pig: vec3<f32>, d: f32) -> vec3<f32> {
  return c * mix(vec3(1.0), pig, d);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let ppp = max(u.ppp, 1.0);
  let p = px / ppp;

  // the sheet: kōzo washi, warm, its long fibres catching the light
  let f1 = vnoise(vec2(p.x * 0.08 + p.y * 0.9, p.y * 0.08 - p.x * 0.2) * 1.3);
  let f2 = vnoise(vec2(p.x * 0.85 - p.y * 0.3, p.y * 0.07 + p.x * 0.05) * 1.1 + vec2(9.0));
  let fibre = smoothstep(0.7, 0.95, f1) * 0.5 + smoothstep(0.72, 0.96, f2) * 0.5;
  var c = vec3(0.935, 0.895, 0.81) * (0.985 + 0.03 * vnoise(p * 0.3)) + vec3(0.025) * fibre;

  let r = rub_at(p);
  // the ground's indigo, wiped on the block as a bokashi (the cuts carry the wipe)
  c = lay(c, vec3(0.15, 0.20, 0.38), wiped(k1(px, 5), r, 0.1));
  // the board's yellow, the stands' dark wood, the boxwood, each pooling a little at its edge
  let e = 1.1 * ppp;
  let kaya = vec3(0.95, 0.74, 0.36);
  c = lay(c, kaya, rubbed(k1(px, 3), r, 0.9) * 0.95);
  c = lay(c, kaya, pool1(px, 3, e) * 0.35);
  let shitan = vec3(0.42, 0.20, 0.12);
  c = lay(c, shitan, rubbed(k2(px, 8), r, 0.35) * 0.92);
  c = lay(c, shitan, pool2(px, 8, e) * 0.3);
  let tsuge = vec3(0.99, 0.89, 0.64);
  c = lay(c, tsuge, rubbed(k1(px, 4), r, 0.65) * 0.85);
  c = lay(c, vec3(0.93, 0.78, 0.5), pool1(px, 4, e) * 0.5);
  // vermilion, pale ink, then the key block
  c = lay(c, vec3(0.83, 0.20, 0.11), rubbed(k0(px, 2), r, 0.8) * 0.95);
  c = lay(c, vec3(0.50, 0.48, 0.50), rubbed(k0(px, 1), r, 0.2) * 0.8);
  c = lay(c, vec3(0.07, 0.06, 0.07), rubbed(k0(px, 0), r, 0.5) * 0.97);

  // furikake: brass dust on the glue, each grain its own tilt
  let glue = k2(px, 6);
  let gq = floor(p * 1.7);
  let grain_tilt = hash(gq + vec2(u.seed * 0.01, 3.0));
  let shine = 0.5 + 0.5 * sin(grain_tilt * 6.283 + u.misc.z);
  let dust = smoothstep(0.3, 0.8, glue * (0.55 + 0.6 * hash(gq))) * glue;
  let brass = mix(vec3(0.33, 0.25, 0.12), vec3(0.78, 0.62, 0.33), shine * shine);
  c = mix(c, brass, dust * 0.9);

  // karazuri: the emboss block's height, lit from the upper left
  let em = 1.5 * ppp;
  let hx = k2(px + vec2(em, 0.0), 7) - k2(px - vec2(em, 0.0), 7);
  let hy = k2(px + vec2(0.0, em), 7) - k2(px - vec2(0.0, em), 7);
  let lit = clamp(-(hx + hy) * 0.7, -0.6, 0.6);
  c = c * (1.0 + 0.16 * lit) + vec3(0.04 * max(lit, 0.0));

  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
