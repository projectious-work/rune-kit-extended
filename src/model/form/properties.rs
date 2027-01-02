//! The settings of one or several objects in nested groups (`property-inspector`).

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use super::spec::{FieldError, FieldKind, FieldSpec, FieldValue, Rule, Values};
use super::state::{FieldState, rule_error};
use crate::model::base::{Id, ModelError};

/// One setting: a value with a label, a kind, rules and a default.
#[derive(Clone, Debug)]
pub struct Setting {
    spec: FieldSpec,
    default: FieldValue,
    read_only: bool,
}

impl Setting {
    /// A setting whose default is the empty value of its kind.
    pub fn new(id: impl Into<String>, label: impl Into<String>, kind: FieldKind) -> Setting {
        Setting {
            default: kind.empty(),
            spec: FieldSpec::new(id, label, kind),
            read_only: false,
        }
    }

    /// Adds a rule. The first rule that fails gives the error.
    pub fn rule(mut self, rule: Rule) -> Setting {
        self.spec = self.spec.rule(rule);
        self
    }

    /// Sets the help line.
    pub fn help(mut self, help: impl Into<String>) -> Setting {
        self.spec = self.spec.help(help);
        self
    }

    /// The value of an object that holds none, and the value after a reset.
    pub fn default(mut self, value: FieldValue) -> Setting {
        self.default = value;
        self
    }

    /// The user sees the value but cannot change or reset it.
    pub fn read_only(mut self) -> Setting {
        self.read_only = true;
        self
    }

    /// Identity, label, kind, rules and help.
    pub fn spec(&self) -> &FieldSpec {
        &self.spec
    }

    /// The default.
    pub fn default_value(&self) -> &FieldValue {
        &self.default
    }

    /// Whether the user cannot change it.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }
}

/// Settings and further groups under a heading.
#[derive(Clone, Debug)]
pub struct PropertyGroup {
    /// Its identity.
    pub id: Id,
    /// Its heading.
    pub label: String,
    /// What it holds, in order.
    pub children: Vec<Property>,
}

impl PropertyGroup {
    /// A group with these children.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        children: Vec<Property>,
    ) -> PropertyGroup {
        PropertyGroup {
            id: Id::new(id),
            label: label.into(),
            children,
        }
    }
}

/// An entry of a sheet or of a group.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Property {
    /// A group of entries.
    Group(PropertyGroup),
    /// One setting.
    Setting(Setting),
}

impl From<PropertyGroup> for Property {
    fn from(group: PropertyGroup) -> Property {
        Property::Group(group)
    }
}

impl From<Setting> for Property {
    fn from(setting: Setting) -> Property {
        Property::Setting(setting)
    }
}

/// One selected object and the values that it holds. A setting without a value has its default.
#[derive(Clone, Debug)]
pub struct PropertyObject {
    /// Its identity.
    pub id: Id,
    /// The values by setting.
    pub values: BTreeMap<Id, FieldValue>,
}

impl PropertyObject {
    /// An object that holds no value.
    pub fn new(id: impl Into<String>) -> PropertyObject {
        PropertyObject {
            id: Id::new(id),
            values: BTreeMap::new(),
        }
    }

    /// Sets one value.
    pub fn value(mut self, setting: impl Into<String>, value: FieldValue) -> PropertyObject {
        self.values.insert(Id::new(setting), value);
        self
    }
}

/// The new value of one setting of one object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueChange {
    /// The object.
    pub object: Id,
    /// The setting.
    pub setting: Id,
    /// The value before; the default if the object held none.
    pub before: FieldValue,
    /// The value after.
    pub after: FieldValue,
}

/// What the user did to get a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Typed or chose a value.
    Edit,
    /// Went back to the default.
    Reset,
}

/// One completed action of the user, as one step for the host's undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyChange {
    /// What the user did.
    pub kind: ChangeKind,
    /// Each value that differs, never empty when the inspector proposes it.
    pub changes: Vec<ValueChange>,
}

impl PropertyChange {
    /// The change that undoes this one.
    pub fn inverse(&self) -> PropertyChange {
        let back = |c: &ValueChange| ValueChange {
            before: c.after.clone(),
            after: c.before.clone(),
            ..c.clone()
        };
        PropertyChange {
            kind: self.kind,
            changes: self.changes.iter().map(back).collect(),
        }
    }
}

/// The value of a setting over the selected objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// All have this value.
    Same(FieldValue),
    /// The values differ.
    Mixed,
}

/// Why the value of a setting is not accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The value does not fit the kind of the setting, such as an unknown option.
    Unreadable,
    /// A rule fails, or the host refused the value.
    Invalid(FieldError),
}

/// One group or setting in the order of the sheet.
#[derive(Clone, Debug)]
pub struct PropertyNode {
    id: Id,
    depth: usize,
    /// The index after the last node below this one.
    end: usize,
    content: Content,
}

#[derive(Clone, Debug)]
enum Content {
    Group { label: String },
    Setting { index: usize },
}

impl PropertyNode {
    /// The identity of the group or setting.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The number of groups around it.
    pub fn depth(&self) -> usize {
        self.depth
    }
}

/// What follows from the values of one setting, or the number below a group.
#[derive(Clone, Debug, Default)]
struct Summary {
    reading: Option<Reading>,
    problem: Option<Problem>,
    changed: usize,
    /// The changed settings that a reset would write.
    resettable: usize,
    /// Another one whenever the reading changes.
    stamp: SheetStamp,
}

/// Stands for one sheet or one selection of it, so that a view notices a change. Two stamps are
/// equal only if one is a copy of the other: the library needs no counter for them, and a sheet
/// that takes the place of another one never has its stamps.
#[derive(Clone, Debug, Default)]
pub struct SheetStamp(Arc<()>);

impl PartialEq for SheetStamp {
    fn eq(&self, other: &SheetStamp) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SheetStamp {}

impl Hash for SheetStamp {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

/// The settings of a sheet and the values of the selected objects. The host owns it, fills it with
/// [`PropertySheet::set_objects`] and applies the changes that it accepts.
///
/// What is derived from the values is computed when they change, so that reading it costs nothing.
///
/// ```
/// # use rune_kit_extended::model::form::{
/// #     FieldKind, FieldValue, PropertyObject, PropertySheet, Reading, Setting,
/// # };
/// let name = Setting::new("name", "Name", FieldKind::Text);
/// let mut sheet = PropertySheet::new(vec![name.into()])?;
/// sheet.set_objects(vec![PropertyObject::new("a"), PropertyObject::new("b")])?;
/// let text = FieldValue::Text("Box".into());
/// let change = sheet.propose_edit("name", text.clone()).ok().flatten();
/// if let Some(change) = &change {
///     assert_eq!(change.changes.len(), 2);
///     sheet.apply(change);
/// }
/// assert_eq!(sheet.value("name"), Some(&Reading::Same(text)));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct PropertySheet {
    nodes: Vec<PropertyNode>,
    settings: Vec<Setting>,
    by_id: BTreeMap<Id, usize>,
    objects: Vec<PropertyObject>,
    summaries: Vec<Summary>,
    rejected: BTreeMap<Id, String>,
    /// The settings of one object, for rules that read others; empty without such a rule.
    holders: Vec<FieldState>,
    instance: SheetStamp,
    selection: SheetStamp,
}

impl Default for PropertySheet {
    /// A sheet without settings.
    fn default() -> PropertySheet {
        PropertySheet {
            nodes: Vec::new(),
            settings: Vec::new(),
            by_id: BTreeMap::new(),
            objects: Vec::new(),
            summaries: Vec::new(),
            rejected: BTreeMap::new(),
            holders: Vec::new(),
            instance: SheetStamp::default(),
            selection: SheetStamp::default(),
        }
    }
}

impl PropertySheet {
    /// A sheet without selected objects.
    ///
    /// # Errors
    ///
    /// `duplicate_id` if two groups or settings have one identity, `unknown_id` if a rule names a
    /// setting that the sheet lacks or a default does not fit the kind of its setting.
    pub fn new(properties: Vec<Property>) -> Result<PropertySheet, ModelError> {
        let mut sheet = PropertySheet::default();
        sheet.add(properties, 0)?;
        sheet.check_settings()?;
        sheet.recompute();
        Ok(sheet)
    }

    fn add(&mut self, properties: Vec<Property>, depth: usize) -> Result<(), ModelError> {
        for property in properties {
            let index = self.nodes.len();
            let (id, content, children) = match property {
                Property::Group(group) => {
                    let content = Content::Group { label: group.label };
                    (group.id, content, group.children)
                }
                Property::Setting(setting) => {
                    let id = setting.spec.id.clone();
                    let content = Content::Setting {
                        index: self.settings.len(),
                    };
                    self.settings.push(setting);
                    (id, content, Vec::new())
                }
            };
            if self.by_id.insert(id.clone(), index).is_some() {
                return Err(ModelError::DuplicateId { id });
            }
            self.nodes.push(PropertyNode {
                id,
                depth,
                end: index + 1,
                content,
            });
            self.add(children, depth + 1)?;
            self.nodes[index].end = self.nodes.len();
        }
        Ok(())
    }

    fn check_settings(&mut self) -> Result<(), ModelError> {
        let mut reads_others = false;
        for setting in &self.settings {
            if !setting.spec.kind.takes(&setting.default) {
                return Err(ModelError::UnknownId {
                    id: setting.spec.id.clone(),
                });
            }
            for rule in &setting.spec.rules {
                reads_others |= matches!(rule, Rule::Custom(..)) || rule.other().is_some();
                if let Some(other) = rule.other()
                    && self.setting(other.as_str()).is_none()
                {
                    return Err(ModelError::UnknownId { id: other.clone() });
                }
            }
        }
        if reads_others {
            let held = |s: &Setting| FieldState::holding(s.spec.clone(), s.default.clone());
            self.holders = self.settings.iter().map(held).collect();
        }
        Ok(())
    }

    /// Takes the selected objects and their values. Values of unknown settings are kept and not
    /// shown.
    ///
    /// # Errors
    ///
    /// `duplicate_id` if two objects have one identity; then nothing changes.
    pub fn set_objects(&mut self, objects: Vec<PropertyObject>) -> Result<(), ModelError> {
        let mut seen = BTreeSet::new();
        if let Some(twice) = objects.iter().find(|o| !seen.insert(&o.id)) {
            return Err(ModelError::DuplicateId {
                id: twice.id.clone(),
            });
        }
        // New values of the same objects are not another selection: typed text stays.
        let same = objects.len() == self.objects.len()
            && self.objects.iter().all(|o| seen.contains(&o.id));
        let refused = self.refused_values();
        if !same {
            self.selection = SheetStamp::default();
            self.rejected.clear();
        }
        self.objects = objects;
        // A rejection ends with the value that it was about (`PRP-004`).
        let now = self.refused_values();
        self.rejected.retain(|setting, _| {
            let of = |(key, _): &(&(Id, Id), &FieldValue)| key.0 == *setting;
            refused.iter().filter(of).eq(now.iter().filter(of))
        });
        self.recompute();
        Ok(())
    }

    /// The values of the rejected settings, by setting and object.
    fn refused_values(&self) -> BTreeMap<(Id, Id), FieldValue> {
        let mut values = BTreeMap::new();
        for id in self.rejected.keys() {
            let Some(setting) = self.setting(id.as_str()) else {
                continue;
            };
            for object in &self.objects {
                let value = PropertySheet::effective(object, setting);
                values.insert((id.clone(), object.id.clone()), value.clone());
            }
        }
        values
    }

    /// The selected objects.
    pub fn objects(&self) -> &[PropertyObject] {
        &self.objects
    }

    /// Writes the new values of a change. Objects and settings that the sheet lacks are skipped.
    /// A value that does not fit its kind is written as given, so that the inverse of a change
    /// restores what was there; the sheet reports it as a [`Problem`].
    pub fn apply(&mut self, change: &PropertyChange) {
        let at: BTreeMap<&Id, usize> = self
            .objects
            .iter()
            .enumerate()
            .map(|(at, o)| (&o.id, at))
            .collect();
        let found: Vec<(usize, &ValueChange)> = change
            .changes
            .iter()
            .filter_map(|c| Some((*at.get(&c.object)?, c)))
            .collect();
        for (object, value) in found {
            if self.setting(value.setting.as_str()).is_some() {
                self.rejected.remove(&value.setting);
                let values = &mut self.objects[object].values;
                values.insert(value.setting.clone(), value.after.clone());
            }
        }
        self.recompute();
    }

    /// Shows the host's reason for refusing a value until the value or the selection changes.
    ///
    /// # Errors
    ///
    /// `unknown_id` if the sheet has no such setting.
    pub fn reject(&mut self, setting: &str, text: impl Into<String>) -> Result<(), ModelError> {
        if self.setting(setting).is_none() {
            return Err(ModelError::UnknownId {
                id: Id::new(setting),
            });
        }
        self.rejected.insert(Id::new(setting), text.into());
        self.recompute();
        Ok(())
    }

    /// Groups and settings in order, each group before what it holds.
    pub fn nodes(&self) -> &[PropertyNode] {
        &self.nodes
    }

    fn node(&self, id: &str) -> Option<usize> {
        self.by_id.get(&Id::new(id)).copied()
    }

    /// The setting of a node, if it is one.
    pub fn setting_at(&self, node: usize) -> Option<&Setting> {
        match self.nodes.get(node)?.content {
            Content::Setting { index } => self.settings.get(index),
            Content::Group { .. } => None,
        }
    }

    /// One setting.
    pub fn setting(&self, id: &str) -> Option<&Setting> {
        self.setting_at(self.node(id)?)
    }

    /// The label of a group or setting.
    pub fn label(&self, id: &str) -> Option<&str> {
        let node = self.nodes.get(self.node(id)?)?;
        match &node.content {
            Content::Group { label } => Some(label),
            Content::Setting { index } => Some(&self.settings.get(*index)?.spec.label),
        }
    }

    fn summary(&self, id: &str) -> Option<&Summary> {
        self.summaries.get(self.node(id)?)
    }

    /// The value of a setting over the selected objects; `None` without objects.
    pub fn value(&self, setting: &str) -> Option<&Reading> {
        self.summary(setting)?.reading.as_ref()
    }

    /// Whether a selected object differs from the default, or any setting below a group does.
    pub fn changed(&self, id: &str) -> bool {
        self.changed_count(id) > 0
    }

    /// The number of changed settings below a group; 0 or 1 for a setting.
    pub fn changed_count(&self, id: &str) -> usize {
        self.summary(id).map_or(0, |s| s.changed)
    }

    /// Whether [`PropertySheet::propose_reset`] would propose something. Unlike that call, it
    /// costs nothing, so that a view can ask in each frame.
    pub fn resettable(&self, id: &str) -> bool {
        self.summary(id).is_some_and(|s| s.resettable > 0)
    }

    /// Why the value of a setting is not accepted: the first object with a problem decides.
    pub fn problem(&self, setting: &str) -> Option<&Problem> {
        self.summary(setting)?.problem.as_ref()
    }

    /// A stamp that changes when the value of a setting does, so that a view can tell what it
    /// knew about an earlier value.
    #[cfg(feature = "patterns-base")]
    pub(crate) fn value_stamp(&self, setting: &str) -> SheetStamp {
        self.summary(setting)
            .map_or_else(SheetStamp::default, |s| s.stamp.clone())
    }

    /// A stamp of the groups and settings; it differs for each new sheet.
    pub fn instance(&self) -> SheetStamp {
        self.instance.clone()
    }

    /// A stamp that changes when other objects are selected.
    pub fn selection(&self) -> SheetStamp {
        self.selection.clone()
    }

    fn effective<'a>(object: &'a PropertyObject, setting: &'a Setting) -> &'a FieldValue {
        let held = object.values.get(&setting.spec.id);
        held.unwrap_or(&setting.default)
    }

    /// Lets the rules read the settings of `object`.
    fn hold(holders: &mut [FieldState], settings: &[Setting], object: &PropertyObject) {
        for (holder, setting) in holders.iter_mut().zip(settings) {
            holder.hold(PropertySheet::effective(object, setting).clone());
        }
    }

    fn recompute(&mut self) {
        let mut summaries = vec![Summary::default(); self.nodes.len()];
        let at: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| self.setting_at(i).is_some())
            .collect();
        let mut holders = std::mem::take(&mut self.holders);
        for object in &self.objects {
            PropertySheet::hold(&mut holders, &self.settings, object);
            for (&node, setting) in at.iter().zip(&self.settings) {
                let value = PropertySheet::effective(object, setting);
                let summary = &mut summaries[node];
                summary.reading = Some(match summary.reading.take() {
                    None => Reading::Same(value.clone()),
                    Some(Reading::Same(first)) if first == *value => Reading::Same(first),
                    Some(_) => Reading::Mixed,
                });
                summary.changed |= usize::from(*value != setting.default);
                summary.resettable |= usize::from(*value != setting.default && !setting.read_only);
                if summary.problem.is_none() {
                    summary.problem = if setting.spec.kind.takes(value) {
                        rule_error(&setting.spec, value, &Values::of(&holders))
                            .map(Problem::Invalid)
                    } else {
                        Some(Problem::Unreadable)
                    };
                }
            }
        }
        self.holders = holders;
        for (id, text) in &self.rejected {
            if let Some(&node) = self.by_id.get(id) {
                let refused = Problem::Invalid(FieldError::Rejected(text.clone()));
                summaries[node].problem.get_or_insert(refused);
            }
        }
        // Children stand behind their group, so one pass from the end counts them.
        for node in (0..self.nodes.len()).rev() {
            if self.setting_at(node).is_none() {
                let mut child = node + 1;
                while child < self.nodes[node].end {
                    summaries[node].changed += summaries[child].changed;
                    summaries[node].resettable += summaries[child].resettable;
                    child = self.nodes[child].end;
                }
            }
        }
        for (new, old) in summaries.iter_mut().zip(&self.summaries) {
            if new.reading == old.reading {
                new.stamp = old.stamp.clone();
            }
        }
        self.summaries = summaries;
    }

    /// The change that gives each selected object this value. `None` if nothing would differ, or
    /// the setting is unknown or read-only, or the value does not fit its kind.
    ///
    /// # Errors
    ///
    /// The first rule that the value fails for one of the objects.
    pub fn propose_edit(
        &self,
        setting: &str,
        value: FieldValue,
    ) -> Result<Option<PropertyChange>, FieldError> {
        let Some(found) = self.setting(setting) else {
            return Ok(None);
        };
        if found.read_only || !found.spec.kind.takes(&value) {
            return Ok(None);
        }
        let differing: Vec<&PropertyObject> = self
            .objects
            .iter()
            .filter(|o| *PropertySheet::effective(o, found) != value)
            .collect();
        let mut holders = self.holders.clone();
        let place = self
            .settings
            .iter()
            .position(|s| s.spec.id == found.spec.id);
        for object in &differing {
            PropertySheet::hold(&mut holders, &self.settings, object);
            if let Some(holder) = place.and_then(|at| holders.get_mut(at)) {
                holder.hold(value.clone());
            }
            if let Some(error) = rule_error(&found.spec, &value, &Values::of(&holders)) {
                return Err(error);
            }
        }
        let change = |object: &&PropertyObject| ValueChange {
            object: object.id.clone(),
            setting: found.spec.id.clone(),
            before: PropertySheet::effective(object, found).clone(),
            after: value.clone(),
        };
        let changes: Vec<ValueChange> = differing.iter().map(change).collect();
        Ok((!changes.is_empty()).then_some(PropertyChange {
            kind: ChangeKind::Edit,
            changes,
        }))
    }

    /// The change that takes a setting, or every setting below a group, back to the default.
    /// Read-only settings stay. `None` if nothing would differ.
    pub fn propose_reset(&self, id: &str) -> Option<PropertyChange> {
        let first = self.node(id)?;
        let mut changes = Vec::new();
        for node in first..self.nodes[first].end {
            let Some(setting) = self.setting_at(node).filter(|s| !s.read_only) else {
                continue;
            };
            for object in &self.objects {
                let before = PropertySheet::effective(object, setting);
                if *before != setting.default {
                    changes.push(ValueChange {
                        object: object.id.clone(),
                        setting: setting.spec.id.clone(),
                        before: before.clone(),
                        after: setting.default.clone(),
                    });
                }
            }
        }
        (!changes.is_empty()).then_some(PropertyChange {
            kind: ChangeKind::Reset,
            changes,
        })
    }

    /// The nodes to show, in order. Without a query, those not inside a folded group. With one,
    /// each setting whose label or help, or the label of a group above it, holds every word,
    /// together with its groups.
    pub fn rows(&self, folded: &BTreeSet<Id>, query: &str) -> Vec<usize> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        if words.is_empty() {
            let mut rows = Vec::new();
            let mut node = 0;
            while let Some(next) = self.nodes.get(node) {
                rows.push(node);
                let closed =
                    matches!(next.content, Content::Group { .. }) && folded.contains(&next.id);
                node = if closed { next.end } else { node + 1 };
            }
            return rows;
        }
        self.found(&words)
    }

    fn found(&self, words: &[&str]) -> Vec<usize> {
        let mut shown = vec![false; self.nodes.len()];
        // The groups around the current node, each with the text of its labels and those above.
        let mut above: Vec<(usize, String)> = Vec::new();
        for (node, next) in self.nodes.iter().enumerate() {
            above.truncate(next.depth);
            let mut text = above.last().map_or_else(String::new, |a| a.1.clone());
            match &next.content {
                Content::Group { label } => {
                    text = format!("{text} {}", label.to_lowercase());
                    above.push((node, text));
                }
                Content::Setting { .. } => {
                    if let Some(setting) = self.setting_at(node) {
                        let help = setting.spec.help.as_deref().unwrap_or_default();
                        text = format!("{text} {} {help}", setting.spec.label).to_lowercase();
                    }
                    if words.iter().all(|word| text.contains(word)) {
                        shown[node] = true;
                        above.iter().for_each(|a| shown[a.0] = true);
                    }
                }
            }
        }
        (0..shown.len()).filter(|&i| shown[i]).collect()
    }
}

#[cfg(test)]
#[path = "properties_tests.rs"]
mod tests;
