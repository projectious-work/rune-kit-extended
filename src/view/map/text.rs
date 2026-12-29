//! What a map says in words: names, values, the summary and the announcements.

use std::rc::Rc;

use rune_kit::Kit;

use super::state::{MapState, Target};
use crate::model::base::Id;
use crate::view::messages::{MapMessages, fill};
use crate::view::render::computed_text;

type Format = Rc<dyn Fn(f64) -> String>;

/// How the host writes the values of regions, places and connections.
#[derive(Clone, Default)]
pub(super) struct Formats {
    pub(super) value: Option<Format>,
    pub(super) place: Option<Format>,
    pub(super) link: Option<Format>,
}

fn written(format: Option<&Format>, value: f64) -> String {
    format.map_or_else(|| computed_text(value), |f| f(value))
}

/// The texts of one map.
pub(super) struct Words<'a> {
    pub(super) state: &'a MapState,
    pub(super) messages: &'a MapMessages,
    pub(super) formats: &'a Formats,
}

/// A text of the host, or the one of the library where it is empty.
fn or<'a>(own: &'a str, other: &'a str) -> &'a str {
    if own.is_empty() { other } else { own }
}

impl Words<'_> {
    /// What the values of regions, places and connections mean.
    pub(super) fn titles(&self) -> [&str; 3] {
        let (spec, m) = (self.state.spec(), self.messages);
        [
            or(&spec.value_title, &m.value),
            or(&spec.place_title, &m.place_value),
            or(&spec.link_title, &m.link_value),
        ]
    }

    pub(super) fn value(&self, value: f64) -> String {
        written(self.formats.value.as_ref(), value)
    }

    pub(super) fn place_value(&self, value: f64) -> String {
        written(self.formats.place.as_ref(), value)
    }

    pub(super) fn name(&self, target: Target) -> String {
        let spec = self.state.spec();
        let place = |id: &Id| {
            let found = spec.places.iter().find(|p| p.id == *id);
            found.map_or("", |p| p.title.as_str())
        };
        match target {
            Target::Region(at) => spec.shapes.regions()[at].title.clone(),
            Target::Place(at) => spec.places[at].title.clone(),
            Target::Link(at) => {
                let link = &spec.links[at];
                let ends = [("from", place(&link.from)), ("to", place(&link.to))];
                fill(&self.messages.link, &ends)
            }
        }
    }

    /// The value of an item as the host writes it; `None` where it has none.
    pub(super) fn shown(&self, target: Target) -> Option<String> {
        let spec = self.state.spec();
        match target {
            Target::Region(at) => self.state.values[at].flatten().map(|v| self.value(v)),
            Target::Place(at) => spec.places[at].value.map(|v| self.place_value(v)),
            Target::Link(at) => {
                let value = spec.links[at].value;
                value.map(|v| written(self.formats.link.as_ref(), v))
            }
        }
    }

    /// What stands below the name in the readout; nothing for an item of a map where none of its
    /// kind has a value.
    pub(super) fn line(&self, target: Target) -> Option<String> {
        let spec = self.state.spec();
        let [value, place, link] = self.titles();
        let (title, any) = match target {
            Target::Region(_) => (value, !spec.values.is_empty()),
            Target::Place(_) => (place, spec.places.iter().any(|p| p.value.is_some())),
            Target::Link(_) => (link, spec.links.iter().any(|l| l.value.is_some())),
        };
        let Some(shown) = self.shown(target) else {
            return any.then(|| self.messages.no_value.clone());
        };
        Some(fill(
            &self.messages.point,
            &[("name", title), ("values", &shown)],
        ))
    }

    /// What is announced for an item.
    pub(super) fn said(&self, target: Target) -> String {
        let name = self.name(target);
        match self.line(target) {
            Some(line) => fill(&self.messages.point, &[("name", &name), ("values", &line)]),
            None => name,
        }
    }

    /// The whole map in a few sentences.
    pub(super) fn summary(&self) -> String {
        let (state, m) = (self.state, self.messages);
        let spec = state.spec();
        let valued: Vec<Target> = state
            .rows
            .iter()
            .copied()
            .filter(|&t| matches!(t, Target::Region(at) if state.values[at].flatten().is_some()))
            .collect();
        let mut said = Vec::new();
        if let (Some(&first), Some(&last)) = (valued.first(), valued.last()) {
            let count = valued.len().to_string();
            let (highest, lowest) = (self.name(first), self.name(last));
            let of = |target| self.shown(target).unwrap_or_default();
            let (high, low) = (of(first), of(last));
            let parts = [
                ("count", count.as_str()),
                ("highest", &highest),
                ("high", &high),
                ("lowest", &lowest),
                ("low", &low),
            ];
            said.push(fill(&m.summary_regions, &parts));
        }
        let mut counted = |template: &str, count: usize| {
            if count > 0 {
                said.push(fill(template, &[("count", &count.to_string())]));
            }
        };
        counted(&m.summary_places, spec.places.len());
        counted(&m.summary_links, spec.links.len());
        if spec.values.is_empty() && spec.places.is_empty() {
            counted(&m.summary_plain, spec.shapes.regions().len());
        }
        counted(&m.summary_missing, self.missing());
        let off = state.rows.len() - state.walk().len();
        counted(&m.off_map, off);
        said.join(" ")
    }

    /// The items whose value is missing, where others of their kind have one.
    fn missing(&self) -> usize {
        let state = self.state;
        let missing = |&&t: &&Target| self.line(t).is_some() && self.shown(t).is_none();
        state.rows.iter().filter(missing).count()
    }

    /// A class of values.
    pub(super) fn class(&self, class: usize) -> String {
        let (low, high) = self.state.classes.limits(class);
        let (low, high) = (low.map(|v| self.value(v)), high.map(|v| self.value(v)));
        let m = self.messages;
        match (&low, &high) {
            (Some(low), Some(high)) => fill(&m.between, &[("low", low), ("high", high)]),
            (Some(low), None) => fill(&m.from, &[("low", low)]),
            (None, Some(high)) => fill(&m.below, &[("high", high)]),
            // One class: every value there is.
            (None, None) => self.titles()[0].to_owned(),
        }
    }
}

/// Calls `f` with the texts of a map.
pub(super) fn with<T>(
    state: &MapState,
    formats: &Formats,
    kit: &Kit,
    f: impl FnOnce(&Words<'_>) -> T,
) -> T {
    let messages = kit.ext::<MapMessages>();
    f(&Words {
        state,
        messages: &messages,
        formats,
    })
}
