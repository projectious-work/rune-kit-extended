//! Smoke test of the crate skeleton: the re-exported Rune Kit is usable headless.

/// The crate re-exports the pinned Rune Kit, whose neutral light and dark `Kit` build without a
/// window or GPU (`WSC-007`).
#[test]
fn reexported_kit_builds_headless() {
    let _light = rune_kit_extended::rune_kit::Kit::neutral(false);
    let _dark = rune_kit_extended::rune_kit::Kit::neutral(true);
}
