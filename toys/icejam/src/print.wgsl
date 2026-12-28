// The print: each drawing on the stand shot on black-and-white negative, printed, and the positive
// coloured by hand, frame after frame, with transparent dyes brushed over the silver image: a colourist's
// brush never quite keeps to the edges, nor lays its dye the same way on two frames, and the dye shows
// only where the print is light (a black stays black under any dye). Then the projector: the frame
// weaving in the gate, its lamp's light a little uneven from frame to frame, the grain of the print,
// dust, and the iris that closes one spring and opens the next.
//
// `tex` is the stand as last shot: red its grey, green its dye's number over 16, blue its sheen.
// p0: the drawing's number, pixels a point, the iris (1 open, 0 shut), motion (0 with Reduce Motion).
// p1: the weave (x, y px), the lamp's flicker, the projector's frame.

fn dye(n: i32) -> vec3<f32> {
  switch n {
    case 1: { return vec3<f32>(0.42, 0.58, 0.86); }   // river: a Prussian blue
    case 2: { return vec3<f32>(0.96, 0.84, 0.6); }    // earth: yellow ochre
    case 3: { return vec3<f32>(0.66, 0.86, 0.42); }   // larch in May: a young green
    case 4: { return vec3<f32>(0.96, 0.32, 0.22); }   // red: vermilion
    case 5: { return vec3<f32>(0.88, 0.62, 0.4); }    // wood: burnt sienna, thinned
    case 6: { return vec3<f32>(1.0, 0.92, 0.72); }    // sand
    case 7: { return vec3<f32>(0.9, 0.95, 1.0); }     // ice: a breath of blue
    case 8: { return vec3<f32>(0.5, 0.72, 0.48); }    // taiga: a darker green
    case 9: { return vec3<f32>(0.92, 0.74, 0.5); }    // the bank: raw sienna
    case 10: { return vec3<f32>(0.75, 0.72, 0.7); }   // smoke: a grey wash
    default: { return vec3<f32>(1.0, 1.0, 1.0); }
  }
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.x;
  let k = u.p0.y;
  let iris = u.p0.z;
  let m = u.p0.w;
  let f = u.p1.w;
  let q = px + u.p1.xy;
  let dims = vec2<i32>(textureDimensions(tex));
  // the lens a little soft
  let uv = q / u.size;
  let o = vec2<f32>(0.7 * k) / u.size;
  let s0 = textureSampleLevel(tex, samp, uv, 0.0);
  let s1 = textureSampleLevel(tex, samp, uv + vec2<f32>(o.x, 0.0), 0.0).r
         + textureSampleLevel(tex, samp, uv - vec2<f32>(o.x, 0.0), 0.0).r
         + textureSampleLevel(tex, samp, uv + vec2<f32>(0.0, o.y), 0.0).r
         + textureSampleLevel(tex, samp, uv - vec2<f32>(0.0, o.y), 0.0).r;
  var v = 0.6 * s0.r + 0.1 * s1;
  // the print's curve: a toe in the shadows, a shoulder in the lights, the base's fog under all
  let sc = v * v * (3.0 - 2.0 * v);
  v = 0.035 + 0.93 * mix(v, sc, 0.7);
  // the colourist's brush: where it laid this frame's dye, off the edge by a point or two, in strokes
  let brush = (vec2<f32>(noise2(px / (26.0 * k) + vec2<f32>(d * 0.37, 1.0)),
                         noise2(px / (26.0 * k) + vec2<f32>(11.0, d * 0.37))) - 0.5) * 3.2 * k * max(m, 0.3);
  let at = clamp(vec2<i32>(q + brush), vec2<i32>(0), dims - 1);
  let n = i32(textureLoad(tex, at, 0).g * 16.0 + 0.5);
  let streak = noise2(vec2<f32>(px.x / (3.0 * k) + px.y / (9.0 * k), d * 0.13 + px.y / (40.0 * k)));
  let load = 0.82 + 0.18 * streak;
  var c = vec3<f32>(v) * mix(vec3<f32>(1.0), dye(n), load);
  // the silver of wet things: a slow glint where the lamp catches the water's varnish
  let sheen = s0.b;
  let glint = smoothstep(0.62, 0.95, noise2(px / (60.0 * k) + vec2<f32>(u.time * 0.05 * m, 0.0)));
  c = c + vec3<f32>(sheen * glint * 0.07);
  // the lamp's flicker and its light falling off toward the corners
  c = c * (1.0 + u.p1.z);
  let r = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - 0.3 * dot(r, r));
  // grain: clumps of silver a pixel or two across, new each frame, strongest in the mid-greys
  let gq = floor(px / max(1.0, k * 0.5));
  let g = hash2(gq + vec2<f32>(f * 1.37, f * 0.71)) + hash2(gq * 1.7 + f) - 1.0;
  c = c * (1.0 + g * (0.04 + 0.12 * v * (1.0 - v)) * mix(0.4, 1.0, m));
  // dust on the print: a dark speck or a hair, the same for both frames of a drawing
  let cell = floor(px / (80.0 * k));
  let hd = hash2(cell + vec2<f32>(d * 0.37, d * 0.11));
  if (hd > 0.988) {
    let p0 = (vec2<f32>(hash2(cell + d), hash2(cell - d)) + cell) * 80.0 * k;
    if (length(px - p0) < (0.7 + 1.4 * hash2(cell * 1.3 + d)) * k) { c = c * 0.5; }
  }
  // the iris, closing on the middle of the frame
  let reach = length(u.size) * 0.5;
  let e = length(px - u.size * 0.5) / reach;
  let open = 1.0 - smoothstep(iris - 0.01, iris + 0.002, e);
  c = c * open;
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
