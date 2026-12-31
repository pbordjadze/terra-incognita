// The tube and its glass: the sheet (`tex`: the printed artwork, every anode's faint phosphor and the lit
// segments' glow) seen as a vacuum fluorescent display is seen, through what lies in front of the anodes:
//   the grid: a fine mesh of stainless steel over the segments, which the electrons pass through and the eye
//     sees as a dark hexagonal net across every lit segment;
//   the filaments: fine tungsten wires stretched across the whole tube in front of the grid, nearly
//     invisible, a thin dark line over a lit segment and the faintest dull red in the dark;
//   the front glass: dark-tinted, the print on it, a lamp's sheen across it;
//   the cabinet: the moulded plastic round the window.
// p0.xy: the panel's top left (px); p0.z: pixels a panel unit; p0.w: the frame count.
// p1.x: pixels a point; p1.y: 1 for Reduce Motion; p1.z: seconds since a finger last touched the glass,
// at `center` (px); p1.w: 1 while it is down.

fn hexmesh(q: vec2<f32>) -> f32 {
  // distance to the nearest edge of a hexagonal cell (pointy-top), in cell units
  let r = vec2<f32>(1.0, 1.7320508);
  let h = r * 0.5;
  let a = q - r * floor(q / r) - h;
  let b = q - h - r * floor((q - h) / r) - h;
  var g = a;
  if (dot(b, b) < dot(a, a)) {
    g = b;
  }
  let ga = abs(g);
  let d = max(dot(ga, normalize(vec2<f32>(1.0, 1.7320508))), ga.x);
  return 0.5 - d;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let s = max(u.p0.z, 0.01);
  let pp = (px - u.p0.xy) / s;
  let uv = px / size;
  // derivatives first, before any branch (the web's shader compiler insists)
  let tex_c = textureSample(tex, samp, uv).rgb;

  let inside = pp.x > 1.0 && pp.x < 99.0 && pp.y > 4.0 && pp.y < 208.5;
  if (!inside) {
    // the cabinet: dark warm plastic, a moulded edge round the window
    let ex = min(abs(pp.x - 1.0), abs(pp.x - 99.0));
    let ey = min(abs(pp.y - 4.0), abs(pp.y - 208.5));
    let edge = clamp(1.0 - min(ex, ey) / 1.2, 0.0, 1.0);
    let grain = noise2(px / max(u.p1.x, 1.0) * 0.7) * 0.012;
    let c = vec3<f32>(0.035, 0.03, 0.028) + grain + edge * vec3<f32>(0.05, 0.045, 0.04);
    return vec4<f32>(c, 1.0);
  }

  var c = tex_c;
  let lum = max(c.r, max(c.g, c.b));
  let lit = smoothstep(0.18, 0.55, lum);

  // the grid mesh in front of the anodes: a fine hexagonal net, its wires dark against the glow
  let cell = 0.62;
  let m = hexmesh(pp / cell);
  let wire = 1.0 - smoothstep(0.03, 0.09 + 0.6 / (s * cell), m);
  c = c * (1.0 - 0.42 * wire * lit) + vec3<f32>(0.006) * wire;

  // the filaments: five wires across the tube, each a little slack
  var fil = 0.0;
  for (var i = 0; i < 5; i = i + 1) {
    let y = 30.0 + f32(i) * 40.0 + 0.35 * sin(pp.x * 0.05 + f32(i));
    let d = abs(pp.y - y) * s;
    fil = max(fil, clamp(1.0 - d / max(0.6 * u.p1.x, 0.8), 0.0, 1.0));
  }
  c = c * (1.0 - 0.5 * fil * lit) + vec3<f32>(0.03, 0.008, 0.0) * fil * (1.0 - lit);

  // the dark front glass: a green-grey tint on the black, the lamp's sheen across it, the corners darker
  c = c + vec3<f32>(0.006, 0.011, 0.011);
  let sheen = exp(-pow2((uv.x * 0.8 + uv.y * 0.55 - 0.42) / 0.16)) * 0.035;
  c = c + vec3<f32>(sheen * 0.9, sheen, sheen);
  let v = length((uv - 0.5) * vec2<f32>(1.0, 0.7));
  c = c * (1.0 - 0.35 * v * v);

  // a finger on the front glass: the lamp's glint caught in a ring running out from it, and while it is
  // held the glass a little lighter under the thumb (with Reduce Motion, the glint only, fading in place)
  let age = u.p1.z;
  let dist = length(px - u.center) / s;
  if (age < 0.6) {
    let fade = 1.0 - age / 0.6;
    var r = 3.0 + age * 40.0;
    if (u.p1.y > 0.5) {
      r = 4.0;
    }
    let ring = exp(-pow2((dist - r) / 1.3)) * fade * fade;
    c = c + vec3<f32>(0.26, 0.3, 0.28) * ring;
  }
  let held = u.p1.w * exp(-pow2(dist / 5.5));
  c = c + vec3<f32>(0.08, 0.088, 0.08) * held;
  return vec4<f32>(c, 1.0);
}

fn pow2(x: f32) -> f32 {
  return x * x;
}
