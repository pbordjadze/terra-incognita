// The lantern: the slide (slide.wgsl) lit from behind by a limelight, through the condenser and the
// objective onto a screen in a dark hall, and the toys' lights, pricked through and backed with chips
// of coloured glass, burning in it. Everything here is light: it is added up in linear light and only
// written out as the screen's sRGB at the end.

@group(0) @binding(0) var slideTex: texture_2d<f32>;
@group(0) @binding(1) var holesTex: texture_2d<f32>;
@group(0) @binding(2) var linS: sampler;

struct Lamp {
    a: vec4f,    // seconds, the flame's flicker (0 still), the dissolver (1 open), Reduce Motion
    sun: vec4f,
    b: vec4f,    // the aperture's radius (points), -, the toys' lights' strength, -
    c: vec4f,    // the field's centre (points), pixels a point, the screen's lift (0..1, dark mode 0)
};
@group(0) @binding(3) var<uniform> L: Lamp;

struct VO { @builtin(position) pos: vec4f, @location(0) uv: vec2f };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
    let p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0))[vi];
    var o: VO; o.pos = vec4f(p, 0.0, 1.0); o.uv = vec2f((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash(p: vec2f) -> f32 {
    var p3 = fract(vec3f(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}
fn vn(p: vec2f) -> f32 {
    let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), u.x), u.y);
}
fn to_srgb(c: vec3f) -> vec3f {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3f(1e-6)), vec3f(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3f(0.0031308));
}
fn from_srgb(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

// the limelight: lime brought to white heat by the oxy-hydrogen flame, a warm white
const LIME = vec3f(1.0, 0.86, 0.66);

@fragment fn fs_main(in: VO) -> @location(0) vec4f {
    let dims = vec2f(textureDimensions(slideTex));
    let pix = in.uv * dims;
    let k = L.c.z;
    let ctr = L.c.xy * k;
    let Ra = L.b.x * k;                                   // the aperture's radius, pixels
    let off = pix - ctr;
    let r = length(off) / Ra;                             // 1 at the field's edge
    let dir = off / max(length(off), 1e-3);
    // the objective: sharp in the middle, softening toward the field's edge (a single landscape lens
    // of the 1850s has a curved field), and a little lateral colour there (red out, blue in)
    let blur = (0.3 + 1.3 * pow(clamp(r, 0.0, 1.2), 3.0)) * k;
    let ca = 0.0028 * r * r * Ra;
    var s = vec3f(0.0);
    let taps = 12;
    for (var i = 0; i < taps; i++) {
        let a = f32(i) * 2.39996 + 0.5;                   // golden-angle spiral
        let rad = blur * sqrt((f32(i) + 0.5) / f32(taps));
        let o = vec2f(cos(a), sin(a)) * rad;
        let pr = (pix + o + dir * ca) / dims;
        let pg = (pix + o) / dims;
        let pb = (pix + o - dir * ca) / dims;
        s += vec3f(textureSampleLevel(slideTex, linS, pr, 0.0).r,
                   textureSampleLevel(slideTex, linS, pg, 0.0).g,
                   textureSampleLevel(slideTex, linS, pb, 0.0).b);
    }
    s /= f32(taps);
    // the condenser's field: brightest at the middle, falling off toward its rim, and the rim itself
    // soft (the circle of light the lantern throws), a faint coloured fringe at it
    let fall = 1.0 - 0.55 * r * r;
    let rim = 1.0 - smoothstep(0.975, 1.0, r);
    let fringe = vec3f(smoothstep(1.02, 0.975, r), smoothstep(1.0, 0.97, r), smoothstep(0.985, 0.955, r));
    var field = LIME * fall * mix(vec3f(rim), fringe * rim, 0.25);
    // the flame: a limelight burns steadily, its hiss constant, the lime's spot creeping as it pits
    let tt = L.a.x;
    let fl = L.a.y * (0.012 * (vn(vec2f(tt * 9.0, 0.3)) - 0.5) + 0.02 * (vn(vec2f(tt * 0.7, 4.1)) - 0.5));
    field *= 1.0 + fl;
    // the dissolver closing: the lanternist's shutter dims the view when a card is up
    field *= L.a.z;
    var col = s * field;
    // the screen: a wetted calico sheet, its weave just visible where the light is strong
    let wv = (sin(pix.x / k * 2.4) * sin(pix.y / k * 2.4)) * 0.5 + 0.5;
    let slub = vn(pix / k * vec2f(0.35, 2.0)) * 0.6 + vn(pix / k * vec2f(2.0, 0.35)) * 0.4;
    col *= 0.97 + 0.04 * wv + 0.03 * (slub - 0.5);
    // the toys' lights: holes pricked through the slide, backed with coloured glass; the hole's light
    // spills into a halo on the wet screen (the halo is painted with the hole: doors.rs)
    let h = textureSampleLevel(holesTex, linS, in.uv, 0.0);
    let hl = from_srgb(h.rgb);
    // a hole's bloom is its own light, scattered in the lens and on the screen: the holes read again
    // on three rings round each pixel, nearer counting more (no halo is painted round a hole)
    var bloom = vec3f(0.0);
    let rings = array<vec3f, 3>(vec3f(2.0, 8.0, 0.30), vec3f(4.5, 12.0, 0.16), vec3f(8.0, 16.0, 0.07));
    for (var j = 0; j < 3; j++) {
        let rg = rings[j];
        let n = i32(rg.y);
        for (var q = 0; q < n; q++) {
            let a = (f32(q) + 0.5 * f32(j)) / rg.y * 6.2832;
            let o = vec2f(cos(a), sin(a)) * rg.x * k / dims;
            bloom += from_srgb(textureSampleLevel(holesTex, linS, in.uv + o, 0.0).rgb) * rg.z / rg.y;
        }
    }
    col = col * (1.0 - 0.9 * h.a) + (hl * 2.2 + bloom * 3.0) * LIME * L.b.z;
    // the hall: no light outside the beam (the phone's black is the hall's)
    // and a filmic shoulder, so the lime's white through bare glass doesn't clip flat
    col = col * 1.25;
    col = col / (1.0 + 0.32 * col);
    // dither a part in 255 so the black's long gradients don't band
    let tri = hash(pix) + hash(pix * 1.37 + 41.0) - 1.0;
    return vec4f(to_srgb(col) + vec3f(tri / 255.0), 1.0);
}
