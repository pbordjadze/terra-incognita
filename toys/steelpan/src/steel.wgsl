// The panyard under its bulb, seen from straight above, drawn once a size: the concrete floor, the tenor pan's
// chromed face (sunk into a bowl, its 29 note areas each domed a little the other way and bounded by the
// chisel's groove, the whole of it peened by the hammer), its rolled rim and its shadow, the iron on the floor
// and the rims of the band's other pans at the top. `world` is the face's own units (radius 1, the pan's
// centre at 0). p0: the iron's centre and radius (world), p0.w: pixels a world unit.

fn note_at(i: i32) -> vec4<f32> {
  // the layout of pan.rs: (centre x, centre y, half length, half width); the angle is the centre's own
  var ring = 0; var slot = i;
  if (i >= 12 && i < 24) { ring = 1; slot = i - 12; }
  if (i >= 24) {
    ring = 2;
    let inner = array<i32, 5>(0, 7, 2, 9, 4);
    slot = inner[i - 24];
  }
  let a = -1.5707963 + 6.2831853 * f32(slot) / 12.0;
  var r = 0.745; var lg = 0.205; var wd = 0.172;
  if (ring == 1) { r = 0.445; lg = 0.112; wd = 0.103; }
  if (ring == 2) { r = 0.19; lg = 0.083; wd = 0.072; }
  return vec4<f32>(r * cos(a), r * sin(a), lg, wd);
}

fn cell(p: vec2<f32>) -> vec3<f32> {
  // the hammer's peen: the nearest blow's offset (its cup's tilt) and that blow's own grain, so the grain
  // follows the blows' round cups and never the square grid they are found by
  let i = floor(p);
  var best = 9.0; var tilt = vec2<f32>(0.0); var id = vec2<f32>(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = c + vec2<f32>(hash2(c), hash2(c + 17.0));
      let d = length(p - o);
      if (d < best) { best = d; tilt = (p - o); id = c; }
    }
  }
  return vec3<f32>(tilt, hash2(id + 5.0));
}

fn env(r: vec3<f32>) -> vec3<f32> {
  // what the chrome reflects: the galvanised roof in the dark, and two bulbs
  let up = clamp(r.z, 0.0, 1.0);
  var c = mix(vec3<f32>(0.22, 0.21, 0.20), vec3<f32>(0.62, 0.61, 0.58), up * up);
  // the corrugated roof's long sheen
  c += vec3<f32>(0.25, 0.24, 0.22) * smoothstep(0.85, 1.0, up) * (0.6 + 0.4 * sin(r.x * 40.0));
  let b1 = normalize(vec3<f32>(-0.35, -0.45, 0.82));
  let b2 = normalize(vec3<f32>(0.55, -0.25, 0.80));
  c += vec3<f32>(1.0, 0.86, 0.62) * pow(max(dot(r, b1), 0.0), 220.0) * 3.0;
  c += vec3<f32>(1.0, 0.86, 0.62) * pow(max(dot(r, b1), 0.0), 18.0) * 0.35;
  c += vec3<f32>(0.9, 0.85, 0.75) * pow(max(dot(r, b2), 0.0), 260.0) * 1.6;
  // the band's people and pans round the edge: a darker ring low in the reflection
  c *= 0.7 + 0.3 * smoothstep(0.2, 0.6, up);
  return c;
}

fn chrome(n: vec3<f32>, grain: f32) -> vec3<f32> {
  let v = vec3<f32>(0.0, 0.0, 1.0);
  let r = reflect(-v, n);
  let base = env(r);
  // brushed and peened: the reflection broken a little by the hammer
  return base * (0.82 + 0.18 * grain) + vec3<f32>(0.05, 0.05, 0.055);
}

fn floor_at(w: vec2<f32>) -> vec3<f32> {
  // concrete, swept but stained, warm under the bulb and dark at the edges
  let n = noise2(w * 3.0) * 0.5 + noise2(w * 9.0) * 0.3 + noise2(w * 31.0) * 0.2;
  var c = mix(vec3<f32>(0.30, 0.28, 0.25), vec3<f32>(0.42, 0.39, 0.34), n);
  let stain = smoothstep(0.62, 0.75, noise2(w * 1.3 + 4.0));
  c = mix(c, c * vec3<f32>(0.72, 0.68, 0.62), stain * 0.6);
  let pool = exp(-dot(w - vec2<f32>(-0.2, -0.3), w - vec2<f32>(-0.2, -0.3)) / 5.5);
  c *= 0.28 + 0.95 * pool;
  return c;
}

fn pan_face(w: vec2<f32>, notes: bool) -> vec3<f32> {
  let rr = dot(w, w);
  // the bowl: sunk toward the centre
  var g = w * 0.38;
  var groove = 0.0;
  if (notes) {
    for (var i = 0; i < 29; i++) {
      let n = note_at(i);
      let d = w - n.xy;
      let a = atan2(n.y, n.x);
      let c = cos(a); let s = sin(a);
      let along = (d.x * c + d.y * s) / n.z;
      let across = (-d.x * s + d.y * c) / n.w;
      let e = along * along + across * across;
      if (e < 1.35) {
        let q = sqrt(e);
        // the note domed back up, a little
        if (e < 1.0) {
          let dg = vec2<f32>(along / n.z, across / n.w);
          let gl = vec2<f32>(dg.x * c - dg.y * s, dg.x * s + dg.y * c);
          g -= gl * 0.045;
        }
        let z = (q - 1.0) / 0.035;
        groove = max(groove, exp(-z * z));
      }
    }
  }
  let cl = cell(w * 80.0);
  g += cl.xy * 0.045 + (vec2<f32>(noise2(w * 23.0), noise2(w * 23.0 + 9.0)) - 0.5) * 0.05;
  let n = normalize(vec3<f32>(g, 1.0));
  var col = chrome(n, 0.6 + 0.4 * cl.z);
  // the groove: the chisel's line, dark
  col *= 1.0 - 0.6 * groove;
  return col;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let w = world;
  let r = length(w);
  let ppw = u.p0.w;
  var col = floor_at(w);
  // the pan's shadow, thrown by the bulb up and to the left
  let sh = length(w - vec2<f32>(0.10, 0.12));
  col *= 1.0 - 0.55 * smoothstep(1.16, 0.98, sh);
  // the other pans of the band at the top
  for (var k = 0; k < 2; k++) {
    let c = vec2<f32>(select(-2.05, 2.1, k == 1), select(-2.35, -2.25, k == 1));
    let q = w - c;
    let qr = length(q);
    col *= 1.0 - 0.5 * smoothstep(1.12, 0.98, length(q - vec2<f32>(0.1, 0.12)));
    if (qr < 1.0) {
      col = pan_face(q * 1.2, false) * 0.8;
    } else if (qr < 1.05) {
      let rim = (qr - 1.0) / 0.05;
      let n = normalize(vec3<f32>(q / qr * (rim * 2.0 - 1.0), 0.6));
      col = chrome(n, 0.5);
    }
  }
  // the iron: a brake drum on its back, rusty
  let iq = w - u.p0.xy;
  let ir = length(iq) / u.p0.z;
  col *= 1.0 - 0.5 * smoothstep(1.15, 0.95, length(iq - vec2<f32>(0.04, 0.05)) / u.p0.z);
  if (ir < 1.0) {
    let rust = noise2(iq * 40.0) * 0.6 + noise2(iq * 140.0) * 0.4;
    var ic = mix(vec3<f32>(0.24, 0.12, 0.06), vec3<f32>(0.46, 0.27, 0.13), rust);
    // the drum's lip, its inner face, the hub and its bolt holes
    let lip = smoothstep(0.86, 0.92, ir) * (1.0 - smoothstep(0.97, 1.0, ir));
    ic = mix(ic, vec3<f32>(0.55, 0.5, 0.45), lip * 0.6);
    ic *= mix(0.55, 1.0, smoothstep(0.3, 0.85, ir));
    if (ir < 0.34) { ic = mix(vec3<f32>(0.2, 0.18, 0.16), ic, smoothstep(0.22, 0.26, ir)); }
    for (var b = 0; b < 5; b++) {
      let a = f32(b) * 1.2566;
      let bp = vec2<f32>(cos(a), sin(a)) * 0.45 * u.p0.z;
      ic *= mix(0.25, 1.0, smoothstep(0.05, 0.075, length(iq - bp) / u.p0.z));
    }
    col = ic;
  }
  // the tenor pan
  if (r < 1.0) {
    // four looks a pixel: the peen's cups are a few pixels across, and one look a pixel steps at their edges
    let h = 0.25 / ppw;
    var sum = vec3<f32>(0.0);
    for (var k = 0; k < 4; k++) {
      let o = vec2<f32>(select(-h, h, (k & 1) == 1), select(-h, h, k >= 2));
      sum += pan_face(w + o, true);
    }
    col = 0.25 * sum;
  } else if (r < 1.06) {
    // the rolled rim: a torus, bright where it turns to the bulb
    let k = (r - 1.0) / 0.06;
    let n = normalize(vec3<f32>(w / r * (k * 2.0 - 1.0) * 1.4, 0.55));
    col = chrome(n, 0.5) * 1.05;
  }
  // the edge of the rim, antialiased against the floor (a pixel)
  let aa = clamp((1.06 - r) * ppw, 0.0, 1.0);
  let outside = floor_at(w) * (1.0 - 0.55 * smoothstep(1.16, 0.98, sh));
  if (r >= 1.0 && r < 1.07) { col = mix(outside, col, aa); }
  return vec4<f32>(col, 1.0);
}
