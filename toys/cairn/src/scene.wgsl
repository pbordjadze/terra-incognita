// What the camera's lens throws on the paper negative: the light of the scene as the calotype's silver
// iodide sees it (blue and violet: the sky and snow brightest, the granite's pink and the map lichen's yellow
// dark), before any paper or printing. The camera looks north-west, so the winter sun at noon comes from
// behind it on the left, low. Three draws: each stone's outline into a mask (fs_mask: whose it is), then the
// hill behind (fs_back) and each stone, lowest first (fs_stone), both shadowed where the mask lies between
// them and the sun.

struct Stone {
  // centre x, y (m), turn (rad), reach (m)
  a: vec4<f32>,
  // corners, seed 0..1, age in years, a glint 0..1 (the stone in the hand, held up in the light)
  b: vec4<f32>,
  v: array<vec4<f32>, 5>,
};
struct Stones { s: array<Stone, 192> };
@group(0) @binding(1) var<uniform> st: Stones;

struct SO {
  @builtin(position) pos: vec4<f32>,
  @location(0) w: vec2<f32>,
  @location(1) @interpolate(flat) k: u32,
};

@vertex fn vs_stone(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> SO {
  let s = st.s[ii];
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  // (and room to windward for rime grown out from it)
  let reach = s.a.w + 0.02 + min(u.weather.y, 0.04) * 1.3;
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

// (`t`: how far along its nearest face the point lies, 0..1, from one corner to the next; `fr`: the
// outward direction eased over a wide reach, which turns round the stone's body as its surface does)
struct Outline { d: f32, q: vec2<f32>, fw: vec2<f32>, face: vec2<f32>, t: f32, fr: vec2<f32> };

// a stone's outline at a world point: a soft distance to it (negative inside), the largest of its faces'
// distances eased into one another, which smooths the worn curve of each corner into the faces beside it,
// and the outward direction there (`face` in the stone's own turn, `fw` in the world's), which turns
// smoothly round a corner instead of creasing
fn outline(s: Stone, w: vec2<f32>) -> Outline {
  let n = i32(s.b.x);
  let cs = cos(s.a.z);
  let sn = sin(s.a.z);
  let d0 = w - s.a.xy;
  var o: Outline;
  o.q = vec2<f32>(cs * d0.x + sn * d0.y, -sn * d0.x + cs * d0.y);
  var ds: array<f32, 10>;
  var ns: array<vec2<f32>, 10>;
  var inner = -1e9;
  for (var k = 0; k < 10; k++) {
    if (k >= n) { break; }
    let a = corner(s, k);
    let b = corner(s, (k + 1) % n);
    let e = b - a;
    let nn = normalize(vec2<f32>(e.y, -e.x));
    ns[k] = nn;
    ds[k] = dot(o.q - a, nn);
    if (ds[k] > inner) {
      inner = ds[k];
      o.t = clamp(dot(o.q - a, e) / max(dot(e, e), 1e-8), 0.0, 1.0);
    }
  }
  let soft = clamp(0.06 * s.a.w, 0.004, 0.012);
  let wide = max(0.2 * s.a.w, 0.01);
  var sum = 0.0;
  var g = vec2<f32>(0.0);
  var gr = vec2<f32>(0.0);
  for (var k = 0; k < 10; k++) {
    if (k >= n) { break; }
    let e = exp((ds[k] - inner) / soft);
    sum += e;
    g += e * ns[k];
    gr += exp((ds[k] - inner) / wide) * ns[k];
  }
  o.d = inner + soft * log(max(sum, 1.0));
  o.face = g / max(length(g), 1e-6);
  o.fw = vec2<f32>(cs * o.face.x - sn * o.face.y, sn * o.face.x + cs * o.face.y);
  let fr = gr / max(length(gr), 1e-6);
  o.fr = vec2<f32>(cs * fr.x - sn * fr.y, sn * fr.x + cs * fr.y);
  return o;
}

@fragment fn fs_mask(i: SO) -> @location(0) vec4<f32> {
  let o = outline(st.s[i.k], i.w);
  if (o.d > 0.0) { discard; }
  return vec4<f32>(f32(i.k) + 1.0, 0.0, 0.0, 1.0);
}
