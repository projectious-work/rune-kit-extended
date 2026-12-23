//! Module `view.messages`: the texts that the library supplies (`navigation-and-states`).
//!
//! `Locale` and the formatters of numbers and dates come with the features that use them.

use rune_kit::{Kit, KitExt};

/// Every text that the library supplies, in English by default. The `Kit` carries it, so a host
/// replaces it once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq)]
pub struct Messages {
    /// The name of the page navigation.
    pub pagination: String,
    /// The button for the page before.
    pub previous_page: String,
    /// The button for the page after.
    pub next_page: String,
    /// A page button; knows `{page}` and `{pages}`.
    pub page: String,
    /// The name of the path.
    pub breadcrumbs: String,
    /// The button that shows the hidden part of the path.
    pub more_crumbs: String,
    /// The name of the list of steps.
    pub steps: String,
    /// A step; knows `{step}`, `{steps}`, `{label}` and `{state}`.
    pub step: String,
    /// The state of a finished step.
    pub step_done: String,
    /// The state of the current step.
    pub step_current: String,
    /// The state of a step not reached yet.
    pub step_upcoming: String,
    /// The state of a step with an error.
    pub step_error: String,
    /// The title while data is loading.
    pub loading: String,
    /// The title when there is no data.
    pub empty: String,
    /// The title when a search or filter finds nothing.
    pub no_results: String,
    /// The title when loading failed.
    pub failed: String,
}

impl Default for Messages {
    fn default() -> Messages {
        Messages {
            pagination: "Pages".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page: "Page {page} of {pages}".into(),
            breadcrumbs: "Path".into(),
            more_crumbs: "Show the whole path".into(),
            steps: "Steps".into(),
            step: "Step {step} of {steps}: {label}, {state}".into(),
            step_done: "done".into(),
            step_current: "current".into(),
            step_upcoming: "not started".into(),
            step_error: "has an error".into(),
            loading: "Loading".into(),
            empty: "Nothing here yet".into(),
            no_results: "No results".into(),
            failed: "This could not be loaded".into(),
        }
    }
}

impl KitExt for Messages {
    fn derive(_: &Kit) -> Messages {
        Messages::default()
    }
}

/// Replaces each `{name}` of `template` by its value. Unknown placeholders stay as written, and
/// inserted text is not searched again, so that a label may contain braces.
#[cfg(feature = "patterns")]
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let known = values.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;
            Some((*value, after))
        });
        if let Some((value, after)) = known {
            out.push_str(value);
            rest = after;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}
