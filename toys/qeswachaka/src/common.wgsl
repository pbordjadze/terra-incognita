// The set under the camera: everything in the scene is a piece modelled in plasticine (or a cord, a stone,
// a tuft of cotton wool, crumpled cellophane), each piece a rounded stroke between two points with a radius
// at each end, as a thumb rolls a sausage of clay between its palms. Drawn as an impostor: the piece's
// footprint on the film plane, and in it the rounded surface worked out from how far the pixel lies from
// its axis, lit by the stand's lamps and written to the depth buffer where it really is, so pieces pass in
// front of and behind each other as solid things do.
//
// Plasticine is a hand's work: thumbprints and tool marks are pressed into every surface (`marks`), and a
// figure that is moved between exposures is touched again, so its marks are never quite where they were
// on the last frame (the "boil" of clay animation: `u.size.z`, the drawing's seed, only on moved pieces,
// which also sit a little off where they were and are pressed a little fatter or thinner: clay.wgsl's boil).

struct U {
  eye: vec4<f32>,    // xyz, focal length (px)
  right: vec4<f32>,  // xyz, centre x (px)
  up: vec4<f32>,     // xyz, centre y (px)
  fwd: vec4<f32>,    // xyz, far (m)
  size: vec4<f32>,   // target w, h, drawing seed, pixels a point
  key: vec4<f32>,    // the key lamp's place (world), how warm
  aim: vec4<f32>,    // the key lamp's aim (unit, world), the cosine of its beam's edge
  misc: vec4<f32>,   // the month's dryness 0..1, the lamp's distance to what it is aimed at (m), -, -
  key2: vec4<f32>,   // the second lamp (on the near bank's stones): its place, its distance to its aim
  aim2: vec4<f32>,   // its aim (unit), the cosine of its beam's edge
};
@group(0) @binding(0) var<uniform> u: U;

fn view(p: vec3<f32>) -> vec3<f32> {
  let v = p - u.eye.xyz;
  return vec3<f32>(dot(v, u.right.xyz), dot(v, u.up.xyz), dot(v, u.fwd.xyz));
}

fn screen(v: vec3<f32>) -> vec2<f32> {
  let z = max(v.z, 0.05);
  return vec2<f32>(u.right.w + v.x / z * u.eye.w, u.up.w - v.y / z * u.eye.w);
}

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn noise3(p: vec3<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), w.x), w.y);
  let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), w.x), w.y);
  return mix(a, b, w.z);
}

// a thumb's presses in soft clay over a plane `p` (in thumb widths): each an oval dent pressed at its own
// angle and size, some dragged into a smear, deepest where the thumb's ball was and pushing a lip of clay
// up at its end; not every place was pressed. `s` is the piece's own seed; `fresh` the drawing's, for a
// piece the animator handled since the last exposure: some of its presses are made anew each time (the
// boil), the rest stay where they were. Returns how deep (0 none to 1 deepest) and the ridges of the
// print's skin there (-1..1).
fn thumb_at(p: vec2<f32>, s: f32, fresh: f32) -> vec2<f32> {
  let c = floor(p);
  var dep = 0.0;
  var lip = 0.0;
  var ridge = 0.0;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let cell = c + vec2<f32>(f32(i), f32(j));
      // a handled piece: about a third of its presses made again this drawing
      var cs = s;
      if (fresh > 0.0 && hash3(vec3<f32>(cell, s + fresh * 0.61)) < 0.34) { cs = s + fresh * 1.37; }
      if (hash3(vec3<f32>(cell, cs + 13.3)) < 0.3) { continue; }
      let ctr = cell + vec2<f32>(hash3(vec3<f32>(cell, cs)), hash3(vec3<f32>(cell, cs + 3.1)));
      let ang = hash3(vec3<f32>(cell, cs + 7.7)) * 6.2832;
      let size = 0.65 + 0.7 * hash3(vec3<f32>(cell, cs + 5.3));
      let smear = 1.0 + 1.6 * step(0.7, hash3(vec3<f32>(cell, cs + 9.1)));
      let dir = vec2<f32>(cos(ang), sin(ang));
      let d = (p - ctr) / size;
      let a = dot(d, dir);
      let b = dot(d, vec2<f32>(-dir.y, dir.x));
      let e = a * a / (0.2 * smear) + b * b / 0.07;
      let k = max(1.0 - e, 0.0);
      let deep = (0.6 + 0.4 * hash3(vec3<f32>(cell, cs + 2.2))) * k * k;
      if (deep > dep) {
        dep = deep;
        // a print's skin: ridges round the ball of the thumb
        ridge = sin(length(vec2<f32>(a * 1.4, b * 2.2)) * 120.0) * smoothstep(0.0, 0.5, k);
      }
      // the lip of clay pushed up at the thumb's end
      lip = max(lip, smoothstep(0.2, 0.45, a / smear) * max(1.0 - abs(e - 1.1) * 3.0, 0.0));
    }
  }
  return vec2<f32>(dep - lip * 0.25, ridge);
}

// the thumbs' presses as a nudge to the normal (x, y), how deep (z), and the print's ridges (w), with the
// ridges faded where they'd be finer than the film can hold (`px`: thumb widths a pixel)
fn thumbs(p: vec2<f32>, s: f32, fresh: f32, px: f32) -> vec4<f32> {
  let e = 0.05;
  let d0 = thumb_at(p, s, fresh);
  let dx = thumb_at(p + vec2<f32>(e, 0.0), s, fresh).x - d0.x;
  let dy = thumb_at(p + vec2<f32>(0.0, e), s, fresh).x - d0.x;
  let fine = 1.0 - smoothstep(0.012, 0.03, px);
  return vec4<f32>(dx / e, dy / e, d0.x, d0.y * fine);
}

struct FO {
  @location(0) color: vec4<f32>,
  @location(1) info: vec4<f32>,
  @builtin(frag_depth) depth: f32,
};

// the surface's pressed marks: broad thumb dents and fine fingerprint ridges on clay, the lay of the strands
// on a cord, the grain of a stone; `q` is a point on the piece in its own units, `s` its seed
fn marks(q: vec3<f32>, mat: f32, s: f32, ring: f32) -> vec2<f32> {
  if (mat < 0.5) {
    // thumbs: soft dents a few centimetres across, and a print's ridges in some of them
    let dent = noise3(q * 1.6 + s) - 0.5;
    let dx = noise3(q * 1.6 + vec3(s + 7.0, 0.0, 3.0)) - 0.5;
    let print = sin(length(q.xy * 9.0 + vec2(s * 3.1, s)) * 9.0) * smoothstep(0.55, 0.8, noise3(q * 0.9 + s * 2.0)) * 0.12;
    return vec2<f32>(dent + print, dx) * 0.55;
  }
  if (mat < 1.5) {
    // a cord: three strands laid in a twist, each made of finer twisted fibres
    let lay = sin(ring * 6.2832 * 3.0) ;
    let fibre = (noise3(q * vec3(14.0, 14.0, 3.0) + s) - 0.5) * 0.6;
    return vec2<f32>(lay * 0.5 + fibre, fibre);
  }
  if (mat < 2.5) {
    // rough stone: broken faces at their own angles, pitted grain over them
    let f = floor(q * vec3<f32>(1.3, 1.3, 2.0) + s);
    let facet = vec2<f32>(hash3(f) - 0.5, hash3(f + 5.0) - 0.5) * 1.3;
    let g = noise3(q * 6.0 + s) + 0.5 * noise3(q * 17.0 + s);
    return facet + vec2<f32>(g - 0.75, noise3(q * 6.0 + s + 11.0) - 0.5) * 0.8;
  }
  if (mat > 3.5) {
    // crumpled cellophane: sharp facets that catch the lamp here and there
    let a = floor(q * 2.2 + s);
    return vec2<f32>(hash3(a) - 0.5, hash3(a + 7.0) - 0.5) * 1.4;
  }
  return vec2<f32>(noise3(q * 5.0 + s) - 0.5, noise3(q * 5.0 + s + 4.0) - 0.5) * 0.3;
}


// The stand's lamps on a surface whose normal is `n` (camera frame), at `w` (world), its colour `rgb`
// (sRGB), how far into its rim the point is (`h`, 1 facing the lens, 0 at the silhouette). The key is a
// practical lamp on a stand above the set: its light comes from where it stands (so it rakes differently
// across each part of the set), is brightest in the middle of its beam and falls off to the beam's edge and
// with distance, and doesn't reach down into the gorge as it reaches the lips. A weak cool fill from the
// other side stands for the light bounced off the studio's walls.
// One lamp's light on a point: toward it (camera frame), and how much of it reaches (its beam's pool and
// the square of its distance).
fn lamp(w: vec3<f32>, at: vec3<f32>, aim: vec4<f32>, reach: f32) -> vec4<f32> {
  let to = at - w;
  let dl = max(length(to), 1.0);
  let lw = to / dl;
  let dir = normalize(vec3<f32>(dot(lw, u.right.xyz), dot(lw, u.up.xyz), -dot(lw, u.fwd.xyz)));
  let beam = smoothstep(aim.w, mix(aim.w, 1.0, 0.7), dot(-lw, aim.xyz));
  let rd = reach / dl;
  let near = clamp(rd * rd, 0.6, 1.25);
  return vec4<f32>(dir, beam * near);
}

fn shade(n: vec3<f32>, rgb: vec3<f32>, mat: f32, q: vec3<f32>, h: f32, ring: f32, w: vec3<f32>) -> vec3<f32> {
  if (mat > 4.5) {
    // paper on the board: its paint, flat, brushed
    return rgb * (0.94 + 0.08 * noise3(q * 3.0)) * (0.9 + 0.1 * h);
  }
  let l1 = lamp(w, u.key.xyz, u.aim, u.misc.y);
  let l2 = lamp(w, u.key2.xyz, u.aim2, u.key2.w);
  // the walls of the gorge shade each other from lamps above: less of them the deeper down
  let deep = 0.4 + 0.6 * smoothstep(-17.0, -1.5, w.y);
  // what hangs at the back of the set (the far hills, the clouds) is lit by the board's lamp instead
  let back = smoothstep(110.0, 190.0, length(w - u.eye.xyz));
  let p1 = mix((0.12 + 1.2 * l1.w) * deep, 0.85, back);
  let p2 = 0.75 * l2.w * (1.0 - back);
  let key = l1.xyz;
  let fill = normalize(vec3<f32>(-key.x * 0.6, 0.3, 0.8));
  let warm = vec3<f32>(1.0, 0.88, 0.7) * (0.9 + 0.2 * u.key.w);
  let warm2 = vec3<f32>(1.0, 0.8, 0.6);
  let k = max(dot(n, key), 0.0);
  let k2 = max(dot(n, l2.xyz), 0.0);
  let wrap = clamp((dot(n, key) + 0.3) / 1.3, 0.0, 1.0);
  var base = pow(clamp(rgb, vec3(0.0), vec3(1.0)), vec3(2.2));
  if (mat > 0.5 && mat < 1.5) {
    // the cord's strands catch the light on their crowns and darken in the grooves between
    base = base * (0.72 + 0.38 * (0.5 + 0.5 * sin(ring * 6.2832 * 3.0)));
  }
  var lit = base * (warm * (0.22 * wrap + 0.95 * k) * p1 * 1.1 + warm2 * k2 * p2
    + vec3<f32>(0.42, 0.48, 0.62) * 0.18 * max(dot(n, fill), 0.0) * deep
    + vec3<f32>(0.2, 0.17, 0.14) * 0.14);
  // plasticine's waxy sheen; stone and cord are dull, cellophane sharp
  let hv = normalize(key + vec3<f32>(0.0, 0.0, 1.0));
  var spec = 0.0;
  if (mat < 0.5) { spec = pow(max(dot(n, hv), 0.0), 18.0) * 0.26 * p1; }
  if (mat > 3.5 && mat < 4.5) { spec = pow(max(dot(n, hv), 0.0), 50.0) * 1.2 * p1; }
  lit = lit + warm * spec;
  // the rim of a round thing rolls into shadow
  lit = lit * (0.55 + 0.45 * smoothstep(0.0, 0.35, h));
  return pow(lit, vec3(1.0 / 2.2));
}

// The world point a pixel of the film shows at view depth `z` (m).
fn world_at(px: vec2<f32>, z: f32) -> vec3<f32> {
  let x = (px.x - u.right.w) / u.eye.w * z;
  let y = -(px.y - u.up.w) / u.eye.w * z;
  return u.eye.xyz + u.right.xyz * x + u.up.xyz * y + u.fwd.xyz * z;
}

fn info_of(depth: f32, moved: f32) -> vec4<f32> {
  let dd = depth * 65535.0;
  return vec4<f32>(floor(dd / 256.0) / 255.0, (dd - floor(dd / 256.0) * 256.0) / 255.0, moved, 1.0);
}
