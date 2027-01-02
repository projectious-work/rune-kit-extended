//! `dashboard-layouts@v2`, the part `LinkContext`: what linked panels share.

use rune_kit_extended::model::base::{LinkChange, LinkContext, LinkFilter, LinkRange};

use crate::helpers::{id, ids};

fn one_of(values: &[&str]) -> LinkFilter {
    LinkFilter::OneOf(values.iter().map(|v| (*v).to_owned()).collect())
}

/// `DSH-020`: the context holds filters by field, a selection and a viewport.
#[test]
fn dsh020_the_context_holds_filters_selection_and_viewport() {
    let mut link = LinkContext::default();
    assert!(link.filters().is_empty());
    assert!(link.selection().is_empty());
    assert_eq!(link.viewport(), None);
    let range = LinkRange::new(1.0, 5.0).unwrap();
    link.filter(id("grid"), id("city"), Some(one_of(&["Bonn", "Ulm"])));
    link.filter(id("chart"), id("price"), Some(LinkFilter::Within(range)));
    link.select(id("grid"), ids(&["r1", "r2"]));
    link.view(id("chart"), Some(range));
    assert_eq!(link.filters().len(), 2);
    assert_eq!(link.filters()[&id("city")], one_of(&["Bonn", "Ulm"]));
    assert_eq!(link.filters()[&id("price")], LinkFilter::Within(range));
    assert!(link.selection().iter().eq(&ids(&["r1", "r2"])));
    assert_eq!(link.viewport(), Some(range));
    link.filter(id("grid"), id("city"), None);
    assert_eq!(link.filters().len(), 1);
}

/// `DSH-021`, J5.1: a change gives one event that names its source; the same again gives none.
#[test]
fn dsh021_a_change_is_told_once_with_its_source() {
    let mut link = LinkContext::default();
    let event = link.select(id("grid"), ids(&["r1"])).unwrap();
    assert_eq!(event.source, id("grid"));
    assert!(event.is_from(&id("grid")));
    assert!(!event.is_from(&id("chart")));
    assert_eq!(
        event.change,
        LinkChange::Selection(ids(&["r1"]).into_iter().collect())
    );
    assert!(link.select(id("grid"), ids(&["r1"])).is_none());
    assert!(link.select(id("chart"), ids(&["r1"])).is_none());

    let filter = Some(one_of(&["Bonn"]));
    let event = link
        .filter(id("chart"), id("city"), filter.clone())
        .unwrap();
    assert_eq!(event.source, id("chart"));
    let expected = LinkChange::Filter {
        field: id("city"),
        filter: filter.clone(),
    };
    assert_eq!(event.change, expected);
    assert!(link.filter(id("grid"), id("city"), filter).is_none());
    assert!(link.filter(id("grid"), id("unused"), None).is_none());

    let range = LinkRange::new(0.0, 1.0).unwrap();
    let event = link.view(id("chart"), Some(range)).unwrap();
    assert_eq!(event.change, LinkChange::Viewport(Some(range)));
    assert!(link.view(id("grid"), Some(range)).is_none());
    assert!(link.view(id("grid"), None).is_some());
    assert!(link.view(id("grid"), None).is_none());
}

/// `DSH-022`: a range that is not finite or not increasing is refused.
#[test]
fn dsh022_a_range_has_to_be_finite_and_increasing() {
    for (low, high) in [
        (f64::NAN, 1.0),
        (0.0, f64::NAN),
        (f64::NEG_INFINITY, 0.0),
        (0.0, f64::INFINITY),
    ] {
        assert_eq!(LinkRange::new(low, high).unwrap_err().code(), "non_finite");
    }
    for (low, high) in [(1.0, 1.0), (2.0, 1.0)] {
        assert_eq!(
            LinkRange::new(low, high).unwrap_err().code(),
            "invalid_domain"
        );
    }
    let range = LinkRange::new(-1.0, 2.5).unwrap();
    assert!((range.low() + 1.0).abs() < f64::EPSILON);
    assert!((range.high() - 2.5).abs() < f64::EPSILON);
}
