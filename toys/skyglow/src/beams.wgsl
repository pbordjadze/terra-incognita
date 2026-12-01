// The beams, as Anthony McCall's "Line Describing a Cone" (1973) makes one: a projector throws a film whose
// only image is a thin white line drawing a circle, through a dark room filled with haze, and the light itself,
// scattered by the haze, stands in the air as a thin hollow surface: a blade, then a curved sheet, then a cone
// as the line goes round. Each instance is one projector (beams.rs): its lamp at the apex, the film's arc drawn
// so far (where it began and how far round, in turns), the beam's axis and spread.
//
// A thin sheet of light seen through haze glows by what it scatters toward the eye: the haze's density there,
// the light falling through it (the line's light spread over a circle that widens with distance, so 1/r), the
// haze's phase function (smoke and water droplets throw light forward), and how much sheet the eye looks
// through: little face-on, a great deal where the sheet turns edge-on, which is why a cone shows bright lines
// along its two sides. The haze drifts (curls of 3D noise moving with the air), as smoke did in the lofts.

struct U { cam: Cam, a: vec4<f32> };  // a: time, the wind (m/s east, north), the haze's breathing
@group(0) @binding(0) var<uniform> u: U;

struct In {
  @location(0) uv: vec2<f32>,
  @location(1) apex: vec4<f32>,  // xyz metres from the eye, length (m)
  @location(2) axis: vec4<f32>,  // unit axis, tan of the half-angle
  @location(3) col: vec4<f32>,   // the lamp's colour, its power
  @location(4) arc: vec4<f32>,   // start (turns), drawn (turns), seed, the pen's brightness
};
struct Out {
  @builtin(position) pos: vec4<f32>,
  @location(0) world: vec3<f32>,
  @location(1) nrm: vec3<f32>,
  @location(2) uv: vec2<f32>,
  @location(3) apex: vec3<f32>,
  @location(4) col: vec4<f32>,
  @location(5) arc: vec4<f32>,
};

@vertex fn vs_main(i: In) -> Out {
  let ax = i.axis.xyz;
  var helper = vec3<f32>(0.0, 0.0, 1.0);
  if (abs(ax.z) > 0.9) { helper = vec3<f32>(1.0, 0.0, 0.0); }
  let b1 = normalize(cross(ax, helper));
  let b2 = cross(ax, b1);
  let ang = (i.arc.x + i.uv.x * i.arc.y) * 6.2831853;
  let radial = cos(ang) * b1 + sin(ang) * b2;
  let along = i.uv.y * i.apex.w;
  let p = i.apex.xyz + ax * along + radial * along * i.axis.w;
  let flat = max(length(p.xy), 1e-3);
  let alt = degrees(atan2(p.z, flat));
  let az = degrees(atan2(p.x, p.y));
  let pt = cam_pt(u.cam, alt, az);
  var o: Out;
  o.pos = vec4<f32>(pt.x / u.cam.w * 2.0 - 1.0, 1.0 - pt.y / u.cam.h * 2.0, 0.0, 1.0);
  o.world = p;
  o.nrm = normalize(radial - ax * i.axis.w);
  o.uv = i.uv;
  o.apex = i.apex.xyz;
  o.col = i.col;
  o.arc = i.arc;
  return o;
}

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise3(p: vec3<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), w.x), w.y);
  let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), w.x), w.y);
  return mix(a, b, w.z);
}

// The haze at a point: thinning with height over the lamp, in curls that drift with the wind and turn slowly.
fn haze(p: vec3<f32>, base: f32) -> f32 {
  let t = u.a.x;
  let q = p + vec3<f32>(-u.a.y, -u.a.z, -0.8) * t;
  let curl = 0.55 * noise3(q / 150.0) + 0.3 * noise3(q / 61.0 + 9.1) + 0.15 * noise3(q / 23.0 + 3.3);
  let height = exp(-max(p.z - base, 0.0) / 900.0);
  return height * (0.5 + 0.9 * curl * curl) * u.a.w;
}

@fragment fn fs_main(o: Out) -> @location(0) vec4<f32> {
  let v = normalize(o.world);
  let n = normalize(o.nrm);
  let edge = max(abs(dot(n, v)), 0.08);
  let r = max(distance(o.world, o.apex), 120.0);
  // the phase: light going up and out (s), seen from the eye (toward -v)
  let s = normalize(o.world - o.apex);
  let c = dot(s, -v);
  let g = 0.55;
  let hg = (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
  let phase = 0.35 + 0.65 * hg;
  // the film's line, inked with a ruling pen: a little uneven along its length; brightest at the pen
  let turns = o.uv.x * o.arc.y;
  let ink = 0.82 + 0.18 * noise3(vec3<f32>(turns * 40.0, o.arc.z * 17.0, 0.0));
  let pen = 1.0 + o.arc.w * exp(-(o.arc.y - turns) * 60.0);
  // the haze thins out toward the cone's far end; where the beam meets the top of the haze (the air's ceiling),
  // the film's line draws its circle there, as McCall's draws it on the far wall
  let ring = exp(-sq((o.uv.y - 0.95) / 0.006)) * 6.0;
  let ends = smoothstep(0.0, 0.05, o.uv.y) * (1.0 - smoothstep(0.45, 0.98, o.uv.y)) + ring;
  let far = exp(-length(o.world) / 60000.0);
  let k = o.col.w * haze(o.world, o.apex.z) * phase * ink * pen * ends * far / (r / 1000.0) / edge;
  return vec4<f32>(o.col.rgb * k, 0.0);
}

// a square, written as a product: WGSL's pow is undefined below 0, and NaN there on a phone (ci/regressions.py)
fn sq(x: f32) -> f32 {
  return x * x;
}
