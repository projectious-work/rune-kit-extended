//! Settings of a newer release that an edit replaced.

use std::collections::BTreeMap;

use super::change::DesignNode;
use super::stored::SHOWN_IF;
use super::{DesignField, DesignGroup, DesignPart, DesignSection, Rest};
use crate::model::base::Id;

impl Rest {
    /// Forgets what could not be read where the edit gave the setting a value. What was not there before
    /// the edit stays: an undo brings it back.
    fn forget(&mut self, before: &Rest, replaced: &[(&str, bool)]) {
        for (name, is_replaced) in replaced {
            if *is_replaced && before.0.contains_key(*name) {
                self.0.remove(*name);
            }
        }
    }
}

impl DesignField {
    fn replace_from(&mut self, before: &DesignField) {
        let replaced = [
            ("help", self.help != before.help),
            ("required", self.required != before.required),
            ("least", self.least != before.least),
            ("most", self.most != before.most),
            ("start", self.start != before.start),
            ("wide", self.wide != before.wide),
            (SHOWN_IF, self.shown_if != before.shown_if),
        ];
        self.rest.forget(&before.rest, &replaced);
    }
}

impl DesignGroup {
    fn replace_from(&mut self, before: &DesignGroup) {
        let replaced = [
            ("item", self.item != before.item),
            ("min", self.min != before.min),
            ("max", self.max != before.max),
            (SHOWN_IF, self.shown_if != before.shown_if),
        ];
        self.rest.forget(&before.rest, &replaced);
        let fields: BTreeMap<&Id, _> = before.fields.iter().map(|f| (&f.id, f)).collect();
        for field in &mut self.fields {
            if let Some(before) = fields.get(&field.id) {
                field.replace_from(before);
            }
        }
    }
}

impl DesignSection {
    fn replace_from(&mut self, before: &DesignSection) {
        let replaced = [("columns", self.two_columns != before.two_columns)];
        self.rest.forget(&before.rest, &replaced);
        let parts: BTreeMap<&Id, _> = before.parts.iter().map(|p| (p.id(), p)).collect();
        for part in &mut self.parts {
            match (parts.get(part.id()).copied(), part) {
                (Some(DesignPart::Field(before)), DesignPart::Field(now)) => {
                    now.replace_from(before)
                }
                (Some(DesignPart::Group(before)), DesignPart::Group(now)) => {
                    now.replace_from(before)
                }
                _ => {}
            }
        }
    }
}

impl DesignNode {
    /// Takes the place of this node: a setting that it changes is no longer one of a newer release.
    pub(super) fn replace_from(&mut self, before: &DesignNode) {
        match (self, before) {
            (DesignNode::Field(now), DesignNode::Field(before)) => now.replace_from(before),
            (DesignNode::Group(now), DesignNode::Group(before)) => now.replace_from(before),
            (DesignNode::Section(now), DesignNode::Section(before)) => now.replace_from(before),
            (DesignNode::Page(now), DesignNode::Page(before)) => {
                let all = before.sections.iter();
                let sections: BTreeMap<&Id, _> = all.map(|s| (&s.id, s)).collect();
                for section in &mut now.sections {
                    if let Some(before) = sections.get(&section.id) {
                        section.replace_from(before);
                    }
                }
            }
            _ => {}
        }
    }
}
