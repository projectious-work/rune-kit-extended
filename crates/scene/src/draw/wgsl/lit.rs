//! The shaders of light, shadows and the sky.

/// The light of a scene. Everything is computed as light and shown as sRGB.
pub(super) const LIGHT: &str = r"
struct Lamp {
    // The place, and the reach.
    at: vec4<f32>,
    // The light, and the first picture of its shadows or -1.
    light: vec4<f32>,
    // Where a spot shines to, and the cosine of half its opening; -2 shines everywhere.
    along: vec4<f32>,
    // The cosine at which the full light starts, and whether it has six pictures.
    more: vec4<f32>,
}
struct Light {
    sun: vec4<f32>,
    sun_light: vec4<f32>,
    sky: vec4<f32>,
    ground: vec4<f32>,
    ahead: vec4<f32>,
    depth: vec4<f32>,
    ends: vec4<f32>,
    texels: vec4<f32>,
    sun_faces: array<mat4x4<f32>, 3>,
    lamp_faces: array<mat4x4<f32>, 12>,
}
@group(2) @binding(0) var<uniform> light: Light;
@group(2) @binding(1) var<uniform> lamps: array<Lamp, 256>;
// For each part of the view, where the list of its lamps starts and how long it is.
@group(2) @binding(2) var cells: texture_2d<u32>;
@group(2) @binding(3) var lists: texture_2d<u32>;
@group(2) @binding(4) var sun_pictures: texture_depth_2d_array;
@group(2) @binding(5) var lamp_pictures: texture_depth_2d_array;
@group(2) @binding(6) var nearer: sampler_comparison;

const PI: f32 = 3.14159265;

fn light_part(part: f32) -> f32 {
    if (part <= 0.04045) {
        return part / 12.92;
    }
    return pow((part + 0.055) / 1.055, 2.4);
}
// sRGB as light.
fn as_light(color: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(light_part(color.r), light_part(color.g), light_part(color.b));
}

// Light of any strength as it shows: colors stay as they are up to three quarters, and what is
// brighter is pressed together and turns to white (the upper part of PBR Neutral by the Khronos
// Group; its lower part would make dim colors too strong).
fn developed(color: vec3<f32>) -> vec3<f32> {
    let own = color * light.sky.w;
    let peak = max(own.r, max(own.g, own.b));
    let start = 0.76;
    if (peak < start) {
        return shown(own);
    }
    let room = 1.0 - start;
    let pressed = 1.0 - room * room / (peak + room - start);
    let white = 1.0 - 1.0 / (0.15 * (peak - pressed) + 1.0);
    return shown(mix(own * pressed / peak, vec3<f32>(pressed), white));
}

// The light that comes from a direction of the sky or the ground.
fn sky_light(way: vec3<f32>) -> vec3<f32> {
    let grey = dot(light.sky.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let rim = mix(light.sky.rgb, vec3<f32>(grey), 0.45) * 1.25;
    let up = sqrt(clamp(way.y, 0.0, 1.0));
    let down = smoothstep(0.0, 0.12, -way.y);
    return mix(mix(rim, light.sky.rgb, up), light.ground.rgb, down);
}

// What shows behind everything in a direction, in sRGB.
fn backdrop(way: vec3<f32>, plain: vec3<f32>) -> vec3<f32> {
    if (light.ahead.w < 0.5) {
        return plain;
    }
    return developed(sky_light(way));
}

// A little of the light beside each pixel of a picture, so that edges are soft.
fn sun_part(at: vec3<f32>, layer: u32) -> f32 {
    let pixel = 1.0 / 2048.0;
    var sum = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let beside = vec2<f32>(f32(x), f32(y)) * pixel;
            sum += textureSampleCompareLevel(sun_pictures, nearer, at.xy + beside, layer, at.z);
        }
    }
    return sum / 9.0;
}
fn lamp_part(at: vec3<f32>, layer: u32) -> f32 {
    let pixel = 1.0 / 1024.0;
    var sum = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let beside = vec2<f32>(f32(x), f32(y)) * pixel;
            sum += textureSampleCompareLevel(lamp_pictures, nearer, at.xy + beside, layer, at.z);
        }
    }
    return sum / 9.0;
}

fn in_picture(clip: vec4<f32>) -> vec3<f32> {
    let at = clip.xyz / clip.w;
    return vec3<f32>(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5, at.z);
}

// How much of the sun arrives at a place. `normal` is that of the face itself.
fn sun_arrives(place: vec3<f32>, normal: vec3<f32>, depth: f32) -> f32 {
    let count = u32(light.sun.w);
    if (count == 0u) {
        return 1.0;
    }
    var layer = count - 1u;
    for (var i = 0u; i + 1u < count; i++) {
        if (depth <= light.ends[i]) {
            layer = i;
            break;
        }
    }
    let end = light.ends[count - 1u];
    if (depth > end) {
        return 1.0;
    }
    // A step away from the face, so that it does not shade itself.
    let steep = sqrt(clamp(1.0 - pow(dot(normal, light.sun.xyz), 2.0), 0.0, 1.0));
    let from = place + normal * light.texels[layer] * (0.6 + 1.6 * steep);
    let arrives = sun_part(in_picture(light.sun_faces[layer] * vec4<f32>(from, 1.0)), layer);
    return mix(arrives, 1.0, smoothstep(end * 0.92, end, depth));
}

fn lamp_arrives(lamp: Lamp, place: vec3<f32>, normal: vec3<f32>, way: vec3<f32>, far: f32) -> f32 {
    if (lamp.light.w < 0.0) {
        return 1.0;
    }
    var layer = u32(lamp.light.w);
    var wide = 1.01;
    if (lamp.more.y > 0.5) {
        // The side that the largest part of the direction names.
        let out = -way;
        let size = abs(out);
        if (size.x >= size.y && size.x >= size.z) {
            layer += select(1u, 0u, out.x > 0.0);
        } else if (size.y >= size.z) {
            layer += select(3u, 2u, out.y > 0.0);
        } else {
            layer += select(5u, 4u, out.z > 0.0);
        }
    } else {
        wide = sqrt(max(1.0 - lamp.along.w * lamp.along.w, 0.0)) / max(lamp.along.w, 0.02);
    }
    let texel = 2.0 * wide * far / 1024.0;
    let steep = sqrt(clamp(1.0 - pow(dot(normal, way), 2.0), 0.0, 1.0));
    let from = place + normal * texel * (0.6 + 1.6 * steep);
    let clip = light.lamp_faces[layer] * vec4<f32>(from, 1.0);
    if (clip.w <= 0.0) {
        return 1.0;
    }
    return lamp_part(in_picture(clip), layer);
}

// What a surface is like at one place, as light.
struct Look {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
    // How much of the light from all sides arrives.
    open: f32,
}

// The light of one source that goes to the eye: spread evenly, and mirrored (GGX).
fn answered(look: Look, normal: vec3<f32>, eye: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    let facing = dot(normal, way);
    if (facing <= 0.0) {
        return vec3<f32>(0.0);
    }
    let middle = normalize(way + eye);
    let seen = max(dot(normal, eye), 1e-4);
    let straight = max(dot(normal, middle), 0.0);
    let alpha = look.rough * look.rough;
    let square = alpha * alpha;
    let d = straight * straight * (square - 1.0) + 1.0;
    let many = square / (d * d);
    let covered = facing * sqrt(seen * seen * (1.0 - square) + square)
        + seen * sqrt(facing * facing * (1.0 - square) + square);
    let base = mix(vec3<f32>(0.04), look.color, look.metal);
    let edge = pow(1.0 - max(dot(eye, middle), 0.0), 5.0);
    let mirrored = base + (1.0 - base) * edge;
    let even_part = look.color * (1.0 - look.metal) * (1.0 - mirrored);
    return (even_part + mirrored * many * 0.5 / max(covered, 1e-5)) * facing;
}

// The light from all sides: spread evenly, and the sky as a rough or smooth surface mirrors it.
fn surrounded(look: Look, normal: vec3<f32>, eye: vec3<f32>) -> vec3<f32> {
    let around = mix(light.ground.rgb, light.sky.rgb, normal.y * 0.5 + 0.5);
    let seen = max(dot(normal, eye), 0.0);
    let base = mix(vec3<f32>(0.04), look.color, look.metal);
    let r = look.rough * vec4<f32>(-1.0, -0.0275, -0.572, 0.022) + vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let a = min(r.x * r.x, exp2(-9.28 * seen)) * r.x + r.y;
    let mirrored = base * (-1.04 * a + r.z) + 1.04 * a + r.w;
    let sky = mix(sky_light(reflect(-eye, normal)), around, look.rough);
    let even_part = look.color * (1.0 - look.metal) * around;
    return (even_part + sky * mirrored) * look.open * light.depth.z;
}

fn cell_of(position: vec2<f32>, depth: f32) -> u32 {
    let size = textureDimensions(cells);
    let clip = vec2<f32>(position.x, 1.0 - position.y);
    let column = min(u32(clip.x * 16.0), 15u);
    let row = min(u32(clip.y * 9.0), 8u);
    let slice = min(u32(log(max(depth, light.depth.x) / light.depth.x) * light.depth.y), 15u);
    let at = (slice * 9u + row) * 16u + column;
    return textureLoad(cells, vec2<u32>(at % size.x, at / size.x), 0).x;
}

// Everything that lights one place, as light.
fn lit(look: Look, place: vec3<f32>, face: vec3<f32>, normal: vec3<f32>, eye: vec3<f32>) -> vec3<f32> {
    let depth = dot(place - view.eye.xyz, light.ahead.xyz);
    var sum = surrounded(look, normal, eye);
    if (dot(normal, light.sun.xyz) > 0.0 && any(light.sun_light.rgb > vec3<f32>(0.0))) {
        sum += answered(look, normal, eye, light.sun.xyz) * light.sun_light.rgb
            * sun_arrives(place, face, depth);
    }
    if (light.depth.w < 0.5) {
        return sum;
    }
    let clip = view.matrix * vec4<f32>(place, 1.0);
    let at = clip.xy / clip.w;
    let cell = cell_of(vec2<f32>(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5), depth);
    let first = cell >> 9u;
    let wide = textureDimensions(lists).x;
    for (var i = 0u; i < (cell & 511u); i++) {
        let own = first + i;
        let lamp = lamps[textureLoad(lists, vec2<u32>(own % wide, own / wide), 0).x];
        let between = lamp.at.xyz - place;
        let far = length(between);
        if (far >= lamp.at.w) {
            continue;
        }
        let way = between / max(far, 1e-5);
        // Less with the square of the distance, and softly to nothing at the reach.
        let near = far / lamp.at.w;
        let end = clamp(1.0 - near * near * near * near, 0.0, 1.0);
        var strength = end * end / max(far * far, 1e-4);
        if (lamp.along.w > -1.5) {
            strength *= smoothstep(lamp.along.w, lamp.more.x, dot(-way, lamp.along.xyz));
        }
        if (strength <= 0.0 || dot(normal, way) <= 0.0) {
            continue;
        }
        sum += answered(look, normal, eye, way) * lamp.light.rgb * strength
            * lamp_arrives(lamp, place, face, way, far);
    }
    return sum;
}

// The finished color of a place, with haze before the backdrop.
fn finished(color: vec3<f32>, place: vec3<f32>) -> vec3<f32> {
    let own = developed(color);
    if (light.ground.w <= 0.0) {
        return own;
    }
    let way = place - view.eye.xyz;
    let far = max(dot(way, light.ahead.xyz), 0.0);
    return mix(backdrop(normalize(way), view.background.rgb), own, exp(-far * light.ground.w));
}
";

/// Bodies, and the sky behind them.
pub(super) const BODIES: &str = r"
// The direction of a place that the picture of directions gives. The places in the picture change
// over the screen, and from that follows how it lies on the surface.
fn bumped(normal: vec3<f32>, across: vec3<f32>, down: vec3<f32>, u: vec2<f32>, v: vec2<f32>, own: vec3<f32>) -> vec3<f32> {
    let a = cross(down, normal);
    let b = cross(normal, across);
    let tangent = a * u.x + b * v.x;
    let other = a * u.y + b * v.y;
    let long = max(dot(tangent, tangent), dot(other, other));
    if (long < 1e-20) {
        return normal;
    }
    // The screen can run around the surface in either way.
    let scale = inverseSqrt(long) * select(-1.0, 1.0, dot(normal, cross(across, down)) > 0.0);
    // In glTF y goes up in the picture, and the place in the picture goes down.
    return normalize(tangent * scale * own.x - other * scale * own.y + normal * own.z);
}

@fragment
fn lit_color(in: Solid, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let uv = in.uv * surface.tiles.xy;
    let own = textureSample(color_picture, repeating, uv);
    let directions = textureSample(direction_picture, repeating, uv).xyz * 2.0 - 1.0;
    let parts = textureSample(surface_picture, repeating, uv);
    let glow = textureSample(glow_picture, repeating, uv).rgb * surface.glow.rgb;
    let across = dpdx(in.place);
    let down = dpdy(in.place);
    let u = dpdx(uv);
    let v = dpdy(uv);
    let opacity = own.a * surface.color.a;
    if (cut(in.place) || (CUTS && opacity < surface.look.z)) {
        discard;
    }
    let color = as_light(in.color.rgb * surface.color.rgb) * own.rgb;
    if (!front && any(view.section.xyz != vec3<f32>(0.0))) {
        return over(shown(color) * 0.8, in.color.a);
    }
    let face = normalize(in.normal) * select(-1.0, 1.0, front);
    var normal = face;
    if (surface.look.w > 0.5) {
        let bent = vec3<f32>(directions.xy * surface.glow.w, directions.z);
        normal = bumped(face, across, down, u, v, bent);
    }
    let eye = normalize(view.eye.xyz - in.place);
    var look: Look;
    look.color = color;
    look.rough = clamp(surface.look.x * parts.g, 0.06, 1.0);
    look.metal = clamp(surface.look.y * parts.b, 0.0, 1.0);
    look.open = parts.r;
    let sum = lit(look, in.place, face, normal, eye) + glow;
    return over(finished(sum, in.place), see_through(in, opacity));
}

struct Sky {
    @builtin(position) position: vec4<f32>,
    @location(0) way: vec3<f32>,
}

@vertex
fn sky_corner(@builtin(vertex_index) corner: u32) -> Sky {
    var out: Sky;
    let at = vec2<f32>(f32((corner << 1u) & 2u), f32(corner & 2u)) * 2.0 - 1.0;
    // At the largest distance, which is 0.
    out.position = vec4<f32>(at, 0.0, 1.0);
    out.way = light.ahead.xyz + view.right.xyz * view.right.w * at.x + view.up.xyz * view.up.w * at.y;
    return out;
}

@fragment
fn sky_color(in: Sky) -> @location(0) vec4<f32> {
    let way = normalize(in.way);
    let near = max(dot(way, light.sun.xyz), 0.0);
    let halo = pow(near, 64.0) * 0.12 + smoothstep(0.9994, 0.9998, near) * 4.0;
    return vec4<f32>(developed(sky_light(way) + light.sun_light.rgb * halo), 1.0);
}
";

/// Clouds of points.
pub(super) const CLOUDS: &str = r"
@fragment
fn lit_point_color(in: Solid) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    let face = normalize(in.normal);
    var look: Look;
    look.color = as_light(in.color.rgb);
    look.rough = 0.6;
    look.metal = 0.0;
    look.open = 1.0;
    let eye = normalize(view.eye.xyz - in.place);
    return over(finished(lit(look, in.place, face, face, eye), in.place), in.color.a);
}
";
