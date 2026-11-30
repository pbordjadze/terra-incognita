// The rostrum camera and the projector. `fs_board` and the sprites make an exposure (the board with
// cloud shadows' grey cels laid on it, then each cel photographed over it); `fs_print` shows that frame
// as the projector does, 24 times a second: a black-and-white print with its grain, the gate's weave, the
// lamp's flicker and hot centre, dust and scratches.

struct U {
  size: vec2<f32>,
  t: f32,
  frame: f32,
  // up to eight cloud shadows on the land: centre and radii (px), and how dark
  shadow: array<vec4<f32>, 8>,
  shade: array<vec4<f32>, 2>,
  // the print: weave (px), flicker, srgb target, Reduce Motion
  print: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_full(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn shade_of(i: u32) -> f32 {
  return u.shade[i / 4u][i % 4u];
}

// The board, and over the land the clouds' shadows: flat grey cels cut to an oval, laid on the board.
@fragment fn fs_board(i: VO) -> @location(0) vec4<f32> {
  let b = textureSample(tex, lin, i.uv);
  var tone = b.r;
  let land = b.g;
  let px = i.uv * u.size;
  var dark = 0.0;
  for (var k = 0u; k < 8u; k = k + 1u) {
    let s = u.shadow[k];
    if (s.z > 0.0) {
      let d = (px - s.xy) / s.zw;
      let e = dot(d, d);
      // a grey cel sprayed soft at its rim
      let inside = smoothstep(1.0, 0.55, sqrt(e));
      dark = max(dark, inside * shade_of(k));
    }
  }
  tone = tone * (1.0 - dark * land);
  return vec4<f32>(tone, tone, tone, 1.0);
}

// ---- the cels: a quad a drawing, its corner's place and the atlas's cell ----

struct Cel {
  @location(0) at: vec2<f32>,
  @location(1) half: vec2<f32>,
  @location(2) uv0: vec2<f32>,
  @location(3) uv1: vec2<f32>,
  // haze toward the sky's tone, how much; opacity; the cel's turn (rad)
  @location(4) look: vec4<f32>,
};

struct CO {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) look: vec4<f32>,
};

@vertex fn vs_cel(@builtin(vertex_index) vi: u32, c: Cel) -> CO {
  let k = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
                              vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  let s = sin(c.look.w);
  let co = cos(c.look.w);
  let q = vec2<f32>(k.x * c.half.x, k.y * c.half.y);
  let r = vec2<f32>(q.x * co - q.y * s, q.x * s + q.y * co);
  let p = c.at + r;
  var o: CO;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.uv = mix(c.uv0, c.uv1, k * 0.5 + 0.5);
  o.look = c.look;
  return o;
}

@fragment fn fs_cel(i: CO) -> @location(0) vec4<f32> {
  // the atlas keeps tone premultiplied by cover
  let t = textureSample(tex, lin, i.uv);
  let a = t.g * i.look.z;
  // far off, the paint is paler: the haze toward the sky's tone
  let tone = mix(t.r, t.g * i.look.x, i.look.y) * i.look.z;
  return vec4<f32>(tone, tone, tone, a);
}

// ---- the print ----

fn hash3(p: vec3<f32>) -> f32 {
  var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
  q = q + dot(q, q.yxz + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn vnoise(p: vec2<f32>, f: f32) -> f32 {
  let c = floor(p);
  let t = p - c;
  let s = t * t * (3.0 - 2.0 * t);
  let a = hash3(vec3<f32>(c, f));
  let b = hash3(vec3<f32>(c + vec2<f32>(1.0, 0.0), f));
  let d = hash3(vec3<f32>(c + vec2<f32>(0.0, 1.0), f));
  let e = hash3(vec3<f32>(c + vec2<f32>(1.0, 1.0), f));
  return mix(mix(a, b, s.x), mix(d, e, s.x), s.y) - 0.5;
}

fn grain(px: vec2<f32>, f: f32) -> f32 {
  // silver grains in soft clumps a few pixels across (the print's scale), not one pixel's static
  let k = u.size.x / 1179.0;
  return vnoise(px / (2.6 * k), f) * 0.75 + vnoise(px / (7.0 * k), f + 17.0) * 0.6;
}

fn to_target(v: f32) -> f32 {
  if (u.print.z > 0.5) {
    if (v <= 0.04045) { return v / 12.92; }
    return pow((v + 0.055) / 1.055, 2.4);
  }
  return v;
}

@fragment fn fs_print(i: VO) -> @location(0) vec4<f32> {
  let f = u.frame;
  let px = i.uv * u.size;
  // the gate's weave: the frame sits a little differently each time
  let weave = vec2<f32>(hash3(vec3<f32>(f, 1.0, 2.0)) - 0.5, hash3(vec3<f32>(f, 3.0, 4.0)) - 0.5) * u.print.x;
  var v = textureSample(tex, lin, (px + weave) / u.size).r;
  // the print's curve: a soft toe in the blacks, a shoulder in the whites
  v = clamp(v, 0.0, 1.0);
  v = 0.035 + 0.905 * smoothstep(-0.08, 1.04, v);
  // the lamp: flicker, a brighter middle, darker corners
  let c = (i.uv - 0.5) * vec2<f32>(u.size.x / u.size.y, 1.0);
  let lamp = 1.0 + u.print.y * (hash3(vec3<f32>(f, 7.0, 9.0)) - 0.5) - 0.32 * dot(c, c);
  v = v * lamp;
  // the grain, in the middle greys: the blacks' dense silver and the bare whites show little
  let mid = 4.0 * v * (1.0 - v);
  v = v + grain(px, f * (1.0 - u.print.w)) * 0.018 * (0.08 + mid * mid);
  // dust: a few specks a frame, dark (on the print) or bright (on the negative)
  for (var k = 0.0; k < 3.0; k = k + 1.0) {
    let h = hash3(vec3<f32>(f, k, 31.0));
    if (h < 0.55 && u.print.w < 0.5) {
      let at = vec2<f32>(hash3(vec3<f32>(f, k, 5.0)), hash3(vec3<f32>(f, k, 6.0))) * u.size;
      let r = (1.0 + 3.0 * hash3(vec3<f32>(f, k, 8.0))) * u.size.x / 1179.0 * 2.0;
      let d = length((px - at) * vec2<f32>(1.0, 0.6 + h));
      let speck = 1.0 - smoothstep(r * 0.6, r, d);
      if (h < 0.3) {
        v = mix(v, 0.05, speck * 0.85);
      } else {
        v = mix(v, 0.97, speck * 0.8);
      }
    }
  }
  // a scratch down the print for a few seconds at a time, wandering slowly
  let run = floor(f / 50.0);
  if (hash3(vec3<f32>(run, 2.0, 2.0)) < 0.12 && u.print.w < 0.5) {
    let x = (0.15 + 0.7 * hash3(vec3<f32>(run, 3.0, 3.0))) * u.size.x + 6.0 * sin(f * 0.05);
    let w = u.size.x / 1179.0 * 1.4;
    let line = 1.0 - smoothstep(w * 0.4, w, abs(px.x - x));
    v = mix(v, 0.93, line * 0.55 * (0.6 + 0.4 * hash3(vec3<f32>(f, floor(px.y / 40.0), 1.0))));
  }
  // the gate's rounded corners
  let e = abs(i.uv - 0.5) * 2.0;
  let corner = length(max(e - vec2<f32>(0.9, 0.95), vec2<f32>(0.0)) / vec2<f32>(0.1, 0.05));
  v = v * (1.0 - smoothstep(0.85, 1.0, corner));
  let o = to_target(clamp(v, 0.0, 1.0));
  // the faintest warmth of an old silver print
  return vec4<f32>(to_target(clamp(v * 1.012, 0.0, 1.0)), o, to_target(clamp(v * 0.985, 0.0, 1.0)), 1.0);
}
