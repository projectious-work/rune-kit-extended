//! How the parts of a form stand in pages, sections and columns (`form-designer`).

use crate::model::base::Id;

/// The pages of a form. It names the parts of a [`FormState`](super::FormState) by their
/// identities; the order in which conditions and rules read the fields stays that of the form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormLayout {
    /// The pages in order.
    pub pages: Vec<FormPage>,
}

impl FormLayout {
    /// A form with these pages.
    pub fn new(pages: Vec<FormPage>) -> FormLayout {
        FormLayout { pages }
    }
}

/// A page of a form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormPage {
    /// Its heading; an empty one is left out.
    pub title: String,
    /// Its sections in order.
    pub sections: Vec<FormSection>,
}

impl FormPage {
    /// A page with this heading and these sections.
    pub fn new(title: impl Into<String>, sections: Vec<FormSection>) -> FormPage {
        FormPage {
            title: title.into(),
            sections,
        }
    }
}

/// Parts of a form under a heading.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormSection {
    /// Its heading; an empty one is left out.
    pub title: String,
    /// The fields and groups in order.
    pub parts: Vec<Id>,
    /// Whether fields stand in two columns where there is room. A group takes the whole width.
    pub two_columns: bool,
    /// The fields that take the whole width all the same.
    pub wide: Vec<Id>,
}

impl FormSection {
    /// A section in one column.
    pub fn new(title: impl Into<String>, parts: Vec<Id>) -> FormSection {
        FormSection {
            title: title.into(),
            parts,
            two_columns: false,
            wide: Vec::new(),
        }
    }

    /// Puts the fields into two columns, apart from these.
    pub fn two_columns(mut self, wide: Vec<Id>) -> FormSection {
        self.two_columns = true;
        self.wide = wide;
        self
    }
}
