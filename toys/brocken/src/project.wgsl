// The Fantasmagorie, as the audience sees it: a black hall, a percale screen made "slightly diaphanous"
// with starch and gum arabic, and behind it the lanterns, each a quinquet (an Argand lamp) through a
// condenser, a painted glass and a lens (Robertson, Mémoires I pp. 325-330). Every pixel is the sum of
// the lanterns' light where it lands: the scene lantern's two sliding glasses (the sky and far hills,
// the summit's granite), the walker's lever slide, and in the smoke (the cloud) the fantascope on its
// runners throwing the sunlit field with the walker's silhouette painted black, its image laid at
// every depth of the smoke (each depth a different size, as a beam diverges), and the glory lantern.
// Lens focus is a slide's mip level. The constants R_* (the atlas's regions) are put in by lantern.rs.

struct U {
  screen: vec4<f32>,   // width px, height px, px a point, time
  view: vec4<f32>,     // px a degree, horizon y px, sky pan (degrees), walker x (m)
  rock: vec4<f32>,     // px a metre at the rocks, rock glass top (fraction), smoke top (fraction), sky level
  tint: vec4<f32>,     // the sun's light (rgb), the scene's lamp level
  lamps: vec4<f32>,    // each lantern's flicker: scene, walker, fantascope, glory
  walker: vec4<f32>,   // feet x px, feet y px, height px, lod
  pose: vec4<f32>,     // arm left, arm right, leg left, leg right (radians)
  spectre: vec4<f32>,  // eye x px, eye y px, walker height px at the cloud's edge, depth ratio
  spectre2: vec4<f32>, // blur px, light, field radius (walker heights), mist gain
  glory: vec4<f32>,    // px a degree times the glory lantern's scale, blur px, gain, waver px
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var smoke: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const ATLAS: vec2<f32> = vec2<f32>(ATLAS_W, ATLAS_H);

// A slide's glass at uv (0..1 across its region); outside the glass, the lantern's black.
fn glass(r: vec4<f32>, uv: vec2<f32>, lod: f32) -> vec4<f32> {
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) { return vec4<f32>(0.0); }
  let m = exp2(lod) * 0.5 / ATLAS;
  let lo = r.xy + m;
  let hi = r.xy + r.zw - m;
  return textureSampleLevel(atlas, samp, clamp(r.xy + uv * r.zw, lo, hi), lod);
}

fn rot(v: vec2<f32>, a: f32) -> vec2<f32> {
  let c = cos(a); let s = sin(a);
  return vec2<f32>(c * v.x + s * v.y, -s * v.x + c * v.y);
}

// The lever slide at q (walker heights, feet at 0, y up): legs, body, arms, back to front; rgb is what
// it lets through (premultiplied by its picture), a the picture's mass.
fn walker(q: vec2<f32>, lod: f32) -> vec4<f32> {
  if (q.x < -1.1 || q.x > 1.1 || q.y < -0.1 || q.y > 2.0) { return vec4<f32>(0.0); }
  var c = vec4<f32>(0.0);
  for (var i = 0; i < 2; i++) {
    if (q.y > HIP_Y + 0.06 || abs(q.x) > 0.6) { break; }
    let side = select(-1.0, 1.0, i == 1);
    let hip = vec2<f32>(HIP_X * side, HIP_Y);
    let l = rot(q - hip, u.pose[2 + i]);
    let uv = vec2<f32>((l.x * side / 0.125 + 1.0) * 0.5, (LEG_Y0 - l.y) / (LEG_Y0 - LEG_Y1));
    let g = glass(R_LEG, uv, lod);
    c = c * (1.0 - g.a) + g;
  }
  if (abs(q.x) < 0.25 && q.y < 1.0) {
    let b = glass(R_BODY, vec2<f32>((q.x / 0.25 + 1.0) * 0.5, 1.0 - q.y), lod);
    c = c * (1.0 - b.a) + b;
  }
  for (var i = 0; i < 2; i++) {
    let side = select(-1.0, 1.0, i == 1);
    let sh = vec2<f32>(SHOULDER_X * side, SHOULDER_Y);
    if (dot(q - sh, q - sh) > 1.0) { continue; }
    let l = rot(q - sh, u.pose[i]);
    if (abs(l.x) > 0.125) { continue; }
    let half = vec2<f32>(((l.x * side) / 0.125 + 1.0) * 0.25 + 0.5 * f32(i), (ARM_Y0 - l.y) / (ARM_Y0 - ARM_Y1));
    let g = glass(R_ARM, half, lod);
    c = c * (1.0 - g.a) + g;
  }
  return c;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn fbm2(p: vec2<f32>) -> f32 {
  // three octaves, each turned, so no lattice shows
  let m = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
  var q = p; var a = 0.5; var s = 0.0;
  for (var k = 0; k < 3; k++) { s += a * noise2(q); q = m * q * 2.03 + vec2<f32>(3.1, 1.7); a *= 0.5; }
  return s / 0.875;
}
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

// The smoke's density at a screen point (px).
fn smoke_at(px: vec2<f32>) -> f32 {
  let fy = (px.y / u.screen.y - u.rock.z) / (1.0 - u.rock.z);
  if (fy < 0.0) { return 0.0; }
  return textureSampleLevel(smoke, samp, vec2<f32>(px.x / u.screen.x, fy), 0.0).r;
}

// A lamp through its condenser: brightest at the beam's middle, falling off to its edge.
fn beam(px: vec2<f32>, c: vec2<f32>, r: f32) -> f32 {
  let d = length(px - c) / r;
  return clamp(1.0 - 0.35 * d * d, 0.0, 1.0);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.screen.xy;
  let pt = u.screen.z;
  let cx = u.screen.x * 0.5;
  let t = u.screen.w;
  let ppd = u.view.x;

  // the scene lantern: the sky glass (azimuth, elevation) and the rock glass (metres, screen fraction)
  let az = (px.x - cx) / ppd + u.view.z;
  let el = (u.view.y - px.y) / ppd;
  let sky = glass(R_SKY, vec2<f32>((az / SKY_AZ + 1.0) * 0.5, (1.0 - el / SKY_EL) * 0.5), 0.0);
  let xm = (px.x - cx) / u.rock.x + u.view.w;
  let fy = px.y / u.screen.y;
  let rock = glass(R_ROCK, vec2<f32>((xm / ROCK_M + 1.0) * 0.5, (fy - u.rock.y) / (1.0 - u.rock.y)), 0.4);
  let lamp0 = u.lamps.x * beam(px, vec2<f32>(cx, u.screen.y * 0.45), u.screen.y * 0.75);
  let mat = glass(R_MAT, px / u.screen.xy, 1.0).rgb;
  var col = sky.rgb * u.rock.w * vec3<f32>(0.75, 0.8, 1.0) * lamp0 * mat;
  col += rock.rgb * u.tint.rgb * u.tint.w * lamp0 * 0.9 * mat;

  // the walker's lever slide
  let wq = vec2<f32>((px.x - u.walker.x) / u.walker.z, (u.walker.y - px.y) / u.walker.z);
  let w = walker(wq, u.walker.w);

  // the smoke, wavering: the lanterns' images ride its eddies
  let d0 = smoke_at(px);
  let wob = vec2<f32>(noise2(px / (40.0 * pt) + vec2<f32>(t * 0.21, 0.0)), noise2(px / (40.0 * pt) + vec2<f32>(5.0, t * 0.17))) - 0.5;
  let pw = px + wob * u.glory.w * min(d0, 1.0);
  // the smoke's billows: finer than its grid, drifting with the wind; their upper sides catch more
  let bq = px / (110.0 * pt) + vec2<f32>(t * 0.03, -t * 0.008);
  let warp = vec2<f32>(fbm2(bq * 0.7 + 11.0), fbm2(bq * 0.7 + 23.0)) - 0.5;
  let billow = fbm2(bq + warp * 1.4);
  let ew = (vec2<f32>(fbm2(bq * 3.0 + 5.0), fbm2(bq * 3.0 + 9.0)) - 0.5) * 24.0 * pt;
  let dens = smoke_at(pw + ew) * (0.35 + 1.3 * billow);
  let above = smoke_at(pw - vec2<f32>(0.0, 14.0 * pt)) * (0.55 + 0.9 * fbm2(bq + warp * 1.4 - vec2<f32>(0.0, 0.25)));
  let tops = clamp((dens - above) * 2.5, -0.4, 1.0);
  let catch_light = (1.0 - exp(-max(dens - 0.02, 0.0) * u.spectre2.w)) * (0.85 + 0.35 * tops);
  // thin smoke scatters blue, thick smoke white
  let smoke_col = mix(vec3<f32>(0.62, 0.7, 0.95), vec3<f32>(1.0), clamp(dens * 1.2, 0.0, 1.0));

  // the fantascope: its field with the walker's shadow, laid at every depth of the cloud
  var dark = 0.0;
  var wsum = 0.0;
  let unit = u.spectre.z;
  let blod = clamp(log2(max(u.spectre2.x, 1.0) * 512.0 / max(unit, 1.0)), 0.0, 2.5);
  // depths through the cloud, each a little softer than the last (the shadow's tunnel); each pixel
  // takes its own depths, a little shuffled, so the layers run together as the smoke's grain
  let jit = fract(hash2(floor(px)) * 0.6 + noise2(px / (4.0 * pt) + vec2<f32>(t * 0.4, 0.0)) * 0.7);
  let q_near = vec2<f32>((pw.x - u.spectre.x) / unit, EYE_Y - (pw.y - u.spectre.y) / unit);
  let layers = select(0, 7, catch_light > 0.004 && abs(q_near.x) < 1.15 && q_near.y > -0.15 && q_near.y < 2.0);
  for (var k = 0; k < layers; k++) {
    let f = (f32(k) + jit) / 7.0;
    let s = mix(1.0, u.spectre.w, f);
    let wk = exp(-f * DEPTH_OVER_VIS * 2.5);
    let q = vec2<f32>((pw.x - u.spectre.x) / (unit * s), EYE_Y - (pw.y - u.spectre.y) / (unit * s));
    dark += walker(q, blod + f * 1.5).a * wk;
    wsum += wk;
  }
  dark = dark / max(wsum, 1e-3);
  let fq = vec2<f32>(pw.x - u.spectre.x, pw.y - u.spectre.y) / (unit * u.spectre2.z);
  let flod = max(log2(max(u.spectre2.x, 1.0) * 256.0 / max(unit * u.spectre2.z, 1.0)), 0.0);
  let field = glass(R_FIELD, fq * 0.5 + 0.5, flod);
  let lamp2 = u.lamps.z * u.spectre2.y;
  var mist = field.rgb * u.tint.rgb * lamp2 * (1.0 - 0.95 * min(dark * 1.4, 1.0));

  // the glory lantern: rings at the eye's shadow, their size the droplets'
  let gq = (pw - u.spectre.xy) / (u.glory.x * GLORY_DEG);
  let glod = max(log2(max(u.glory.y, 1.0) * 256.0 / max(u.glory.x * GLORY_DEG, 1.0)), 0.0);
  let gl = glass(R_GLORY, gq * 0.5 + 0.5, glod);
  // thrown into the same smoke as the field and no wider than its beam: the glory is the cloud's own
  // light, sent back brighter round the antisolar point
  let beam_in = clamp(dot(field.rgb, vec3<f32>(0.4)), 0.0, 1.0);
  mist += gl.rgb * beam_in * u.tint.rgb * u.lamps.w * u.glory.z * (1.0 - 0.9 * min(dark * 1.4, 1.0));

  col += mist * smoke_col * catch_light * (1.0 - rock.a);
  // the walker stands in front of everything; the lever slide's black hides what is behind its figure
  col = col * (1.0 - w.a * 0.92) + w.rgb * u.tint.rgb * u.tint.w * u.lamps.y * 0.85;

  // the percale's weave, and its glow where light is strong
  let weave = 1.0 + 0.035 * sin(px.x * 2.1 / pt) * sin(px.y * 2.1 / pt);
  col = col * weave;
  let g = pow(max(col, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
  return vec4<f32>(g, 1.0);
}
