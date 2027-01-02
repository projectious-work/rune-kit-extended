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

#[cfg(feature = "action-approval")]
mod action;
#[cfg(all(feature = "barcodes", feature = "special-inputs-base"))]
mod code;
#[cfg(feature = "file-drop")]
mod files;
#[cfg(feature = "forms")]
mod group;
#[cfg(all(feature = "masked-input", feature = "special-inputs-base"))]
mod mask;
#[cfg(feature = "number-input")]
mod number;
#[cfg(feature = "property-inspector")]
mod properties;
#[cfg(feature = "record-picker")]
mod records;
mod revealed;
#[cfg(all(feature = "signature-pad", feature = "special-inputs-base"))]
mod signature;
#[cfg(feature = "forms")]
mod spec;
#[cfg(feature = "forms")]
mod state;
#[cfg(feature = "tag-input")]
mod tags;
#[cfg(any(feature = "transfer-list", feature = "tree-picker"))]
mod transfer;
#[cfg(feature = "tree-picker")]
mod tree;
#[cfg(feature = "version-history")]
mod versions;

#[cfg(feature = "action-approval")]
pub use action::{
    ActionCatalog, ActionFault, ActionField, ActionFieldKind, ActionLimits, ActionList,
    ActionRefusal, ActionSpec, ActionValue, CheckedAction, CheckedField, ProposedAction,
    ProposedValue,
};
#[cfg(all(feature = "barcodes", feature = "special-inputs-base"))]
pub use code::{BarcodeModules, CodeError, LinearKind, QrLevel, linear_code, qr_code};
#[cfg(feature = "file-drop")]
pub use files::{FileCheck, FileInfo, FileRefusal, FileRules};
#[cfg(feature = "forms")]
pub use group::{FormPart, GroupSpec, GroupState, ROW_LIMIT};
#[cfg(all(feature = "masked-input", feature = "special-inputs-base"))]
pub use mask::{MASK_LIMIT, Mask, MaskError};
#[cfg(feature = "number-input")]
pub use number::{
    Number, NumberError, NumberFormat, NumberRules, format_number, read_number, step_number,
};
#[cfg(feature = "property-inspector")]
pub use properties::{
    ChangeKind, Problem, Property, PropertyChange, PropertyGroup, PropertyNode, PropertyObject,
    PropertySheet, Reading, Setting, SheetStamp, ValueChange,
};
#[cfg(feature = "record-picker")]
pub use records::{RECORD_COLUMNS, RECORD_LIMIT, Record, RecordColumn, RecordList};
pub use revealed::revealed;
#[cfg(all(feature = "signature-pad", feature = "special-inputs-base"))]
pub use signature::{SIGNATURE_LINES, SIGNATURE_POINTS, Signature};
#[cfg(feature = "forms")]
pub use spec::{
    ChoiceOption, Condition, FieldError, FieldKind, FieldSpec, FieldValue, Rule, Values,
};
#[cfg(feature = "forms")]
pub(crate) use state::Shown;
#[cfg(feature = "forms")]
pub use state::{CheckResult, FieldState, FormEvent, FormOutput, FormState};
#[cfg(feature = "tag-input")]
pub use tags::{PASTE_LIMIT, TagAddition, TagRefusal, TagRules, add_tags, separates_tags};
#[cfg(any(feature = "transfer-list", feature = "tree-picker"))]
pub use transfer::{Cursor, Side, TransferEvent, TransferItem, TransferState};
#[cfg(feature = "tree-picker")]
pub use tree::{TreeEvent, TreeNode, TreeOutput, TreeRow, TreeState};
#[cfg(feature = "version-history")]
pub use versions::{ComparedField, FieldDifference, RecordField, Version, compare_records};
