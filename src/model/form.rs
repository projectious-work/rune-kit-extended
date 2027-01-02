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
//! A `FormDesign` is a form as data, which a user puts together without code (`form-designer`).
//!
//! An [`ActionCatalog`] checks what an agent wants to do before a user approves it
//! (`action-approval`).
//!
//! [`Conditions`] are tests of values that the host names, joined by and and or (`rule-editor`).
//!
//! The models of the advanced inputs (`advanced-inputs`): numbers of a locale, tags, two lists, a
//! tree and offered files.

mod action;
mod attachment;
#[cfg(feature = "special-inputs")]
mod code;
#[cfg(feature = "conditions")]
mod conditions;
#[cfg(feature = "form-designer")]
mod design;
mod files;
mod group;
mod layout;
#[cfg(feature = "special-inputs")]
mod mask;
mod number;
mod properties;
mod records;
#[cfg(feature = "special-inputs")]
mod signature;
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
pub use attachment::{Attachment, AttachmentState};
#[cfg(feature = "special-inputs")]
pub use code::{BarcodeModules, CodeError, LinearKind, QrLevel, linear_code, qr_code};
#[cfg(feature = "conditions")]
pub(crate) use conditions::first_value;
#[cfg(feature = "rule-editor")]
pub(crate) use conditions::free;
#[cfg(feature = "conditions")]
pub use conditions::{
    Conditions, FACT_LENGTH, Fact, FactAnswer, FactField, FactKind, FieldTest, TEST_DEPTH,
    TEST_LIMIT, TestFault, TestGroup, TestOp, TestPart, TestProblem,
};
#[cfg(all(feature = "rule-editor", feature = "serde"))]
pub(crate) use conditions::{StoredPart, StoredValue};
#[cfg(feature = "form-designer")]
pub use design::{
    AnswerHarm, AnsweredField, DESIGN_BYTES, DESIGN_OPTIONS, DESIGN_PAGES, DESIGN_PARTS,
    DESIGN_SECTIONS, DESIGN_TEXT, DesignChange, DesignFault, DesignField, DesignGroup, DesignKind,
    DesignNode, DesignOption, DesignPage, DesignPart, DesignPlace, DesignProblem, DesignSection,
    FormDesign,
};
pub use files::{FileCheck, FileInfo, FileRefusal, FileRules};
pub use group::{FormPart, GroupSpec, GroupState, ROW_LIMIT};
pub use layout::{FormLayout, FormPage, FormSection};
#[cfg(feature = "special-inputs")]
pub use mask::{MASK_LIMIT, Mask, MaskError};
pub use number::{
    Number, NumberError, NumberFormat, NumberRules, format_number, read_number, step_number,
};
pub use properties::{
    ChangeKind, Problem, Property, PropertyChange, PropertyGroup, PropertyNode, PropertyObject,
    PropertySheet, Reading, Setting, SheetStamp, ValueChange,
};
pub use records::{RECORD_COLUMNS, RECORD_LIMIT, Record, RecordColumn, RecordList};
#[cfg(feature = "special-inputs")]
pub use signature::{SIGNATURE_LINES, SIGNATURE_POINTS, Signature};
pub use spec::{
    ChoiceOption, Condition, FieldError, FieldKind, FieldSpec, FieldValue, Rule, Values,
};
pub(crate) use state::Shown;
pub use state::{CheckResult, FieldState, FormEvent, FormOutput, FormState};
pub use tags::{PASTE_LIMIT, TagAddition, TagRefusal, TagRules, add_tags, separates_tags};
pub use transfer::{Cursor, Side, TransferEvent, TransferItem, TransferState};
pub use tree::{TreeEvent, TreeNode, TreeOutput, TreeRow, TreeState};
pub use versions::{ComparedField, FieldDifference, RecordField, Version, compare_records};
