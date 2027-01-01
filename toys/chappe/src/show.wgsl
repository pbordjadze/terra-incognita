// The Diorama's hall, each frame (SOURCES.md): the painted cloth lit from in front by the skylight above
// and from behind by the tall windows, each light through its coloured screens (`lf`, `lb`); a light behind
// framed to fall on one place only (`lamp`: the windows; a station's window when a signal is finished there;
// a stationnaire's lamp lit again once a reader has left). The front's painting is seen by the light it reflects, through its washes twice; the
// back's by the light through the cloth, the back's coat and the front's washes. In front of the cloth, the
// pieces that move: the stations' beams and wings, cut and painted black, and the gauzes of mist.

struct Tw {
  at: vec4<f32>,      // pivot (px), px a metre, 1 if there (and above 1, its stationnaire's lamp relit)
  ang: vec4<f32>,     // beam, left wing, right wing (radians), how much its last pose still shows
  was: vec4<f32>,     // the last pose, and how far up its pennant flies (0 to 1)
  col: vec4<f32>,     // its keeper's colour, and the framed light's glow behind it
};
struct S {
  size: vec2<f32>, time: f32, ppp: f32,
  lf: vec4<f32>,      // the light in front (rgb), the mist's grey over all
  lb: vec4<f32>,      // the light behind (rgb), the lamps
  lr: vec4<f32>,      // the stationnaire's way home (0 to 1), how much of him is out, his lantern, the frame's left edge
  sun: vec4<f32>,     // unused (xy), the frame's width, the cloth's scale
  mist: vec4<f32>,    // the gauze before each slot 1 to 4
  tally: vec4<f32>,   // dispatches whole today, the night's lamps, the turn of the hall (0 to 1), horizon
  tw: array<Tw, 6>,   // the stations seen (0 to 4) and the manipulator (5)
};
@group(0) @binding(0) var<uniform> u: S;
@group(0) @binding(1) var face: texture_2d<f32>;
@group(0) @binding(2) var rear: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const PI: f32 = 3.14159265;
const BEAM: f32 = 4.6;
const BEAM_W: f32 = 0.35;
const WING: f32 = 2.0;
const WING_W: f32 = 0.3;

fn h21(p: vec2<f32>) -> f32 {
  let q = fract(p * vec2(0.1031, 0.1030));
  let r = q + dot(q, q.yx + 33.33);
  return fract((r.x + r.y) * r.x);
}
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2(1.0, 0.0)), w.x), mix(h21(i + vec2(0.0, 1.0)), h21(i + vec2(1.0, 1.0)), w.x), w.y);
}

// a cut piece: a slatted bar from a to b, `w` wide (px); its coverage and where along its slats a gap is
struct Cut { cover: f32, lit: f32 };
fn bar(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, w: f32, slat: f32) -> Cut {
  let ab = b - a;
  let l = max(length(ab), 1e-3);
  let d = ab / l;
  let q = p - a;
  let along = dot(q, d);
  let across = abs(dot(q, vec2(-d.y, d.x)));
  let aa = 0.7;
  let inside = (1.0 - smoothstep(w * 0.5 - aa, w * 0.5 + aa, across)) * (1.0 - smoothstep(-aa, aa, -along)) * (1.0 - smoothstep(l - aa, l + aa, along));
  var c: Cut;
  c.cover = inside;
  c.lit = 0.0;
  // the louvres: slats across the bar, the frame round them solid; read only close to
  if (slat > 3.0) {
    let s = fract(along / slat);
    let frame = step(w * 0.5 - max(1.5, w * 0.12), across) + step(along, w * 0.3) + step(l - w * 0.3, along);
    let gap = smoothstep(0.55, 0.7, s) * (1.0 - smoothstep(0.85, 0.97, s));
    c.cover = inside * (1.0 - gap * 0.75 * (1.0 - min(frame, 1.0)));
    c.lit = inside * (1.0 - smoothstep(0.0, 0.25, s)) * 0.6;
  }
  return c;
}

// a station's three pieces at a pose: coverage and the slats' catch of light
fn machine(p: vec2<f32>, at: vec4<f32>, ang: vec3<f32>, thick: f32) -> vec2<f32> {
  let s = at.z;
  let dir = vec2(cos(ang.x), -sin(ang.x));
  let half = BEAM * 0.5 * s;
  let l = at.xy - dir * half;
  let r = at.xy + dir * half;
  let al = ang.x + PI - ang.y;
  let ar = ang.x + ang.z;
  let lt = l + vec2(cos(al), -sin(al)) * WING * s;
  let rt = r + vec2(cos(ar), -sin(ar)) * WING * s;
  let slat = 0.24 * s;
  let b = bar(p, l, r, max(BEAM_W * s * thick, 1.4), slat);
  let wl = bar(p, l, lt, max(WING_W * s * thick, 1.2), slat);
  let wr = bar(p, r, rt, max(WING_W * s * thick, 1.2), slat);
  // the counterweights: thin iron rods back past each pivot, a small weight at the end
  var rods = 0.0;
  if (s > 8.0) {
    let lc = l - vec2(cos(al), -sin(al)) * 0.9 * s;
    let rc = r - vec2(cos(ar), -sin(ar)) * 0.9 * s;
    rods = max(bar(p, l, lc, 0.05 * s, 0.0).cover, bar(p, r, rc, 0.05 * s, 0.0).cover);
    rods = max(rods, 1.0 - smoothstep(0.12 * s, 0.12 * s + 1.0, min(length(p - lc), length(p - rc))));
    // the pivots' iron bosses
    rods = max(rods, 1.0 - smoothstep(0.16 * s, 0.16 * s + 1.0, min(min(length(p - l), length(p - r)), length(p - at.xy))));
  }
  let cover = max(max(max(b.cover, wl.cover), wr.cover), rods);
  let lit = max(max(b.lit, wl.lit), wr.lit);
  return vec2(cover, lit);
}

// its keeper's pennant on a staff above the pivot, run up as far as `up`
fn pennant(p: vec2<f32>, at: vec4<f32>, up: f32) -> vec2<f32> {
  // a far station's pennant is made larger than its machine's scale, so a friend's colour reads at a glance
  let s = max(at.z, 2.5) * select(1.0, 1.7, at.z < 30.0);
  let foot = at.xy + vec2(0.0, -0.3 * s);
  let top = at.xy + vec2(0.0, -1.9 * s);
  let staff = bar(p, foot, top, max(0.07 * s, 1.0), 0.0).cover * step(0.01, up);
  let hy = mix(foot.y, top.y + 0.35 * s, up);
  let q = p - vec2(top.x, hy);
  let wave = sin(q.x / s * 5.0 - u.time * 6.0) * 0.08 * s * clamp(q.x / s, 0.0, 1.0);
  let len = 1.25 * s;
  let tri = step(0.0, q.x) * step(q.x, len) * step(abs(q.y - wave), 0.34 * s * (1.0 - q.x / len));
  return vec2(staff, tri * step(0.01, up));
}

// the gauze of mist before a part of the scene: soft bands of grey stroked along it, slid by hand
fn gauze(p: vec2<f32>, c: vec2<f32>, half: vec2<f32>, amount: f32, drift: f32) -> f32 {
  if (amount <= 0.001) { return 0.0; }
  let fw = u.sun.z;
  let q = (p - c) / half;
  let shape = (1.0 - smoothstep(0.45, 1.0, length(q * vec2(0.8, 1.0))));
  let strokes = vnoise(vec2((p.x + drift) / (fw * 0.21), p.y / (fw * 0.035))) * 0.6 + vnoise(vec2((p.x - drift * 0.6) / (fw * 0.07), p.y / (fw * 0.012))) * 0.4;
  // thick enough to blind the telescope, the gauze all but hides what is behind it
  let a = smoothstep(0.0, 0.55, amount);
  return clamp(shape * (0.7 + 0.5 * strokes) * a, 0.0, 0.93);
}

// the stationnaire of the station before going down its hill at dusk with his lantern, and back up at dawn:
// a cut piece in black before the cloth, his lantern's light on him and on the grass
fn hill_at(x: f32, t: Tw) -> f32 {
  let fw = u.sun.z;
  let dx = (x - t.at.x) / (fw * 0.3);
  return t.at.y + 9.5 * t.at.z - fw * 0.004 + fw * 0.12 * (dx * dx) / (1.0 + 0.5 * dx * dx);
}
fn walker(p: vec2<f32>, col_in: vec3<f32>) -> vec3<f32> {
  let t = u.tw[1];
  if (u.lr.y < 0.001 || t.at.w < 0.5) { return col_in; }
  let fw = u.sun.z;
  let s = t.at.z;
  var col = col_in;
  let along = u.lr.x;
  let x = t.at.x + s * 0.9 + along * fw * 0.24;
  // past the brow he goes down out of sight
  let sink = smoothstep(0.86, 1.0, along) * 2.0 * s;
  let bob = abs(sin(along * 22.0 * PI)) * 0.05 * s;
  let feet = vec2(x, hill_at(x, t) + sink - bob);
  let shown = 1.0 - smoothstep(-0.6, 0.6, p.y - hill_at(p.x, t) - 0.08 * s);
  // his coat to the knee, his legs, his head under a round hat
  let q = p - feet;
  let stride = sin(along * 22.0 * PI) * 0.12 * s;
  let coat = sd_box2(q - vec2(0.0, -1.05 * s), vec2(0.21 * s, 0.42 * s));
  let leg_a = sd_box2(q - vec2(-0.08 * s + stride, -0.32 * s), vec2(0.06 * s, 0.32 * s));
  let leg_b = sd_box2(q - vec2(0.08 * s - stride, -0.32 * s), vec2(0.06 * s, 0.32 * s));
  let head = length(q - vec2(0.0, -1.6 * s)) - 0.12 * s;
  let hat = sd_box2(q - vec2(0.0, -1.72 * s), vec2(0.2 * s, 0.03 * s));
  let d = min(min(min(coat, leg_a), min(leg_b, head)), hat);
  let fig = (1.0 - smoothstep(-0.7, 0.7, d)) * shown * min(u.lr.y * 3.0, 1.0);
  let lamp_at = feet + vec2(0.34 * s + sin(u.time * 2.6) * 0.04 * s, -0.86 * s);
  let warm = vec3(1.0, 0.7, 0.36);
  let lit = u.lr.z * shown;
  col = mix(col, u.lf.rgb * vec3(0.06) + warm * lit * 0.12, fig);
  let r = length(p - lamp_at);
  let core = 1.0 - smoothstep(0.09 * s, 0.09 * s + 1.0, r);
  let halo = exp(-r / (0.7 * s));
  let pool = exp(-length((p - vec2(lamp_at.x, feet.y)) * vec2(0.6, 2.2)) / (0.9 * s));
  col += warm * lit * (core * 1.6 + halo * 0.45 + pool * 0.25);
  return col;
}
fn sd_box2(q: vec2<f32>, h: vec2<f32>) -> f32 {
  let d = abs(q) - h;
  return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = i.uv * u.size;
  let fw = u.sun.z;
  let tex_uv = i.uv;
  let f = textureSample(face, samp, tex_uv);
  let b = textureSample(rear, samp, tex_uv);
  // the calico: a plain weave, its threads a little uneven; the seams where its widths were sewn
  let tp = p / max(u.ppp * 1.15, 1.0);
  let warp = 0.5 + 0.5 * sin(tp.x * PI) * (0.7 + 0.3 * vnoise(vec2(tp.x * 0.5, tp.y * 0.02)));
  let weft = 0.5 + 0.5 * sin(tp.y * PI) * (0.7 + 0.3 * vnoise(vec2(tp.x * 0.02, tp.y * 0.5)));
  let weave = mix(warp, weft, step(0.5, fract((floor(tp.x) + floor(tp.y)) * 0.5)));
  let width = fw * 0.55;
  let along = fract((p.x - u.lr.w) / width + 0.31) * width;
  let seam = 1.0 - smoothstep(0.6 * u.ppp, 1.6 * u.ppp, min(along, width - along));
  let reflect = (0.93 + 0.07 * weave) * (1.0 - 0.05 * seam);
  let through = (0.82 + 0.36 * weave) * (1.0 - 0.6 * seam);
  // what the front reflects: the light in, through the washes, off the cloth, through the washes again
  let tf = f.rgb;
  var col = u.lf.rgb * reflect * tf * tf * (1.0 - 0.72 * f.a);
  // what comes through from behind: the back light, the lamps framed on the windows
  // the lamps' flames stir, each window its own
  let flame = 0.84 + 0.16 * vnoise(vec2(u.time * 5.0, floor(p.x / (fw * 0.02)) * 3.7));
  let lamps = u.tally.y * b.a * flame;
  var behind = u.lb.rgb + vec3(1.0, 0.72, 0.4) * lamps * 5.0;
  // a station's window lit from behind when a signal is finished there (in its reader's colour, or the
  // stationnaire's lamp), and that lamp lit again once a reader has left it
  for (var k = 1; k < 5; k++) {
    let t = u.tw[k];
    if (t.at.w < 0.5) { continue; }
    let win = t.at.xy + vec2(0.6, 4.0 + 1.6) * t.at.z;
    let warm = vec3(1.0, 0.74, 0.38);
    let tint = mix(warm, t.col.rgb, min(t.was.w * 3.0, 1.0));
    let near = 1.0 - smoothstep(0.6 * t.at.z, 1.0 * t.at.z, length((p - win) * vec2(1.0, 0.7)));
    // a reader's own lamp in their colour for as long as they keep it
    behind += t.col.rgb * b.a * near * t.was.w * 9.0;
    if (t.col.w > 0.001) {
      // a far station's light framed wider than its size, so a signal taken up there reads at a glance
      let reach = max((1.4 + 2.6 * t.col.w) * t.at.z, fw * 0.09 * t.col.w);
      let halo = 1.0 - smoothstep(0.0, reach, length(p - win));
      behind += tint * (b.a * near * 14.0 + halo * halo * 1.4) * t.col.w;
    }
    let relit = clamp(t.at.w - 1.0, 0.0, 1.0);
    behind += warm * b.a * near * relit * 9.0;
  }
  col += behind * through * b.rgb * tf;
  col = walker(p, col);
  // the moving pieces: the far stations first, then the beside, then the reader's own
  for (var k = 4; k >= 0; k--) {
    let t = u.tw[k];
    if (t.at.w < 0.5) { continue; }
    // the gauze between the reader and this station is hung in front of it
    if (k > 0) {
      let m = machine(p, t.at, t.ang.xyz, 1.3);
      var piece = m.x;
      if (t.ang.w > 0.01) {
        let g = machine(p, t.at, t.was.xyz, 1.3);
        // the last pose, fading as the double effect's forms do
        col = mix(col, col * mix(vec3(1.0), t.col.rgb, 0.5) * 0.55, g.x * t.ang.w * (1.0 - piece));
      }
      let paint = vec3(0.07, 0.065, 0.07) + vec3(0.05) * m.y;
      col = mix(col, u.lf.rgb * paint, piece);
      let pn = pennant(p, t.at, t.was.w);
      col = mix(col, u.lf.rgb * vec3(0.3, 0.26, 0.22), pn.x);
      col = mix(col, (u.lf.rgb * 0.85 + u.lb.rgb * 0.5) * t.col.rgb, pn.y);
    }
  }
  // the mist: a gauze before each station beside and beyond, as thick as the mist over its gap
  let drift = u.time * fw * 0.02;
  var veil = 0.0;
  veil = max(veil, gauze(p, u.tw[1].at.xy + vec2(0.0, 0.1 * fw), vec2(0.42, 0.26) * fw, u.mist.x, drift));
  veil = max(veil, gauze(p, u.tw[2].at.xy + vec2(0.0, 0.1 * fw), vec2(0.42, 0.26) * fw, u.mist.y, -drift));
  veil = max(veil, gauze(p, vec2(u.lr.w + fw * 0.97, u.tally.w), vec2(0.3, 0.12) * fw, u.mist.z, drift));
  veil = max(veil, gauze(p, vec2(u.lr.w + fw * 0.03, u.tally.w), vec2(0.3, 0.12) * fw, u.mist.w, -drift));
  let low = u.lf.w * (1.0 - smoothstep(0.0, fw * 0.25, abs(p.y - u.tally.w - fw * 0.06)));
  veil = max(veil, gauze(p, vec2(u.size.x * 0.5, u.tally.w + fw * 0.06), vec2(u.size.x * 0.8, fw * 0.2), low, drift * 0.5));
  let gauze_lit = u.lf.rgb * vec3(0.83, 0.84, 0.86) + u.lb.rgb * 0.3;
  col = mix(col, gauze_lit, veil);
  // the reader's own machine, nearest of all, in front of the mist
  let me = u.tw[0];
  if (me.at.w > 0.5) {
    let m = machine(p, me.at, me.ang.xyz, 1.0);
    let paint = vec3(0.075, 0.07, 0.075) + vec3(0.09, 0.085, 0.08) * m.y;
    col = mix(col, u.lf.rgb * paint + u.lb.rgb * 0.02, m.x);
    let pn = pennant(p, me.at, me.was.w);
    col = mix(col, u.lf.rgb * vec3(0.3, 0.26, 0.22), pn.x);
    col = mix(col, (u.lf.rgb * 0.85 + u.lb.rgb * 0.5) * me.col.rgb, pn.y);
    // the pennants of the dispatches brought whole today: bunting on a cord along the parapet, one more each
    // time (blue, white and red in turn), up to a dozen
    let n = min(u.tally.x, 12.0);
    let ppx = max(u.ppp, 1.0);
    let x0 = u.lr.w + fw * 0.04;
    let x1 = u.lr.w + fw * 0.96;
    let cy = u.size.y - fw * 0.15;
    let tc = (p.x - x0) / (x1 - x0);
    if (tc > 0.0 && tc < 1.0) {
      let cord_y = cy + sin(tc * PI) * fw * 0.025;
      let cord = 1.0 - smoothstep(0.5, 1.3, abs(p.y - cord_y) / ppx);
      col = mix(col, u.lf.rgb * vec3(0.3, 0.26, 0.22), cord * 0.85);
      let slot = tc * 12.0;
      let idx = floor(slot);
      if (idx < n - 0.5) {
        let fr = fract(slot);
        let below = p.y - cord_y;
        let flutter = sin(u.time * 3.0 + idx * 1.7) * 0.04;
        let half = 0.36;
        let tri = step(0.0, below) * step(below, fw * 0.05 * (1.0 - abs(fr - 0.5 - flutter) / half));
        let c3 = array<vec3<f32>, 3>(vec3(0.25, 0.32, 0.62), vec3(0.93, 0.9, 0.84), vec3(0.78, 0.22, 0.2));
        let pc = c3[u32(idx) % 3u];
        col = mix(col, u.lf.rgb * pc + u.lb.rgb * pc * 0.3, tri);
      }
    }
  }
  // the manipulator, nearest of all: the machine's model in walnut on the mast's foot, its pivots brass, a
  // ribbon of the reader's colour tied on its beam (lit a moment when they finish a signal)
  let hd = u.tw[5];
  if (hd.at.w > 0.5) {
    let m = machine(p, hd.at, hd.ang.xyz, 1.0);
    let grain = vnoise(vec2(dot(p - hd.at.xy, vec2(cos(hd.ang.x), -sin(hd.ang.x))) / hd.at.z * 3.0, 0.5));
    let wood = vec3(0.24, 0.15, 0.09) * (0.85 + 0.3 * grain) + vec3(0.12, 0.09, 0.05) * m.y;
    // its shadow on the field behind, thrown down and right by the skylight
    let sh = machine(p - vec2(0.12, 0.2) * hd.at.z, hd.at, hd.ang.xyz, 1.0).x;
    col = mix(col, col * 0.7, sh * (1.0 - m.x) * 0.45);
    // what lights it: the skylight by day; at night the light through the cloth behind it, which falls on the
    // model in the room as it falls on the floor, and the keeper's lamp beside it, warm
    let warm = vec3(1.0, 0.72, 0.4) * u.tally.y;
    let on = u.lf.rgb + u.lb.rgb * 0.55 + warm * 0.9;
    // and its edges caught against the bright cloth, as a cut piece before a back-lit scene is rimmed
    let inner = machine(p, hd.at, hd.ang.xyz, 0.7).x;
    let rim = clamp(m.x - inner, 0.0, 1.0);
    col = mix(col, on * wood * (1.0 + 0.8 * rim * min(u.tally.y + length(u.lb.rgb), 1.0)), m.x);
    let boss = 1.0 - smoothstep(0.17 * hd.at.z, 0.17 * hd.at.z + 1.2, length(p - hd.at.xy));
    col = mix(col, on * vec3(0.78, 0.6, 0.3), boss);
    // the ribbon: a short knot of cloth hanging from the beam's right quarter
    let dir = vec2(cos(hd.ang.x), -sin(hd.ang.x));
    let knot = hd.at.xy + dir * 1.1 * hd.at.z;
    let q = p - knot;
    let sway = sin(u.time * 2.3 + q.y / hd.at.z * 2.0) * 0.12 * hd.at.z * clamp(q.y / hd.at.z, 0.0, 1.0);
    let tail = step(0.0, q.y) * step(q.y, 1.5 * hd.at.z) * step(abs(q.x - sway - q.y * 0.15), 0.22 * hd.at.z * (1.0 - 0.4 * q.y / (1.5 * hd.at.z)));
    let blob = 1.0 - smoothstep(0.24 * hd.at.z, 0.24 * hd.at.z + 1.0, length(q));
    let rib = max(tail, blob);
    col = mix(col, (u.lf.rgb * 0.9 + u.lb.rgb * 0.4 + warm * 0.6) * hd.col.rgb * (1.0 + 0.6 * hd.col.w), rib);
  }
  // the hall turning between two tableaux: everything dims and comes back
  col *= 1.0 - u.tally.z;
  return vec4<f32>(clamp(col, vec3(0.0), vec3(1.0)), 1.0);
}
