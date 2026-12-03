// The skin as Mercator's gores were made: cut by the burin into a copper plate, printed in black on laid
// paper, then washed by a colourist. Every line is cut in the paper's own coordinates (the plate's), so
// where the paper is stretched its lines spread apart and thicken toward the eye no more than a printed line
// would: the engraving shows the stretch. Lines are measured in screen pixels through their own derivatives,
// so a line stays a line however the paper is drawn out, and gives way to its tone where the lines crowd
// closer than the eye can part (on the ball's rim).

struct U {
  size: vec2<f32>,
  ppp: f32,
  time: f32,
  // circles on, compass lines on, how far the paper is stretched up and down, the sheet's top latitude
  flags: vec4<f32>,
  // the shadow's offset in pixels for a unit of height, the shadow's tone, and how strained the paper is
  shadow: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: U;
// the plate's data (tools/toys/gores/build.py): R the coast's distance, G the borders', B the hills' shade;
// and the countries
@group(0) @binding(1) var plate: texture_2d<f32>;
@group(0) @binding(2) var ids: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;
const GORE: f32 = 0.52359878;
const DEG: f32 = 0.017453293;

struct V {
  @location(0) pos: vec3<f32>,
  @location(1) lonlat: vec2<f32>,
  @location(2) pu: f32,
  @location(3) normal: vec3<f32>,
  @location(4) lift: f32,
  @location(5) lk: f32,
};

struct O {
  @builtin(position) clip: vec4<f32>,
  @location(0) lonlat: vec2<f32>,
  @location(1) pu: f32,
  @location(2) normal: vec3<f32>,
  @location(3) lift: f32,
  @location(4) lk: f32,
};

fn to_clip(p: vec2<f32>, height: f32) -> vec4<f32> {
  let depth = clamp(0.9 - height * 0.12, 0.0, 1.0);
  return vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, depth, 1.0);
}

@vertex fn vs_main(v: V) -> O {
  var o: O;
  o.clip = to_clip(v.pos.xy, v.pos.z);
  o.lonlat = v.lonlat;
  o.pu = v.pu;
  o.normal = v.normal;
  o.lift = v.lift;
  o.lk = v.lk;
  return o;
}

// the shadow: the skin cast onto the table by a light up and to the left, further the higher it is
@vertex fn vs_shadow(v: V) -> @builtin(position) vec4<f32> {
  let p = v.pos.xy + u.shadow.xy * v.pos.z;
  return vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.5, 1.0);
}

@fragment fn fs_shadow() -> @location(0) vec4<f32> {
  return vec4<f32>(u.shadow.z, u.shadow.z * 0.985, u.shadow.z * 0.95, 1.0);
}

fn hash(p: vec2<f32>) -> f32 {
  return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}

// a line `w` pixels wide where the field `f` (any units) crosses `level`
fn level_line(f: f32, level: f32, w: f32) -> f32 {
  let g = max(fwidth(f), 1e-7);
  return clamp(w * 0.5 + 0.5 - abs(f - level) / g, 0.0, 1.0);
}

// lines `w` pixels wide at every `spacing` of `c`; where they would crowd under 3 pixels apart they fade to
// their tone (the share of paper they would ink)
fn ruled(c: f32, spacing: f32, w: f32) -> f32 {
  let fw = max(fwidth(c), 1e-7);
  let gap = spacing / fw;
  let d = abs(fract(c / spacing + 0.5) - 0.5) * gap;
  let line = clamp(w * 0.5 + 0.5 - d, 0.0, 1.0);
  let k = smoothstep(2.5, 5.0, gap);
  return mix(min(w / max(gap, 1e-3), 1.0), line, k);
}

fn great(a: vec2<f32>, b: vec2<f32>) -> f32 {
  let c = sin(a.y) * sin(b.y) + cos(a.y) * cos(b.y) * cos(a.x - b.x);
  return acos(clamp(c, -1.0, 1.0));
}

fn merc(lat: f32) -> f32 {
  return log(tan(PI * 0.25 + 0.5 * clamp(lat, -1.48, 1.48)));
}

fn wrap(a: f32) -> f32 {
  return a - TAU * floor((a + PI) / TAU);
}

// the colourists' washes, by country
fn wash(id: f32) -> vec3<f32> {
  let k = fract(id * 0.618034) * 5.0;
  if (k < 1.0) { return vec3<f32>(0.77, 0.80, 0.52); }   // sap green
  if (k < 2.0) { return vec3<f32>(0.89, 0.77, 0.47); }   // yellow ochre
  if (k < 3.0) { return vec3<f32>(0.88, 0.63, 0.55); }   // rose madder
  if (k < 4.0) { return vec3<f32>(0.66, 0.77, 0.66); }   // verdigris
  return vec3<f32>(0.84, 0.71, 0.59);                     // light red earth
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let lon = i.lonlat.x;
  let lat = i.lonlat.y;
  let pv = lat;
  let pu = i.pu;
  let uv = vec2<f32>(lon / TAU + 0.5, 0.5 - lat / PI);
  let g = textureSample(plate, samp, uv);
  let dims = vec2<f32>(textureDimensions(ids));
  let texel = vec2<i32>(clamp(fract(uv) * dims, vec2<f32>(0.0), dims - 1.0));
  let id = textureLoad(ids, texel, 0).r * 255.0;
  // the coast's distance (texels of the 4096 sheet, land positive), the borders', the hills' shade
  let coast = (g.r * 255.0 - 128.0) * 0.5;
  let border = (g.g * 255.0 - 128.0) / 8.0;
  let shade = clamp((128.0 - g.b * 255.0) / 90.0, 0.0, 1.0);
  let landk = clamp(coast * 0.5 + 0.5, 0.0, 1.0);

  // the paper: laid lines and chain lines, a little uneven
  let fibre = noise(vec2<f32>(pu, pv) * 180.0) * 0.5 + noise(vec2<f32>(pu, pv) * 31.0) * 0.5;
  var col = vec3<f32>(0.935, 0.895, 0.80) * (0.975 + 0.04 * fibre);
  col *= 1.0 - 0.035 * ruled(pu, 0.21, 1.2);
  col *= 1.0 - 0.02 * ruled(pv, 0.012, 0.6);

  // the colourist's wash: each country its colour, pooled darker at the coast where the brush stopped
  let country = select(0.0, 1.0, id > 0.5);
  let edge_pool = 1.0 - smoothstep(0.0, 26.0, coast);
  let wa = landk * country * (0.42 + 0.25 * edge_pool) * (0.85 + 0.3 * noise(vec2<f32>(pu, pv) * 9.0));
  col = mix(col, col * wash(id) * 1.08, wa);
  let sea_wash = vec3<f32>(0.80, 0.86, 0.84);
  col = mix(col, col * sea_wash * 1.1, (1.0 - landk) * 0.55);

  var ink = 0.0;
  // the sea: ruled lines along the parallels, and ripples hugging every coast
  let sea = 1.0 - landk;
  ink = max(ink, sea * 0.5 * ruled(pv, 0.0105, 0.7));
  ink = max(ink, sea * 0.8 * level_line(coast, -14.0, 0.8));
  ink = max(ink, sea * 0.55 * level_line(coast, -32.0, 0.7));
  ink = max(ink, sea * 0.32 * level_line(coast, -58.0, 0.6));
  // the coast, the burin's heaviest cut
  ink = max(ink, level_line(coast, 0.0, 1.7));
  // the land: hatching where the hills turn from the light, the heavier the darker
  let hatch = ruled(pu * 0.7 + pv * 0.7, 0.0085, 0.4 + 1.3 * shade);
  ink = max(ink, landk * hatch * smoothstep(0.05, 0.3, shade));
  // and a light stipple over all the land, the engraver's tone for ground
  let stip = step(0.9, hash(floor(vec2<f32>(pu, pv) / 0.0035)));
  ink = max(ink, landk * 0.45 * stip * smoothstep(3.0, 6.0, 0.0035 / max(fwidth(pu), 1e-7)));
  // borders, dotted (the field's sign flips far from any border: a jump, not a line, left out)
  let real_border = 1.0 - step(6.0, fwidth(border));
  let dots = step(0.45, fract(pu / 0.006) ) * step(0.45, fract(pv / 0.006));
  ink = max(ink, landk * 0.75 * real_border * dots * level_line(border, 0.0, 1.1));
  // the graticule every ten degrees; the equator, tropics and polar circles doubled
  let lond = lon / DEG;
  let latd = lat / DEG;
  ink = max(ink, 0.55 * ruled(lond, 10.0, 0.6));
  ink = max(ink, 0.55 * ruled(latd, 10.0, 0.6));
  let lpx = 1.0 / max(fwidth(latd), 1e-6);
  for (var j = 0; j < 5; j++) {
    let l = array<f32, 5>(0.0, 23.44, -23.44, 66.56, -66.56)[j];
    let d = abs(latd - l) * lpx;
    ink = max(ink, 0.8 * clamp(1.2 - abs(d - 2.2), 0.0, 1.0));
  }

  // equal circles: one in the middle of each gore every thirty degrees, all the same size on the Earth
  let cc = vec2<f32>(-PI + (floor((lon + PI) / GORE) + 0.5) * GORE, clamp(round(lat / (30.0 * DEG)), -2.0, 2.0) * 30.0 * DEG);
  let cd = great(vec2<f32>(lon, lat), cc);
  let r = 7.5 * DEG;
  // (drawn faintly until the paper is stretched, then as strongly as it is: the circles show the strain,
  // they don't announce it)
  let circles = u.flags.x * level_line(cd, r, 0.9) * mix(0.18, 0.8, clamp(u.shadow.w, 0.0, 1.0));
  ink = max(ink, circles);

  // compass lines: from three roses, the thirty-two courses a steady compass holds, as Mercator drew them on
  // his globe; straight only on his map
  var rh = 0.0;
  let my = merc(lat);
  for (var r = 0; r < 3; r++) {
    let rose = array<vec2<f32>, 3>(vec2<f32>(-35.0, 24.0), vec2<f32>(72.0, -8.0), vec2<f32>(-150.0, 12.0))[r] * DEG;
    let dx = wrap(lon - rose.x);
    let dy = my - merc(rose.y);
    for (var b = 0; b < 16; b++) {
      let a = f32(b) * PI / 16.0;
      let f = -sin(a) * dx + cos(a) * dy;
      rh = max(rh, level_line(f, 0.0, 0.55));
    }
    let ring = great(vec2<f32>(lon, lat), rose);
    rh = max(rh, level_line(ring, 2.2 * DEG, 1.2));
    rh = max(rh, level_line(ring, 2.6 * DEG, 0.8));
  }
  ink = max(ink, u.flags.y * 0.5 * rh);

  // the gore's neat line, cut along its edges
  let side = GORE * 0.5 - abs(lon - i.lk);
  ink = max(ink, level_line(side, 0.0, 2.2));

  // the press: ink a little uneven
  ink *= 0.86 + 0.14 * noise(vec2<f32>(pu, pv) * 400.0);
  let ink_col = vec3<f32>(0.16, 0.12, 0.09);
  col = mix(col, ink_col, clamp(ink, 0.0, 1.0));

  // the light on the varnished ball, and on paper lying flat
  // a gore turned over on its way off shows its back: bare paper, the print showing faintly through
  let n0 = normalize(i.normal);
  let back = smoothstep(0.05, -0.15, n0.z);
  let paper_back = vec3<f32>(0.90, 0.86, 0.77) * (0.975 + 0.04 * fibre);
  col = mix(col, mix(paper_back, col, 0.12), back);
  let n = n0 * select(1.0, -1.0, n0.z < 0.0);
  let l = normalize(vec3<f32>(-0.4, 0.5, 0.75));
  let diffuse = (0.45 + 0.55 * max(dot(n, l), 0.0)) / (0.45 + 0.55 * l.z);
  let hvec = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
  let round_k = 1.0 - smoothstep(0.97, 0.999, n.z);
  let spec = pow(max(dot(n, hvec), 0.0), 50.0) * 0.12 * round_k;
  col = col * clamp(diffuse, 0.35, 1.08) + vec3<f32>(spec);
  // paper drawn out by a finger thins and pales a little
  col = mix(col, col * 1.04 + vec3<f32>(0.02), clamp(i.lift * 0.3, 0.0, 0.3));

  // the paper's own edge, and Mercator's top and bottom when the rows are stretched apart
  let edge_px = side / max(fwidth(side), 1e-7);
  let capd = u.flags.w - abs(lat);
  let cap_px = capd / max(fwidth(lat), 1e-7);
  let cover = clamp(edge_px + 0.5, 0.0, 1.0) * clamp(cap_px + 0.5, 0.0, 1.0);
  if (cover <= 0.0) {
    discard;
  }
  return vec4<f32>(col * cover, cover);
}
