// Atelier Chess — procedural atmosphere shader.
// Every backdrop is painted in real time, so it stays crisp at any resolution.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

const PI: f32 = 3.14159265359;

struct BackdropSettings {
    time: f32,
    aspect: f32,
    scene: f32,
    previous_scene: f32,
    transition: f32,
    motion: f32,
    vignette: f32,
    gust: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> settings: BackdropSettings;

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p3 = p3 + dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + 33.33);
    return fract((vec2<f32>(p3.x, p3.x) + p3.yz) * p3.zy);
}

fn noise2(p_in: vec2<f32>) -> f32 {
    let i = floor(p_in);
    let f = fract(p_in);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var value = 0.0;
    var amplitude = 0.5;
    let rotation = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    for (var i = 0; i < 5; i = i + 1) {
        value = value + amplitude * noise2(p);
        p = rotation * p * 2.03;
        amplitude = amplitude * 0.5;
    }
    return value;
}

fn inv_smoothstep(low: f32, high: f32, x: f32) -> f32 {
    return 1.0 - smoothstep(low, high, x);
}

fn soft_mote_field(uv: vec2<f32>, time: f32, scale: vec2<f32>, seed: f32) -> f32 {
    let cells = uv * scale;
    let id = floor(cells);
    let f = fract(cells);
    let rnd = hash22(id + vec2<f32>(seed, seed * 1.71));
    let pos = vec2<f32>(0.12 + 0.76 * rnd.x, fract(rnd.y + time * 0.024));
    let d = length((f - pos) * vec2<f32>(1.0, 1.45));
    let on = step(0.64, hash21(id + vec2<f32>(seed + 4.3, 2.1)));
    let twinkle = 0.55 + 0.45 * sin(time * 0.55 + rnd.x * 31.0);
    return exp(-d * d * 240.0) * on * twinkle;
}

fn studio(uv: vec2<f32>, t: f32) -> vec3<f32> {
    let y = uv.y;
    var col = mix(vec3<f32>(0.72, 0.65, 0.55), vec3<f32>(0.43, 0.31, 0.21), smoothstep(0.0, 1.0, y));
    let drift = vec2<f32>(0.51 + sin(t * 0.085) * 0.014, 0.33 + cos(t * 0.070) * 0.010);
    let d = (uv - drift) * vec2<f32>(1.1, 1.0);
    let glow = exp(-dot(d, d) * 3.0);
    col = col + vec3<f32>(0.26, 0.18, 0.09) * glow;

    // Two very soft colour fields give the plaster a painterly life.
    let warm_field = exp(-dot((uv - vec2<f32>(0.20, 0.78)) * vec2<f32>(0.9, 1.35), (uv - vec2<f32>(0.20, 0.78)) * vec2<f32>(0.9, 1.35)) * 4.2);
    col = col + vec3<f32>(0.13, 0.055, 0.018) * warm_field * (0.55 + 0.15 * sin(t * 0.070));
    let cool_field = exp(-dot((uv - vec2<f32>(0.86, 0.22)) * vec2<f32>(1.0, 1.4), (uv - vec2<f32>(0.86, 0.22)) * vec2<f32>(1.0, 1.4)) * 3.6);
    col = col + vec3<f32>(0.018, 0.043, 0.040) * cool_field * (0.50 + 0.12 * cos(t * 0.060));

    // A soft diagonal bar of light, as if from a tall window.
    let shaft = exp(-pow((uv.x * 0.76 + uv.y * 0.44 - 0.40) / 0.10, 2.0));
    col = col + vec3<f32>(0.16, 0.13, 0.08) * shaft * inv_smoothstep(0.30, 0.90, uv.y) * 0.11;
    let window_shadow = exp(-pow((uv.x * 0.62 + uv.y * 0.78 - 0.86) / 0.18, 2.0));
    col = col * (1.0 - window_shadow * 0.055);
    let corner_warm = exp(-dot(uv - vec2<f32>(0.06, 0.92), uv - vec2<f32>(0.06, 0.92)) * 5.0);
    col = col + vec3<f32>(0.11, 0.055, 0.02) * corner_warm * 0.22;

    col = col + vec3<f32>(0.08, 0.07, 0.05) * inv_smoothstep(0.0, 0.55, y);
    let plaster = fbm(uv * vec2<f32>(5.0, 8.0) + vec2<f32>(t * 0.008, 0.0));
    col = col + (plaster - 0.5) * vec3<f32>(0.030, 0.024, 0.017);
    let dust = soft_mote_field(uv, t, vec2<f32>(16.0, 10.0), 3.0);
    col = col + vec3<f32>(0.22, 0.16, 0.09) * dust * 0.10;
    return col;
}

fn ridge_line(x: f32, seed: f32, base: f32, amplitude: f32) -> f32 {
    let n = fbm(vec2<f32>(x * 2.1 + seed, seed * 4.7)) * 0.68
        + fbm(vec2<f32>(x * 7.3 + seed * 2.3, seed * 8.1)) * 0.32;
    return base - amplitude * (n - 0.48) * 2.0;
}

fn alpine(uv: vec2<f32>, t: f32) -> vec3<f32> {
    let y = uv.y;
    let horizon = 0.60;
    var col = mix(vec3<f32>(0.075, 0.12, 0.18), vec3<f32>(0.78, 0.55, 0.37), smoothstep(0.0, horizon, y));
    col = mix(col, vec3<f32>(0.94, 0.72, 0.50), exp(-abs(y - horizon) * 11.0) * 0.35);

    // Sun and its soft halo.
    let sun_p = vec2<f32>(0.60 * settings.aspect, 0.525);
    let sun_d = length((vec2<f32>(uv.x * settings.aspect, uv.y) - sun_p) * vec2<f32>(1.0, 1.25));
    col = col + vec3<f32>(1.0, 0.62, 0.28) * exp(-sun_d * 5.2) * 0.38;
    col = mix(col, vec3<f32>(1.0, 0.92, 0.72), inv_smoothstep(0.010, 0.023, sun_d));

    // Thin, luminous clouds.
    let cloud_warp = fbm(vec2<f32>(uv.x * 2.2 + t * 0.030, y * 8.0));
    let cloud = smoothstep(0.50, 0.72, cloud_warp) * smoothstep(horizon - 0.01, 0.16, y);
    col = mix(col, vec3<f32>(0.90, 0.70, 0.55), cloud * 0.33);

    // Three ranges, the nearest one darkest.
    let r1 = ridge_line(uv.x, 1.7, 0.61, 0.115);
    let r2 = ridge_line(uv.x, 4.1, 0.70, 0.10);
    let r3 = ridge_line(uv.x, 8.3, 0.82, 0.075);
    let sun_side = smoothstep(0.25, 0.85, uv.x);

    if (y > r1) {
        col = mix(vec3<f32>(0.24, 0.29, 0.29), vec3<f32>(0.31, 0.35, 0.33), sun_side * 0.55);
        col = col + vec3<f32>(0.15, 0.12, 0.08) * inv_smoothstep(0.0, 0.010, abs(y - r1)) * sun_side;
    }
    if (y > r2) {
        col = mix(vec3<f32>(0.12, 0.18, 0.18), vec3<f32>(0.18, 0.22, 0.21), sun_side * 0.6);
        col = col + vec3<f32>(0.12, 0.11, 0.08) * inv_smoothstep(0.0, 0.009, abs(y - r2)) * sun_side;
    }
    if (y > r3) {
        col = mix(vec3<f32>(0.045, 0.080, 0.078), vec3<f32>(0.065, 0.105, 0.095), sun_side * 0.5);
    }

    // Drifting valley mist.
    let mist_band = exp(-pow((y - 0.665) / 0.065, 2.0));
    let mist_noise = fbm(vec2<f32>(uv.x * 2.6 + t * 0.040, y * 28.0));
    col = mix(col, vec3<f32>(0.78, 0.62, 0.48), mist_band * smoothstep(0.36, 0.72, mist_noise) * 0.34);

    // A quiet veil over the foreground.
    col = mix(col, vec3<f32>(0.055, 0.065, 0.060), smoothstep(0.88, 1.0, y) * 0.55);
    return col;
}

fn aurora(uv: vec2<f32>, t: f32) -> vec3<f32> {
    let y = uv.y;
    var col = mix(vec3<f32>(0.006, 0.012, 0.030), vec3<f32>(0.022, 0.062, 0.080), smoothstep(0.0, 0.74, y));
    col = col + vec3<f32>(0.025, 0.075, 0.065) * exp(-abs(y - 0.67) * 10.0);

    // Two quiet fields of stars.
    let cells = uv * vec2<f32>(230.0, 136.0);
    let id = floor(cells);
    let flake = fract(cells) - 0.5;
    let rnd = hash21(id);
    let on = step(0.982, rnd) * inv_smoothstep(0.0, 0.12, length(flake));
    let twinkle = 0.45 + 0.55 * sin(t * (0.30 + rnd * 1.1) + rnd * 42.0);
    col = col + vec3<f32>(0.72, 0.78, 0.72) * on * twinkle * 0.55;
    let cells2 = uv * vec2<f32>(72.0, 45.0) + 31.0;
    let id2 = floor(cells2);
    let f2 = fract(cells2) - 0.5;
    let rr = hash21(id2);
    col = col + vec3<f32>(0.50, 0.65, 0.62) * step(0.988, rr) * inv_smoothstep(0.0, 0.12, length(f2)) * (0.4 + 0.6 * sin(t * 0.22 + rr * 20.0));

    // A faint river of stars behind the curtains.
    let milky = fbm(vec2<f32>(uv.x * 2.2, y * 3.8) + vec2<f32>(t * 0.008, 0.0));
    col = col + vec3<f32>(0.035, 0.042, 0.060) * smoothstep(0.55, 0.82, milky) * inv_smoothstep(0.25, 0.68, y);

    // Aurora curtains: broad, luminous, and flowing rather than striped.
    for (var i = 0; i < 3; i = i + 1) {
        let fi = f32(i);
        let x = uv.x;
        let drift = sin(x * (2.4 + fi * 0.9) + t * 0.030 + fi * 2.1) * 0.045
            + sin(x * 5.7 - t * 0.022 + fi * 1.3) * 0.015;
        let base = 0.225 + fi * 0.075 + drift
            + 0.028 * fbm(vec2<f32>(x * 3.8 + t * 0.024, fi * 3.2 + 0.5));
        let width = 0.036 + fi * 0.014;
        let d = (y - base) / width;
        let body = exp(-d * d) * 1.35;
        let curtain_noise = fbm(vec2<f32>(x * 4.5 + t * 0.020, y * 1.8 + fi * 2.0));
        let rays = 0.55 + 0.45 * sin(x * (16.0 + fi * 5.0) + curtain_noise * 7.0 + fi * 1.7);
        let vertical = smoothstep(0.015, 0.16, y) * inv_smoothstep(0.56, 0.74, y);
        var tint = mix(vec3<f32>(0.12, 0.72, 0.44), vec3<f32>(0.24, 0.46, 0.78), smoothstep(base - 0.12, base + 0.10, y));
        if (i == 2) {
            tint = mix(vec3<f32>(0.36, 0.20, 0.62), vec3<f32>(0.12, 0.52, 0.52), smoothstep(base - 0.10, base + 0.08, y));
        }
        let glow = exp(-pow((y - base - width * 1.8) / (width * 3.2), 2.0)) * 0.18;
        col = col + tint * (body * rays * 0.30 + glow) * vertical * (1.0 - fi * 0.15);
    }

    // Distant mountain shape, with a hairline of aurora light.
    let ridge = 0.845 + sin(uv.x * 5.3 + 1.1) * 0.022 + sin(uv.x * 13.0 + 0.3) * 0.007;
    let edge = inv_smoothstep(0.0, 0.007, abs(y - ridge));
    if (y > ridge) {
        col = mix(vec3<f32>(0.010, 0.028, 0.030), vec3<f32>(0.018, 0.055, 0.052), smoothstep(0.2, 0.8, uv.x));
    }
    col = col + vec3<f32>(0.04, 0.18, 0.16) * edge * 0.35;
    return col;
}

fn moss(uv: vec2<f32>, t: f32) -> vec3<f32> {
    var col = mix(vec3<f32>(0.27, 0.30, 0.205), vec3<f32>(0.014, 0.034, 0.020), smoothstep(0.0, 1.02, uv.y));
    let sun_p = vec2<f32>(0.76, 0.13);
    let sun_l = exp(-dot(uv - sun_p, uv - sun_p) * 4.2);
    col = col + vec3<f32>(0.48, 0.35, 0.12) * sun_l * 0.72;

    // A low layer of morning mist.
    let mist = fbm(vec2<f32>(uv.x * 2.2 + t * 0.032, uv.y * 4.2 - t * 0.020));
    let mist_band = exp(-pow((uv.y - 0.53) / 0.18, 2.0));
    col = mix(col, vec3<f32>(0.23, 0.27, 0.19), smoothstep(0.42, 0.78, mist) * mist_band * 0.36);

    // Out-of-focus trunks, each at its own depth.
    var trunks = array<vec4<f32>, 6>(
        vec4<f32>(0.075, 0.03, 0.026, 0.80),
        vec4<f32>(0.205, 1.10, 0.013, 0.52),
        vec4<f32>(0.365, 2.20, 0.035, 0.66),
        vec4<f32>(0.680, 3.70, 0.022, 0.48),
        vec4<f32>(0.855, 4.10, 0.042, 0.74),
        vec4<f32>(0.955, 5.20, 0.018, 0.40)
    );
    for (var i = 0; i < 6; i = i + 1) {
        let b = trunks[i];
        let sway = sin(t * 0.075 + b.y) * 0.012;
        let taper = 0.70 + 0.30 * uv.y;
        let d = abs(uv.x - b.x - sway) / (b.z * taper);
        let soft = inv_smoothstep(0.55, 1.15, d);
        let trunk = soft * smoothstep(0.06, 0.32, uv.y);
        let bark = fbm(vec2<f32>(uv.x * 56.0 + b.y * 7.0, uv.y * 3.2 + t * 0.015));
        col = mix(col, vec3<f32>(0.018, 0.032, 0.022), trunk * b.w * (0.55 + bark * 0.55));
        let rim = soft * (1.0 - smoothstep(0.0, 0.22, abs(d - 0.8))) * smoothstep(0.09, 0.4, uv.y);
        col = col + vec3<f32>(0.20, 0.17, 0.075) * rim * b.w * 0.10;
    }

    // A soft, out-of-focus canopy around the upper corners.
    for (var i = 0; i < 4; i = i + 1) {
        let fi = f32(i);
        let cx = 0.08 + fi * 0.29;
        let cy = 0.12 + 0.06 * sin(fi * 2.3 + t * 0.030);
        let rad = 0.19 + 0.04 * sin(fi * 1.7);
        let q = (uv - vec2<f32>(cx, cy)) * vec2<f32>(settings.aspect, 1.0);
        let blob = inv_smoothstep(rad * 0.45, rad, length(q)) * (0.30 + 0.10 * fbm(uv * 3.0 + fi));
        col = mix(col, vec3<f32>(0.012, 0.032, 0.016), blob * 0.55);
    }
    let leaves = fbm(vec2<f32>(uv.x * 3.7 + t * 0.015, uv.y * 5.1 - t * 0.025));
    let canopy = smoothstep(0.48, 0.76, leaves) * inv_smoothstep(0.10, 0.46, uv.y);
    col = mix(col, vec3<f32>(0.012, 0.034, 0.018), canopy * 0.45);

    // Long shafts of late afternoon light.
    let shaft = exp(-pow((uv.x * 0.8 + uv.y * 0.42 - 0.55) / 0.085, 2.0));
    col = col + vec3<f32>(0.42, 0.33, 0.13) * shaft * inv_smoothstep(0.06, 0.72, uv.y) * 0.075;

    let motes = soft_mote_field(uv, t, vec2<f32>(22.0, 14.0), 11.0);
    col = col + vec3<f32>(0.48, 0.38, 0.15) * motes * 0.30;
    return col;
}

fn coast(uv: vec2<f32>, t: f32) -> vec3<f32> {
    let horizon = 0.61;
    var col = mix(vec3<f32>(0.025, 0.055, 0.105), vec3<f32>(0.69, 0.39, 0.25), smoothstep(0.0, horizon, uv.y));
    col = mix(col, vec3<f32>(0.94, 0.58, 0.32), exp(-abs(uv.y - horizon) * 17.0) * 0.45);

    // A low sun, tucked just above the water.
    let sun_p = vec2<f32>(0.655 * settings.aspect, horizon - 0.020);
    let sun_d = length((vec2<f32>(uv.x * settings.aspect, uv.y) - sun_p) * vec2<f32>(1.0, 1.35));
    col = col + vec3<f32>(1.0, 0.58, 0.24) * exp(-sun_d * 9.0) * 0.50;
    col = mix(col, vec3<f32>(1.0, 0.83, 0.52), inv_smoothstep(0.014, 0.032, sun_d));

    // Long dusk clouds.
    let cloud = fbm(vec2<f32>(uv.x * 2.1 - t * 0.015, uv.y * 11.0));
    let cloud_mask = smoothstep(0.54, 0.78, cloud) * smoothstep(horizon - 0.01, 0.12, uv.y);
    col = mix(col, vec3<f32>(0.22, 0.16, 0.16), cloud_mask * 0.48);

    if (uv.y > horizon) {
        let depth = clamp((uv.y - horizon) / (1.0 - horizon), 0.0, 1.0);
        var sea = mix(vec3<f32>(0.16, 0.28, 0.29), vec3<f32>(0.025, 0.065, 0.080), pow(depth, 0.75));
        let perspective = 1.0 / (depth + 0.055);
        let wave = sin(uv.y * (105.0 * perspective) + t * 0.32 + sin(uv.x * 17.0 + t * 0.12) * 1.8);
        let crest = smoothstep(0.72, 1.0, wave) * smoothstep(0.0, 0.03, depth);
        sea = sea + vec3<f32>(0.42, 0.32, 0.19) * crest * (1.0 - depth * 0.55) * 0.15;
        let path_width = 0.045 + depth * 0.16;
        let reflection = exp(-pow((uv.x - 0.655) / path_width, 2.0));
        sea = sea + vec3<f32>(1.0, 0.56, 0.24) * reflection * exp(-depth * 2.4) * (0.42 + crest * 0.35) * 0.55;
        col = mix(col, sea, smoothstep(0.0, 0.006, uv.y - horizon));
    }
    return col;
}

fn rotate2(p: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
}

fn tapered_branch(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.000001), 0.0, 1.0);
    return length(pa - ba * h) - mix(ra, rb, h);
}

fn curved_branch(
    p: vec2<f32>,
    a: vec2<f32>,
    ctrl: vec2<f32>,
    b: vec2<f32>,
    ra: f32,
    rb: f32
) -> f32 {
    var d = 1.0;
    var prev = a;
    var prev_r = ra;
    for (var i = 1; i <= 7; i = i + 1) {
        let f = f32(i) / 7.0;
        let q = mix(mix(a, ctrl, f), mix(ctrl, b, f), f);
        let r = mix(ra, rb, f);
        d = min(d, tapered_branch(p, prev, q, prev_r, r));
        prev = q;
        prev_r = r;
    }
    return d;
}

fn sakura_tree(p: vec2<f32>) -> f32 {
    var d = 1.0;

    // An old, leaning trunk enters from the lower right, then breaks into
    // a broad crown of curved limbs above the board.
    d = min(d, curved_branch(p, vec2<f32>(1.44, 1.08), vec2<f32>(1.40, 0.88), vec2<f32>(1.27, 0.68), 0.085, 0.052));
    d = min(d, curved_branch(p, vec2<f32>(1.27, 0.68), vec2<f32>(1.20, 0.55), vec2<f32>(1.06, 0.43), 0.052, 0.027));

    // The main left-hand limb crosses the top of the frame.
    d = min(d, curved_branch(p, vec2<f32>(1.06, 0.43), vec2<f32>(0.92, 0.32), vec2<f32>(0.70, 0.26), 0.025, 0.010));
    d = min(d, curved_branch(p, vec2<f32>(0.70, 0.26), vec2<f32>(0.56, 0.22), vec2<f32>(0.40, 0.24), 0.010, 0.0035));

    // Upright limbs fill the crown.
    d = min(d, curved_branch(p, vec2<f32>(0.82, 0.30), vec2<f32>(0.80, 0.20), vec2<f32>(0.66, 0.11), 0.014, 0.004));
    d = min(d, curved_branch(p, vec2<f32>(0.66, 0.11), vec2<f32>(0.54, 0.06), vec2<f32>(0.38, 0.08), 0.004, 0.0018));
    d = min(d, curved_branch(p, vec2<f32>(0.66, 0.11), vec2<f32>(0.82, 0.06), vec2<f32>(0.98, 0.09), 0.004, 0.0018));
    d = min(d, curved_branch(p, vec2<f32>(0.98, 0.09), vec2<f32>(1.10, 0.07), vec2<f32>(1.24, 0.10), 0.0018, 0.0012));
    d = min(d, curved_branch(p, vec2<f32>(1.06, 0.43), vec2<f32>(1.02, 0.25), vec2<f32>(0.90, 0.11), 0.013, 0.003));
    d = min(d, curved_branch(p, vec2<f32>(0.90, 0.11), vec2<f32>(0.84, 0.06), vec2<f32>(0.74, 0.05), 0.003, 0.0015));
    d = min(d, curved_branch(p, vec2<f32>(1.06, 0.43), vec2<f32>(1.13, 0.28), vec2<f32>(1.28, 0.13), 0.012, 0.0025));
    d = min(d, curved_branch(p, vec2<f32>(1.28, 0.13), vec2<f32>(1.38, 0.09), vec2<f32>(1.50, 0.10), 0.0025, 0.0012));

    // A second limb leans out to the right, framing the board.
    d = min(d, curved_branch(p, vec2<f32>(1.20, 0.53), vec2<f32>(1.35, 0.45), vec2<f32>(1.46, 0.32), 0.018, 0.006));
    d = min(d, curved_branch(p, vec2<f32>(1.46, 0.32), vec2<f32>(1.52, 0.25), vec2<f32>(1.57, 0.16), 0.006, 0.0018));
    d = min(d, curved_branch(p, vec2<f32>(1.46, 0.32), vec2<f32>(1.38, 0.22), vec2<f32>(1.31, 0.16), 0.004, 0.0015));
    d = min(d, curved_branch(p, vec2<f32>(1.30, 0.65), vec2<f32>(1.44, 0.58), vec2<f32>(1.56, 0.47), 0.016, 0.0025));

    // A low side branch gives the crown some weight.
    d = min(d, curved_branch(p, vec2<f32>(1.06, 0.43), vec2<f32>(1.04, 0.55), vec2<f32>(1.13, 0.64), 0.012, 0.003));
    d = min(d, curved_branch(p, vec2<f32>(0.82, 0.30), vec2<f32>(0.73, 0.37), vec2<f32>(0.62, 0.38), 0.005, 0.0015));
    d = min(d, curved_branch(p, vec2<f32>(0.62, 0.38), vec2<f32>(0.56, 0.33), vec2<f32>(0.48, 0.31), 0.002, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(-0.02, 0.50), vec2<f32>(0.10, 0.34), vec2<f32>(0.26, 0.30), 0.014, 0.0025));
    d = min(d, curved_branch(p, vec2<f32>(0.26, 0.30), vec2<f32>(0.33, 0.25), vec2<f32>(0.40, 0.24), 0.0025, 0.001));

    // Fine twigs break up the canopy silhouette.
    d = min(d, curved_branch(p, vec2<f32>(0.54, 0.23), vec2<f32>(0.46, 0.16), vec2<f32>(0.34, 0.15), 0.003, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(0.54, 0.23), vec2<f32>(0.48, 0.30), vec2<f32>(0.38, 0.32), 0.0025, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(0.66, 0.11), vec2<f32>(0.60, 0.18), vec2<f32>(0.52, 0.21), 0.002, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(0.90, 0.11), vec2<f32>(0.92, 0.20), vec2<f32>(0.88, 0.26), 0.0025, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(1.13, 0.64), vec2<f32>(1.04, 0.62), vec2<f32>(0.96, 0.56), 0.004, 0.0015));
    d = min(d, curved_branch(p, vec2<f32>(0.40, 0.24), vec2<f32>(0.28, 0.20), vec2<f32>(0.18, 0.22), 0.0025, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(0.48, 0.24), vec2<f32>(0.42, 0.15), vec2<f32>(0.30, 0.13), 0.002, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(0.98, 0.09), vec2<f32>(1.06, 0.16), vec2<f32>(1.14, 0.20), 0.002, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(1.28, 0.13), vec2<f32>(1.34, 0.22), vec2<f32>(1.42, 0.25), 0.002, 0.001));
    d = min(d, curved_branch(p, vec2<f32>(1.55, 0.16), vec2<f32>(1.50, 0.26), vec2<f32>(1.46, 0.30), 0.002, 0.001));

    // A little roughness keeps the silhouette from reading as a pipe.
    d = d + (fbm(p * 18.0 + vec2<f32>(3.0, 5.0)) - 0.5) * 0.004;
    return d;
}

fn sakura_canopy(p: vec2<f32>, t: f32) -> f32 {
    var clusters = array<vec3<f32>, 37>(
        vec3<f32>(0.16, 0.32, 0.08),
        vec3<f32>(0.24, 0.24, 0.10),
        vec3<f32>(0.32, 0.17, 0.11),
        vec3<f32>(0.40, 0.23, 0.10),
        vec3<f32>(0.48, 0.13, 0.12),
        vec3<f32>(0.56, 0.20, 0.11),
        vec3<f32>(0.64, 0.10, 0.12),
        vec3<f32>(0.72, 0.17, 0.12),
        vec3<f32>(0.80, 0.09, 0.12),
        vec3<f32>(0.88, 0.15, 0.12),
        vec3<f32>(0.96, 0.07, 0.12),
        vec3<f32>(1.04, 0.13, 0.12),
        vec3<f32>(1.12, 0.06, 0.11),
        vec3<f32>(1.20, 0.12, 0.12),
        vec3<f32>(1.28, 0.08, 0.11),
        vec3<f32>(1.36, 0.14, 0.11),
        vec3<f32>(1.44, 0.10, 0.10),
        vec3<f32>(1.51, 0.20, 0.09),
        vec3<f32>(1.55, 0.31, 0.07),
        vec3<f32>(1.44, 0.34, 0.09),
        vec3<f32>(1.34, 0.27, 0.10),
        vec3<f32>(1.24, 0.31, 0.10),
        vec3<f32>(1.14, 0.27, 0.10),
        vec3<f32>(1.04, 0.31, 0.10),
        vec3<f32>(0.94, 0.28, 0.10),
        vec3<f32>(0.84, 0.32, 0.10),
        vec3<f32>(0.74, 0.29, 0.10),
        vec3<f32>(0.64, 0.35, 0.10),
        vec3<f32>(0.54, 0.31, 0.10),
        vec3<f32>(0.44, 0.35, 0.09),
        vec3<f32>(0.34, 0.31, 0.09),
        vec3<f32>(0.24, 0.36, 0.08),
        vec3<f32>(0.14, 0.28, 0.07),
        vec3<f32>(1.18, 0.19, 0.09),
        vec3<f32>(0.58, 0.25, 0.09),
        vec3<f32>(0.98, 0.20, 0.09),
        vec3<f32>(1.38, 0.20, 0.08)
    );
    var blobs = 0.0;
    for (var i = 0; i < 37; i = i + 1) {
        let c = clusters[i];
        let q = (p - c.xy) / vec2<f32>(c.z * 1.30, c.z * 0.78);
        blobs = max(blobs, exp(-dot(q, q) * 1.8));
    }
    // Small satellite puffs soften the large clusters and break their
    // cotton-ball outlines.
    for (var i = 0; i < 48; i = i + 1) {
        let fi = f32(i);
        let parent = clusters[i % 37];
        let rnd = hash22(vec2<f32>(fi * 2.3, 7.1));
        let center = parent.xy + (rnd - 0.5) * parent.z * 1.7;
        let rad = parent.z * (0.32 + hash21(vec2<f32>(fi, 5.5)) * 0.30);
        let q = (p - center) / vec2<f32>(rad * 1.10, rad * 0.80);
        blobs = max(blobs, exp(-dot(q, q) * 2.4));
    }
    let broad = fbm(p * vec2<f32>(5.0, 6.0) + vec2<f32>(t * 0.007, 0.0));
    let lace = fbm(p * vec2<f32>(23.0, 27.0) + vec2<f32>(t * 0.012, t * 0.004));
    let density = blobs * (0.55 + broad * 0.65 + lace * 0.16);
    return smoothstep(0.16, 0.52, density - (1.0 - lace) * 0.12);
}

fn sakura_flowers(p: vec2<f32>, t: f32) -> vec4<f32> {
    let cells = p * vec2<f32>(70.0, 55.0);
    let id = floor(cells);
    let f = fract(cells) - 0.5;
    let rnd = hash22(id);
    let q = f - (rnd - 0.5) * 0.55;
    let angle = atan2(q.y, q.x);
    let lobes = 0.54 + 0.14 * cos(5.0 * angle + rnd.x * 6.283);
    let d = length(q * vec2<f32>(1.0, 1.05)) / lobes;
    let flower = 1.0 - smoothstep(0.60, 1.02, d);
    let sway = sin(t * 0.10 + id.x * 1.7 + id.y * 2.3) * 0.015;
    let gate = smoothstep(0.28, 0.62, hash21(id + vec2<f32>(2.7, 5.1)) + sway);
    let center = 1.0 - smoothstep(0.02, 0.10, length(q));
    let sunlight = 0.55 + 0.45 * rnd.y;
    let tint = mix(
        vec3<f32>(0.58, 0.23, 0.32),
        vec3<f32>(1.0, 0.78, 0.82),
        sunlight
    );
    let color = mix(tint, vec3<f32>(1.0, 0.93, 0.78), center * 0.22);
    return vec4<f32>(color, flower * gate * (0.44 + 0.34 * sunlight));
}

fn canopy_relief(p: vec2<f32>, t: f32) -> f32 {
    let s = vec2<f32>(18.0, 21.0);
    let h = fbm(p * s + vec2<f32>(t * 0.007, 0.0));
    let hx = fbm((p + vec2<f32>(0.006, 0.0)) * s + vec2<f32>(t * 0.007, 0.0));
    let hy = fbm((p + vec2<f32>(0.0, 0.006)) * s + vec2<f32>(t * 0.007, 0.0));
    let n = normalize(vec3<f32>((h - hx) * 55.0, (h - hy) * 55.0, 1.0));
    let light = normalize(vec3<f32>(0.55, -0.85, 0.55));
    return clamp(dot(n, light), 0.0, 1.0);
}

fn sakura_petal(q: vec2<f32>) -> f32 {
    let body = length(q * vec2<f32>(1.0, 0.62)) - 0.47;
    let notch = length(q - vec2<f32>(0.0, -0.42)) - 0.15;
    return max(body, -notch);
}

fn falling_petals(col_in: vec3<f32>, p: vec2<f32>, t: f32, gust: f32) -> vec3<f32> {
    var col = col_in;
    for (var i = 0; i < 14; i = i + 1) {
        let fi = f32(i);
        let seed = hash21(vec2<f32>(fi * 13.7, 4.1));
        let cycle = 14.0 + seed * 11.0;
        let phase = fract(t / cycle + hash21(vec2<f32>(fi, 9.3)));
        if (phase < 0.50) {
            let fall = smoothstep(0.0, 0.05, phase) * (1.0 - smoothstep(0.42, 0.50, phase));
            let x = 0.08 + hash21(vec2<f32>(fi, 2.4)) * 1.46
                + sin(t * (0.55 + seed * 0.45) + seed * 14.0) * 0.048
                + sin(t * 1.7 + seed * 27.0) * 0.015
                + phase * 0.08;
            let y = 0.14 + (phase / 0.50) * 0.98
                + sin(t * 2.2 + seed * 31.0) * 0.004;
            let angle = t * (0.9 + seed * 2.2) + seed * 6.283;
            let size = 0.011 + seed * 0.007;
            let q = rotate2(p - vec2<f32>(x, y), angle) / size;
            let d = sakura_petal(q);
            let mask = (1.0 - smoothstep(-0.02, 0.04, d)) * fall;
            if (mask > 0.001) {
                let tint = mix(
                    vec3<f32>(0.95, 0.58, 0.68),
                    vec3<f32>(1.0, 0.88, 0.89),
                    hash21(vec2<f32>(fi, 7.1))
                );
                let fold = 0.78 + 0.22 * cos(q.x * 2.6 + angle * 1.4);
                let edge = smoothstep(-0.02, 0.10, d);
                let petal_col = tint * fold - vec3<f32>(0.12, 0.04, 0.05) * edge;
                col = mix(col, petal_col, mask * 0.95);
            }
        }
    }

    // A flurry thrown loose by a click.
    if (gust > 0.01) {
        for (var i = 0; i < 24; i = i + 1) {
            let fi = f32(i);
            let seed = hash21(vec2<f32>(fi * 7.7, 5.3));
            let phase = fract(t * (0.24 + seed * 0.30) + seed * 7.0);
            let x = 0.10 + hash21(vec2<f32>(fi, 3.8)) * 1.40
                + sin(t * 2.3 + seed * 17.0) * 0.06;
            let y = 0.10 + phase * 0.88;
            let angle = t * (1.1 + seed * 2.1) + seed * 6.283;
            let size = 0.012 + seed * 0.007;
            let q = rotate2(p - vec2<f32>(x, y), angle) / size;
            let d = sakura_petal(q);
            let mask = (1.0 - smoothstep(-0.02, 0.04, d)) * smoothstep(0.02, 0.12, gust);
            if (mask > 0.001) {
                let tint = mix(
                    vec3<f32>(0.93, 0.55, 0.66),
                    vec3<f32>(1.0, 0.86, 0.89),
                    hash21(vec2<f32>(fi, 8.2))
                );
                let fold = 0.78 + 0.22 * cos(q.x * 2.6 + angle * 1.4);
                let edge = smoothstep(-0.02, 0.10, d);
                let petal_col = tint * fold - vec3<f32>(0.12, 0.04, 0.05) * edge;
                col = mix(col, petal_col, mask * 0.95);
            }
        }
    }
    return col;
}

fn sakura(uv: vec2<f32>, t: f32) -> vec3<f32> {
    let p = vec2<f32>(uv.x * settings.aspect, uv.y);
    let gust = settings.gust;
    let sun = vec2<f32>(1.14, 0.09);
    let sun_d = length((p - sun) * vec2<f32>(1.0, 1.35));

    // A soft spring sky with the sun low through the blossom.
    var col = mix(
        vec3<f32>(0.28, 0.52, 0.74),
        vec3<f32>(0.98, 0.88, 0.80),
        smoothstep(0.0, 0.95, uv.y)
    );
    col = col + vec3<f32>(1.0, 0.72, 0.40) * exp(-sun_d * 4.2) * 0.38;
    col = mix(col, vec3<f32>(1.0, 0.97, 0.87), inv_smoothstep(0.012, 0.035, sun_d));

    let clouds = fbm(vec2<f32>(p.x * 1.1 + t * 0.004, uv.y * 6.5));
    let cloud = smoothstep(0.54, 0.74, clouds) * smoothstep(0.62, 0.10, uv.y);
    col = mix(col, vec3<f32>(1.0, 0.93, 0.89), cloud * 0.22);

    // A haze of further blossom trees gives the garden depth.
    let haze = fbm(p * vec2<f32>(2.2, 3.6) + vec2<f32>(t * 0.002, 0.0));
    let distant = smoothstep(0.48, 0.74, haze) * smoothstep(0.72, 0.34, uv.y);
    col = mix(col, vec3<f32>(0.97, 0.75, 0.77), distant * 0.18);

    let sway = vec2<f32>(
        sin(t * 0.12 + uv.y * 3.0) * 0.0022,
        cos(t * 0.10 + uv.x * 2.4) * 0.0014
    );
    let gust_shift = vec2<f32>(
        sin(t * 23.0) * 0.010 * gust,
        cos(t * 19.0) * 0.004 * gust
    );
    let canopy = sakura_canopy(p + sway + gust_shift, t);
    let tree_d = sakura_tree(p);
    let tree_mask = 1.0 - smoothstep(-0.002, 0.004, tree_d);

    // A darker, offset mass underneath gives the blossom cloud some depth.
    let canopy_shadow = sakura_canopy(p + vec2<f32>(-0.014, 0.016) + gust_shift, t * 0.85);
    col = mix(col, vec3<f32>(0.30, 0.12, 0.18), canopy_shadow * 0.18);

    // The blossom mass, with deep rose in the shade and sunlight through it.
    let warp = fbm(p * vec2<f32>(8.0, 10.0) + vec2<f32>(t * 0.006, 0.0));
    let mass = fbm(p * vec2<f32>(34.0, 40.0) + vec2<f32>(t * 0.010, 0.0));
    let depth = fbm(p * vec2<f32>(13.0, 16.0) + vec2<f32>(t * 0.004, 0.0));
    let relief = canopy_relief(p, t);
    let shade = smoothstep(0.0, 0.80, uv.y + (warp - 0.5) * 0.50);
    var blossom = mix(
        vec3<f32>(0.38, 0.13, 0.21),
        vec3<f32>(1.0, 0.68, 0.72),
        0.22 + 0.70 * warp
    );
    blossom = mix(blossom, vec3<f32>(1.0, 0.91, 0.90), smoothstep(0.62, 0.86, warp) * 0.35);
    let deep_rose = smoothstep(0.55, 0.80, fbm(p * vec2<f32>(11.0, 13.0) + vec2<f32>(t * 0.003, 0.0)));
    blossom = mix(blossom, vec3<f32>(0.48, 0.16, 0.25), deep_rose * 0.30);
    blossom = blossom + vec3<f32>(0.34, 0.17, 0.09) * exp(-sun_d * 2.2) * 0.80;
    blossom = mix(blossom, vec3<f32>(1.0, 0.88, 0.84), exp(-sun_d * 1.5) * 0.22);
    blossom = blossom * (0.45 + 0.65 * relief + 0.35 * shade + 0.10 * depth);
    col = mix(col, blossom, canopy * 0.95);

    // Gnarled bark, lit from the upper right.
    let bark = fbm(vec2<f32>(p.x * 50.0, p.y * 17.0) + vec2<f32>(0.0, t * 0.002));
    let grain = fbm(vec2<f32>(p.x * 170.0, p.y * 45.0) + vec2<f32>(0.0, t * 0.006));
    let groove = smoothstep(0.42, 0.62, fbm(vec2<f32>(p.x * 110.0, p.y * 26.0) + vec2<f32>(0.0, t * 0.003)));
    let crack = smoothstep(0.55, 0.72, fbm(vec2<f32>(p.x * 90.0, p.y * 24.0) + vec2<f32>(0.0, t * 0.004)));
    var bark_col = mix(
        vec3<f32>(0.010, 0.006, 0.005),
        vec3<f32>(0.080, 0.045, 0.035),
        bark * 0.62 + grain * 0.38
    );
    bark_col = bark_col * (0.72 + 0.38 * groove);
    bark_col = mix(bark_col, vec3<f32>(0.006, 0.004, 0.003), crack * 0.50);
    let streak = smoothstep(0.55, 0.78, fbm(vec2<f32>(p.x * 180.0, p.y * 12.0) + vec2<f32>(0.0, t * 0.002)));
    bark_col = bark_col + vec3<f32>(0.050, 0.030, 0.018) * streak * 0.45;
    let knot_a = length((p - vec2<f32>(1.34, 0.78)) * vec2<f32>(1.4, 0.8));
    let knot_b = length((p - vec2<f32>(1.27, 0.62)) * vec2<f32>(1.3, 0.7));
    let knots = (1.0 - smoothstep(0.012, 0.050, knot_a))
        + (1.0 - smoothstep(0.009, 0.032, knot_b)) * 0.7;
    bark_col = mix(bark_col, vec3<f32>(0.006, 0.004, 0.003), clamp(knots, 0.0, 1.0) * 0.55);
    let moss = smoothstep(0.55, 0.78, fbm(p * vec2<f32>(24.0, 11.0)) + uv.y * 0.10)
        * smoothstep(0.25, 0.80, uv.y);
    bark_col = mix(bark_col, vec3<f32>(0.060, 0.080, 0.040), moss * 0.20);
    let lit = smoothstep(0.0, 0.003, sakura_tree(p + vec2<f32>(0.004, -0.006)) - tree_d);
    bark_col = bark_col + vec3<f32>(0.20, 0.11, 0.05) * lit * 0.90;
    col = mix(col, bark_col, tree_mask * 0.96);

    // Individual five-petaled flowers over the mass. Two offset layers and a
    // low-frequency patch mask keep the canopy from reading as flat lace.
    let flower_patch = smoothstep(0.48, 0.72, fbm(p * vec2<f32>(6.5, 7.5) + vec2<f32>(t * 0.008, 0.0)));
    let flowers_a = sakura_flowers(p + sway + gust_shift, t);
    let flowers_b = sakura_flowers(p + vec2<f32>(0.017, 0.011) + gust_shift, t + 2.0);
    col = mix(col, flowers_a.rgb, flowers_a.a * canopy * flower_patch * 0.62);
    col = mix(col, flowers_b.rgb, flowers_b.a * canopy * (1.0 - flower_patch) * 0.34);

    // A final veil of foreground blossom softens the branches.
    let front = canopy * smoothstep(0.42, 0.78, mass) * 0.25;
    col = mix(col, vec3<f32>(1.0, 0.90, 0.90), front);
    col = falling_petals(col, p, t, gust);
    col = col + vec3<f32>(0.20, 0.11, 0.06) * exp(-sun_d * 4.0) * canopy * 0.35;
    return col;
}

fn scene_color(index: f32, uv: vec2<f32>, t: f32) -> vec3<f32> {
    if (index < 0.5) {
        return studio(uv, t);
    } else if (index < 1.5) {
        return alpine(uv, t);
    } else if (index < 2.5) {
        return aurora(uv, t);
    } else if (index < 3.5) {
        return moss(uv, t);
    } else if (index < 4.5) {
        return sakura(uv, t);
    }
    return coast(uv, t);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    // Reconstruct the screen-space direction from inside a giant sky dome.
    // The backdrop stays painterly and locked to the lens, even as the camera
    // sweeps from eye level to directly overhead.
    let ray = normalize(mesh.world_position.xyz - view.world_position);
    let ray_view = (view.view_from_world * vec4<f32>(ray, 0.0)).xyz;
    let focal = 1.0 / tan(17.0 * PI / 180.0);
    let denom = max(-ray_view.z, 0.0001);
    let ndc = vec2<f32>(ray_view.x * focal / settings.aspect, ray_view.y * focal) / denom;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let current = scene_color(settings.scene, uv, settings.time);
    var col = current;
    if (settings.transition > 0.001) {
        let previous = scene_color(settings.previous_scene, uv, settings.time);
        let blend = 1.0 - smoothstep(0.0, 1.0, settings.transition);
        col = mix(previous, current, blend);
    }

    // A restrained grade gives the painted light some body after tone mapping.
    col = pow(max(col, vec3<f32>(0.0)), vec3<f32>(1.12));
    let lum = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(vec3<f32>(lum), col, 1.12) * 0.95;

    // A very slow breath gives the painted light life even in still scenes.
    // It follows the eased motion amount, so pausing settles to a neutral sky.
    let breath = 1.0 + 0.018 * settings.motion * sin(settings.time * 0.18);
    col = col * breath;

    // A gentle, warm vignette keeps the eye on the board.
    let centered = (uv - 0.5) * vec2<f32>(settings.aspect * 0.88, 0.88);
    let vignette = 1.0 - smoothstep(0.34, 0.88, length(centered)) * settings.vignette;
    col = col * vignette;
    col = mix(col, col * vec3<f32>(0.92, 0.87, 0.80), smoothstep(0.70, 1.0, uv.y) * 0.35);

    // Very fine static grain for a photographic finish.
    let grain = hash21(floor(uv * vec2<f32>(1500.0, 950.0))) - 0.5;
    col = col + vec3<f32>(grain) * 0.012;
    col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(col, 1.0);
}
