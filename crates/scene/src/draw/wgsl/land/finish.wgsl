// From many shaky pictures to a calm one, and from light to colors.
@group(1) @binding(0) var now: texture_2d<f32>;
@group(1) @binding(1) var past: texture_2d<f32>;
@group(1) @binding(2) var deep: texture_depth_2d;
@group(1) @binding(3) var large_glow: texture_2d<f32>;
@group(1) @binding(4) var level: texture_2d<f32>;

fn bright(color: vec3<f32>) -> f32 {
    return dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
}
// Very bright pixels count less, so that single ones do not shine on.
fn tamed(color: vec3<f32>) -> vec3<f32> {
    return color / (1.0 + bright(color));
}
fn wild(color: vec3<f32>) -> vec3<f32> {
    return color / max(1.0 - bright(color), 1e-3);
}
fn split(color: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(color, vec3<f32>(0.25, 0.5, 0.25)), dot(color, vec3<f32>(0.5, 0.0, -0.5)),
        dot(color, vec3<f32>(-0.25, 0.5, -0.25)));
}
fn joined(own: vec3<f32>) -> vec3<f32> {
    let t = own.x - own.z;
    return vec3<f32>(t + own.y, own.x + own.z, t - own.y);
}
// The picture before, sharper than with the usual four pixels.
fn past_at(uv: vec2<f32>) -> vec3<f32> {
    let size = frame.size.zw;
    let at = uv * size - 0.5;
    let low = floor(at);
    let f = at - low;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let t0 = (low - 0.5) / size;
    let t3 = (low + 2.5) / size;
    let t12 = (low + 0.5 + w2 / w12) / size;
    var sum = textureSampleLevel(past, edges, vec2<f32>(t12.x, t0.y), 0.0).rgb * w12.x * w0.y;
    sum += textureSampleLevel(past, edges, vec2<f32>(t0.x, t12.y), 0.0).rgb * w0.x * w12.y;
    sum += textureSampleLevel(past, edges, t12, 0.0).rgb * w12.x * w12.y;
    sum += textureSampleLevel(past, edges, vec2<f32>(t3.x, t12.y), 0.0).rgb * w3.x * w12.y;
    sum += textureSampleLevel(past, edges, vec2<f32>(t12.x, t3.y), 0.0).rgb * w12.x * w3.y;
    let all = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
    return max(sum / all, vec3<f32>(0.0));
}
@fragment
fn calm(in: Corner) -> @location(0) vec4<f32> {
    let small = frame.size.xy;
    // Where this pixel is in the picture that was drawn with a shift.
    let at = (in.uv + vec2<f32>(frame.shift.x, -frame.shift.y) * 0.5) * small;
    let middle = floor(at);
    var sum = vec3<f32>(0.0);
    var weights = 0.0;
    var mean = vec3<f32>(0.0);
    var square = vec3<f32>(0.0);
    var nearest = 0.0;
    var best = 0.0;
    let most = vec2<i32>(small) - 1;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let pixel = clamp(vec2<i32>(middle) + vec2<i32>(x, y), vec2<i32>(0), most);
            let color = split(tamed(textureLoad(now, pixel, 0).rgb));
            let off = vec2<f32>(pixel) + 0.5 - at;
            let weight = exp(-2.6 * dot(off, off));
            sum += color * weight;
            weights += weight;
            best = max(best, weight);
            mean += color;
            square += color * color;
            nearest = max(nearest, textureLoad(deep, pixel, 0));
        }
    }
    let own = sum / weights;
    mean /= 9.0;
    let spread = sqrt(max(square / 9.0 - mean * mean, vec3<f32>(0.0)));
    // Where it was before.
    let flat = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);
    let ray = frame.ahead.xyz + frame.right.xyz * frame.right.w * flat.x + frame.up.xyz * frame.up.w * flat.y;
    var place = vec4<f32>(ray, 0.0);
    if (nearest > 0.0) {
        place = vec4<f32>(frame.eye.xyz + ray * (frame.eye.w / nearest), 1.0);
    }
    let clip = frame.before * place;
    let uv = vec2<f32>(clip.x, -clip.y) / clip.w * 0.5 + 0.5;
    if (frame.shift.z > 0.5 || clip.w <= 0.0 || any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return vec4<f32>(wild(joined(own)), 1.0);
    }
    let old = split(tamed(past_at(uv)));
    let wide = spread * 1.35 + 0.002;
    let kept = clamp(old, min(mean - wide, own), max(mean + wide, own));
    let moved = length((uv - in.uv) * frame.size.zw);
    // Pixels near the one that was drawn count more.
    let share = mix(0.055, 0.16, clamp(moved / 24.0, 0.0, 1.0)) * clamp(best, 0.25, 1.0);
    return vec4<f32>(wild(joined(mix(kept, own, share))), 1.0);
}

// A quarter of the size, for the glow of bright places.
@fragment
fn smaller(in: Corner) -> @location(0) vec4<f32> {
    let pixel = 1.0 / vec2<f32>(textureDimensions(now));
    var sum = vec3<f32>(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            sum += min(textureSampleLevel(now, edges, in.uv + vec2<f32>(f32(x), f32(y)) * pixel * 1.5, 0.0).rgb, vec3<f32>(60.0));
        }
    }
    return vec4<f32>(sum / 9.0, 1.0);
}
// How bright the whole picture is; eyes get used to it slowly.
@fragment
fn measured(in: Corner) -> @location(0) vec4<f32> {
    var sum = 0.0;
    var weights = 0.0;
    for (var i = 0; i < 64; i++) {
        let at = (vec2<f32>(f32(i % 8), f32(i / 8)) + 0.5) / 8.0;
        let weight = 1.0 - 0.6 * distance(at, vec2<f32>(0.5));
        sum += log2(bright(textureSampleLevel(now, edges, at, 0.0).rgb) + 0.004) * weight;
        weights += weight;
    }
    let own = exp2(sum / weights);
    let old = textureLoad(level, vec2<i32>(0), 0).r;
    return vec4<f32>(select(mix(old, own, 0.035), own, frame.shift.z > 0.5 || old <= 0.0));
}

struct Shown {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}
fn graded(light: vec3<f32>) -> vec3<f32> {
    // Strong light loses its color, as on film.
    let peak = bright(light);
    let color = mix(light, vec3<f32>(peak), clamp(peak * 0.05, 0.0, 0.35));
    let x = max(color, vec3<f32>(0.0));
    let pressed = x * (2.43 * x + 0.11) / (x * (2.35 * x + 0.7) + 0.17);
    let shown = pow(clamp(pressed, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
    // Deep shade and clear light, as a camera makes them.
    return mix(shown, shown * shown * (3.0 - 2.0 * shown), 0.4);
}
// The rays that a lens draws around the sun, as far as it shows.
fn star(uv: vec2<f32>) -> vec3<f32> {
    let clip = frame.still * vec4<f32>(frame.sun.xyz, 0.0);
    if (clip.w <= 0.0) {
        return vec3<f32>(0.0);
    }
    let sun = vec2<f32>(clip.x, -clip.y) / clip.w * 0.5 + 0.5;
    if (any(abs(sun - 0.5) > vec2<f32>(0.55))) {
        return vec3<f32>(0.0);
    }
    var open = 0.0;
    for (var i = 0; i < 8; i++) {
        let angle = f32(i) * 2.4;
        let at = sun + vec2<f32>(cos(angle) * frame.up.w / frame.right.w, sin(angle)) * 0.006 * sqrt(f32(i) + 0.5) ;
        if (all(at > vec2<f32>(0.0)) && all(at < vec2<f32>(1.0))) {
            open += select(0.0, 0.125, textureLoad(deep, vec2<i32>(at * frame.size.xy), 0) <= 0.0);
        }
    }
    let off = (uv - sun) * vec2<f32>(frame.right.w / frame.up.w, 1.0);
    let far = length(off);
    let angle = atan2(off.y, off.x);
    let rays = pow(abs(cos(angle * 4.0 + 0.5)), 60.0) + 0.5 * pow(abs(cos(angle * 7.0 + 1.1)), 90.0);
    return frame.sunlight.rgb * open * (rays * 0.35 * exp(-far * 26.0) + 0.16 * exp(-far * 15.0));
}
@fragment
fn shown(in: Corner) -> Shown {
    let pixel = 1.0 / frame.size.zw;
    var color = textureSampleLevel(now, edges, in.uv, 0.0).rgb;
    var around = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let way = array<vec2<f32>, 4>(vec2<f32>(1.0, 0.0), vec2<f32>(-1.0, 0.0), vec2<f32>(0.0, 1.0), vec2<f32>(0.0, -1.0))[i];
        around += tamed(textureSampleLevel(now, edges, in.uv + way * pixel, 0.0).rgb);
    }
    let sharp = tamed(color) * 1.9 - around * 0.225;
    color = wild(clamp(sharp, tamed(color) * 0.6, tamed(color) * 1.5));
    let glow = textureSampleLevel(past, edges, in.uv, 0.0).rgb * 0.45
        + textureSampleLevel(large_glow, edges, in.uv, 0.0).rgb * 0.55;
    color = mix(color, glow, 0.055);
    color += star(in.uv);
    let usual = textureLoad(level, vec2<i32>(0), 0).r;
    let exposure = frame.sunlight.w * clamp(0.165 / max(usual, 1e-3), 0.12, 5.0);
    let edge = in.uv - 0.5;
    color *= exposure * (1.0 - 0.38 * dot(edge, edge));
    var out: Shown;
    // A little noise against steps in the sky.
    let noise = (dots(in.position.xy) - 0.5) / 255.0;
    out.color = vec4<f32>(graded(color) + noise, 1.0);
    let small = vec2<i32>(in.uv * frame.size.xy);
    out.depth = textureLoad(deep, small, 0);
    return out;
}
