// The Schnellseher's window: what the eye saw of one of Anschütz's series pictures. Each picture was taken
// in a thousandth of a second by one of a row of cameras released electrically in turn, on a dry plate
// sensitive only to blue and violet (the sky burns white, the red sand and the green leaves go dark, the
// white fur stays white), printed as a positive on glass, and set with its fellows on a turning disc;
// each lit from behind for an instant by the spark of a spiral Geissler tube, through a pane of milk glass.
// `tex` is the scene as the camera saw it.
// p0: the picture's number, seconds since its spark, pixels a point, motion (0 with Reduce Motion).
// p1: unused.

fn cam(c: f32, i: f32) -> f32 { return hash2(vec2<f32>(c * 7.13 + i, i * 3.7 + 1.0)); }

fn exposure(at: vec2<f32>) -> f32 {
  let c = textureSampleLevel(tex, samp, at, 0.0).rgb;
  // blue-sensitive emulsion
  return 1.2 * dot(c, vec3<f32>(0.04, 0.20, 0.76));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let n = u.p0.x;
  let since = u.p0.y;
  let k = u.p0.z;
  let m = u.p0.w;
  // the disc holds 24 plates, one from each camera of the row: each its own small misregistration,
  // density and lens fall-off, so the picture breathes as the disc turns
  let c = n % 24.0;
  let off = (vec2<f32>(cam(c, 1.0), cam(c, 2.0)) - 0.5) * 2.4 * k * m;
  let density = 1.0 + (cam(c, 3.0) - 0.5) * 0.12 * m;
  let at = (px + off) / u.size;
  // a lens of the 1880s: sharp in the middle, a little soft toward the corners
  let q = (px / u.size - 0.5) * vec2<f32>(u.size.x / u.size.y, 1.0);
  let r2 = dot(q, q);
  let s = (0.45 + 1.4 * r2) * k / u.size;
  var e = exposure(at) * 0.4;
  e = e + 0.15 * (exposure(at + vec2<f32>(s.x, s.y)) + exposure(at - vec2<f32>(s.x, s.y)) + exposure(at + vec2<f32>(s.x, -s.y)) + exposure(at - vec2<f32>(s.x, -s.y)));
  // the milk glass spreads the brightest light a little round itself
  let w = 7.0 * k / u.size;
  let halo = 0.25 * (exposure(at + vec2<f32>(w.x, 0.0)) + exposure(at - vec2<f32>(w.x, 0.0)) + exposure(at + vec2<f32>(0.0, w.y)) + exposure(at - vec2<f32>(0.0, w.y)));
  // the lens's fall-off, centred a little differently in each camera
  let vc = q - (vec2<f32>(cam(c, 4.0), cam(c, 5.0)) - 0.5) * 0.08 * m;
  e = e * density * (1.06 - 0.55 * dot(vc, vc));
  // the plate's grain: each picture a new emulsion
  let g = hash2(floor(px / (1.3 * k)) + vec2<f32>(n * 1.37, n * 0.71)) - 0.5;
  e = e * (1.0 + g * 0.16);
  // the positive: printed hard, the shadows blocked, the highlights clear
  var t = clamp((e - 0.07) / 0.78, 0.0, 1.0);
  t = t * t * (3.0 - 2.0 * t);
  t = pow(t, 1.15);
  t = t + max(halo - 0.6, 0.0) * 0.35;
  // dust and flecks on this plate of the disc's 24 (the same ones come round again every turn)
  let cell = floor(px / (90.0 * k));
  let h = hash2(cell + vec2<f32>(c * 3.1, c * 1.7));
  if (h > 0.986) {
    let o = (vec2<f32>(hash2(cell + c + 0.5), hash2(cell - c + 0.25)) + cell) * 90.0 * k;
    let r = (0.8 + 1.8 * hash2(cell * 1.3 + c)) * k;
    t = t * (0.25 + 0.75 * smoothstep(r * 0.6, r, length(px - o)));
  }
  if (h < 0.0012) {
    let o = (vec2<f32>(hash2(cell + 3.0 + c), hash2(cell + 5.0 - c)) + cell) * 90.0 * k;
    let d = px - o;
    let bend = d.y - sin(d.x / (11.0 * k)) * 6.0 * k;
    if (abs(bend) < 0.7 * k && abs(d.x) < 30.0 * k) { t = t * 0.4; }
  }
  // the light behind: a spiral Geissler tube, its coils showing faintly through the milk glass
  let pc = (px - u.size * 0.5) / (0.5 * min(u.size.x, u.size.y));
  let rr = length(pc);
  let th = atan2(pc.y, pc.x);
  let coil = 0.5 + 0.5 * cos(6.2831 * (rr * 2.6 - th / 6.2831));
  var lamp = (0.94 + 0.06 * coil * smoothstep(1.6, 0.2, rr)) * (1.04 - 0.10 * rr * rr / 4.0);
  // each picture is lit by its own spark: bright as it strikes, falling off before the next
  lamp = lamp * (1.0 + m * (0.16 * exp(-since / 0.022) - 0.06));
  // the image's silver, warm black, lit by the discharge's faint violet-rose
  let dark = vec3<f32>(0.035, 0.027, 0.030);
  let light = vec3<f32>(0.97, 0.92, 0.98);
  var col = mix(dark, light, t) * lamp;
  // the window in the wall: the edge of the glass, a little shadow at its frame
  let ed = min(min(px.x, u.size.x - px.x), min(px.y, u.size.y - px.y)) / (14.0 * k);
  col = col * mix(0.35, 1.0, smoothstep(0.0, 1.0, ed));
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
