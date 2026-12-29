// The sky's exposure on a fresh plate, made once a round (plate.rs): what the astrograph's lens put on the
// emulsion in its three exposures. The Milky Way through Crux and Centaurus, laid out by galactic longitude
// and latitude about the screen's middle (u.p0.x the band's angle, u.p0.y pixels a degree), its dust lanes
// and the Coalsack dark; the field's stars, thicker toward the plane; the bright stars where they are. Each
// star is three images (the Cape's 6 minutes, 3 minutes and 20 seconds), shifted north between them
// (u.p0.z pixels). Written as exposure E packed into the red channel as E / (1 + E), for develop.wgsl.

// the galactic longitude at the screen's middle: Crux and the Coalsack off to one side of the pile, the
// Pointers (α and β Centauri) nearer it
const L0: f32 = 311.0;

fn fbm(p: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var q = p;
  for (var i = 0; i < 5; i = i + 1) {
    s = s + a * noise2(q);
    q = q * 2.03 + vec2<f32>(17.1, 9.7);
    a = a * 0.5;
  }
  return s;
}

fn sq(x: f32) -> f32 { return x * x; }

// galactic longitude and latitude (degrees) at a pixel
fn galactic(px: vec2<f32>) -> vec2<f32> {
  let c = u.size * 0.5;
  let a = u.p0.x;
  let d = vec2<f32>(cos(a), sin(a));
  let n = vec2<f32>(d.y, -d.x);
  let q = px - c;
  return vec2<f32>(L0 + dot(q, d) / u.p0.y, dot(q, n) / u.p0.y);
}

fn to_px(lb: vec2<f32>) -> vec2<f32> {
  let c = u.size * 0.5;
  let a = u.p0.x;
  let d = vec2<f32>(cos(a), sin(a));
  let n = vec2<f32>(d.y, -d.x);
  return c + d * (lb.x - L0) * u.p0.y + n * lb.y * u.p0.y;
}

// the Milky Way's diffuse light: a band about the plane, mottled, cut by dust, the Coalsack dark
fn band(lb: vec2<f32>) -> f32 {
  let b = lb.y;
  let core = exp(-sq(b / 4.2)) * 0.8 + exp(-sq(b / 9.0)) * 0.35;
  let mottle = 0.45 + 0.75 * fbm(lb * vec2<f32>(0.55, 0.8) + vec2<f32>(3.0, 1.0));
  let lanes = smoothstep(0.42, 0.68, fbm(lb * vec2<f32>(0.35, 1.1) + vec2<f32>(11.0, 4.0)));
  let rift = 1.0 - 0.75 * lanes * exp(-sq((b + 1.2) / 3.0));
  let coal = 1.0 - 0.6 * smoothstep(1.0, 0.35, length((lb - vec2<f32>(302.8, 0.4)) / vec2<f32>(3.4, 2.7)) + 0.25 * fbm(lb * 0.9));
  // the Carina nebula's glow at the edge
  let carina = 1.6 * exp(-sq(length(lb - vec2<f32>(287.6, -0.6)) / 1.6));
  return core * mottle * rift * coal + carina;
}

// a star image: a seeing disc and a faint skirt (the emulsion's scatter), exposure `f`. The skirt grows
// with the star only so far: a bright star burns out a hard disc on the plate, not a soft smudge
fn image(r: f32, f: f32, s: f32) -> f32 {
  return f * exp(-sq(r / s)) + 0.004 * min(f, 60.0) * exp(-r / (s * 2.0));
}

// the three exposures of a star of flux f at p (6 m, 3 m, 20 s: 18, 9 and 1)
fn triple(px: vec2<f32>, p: vec2<f32>, f: f32, s: f32) -> f32 {
  let north = vec2<f32>(-sin(u.p0.x + 1.1), -cos(u.p0.x + 1.1)) * u.p0.z;
  var e = image(length(px - p), f * 18.0, s);
  e = e + image(length(px - p - north), f * 9.0, s);
  e = e + image(length(px - p - north * 2.0), f, s);
  // halation: light back off the glass, a thin faint ring round the brightest
  let h = smoothstep(30.0, 300.0, f) * 0.18 * exp(-sq((length(px - p) - s * 7.0) / (s * 0.6)));
  return e + h;
}

fn field_stars(px: vec2<f32>, lb: vec2<f32>, s: f32) -> f32 {
  let cell = 15.0 * u.p0.w;
  let g = floor(px / cell);
  var e = 0.0;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let c = g + vec2<f32>(f32(i), f32(j));
      let h = hash2(c + vec2<f32>(u.p1.x, 0.0));
      let here = galactic((c + 0.5) * cell);
      let dense = 0.12 + 0.6 * exp(-sq(here.y / 7.0));
      if (h < dense) {
        let at = (c + vec2<f32>(hash2(c + 3.1), hash2(c + 7.7))) * cell;
        let m = 9.6 - 4.2 * sq(hash2(c + 13.3));
        let f = pow(10.0, -0.4 * (m - 9.0)) * 0.05;
        e = e + triple(px, at, f, s);
      }
    }
  }
  return e;
}

const BRIGHT = array<vec3<f32>, 14>(
  vec3<f32>(300.13, -0.36, 0.76), vec3<f32>(302.46, 3.18, 1.25), vec3<f32>(300.17, 5.65, 1.64),
  vec3<f32>(298.23, 3.79, 2.79), vec3<f32>(299.22, 2.25, 3.59), vec3<f32>(315.73, -0.68, -0.27),
  vec3<f32>(311.77, 1.25, 0.61), vec3<f32>(301.25, 13.88, 2.17), vec3<f32>(310.19, 8.72, 2.30),
  vec3<f32>(296.00, 11.57, 2.52), vec3<f32>(301.66, -6.30, 2.69), vec3<f32>(302.45, -5.24, 3.04),
  vec3<f32>(287.60, -0.63, 4.5), vec3<f32>(305.6, -4.2, 3.9));

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let s = 0.85 * u.p0.w;
  let lb = galactic(px);
  var e = 0.04 + 0.95 * band(lb);
  e = e + field_stars(px, lb, s);
  for (var k = 0; k < 14; k = k + 1) {
    let st = BRIGHT[k];
    let f = pow(10.0, -0.4 * (st.z - 9.0)) * 0.05;
    e = e + triple(px, to_px(st.xy), f, s * (1.0 + 0.06 * (4.0 - st.z)));
  }
  return vec4<f32>(e / (1.0 + e), 0.0, 0.0, 1.0);
}
