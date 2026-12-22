//! Layer constructors and their errors (J2).

use std::sync::Arc;

use super::support::{candle, item, line, linear, samples};
use crate::model::base::{Id, ModelError};
use crate::model::plot::Layer;

fn id() -> Id {
    Id::new("a")
}

#[test]
fn ids_and_codes() {
    assert_eq!(id().as_str(), "a");
    assert_eq!(id().to_string(), "a");
    let codes = [
        (ModelError::NonFinite { index: 0 }, "non_finite"),
        (ModelError::InvalidDomain, "invalid_domain"),
        (ModelError::OutOfOrder { index: 0 }, "out_of_order"),
        (ModelError::InvalidCandle { index: 0 }, "invalid_candle"),
        (ModelError::InvalidInterval { index: 0 }, "invalid_interval"),
        (ModelError::DuplicateId { id: id() }, "duplicate_id"),
        (ModelError::UnknownId { id: id() }, "unknown_id"),
    ];
    for (error, code) in codes {
        assert_eq!(error.code(), code);
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn line_errors_by_index_then_by_rule() {
    let err = |p: &[(f64, Option<f64>)]| Layer::line(id(), samples(p)).unwrap_err();
    assert_eq!(
        err(&[(0.0, None), (2.0, None), (1.0, None)]),
        ModelError::OutOfOrder { index: 2 }
    );
    assert_eq!(
        err(&[(1.0, None), (0.0, Some(f64::NAN))]),
        ModelError::NonFinite { index: 1 }
    );
    assert_eq!(
        err(&[(1.0, None), (0.0, None), (f64::NAN, None)]),
        ModelError::OutOfOrder { index: 1 }
    );
    // Equal x values are not decreasing.
    assert!(Layer::line(id(), samples(&[(1.0, None), (1.0, None)])).is_ok());
}

#[test]
fn scatter_and_bars() {
    let unordered = samples(&[(2.0, Some(1.0)), (1.0, None)]);
    assert!(Layer::scatter(id(), unordered.clone()).is_ok());
    assert!(Layer::bars(id(), unordered.clone(), 1.0).is_ok());
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let bad = samples(&[(f64::NAN, None)]);
        assert_eq!(
            Layer::bars(id(), bad, width).unwrap_err(),
            ModelError::InvalidDomain
        );
    }
    let infinite = samples(&[(0.0, None), (0.0, Some(f64::INFINITY))]);
    assert_eq!(
        Layer::scatter(id(), infinite).unwrap_err(),
        ModelError::NonFinite { index: 1 }
    );
}

#[test]
fn candle_errors() {
    let err = |c: Vec<_>| Layer::candles(id(), Arc::from(c)).unwrap_err();
    assert_eq!(
        err(vec![candle(0, 4.0, 9.0, 5.0, 6.0)]),
        ModelError::InvalidCandle { index: 0 }
    );
    assert_eq!(
        err(vec![candle(0, 4.0, 9.0, 1.0, 10.0)]),
        ModelError::InvalidCandle { index: 0 }
    );
    let fine = candle(5, 1.0, 1.0, 1.0, 1.0);
    assert_eq!(err(vec![fine, fine]), ModelError::OutOfOrder { index: 1 });
    assert_eq!(
        err(vec![fine, candle(5, f64::NAN, 1.0, 1.0, 1.0)]),
        ModelError::NonFinite { index: 1 }
    );
    assert_eq!(
        err(vec![fine, candle(4, 2.0, 1.0, 1.0, 1.0)]),
        ModelError::InvalidCandle { index: 1 }
    );
}

#[test]
fn interval_errors() {
    let err = |v: Vec<_>| Layer::intervals(id(), v.into()).unwrap_err();
    assert_eq!(
        err(vec![item("x", 0, 2, 1)]),
        ModelError::InvalidInterval { index: 0 }
    );
    assert_eq!(
        err(vec![item("x", 0, 0, 0), item("x", 1, 0, 1)]),
        ModelError::DuplicateId { id: Id::new("x") }
    );
    assert_eq!(
        err(vec![item("x", 0, 0, 0), item("x", 1, 1, 0)]),
        ModelError::InvalidInterval { index: 1 }
    );
}

#[test]
fn a_refused_layer_leaves_the_plot_unchanged() {
    let mut state = linear();
    state.add_layer(line("a", &[(1.0, Some(1.0))])).unwrap();
    let (scene, stats) = (state.scene().clone(), state.stats());
    assert_eq!(
        state.add_layer(line("a", &[])),
        Err(ModelError::DuplicateId { id: id() })
    );
    assert_eq!(
        state.replace_layer(line("b", &[])),
        Err(ModelError::UnknownId { id: Id::new("b") })
    );
    assert_eq!((state.scene(), state.stats()), (&scene, stats));
}

#[test]
fn layers_and_plots_can_move_between_threads() {
    fn shared<T: Clone + std::fmt::Debug + Send + Sync>() {}
    shared::<Layer>();
    shared::<crate::model::plot::PlotState>();
}
