// The small and screen passes. (show.wgsl is prepended.)

@group(0) @binding(1) var light: texture_2d<f32>;
@group(0) @binding(2) var small: texture_2d<f32>;
@group(0) @binding(3) var washi: texture_2d<f32>;
@group(0) @binding(4) var clamp_s: sampler;
@group(0) @binding(5) var repeat_s: sampler;

// The light gathered small: a 4×4 box from the light target (four bilinear taps).
@fragment fn fs_small(v: VS) -> @location(0) vec4<f32> {
  let px = 1.0 / u.screen.xy;
  var c = vec3<f32>(0.0);
  for (var k = 0; k < 4; k++) {
    let o = vec2<f32>(f32(k % 2) * 2.0 - 1.0, f32(k / 2) * 2.0 - 1.0) * px;
    c += textureSampleLevel(light, clamp_s, v.uv + o, 0.0).rgb;
  }
  return vec4<f32>(c * 0.25, 1.0);
}

// The paper's spread, a gaussian, across then down, in the small target (`small` is what it reads).
fn spread(uv: vec2<f32>, dir: vec2<f32>) -> vec4<f32> {
  let px = dir / vec2<f32>(textureDimensions(small));
  var c = vec3<f32>(0.0);
  var wsum = 0.0;
  // out to three deviations: a gaussian cut short is a box, and its edge shows round every bright figure
  for (var k = -7; k <= 7; k++) {
    let x = f32(k) * 2.2;
    let w = exp(-x * x / (2.0 * 5.0 * 5.0));
    c += textureSampleLevel(small, clamp_s, uv + px * x, 0.0).rgb * w;
    wsum += w;
  }
  return vec4<f32>(c / wsum, 1.0);
}

@fragment fn fs_across(v: VS) -> @location(0) vec4<f32> { return spread(v.uv, vec2<f32>(1.0, 0.0)); }
@fragment fn fs_down(v: VS) -> @location(0) vec4<f32> { return spread(v.uv, vec2<f32>(0.0, 1.0)); }

@fragment fn fs_screen(v: VS) -> @location(0) vec4<f32> {
  let uv = v.uv;
  let fc = v.pos.xy;
  let lit = textureSampleLevel(light, clamp_s, uv, 0.0).rgb * 2.0;
  // washi spreads what comes through it: a wide soft glow round every bright figure
  let glow = textureSampleLevel(small, clamp_s, uv, 0.0).rgb * 2.0;
  // the paper: kozo fibres and thicker clouds hold back more of the light; thin places let more through
  let fib = textureSampleLevel(washi, repeat_s, fc / u.out.z, 0.0).r;
  let fib2 = textureSampleLevel(washi, repeat_s, fc / (u.out.z * 3.7) + vec2<f32>(0.31, 0.77), 0.0).r;
  // the screen is sheets of Mino paper pasted edge over edge: where two overlap, more light is held back
  let sheet = u.out.x / 3.0;
  let sp = fc / vec2<f32>(sheet, sheet * 1.38) + vec2<f32>(0.37, 0.21);
  let wob = 0.004 * sin(fc.yx / sheet * 9.0 + vec2<f32>(1.3, 4.1));
  let dd = abs(fract(sp + wob) - 0.5);
  let lap = smoothstep(0.489, 0.497, max(dd.x, dd.y * 1.0));
  let paper = (0.80 + 0.42 * (fib - 0.5) + 0.25 * (fib2 - 0.5)) * (1.0 - 0.10 * lap);
  // the dark hall's stray light on the screen, so the paper is just there even where nothing is thrown
  let room = vec3<f32>(0.010, 0.0075, 0.0055) * (0.6 + 0.9 * fib);
  var c = lit * paper + glow * 0.42 * (0.85 + 0.3 * fib) + room;
  c = vec3<f32>(1.0) - exp(-c * u.out.w);
  let dither = (hash(fc + fract(u.screen.z)) - 0.5) / 255.0;
  let g = pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)) + dither;
  return vec4<f32>(g, 1.0);
}
