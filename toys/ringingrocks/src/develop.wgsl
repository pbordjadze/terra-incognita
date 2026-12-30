// The photograph printed onto the sheet the film takes: the cast field (`photo.rs`, exposure in r, the
// rock each pixel shows in g and b), smoothed up from the cast's size, with up to four struck rocks
// shivering as they ring (u.p0, u.p1: their ids and how far they move, in the cast's pixels). The ring is
// far too small to see; the shiver is the picture's way of showing which rock sings.

fn rock_at(q: vec2<i32>, dims: vec2<i32>) -> i32 {
  let c = clamp(q, vec2<i32>(0), dims - vec2<i32>(1));
  let t = textureLoad(tex, c, 0);
  return i32(round(t.g * 255.0)) + 256 * i32(round(t.b * 255.0));
}

fn exposure(q: vec2<f32>, dims: vec2<i32>) -> f32 {
  // bilinear by hand: the ids beside it must not be blended, so the texture is read texel by texel
  let p = q - vec2<f32>(0.5);
  let i = vec2<i32>(floor(p));
  let f = p - floor(p);
  let a = textureLoad(tex, clamp(i, vec2<i32>(0), dims - vec2<i32>(1)), 0).r;
  let b = textureLoad(tex, clamp(i + vec2<i32>(1, 0), vec2<i32>(0), dims - vec2<i32>(1)), 0).r;
  let c = textureLoad(tex, clamp(i + vec2<i32>(0, 1), vec2<i32>(0), dims - vec2<i32>(1)), 0).r;
  let d = textureLoad(tex, clamp(i + vec2<i32>(1, 1), vec2<i32>(0), dims - vec2<i32>(1)), 0).r;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// the lens's softness: the cast's one ray a pixel would show its steps, which no lens of 1894 could
fn soft(q: vec2<f32>, dims: vec2<i32>) -> f32 {
  let d = 0.7;
  return 0.36 * exposure(q, dims) + 0.16 * (exposure(q + vec2<f32>(d, d), dims) + exposure(q + vec2<f32>(-d, d), dims)
    + exposure(q + vec2<f32>(d, -d), dims) + exposure(q + vec2<f32>(-d, -d), dims));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let dims = vec2<i32>(textureDimensions(tex));
  let q = px / u.size * vec2<f32>(dims);
  var e = soft(q, dims);
  let ids = array<vec2<f32>, 4>(u.p0.xy, u.p0.zw, u.p1.xy, u.p1.zw);
  for (var k = 0; k < 4; k = k + 1) {
    let id = i32(ids[k].x);
    let amp = ids[k].y;
    if (id <= 0 || amp <= 0.0) { continue; }
    // a quick shiver, side to side and a little up and down, each rock its own phase
    let ph = u.time * 6.2831853 * 13.0 + f32(id) * 1.7;
    let off = vec2<f32>(sin(ph), 0.5 * sin(ph * 1.37 + 0.6)) * amp;
    let src = q - off;
    let here = rock_at(vec2<i32>(floor(q)), dims);
    let there = rock_at(vec2<i32>(floor(src)), dims);
    if (there == id) {
      e = soft(src, dims);
    } else if (here == id) {
      // the gap the rock left: what lies behind it, as near as the cast knows (the dark between stones)
      e = min(e, 0.06);
    }
  }
  return vec4<f32>(e, e, e, 1.0);
}
