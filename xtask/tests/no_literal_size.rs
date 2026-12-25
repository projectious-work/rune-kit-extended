//! `no-literal-size` (`design-layer@v3`, journey J5).

mod support;

use support::*;

const ID: &str = "no-literal-size";

#[test]
fn j5_a_number_in_a_view_is_reported_with_file_and_line() {
    let copy = fresh_copy("sizes-found");
    assert_passes(&fitness_in(&copy, &[ID]), ID);
    let file = "src/view/grid/totals.rs";
    let line = append(
        &copy.join(file),
        "fn spaced(a: El) -> El {\n    a.gap(7.0)\n}\n",
    );
    let run = fitness_in(&copy, &[ID]);
    assert_fails_with(&run, ID, &format!("{file}:{}: .gap(7.0)", line + 1));
}

#[test]
fn j5_a_number_on_a_page_of_the_gallery_is_reported() {
    let copy = fresh_copy("sizes-gallery");
    copy_path(
        &repo_root().join("examples/gallery"),
        &copy.join("examples/gallery"),
    );
    assert_passes(&fitness_in(&copy, &[ID]), ID);
    let file = "examples/gallery/stage.rs";
    let line = append(
        &copy.join(file),
        "fn spaced(a: El) -> El {\n    a.gap(7.0).radius(3.0)\n}\n",
    );
    let run = fitness_in(&copy, &[ID]);
    assert_fails_with(&run, ID, &format!("{file}:{}: .gap(7.0)", line + 1));
}

#[test]
fn j5_a_field_of_the_layer_without_a_row_fails_the_contract() {
    const CONTRACT: &str = "token-contract-complete";
    let copy = fresh_copy("sizes-contract");
    copy_path(
        &repo_root().join("docs/token-contract.md"),
        &copy.join("docs/token-contract.md"),
    );
    // The function exists once its specification says that it is frozen.
    let spec = copy.join("docs/specs/token-contract-and-stories/v1/SPEC.toml");
    write(&spec, &read(&spec).replace("\"draft\"", "\"frozen\""));
    assert_passes(&fitness_in(&copy, &[CONTRACT]), CONTRACT);
    replace_once(
        &copy.join("src/view/tokens/design.rs"),
        "    /// Between sections, and around an empty state.\n",
        "    /// Another.\n    pub other: f32,\n    /// Between sections, and around an empty state.\n",
    );
    let run = fitness_in(&copy, &[CONTRACT]);
    assert_fails_with(
        &run,
        CONTRACT,
        "docs/token-contract.md: Space.other has no row",
    );
}
