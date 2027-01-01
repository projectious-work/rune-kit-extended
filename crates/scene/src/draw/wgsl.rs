//! The shaders.

/// Shared by everything within a scene. Colors are sRGB; what is written is multiplied by opacity.
const VIEW: &str = r"
struct View {
    matrix: mat4x4<f32>,
    eye: vec4<f32>,
    light: vec4<f32>,
    section: vec4<f32>,
    // Width and height of the view in points.
    size: vec4<f32>,
}
@group(0) @binding(0) var<uniform> view: View;

fn cut(place: vec3<f32>) -> bool {
    return dot(view.section.xyz, place) + view.section.w > 0.0;
}
fn over(color: vec3<f32>, opacity: f32) -> vec4<f32> {
    return vec4<f32>(color * opacity, opacity);
}
";

const FLAT: &str = r"
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(2) @binding(0) var light: texture_2d<f32>;

struct Flat {
    @builtin(position) position: vec4<f32>,
    // Within the triangle also where it covers a pixel only in part, so that no tile shows its
    // neighbour.
    @location(0) @interpolate(perspective, centroid) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    // Whether light does not matter, whether it adds to what is below, and how round and soft.
    @location(2) look: vec4<f32>,
}

@vertex
fn flat_corner(
    @location(0) at: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) look: vec4<f32>,
) -> Flat {
    var out: Flat;
    let place = at / view.size.xy * 2.0 - 1.0;
    out.position = vec4<f32>(place.x, -place.y, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    out.look = look;
    return out;
}

@fragment
fn flat_color(in: Flat) -> @location(0) vec4<f32> {
    let far = length(in.uv);
    let pixel = fwidth(far);
    // A picture keeps its hard pixels.
    let most = vec2<i32>(textureDimensions(picture)) - 1;
    let own = textureLoad(picture, clamp(vec2<i32>(floor(in.uv)), vec2<i32>(0), most), 0);
    let color = own * in.color;
    var opacity = color.a;
    let round = in.look.z * 255.0;
    if (round > 0.5) {
        opacity *= smoothstep(0.0, 1.0, (1.0 - far) / max((round - 1.0) / 254.0, pixel));
    }
    let edge = vec2<i32>(textureDimensions(light)) - 1;
    let sum = textureLoad(light, min(vec2<i32>(in.position.xy), edge), 0).rgb;
    // Lamps that add up to more than white keep their color.
    let bright = sum / max(max(sum.r, sum.g), max(sum.b, 1.0));
    let seen = color.rgb * mix(bright, vec3<f32>(1.0), in.look.x);
    return vec4<f32>(seen * opacity, opacity * (1.0 - in.look.y));
}

// What a lamp adds to the light; it ends without an edge.
@fragment
fn lamp_color(in: Flat) -> @location(0) vec4<f32> {
    let near = max(1.0 - dot(in.uv, in.uv), 0.0);
    return vec4<f32>(in.color.rgb * near * near, 0.0);
}
";

const SOLID: &str = r"
struct Use {
    @location(4) x: vec4<f32>,
    @location(5) y: vec4<f32>,
    @location(6) z: vec4<f32>,
    @location(7) low: vec4<f32>,
    @location(8) high: vec4<f32>,
    // Opacity, and points or units to grow.
    @location(9) extra: vec2<f32>,
}

struct Solid {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
}

fn placed(own: Use, at: vec3<f32>) -> vec3<f32> {
    let p = vec4<f32>(at, 1.0);
    return vec3<f32>(dot(own.x, p), dot(own.y, p), dot(own.z, p));
}

// A direction of a body that may be longer on one axis than on another.
fn turned(own: Use, direction: vec3<f32>) -> vec3<f32> {
    let long = vec3<f32>(
        dot(vec3<f32>(own.x.x, own.y.x, own.z.x), vec3<f32>(own.x.x, own.y.x, own.z.x)),
        dot(vec3<f32>(own.x.y, own.y.y, own.z.y), vec3<f32>(own.x.y, own.y.y, own.z.y)),
        dot(vec3<f32>(own.x.z, own.y.z, own.z.z), vec3<f32>(own.x.z, own.y.z, own.z.z)),
    );
    let d = direction / max(long, vec3<f32>(1e-12));
    return vec3<f32>(dot(own.x.xyz, d), dot(own.y.xyz, d), dot(own.z.xyz, d));
}

@vertex
fn solid_corner(
    @location(0) at: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) outward: vec3<f32>,
    @location(3) value: f32,
    own: Use,
) -> Solid {
    var out: Solid;
    out.place = placed(own, at);
    out.normal = turned(own, normal);
    out.color = vec4<f32>(mix(own.low.rgb, own.high.rgb, value), own.extra.x);
    out.position = view.matrix * vec4<f32>(out.place, 1.0);
    return out;
}

// The corner of a slightly larger body, whose back shows around the body itself.
@vertex
fn ring_corner(
    @location(0) at: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) outward: vec3<f32>,
    @location(3) value: f32,
    own: Use,
) -> Solid {
    var out: Solid;
    out.place = placed(own, at);
    out.normal = turned(own, outward);
    out.color = own.low;
    let position = view.matrix * vec4<f32>(out.place, 1.0);
    let ahead = (view.matrix * vec4<f32>(out.normal, 0.0)).xy * view.size.xy;
    let long = max(length(ahead), 1e-6);
    let grow = ahead / long * own.extra.y * 2.0 / view.size.xy * position.w;
    out.position = vec4<f32>(position.xy + grow, position.zw);
    return out;
}

fn lit(place: vec3<f32>, direction: vec3<f32>, front: bool, color: vec3<f32>) -> vec3<f32> {
    if (!front && any(view.section.xyz != vec3<f32>(0.0))) {
        // The inside of a body that is cut open is even, as in a drawing.
        return color * 0.8;
    }
    let normal = normalize(direction) * select(-1.0, 1.0, front);
    let eye = normalize(view.eye.xyz - place);
    let light = 0.75 * max(dot(normal, view.light.xyz), 0.0) + 0.25 * max(dot(normal, eye), 0.0);
    let shine = pow(max(dot(normal, normalize(view.light.xyz + eye)), 0.0), 40.0) * 0.12;
    return color * mix(view.light.w, 1.0, light) + vec3<f32>(shine);
}

@fragment
fn solid_color(in: Solid, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    return over(lit(in.place, in.normal, front, in.color.rgb), in.color.a);
}

@fragment
fn ring_color(in: Solid) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    return over(in.color.rgb, in.color.a);
}

struct Cloud {
    x: vec4<f32>,
    y: vec4<f32>,
    z: vec4<f32>,
    low: vec4<f32>,
    high: vec4<f32>,
    extra: vec4<f32>,
}
@group(1) @binding(0) var<uniform> cloud: Cloud;

@vertex
fn point_corner(@location(0) corner: vec3<f32>, @location(1) point: vec4<f32>) -> Solid {
    var out: Solid;
    let own = Use(cloud.x, cloud.y, cloud.z, cloud.low, cloud.high, cloud.extra.xy);
    out.place = placed(own, point.xyz + corner * cloud.extra.y);
    out.normal = turned(own, corner);
    out.color = vec4<f32>(mix(cloud.low.rgb, cloud.high.rgb, point.w), cloud.extra.x);
    out.position = view.matrix * vec4<f32>(out.place, 1.0);
    return out;
}
";

const LINES: &str = r"
struct Line {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) color: vec4<f32>,
}

@vertex
fn line_corner(
    @builtin(vertex_index) corner: u32,
    @location(0) start: vec4<f32>,
    @location(1) end: vec4<f32>,
    @location(2) start_color: vec4<f32>,
    @location(3) end_color: vec4<f32>,
) -> Line {
    var out: Line;
    let a = view.matrix * vec4<f32>(start.xyz, 1.0);
    let b = view.matrix * vec4<f32>(end.xyz, 1.0);
    // What lies behind the camera or far beside the view is cut off before it is projected, because
    // a thin and very long triangle loses its depth.
    let near = view.eye.w;
    let from_inside = array<f32, 5>(
        a.w - near, 3.0 * a.w - a.x, 3.0 * a.w + a.x, 3.0 * a.w - a.y, 3.0 * a.w + a.y
    );
    let to_inside = array<f32, 5>(
        b.w - near, 3.0 * b.w - b.x, 3.0 * b.w + b.x, 3.0 * b.w - b.y, 3.0 * b.w + b.y
    );
    var from_part = 0.0;
    var to_part = 1.0;
    for (var i = 0; i < 5; i++) {
        let p = from_inside[i];
        let q = to_inside[i];
        if (p < 0.0 && q < 0.0) {
            to_part = -1.0;
        } else if (p < 0.0) {
            from_part = max(from_part, p / (p - q));
        } else if (q < 0.0) {
            to_part = min(to_part, p / (p - q));
        }
    }
    if (from_part > to_part) {
        out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let first = mix(a, b, from_part);
    let last = mix(a, b, to_part);
    let half_size = view.size.xy / 2.0;
    let way = (last.xy / last.w - first.xy / first.w) * half_size;
    let long = length(way);
    let along = select(vec2<f32>(1.0, 0.0), way / max(long, 1e-6), long > 1e-3);
    let across = vec2<f32>(-along.y, along.x);
    // Corners 0 to 5 are the two triangles of a rectangle.
    let is_end = corner == 1u || corner == 2u || corner == 4u;
    let is_left = corner == 0u || corner == 1u || corner == 3u;
    let part = select(from_part, to_part, is_end);
    let width = mix(start.w, end.w, part) / 2.0;
    let base = select(first, last, is_end);
    let beyond = along * select(-1.0, 1.0, is_end) * select(0.0, width, start.w == end.w);
    let beside = across * select(-1.0, 1.0, is_left) * width;
    out.position = vec4<f32>(base.xy + (beyond + beside) / half_size * base.w, base.zw);
    out.place = mix(start.xyz, end.xyz, part);
    out.color = mix(start_color, end_color, part);
    return out;
}

@fragment
fn line_color(in: Line) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    return over(in.color.rgb, in.color.a);
}
";

/// Puts the finished picture of a scene into Rune's own pass.
pub(super) const PLACE: &str = r"
struct Slot {
    // Left, top, width and height in the target, in pixels.
    rect: vec4<f32>,
    // Width and height of the target, opacity, and whether the target takes sRGB as it is.
    target_size: vec4<f32>,
    // The radius of the corners, in pixels.
    corner: vec4<f32>,
}
@group(0) @binding(0) var<uniform> slot: Slot;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var smooth_edges: sampler;

struct Placed {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn place_corner(@builtin(vertex_index) corner: u32) -> Placed {
    var out: Placed;
    let part = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let at = (slot.rect.xy + part * slot.rect.zw) / slot.target_size.xy * 2.0 - 1.0;
    out.position = vec4<f32>(at.x, -at.y, 0.0, 1.0);
    out.uv = part;
    return out;
}

fn decoded(color: vec3<f32>) -> vec3<f32> {
    let dark = color / 12.92;
    let light = pow((color + 0.055) / 1.055, vec3<f32>(2.4));
    return select(light, dark, color <= vec3<f32>(0.04045));
}

@fragment
fn place_color(in: Placed) -> @location(0) vec4<f32> {
    let color = textureSampleLevel(scene, smooth_edges, in.uv, 0.0);
    let half_size = slot.rect.zw / 2.0;
    let radius = slot.corner.x;
    let beyond = abs(in.uv * slot.rect.zw - half_size) - half_size + radius;
    let outside = length(max(beyond, vec2<f32>(0.0))) + min(max(beyond.x, beyond.y), 0.0) - radius;
    let opacity = slot.target_size.z * clamp(0.5 - outside, 0.0, 1.0);
    if (slot.target_size.w > 0.5) {
        return color * opacity;
    }
    let plain = decoded(color.rgb / max(color.a, 1e-4));
    return vec4<f32>(plain * color.a, color.a) * opacity;
}
";

/// The shaders of 2D scenes.
pub(super) fn flat() -> String {
    [VIEW, FLAT].concat()
}

/// The shaders of bodies and points.
pub(super) fn solid() -> String {
    [VIEW, SOLID].concat()
}

/// The shader of lines.
pub(super) fn lines() -> String {
    [VIEW, LINES].concat()
}
