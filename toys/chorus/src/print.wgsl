// The Kinemacolor projection: two black-and-white records of the scene, the one exposed through the red filter
// and the next, a thirty-second of a second later, through the green, each thrown through its own filter onto
// the screen and added there. No colour is on the film: each record is grey silver with its own grain, its own
// weave in the gate and its own flicker of the arc; whatever moved between the two exposures stands apart in
// red and green. Neither filter passes blue, so the sea is dark and white is a warm cream.

struct P {
    size: vec4f,  // the target's width, height (pixels), the records' scale, the seconds
    wr: vec4f,    // the red record: its weave (record pixels) x, y, its flicker, its grain seed
    wg: vec4f,    // the green record: the same
    out: vec4f,   // x 1 if the target is sRGB (write linear light), y the shutter's soft flicker
};

@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var red: texture_2d<f32>;
@group(0) @binding(2) var green: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

@vertex fn vs_main(@builtin(vertex_index) id: u32) -> @builtin(position) vec4f {
    let q = vec2f(select(-1.0, 3.0, id == 1u), select(-1.0, 3.0, id == 2u));
    return vec4f(q, 0.0, 1.0);
}

fn hash2(q: vec2f) -> f32 {
    var p3 = fract(vec3f(q.x, q.y, q.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

// silver grain: clumps a little over a record pixel, a fresh pattern every exposure
fn grain(at: vec2f, seed: f32) -> f32 {
    let c = at / 1.3 + vec2f(seed * 37.1, seed * 11.7);
    let i = floor(c);
    let f = c - i;
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash2(i);
    let b = hash2(i + vec2f(1.0, 0.0));
    let cc = hash2(i + vec2f(0.0, 1.0));
    let d = hash2(i + vec2f(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(cc, d, u.x), u.y) - 0.5;
}

// a speck of dust on one record: a dark fleck a few pixels across, now and then
fn dust(at: vec2f, seed: f32) -> f32 {
    let cell = floor(at / 24.0);
    let h = hash2(cell + vec2f(seed * 13.0, seed * 7.0));
    if (h < 0.9992) {
        return 0.0;
    }
    let c = (cell + vec2f(hash2(cell + 3.1), hash2(cell + 5.7))) * 24.0;
    let r = 1.0 + 2.5 * hash2(cell + 9.3);
    return 1.0 - smoothstep(r * 0.6, r, length(at - c));
}

// the record's silver: a soft toe and shoulder
fn silver(x: f32) -> f32 {
    let v = max(x, 0.0);
    return (1.0 - exp(-1.8 * v)) / (1.0 - exp(-1.8));
}

fn record(tex: texture_2d<f32>, at: vec2f, w: vec4f, filt: vec3f) -> f32 {
    let dim = vec2f(textureDimensions(tex));
    let uv = (at + w.xy) / dim;
    let c = textureSampleLevel(tex, samp, uv, 0.0).rgb;
    // the positive print's own contrast over the negative's
    var v = pow(silver(dot(c, filt)), 1.4);
    // the print's base never quite clear: a little light even through the blackest silver, grain and all
    v = (0.035 + 0.965 * v) * w.z;
    v *= 1.0 + 0.2 * grain(at, w.w) * (0.6 + v);
    // dust on the print stops light; a fleck of dirt on the negative lets it through
    v *= 1.0 - 0.85 * dust(at, w.w);
    v += 0.7 * dust(at + vec2f(311.0, 97.0), w.w + 0.5);
    return clamp(v, 0.0, 1.2);
}

fn to_linear(c: vec3f) -> vec3f {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3f(2.4));
    return select(hi, lo, c <= vec3f(0.04045));
}

@fragment fn fs_main(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let at = pos.xy * p.size.z;
    // the filters as the emulsion saw through them: the red-orange passes red and some yellow; the green
    // passes green and the blue-green
    let r = record(red, at, p.wr, vec3f(0.92, 0.10, 0.0));
    let g = record(green, at, p.wg, vec3f(0.02, 0.88, 0.16));
    // the two lights on the screen: the red filter's orange-red, the green filter's blue-green
    var col = r * vec3f(1.0, 0.26, 0.10) + g * vec3f(0.02, 0.74, 0.72);
    // the arc's light hotter in the middle of the screen
    let uv = pos.xy / p.size.xy - 0.5;
    col *= (1.06 - 0.42 * dot(uv, uv)) * p.out.y;
    col = clamp(col, vec3f(0.0), vec3f(1.0));
    if (p.out.x > 0.5) {
        col = to_linear(col);
    }
    return vec4f(col, 1.0);
}
