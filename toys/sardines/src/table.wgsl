// The glass table, the camera and the print (table.rs). Three passes:
//   paper: the light coming up through the glass and the layers of thin paper laid on it (the backgrounds),
//          as the camera above would expose it: a transmittance, 0 to 1, into the exposure;
//   card:  the cut-out pieces on the glass, multiplying that light by what each lets through (black card
//          none; a hole cut in it all);
//   print: the exposure as the tinted and toned release print shows it on the screen.

struct U {
  screen: vec4<f32>,   // width, height (px), px a point, the exposure's time (s)
  view: vec4<f32>,     // the screen x of the world's 0, the surface's y (px), px a metre, the exposure's number
  look: vec4<f32>,     // the lamp's flicker this exposure, the sand's drift, the sky's top (px), unused
  tint: vec4<f32>,     // the dye in the print's base (rgb)
  tone: vec4<f32>,     // the toner's density in each channel: how much darker a channel goes as silver
  uv: array<vec4<f32>, 16>,
  bx: array<vec4<f32>, 16>,
};
@group(0) @binding(0) var<uniform> u: U;

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

// ---- paper -------------------------------------------------------------------------------------------------

// A cut edge in a sheet of paper: a long gentle line with the scissors' small wander, moving as the sheet is
// slid a little between exposures (m).
fn edge(x: f32, depth: f32, seed: f32, t: f32, drift: f32) -> f32 {
  return depth + 0.55 * sin(x * 0.21 + seed * 3.1 + t * drift) + 0.28 * sin(x * 0.53 + seed * 7.3 - t * drift * 1.3)
       + 0.06 * sin(x * 2.9 + seed * 11.0);
}

// The sea's surface: Bartosch's waves, pieces of tissue laid one over another and moved frame by frame. Each
// piece covers the water up to its own crest line; where they overlap, less light comes through.
fn crest(x: f32, j: f32, t: f32) -> f32 {
  let k = 0.55 + 0.23 * j;
  let ph = x * k - t * (0.9 + 0.35 * j) + j * 2.1;
  // a trochoid-ish crest: sharper tops, wider troughs
  let s = sin(ph);
  return 0.32 * (s + 0.25 * s * s * sign(s)) + 0.10 * sin(x * 1.7 + t * 0.6 + j * 5.0) - 0.05 * j;
}

fn surface(x: f32, t: f32) -> f32 {
  return max(max(crest(x, 0.0, t), crest(x, 1.0, t)), crest(x, 2.0, t));
}

// Where a strip has been cut out of a sheet to let more light down (the light from above the water).
fn rays(w: vec2<f32>, t: f32, layer: f32) -> f32 {
  let slant = w.x - w.y * 0.22;
  var cut = 0.0;
  for (var k = 0; k < 5; k = k + 1) {
    let fk = f32(k);
    let x0 = -9.0 + fk * 4.3 + 0.8 * sin(t * 0.13 + fk * 2.0 + layer);
    let wid = 0.35 + 0.30 * fract(fk * 0.618 + layer * 0.3);
    cut = max(cut, 1.0 - smoothstep(wid * 0.85, wid, abs(slant - x0)));
  }
  return cut;
}

// The reef along the bottom: rocks cut from black card, the picture's floor (drawn, not sounded: SOURCES.md; its
// highest rock is shoal.rs's FLOOR, 14 m down).
fn reef(x: f32) -> f32 {
  return -16.0 + 0.9 * sin(x * 0.31 + 0.7) + 0.55 * sin(x * 0.83 + 2.0) + 0.3 * abs(sin(x * 1.9 + 0.4))
       + 0.1 * abs(sin(x * 5.3 + 1.0));
}

// Weed standing up from the rocks, snipped from the same card a stalk at a time, its blades along it, swaying
// as it was moved a little between exposures.
fn weed(w: vec2<f32>, t: f32, fine: f32) -> f32 {
  let cw = 0.9;
  let c0 = floor(w.x / cw);
  var m = 0.0;
  for (var k = -2; k <= 2; k = k + 1) {
    let c = c0 + f32(k);
    let h = hash2(vec2<f32>(c, 3.7));
    if (h < 0.35) { continue; }
    let x0 = (c + 0.2 + 0.6 * fract(h * 7.13)) * cw;
    let tall = 0.6 + 1.9 * fract(h * 3.31);
    let yy = w.y - (reef(x0) - 0.25);
    if (yy < 0.0 || yy > tall) { continue; }
    let f = yy / tall;
    let sway = (0.25 * sin(t * 0.7 + h * 20.0) * f * f + 0.2 * sin(f * 3.0 + h * 9.0) * f) * tall * 0.6;
    let blade = 0.07 * max(0.0, sin(f * 17.0 + h * 5.0)) * (1.0 - f);
    let half = 0.035 * (1.0 - 0.6 * f) + blade;
    m = max(m, smoothstep(fine, -fine, abs(w.x - x0 - sway) - half));
  }
  return m;
}

@fragment fn fs_paper(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.screen.xy;
  let w = vec2<f32>((px.x - u.view.x) / u.view.z, (u.view.y - px.y) / u.view.z);
  let t = u.screen.w;
  let fine = 1.0 / u.view.z;   // a pixel, in metres, for the scissors' edge
  // the lamp under the glass: a broad pool, brightest a little below the surface
  let q = (i.uv - vec2(0.5, 0.33)) * vec2(1.1, 1.0);
  let lamp = 1.0 - 0.55 * dot(q, q);
  var layers = 0.0;
  let s = surface(w.x, t);
  var card = 0.0;
  if (w.y > s) {
    // the sky: bare glass, the lamp's glow through it
    let sky = w.y - s;
    // far off, the Wild Coast: steep headlands with the sea between, cut from grey paper with a fringe of bush
    // along the ridge snipped tuft by tuft, and a nearer, darker one; slid only a little as the camera follows
    let fx = w.x * 0.15 + (px.x - u.screen.x * 0.5) / u.view.z * 0.2;
    let head = sin(fx * 0.75 + 0.9);
    let tuft = 0.07 * abs(sin(w.x * 6.3)) + 0.04 * abs(sin(w.x * 15.1 + 1.0));
    let hill = (1.15 + 0.25 * sin(fx * 2.1) + 0.08 * sin(fx * 7.1)) * smoothstep(0.1, 0.4, head) - 0.05;
    layers = layers + 1.6 * smoothstep(-fine, fine, hill + tuft * step(0.05, hill) - sky);
    let near = sin(fx * 1.3 - 2.2);
    let hill2 = 0.55 * smoothstep(0.3, 0.6, near) + 0.05 * sin(w.x * 2.3) - 0.05;
    layers = layers + 2.4 * smoothstep(-fine, fine, hill2 + tuft * 0.7 * step(0.05, hill2) - sky);
  } else {
    // the water: Bartosch's tissue waves at the top, each piece its own crest
    for (var j = 0; j < 3; j = j + 1) {
      let c = crest(w.x, f32(j), t);
      let bottom = c - 0.9 - 0.25 * f32(j) - 0.25 * sin(w.x * 0.8 + f32(j) * 1.7 + t * 0.4);
      layers = layers + 0.45 * smoothstep(-fine, fine, c - w.y) * smoothstep(-fine, fine, w.y - bottom);
    }
    // and Turck's layers of paper below, one more sheet at each depth, each cut along its own edge, the
    // upper ones with strips cut out where the light comes down
    let depths = array<f32, 4>(2.5, 8.0, 13.5, 19.0);
    for (var k = 0; k < 4; k = k + 1) {
      let fk = f32(k);
      let under = smoothstep(-fine, fine, -w.y - edge(w.x, depths[k], fk + 1.0, t, 0.05));
      var keep = 1.0;
      if (k < 2) { keep = 1.0 - rays(w, t, fk) * 0.25; }
      layers = layers + under * keep * 0.9;
    }
  }
  // the waterline: a strip of black card along the surface, scallops cut hanging from it
  let strip = smoothstep(fine, -fine, abs(w.y - s + 0.03) - 0.035);
  let xk = (floor(w.x / 0.42) + 0.5) * 0.42;
  let sc = smoothstep(fine, -fine, length(vec2<f32>(w.x - xk, (w.y - (surface(xk, t) - 0.07)) * 1.3)) - 0.075);
  card = max(strip, sc);
  if (w.y < -11.0) {
    card = max(card, max(smoothstep(-fine, fine, reef(w.x) - w.y), weed(w, t, fine)));
  }
  var light = lamp * pow(0.78, layers) * (1.0 - card);
  // the paper's own fibres, and in the deep, Ruttmann's sand on the glass, drifting
  let fibre = noise2(px * 0.02 + vec2(3.0, 7.0)) * 0.6 + noise2(px * 0.07) * 0.4;
  light = light * (0.95 + 0.07 * fibre);
  let deep = clamp(-w.y / 25.0, 0.0, 1.0);
  let sand = noise2(px * 0.45 + vec2(u.look.y, 0.0)) * noise2(px * 0.11 - vec2(0.0, u.look.y * 0.3));
  light = light * (1.0 - 0.22 * deep * sand);
  return vec4<f32>(light, light, light, 1.0);
}

// ---- card --------------------------------------------------------------------------------------------------

@group(1) @binding(0) var sheet: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct CI {
  @location(0) at: vec2<f32>,
  @location(1) ax: vec2<f32>,
  @location(2) ay: vec2<f32>,
  @location(3) stop: f32,
  @location(4) piece: f32,
};
struct CO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) stop: f32 };

@vertex fn vs_card(@builtin(vertex_index) vi: u32, c: CI) -> CO {
  let corner = array<vec2<f32>, 6>(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[vi];
  let id = u32(c.piece + 0.5);
  let b = u.bx[id];
  let r = u.uv[id];
  let local = mix(b.xy, b.zw, corner);
  let px = c.at + c.ax * local.x + c.ay * local.y;
  var o: CO;
  o.pos = vec4<f32>(px.x / u.screen.x * 2.0 - 1.0, 1.0 - px.y / u.screen.y * 2.0, 0.0, 1.0);
  o.uv = vec2<f32>(mix(r.x, r.z, corner.x), mix(r.w, r.y, corner.y));
  o.stop = c.stop;
  return o;
}

// The colour channels take each card's light away (what was there, times one less what it stops); the alpha
// keeps the tissue's: the least light left by any piece under the tissue, so they do not stack (figures.rs).
@fragment fn fs_card(i: CO) -> @location(0) vec4<f32> {
  let s = textureSample(sheet, samp, i.uv).r;
  let fw = fwidth(s) * 0.7 + 0.002;
  let c = smoothstep(0.5 - fw, 0.5 + fw, s);
  if (i.stop > 1.0) {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0 - c * (i.stop - 1.0));
  }
  let cover = c * i.stop;
  return vec4<f32>(cover, cover, cover, 1.0);
}

// ---- print -------------------------------------------------------------------------------------------------

@fragment fn fs_print(i: VO) -> @location(0) vec4<f32> {
  let e = textureSample(sheet, samp, i.uv);
  let l = e.r * e.a;
  // the stock's curve: a little toe in the shadows, the highlights kept
  var v = clamp(l * u.look.x, 0.0, 1.0);
  v = v * v * (1.6 - 0.6 * v);
  // the print's grain, new each exposure
  let px = i.uv * u.screen.xy;
  let g = hash2(floor(px / max(u.screen.z, 1.0)) + vec2(u.view.w * 0.37, u.view.w * 0.11)) - 0.5;
  v = clamp(v * (1.0 + 0.05 * g), 0.0, 1.0);
  // toning turns the silver (the dark) toward a colour; the tint dyes the whole base
  let toned = pow(vec3<f32>(max(v, 1e-4)), u.tone.rgb);
  return vec4<f32>(u.tint.rgb * toned, 1.0);
}
