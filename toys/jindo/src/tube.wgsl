// The studio and the set (tube.rs). Three passes, as the Paik-Abe Video Synthesizer's signal went:
//
// fs_cameras: three black-and-white cameras on the road, each its own signal in one channel of the camera
//   texture: red is the camera on the sea and the sky, green the one on the sand and Modo, blue the one on the
//   people's torches (painted in after, tube.rs). Low resolution, as a surveillance camera of 1969 was.
// fs_synth: the synthesizer. The cameras' pictures are rescanned off the Wobbulator, a monitor whose yokes are
//   driven by audio oscillators, so the raster swings side to side and bunches top to bottom with the sound;
//   then the colouriser: each channel through its amplifier, which solarises it (the bright and the dark
//   swapped past a level the knob sets), and the positive and the solarised signal each given a hue; the
//   channels overlap into the mixed colours; and a camera looking back at the monitor feeds the picture in
//   again, a little larger and its hue turned. (Summed as its echoes, so a picture is the same however often it
//   is drawn; what moves trails as the vidicon cameras' own lag made it, painted in crowd.rs.)
// fs_set: the broadcast on a colour set at home, with a magnet held to its face (the reader's finger, as Paik
//   put a magnet on a set in 1965): the beam is deflected near the pole, so the scan lines bow and bunch toward it, and
//   the shadow mask's colours slip a little where the field is strongest. The set draws the picture as lines (the beam's
//   width growing with its brightness), its colour carried narrower than its brightness, as NTSC carried it.

struct U {
  size: vec2<f32>,     // the target (px)
  cam: vec2<f32>,      // the camera texture (px)
  right: vec4<f32>,    // the view's axes, and in .w: the picture's width over its height
  fwd: vec4<f32>,      // .w: the sea's level (m)
  up: vec4<f32>,       // .w: time (s, wrapped)
  yoke: vec4<f32>,     // horizontal yoke: amplitude (share of width), phase now (cycles), cycles a field; vertical amplitude
  yoke2: vec4<f32>,    // vertical yoke: phase now, cycles a field; the wind yoke's depth and phase
  magnet: vec4<f32>,   // the magnet on the set: where (px), strength 0..1, reach (px)
  knobs: vec4<f32>,    // the colouriser: the solarising level of the sea's, the sand's and the torches' amplifiers; hue drift (turns)
  fb: vec4<f32>,       // the feedback: each echo's share, its zoom, its hue turn (rad), reduce motion (1)
  out: vec4<f32>,      // the target is sRGB (1); lines on the set; horizon (share of the height); spare
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var ta: texture_2d<f32>;
@group(0) @binding(2) var tb: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

const TAU: f32 = 6.2831853;
const LENGTH: f32 = 2800.0;
const EYE: vec3<f32> = vec3<f32>(0.0, -120.0, 95.0);
const FOCAL: f32 = 0.9;

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

// The road (tide.rs): its centreline and its crest.
fn centre(y: f32) -> f32 { return 0.09 * y + 95.0 * sin(TAU * y / LENGTH); }
fn crest(y: f32) -> f32 {
  let uu = clamp(y / LENGTH, -0.03, 1.03);
  let span = select(0.6, 0.4, uu < 0.4);
  let k = (uu - 0.4) / span;
  return -1.52 + 2.6 * k * k * k * k;
}

// The ground (m): the ridge, the sea floor either side, the flats off each shore.
fn ground(p: vec2<f32>) -> f32 {
  let d = abs(p.x - centre(p.y));
  let on_road = step(-80.0, p.y) * step(p.y, LENGTH + 80.0);
  let ridge = mix(-9.0, crest(p.y) - 1.3 * smoothstep(14.0, 48.0, d) - 2.4 * smoothstep(48.0, 140.0, d), on_road);
  let bed = -4.2 + 0.6 * noise2(p * 0.004);
  // Hoedong's shore: a beach round the road's head, the sea close in either side of it
  let side = abs(p.x - 10.0);
  let shore = -30.0 - 0.006 * side * side + 50.0 * noise2(vec2(p.x * 0.01, 1.0));
  let hoedong = 2.6 - 6.8 * smoothstep(shore - 30.0, shore + 120.0, p.y) + 0.4 * (noise2(p * 0.02) - 0.5);
  // Modo's beach, round the road's far end only
  let mside = abs(p.x - centre(LENGTH) - 120.0);
  let mshore = LENGTH + 120.0 + 0.002 * mside * mside;
  let island = step(mside, 620.0) * step(p.y, mshore + 500.0);
  let modo = mix(-9.0, 2.2 - 6.4 * (1.0 - smoothstep(mshore - 200.0, mshore + 40.0, p.y)), island);
  let ripples = 0.04 * sin(p.y * 1.7 + 3.0 * noise2(p * 0.05));
  return max(max(bed, ridge), max(hoedong, modo)) + ripples;
}

// Modo's hills and the islands past it, as heights (m) seen against the sky.
fn modo_hill(x: f32) -> f32 {
  let c = centre(LENGTH) + 120.0;
  let s = (x - c) / 520.0;
  return 74.0 * max(0.0, 1.0 - s * s) * (0.8 + 0.25 * noise2(vec2(x * 0.012, 3.0))) - 4.0;
}

// The dawn sky's brightness along a ray (the glow low and to the left, toward the east).
fn sky(r: vec3<f32>) -> f32 {
  let e = max(r.z, -0.05);
  let az = atan2(r.x, r.y);
  let glow = exp(-e * 7.0) * (0.6 + 0.4 * smoothstep(0.5, -0.6, az));
  let cl = noise2(vec2(az * 9.0, e * 70.0 - u.up.w * 0.02)) * noise2(vec2(az * 3.0 + 1.7, e * 22.0));
  let clouds = smoothstep(0.25, 0.6, cl) * smoothstep(0.02, 0.08, e) * (0.5 - 0.35 * smoothstep(0.05, 0.3, e));
  return clamp(0.08 + 0.88 * glow - clouds * 0.45 + clouds * glow * 0.7, 0.0, 1.0);
}

fn ray(uv: vec2<f32>) -> vec3<f32> {
  let x = (uv.x - 0.5) * u.right.w / FOCAL;
  let y = (0.5 - uv.y) / FOCAL;
  return normalize(u.fwd.xyz + x * u.right.xyz + y * u.up.xyz);
}

// The three cameras' signals at a share of the picture: red the sea and sky, green the sand and Modo.
@fragment fn fs_cameras(i: VO) -> @location(0) vec4<f32> {
  let r = ray(i.uv);
  let level = u.fwd.w;
  let t = u.up.w;
  var sea = 0.0;
  var sand = 0.0;
  // Modo, as a wall of hills a little past its beach
  let wall_y = LENGTH + 260.0;
  let tw = (wall_y - EYE.y) / max(r.y, 1e-4);
  let pw = EYE + r * tw;
  let hill = modo_hill(pw.x);
  let far_y = 7000.0;
  let tf = (far_y - EYE.y) / max(r.y, 1e-4);
  let pf = EYE + r * tf;
  let far_hill = 260.0 * smoothstep(0.45, 1.0, noise2(vec2(pf.x * 0.0009, 7.0))) * (0.85 + 0.15 * noise2(vec2(pf.x * 0.01, 2.0))) - 30.0;
  if (r.z > -0.0002) {
    sea = sky(r);
    if (pf.z < far_hill) {
      sea = sea * 0.62;
      sand = 0.04;
    }
    if (pw.z < hill) {
      sand = 0.2 + 0.16 * noise2(pw.xz * vec2(0.08, 0.3));
      sea = mix(sea, sky(vec3(r.x, r.y, 0.01)), 0.3) * 0.5;
    }
    return vec4(sea, sand, 0.0, 1.0);
  }
  // down to the ground or the sea: the plane at the sea's level, then three steps onto the relief
  var tt = (level - EYE.z) / r.z;
  var p = EYE + r * tt;
  for (var k = 0; k < 3; k = k + 1) {
    let z = max(ground(p.xy), level);
    tt = (z - EYE.z) / r.z;
    p = EYE + r * tt;
  }
  if (p.y > wall_y && pw.z < hill) {
    // past Modo's beach: its hills
    sand = 0.2 + 0.16 * noise2(pw.xz * vec2(0.08, 0.3));
    sea = 0.08;
    return vec4(sea, sand, 0.0, 1.0);
  }
  let g = ground(p.xy);
  let depth = level - g;
  let mirror = vec3(r.x, r.y, -r.z);
  let fres = 0.25 + 0.65 * pow(1.0 - min(-r.z * 4.0, 1.0), 3.0);
  if (depth > 0.0) {
    // the sea: the sky in it, broken by little waves, the sand seen through where it is shallow
    let w = noise2(p.xy * vec2(0.09, 0.03) + vec2(t * 0.3, t * 0.1)) - 0.5;
    let w2 = noise2(p.xy * vec2(0.3, 0.12) - vec2(t * 0.5, 0.0)) - 0.5;
    let bent = vec3(mirror.x, mirror.y, mirror.z + (w + 0.6 * w2) * 0.05);
    sea = sky(bent) * fres + 0.06;
    let foam = 1.0 - smoothstep(0.0, 0.05, depth);
    sea = sea + foam * 0.55 * (0.7 + 0.3 * sin(t * 2.0 + p.y * 0.1));
    sand = 0.45 * exp(-depth / 0.18) * (0.8 + 0.2 * noise2(p.xy * 0.5));
  } else {
    // the sand: wet and shining near the water, paler higher up; shells catching the light
    let wet = 1.0 - smoothstep(0.0, 0.9, g - level);
    let shell = step(0.988, hash2(floor(p.xy * 3.0))) * (1.0 - wet * 0.6) * (1.0 - smoothstep(150.0, 400.0, tt));
    let marks = 0.04 * sin(dot(p.xy, vec2(0.5, 1.4)) + 4.0 * noise2(p.xy * 0.08)) * (1.0 - smoothstep(80.0, 600.0, tt));
    let high = smoothstep(1.4, 2.4, g);
    sand = mix(mix(0.8, 0.32, wet), 0.4, high) + 0.12 * (noise2(p.xy * 0.15) - 0.5) + marks + shell * 0.3;
    sea = sky(mirror) * fres * wet * 0.55;
  }
  // haze over the distance
  let haze = smoothstep(600.0, 3600.0, tt);
  sea = mix(sea, sky(vec3(r.x, r.y, 0.03)) * 0.8, haze * 0.6);
  sand = sand * (1.0 - haze * 0.6);
  return vec4(clamp(sea, 0.0, 1.0), clamp(sand, 0.0, 1.0), 0.0, 1.0);
}

// The colouriser's amplifier: the signal up to the knob's level as it is, past it turned over (solarised).
fn solar(s: f32, level: f32) -> vec2<f32> {
  let pos = min(s, level) / max(level, 0.05);
  let neg = max(s - level, 0.0) / max(1.0 - level, 0.05);
  return vec2(pos * (1.0 - neg), neg);
}

fn hue(turns: f32) -> vec3<f32> {
  let a = turns * TAU;
  return clamp(vec3(0.5 + 0.5 * cos(a), 0.5 + 0.5 * cos(a - 2.094), 0.5 + 0.5 * cos(a + 2.094)) * 1.15 - 0.1, vec3(0.0), vec3(1.0));
}

fn yiq(c: vec3<f32>) -> vec3<f32> {
  return vec3(dot(c, vec3(0.299, 0.587, 0.114)), dot(c, vec3(0.596, -0.274, -0.322)), dot(c, vec3(0.211, -0.523, 0.312)));
}
fn rgb(y: vec3<f32>) -> vec3<f32> {
  return vec3(y.x + 0.956 * y.y + 0.621 * y.z, y.x - 0.272 * y.y - 0.647 * y.z, y.x - 1.106 * y.y + 1.703 * y.z);
}
fn turn_hue(c: vec3<f32>, a: f32) -> vec3<f32> {
  let q = yiq(c);
  let cs = cos(a); let sn = sin(a);
  return rgb(vec3(q.x, q.y * cs - q.z * sn, q.y * sn + q.z * cs));
}

// The colouriser on one sample of the cameras.
fn colourise(s: vec3<f32>) -> vec3<f32> {
  let d = u.knobs.w;
  let sea = solar(s.r, u.knobs.x);
  let sand = solar(s.g, u.knobs.y);
  let fire = solar(s.b, u.knobs.z);
  var col = sea.x * hue(0.62 + d) * 0.95 + sea.y * hue(0.88 + d * 1.3) * 1.5;
  col = col + sand.x * hue(0.3 - d * 0.7) * 0.95 + sand.y * hue(0.47 + d) * 1.3;
  col = col + fire.x * hue(0.03 + d * 0.3) * 1.6 + fire.y * vec3(1.0, 0.92, 0.75) * 1.4;
  return clamp(col, vec3(0.0), vec3(1.0));
}

// The cameras as the Wobbulator shows them at a share of its screen: its yokes swing each line by the
// oscillators' voltage as the beam reaches it.
fn wobbulated(uv: vec2<f32>) -> vec3<f32> {
  let dx = u.yoke.x * sin(TAU * (u.yoke.y + u.yoke.z * uv.y)) + u.yoke2.z * sin(TAU * (0.8 * uv.y - u.yoke2.w));
  let dy = u.yoke.w * sin(TAU * (u.yoke2.x + u.yoke2.y * uv.y));
  return textureSampleLevel(ta, samp, uv + vec2(dx, dy), 0.0).rgb;
}

@fragment fn fs_synth(i: VO) -> @location(0) vec4<f32> {
  let uv = i.uv;
  var col = colourise(wobbulated(uv));
  // the camera on the monitor: the picture fed back in, each time round a little larger about the horizon and
  // its hue turned. A still picture's loop settles to the sum of its echoes, so they are summed here, the
  // brightest of each channel kept: what is bright spills outward in rings of turned colour.
  let vp = vec2(0.5, u.out.z);
  var k = 1.0;
  for (var n = 1; n <= 5; n = n + 1) {
    k = k * u.fb.x;
    let zoom = pow(u.fb.y, f32(n));
    let echo = colourise(wobbulated(vp + (uv - vp) * zoom));
    let turned = max(turn_hue(echo, u.fb.z * f32(n)), vec3(0.0));
    let keep = max(max(echo.r, echo.g), echo.b) / max(max(max(turned.r, turned.g), turned.b), 1e-3);
    col = max(col, turned * min(keep, 1.0) * k);
  }
  return vec4(col, 1.0);
}

@fragment fn fs_set(i: VO) -> @location(0) vec4<f32> {
  let p = i.uv * u.size;
  // the magnet: its field deflects the beam as it sweeps each line, so near the finger every line is drawn
  // from a line farther out (the raster bows and bunches toward the pole) and slides a little along itself,
  // one way above the pole and the other below. The picture is displaced, never replaced.
  let m = u.magnet.xy;
  let reach = max(u.magnet.w, 1.0) * 1.9;
  let d = p - m;
  let near = u.magnet.z * exp(-dot(d, d) / (reach * reach));
  let q = vec2(p.x - d.y * 0.4 * near, p.y + d.y * 1.05 * near);
  // the lines: which one the beam is drawing here, and how far across it
  let lines = u.out.y;
  let lf = q.y / u.size.y * lines;
  let li = floor(lf);
  let f = fract(lf) - 0.5;
  let v = (li + 0.5) / lines;
  let x = q.x / u.size.x;
  let px = 1.0 / u.cam.x;
  let luma = textureSampleLevel(ta, samp, vec2(x, v), 0.0).rgb;
  var chroma = vec3(0.0);
  for (var k = -2; k <= 2; k = k + 1) {
    chroma = chroma + textureSampleLevel(ta, samp, vec2(x + f32(k) * 1.6 * px, v), 0.0).rgb;
  }
  var c = yiq(chroma / 5.0);
  c.x = yiq(luma).x;
  // the shadow mask's purity lost where the field is: the colours slide round
  let run = u.magnet.z * 0.6 * exp(-dot(d, d) / (reach * reach * 1.5));
  let cr = cos(run); let sr = sin(run);
  c = vec3(c.x, c.y * cr - c.z * sr, c.y * sr + c.z * cr);
  var col = clamp(rgb(c), vec3(0.0), vec3(1.0));
  // the beam's spot: wider when brighter; lines too fine for this screen are left as a soft field
  let pitch = u.size.y / lines;
  let sigma = 0.26 + 0.24 * c.x;
  let beam = exp(-f * f / (2.0 * sigma * sigma)) / (sigma * 2.5066);
  let fine = smoothstep(2.2, 4.0, pitch);
  col = col * mix(1.0, beam, fine * 0.85);
  // the glass: a little darker toward the corners
  let e = i.uv - vec2(0.5, 0.5);
  col = col * (1.0 - 0.35 * dot(e, e));
  col = clamp(col, vec3(0.0), vec3(1.0));
  if (u.out.x > 0.5) {
    col = col * col * (0.85 + 0.15 * col);
  }
  return vec4(col, 1.0);
}
