// The zoopraxiscope's projection (lantern.rs): the limelight through the stacked glass, each glass's
// colour the light it lets through, so the picture on the screen is the lamp times every glass in the
// gate. `fs_main` is the fixed slide, its slips and the lamp's round field; `vs_jelly`/`fs_jelly` lay the
// disc's figures over it (blended by multiplying: one more glass in the beam).

struct U {
  screen: vec4<f32>,   // width px, height px, points-to-pixels, seconds
  sun: vec4<f32>,      // the rackwork's pivot (px), the shafts' lean from straight down (rad, signed), sunlight 0..1
  shade: vec4<f32>,    // the shade's edge at the surface (px), the sun's side (+1 east), tan of the refracted lean, cloud
  field: vec4<f32>,    // the lamp's round field: centre (px), radius (px), this instant's brightness
  misc: vec4<f32>,     // surface (px), night 0..1, flash count, the sun's point on the surface (px)
  rings: array<vec4<f32>, 4>, // each ring: feet (texels from the centre), texels a unit, half width, y0
  ring_y1: vec4<f32>,
  stretch: vec4<f32>,  // the figures' stretch along the turn, the disc's size, slots, unused
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var lin: sampler;
@group(0) @binding(2) var water: texture_2d<f32>;
@group(0) @binding(3) var rays: texture_2d<f32>;
@group(0) @binding(4) var grain: texture_2d<f32>;
@group(0) @binding(5) var disc: texture_2d<f32>;

struct Full { @builtin(position) pos: vec4<f32> };

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> Full {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  var o: Full;
  o.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
  return o;
}

fn lamp(p: vec2<f32>) -> vec3<f32> {
  // the limelight's round field: warm, hottest in the middle, its edge soft and a little coloured
  let r = length(p - u.field.xy) / u.field.z;
  let hot = 1.06 - 0.34 * r * r;
  let edge = 1.0 - smoothstep(0.955, 1.0, r);
  let fringe = vec3<f32>(1.0, 0.92 + 0.08 * smoothstep(0.9, 0.99, r), 0.8 + 0.2 * (1.0 - smoothstep(0.93, 1.0, r)));
  let warm = vec3<f32>(1.0, 0.955, 0.86) * fringe;
  let room = vec3<f32>(0.03, 0.026, 0.024);
  return mix(room, warm * hot * u.field.w, edge);
}

@fragment fn fs_main(f: Full) -> @location(0) vec4<f32> {
  let p = f.pos.xy;
  let size = u.screen.xy;
  let uv = p / size;
  let g = textureSample(grain, lin, p / (512.0 * u.screen.z * 0.7));
  var base = textureSample(water, lin, uv).rgb;
  let surface = u.misc.x;
  // the sun, seen through the surface from below: a hole scraped clean in the silvered band, its edge
  // wavering with the ripples, a halo round it; the band darkens away from it
  let above = 1.0 - smoothstep(surface - 2.0, surface + 2.0, p.y);
  let sunc = vec2<f32>(u.misc.w, surface * 0.55);
  let sd = length((p - sunc) * vec2<f32>(1.0, 1.25)) / (size.x * 0.055);
  let waver = 1.0 + 0.12 * (g.r - 0.5) + 0.06 * sin(atan2(p.y - sunc.y, p.x - sunc.x) * 7.0);
  let disc = 1.0 - smoothstep(0.85 * waver, 1.0 * waver, sd);
  let halo = exp(-sd * 0.55);
  // dimmer behind the trees' leaves (the slide is dark there), glowing through them
  let open_sky = smoothstep(0.42, 0.6, dot(base, vec3<f32>(0.3, 0.5, 0.2)));
  let lit = u.sun.w * (1.0 - u.shade.w * 0.7) * mix(0.6, 1.0, open_sky);
  base = base * mix(vec3<f32>(1.0), vec3<f32>(0.8, 0.86, 0.86), above * (1.0 - halo) * lit);
  base = mix(base, vec3<f32>(1.0, 0.99, 0.9), above * max(disc, halo * 0.6) * lit);
  // the rackwork slide: shafts scraped in a long glass, turned to the refracted sun's lean and slid
  // across as the sun moves; under water the sun's rays run parallel, away from it
  let dir = vec2<f32>(-u.shade.y * sin(u.sun.z * u.shade.y), cos(u.sun.z));
  let across = vec2<f32>(dir.y, -dir.x);
  let ax = dot(p, across) / (size.x * 1.7) + u.misc.w / size.x * 0.35;
  let along = dot(p - vec2<f32>(u.misc.w, surface), dir) / (size.y * 0.95);
  let ray = textureSample(rays, lin, vec2<f32>(ax, clamp(abs(along) * 0.6 + (p.y - surface) / size.y * 0.5, 0.0, 1.0))).rgb;
  let below = smoothstep(surface - 1.0, surface + 6.0, p.y);
  // the slipping glass of the shade: slid in from the sun's bank, its edge dappled by the leaves
  let depth = max(p.y - surface, 0.0);
  let xs = p.x + u.shade.y * depth * u.shade.z;
  let soft = size.x * 0.035;
  let into = (xs - u.shade.x) * u.shade.y + (g.r - 0.5) * soft * 1.6;
  let s = smoothstep(-soft, soft, into) * u.sun.w * below;
  // the shade glass is a cool grey-blue; the sunlit water behind a pale amber one, so the two read apart
  let sunny = below * u.sun.w * (1.0 - u.shade.w);
  let shade = mix(mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.96, 0.82), sunny), vec3<f32>(0.5, 0.57, 0.7), s);
  let shafts = mix(vec3<f32>(1.0), ray, below * u.sun.w * (1.0 - u.shade.w) * (1.0 - s));
  // the night's blue glass, and the cloud's grey
  let night = mix(vec3<f32>(1.0), vec3<f32>(0.3, 0.4, 0.74) * (0.85 + 0.15 * g.r), u.misc.y);
  let cloud = mix(vec3<f32>(1.0), vec3<f32>(0.84, 0.86, 0.88), u.shade.w);
  // the varnish's motes and the pigment's speckle
  let motes = 1.0 - 0.55 * g.b - 0.025 * (g.g - 0.5);
  let c = lamp(p) * base * shafts * shade * night * cloud * motes;
  return vec4<f32>(c, 1.0);
}

struct Jelly {
  @builtin(position) pos: vec4<f32>,
  @location(0) fig: vec2<f32>,
  @location(1) @interpolate(flat) ring: u32,
  @location(2) @interpolate(flat) slot: f32,
  @location(3) haze: f32,
};

@vertex fn vs_jelly(
  @builtin(vertex_index) vi: u32,
  @location(0) at: vec2<f32>,
  @location(1) scale_lean: vec2<f32>,
  @location(2) ring_slot_haze: vec3<f32>,
) -> Jelly {
  let ring = u32(ring_slot_haze.x);
  let rg = u.rings[ring];
  let corner = array<vec2<f32>, 6>(
    vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
    vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0))[vi];
  let fig = vec2<f32>(mix(-rg.z, rg.z, corner.x), mix(rg.w, u.ring_y1[ring], corner.y));
  // the figure's up leans toward its heading; y up in the figure is y down on the screen
  let c = cos(scale_lean.y);
  let s = sin(scale_lean.y);
  let q = vec2<f32>(fig.x, -fig.y) * scale_lean.x;
  let px = at + vec2<f32>(c * q.x - s * q.y, s * q.x + c * q.y);
  var o: Jelly;
  // nearer figures first and in front (lib.rs sorts them): depth from the haze of distance
  o.pos = vec4<f32>(px.x / u.screen.x * 2.0 - 1.0, 1.0 - px.y / u.screen.y * 2.0, 0.05 + ring_slot_haze.z, 1.0);
  o.fig = fig;
  o.ring = ring;
  o.slot = ring_slot_haze.y;
  o.haze = ring_slot_haze.z;
  return o;
}

@fragment fn fs_jelly(j: Jelly) -> @location(0) vec4<f32> {
  let rg = u.rings[j.ring];
  // which drawing passes the gate: its place on the disc, and the figure's point on the glass, where the
  // tracer drew it stretched along the turn; the shutter's slit, sweeping across against the disc's turn,
  // squeezes it back (`STRETCH`)
  let a = -1.5707964 + 6.2831855 * j.slot / u.stretch.z;
  let out = vec2<f32>(cos(a), sin(a));
  let along = vec2<f32>(-out.y, out.x);
  let half = u.stretch.y * 0.5;
  let texel = vec2<f32>(half) + out * (rg.x + (j.fig.y - rg.w) * rg.y) + along * (j.fig.x * u.stretch.x * rg.y);
  let t = textureSample(disc, lin, texel / u.stretch.y).rgb;
  // clear glass round the figure lets the figures behind show
  if (min(t.r, min(t.g, t.b)) > 0.985) {
    discard;
  }
  return vec4<f32>(mix(t, vec3<f32>(1.0), j.haze), 1.0);
}
