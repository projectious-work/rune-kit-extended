use super::*;

fn ok(tex: &str) -> Formula {
    Formula::parse(tex, MathStyle::Display).unwrap_or_else(|e| panic!("{tex}: {e}"))
}

#[test]
fn a_formula_has_its_size_and_marks() {
    let one = ok(r"\frac{-b\pm\sqrt{b^2-4ac}}{2a}");
    let extent = one.extent();
    assert!(extent.width > 5.0 && extent.height > 1.0 && extent.depth > 0.5);
    assert!(
        one.marks()
            .iter()
            .any(|m| matches!(m, MathMark::Outline { .. }))
    );
    let small = Formula::parse(r"\frac{a}{b}", MathStyle::Text).unwrap();
    assert!(small.extent().height < ok(r"\frac{a}{b}").extent().height);
}
