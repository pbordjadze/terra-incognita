// What the camera's lens throws on the paper negative: the light of the scene as the calotype's silver
// iodide sees it (blue and violet: the sky and snow brightest, the granite's pink and the map lichen's yellow
// dark), before any paper or printing. The camera looks east along the plateau, so the winter sun at noon
// comes from the right, low. Three draws: each stone's outline into a mask (fs_mask: whose it is), then the
// hill behind (fs_back) and each stone, lowest first (fs_stone), both shadowed where the mask lies between
// them and the sun.

struct Stone {
  // centre x, y (m), turn (rad), reach (m)
  a: vec4<f32>,
  // corners, seed 0..1, age in years, a glint 0..1 (the stone a friend left, as the print comes up)
  b: vec4<f32>,
  v: array<vec4<f32>, 5>,
};
struct Stones { s: array<Stone, 192> };
@group(0) @binding(1) var<uniform> st: Stones;

// cloud shadows crossing the summit
fn cloud(w: vec2<f32>) -> f32 {
  return 0.72 + 0.28 * smoothstep(0.3, 0.62, fbm(vec2<f32>(w.x * 0.22 - u.t.x * 0.05, w.y * 0.1 + 3.0)));
}

struct SO {
  @builtin(position) pos: vec4<f32>,
  @location(0) w: vec2<f32>,
  @location(1) @interpolate(flat) k: u32,
};

@vertex fn vs_stone(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> SO {
  let s = st.s[ii];
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  // (and room to windward for rime grown out from it)
  let reach = s.a.w + 0.02 + u.weather.y * 1.3;
  let w = s.a.xy + c * reach;
  var o: SO;
  o.pos = clip_of(w);
  o.w = w;
  o.k = ii;
  return o;
}

fn corner(s: Stone, i: i32) -> vec2<f32> {
  let q = s.v[i / 2];
  return select(q.zw, q.xy, i % 2 == 0);
}

struct Outline { d: f32, face: vec2<f32>, q: vec2<f32>, fw: vec2<f32>, edge: i32 };

// a stone's outline at a world point: its distance (negative inside), the nearest face and its normal
fn outline(s: Stone, w: vec2<f32>) -> Outline {
  let n = i32(s.b.x);
  let cs = cos(s.a.z);
  let sn = sin(s.a.z);
  let d0 = w - s.a.xy;
  var o: Outline;
  o.q = vec2<f32>(cs * d0.x + sn * d0.y, -sn * d0.x + cs * d0.y);
  var inner = -1e9;
  var outer = 1e9;
  var near = vec2<f32>(0.0, 1.0);
  o.face = vec2<f32>(0.0, 1.0);
  for (var k = 0; k < 10; k++) {
    if (k >= n) { break; }
    let a = corner(s, k);
    let b = corner(s, (k + 1) % n);
    let e = b - a;
    let nn = normalize(vec2<f32>(e.y, -e.x));
    let dk = dot(o.q - a, nn);
    if (dk > inner) { inner = dk; o.face = nn; o.edge = k; }
    // the true distance outside: to the nearest point of the outline
    let h = clamp(dot(o.q - a, e) / max(dot(e, e), 1e-9), 0.0, 1.0);
    let off = o.q - (a + e * h);
    let dl = length(off);
    if (dl < outer) { outer = dl; near = select(nn, off / max(dl, 1e-6), dl > 1e-6); }
  }
  if (inner > 0.0) {
    o.d = outer;
    o.face = near;
  } else {
    o.d = inner;
  }
  o.fw = vec2<f32>(cs * o.face.x - sn * o.face.y, sn * o.face.x + cs * o.face.y);
  return o;
}

@fragment fn fs_mask(i: SO) -> @location(0) vec4<f32> {
  let o = outline(st.s[i.k], i.w);
  if (o.d > 0.0) { discard; }
  return vec4<f32>(f32(i.k) + 1.0, 0.0, 0.0, 1.0);
}
