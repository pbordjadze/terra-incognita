// The Théâtre Optique's projection, as the audience at the Musée Grévin saw it on the translucent screen:
// the décor thrown by one magic lantern from its painted glass, and over it the band's square thrown by the
// second through the turning mirror drum, the two lights adding on the screen. The band's square is the
// current frame and the one before it, cross-faded where the drum passes from one mirror to the next; the
// black-painted ground lets a little light through, so the square's edge shows faintly over the décor.

struct U {
  size: vec2<f32>,
  scale: f32,
  time: f32,
  off: vec2<f32>,
  mix_ab: f32,
  reduce: f32,
  jit_a: vec2<f32>,
  jit_b: vec2<f32>,
  lamp_bg: vec4<f32>,
  lamp_fig: vec4<f32>,
  // the square on the slide: x0, y0, side; the slide's width
  sq: vec4<f32>,
  // the slide's height, the décor's flicker, the figures' flicker, the drum's dimming between mirrors
  misc: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var slide: texture_2d<f32>;
@group(0) @binding(2) var band_a: texture_2d<f32>;
@group(0) @binding(3) var band_b: texture_2d<f32>;
@group(0) @binding(4) var smp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn lin(c: vec3<f32>) -> vec3<f32> { return c * c * (0.3 + 0.7 * c); }
fn enc(c: vec3<f32>) -> vec3<f32> { return sqrt(max(c, vec3<f32>(0.0))); }

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let s = (px - u.off) / u.scale;
  let dims = vec2<f32>(u.sq.w, u.misc.x);
  let suv = s / dims;
  // every sample before any branch (derivatives stay in uniform control flow on the web)
  let bg = lin(textureSampleLevel(slide, smp, clamp(suv, vec2(0.0), vec2(1.0)), 0.0).rgb);
  let q = (s - u.sq.xy) / u.sq.z;
  let ta = textureSampleLevel(band_a, smp, clamp(q + u.jit_a, vec2(0.0), vec2(1.0)), 0.0);
  let tb = textureSampleLevel(band_b, smp, clamp(q + u.jit_b, vec2(0.0), vec2(1.0)), 0.0);
  let a = lin(ta.rgb);
  let b = lin(tb.rgb);
  // the gelatine's glow: light scattered in the film and the lens round the bright figures (a ring of taps)
  var glow = vec3<f32>(0.0);
  for (var k = 0; k < 8; k++) {
    let ang = f32(k) * 0.785398;
    let o = vec2<f32>(cos(ang), sin(ang)) * 0.009;
    glow += lin(textureSampleLevel(band_b, smp, clamp(q + u.jit_b + o, vec2(0.0), vec2(1.0)), 0.0).rgb);
  }
  glow /= 8.0;
  let inside_slide = step(0.0, suv.x) * step(suv.x, 1.0) * step(0.0, suv.y) * step(suv.y, 1.0);
  // the décor's lantern: a disc of light, brightest a little above the middle, falling off to the edges
  let c = (suv - vec2(0.5, 0.46)) * vec2(1.0, dims.y / dims.x * 0.62);
  let lb = (1.05 - 0.55 * smoothstep(0.25, 1.05, length(c))) * u.misc.y;
  // the figures' lantern through the drum: its own disc over the square, dimmed as it passes between mirrors
  let qc = q - vec2(0.5, 0.55);
  let lf = (1.08 - 0.5 * smoothstep(0.2, 0.75, length(qc))) * u.misc.z * u.misc.w;
  // the square's frame: soft where the lens throws it out of focus
  let edge = smoothstep(0.0, 0.004, q.x) * smoothstep(0.0, 0.004, 1.0 - q.x) *
             smoothstep(0.0, 0.004, q.y) * smoothstep(0.0, 0.004, 1.0 - q.y);
  let fig = mix(a, b, u.mix_ab) * edge;
  // where the band holds a figure (or the water) its light outshines the décor beneath: the eye reads the
  // figure, the décor sinks back (a convenience of ours, the lanterns' lights would simply add)
  let cov = mix(ta.a, tb.a, u.mix_ab) * edge;
  var col = bg * lb * u.lamp_bg.rgb * (1.0 - 0.94 * cov) + fig * lf * u.lamp_fig.rgb;
  col += glow * edge * lf * u.lamp_fig.rgb * 0.22;
  // the lantern's disc on the screen: beyond it the light fails toward the corners
  // (the lantern threw a round-cornered field: its rim soft, past it the hall's dark)
  let sc = (i.uv - vec2(0.5, 0.47)) * vec2(1.0, u.size.y / u.size.x * 0.55);
  col *= 1.0 - 0.4 * smoothstep(0.3, 0.7, length(sc)) - 0.58 * smoothstep(0.62, 0.84, length(sc));
  // the translucent screen's weave, and a faint hot spot where the lens looks through it
  let wv = sin(px.x * 1.9) * sin(px.y * 1.9);
  let weave = 0.975 + 0.012 * wv + 0.013 * hash2(floor(px / 2.0));
  col *= weave;
  col *= 1.0 + 0.06 * exp(-dot(qc, qc) * 6.0);
  // the light adds; the eye compresses it
  col = col / (1.0 + 0.32 * col) * 1.18;
  return vec4<f32>(enc(col) * inside_slide, 1.0);
}
