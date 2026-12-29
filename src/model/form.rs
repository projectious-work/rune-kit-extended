//! Module `model.form`: fields, rules, conditions and checks of a form
//! (`forms-and-validation`).
//!
//! The host owns a [`FormState`], applies each [`FormEvent`] of the view to it and carries out the
//! [`FormOutput`]s: it runs checks, answers them and receives the submitted values. Date rules are
//! compiled where `model.time` is.
//!
//! A [`PropertySheet`] holds the settings of one or several objects in nested groups
//! (`property-inspector`). [`compare_records`] says what differs between two versions of a record
//! (`version-history`).

mod properties;
mod spec;
mod state;
mod versions;

pub use properties::{
    ChangeKind, Problem, Property, PropertyChange, PropertyGroup, PropertyNode, PropertyObject,
    PropertySheet, Reading, Setting, SheetStamp, ValueChange,
};
pub use spec::{
    ChoiceOption, Condition, FieldError, FieldKind, FieldSpec, FieldValue, Rule, Values,
};
pub use state::{CheckResult, FieldState, FormEvent, FormOutput, FormState};
pub use versions::{ComparedField, FieldDifference, RecordField, Version, compare_records};
