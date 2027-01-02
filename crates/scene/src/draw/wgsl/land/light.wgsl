@group(1) @binding(0) var shown_color: texture_2d<f32>;
@group(1) @binding(1) var shown_way: texture_2d<f32>;
@group(1) @binding(2) var shown_depth: texture_depth_2d;
@group(1) @binding(3) var shades: texture_depth_2d_array;
@group(1) @binding(4) var nearer: sampler_comparison;
// How much of the sun gets to the ground with and without the tops of trees, and how open it is.
@group(1) @binding(5) var far_light: texture_2d<f32>;
@group(1) @binding(6) var sky_picture: texture_2d<f32>;
@group(1) @binding(7) var thin_air: texture_2d<f32>;

fn sky_row(up: f32) -> f32 {
    return sign(up) * sqrt(abs(up)) * 0.5 + 0.5;
}
// The light of the clear sky.
fn clear_sky(way: vec3<f32>) -> vec3<f32> {
    let flat = normalize(way.xz + vec2<f32>(1e-5, 0.0));
    let sun = normalize(frame.sun.xz + vec2<f32>(1e-5, 0.0));
    let around = acos(clamp(dot(flat, sun), -1.0, 1.0)) / PI;
    return textureSampleLevel(sky_picture, edges, vec2<f32>(around, sky_row(way.y)), 0.0).rgb;
}
fn cloud_noise(at: vec2<f32>) -> f32 {
    let move_by = vec2<f32>(0.0042, 0.0019) * frame.air.x;
    let a = textureSampleLevel(grain, again, at / 9000.0 + move_by * 0.35, 0.0).r;
    let b = textureSampleLevel(grain, again, at / 3100.0 + move_by * 0.8, 0.0).r;
    let c = textureSampleLevel(grain, again, at / 900.0 + move_by * 1.9, 0.0).b;
    return a * 0.62 + b * 0.3 + c * 0.1;
}
const CLOUDS: f32 = 1500.0;
// How high the largest clouds stand above their foot.
const CLOUD_TOP: f32 = 1100.0;
fn cloud_at(at: vec2<f32>) -> f32 {
    let origin = mix(0.86, 0.3, frame.air.z);
    return smoothstep(origin, origin + 0.24, cloud_noise(at));
}
// How thick the cloud is at a place in space: flat at its foot, in heaps above.
fn cloud_in(at: vec3<f32>) -> f32 {
    let up = (at.y - CLOUDS) / CLOUD_TOP;
    if (up < 0.0 || up > 1.0) {
        return 0.0;
    }
    let move_by = vec2<f32>(0.0042, 0.0019) * frame.air.x;
    let origin = mix(0.86, 0.3, frame.air.z);
    // Without the finest parts of the noise, so that the edges are smooth and clear.
    let wide = textureSampleLevel(grain, again, at.xz / 9000.0 + move_by * 0.35, 1.5).r * 0.62
        + textureSampleLevel(grain, again, at.xz / 3100.0 + move_by * 0.8, 2.5).r * 0.4;
    let whole = (wide - origin) / 0.26;
    // Only thick clouds are high, and every one is round at its top.
    let heap = whole - up * up * 1.15 - up * 0.12;
    if (heap < -0.25) {
        return 0.0;
    }
    // Pictures that stand upright in two directions and one that lies make lumps on all sides.
    let flat = at.xz + move_by * 1500.0;
    let side = vec2<f32>(flat.x * 0.8 + flat.y * 0.6, flat.y * 0.8 - flat.x * 0.6);
    let rise = at.y * 1.4;
    let puff = (textureSampleLevel(grain, again, flat / 1900.0, 1.5).g
        + textureSampleLevel(grain, again, vec2<f32>(side.x, rise) / 2300.0, 1.5).g
        + textureSampleLevel(grain, again, vec2<f32>(side.y, rise + 700.0) / 2100.0, 1.5).g) / 3.0;
    let wisp = (textureSampleLevel(grain, again, vec2<f32>(side.x, rise) / 830.0, 1.0).b
        + textureSampleLevel(grain, again, vec2<f32>(rise, side.y) / 710.0, 1.0).b) * 0.5;
    let own = heap + (puff - 0.62) * 1.25 + (wisp - 0.5) * 0.28 - 0.1;
    return smoothstep(0.0, 0.16, own) * smoothstep(0.0, 0.035, up);
}
// The light of clouds on the way of the view, and how much of the sky behind them is left.
fn clouds(way: vec3<f32>, dot: f32) -> vec4<f32> {
    let low = (CLOUDS - frame.eye.y) / way.y;
    let long = min(CLOUD_TOP / way.y, 4200.0);
    let toward = dot_of(way, frame.sun.xyz);
    // Much of the light goes on almost straight, and some comes back.
    let gleam = phase(toward, 0.75) * 1.6 + phase(toward, -0.2) * 2.6;
    let sun = normalize(vec3<f32>(frame.sun.x, max(frame.sun.y, 0.12), frame.sun.z));
    let wide = long / 22.0;
    let fine = wide / 5.0;
    var left = 1.0;
    var light = vec3<f32>(0.0);
    var depth = 0.0;
    // Long steps through clear air and short ones from the edge of a cloud on.
    var along = dot * wide;
    var pace = wide;
    var clear = 0;
    for (var i = 0; i < 52; i++) {
        if (along > long) {
            break;
        }
        let here = along;
        let at = frame.eye.xyz + way * (low + here);
        let thick = cloud_in(at);
        if (thick <= 0.001) {
            clear += 1;
            if (clear > 5) {
                pace = wide;
            }
            along += pace;
            continue;
        }
        clear = 0;
        if (pace > fine) {
            pace = fine;
            along = max(along - wide + fine * (0.5 + dot), 0.0);
            continue;
        }
        along += pace;
        let before = cloud_in(at + sun * 110.0) * 150.0 + cloud_in(at + sun * 330.0) * 330.0;
        let up = clamp((at.y - CLOUDS) / CLOUD_TOP, 0.0, 1.0);
        // Light that was thrown about many times gets deeper than the first.
        let reached = exp(-before * 0.011) + 0.42 * exp(-before * 0.0018);
        let own = frame.sunlight.rgb * reached * gleam * 0.3
            + (frame.above.rgb * mix(0.24, 0.46, up) + frame.beside.rgb * 0.05);
        let stop = 1.0 - exp(-thick * pace * 0.016);
        light += own * stop * left;
        depth += stop * left * (low + here);
        left *= 1.0 - stop;
        if (left < 0.02) {
            break;
        }
    }
    // Far clouds vanish in the haze.
    let near = exp(-depth / max(1.0 - left, 0.01) / 24000.0);
    return vec4<f32>(light * near, 1.0 - (1.0 - left) * near);
}
// The sky with clouds in space.
fn deep_sky(way: vec3<f32>, dot: f32) -> vec3<f32> {
    let disc = smoothstep(0.99994, 0.99998, dot_of(way, frame.sun.xyz));
    var light = clear_sky(way) + frame.sunlight.rgb * disc * 90.0;
    if (way.y > 0.02 && frame.air.z > 0.0) {
        // Thin veils of ice high above the clouds.
        let at = way.xz / (way.y + 0.06) * 7000.0 + vec2<f32>(14.0, 6.0) * frame.air.x;
        let turned = vec2<f32>(at.x * 0.8 + at.y * 0.6, at.y * 0.8 - at.x * 0.6);
        let bow = textureSampleLevel(grain, again, turned / 31000.0, 0.0).r;
        let wide = textureSampleLevel(grain, again, turned / vec2<f32>(52000.0, 15000.0) + bow * 0.25, 0.0).r;
        let fine = textureSampleLevel(grain, again, turned / vec2<f32>(21000.0, 2600.0) + bow * 0.6, 0.0).r;
        let veil = smoothstep(0.42, 0.95, wide * 0.65 + fine * 0.45) * smoothstep(0.02, 0.2, way.y) * 0.4;
        let white = frame.above.rgb * 0.3 + frame.sunlight.rgb * (0.03 + 0.08 * phase(dot_of(way, frame.sun.xyz), 0.6));
        light = mix(light, white, veil);
    }
    if (way.y <= 0.03 || frame.air.z <= 0.0 || frame.eye.y > CLOUDS - 50.0) {
        return light;
    }
    let own = clouds(way, dot);
    return mix(light, light * own.a + own.rgb, smoothstep(0.03, 0.07, way.y));
}
// The same with flat clouds, for what water shows.
fn sky(way: vec3<f32>) -> vec3<f32> {
    var light = clear_sky(way);
    let toward = dot(way, frame.sun.xyz);
    let disc = smoothstep(0.99994, 0.99998, toward);
    light += frame.sunlight.rgb * disc * 90.0;
    if (way.y > 0.015 && frame.air.z > 0.0) {
        let at = frame.eye.xz + way.xz / way.y * (CLOUDS - frame.eye.y);
        let thick = cloud_at(at);
        if (thick > 0.0) {
            // Clouds are bright towards the sun and gray where more cloud is before it.
            let sun = frame.sun.xz / max(frame.sun.y, 0.12);
            let before = (cloud_at(at + sun * 140.0) + cloud_at(at + sun * 420.0)) * 0.5;
            let glow = 0.35 + 1.5 * pow(max(toward, 0.0), 14.0) * (1.0 - thick * 0.6);
            let white = frame.sunlight.rgb * (0.23 * exp(-before * 1.7) + 0.02) * glow * 1.25
                + frame.above.rgb * 0.24;
            let far = exp(-length(at - frame.eye.xz) / 26000.0);
            light = mix(light, white, smoothstep(0.0, 0.75, thick) * 0.93 * far);
        }
    }
    return light;
}
fn cloud_shade(at: vec3<f32>) -> f32 {
    if (frame.air.z <= 0.0) {
        return 1.0;
    }
    let sun = frame.sun.xz / max(frame.sun.y, 0.1);
    return 1.0 - 0.72 * cloud_at(at.xz + sun * (CLOUDS - at.y));
}
// The place that shows at a pixel, by its depth.
fn way_of(uv: vec2<f32>) -> vec3<f32> {
    let flat = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) - frame.shift.xy;
    return frame.ahead.xyz + frame.right.xyz * frame.right.w * flat.x + frame.up.xyz * frame.up.w * flat.y;
}
// Which picture of shadows shows a place best, and where in it; 3 if none does.
struct Shaded {
    at: vec3<f32>,
    which: i32,
}
fn shaded(place: vec3<f32>, dot: f32) -> Shaded {
    for (var i = 0; i < 3; i++) {
        let clip = frame.shade[i] * vec4<f32>(place, 1.0);
        let far = max(abs(clip.x), abs(clip.y));
        if (far < 0.97 - dot * 0.12) {
            return Shaded(vec3<f32>(clip.x * 0.5 + 0.5, 0.5 - clip.y * 0.5, clip.z), i);
        }
    }
    return Shaded(vec3<f32>(0.0), 3);
}
fn land_uv(at: vec2<f32>) -> vec2<f32> {
    return at / LAND + 0.5;
}
// Beyond the land nothing throws shadows.
fn far_sun_on(at: vec2<f32>) -> vec4<f32> {
    let own = textureSampleLevel(far_light, edges, land_uv(at), 0.0);
    return mix(vec4<f32>(0.9, 1.0, 1.0, 1.0), own, within_land(at));
}
// Crowns have gaps that the few leaves of a model do not show. What falls through them is the same
// all along the way of the light, so it makes beams as well as spots.
fn gaps(place: vec3<f32>) -> f32 {
    let at = place.xz - frame.sun.xz / max(frame.sun.y, 0.1) * place.y;
    let wide = textureSampleLevel(grain, again, at / 61.0, 0.0).b;
    let fine = textureSampleLevel(grain, again, at / 17.0 + 0.3, 0.0).b;
    let wood = smoothstep(0.1, 0.5, cover_at(place.xz, 2.0).wood);
    return smoothstep(0.59, 0.7, wide * 0.6 + fine * 0.4 + 0.02) * wood * 0.9;
}
fn sun_on(place: vec3<f32>, way: vec3<f32>, dot: f32) -> f32 {
    let far = far_sun_on(place.xz);
    let bend = 1.0 - max(dot_of(way, frame.sun.xyz), 0.0);
    let first = shaded(place, dot);
    if (first.which == 3) {
        return far.r;
    }
    let pixel = 2.0 * frame.shades[first.which] / 2048.0;
    let own = shaded(place + way * pixel * (0.8 + 1.6 * bend), dot);
    if (own.which == 3) {
        return far.r;
    }
    // Soft edges, wider far away from what casts the shadow.
    let blur = max(1.6 / 2048.0, 0.045 / (2.0 * frame.shades[own.which]));
    var sum = 0.0;
    for (var i = 0; i < 5; i++) {
        let r = sqrt((f32(i) + 0.5) / 5.0) * blur;
        let angle = (f32(i) * 2.4) + dot * 6.283;
        let beside = vec2<f32>(cos(angle), sin(angle)) * r;
        sum += textureSampleCompareLevel(shades, nearer, own.at.xy + beside, own.which, own.at.z - 0.00003);
    }
    return mix(sum / 5.0, 1.0, gaps(place)) * far.g;
}
fn dot_of(a: vec3<f32>, b: vec3<f32>) -> f32 {
    return dot(a, b);
}
fn phase(cosine: f32, g: f32) -> f32 {
    return (1.0 - g * g) / (4.0 * PI * pow(max(1.0 + g * g - 2.0 * g * cosine, 1e-4), 1.5));
}
// What is left of light on its way through haze that gets thinner with the height.
fn haze(origin: f32, rise: f32, far: f32, scale: f32) -> f32 {
    let low = exp(-max(origin, -20.0) / scale);
    let drop = rise * far / scale;
    let part = select((1.0 - exp(-drop)) / drop, 1.0, abs(drop) < 1e-3);
    return low * far * part;
}
fn through_air(light: vec3<f32>, way: vec3<f32>, far: f32, beams: f32) -> vec3<f32> {
    let toward = dot(way, frame.sun.xyz);
    let usual = haze(frame.eye.y, way.y, far, 420.0) * 0.000085 * frame.air.w;
    // Mist lies over the water while the sun is low.
    let low = 1.0 - smoothstep(0.12, 0.5, frame.sun.y);
    let mist = haze(frame.eye.y, way.y, far, 26.0) * (0.0001 + 0.0011 * low) * frame.air.w;
    let side = normalize(vec3<f32>(way.x, max(way.y, 0.0) + 0.06, way.z));
    let around = clear_sky(side);
    let left = exp(-(usual * vec3<f32>(0.75, 1.0, 1.35) + mist));
    let glow = frame.sunlight.rgb * phase(toward, 0.72) * 0.35 * mix(1.0, beams, exp(-far / 500.0));
    let soft = around * 0.85 + frame.above.rgb * 0.02;
    return light * left + (soft + glow) * (1.0 - left);
}

// Water shows the sky and what stands around it, and its bed.
fn water(place: vec3<f32>, eye: vec3<f32>, bed: vec3<f32>, edge: f32, far: f32) -> vec3<f32> {
    let time = frame.air.x;
    var wave = vec2<f32>(0.0);
    let calm = exp(-far / 260.0);
    // How much water one pixel shows; waves that are smaller would only sparkle.
    let pixel = far * frame.up.w * 2.0 / f32(textureDimensions(shown_depth).y) / sqrt(max(eye.y, 0.02));
    var lost = 0.0;
    for (var i = 0; i < 3; i++) {
        let scale = array<f32, 3>(9.0, 3.3, 1.2)[i];
        let way = array<vec2<f32>, 3>(vec2<f32>(0.03, 0.012), vec2<f32>(-0.04, 0.05), vec2<f32>(0.11, -0.07))[i];
        let at = place.xz / scale + way * time;
        let level = clamp(log2(pixel / scale * 256.0) + 1.0, 1.6, 6.0);
        let e = exp2(level) / 110.0;
        let here = textureSampleLevel(grain, again, at, level).b;
        wave += vec2<f32>(here - textureSampleLevel(grain, again, at + vec2<f32>(e, 0.0), level).b,
            here - textureSampleLevel(grain, again, at + vec2<f32>(0.0, e), level).b) * exp2(-level);
        lost += level / 18.0;
    }
    wave *= (0.16 + 0.4 * frame.air.y) * (0.25 + 0.75 * calm);
    let way = normalize(vec3<f32>(wave.x, 1.0, wave.y));
    let bounce = reflect(-eye, way);
    let up = vec3<f32>(bounce.x, max(bounce.y, 0.004), bounce.z);
    var mirror = sky(normalize(up));
    // What the reflection meets: the ground and the tops of trees.
    var along = 3.0;
    for (var i = 0; i < 26; i++) {
        let at = place + up * along;
        if (abs(at.x) > LAND * 0.5 || abs(at.z) > LAND * 0.5) {
            break;
        }
        let own = cover_at(at.xz, 1.0);
        let wood = smoothstep(0.2, 0.7, own.wood);
        let grainy = textureSampleLevel(grain, again, at.xz / 76.0, 0.0);
        let low = ground(at.xz);
        let high = low + wood * frame.trees.z * (0.75 + 0.6 * grainy.g);
        if (at.y < high) {
            let sun = far_sun_on(at.xz);
            let leaves = mix(vec3<f32>(0.05, 0.08, 0.02), vec3<f32>(0.02, 0.036, 0.013), own.needles);
            let meadow = grass_color(at.xz, own.lush, own.wood);
            let color = mix(meadow, leaves * mix(0.5, 1.2, grainy.b), wood);
            let share = clamp((at.y - low) / max(high - low, 1.0), 0.0, 1.0);
            let bright = mix(0.3, 1.0, share);
            let lit = color / PI * (frame.sunlight.rgb * sun.g * 0.42 * bright + frame.beside.rgb * bright);
            mirror = through_air(lit, normalize(up), along, 1.0);
            break;
        }
        along *= 1.22;
        along += 0.6;
    }
    let cosine = clamp(dot(way, eye), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - cosine, 5.0);
    let sun = far_sun_on(place.xz).r * cloud_shade(place);
    let half = normalize(eye + frame.sun.xyz);
    let sharp = mix(900.0, 90.0, lost);
    let glint = pow(max(dot(way, half), 0.0), sharp) * sharp * 0.066 * sun;
    let below = bed / PI * (frame.sunlight.rgb * max(frame.sun.y, 0.0) * sun + frame.above.rgb);
    return mix(below, mirror + frame.sunlight.rgb * glint, fresnel * mix(0.4, 1.0, edge));
}

@fragment
fn lit(in: Corner) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let depth = textureLoad(shown_depth, pixel, 0);
    let ray = way_of(in.uv);
    let way_out = normalize(ray);
    let dot = dots(in.position.xy);
    let air = textureSampleLevel(thin_air, edges, in.uv, 0.0);
    if (depth <= 0.0) {
        let light = deep_sky(way_out, dot);
        // The glow of the sun between trees.
        let glow = frame.sunlight.rgb * phase(dot_of(way_out, frame.sun.xyz), 0.72) * 0.03 * air.r;
        return vec4<f32>(light + glow * frame.shift.w, 1.0);
    }
    let z = frame.eye.w / depth;
    let place = frame.eye.xyz + ray * z;
    let far = length(ray) * z;
    let eye = -way_out;
    let own = textureLoad(shown_color, pixel, 0);
    let more = textureLoad(shown_way, pixel, 0);
    let color = own.rgb * own.rgb;
    let way = unfolded(more.xy);
    if (more.w > 0.97) {
        return vec4<f32>(through_air(water(place, eye, color, own.a, far), way_out, far, air.r), 1.0);
    }
    let through = more.w;
    let cloud = cloud_shade(place);
    let deep = mix(1.0, mix(0.3, 1.0, smoothstep(0.25, 0.85, own.a)), smoothstep(0.02, 0.15, more.w));
    let sun = sun_on(place, way, dot) * deep * cloud * mix(air.b, 1.0, smoothstep(40.0, 70.0, far));
    let facing = dot_of(way, frame.sun.xyz);
    let leaf = smoothstep(0.02, 0.15, through);
    // Leaves are never flat, so light wraps around them a little.
    let front = mix(max(facing, 0.0), max((facing + 0.25) / 1.25, 0.0) * 0.9, leaf);
    let behind = max(-facing * 0.6 + 0.4, 0.0) * through;
    let toward = max(dot_of(way_out, frame.sun.xyz), 0.0);
    let glow = behind * (0.55 + 1.6 * pow(toward, 5.0));
    // Light that went through a leaf is warmer and greener.
    let passed = color * vec3<f32>(1.3, 1.25, 0.6);
    var light = frame.sunlight.rgb * sun * (color * front + passed * glow) / PI;
    // The shine of a surface.
    let half = normalize(eye + frame.sun.xyz);
    let rough = clamp(more.z, 0.08, 1.0);
    let a = rough * rough;
    let nh = max(dot_of(way, half), 0.0);
    let d = a * a / (PI * pow(nh * nh * (a * a - 1.0) + 1.0, 2.0));
    let shine = 0.04 + 0.96 * pow(1.0 - max(dot_of(eye, half), 0.0), 5.0);
    light += frame.sunlight.rgb * sun * max(facing, 0.0) * min(d * shine * 0.25, 2.0);
    // Light from all sides: less of it under trees, and green from what it met before.
    let above = place.y - ground(place.xz);
    let cover = cover_at(place.xz, 2.0);
    let under = smoothstep(0.1, 0.8, cover.wood) * (1.0 - smoothstep(1.0, frame.trees.z * 1.1, above));
    let open = own.a * air.g;
    let level = mix(frame.beside.rgb, frame.above.rgb, clamp(way.y * 0.5 + 0.5, 0.0, 1.0));
    let bounced = frame.sunlight.rgb * max(frame.sun.y, 0.0) * mix(vec3<f32>(0.07, 0.075, 0.035), vec3<f32>(0.036, 0.037, 0.018), under)
        * (0.65 - 0.35 * way.y) * cloud;
    var all = level * mix(vec3<f32>(1.0), vec3<f32>(0.46, 0.38, 0.2), under) + bounced;
    // Light that goes through the crowns from above reaches leaves as well.
    all += level * through * 0.25 * (1.0 - under);
    light += color * all * open * mix(open, 1.0, 0.35) / PI;
    light = through_air(light, way_out, far, air.r);
    // Beams between the trees.
    let dust = 0.0016 * frame.air.w * (1.0 - exp(-min(far, 90.0) / 60.0)) * 60.0 * frame.shift.w;
    let wooded = mix(0.3, 1.0, smoothstep(0.1, 0.6, cover_at(frame.eye.xz, 3.0).wood));
    light += frame.sunlight.rgb * air.r * phase(dot_of(way_out, frame.sun.xyz), 0.6) * dust * wooded * cloud;
    return vec4<f32>(light, 1.0);
}
