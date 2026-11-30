// The room: the dark the beams stand in. Every pixel is a direction from the eye on the rise (camera.rs's
// cylindrical mapping, cam_dir); it is the night sky there, or the ground, or the cloud deck. The sky is drawn
// as the eye sees it (optics.rs): the natural sky is black; the town's glow (glow.rs's grid) shows as the room's
// haze lit by the spill; the Milky Way (NASA's Deep Star Maps, in right ascension and declination, turned by
// the sidereal time) shows only as far as it stands above the eye's threshold against that glow; and the ground
// and the deck are lit by the town. The alpha is how much the ground or cloud covers: the stars, drawn first,
// are hidden behind them (over-blend: emission + what is there times one less alpha).

struct U {
  cam: Cam,
  a: vec4<f32>, // time, pixels a point, local sidereal time (radians), latitude (radians)
  b: vec4<f32>, // the eye's adaptation luminance, snow on the ground 0..1, cloud 0..1, white light 0..1
  c: vec4<f32>, // land.png: its centre azimuth, half-width, top and bottom altitudes (degrees)
  d: vec4<f32>, // land.png: its farthest km; sky.png: log10 low, high, its lowest declination
  e: vec4<f32>, // the glow grid: centre azimuth, half-width, lowest and highest altitude
  f: vec4<f32>, // the deck's drift (km east, north), the haze's breathing (a gain), the eye's dark-adaptation rule
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var milky: texture_2d<f32>;
@group(0) @binding(2) var land: texture_2d<f32>;
@group(0) @binding(3) var glowt: texture_2d<f32>;
@group(0) @binding(4) var wrap_s: sampler;
@group(0) @binding(5) var clamp_s: sampler;
@group(0) @binding(6) var skyline: texture_2d<f32>; // the skyline's altitude (degrees) along land.png's columns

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
fn fbm(p: vec2<f32>) -> f32 {
  return 0.55 * noise2(p) + 0.28 * noise2(p * 2.07 + 3.1) + 0.17 * noise2(p * 4.3 + 7.7);
}

// The glow grid at a direction: (clear sky's glow, the deck's luminance), cd/m² (stored a thousand times over).
fn grid(alt: f32, az: f32) -> vec2<f32> {
  let x = (wrap180(az - u.e.x) + u.e.y) / (2.0 * u.e.y);
  let y = (alt - u.e.z) / (u.e.w - u.e.z);
  return textureSampleLevel(glowt, clamp_s, vec2<f32>(x, y), 0.0).xy * 0.001;
}

// How a luminance (cd/m²) above the natural sky shows on the glass: the room's black, then a soft rise.
// How dark the eye is: 1 for an eye adapted to a natural night sky, falling to 0 as it adapts to light.
fn dark_eye() -> f32 {
  return clamp((2.5e-3 - u.b.x) / (2.5e-3 - 5.0e-4), 0.0, 1.0);
}

fn shown(b: f32) -> f32 {
  let x = max(b - 1.9e-4, 0.0) / 4.0e-3;
  return 0.34 * (1.0 - exp(-x)) + 0.04 * x / (1.0 + 0.3 * x);
}

// The lamps' colour in the haze: low-pressure sodium's amber, or a white LED's light scattered (bluer).
fn tint() -> vec3<f32> {
  return mix(vec3<f32>(1.0, 0.5, 0.17), vec3<f32>(0.62, 0.74, 1.0), u.b.w);
}

// Right ascension and declination (degrees) of a direction (altitude, azimuth, degrees).
fn radec(alt: f32, az: f32) -> vec2<f32> {
  let h = radians(alt);
  let a = radians(az);
  let lat = u.a.w;
  let sd = sin(lat) * sin(h) + cos(lat) * cos(h) * cos(a);
  let dec = asin(clamp(sd, -1.0, 1.0));
  let ha = atan2(-sin(a) * cos(h), cos(lat) * sin(h) - sin(lat) * cos(h) * cos(a));
  let ra = degrees(u.a.z - ha);
  return vec2<f32>(ra - 360.0 * floor(ra / 360.0), degrees(dec));
}

// The Milky Way's light added to the sky toward (alt, az), cd/m², through the air's extinction.
fn milky_way(alt: f32, az: f32) -> vec4<f32> {
  let rd = radec(alt, az);
  let uv = vec2<f32>(rd.x / 360.0, (90.0 - rd.y) / (90.0 - u.d.w));
  // near the pole a texel of the map is narrow in the sky: a coarser level there, so it isn't smeared round
  let lod = clamp(log2(1.0 / max(cos(radians(rd.y)), 0.02)), 0.0, 6.0);
  let t = textureSampleLevel(milky, wrap_s, uv, lod).rgb;
  // the map's linear value, its channels' mean, from the log encoding
  let lin = pow(vec3<f32>(10.0), mix(vec3<f32>(u.d.y), vec3<f32>(u.d.z), t));
  let v = (lin.r + lin.g + lin.b) / 3.0;
  // 0.011 (the map's median, unresolved starlight away from the plane) is 23.6 mag/arcsec² (SOURCES.md)
  let db = lum_mu(23.6) * v / 0.011 * pow(10.0, -0.4 * 0.17 * airmass(alt));
  return vec4<f32>(lin / max(v, 1e-6), db);
}

fn sky(alt: f32, az: f32, px: vec2<f32>) -> vec4<f32> {
  let g = grid(alt, az) * u.f.z;
  let nat = natural_sky(alt);
  let b = nat + g.x;
  // what the eye is adapted to: this sky, or brighter if it has been looking at brighter
  let beff = max(b, u.b.x);
  let m = milky_way(alt, az);
  // the band as the eye makes it out: nothing under its threshold, then brighter as it stands above it
  // an eye held light-adapted by the lamps it looks at loses faint extended light below some per cent of what
  // it is adapted to (Weber), however dark the patch of sky
  let r = m.w / max(glow_threshold(mu_lum(beff)), 0.05 * u.b.x);
  // a soft knee, no cutoff: the band fades toward the horizon only as the air dims it and the sky there brightens
  let x = 0.3 * r * r / (r + 0.25);
  // the band is made of stars too faint to see one by one: a grain of them, fixed to the sky (one in each cell
  // a twelfth of a degree across, somewhere in it, of its own brightness), so it glitters where it shows
  let rd = radec(alt, az);
  let q = vec2<f32>(rd.x * cos(radians(rd.y)), rd.y) * 12.0;
  let cell = floor(q);
  let off = vec2<f32>(hash2(cell + 1.7), hash2(cell + 4.3)) - 0.5;
  let f = fract(q) - 0.5 - off * 0.6;
  let hb = hash2(cell);
  let speck = exp(-dot(f, f) / 0.03) * hb * hb;
  let grain = (0.55 + 2.5 * speck) / 0.63;
  let seen = 0.32 * x / (1.0 + x) * mix(1.0, grain, smoothstep(0.0, 0.5, x));
  var col = tint() * shown(b) + vec3<f32>(0.86, 0.88, 0.95) * mix(vec3<f32>(1.0), m.rgb, 0.2) * seen;
  // the natural sky itself, once the eye is dark enough to make it out: airglow, faintly green, thickest along
  // the horizon, so the land stands against it
  let k = 1.0 - sin(radians(max(alt, 0.0)));
  let k4 = k * k * k * k;
  col += vec3<f32>(0.010, 0.016, 0.014) * (0.6 + 2.2 * k4 + 5.0 * k4 * k4 * k4 * k4) * dark_eye();
  // the cloud deck: where a ray meets it (km east, north), drifting; lit from below by the town
  var cover = 0.0;
  if (u.b.z > 0.001) {
    let r = 1.1 / tan(radians(max(alt, 0.6)));
    let p = vec2<f32>(sin(radians(az)), cos(radians(az))) * r + u.f.xy;
    let n = fbm(p * 0.55);
    cover = u.b.z * smoothstep(0.62 - 0.3 * u.b.z, 0.72 - 0.2 * u.b.z, n + 0.12 * smoothstep(8.0, 1.0, alt));
    cover = max(cover, u.b.z * smoothstep(5.0, 0.5, alt));
    // the far deck, low over the horizon, no darker than the clear glow there (no dark bar over the Peaks)
    let bc = max(g.y * (0.75 + 0.5 * n), g.x * 0.9) + 3.0e-5;
    col = mix(col, tint() * shown(bc + 1.9e-4) * 1.15, cover);
  }
  return vec4<f32>(col, cover);
}

// land.png's texel: (km to the ground, how much it faces up); a texel on the skyline that is mostly sky
// holds no distance, so the ground's just under it stands in
fn land_at(ij0: vec2<i32>, dims: vec2<i32>) -> vec2<f32> {
  var ij = clamp(ij0, vec2<i32>(0), dims - 1);
  if (textureLoad(land, ij, 0).a < 0.5) { ij.y = min(ij.y + 1, dims.y - 1); }
  let t = textureLoad(land, ij, 0);
  return vec2<f32>((t.r * 255.0 * 256.0 + t.g * 255.0) / 65535.0 * u.d.x, t.b);
}

fn ground(alt: f32, az: f32, uv: vec2<f32>) -> vec3<f32> {
  // the distance decoded at the four texels around, then blended (it can't be filtered encoded)
  let dims = vec2<i32>(textureDimensions(land));
  let p = uv * vec2<f32>(dims) - 0.5;
  let i = vec2<i32>(floor(p));
  let f = p - floor(p);
  let l = mix(mix(land_at(i, dims), land_at(i + vec2<i32>(1, 0), dims), f.x),
              mix(land_at(i + vec2<i32>(0, 1), dims), land_at(i + vec2<i32>(1, 1), dims), f.x), f.y);
  let km = l.x;
  let up = l.y;
  // the town's light on the ground near it, the sky's on all of it; snow takes far more of both back
  let town = grid(0.4, az).x * u.f.z;
  let near = smoothstep(1.2, 3.2, km) * (1.0 - smoothstep(9.5, 13.5, km));
  var albedo = mix(0.12, 0.8, u.b.y);
  // the Peaks keep their snow above the forest into May
  if (km > 14.0) { albedo = max(albedo, 0.5 * smoothstep(1.0, 2.6, alt)); }
  let lit = albedo * (town * near * 2.4 + natural_sky(10.0) * 0.6 + grid(20.0, az).x * 0.5) * (0.35 + 0.65 * up);
  // the ground by starlight and airglow, for an eye dark enough: the slopes that face up a little lighter, the
  // far ridges fading into the air
  let starlit = vec3<f32>(0.055, 0.060, 0.075) * (0.35 + 0.65 * up) * mix(1.0, 2.5, u.b.y)
    * (0.55 + 0.45 * exp(-km / 25.0)) * dark_eye();
  let base = vec3<f32>(0.003, 0.003, 0.005) + starlit;
  let haze = (1.0 - exp(-km / 16.0)) * shown(natural_sky(0.5) + town) * 0.4;
  return base + tint() * (shown(lit * 3.0 + 1.9e-4) * 0.9 + haze);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let pt = i.uv * vec2<f32>(u.cam.w, u.cam.h);
  let d = cam_dir(u.cam, pt);
  let alt = d.x;
  let az = d.y;
  let luv = vec2<f32>((wrap180(az - u.c.x) + u.c.y) / (2.0 * u.c.y), (u.c.z - alt) / (u.c.z - u.c.w));
  // the skyline drawn sharp, a pixel's width soft, from its altitude along the columns
  let top = textureSampleLevel(skyline, clamp_s, vec2<f32>(luv.x, 0.5), 0.0).x;
  let cover = clamp((top - alt) / max(fwidth(alt), 1e-4) + 0.5, 0.0, 1.0);
  var col = vec3<f32>(0.0);
  var a = 0.0;
  if (cover < 0.999) {
    let s = sky(alt, az, pt);
    col = s.rgb;
    a = s.a;
  }
  if (cover > 0.001) {
    col = mix(col, ground(alt, az, clamp(luv, vec2<f32>(0.0), vec2<f32>(0.9999))), cover);
    a = mix(a, 1.0, cover);
  }
  // premultiplied: the room's light over the stars, which the ground and the cloud hide
  return vec4<f32>(col, a);
}
