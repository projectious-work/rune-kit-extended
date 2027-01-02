struct Blade {
    @builtin(position) position: vec4<f32>,
    @location(0) way: vec3<f32>,
    // How far up, how far to the side, and how open it is.
    @location(1) look: vec3<f32>,
    @location(2) @interpolate(flat) color: vec3<f32>,
}

// Tiles of 32 by 32 blades. `tile` is its corner, its length and until where it is the finest.
fn blade(index: u32, tile: vec4<f32>, pieces: u32) -> Blade {
    var out: Blade;
    out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    let corners = pieces * 2u + 1u;
    let which = index / corners;
    let corner = index % corners;
    // All grades share one grid of 1/16 metres, and a coarser one keeps one of four blades.
    let step = tile.z / 32.0;
    let cell = vec2<u32>(vec2<i32>(round((tile.xy + 2048.0) * 16.0))
        + vec2<i32>(vec2<u32>(which % 32u, which / 32u)) * i32(round(step * 16.0)));
    let bits = chance(cell, 3u);
    let more = bits * 0x2545f491u;
    let at = (vec2<f32>(cell) + vec2<f32>(part_of(bits), part_of(more)) * 3.9) / 16.0 - 2048.0;
    let own = cover_at(at, 0.0);
    var high = grass_height(own, at);
    let pick = part_of((bits * 0x9e3779b1u) ^ more);
    let density = frame.trees.w * smoothstep(0.03, 0.3, high);
    if (high < 0.05 || pick > density) {
        return out;
    }
    let foot = vec3<f32>(at.x, ground(at), at.y);
    let far = distance(foot, frame.eye.xyz);
    // Towards the next grade three of four blades vanish and the fourth grows wide.
    let coarse = smoothstep(0.55, 0.95, far / tile.w);
    let twice = u32(round(step * 32.0));
    let stays = all(cell % vec2<u32>(twice) == vec2<u32>(0u));
    var wide = 0.0042 * (1.0 + 0.35 * step * 16.0) * mix(0.7, 1.3, part_of(more * 77u));
    wide *= select(1.0 - coarse, 1.0 + coarse * 0.8, stays);
    // Blades of one tuft start close together and bend away from its middle.
    let tuft = vec2<i32>(floor(at * 2.3)) + 4096;
    let tuft_bits = chance(vec2<u32>(tuft), 21u);
    let middle = (vec2<f32>(tuft - 4096) + 0.2 + 0.6 * vec2<f32>(part_of(tuft_bits), part_of(tuft_bits * 77u))) / 2.3;
    let apart = at - middle;
    let strong = mix(0.7, 1.35, part_of(tuft_bits * 131u));
    let stalk = part_of(bits * 211u) > 0.99 && own.wood < 0.3;
    high *= strong * select(1.0, 1.55, stalk);
    wide *= select(1.45, 0.6, stalk);
    high *= mix(0.45, 1.15, part_of(bits * 131u)) * select(1.0 - coarse * 0.6, 1.0, stays);
    // The last grade sinks into the ground.
    let end = frame.shades.w;
    high *= 1.0 - smoothstep(end * 0.7, end, far);
    if (wide < 0.0005 || high < 0.03) {
        return out;
    }
    // At least most of a pixel wide, so that far blades do not flicker.
    wide = max(wide, far * frame.up.w / frame.size.y * 0.75);
    let free = part_of(more * 31u) * 2.0 * PI;
    let away = vec2<f32>(cos(free), sin(free)) * 0.16 + apart + 0.07 * vec2<f32>(cos(f32(tuft_bits % 64u)), sin(f32(tuft_bits % 64u)));
    let angle = atan2(away.y, away.x) - PI * 0.5;
    let side = vec3<f32>(cos(angle), 0.0, sin(angle));
    let front = vec3<f32>(-side.z, 0.0, side.x);
    let t = f32(corner / 2u) / f32(pieces);
    let tip = corner == corners - 1u;
    let turn = select(f32(corner & 1u) * 2.0 - 1.0, 0.0, tip);
    let wind = gust(at);
    let lean = mix(0.2, 0.95, part_of(bits * 61u)) * select(1.0, 0.25, stalk);
    let push = front.xz * lean * high + wind * high * 0.9;
    // It bends and keeps its length.
    let over = t * t;
    var place = foot + vec3<f32>(push.x, 0.0, push.y) * over;
    place.y += high * t * (1.0 - 0.28 * dot(push, push) / (high * high) * t) - 0.02;
    place += side * turn * wide * (1.0 - t * t * 0.85);
    out.position = frame.clip * vec4<f32>(place, 1.0);
    let bow = normalize(vec3<f32>(-push.x * 2.0 * t, high, -push.y * 2.0 * t));
    let eye = normalize(frame.eye.xyz - place);
    var flat = normalize(cross(side, normalize(vec3<f32>(push.x * 2.0 * t, high, push.y * 2.0 * t))));
    flat = select(-flat, flat, dot(flat, eye) > 0.0);
    // Round across, and with the meadow as a whole far away.
    let meadow = upright(own.slope);
    let soft = smoothstep(6.0, 45.0, far);
    out.way = normalize(mix(flat + side * turn * 0.7, bow * 0.3 + meadow, 0.45 + 0.5 * soft));
    out.look = vec3<f32>(t, turn, mix(mix(0.07, 1.0, smoothstep(0.0, 0.9, t)), 0.8, soft * 0.5));
    let tint = mix(vec3<f32>(0.68, 0.8, 0.8), vec3<f32>(1.1, 1.18, 1.0), part_of(more * 7u));
    out.color = grass_color(at, own.lush, own.wood) * tint;
    out.color *= mix(vec3<f32>(0.8, 0.9, 0.9), vec3<f32>(1.2, 1.12, 1.0), part_of(tuft_bits * 7u));
    if (stalk) {
        out.color = mix(out.color, vec3<f32>(0.26, 0.2, 0.09), t * 0.9);
    } else if (pick < 0.02 * density) {
        out.color = mix(out.color, vec3<f32>(0.3, 0.25, 0.12), 0.75);
    }
    return out;
}
@vertex
fn blade_fine(@builtin(vertex_index) index: u32, @location(0) tile: vec4<f32>) -> Blade {
    return blade(index, tile, 4u);
}
@vertex
fn blade_usual(@builtin(vertex_index) index: u32, @location(0) tile: vec4<f32>) -> Blade {
    return blade(index, tile, 2u);
}
@vertex
fn blade_coarse(@builtin(vertex_index) index: u32, @location(0) tile: vec4<f32>) -> Blade {
    return blade(index, tile, 1u);
}
@fragment
fn blade_color(in: Blade) -> Surface {
    let t = in.look.x;
    let rib = 1.0 - 0.18 * smoothstep(0.35, 0.0, abs(in.look.y));
    let color = in.color * mix(0.6, 1.3, t) * rib;
    return surface(color, in.look.z, normalize(in.way), 0.55, 0.55);
}
