// The Lumia's screen (lumia.rs): the forms' light falls on the back of a frosted-glass screen and is seen
// through it, soft. The glass spreads each point of light into a little halo and a wide faint one (`blur`,
// done small and twice), and the composite (`fs_main`) adds them back to the sharp light, warmed or cooled
// by the lamp's rheostat (a dimmed tungsten filament burns redder), lit faintly from below by the
// ultramarine flood lamp, and darkened at the bottom by the cut card of the far shore's spruce and the
// rippled mirror of the lake (the bay of Great Slave Lake, open water in autumn) that holds the sky upside
// down. The frosted glass has a grain of its own.

struct U {
    screen: vec4f,   // aspect, target width px, target height px, time (s)
    lamp: vec4f,     // level, warmth, rays, shaft angle
    record: vec4f,   // red, pink, flood, forms
    lens: vec4f,     // per_height, tilt, unused, unused
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var sharp: texture_2d<f32>;
@group(0) @binding(3) var near: texture_2d<f32>;
@group(0) @binding(4) var far: texture_2d<f32>;

struct VOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VOut {
    var o: VOut;
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    o.pos = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2f(p.x, 1.0 - p.y);
    return o;
}

fn hash(p: vec2f) -> f32 {
    let q = fract(p * vec2f(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

// The horizon's height on the screen at `x` (view.rs `horizon_at`: the fisheye bends it down at the sides).
fn horizon(x: f32) -> f32 {
    let per = u.lens.x;
    let tilt = u.lens.y;
    let half = u.screen.x * 0.5;
    var lo = -1.5;
    var hi = 1.5;
    var y = 0.0;
    for (var k = 0; k < 14; k++) {
        let f = 0.5 * (lo + hi);
        let d = vec2f(sin(f), cos(f));
        let th = acos(clamp(d.y * cos(tilt), -1.0, 1.0));
        let a = d.x;
        let b = -d.y * sin(tilt);
        let r = max(length(vec2f(a, b)), 1e-6);
        let k2 = th / per;
        let sx = half + a / r * k2;
        y = 0.5 - b / r * k2;
        if sx < x {
            lo = f;
        } else {
            hi = f;
        }
    }
    return y;
}

// One black spruce of height `h` standing at (`cx`, `base`), as the cut card has it: a narrow spire, its
// short branches drooping from the trunk, each side's own (so the tree is never symmetric), their
// lengths random and clumped, with bare stretches between; near the top a dense club of branches, then a
// bare needle tip. Returns how much of `p` it covers; `edge` is the card's softness.
fn tree(p: vec2f, cx: f32, base: f32, h: f32, id: f32, edge: f32) -> f32 {
    let lean = (hash(vec2f(id, 8.8)) - 0.5) * 0.06 * h;
    let rel = (base - p.y) / h;
    if rel <= -0.05 || rel >= 1.0 {
        return 0.0;
    }
    let x = p.x - cx - lean * max(rel, 0.0);
    let dx = abs(x);
    let w = min(h * 0.16, 0.05);
    if dx > w + edge {
        return 0.0;
    }
    // the trunk, tapering to the tip
    var cover = smoothstep(edge, -edge, dx - (h * 0.009 * (1.0 - rel) + 0.0006));
    let side = select(-1.0, 1.0, x > 0.0);
    let r1 = hash(vec2f(id, 3.7));
    let n = (8.0 + 7.0 * r1) * max(1.0, pow(h / 0.04, 0.7));
    let tier = floor(rel * n);
    // a branch droops below its root, so a point may be under a branch rooted a few tiers above it
    let reach = i32(clamp(0.9 * w * n / h, 1.0, 9.0));
    for (var j = -1; j <= reach; j++) {
        let b = tier + f32(j);
        let hb = hash(vec2f(id * 1.37 + b * 0.71, side * 3.1 + 5.1));
        let root = (b + 0.5 + 0.7 * (hash(vec2f(b, id + side)) - 0.5)) / n;
        if root <= 0.02 || root >= 0.97 {
            continue;
        }
        // runs of long branches, then bare stretches
        let clump = smoothstep(0.25, 0.75, hash(vec2f(id * 2.1 + floor(b / 5.0) + side * 1.7, 6.3)));
        var len = w * pow(1.0 - root, 1.05) * (0.3 + 0.8 * hb) * (0.35 + 0.65 * clump);
        // the club near the top: short, crowded, bushy
        len *= 1.0 + 1.1 * exp(-sq2((root - 0.84) / 0.05)) * (0.5 + hb);
        len *= 1.0 - 0.85 * smoothstep(0.9, 0.95, root);
        let uu = dx / max(len, 1e-5);
        if uu > 1.0 {
            continue;
        }
        let droop = (0.45 + 0.6 * hash(vec2f(b, id * 3.3 + side))) * len;
        let yc = base - root * h + droop * pow(uu, 1.7);
        let th = max((h / n) * (1.5 - 1.1 * uu), edge * 1.6);
        cover = max(cover, smoothstep(edge, -edge, abs(p.y - yc) - th * 0.5));
    }
    return cover;
}

// The cut card's far shore: a low, uneven line of forest along the lake's flat far edge, kilometres off,
// so no branch shows: a ragged canopy, thicker here and thinner there, with crowns standing out of it as
// little uneven spires, some in pairs, some leaning.
fn spruce(p: vec2f, hz: f32) -> f32 {
    let canopy = 0.002 + 0.006 * lumpy(vec2f(p.x * 9.0, 2.0)) + 0.002 * hash(vec2f(floor(p.x * 400.0), 1.0));
    var dark = smoothstep(hz - canopy - 0.0007, hz - canopy + 0.0007, p.y)
        * (1.0 - smoothstep(hz + 0.004, hz + 0.006, p.y));
    let spacing = 0.0037;
    let nn = floor(p.x / spacing);
    for (var k = -2; k <= 2; k++) {
        let id = nn + f32(k);
        let r1 = hash(vec2f(id, 3.7));
        let r2 = hash(vec2f(id, 9.1));
        if r2 < 0.25 {
            continue;
        }
        let h = 0.004 + 0.013 * r1 * r1 + canopy;
        let cx = (id + 0.5 + 0.9 * (r2 - 0.5)) * spacing;
        let rel = (hz - p.y) / h;
        if rel > 0.0 && rel < 1.0 {
            let lean = (r2 - 0.6) * 0.3 * h * rel;
            // a narrow spire with a ragged edge, a knot of crown near the top
            let rag = hash(vec2f(id, floor(rel * 9.0)));
            var half = h * 0.12 * pow(1.0 - rel, 0.9) * (0.55 + 0.6 * rag);
            half += h * 0.035 * exp(-sq2((rel - 0.82) / 0.07));
            dark = max(dark, smoothstep(half + 0.0007, half - 0.0007, abs(p.x - cx - lean)));
        }
    }
    return dark;
}

// The near shore, a second card in front: a rounded outcrop of the Canadian Shield's bare rock on the left,
// and on it a few tall black spruce close by, their tops high in the sky.
fn rock_top(x: f32) -> f32 {
    return 1.0 - 0.21 * exp(-sq2((x + 0.02) / 0.2)) - 0.012 * sin(x * 37.0) * exp(-x * 6.0)
        - 0.008 * sin(x * 91.0 + 1.3);
}

fn near_shore(p: vec2f) -> f32 {
    var dark = smoothstep(rock_top(p.x) - 0.002, rock_top(p.x) + 0.002, p.y);
    let xs = array<f32, 5>(0.04, 0.097, 0.128, 0.19, 0.008);
    let hs = array<f32, 5>(0.52, 0.33, 0.24, 0.13, 0.36);
    for (var k = 0; k < 5; k++) {
        let cx = xs[k];
        dark = max(dark, tree(p, cx, rock_top(cx) + 0.01, hs[k], 40.0 + f32(k), 0.0012));
    }
    return dark;
}

// A slow lumpy field over the screen: the frosted glass is ground unevenly, so its diffusion and the
// colour of its halo wander.
fn lumpy(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2f(1.0, 0.0));
    let c = hash(i + vec2f(0.0, 1.0));
    let d = hash(i + vec2f(1.0, 1.0));
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

fn sky_light(uv: vec2f) -> vec3f {
    let s = textureSampleLevel(sharp, samp, uv, 0.0).rgb;
    let n = textureSampleLevel(near, samp, uv, 0.0).rgb;
    let f = textureSampleLevel(far, samp, uv, 0.0).rgb;
    // the glass ground unevenly: here the halo is wide, there the light comes through nearer sharp
    let q = vec2f(uv.x * u.screen.x, uv.y);
    let ground = lumpy(q * 5.0 + vec2f(0.0, u.screen.w * 0.03)) * 0.65 + lumpy(q * 13.0) * 0.35;
    // and its wide halo bleeds warm on one side of a form and cool on the other
    let bleed = lumpy(q * 3.0 - vec2f(u.screen.w * 0.02, 0.0));
    let halo = f * mix(vec3f(1.15, 0.92, 0.78), vec3f(0.8, 0.98, 1.2), bleed);
    // and the room's air and the glass together carry a faint wash far from every form, so the dark
    // between two curtains is dim sky, never a black slot
    var wash = vec3f(0.0);
    for (var k = 0; k < 8; k++) {
        let a = f32(k) * 0.785 + 0.4;
        let o = vec2f(cos(a) / u.screen.x, sin(a)) * select(0.07, 0.15, k % 2 == 1);
        wash += textureSampleLevel(far, samp, uv + o, 0.0).rgb;
    }
    return s * 0.06 * ground + n * mix(0.85, 1.45, ground) + halo * mix(1.1, 0.55, ground) + wash * 0.03;
}

// A tungsten lamp turned down burns redder (the rheostat's colour), turned up whiter.
fn lamp_tint() -> vec3f {
    let warm = u.lamp.y;
    return mix(vec3f(1.0, 1.0, 1.0), vec3f(1.12, 0.92, 0.7), warm);
}

@fragment
fn fs_main(i: VOut) -> @location(0) vec4f {
    let p = vec2f(i.uv.x * u.screen.x, i.uv.y);
    let hz = horizon(p.x);
    let t = u.screen.w;
    var light: vec3f;
    var trees = 0.0;
    if p.y <= hz {
        light = sky_light(i.uv);
        // low in the north the sky is never black: the aurora's light scattered in the air, and airglow
        light += vec3f(0.0035, 0.006, 0.0075) * exp(-(hz - p.y) / 0.07) * (0.6 + 0.6 * u.record.z);
        trees = spruce(p, hz);
    } else {
        // the lake: dark water, the sky in it only as a broken shimmer of short horizontal strokes under
        // the bright curtains, the strokes crowding and thinning toward the far shore
        let depth = p.y - hz;
        let ph = 0.9 / (depth + 0.012) + t * 0.5;
        let wob = sin(ph + p.x * 40.0) * 0.6 + sin(ph * 1.7 - p.x * 23.0 + t * 0.4) * 0.4;
        let mirrored = vec2f(p.x + wob * 0.012 * (0.3 + depth * 6.0), 2.0 * hz - p.y);
        let muv = vec2f(mirrored.x / u.screen.x, clamp(mirrored.y, 0.0, 1.0));
        let strokes = smoothstep(0.55, 0.85, lumpy(vec2f(p.x * 26.0 + t * 0.3, ph * 1.4)))
            * (0.6 + 0.4 * lumpy(vec2f(p.x * 70.0, ph * 3.0 - t)));
        light = sky_light(muv) * (0.015 + 0.3 * strokes) * exp(-depth * 18.0);
        trees = spruce(mirrored, hz) * 0.9 * exp(-depth * 30.0);
        light += vec3f(0.0001, 0.00015, 0.0003);
    }
    // the ultramarine flood lamp, faint, low on the screen
    let flood = exp(-sq2((p.y - hz) / 0.12)) * u.record.z * select(0.25, 1.0, p.y <= hz);
    light += vec3f(0.0006, 0.0008, 0.0034) * flood;
    light *= lamp_tint();
    light *= 1.0 - trees * 0.97;
    // the near shore's card, black against everything
    light *= 1.0 - near_shore(p) * 0.985;
    // the eye's response, then the display's
    var c = 1.0 - exp(-light * 1.5);
    let grain = (hash(i.pos.xy) - 0.5) * 0.035 + (hash(floor(i.pos.xy / 3.0) + 7.0) - 0.5) * 0.02;
    c *= 1.0 + grain;
    c = pow(max(c, vec3f(0.0)), vec3f(1.0 / 2.2));
    return vec4f(c, 1.0);
}

// a square by hand: Metal's pow() of a negative base is NaN
fn sq2(x: f32) -> f32 {
    return x * x;
}
