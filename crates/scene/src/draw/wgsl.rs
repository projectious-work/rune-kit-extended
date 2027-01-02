//! The shaders.

mod lit;

/// The shaders of landscapes.
pub(super) mod land {
    const COMMON: &str = include_str!("wgsl/land/common.wgsl");
    const LIGHT: &str = include_str!("wgsl/land/light.wgsl");

    pub(in crate::draw) fn ground() -> String {
        [COMMON, include_str!("wgsl/land/ground.wgsl")].concat()
    }
    pub(in crate::draw) fn grass() -> String {
        [COMMON, include_str!("wgsl/land/grass.wgsl")].concat()
    }
    pub(in crate::draw) fn plants() -> String {
        [COMMON, include_str!("wgsl/land/plants.wgsl")].concat()
    }
    pub(in crate::draw) fn halve() -> String {
        [COMMON, include_str!("wgsl/land/halve.wgsl")].concat()
    }
    pub(in crate::draw) fn light() -> String {
        [COMMON, LIGHT].concat()
    }
    pub(in crate::draw) fn air() -> String {
        [COMMON, LIGHT, include_str!("wgsl/land/air.wgsl")].concat()
    }
    pub(in crate::draw) fn far() -> String {
        [COMMON, include_str!("wgsl/land/far.wgsl")].concat()
    }
    pub(in crate::draw) fn finish() -> String {
        [COMMON, include_str!("wgsl/land/finish.wgsl")].concat()
    }
}

/// Shared by everything within a scene. Colors are sRGB; what is written is multiplied by opacity.
const VIEW: &str = r"
struct View {
    matrix: mat4x4<f32>,
    eye: vec4<f32>,
    light: vec4<f32>,
    section: vec4<f32>,
    // Width and height of the view in points.
    size: vec4<f32>,
    // Right and up, each with how much shows on its side for each unit of distance.
    right: vec4<f32>,
    up: vec4<f32>,
    background: vec4<f32>,
}
@group(0) @binding(0) var<uniform> view: View;

fn cut(place: vec3<f32>) -> bool {
    return CUTS && dot(view.section.xyz, place) + view.section.w > 0.0;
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
    // Whether light does not matter, whether it adds to what is below, how round and soft it is,
    // and whether it is a disc.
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
    // From the points for which the corners were made to those of the view.
    let place = (at * view.eye.z + view.eye.xy) / view.size.xy * 2.0 - 1.0;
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
    // All the same across the square of a disc.
    let sharp = fwidth(in.uv.x);
    if (in.look.w > 0.5) {
        let small = min(2.0 / sharp, 1.0);
        opacity *= clamp((1.0 - far) / sharp + 0.5, 0.0, 1.0) * small * small;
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
// Three rows for each joint.
@group(0) @binding(1) var joints: texture_2d<f32>;

struct Use {
    @location(4) x: vec4<f32>,
    @location(5) y: vec4<f32>,
    @location(6) z: vec4<f32>,
    @location(7) low: vec4<f32>,
    @location(8) high: vec4<f32>,
    // Opacity, and points or units to grow.
    @location(9) extra: vec2<f32>,
    @location(10) joint: u32,
}

struct Corner {
    @location(0) at: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) outward: vec3<f32>,
    @location(3) value: f32,
    @location(11) uv: vec2<f32>,
    @location(12) color: vec4<f32>,
}

struct Solid {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) uv: vec2<f32>,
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

fn solid_at(own: Use, in: Corner) -> Solid {
    var out: Solid;
    out.place = placed(own, in.at);
    out.normal = turned(own, in.normal);
    out.color = vec4<f32>(mix(own.low.rgb, own.high.rgb, in.value) * in.color.rgb, own.extra.x);
    out.uv = in.uv;
    out.position = view.matrix * vec4<f32>(out.place, 1.0);
    return out;
}

@vertex
fn solid_corner(in: Corner, own: Use) -> Solid {
    return solid_at(own, in);
}

// The corner of a slightly larger body, whose back shows around the body itself.
fn ring_at(own: Use, in: Corner) -> Solid {
    var out: Solid;
    out.place = placed(own, in.at);
    out.normal = turned(own, in.outward);
    out.color = own.low;
    out.uv = in.uv;
    let position = view.matrix * vec4<f32>(out.place, 1.0);
    let ahead = (view.matrix * vec4<f32>(out.normal, 0.0)).xy * view.size.xy;
    let long = max(length(ahead), 1e-6);
    let grow = ahead / long * own.extra.y * 2.0 / view.size.xy * position.w;
    out.position = vec4<f32>(position.xy + grow, position.zw);
    return out;
}

@vertex
fn ring_corner(in: Corner, own: Use) -> Solid {
    return ring_at(own, in);
}

fn joint_row(at: u32) -> vec4<f32> {
    let wide = textureDimensions(joints).x;
    return textureLoad(joints, vec2<u32>(at % wide, at / wide), 0);
}

// The corner where its joints bring it.
fn posed(own: Use, in: Corner, which: vec4<u32>, weights: vec4<f32>) -> Corner {
    var x = vec4<f32>(0.0);
    var y = vec4<f32>(0.0);
    var z = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        let weight = weights[i];
        if (weight > 0.0) {
            let first = (own.joint + which[i]) * 3u;
            x += joint_row(first) * weight;
            y += joint_row(first + 1u) * weight;
            z += joint_row(first + 2u) * weight;
        }
    }
    let p = vec4<f32>(in.at, 1.0);
    var out = in;
    out.at = vec3<f32>(dot(x, p), dot(y, p), dot(z, p));
    out.normal = vec3<f32>(dot(x.xyz, in.normal), dot(y.xyz, in.normal), dot(z.xyz, in.normal));
    out.outward = vec3<f32>(dot(x.xyz, in.outward), dot(y.xyz, in.outward), dot(z.xyz, in.outward));
    return out;
}

@vertex
fn posed_corner(
    in: Corner,
    own: Use,
    @location(13) which: vec4<u32>,
    @location(14) weights: vec4<f32>,
) -> Solid {
    return solid_at(own, posed(own, in, which, weights));
}

@vertex
fn posed_ring_corner(
    in: Corner,
    own: Use,
    @location(13) which: vec4<u32>,
    @location(14) weights: vec4<f32>,
) -> Solid {
    return ring_at(own, posed(own, in, which, weights));
}

fn even(place: vec3<f32>, direction: vec3<f32>, front: bool, color: vec3<f32>) -> vec3<f32> {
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

fn shown_part(light: f32) -> f32 {
    let part = clamp(light, 0.0, 1.0);
    if (part <= 0.0031308) {
        return part * 12.92;
    }
    return 1.055 * pow(part, 1.0 / 2.4) - 0.055;
}
// Light as sRGB.
fn shown(light: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(shown_part(light.r), shown_part(light.g), shown_part(light.b));
}

// A body without a material.
@fragment
fn plain_color(in: Solid, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    return over(even(in.place, in.normal, front, in.color.rgb), in.color.a);
}

@fragment
fn ring_color(in: Solid) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    return over(in.color.rgb, in.color.a);
}
";

const SURFACE: &str = r"
struct Surface {
    // In sRGB with its opacity.
    color: vec4<f32>,
    // As light, and the strength of the picture of directions.
    glow: vec4<f32>,
    // Rough, metal, the opacity below which it is cut out, and whether it has directions.
    look: vec4<f32>,
    tiles: vec4<f32>,
}
@group(1) @binding(0) var<uniform> surface: Surface;
@group(1) @binding(1) var color_picture: texture_2d<f32>;
@group(1) @binding(2) var direction_picture: texture_2d<f32>;
@group(1) @binding(3) var surface_picture: texture_2d<f32>;
@group(1) @binding(4) var glow_picture: texture_2d<f32>;
@group(1) @binding(5) var repeating: sampler;

// A solid body stays solid; one that is see-through also takes the opacity of its picture.
fn see_through(in: Solid, opacity: f32) -> f32 {
    return select(in.color.a * opacity, 1.0, in.color.a >= 1.0);
}

// A body with a material in the even light of a drawing.
@fragment
fn solid_color(in: Solid, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let own = textureSample(color_picture, repeating, in.uv * surface.tiles.xy);
    let opacity = own.a * surface.color.a;
    if (cut(in.place) || (CUTS && opacity < surface.look.z)) {
        discard;
    }
    let color = in.color.rgb * surface.color.rgb * shown(own.rgb);
    return over(even(in.place, in.normal, front, color), see_through(in, opacity));
}

// What casts a shadow only in parts: cut open or with a cut-out.
@fragment
fn shadow_part(in: Solid) {
    let own = textureSample(color_picture, repeating, in.uv * surface.tiles.xy);
    if (cut(in.place) || own.a * surface.color.a < surface.look.z) {
        discard;
    }
}
";

const POINTS: &str = r"
struct Cloud {
    x: vec4<f32>,
    y: vec4<f32>,
    z: vec4<f32>,
    low: vec4<f32>,
    high: vec4<f32>,
    extra: vec4<f32>,
    // The camera in the coordinates of the cloud, or the direction to it with a 0 at the end.
    eye: vec4<f32>,
}
@group(1) @binding(0) var<uniform> cloud: Cloud;

@vertex
fn point_corner(@location(0) corner: vec3<f32>, @location(1) point: vec4<f32>) -> Solid {
    var out: Solid;
    let own = Use(cloud.x, cloud.y, cloud.z, cloud.low, cloud.high, cloud.extra.xy, 0u);
    // The corner is on a dome around z, which turns to the camera.
    let way = normalize(cloud.eye.xyz - point.xyz * cloud.eye.w);
    let other = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(way.y) > 0.9);
    let right = normalize(cross(other, way));
    let at = right * corner.x + cross(way, right) * corner.y + way * corner.z;
    out.place = placed(own, point.xyz + at * cloud.extra.y);
    out.normal = turned(own, at);
    out.color = vec4<f32>(mix(cloud.low.rgb, cloud.high.rgb, point.w), cloud.extra.x);
    out.uv = vec2<f32>(0.0);
    out.position = view.matrix * vec4<f32>(out.place, 1.0);
    return out;
}
";

const SPRITES: &str = r"
@group(1) @binding(0) var sprite_picture: texture_2d<f32>;
@group(1) @binding(1) var sprite_edges: sampler;

struct Sprite {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
}

@vertex
fn sprite_corner(
    @builtin(vertex_index) corner: u32,
    @location(0) at: vec3<f32>,
    @location(1) size: f32,
    @location(2) turn: f32,
    @location(3) color: vec4<f32>,
) -> Sprite {
    var out: Sprite;
    // Corners 0 to 5 are the two triangles of a square.
    let right = corner == 1u || corner == 2u || corner == 4u;
    let top = corner == 2u || corner == 4u || corner == 5u;
    let part = vec2<f32>(select(-0.5, 0.5, right), select(-0.5, 0.5, top));
    let way = vec2<f32>(cos(turn), sin(turn));
    let own = vec2<f32>(part.x * way.x - part.y * way.y, part.x * way.y + part.y * way.x) * size;
    out.place = at + view.right.xyz * own.x + view.up.xyz * own.y;
    out.uv = vec2<f32>(part.x + 0.5, 0.5 - part.y);
    out.color = color;
    out.position = view.matrix * vec4<f32>(out.place, 1.0);
    return out;
}

@fragment
fn sprite_color(in: Sprite) -> @location(0) vec4<f32> {
    let own = textureSample(sprite_picture, sprite_edges, in.uv) * in.color;
    if (cut(in.place)) {
        discard;
    }
    return over(own.rgb, own.a);
}

@fragment
fn sprite_dot(in: Sprite) -> @location(0) vec4<f32> {
    if (cut(in.place)) {
        discard;
    }
    let beside = clamp(1.0 - length(in.uv - 0.5) * 2.0, 0.0, 1.0);
    return over(in.color.rgb, in.color.a * beside * beside * (3.0 - 2.0 * beside));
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

/// Whether the shaders may leave pixels out. A GPU that sorts by depth first does less work where
/// they say that they never do.
fn start(cuts: bool) -> &'static str {
    if cuts {
        "const CUTS: bool = true;\n"
    } else {
        "const CUTS: bool = false;\n"
    }
}

/// The shaders of 2D scenes.
pub(super) fn flat() -> String {
    [start(true), VIEW, FLAT].concat()
}

/// The shaders of bodies.
pub(super) fn solid(cuts: bool) -> String {
    [start(cuts), VIEW, SOLID, SURFACE].concat()
}

/// The shaders of bodies in a scene with light of its own, and of the sky.
pub(super) fn lit(cuts: bool) -> String {
    [start(cuts), VIEW, SOLID, SURFACE, lit::LIGHT, lit::BODIES].concat()
}

/// The shaders of clouds of points.
pub(super) fn points(cuts: bool) -> String {
    [start(cuts), VIEW, SOLID, POINTS].concat()
}

/// The shaders of clouds of points in a scene with light of its own.
pub(super) fn lit_points(cuts: bool) -> String {
    [start(cuts), VIEW, SOLID, POINTS, lit::LIGHT, lit::CLOUDS].concat()
}

/// The shaders of sprites.
pub(super) fn sprites() -> String {
    [start(true), VIEW, SPRITES].concat()
}

/// The shader of lines.
pub(super) fn lines() -> String {
    [start(true), VIEW, LINES].concat()
}

#[cfg(test)]
mod tests {
    fn all() -> [String; 16] {
        [
            super::flat(),
            super::solid(true),
            super::lit(true),
            super::points(true),
            super::lit_points(true),
            super::sprites(),
            super::lines(),
            super::PLACE.to_owned(),
            super::land::ground(),
            super::land::grass(),
            super::land::plants(),
            super::land::halve(),
            super::land::light(),
            super::land::air(),
            super::land::far(),
            super::land::finish(),
        ]
    }

    #[test]
    fn lsc052_no_shader_needs_compute_or_storage() {
        for source in all() {
            assert!(!source.contains("@compute") && !source.contains("var<storage"));
        }
    }

    /// Metal knows a name from its declaration on, WGSL only after it. `let plant = plant(..)` is
    /// fine in WGSL and a failure on a Mac, where nothing of that pipeline shows then.
    #[test]
    fn no_value_is_made_by_a_function_of_its_name() {
        let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
        for source in all() {
            let code: String = source
                .lines()
                .flat_map(|line| [line.split("//").next().unwrap_or_default(), " "])
                .collect();
            for statement in code.split([';', '{', '}']) {
                let own = statement.trim_start();
                let Some(rest) = own.strip_prefix("let ").or(own.strip_prefix("var ")) else {
                    continue;
                };
                let name = rest.split(|c| !is_name(c)).next().unwrap_or_default();
                let calls = rest
                    .match_indices(&format!("{name}("))
                    .any(|(at, _)| !rest[..at].ends_with(is_name));
                assert!(!calls, "{statement}");
            }
        }
    }
}
