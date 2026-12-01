// The Lumia's light forms (lumia.rs): each curtain is one bent aluminium reflector strip, lit by the lamp
// through the colour record, and what it throws on the screen is its caustic. The strip is cut into cells,
// SUB between two of its stations along (the score's points) and ACROSS across; every cell's light lands
// where the strip's slope sends it (`land`), and its brightness is the light it caught divided by the
// area it spreads over on the screen (the light-sheet way of drawing a caustic: where cells crowd the
// light piles up). A strip's cross-section is a lip curved so the light it throws folds back on itself at
// the curtain's foot: a bright, sharp lower border with its light thinning upward, as a fold caustic does.
// Hammered dimples along the strip bunch the light into rays; the two shafts that carry the strips turn
// at slightly different speeds, so the rays walk along the curtains and beat.
//
// A pulsating patch is a dimpled cone (as in the Luminar's): its light spread round a centre.

const NODES: u32 = 48u;
const FORMS: u32 = 16u;
const SUB: u32 = 8u;
const ACROSS: u32 = 18u;
const CELLS_ALONG: u32 = (NODES - 1u) * SUB;
const TRIS: u32 = CELLS_ALONG * ACROSS * 2u;
// the strip's lip begins a little behind its fold
const V0: f32 = -0.2;

struct U {
    screen: vec4f,   // aspect, target width px, target height px, time (s)
    lamp: vec4f,     // level, warmth, rays (0..1), shaft angle (radians)
    record: vec4f,   // red (0..1), pink scale, flood, forms in use
    lens: vec4f,     // per_height, tilt, unused, unused
    forms: array<vec4f, 48>,       // FORMS * 3
    nodes: array<vec4f, 1536>,     // FORMS * NODES * 2
};

@group(0) @binding(0) var<uniform> u: U;

struct VOut {
    @builtin(position) pos: vec4f,
    @location(0) light: vec3f,
};

struct Node {
    foot: vec2f,
    top: vec2f,
    mid: vec2f,
    bright: f32,
    h0: f32,
};

fn node(f: u32, i: i32) -> Node {
    let k = f * NODES * 2u + u32(clamp(i, 0, i32(NODES) - 1)) * 2u;
    let a = u.nodes[k];
    let b = u.nodes[k + 1u];
    return Node(a.xy, a.zw, b.xy, b.z, b.w);
}

fn cr(p0: vec2f, p1: vec2f, p2: vec2f, p3: vec2f, t: f32) -> vec2f {
    let t2 = t * t;
    let t3 = t2 * t;
    return 0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
}

fn cr1(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    return cr(vec2f(p0, 0.0), vec2f(p1, 0.0), vec2f(p2, 0.0), vec2f(p3, 0.0), t).x;
}

// The dimples: how far, in kilometres along the strip, the light at `s` km is pushed sideways.
fn dimples(s: f32, seed: f32) -> f32 {
    let a = u.lamp.w;          // the first shaft
    let b = u.lamp.w * 1.09;   // the second, a little faster
    // the hammer fell unevenly: stretches of the strip are dimpled close and hard, others barely, so the
    // rays come in clumps and gaps rather than a comb
    let close = 0.5 + 0.5 * sin(s * 0.043 + seed * 7.1 + 0.15 * a);
    let hard = 0.35 + 0.65 * close * close;
    return hard * (1.9 * sin(s * 0.69 + seed * 1.7 + a + 0.8 * sin(s * 0.11 + seed))
        + 2.7 * sin(s * 0.37 + seed * 3.1 - b + 1.3 * sin(s * 0.057 - seed)))
        + 4.2 * sin(s * 0.203 + seed * 5.3 + 0.5 * a)
        + 6.0 * sin(s * 0.097 + seed * 2.3 - 0.4 * b);
}

struct Landed {
    at: vec2f,
    weight: f32,
    h: f32,
    h0: f32,
    // how much of nitrogen's pink this part of the lip carries (0..1)
    pink: f32,
};

// Where the light of the curtain strip `f` at (along `x` in stations, across `v`) lands, how much light that
// part of the strip catches, and the height in the sky it stands for.
fn land_curtain(f: u32, x: f32, v: f32) -> Landed {
    let fa = u.forms[f * 3u];
    let fb = u.forms[f * 3u + 1u];
    let i = i32(floor(x));
    let t = x - f32(i);
    let n0 = node(f, i - 1);
    let n1 = node(f, i);
    let n2 = node(f, i + 1);
    let n3 = node(f, i + 2);
    let foot = cr(n0.foot, n1.foot, n2.foot, n3.foot, t);
    let top = cr(n0.top, n1.top, n2.top, n3.top, t);
    let mid = cr(n0.mid, n1.mid, n2.mid, n3.mid, t);
    let bright = max(cr1(n0.bright, n1.bright, n2.bright, n3.bright, t), 0.0);
    let h0 = mix(n1.h0, n2.h0, t);
    // the lip: the light piles up at v = 0, the curtain's foot, and thins upward; the strip's edge behind
    // the lip (v < 0) is rolled the other way, so a little light spills below the foot and dies away: a
    // projected edge, never a cut one
    let g = max(v, 0.0) * max(v, 0.0);
    let k = max(-v, 0.0) / -V0;
    let c = 2.0 * mid - 0.5 * (foot + top);
    var at = (1.0 - g) * (1.0 - g) * foot + 2.0 * g * (1.0 - g) * c + g * g * top;
    // ray by ray the strip's edges are worn unevenly: one ray spills further below the foot, another
    // reaches higher before it thins away (two slow waves along the strip, not in step with the rays)
    let s_km = x * fa.w;
    let wear_lo = 0.5 + 0.5 * sin(s_km * 0.23 + fa.z * 2.9 + 0.6 * sin(s_km * 0.061 + fa.z));
    let wear_hi = 0.5 + 0.5 * sin(s_km * 0.17 - fa.z * 1.3 + 0.8 * sin(s_km * 0.047 - fa.z * 2.0));
    at += (foot - mid) * 0.36 * k * (0.35 + 1.3 * wear_lo);
    // the dimples push the light along the curtain, the same at every height: rays along the field
    // the strip's direction here, by central differences, so it never vanishes at the strip's ends
    let along = 0.5 * mix(n2.foot - n0.foot, n3.foot - n1.foot, t);
    let len = max(length(along), 1e-5);
    let km = fa.w;
    let push = dimples(x * km, fa.z) * u.lamp.z * fb.z * (len / km);
    at += along / len * push;
    // the lamp's beam is brightest at the lip and thins across the strip; the part behind the fold is dim
    // the diaphragm is a ragged mask: along the strip the light gathers in folds with true black between
    let fold = 0.5 + 0.3 * sin(s_km * 0.021 + g * 1.8 + fa.z * 4.3 + 0.08 * u.lamp.w)
        + 0.25 * sin(s_km * 0.031 - g * 2.6 - fa.z * 2.1 - 0.05 * u.lamp.w);
    var w = exp(-1.6 * g) * bright * fa.y * mix(0.1, 1.0, smoothstep(-0.05, 0.9, fold));
    // the lip is soft: Wilfred's edges are felt, not drawn
    w *= 0.4 + 0.6 * smoothstep(0.0, 0.16, g);
    // the spill below the foot, and the strip's far edge rounded off, so no curtain ends in a line
    w *= pow(1.0 - k, 3.0);
    let reach = 0.55 + 0.45 * wear_hi;
    w *= 1.0 - smoothstep(reach - 0.45, reach, g);
    // flaming: a wave of light running up the rays
    if fb.y >= 0.0 {
        w *= 0.5 + 2.8 * exp(-sq2((g - fb.y) / 0.1));
    }
    // in a storm the harder electrons reach lower: the strip's lip is painted for the nitrogen below
    // and only some stretches of the lip go pink, where the hardest electrons happen to fall
    let pinkish = smoothstep(0.35, 0.85, 0.5 + 0.5 * sin(s_km * 0.11 + fa.z * 5.0 - 0.1 * u.lamp.w));
    let hem = fb.x * u.record.y * 10.0 * pinkish;
    let h = (h0 - hem) + (fb.w - h0 + hem) * g - 7.0 * k;
    return Landed(at, w, h, h0, fb.x * pinkish);
}

fn land_patch(f: u32, x: f32, v: f32) -> Landed {
    let fa = u.forms[f * 3u];
    let fb = u.forms[f * 3u + 1u];
    let fc = u.forms[f * 3u + 2u];
    let th = 6.2831853 * x / f32(NODES - 1u);
    let seed = fa.z;
    // a patch is a few degrees of sky, irregular, with an edge: lobes of several sizes, evenly lit inside
    let wob = 1.0 + 0.3 * sin(2.0 * th + seed) + 0.18 * sin(3.0 * th + 2.0 * seed + u.lamp.w * 0.3)
        + 0.1 * sin(7.0 * th + seed * 3.0) + 0.05 * sin(13.0 * th - seed);
    let vv = clamp(v, 0.0, 1.0);
    let r = sqrt(vv) * wob;
    let at = fb.xy + r * (cos(th) * fb.zw + sin(th) * fc.xy);
    // brighter in streaks inside, as the patches are seen to be textured, not flat
    let w = fa.y * (1.0 - smoothstep(0.82, 1.0, vv)) * (0.6 + 0.25 * vv + 0.25 * sin(th * 4.0 + vv * 7.0 + seed));
    return Landed(at, w, 108.0, 105.0, 0.0);
}

fn land(f: u32, x: f32, v: f32) -> Landed {
    if u.forms[f * 3u].x > 0.5 {
        return land_patch(f, x, v);
    }
    return land_curtain(f, x, v);
}

// The colour record: painted in bands by height, as the light of the sky is (SOURCES.md): oxygen's green
// from the lower border to about 200 km, oxygen's red above, and in a strong storm nitrogen's pink at the hem.
fn record(h: f32, h0: f32, pinkness: f32, at: vec2f) -> vec3f {
    let green = smoothstep(h0 - 9.0, h0 - 1.0, h) * (1.0 - smoothstep(170.0, 240.0, h));
    let red = u.record.x * smoothstep(165.0, 225.0, h) * 1.3;
    let pink = pinkness * u.record.y * smoothstep(h0 - 14.0, h0 - 8.0, h) * (1.0 - smoothstep(h0 - 3.0, h0 + 3.0, h));
    // the record is painted by hand: its green leans yellow here and blue there, and turns with the shafts
    let brush = 0.5 + 0.5 * sin(at.x * 4.3 + at.y * 2.1 + u.lamp.w * 0.45) * sin(at.x * 1.7 - u.lamp.w * 0.2 + 1.0);
    let tint = mix(vec3f(0.42, 1.0, 0.36), vec3f(0.22, 1.0, 0.64), brush);
    return green * tint + red * vec3f(1.0, 0.1, 0.17) + pink * vec3f(1.0, 0.3, 0.62) * 0.8;
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VOut {
    var o: VOut;
    o.pos = vec4f(2.0, 2.0, 0.0, 1.0);
    o.light = vec3f(0.0);
    let tri = vi / 3u;
    let corner = vi % 3u;
    let f = tri / TRIS;
    if f >= u32(u.record.w) || f >= FORMS {
        return o;
    }
    let lt = tri % TRIS;
    let cell = lt / 2u;
    let second = lt % 2u;
    let ci = cell / ACROSS;
    let cj = cell % ACROSS;
    // the triangle's three corners in cells: (0,0) (1,0) (0,1), or (1,0) (1,1) (0,1)
    var c0 = vec2u(ci, cj);
    var c1 = vec2u(ci + 1u, cj);
    var c2 = vec2u(ci, cj + 1u);
    if second == 1u {
        c0 = vec2u(ci + 1u, cj);
        c1 = vec2u(ci + 1u, cj + 1u);
        c2 = vec2u(ci, cj + 1u);
    }
    let dx = 1.0 / f32(SUB);
    let dv = (1.0 - V0) / f32(ACROSS);
    let a = land(f, f32(c0.x) * dx, V0 + f32(c0.y) * dv);
    let b = land(f, f32(c1.x) * dx, V0 + f32(c1.y) * dv);
    let c = land(f, f32(c2.x) * dx, V0 + f32(c2.y) * dv);
    // the light the cells caught over the area it lands on (screen heights²)
    let e1 = b.at - a.at;
    let e2 = c.at - a.at;
    let area = abs(e1.x * e2.y - e1.y * e2.x);
    let caught = 0.5 * dx * dv;
    let caustic = min(caught / max(area, 1e-9), 110.0) * 0.0011;
    // a triangle thinner than a pixel would slip between the pixels' centres and leave the light dashed:
    // each is grown a pixel outward from its middle and its light thinned by as much, so none is lost
    let px = u.screen.z;
    let mid = (a.at + b.at + c.at) / 3.0;
    let longest = max(max(length(e1), length(e2)), length(c.at - b.at)) * px;
    let thin = 2.0 * area * px * px / max(longest, 1e-6);
    let grow = clamp(1.2 - thin, 0.0, 0.8) / px;
    let pa = a.at + normalize(a.at - mid + vec2f(1e-7, 0.0)) * grow;
    let pb = b.at + normalize(b.at - mid + vec2f(0.0, 1e-7)) * grow;
    let pc = c.at + normalize(c.at - mid + vec2f(-1e-7, 0.0)) * grow;
    let g1 = pb - pa;
    let g2 = pc - pa;
    let grown = abs(g1.x * g2.y - g1.y * g2.x);
    let thinned = area / max(grown, 1e-12);
    var me = a;
    var at = pa;
    if corner == 1u {
        me = b;
        at = pb;
    } else if corner == 2u {
        me = c;
        at = pc;
    }
    let p = vec2f(at.x / u.screen.x, at.y);
    o.pos = vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    let gain = caustic * thinned;
    o.light = record(me.h, me.h0, me.pink, me.at) * me.weight * gain * u.lamp.x;
    if u.forms[f * 3u].x > 0.5 {
        o.light = vec3f(0.3, 1.0, 0.55) * me.weight * gain * u.lamp.x;
    }
    return o;
}

@fragment
fn fs_main(i: VOut) -> @location(0) vec4f {
    return vec4f(i.light, 1.0);
}

// a square by hand: Metal's pow() of a negative base is NaN
fn sq2(x: f32) -> f32 {
    return x * x;
}
