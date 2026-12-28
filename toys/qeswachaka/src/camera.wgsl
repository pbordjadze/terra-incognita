// The camera on the stand and the print: the set photographed a frame at a time on 35 mm colour negative,
// printed and projected. What comes from the process, not a filter:
//   the set: the exposure (`col`; its depth and which pieces were moved in `inf`), and behind every piece
//     the painted sky, a board at the back of the set brushed in distemper
//   the lamp: the key lamp throws the moved figures' shadows onto whatever stands behind them, as far from
//     the figure as the distance between them (traced back toward the lamp, a few steps)
//   the camera: a stop-motion camera stopped by hand each frame, so the exposure wavers a little frame to
//     frame (p0.z) and the film sits a little differently in the gate (p0.xy); a lens's soft edge and the
//     light falling off into the corners
//   the stock: colour negative's grain, new every frame, heavier in the shadows; its print's warm, slightly
//     lifted blacks
// p0: weave (px), flicker gain, frame; p1: toward the key lamp on the film (unit), the shadow's px a metre
// of gap, still (1: Reduce Motion); p2: pixels a point, the month's dryness, -, -.

struct U { size: vec4<f32>, p0: vec4<f32>, p1: vec4<f32>, p2: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var col: texture_2d<f32>;
@group(0) @binding(2) var inf: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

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

fn texel(p: vec2<f32>) -> vec2<i32> {
  let s = vec2<i32>(textureDimensions(inf));
  return clamp(vec2<i32>(p), vec2<i32>(0, 0), s - vec2<i32>(1, 1));
}

// the depth at a pixel (0..1 of the far plane; 1: nothing, the sky) and whether a moved piece is there
fn depth_at(p: vec2<f32>) -> vec2<f32> {
  let t = textureLoad(inf, texel(p), 0);
  if (t.a < 0.5) { return vec2<f32>(1.0, 0.0); }
  return vec2<f32>((t.r * 255.0 * 256.0 + t.g * 255.0) / 65535.0, t.b);
}

// the painted board at the back of the set: a high Andean sky, deep at the top, pale and warm low down,
// brushed across in broad strokes
fn sky(px: vec2<f32>) -> vec3<f32> {
  let uv = px / u.size.xy;
  let ppp = max(u.p2.x, 1.0);
  let stroke = noise2(vec2<f32>(px.x / ppp * 0.012, px.y / ppp * 0.09)) - 0.5;
  let y = clamp(uv.y + stroke * 0.05, 0.0, 1.0);
  let top = vec3<f32>(0.22, 0.42, 0.72);
  let low = mix(vec3<f32>(0.78, 0.84, 0.86), vec3<f32>(0.86, 0.82, 0.72), u.p2.y);
  var c = mix(top, low, smoothstep(0.0, 0.55, y));
  // the board's own brush texture
  c = c * (0.96 + 0.06 * noise2(px / ppp * vec2<f32>(0.05, 0.6)));
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.size.xy;
  let px = i.uv * size + u.p0.xy;
  let ppp = max(u.p2.x, 1.0);
  // a lens's softness: four taps half a pixel apart
  let h = 0.5;
  let s0 = textureSampleLevel(col, samp, (px + vec2(-h, -h)) / size, 0.0);
  let s1 = textureSampleLevel(col, samp, (px + vec2(h, -h)) / size, 0.0);
  let s2 = textureSampleLevel(col, samp, (px + vec2(-h, h)) / size, 0.0);
  let s3 = textureSampleLevel(col, samp, (px + vec2(h, h)) / size, 0.0);
  let s = (s0 + s1 + s2 + s3) * 0.25;
  var c = mix(sky(px), s.rgb / max(s.a, 1e-3), s.a);

  // the key lamp's shadows of the moved figures
  let here = depth_at(px);
  if (here.x < 0.999) {
    var dark = 0.0;
    var hits = 0.0;
    let step = 4.0 * ppp;
    for (var k = 1; k <= 12; k = k + 1) {
      let off = f32(k) * step;
      let q = px + u.p1.xy * off;
      let d = depth_at(q);
      if (d.y > 0.5) {
        let gap = (here.x - d.x) * 400.0;
        let want = gap * u.p1.z;
        if (gap > 0.15 && abs(want - off) < step * 1.2) {
          dark = dark + 1.0 - abs(want - off) / (step * 1.2);
          hits = hits + 1.0;
        }
      }
    }
    // a lamp's shadow is soft at its edge: the more of the trace that meets the figure, the darker
    c = c * (1.0 - 0.32 * clamp(dark * 0.6, 0.0, 1.0));
  }

  // the corners fall off, the frame's exposure wavers
  let uv = i.uv - 0.5;
  let fall = 1.0 - 0.45 * dot(uv * vec2(1.0, 0.7), uv * vec2(1.0, 0.7));
  c = c * fall * u.p0.z;
  // the print: lifted, warm blacks and a gentle shoulder
  c = c / (1.0 + 0.18 * c);
  c = mix(vec3<f32>(0.045, 0.03, 0.025), vec3<f32>(1.0), c * 1.12);
  // the grain, new each frame, coarser and stronger in the shadows
  let gp = px / ppp * 0.9;
  let g = (hash2(gp + vec2<f32>(u.p0.w * 3.1, u.p0.w * 1.7)) + hash2(gp * 0.5 + vec2<f32>(u.p0.w, 9.0)) - 1.0);
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c + g * (0.05 - 0.03 * lum) * (1.0 - u.p1.w * 0.5);
  return vec4<f32>(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
