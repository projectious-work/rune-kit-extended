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
//!
//! An [`ActionCatalog`] checks what an agent wants to do before a user approves it
//! (`action-approval`).
//!
//! The models of the advanced inputs (`advanced-inputs`): numbers of a locale, tags, two lists, a
//! tree and offered files.

mod action;
mod files;
mod group;
mod number;
mod properties;
mod records;
mod spec;
mod state;
mod tags;
mod transfer;
mod tree;
mod versions;

pub use action::{
    ActionCatalog, ActionFault, ActionField, ActionFieldKind, ActionLimits, ActionList,
    ActionRefusal, ActionSpec, ActionValue, CheckedAction, CheckedField, ProposedAction,
    ProposedValue, revealed,
};
pub use files::{FileCheck, FileInfo, FileRefusal, FileRules};
pub use group::{FormPart, GroupSpec, GroupState, ROW_LIMIT};
pub use number::{
    Number, NumberError, NumberFormat, NumberRules, format_number, read_number, step_number,
};
pub use properties::{
    ChangeKind, Problem, Property, PropertyChange, PropertyGroup, PropertyNode, PropertyObject,
    PropertySheet, Reading, Setting, SheetStamp, ValueChange,
};
pub use records::{RECORD_COLUMNS, RECORD_LIMIT, Record, RecordColumn, RecordList};
pub use spec::{
    ChoiceOption, Condition, FieldError, FieldKind, FieldSpec, FieldValue, Rule, Values,
};
pub(crate) use state::Shown;
pub use state::{CheckResult, FieldState, FormEvent, FormOutput, FormState};
pub use tags::{PASTE_LIMIT, TagAddition, TagRefusal, TagRules, add_tags, separates_tags};
pub use transfer::{Cursor, Side, TransferEvent, TransferItem, TransferState};
pub use tree::{TreeEvent, TreeNode, TreeOutput, TreeRow, TreeState};
pub use versions::{ComparedField, FieldDifference, RecordField, Version, compare_records};
