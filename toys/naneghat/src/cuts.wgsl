// The stand's cut-outs (cuts.rs): matte card, painted cel, white gouache on cel, and, into a sheet's mask,
// tracing paper and the water's spray. A piece's texture is its own (uv), so it travels with it.
// shadow: the shadows' offset (px), darkness and least edge softness (px), cast by instance 0 (cuts.rs `Shadow`)
struct U { size: vec2<f32>, frame: f32, _p: f32, shadow: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;

struct VI { @location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) col: vec4<f32>, @location(3) ext: vec4<f32> };
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) col: vec4<f32>, @location(2) ext: vec4<f32> };

@vertex fn vs_main(v: VI, @builtin(instance_index) inst: u32) -> VO {
  var o: VO;
  var p = v.pos;
  o.uv = v.uv; o.col = v.col; o.ext = v.ext;
  if (inst == 0u) {
    // the piece's shadow on the glass beneath: moved, black, softer, matte
    p = p + u.shadow.xy;
    o.col = vec4<f32>(0.0, 0.0, 0.0, v.col.a * u.shadow.z);
    o.ext.y = max(v.ext.y, u.shadow.w);
    o.ext.z = 0.0;
  }
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  return o;
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

// How much of the piece covers this pixel: its cut edge softened as far as its glass is out of focus.
fn cover(i: VO) -> f32 {
  return clamp(i.ext.x / max(i.ext.y, 0.5) + 0.5, 0.0, 1.0);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  var a = cover(i) * i.col.a;
  var c = i.col.rgb;
  let s = i.ext.w * 17.31;
  let m = i.ext.z;
  let q = i.uv * (u.size.x / 1179.0);
  if (m < 0.5) {
    // matte card: its tooth and a slow mottle in the pigment
    let mot = vnoise(i.uv * 0.012 + s) * 0.6 + vnoise(i.uv * 0.05 + s) * 0.4;
    let tooth = hash(floor(i.uv / 1.5) + s) - 0.5;
    c = c * (0.86 + 0.26 * mot) + tooth * 0.025;
  } else if (m < 1.5) {
    // paint on cel: the brush's strokes run one way, a little uneven in load
    let strokes = vnoise(vec2<f32>(q.x * 0.012, q.y * 0.09) + s) * 0.7 + vnoise(q * 0.03 + s) * 0.3;
    c = c * (0.8 + 0.4 * strokes);
  } else {
    // white gouache on cel: dry-brushed, the cel showing through where the brush skipped
    let dry = vnoise(q * 0.09 + s) * 0.65 + vnoise(q * 0.3 + s * 2.0) * 0.35;
    a = a * smoothstep(0.22, 0.55, dry);
    c = c * (0.9 + 0.1 * dry);
  }
  return vec4<f32>(c * a, a);
}

// Into a sheet's mask: r = layers of tracing paper (a quarter each), g = their lift toward the camera
// (col.r, weighted by cover), b = the water's spray density.
@fragment fn fs_mask(i: VO) -> @location(0) vec4<f32> {
  let a = cover(i) * i.col.a;
  if (i.ext.z < 3.5) {
    return vec4<f32>(0.25 * a, 0.25 * a * i.col.r, 0.0, 0.0);
  }
  // the spray's density: a soft mound, nothing at its rim, so the drops' mounds merge into one field
  let m = smoothstep(0.0, max(i.ext.y, 0.5), i.ext.x);
  return vec4<f32>(0.0, 0.0, m * m * i.col.a, 0.0);
}
