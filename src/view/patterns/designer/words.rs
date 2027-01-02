//! The names and signs of the designer.

use rune::Icon;

use crate::model::base::{Id, effort};
use crate::model::form::{
    AnswerHarm, AnsweredField, DesignFault, DesignKind, DesignNode, FormDesign,
};
use crate::view::messages::{FormDesignerMessages, fill};

/// The name of a kind of field; `None` is a group.
pub(super) fn kind(texts: &FormDesignerMessages, kind: Option<&DesignKind>) -> String {
    let name = match kind {
        None => &texts.kind_group,
        Some(DesignKind::Text) => &texts.kind_text,
        Some(DesignKind::Lines) => &texts.kind_lines,
        Some(DesignKind::Email) => &texts.kind_email,
        Some(DesignKind::Number) => &texts.kind_number,
        Some(DesignKind::Date) => &texts.kind_date,
        Some(DesignKind::Flag) => &texts.kind_flag,
        Some(DesignKind::Choice) => &texts.kind_choice,
        Some(DesignKind::List) => &texts.kind_list,
        Some(DesignKind::Other(name)) => {
            return fill(&texts.kind_other, &[("kind", &effort::name(name))]);
        }
    };
    name.clone()
}

/// The name of a page, section, group or field, or its number where it has none.
pub(super) fn title(design: &FormDesign, id: &Id, texts: &FormDesignerMessages) -> String {
    let Some(node) = design.node(id) else {
        return String::new();
    };
    if !node.label().trim().is_empty() {
        return effort::name(node.label()).into_owned();
    }
    let place = design.place_of(id).map_or(1, |place| place.at + 1);
    let place = place.to_string();
    match node {
        DesignNode::Page(_) => fill(&texts.page, &[("place", &place)]),
        DesignNode::Section(_) => fill(&texts.section, &[("place", &place)]),
        DesignNode::Group(_) | DesignNode::Field(_) => texts.unnamed.clone(),
    }
}

pub(super) fn fault(texts: &FormDesignerMessages, fault: DesignFault) -> String {
    match fault {
        DesignFault::NoLabel => &texts.fault_no_label,
        DesignFault::NoOptions => &texts.fault_no_options,
        DesignFault::EmptyOption => &texts.fault_empty_option,
        DesignFault::SameOption => &texts.fault_same_option,
        DesignFault::LimitUnread => &texts.fault_limit,
        DesignFault::LimitsCrossed => &texts.fault_crossed,
        DesignFault::StartRefused => &texts.fault_start,
        DesignFault::Condition => &texts.fault_condition,
        DesignFault::NewerSetting => &texts.fault_setting,
        DesignFault::OtherKind => &texts.fault_kind,
        DesignFault::EmptyGroup => &texts.fault_empty_group,
    }
    .clone()
}

/// What a change does to the answers of a field.
pub(super) fn harm(texts: &FormDesignerMessages, field: &AnsweredField) -> String {
    let label = effort::name(&field.label);
    let label = if label.trim().is_empty() {
        texts.unnamed.as_str()
    } else {
        &label
    };
    let count = field.answers.to_string();
    let mut values = vec![("label", label), ("count", count.as_str())];
    let gone;
    let template = match &field.harm {
        AnswerHarm::Removed => &texts.harm_removed,
        AnswerHarm::OtherKind => &texts.harm_kind,
        AnswerHarm::Regrouped => &texts.harm_regrouped,
        AnswerHarm::Stricter => &texts.harm_stricter,
        AnswerHarm::OptionsGone(options) => {
            let names = options.iter().take(5).map(|option| effort::name(option));
            gone = names.collect::<Vec<_>>().join(", ");
            values.push(("options", &gone));
            &texts.harm_options
        }
    };
    fill(template, &values)
}

/// The sign of a kind; `None` is a group.
pub(super) fn sign(kind: Option<&DesignKind>) -> &'static Icon {
    match kind {
        None => &GROUP,
        Some(DesignKind::Text | DesignKind::Other(_)) => &TEXT,
        Some(DesignKind::Lines) => &LINES,
        Some(DesignKind::Email) => &EMAIL,
        Some(DesignKind::Number) => &NUMBER,
        Some(DesignKind::Date) => &DATE,
        Some(DesignKind::Flag) => &FLAG,
        Some(DesignKind::Choice) => &CHOICE,
        Some(DesignKind::List) => &LIST,
    }
}

static TEXT: Icon = Icon {
    name: "field-text",
    view: 16.0,
    body: r#"<path d="M3.5 4.5V3.3H12.5V4.5M8 3.5V12.7M6.3 12.7H9.7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
static LINES: Icon = Icon {
    name: "field-lines",
    view: 16.0,
    body: r#"<path d="M3 3.5H13M3 6.5H13M3 9.5H13M3 12.5H8.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};
static EMAIL: Icon = Icon {
    name: "field-email",
    view: 16.0,
    body: r#"<path d="M3.5 3.5H12.5A1.3 1.3 0 0 1 13.8 4.8V11.2A1.3 1.3 0 0 1 12.5 12.5H3.5A1.3 1.3 0 0 1 2.2 11.2V4.8A1.3 1.3 0 0 1 3.5 3.5ZM2.6 4.6L8 8.7L13.4 4.6" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
static NUMBER: Icon = Icon {
    name: "field-number",
    view: 16.0,
    body: r#"<path d="M6.5 3L5.2 13M10.8 3L9.5 13M3.2 6.2H13.2M2.8 9.8H12.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};
static DATE: Icon = Icon {
    name: "field-date",
    view: 16.0,
    body: r#"<path d="M4 3.8H12A1.5 1.5 0 0 1 13.5 5.3V11.8A1.5 1.5 0 0 1 12 13.3H4A1.5 1.5 0 0 1 2.5 11.8V5.3A1.5 1.5 0 0 1 4 3.8ZM2.7 6.9H13.3M5.3 2.4V4.8M10.7 2.4V4.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
static FLAG: Icon = Icon {
    name: "field-flag",
    view: 16.0,
    body: r#"<path d="M4.5 2.8H11.5A1.7 1.7 0 0 1 13.2 4.5V11.5A1.7 1.7 0 0 1 11.5 13.2H4.5A1.7 1.7 0 0 1 2.8 11.5V4.5A1.7 1.7 0 0 1 4.5 2.8ZM5.3 8.1L7.2 10L10.7 6.2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
static CHOICE: Icon = Icon {
    name: "field-choice",
    view: 16.0,
    body: r#"<circle cx="8" cy="8" r="5.3" stroke="currentColor" stroke-width="1.3" fill="none"/><circle cx="8" cy="8" r="2.3" fill="currentColor"/>"#,
};
static LIST: Icon = Icon {
    name: "field-list",
    view: 16.0,
    body: r#"<path d="M3.7 4H12.3A1.5 1.5 0 0 1 13.8 5.5V10.5A1.5 1.5 0 0 1 12.3 12H3.7A1.5 1.5 0 0 1 2.2 10.5V5.5A1.5 1.5 0 0 1 3.7 4ZM8 7.2L9.6 8.8L11.2 7.2" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
static GROUP: Icon = Icon {
    name: "field-group",
    view: 16.0,
    body: r#"<path d="M3.3 2.8H12.7V6.3H3.3ZM3.3 9.7H12.7V13.2H3.3Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};
