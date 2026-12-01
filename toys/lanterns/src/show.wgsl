// The show, in three passes (show.rs):
//   furo:   each furo's lamp through its slide and lens, onto the back of the screen; the lights add.
//   small:  the screen's light, gathered small, for the paper's own spread of it.
//   screen: what the audience sees from the front: the light through the washi, its fibres, its glow.

struct F {
  rect: vec4<f32>,   // the gate's middle and half size on the screen (light px)
  uv: vec4<f32>,     // the slide's first pane on its plate (uv origin, pane size in uv)
  s: vec4<f32>,      // slide position (panes), cloth (0 up .. 1 down), brightness, defocus (mip levels)
  x: vec4<f32>,      // plate (0 lanterns, 1 scenery), panes on the slide, lens's colour fringe, unused
  lamp: vec4<f32>,   // the oil lamp's colour (rgb) and how much the black ground leaks
};

struct U {
  screen: vec4<f32>, // light target (w, h), time, light px a point
  out: vec4<f32>,    // output (w, h), washi tile (px), exposure
  furo: array<F, 8>,
};

@group(0) @binding(0) var<uniform> u: U;

struct VF {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) @interpolate(flat) i: u32,
};

@vertex fn vs_furo(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> VF {
  let corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0),
                                    vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(1.0, 1.0));
  let c = corners[v];
  let f = u.furo[i];
  let px = f.rect.xy + c * f.rect.zw;
  var o: VF;
  o.pos = vec4<f32>(px.x / u.screen.x * 2.0 - 1.0, 1.0 - px.y / u.screen.y * 2.0, 0.0, 1.0);
  o.q = c;
  o.i = i;
  return o;
}

struct VS {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
};

@vertex fn vs_full(@builtin(vertex_index) v: u32) -> VS {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[v];
  var o: VS;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
