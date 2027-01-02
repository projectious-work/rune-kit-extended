// The sun on the whole land: a walk towards it over the ground and over the tops of trees.
@fragment
fn far_sun(in: Corner) -> @location(0) vec4<f32> {
    let at = (in.uv - 0.5) * LAND;
    let low = ground(at) + 0.6;
    let sun = frame.sun.xyz;
    let flat = max(length(sun.xz), 1e-3);
    let along = sun.xz / flat;
    let rise = sun.y / flat;
    var clear = 1.0;
    var bare = 1.0;
    var t = 5.0;
    for (var i = 0; i < 64; i++) {
        let place = at + along * t;
        let high = low + rise * t;
        let soil = ground(place);
        let wood = smoothstep(0.2, 0.7, cover_at(place, 1.0).wood);
        let soft = 0.018 * t + 0.6;
        bare = min(bare, clamp((high - soil) / soft + 0.5, 0.0, 1.0));
        clear = min(clear, clamp((high - soil - wood * frame.trees.z * 0.9) / (soft + 2.5) + 0.5, 0.0, 1.0));
        t = t * 1.085 + 2.0;
        if (t > 3500.0) {
            break;
        }
    }
    // Some light gets through a wood.
    return vec4<f32>(bare * mix(0.12, 1.0, clear), bare, 1.0, 1.0);
}
