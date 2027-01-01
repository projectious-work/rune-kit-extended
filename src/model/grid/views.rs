//! `SavedView`: an arrangement of a table under a name (`saved-views`). The host keeps the list.

use super::{ColumnSpec, ColumnView, ViewConfig};
use crate::model::base::{Id, ModelError};

/// The most characters of the name of a view.
pub const VIEW_NAME: usize = 80;

/// An arrangement of a table under a name.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedView {
    /// Its identity.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// The arrangement.
    pub config: ViewConfig,
    /// Whether the user can neither change nor remove it, such as a view for everyone.
    pub fixed: bool,
}

impl SavedView {
    /// A view that the user may rename and delete.
    pub fn new(id: Id, name: impl Into<String>, config: ViewConfig) -> SavedView {
        SavedView {
            id,
            name: name.into(),
            config,
            fixed: false,
        }
    }
}

/// Why a text is no name for a view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NameRefusal {
    /// It has no visible character.
    Empty,
    /// It is longer than [`VIEW_NAME`].
    TooLong,
    /// Another view has it, in whatever case.
    Taken,
}

/// The saved views of a table, in the order that they are shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewList(Vec<SavedView>);

impl ViewList {
    /// The list, or `DuplicateId`.
    pub fn new(views: Vec<SavedView>) -> Result<ViewList, ModelError> {
        super::plan::unique(views.iter().map(|v| &v.id))?;
        Ok(ViewList(views))
    }

    /// The views in order.
    pub fn views(&self) -> &[SavedView] {
        &self.0
    }

    /// The view with this identity.
    pub fn get(&self, id: &Id) -> Option<&SavedView> {
        self.0.iter().find(|v| v.id == *id)
    }

    /// Adds a view at the end, or `DuplicateId`.
    pub fn add(&mut self, view: SavedView) -> Result<(), ModelError> {
        if self.get(&view.id).is_some() {
            return Err(ModelError::DuplicateId { id: view.id });
        }
        self.0.push(view);
        Ok(())
    }

    /// Gives a view this arrangement. `false` for one that is fixed or not there.
    pub fn replace(&mut self, id: &Id, config: ViewConfig) -> bool {
        self.change(id, |view| view.config = config)
    }

    /// Gives a view this name. `false` for one that is fixed or not there.
    pub fn rename(&mut self, id: &Id, name: String) -> bool {
        self.change(id, |view| view.name = name)
    }

    fn change(&mut self, id: &Id, step: impl FnOnce(&mut SavedView)) -> bool {
        let found = self.0.iter_mut().find(|v| v.id == *id && !v.fixed);
        found.map(step).is_some()
    }

    /// Takes a view out and gives it back, so that the host can offer to undo it. `None` for one that
    /// is fixed or not there.
    pub fn remove(&mut self, id: &Id) -> Option<SavedView> {
        let at = self.0.iter().position(|v| v.id == *id && !v.fixed)?;
        Some(self.0.remove(at))
    }

    /// The text as the name of a view, without space around it. `of` is the view that is renamed, whose
    /// own name is free.
    ///
    /// # Errors
    ///
    /// The [`NameRefusal`] that says why it is none.
    pub fn name(&self, text: &str, of: Option<&Id>) -> Result<String, NameRefusal> {
        let name = text.trim();
        if name.is_empty() {
            return Err(NameRefusal::Empty);
        }
        if name.chars().count() > VIEW_NAME {
            return Err(NameRefusal::TooLong);
        }
        let lower = name.to_lowercase();
        let mut others = self.0.iter().filter(|v| Some(&v.id) != of);
        if others.any(|v| v.name.trim().to_lowercase() == lower) {
            return Err(NameRefusal::Taken);
        }
        Ok(name.to_owned())
    }
}

impl ViewConfig {
    /// Every column in the order that is shown: frozen ones first, those that the arrangement does not
    /// list last.
    pub fn arranged(&self, columns: &[ColumnSpec]) -> Vec<ColumnView> {
        let listed: std::collections::BTreeSet<&Id> = self.columns.iter().map(|v| &v.id).collect();
        let missing = columns.iter().filter(|c| !listed.contains(&c.id));
        let missing = missing.map(|c| ColumnView {
            id: c.id.clone(),
            visible: true,
            width: c.width,
            frozen: false,
        });
        let mut all: Vec<ColumnView> = self.columns.iter().cloned().chain(missing).collect();
        all.sort_by_key(|v| !v.frozen);
        all
    }

    /// Whether both arrange these columns in the same way, however they are written down.
    pub fn same_as(&self, other: &ViewConfig, columns: &[ColumnSpec]) -> bool {
        let rest = |config: &ViewConfig| {
            let condition = config.condition.clone();
            let condition = Some(condition).filter(|c| !c.is_empty());
            (
                config.sort.clone(),
                config.filters.clone(),
                condition,
                config.search.clone(),
                config.group.clone(),
            )
        };
        rest(self) == rest(other) && self.arranged(columns) == other.arranged(columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::SortSpec;

    fn view(id: &str, name: &str, fixed: bool) -> SavedView {
        SavedView {
            id: Id::new(id),
            name: name.into(),
            config: ViewConfig::default(),
            fixed,
        }
    }

    fn list() -> ViewList {
        ViewList::new(vec![view("a", "All", true), view("b", "Open", false)]).unwrap()
    }

    #[test]
    fn svv001_a_fixed_view_stays_as_it_is() {
        let mut list = list();
        let config = ViewConfig {
            search: "x".into(),
            ..ViewConfig::default()
        };
        assert!(!list.replace(&Id::new("a"), config.clone()));
        assert!(!list.rename(&Id::new("a"), "B".into()));
        assert!(list.remove(&Id::new("a")).is_none());
        assert!(list.replace(&Id::new("b"), config.clone()));
        assert_eq!(list.get(&Id::new("b")).unwrap().config, config);
        assert_eq!(list.remove(&Id::new("b")).unwrap().name, "Open");
        assert!(list.add(view("a", "Twice", false)).is_err());
        assert!(ViewList::new(vec![view("a", "", false), view("a", "", false)]).is_err());
    }

    #[test]
    fn svv002_a_name_is_short_and_not_taken() {
        let list = list();
        let name = |text: &str| list.name(text, None);
        assert_eq!(name("  Late "), Ok("Late".into()));
        assert_eq!(name(" \n"), Err(NameRefusal::Empty));
        assert_eq!(name("oPEN"), Err(NameRefusal::Taken));
        assert_eq!(list.name("open", Some(&Id::new("b"))), Ok("open".into()));
        assert!(name(&"ä".repeat(VIEW_NAME)).is_ok());
        assert_eq!(name(&"ä".repeat(VIEW_NAME + 1)), Err(NameRefusal::TooLong));
    }

    #[test]
    fn svv003_arrangements_are_compared_as_they_look() {
        let column = |id: &str| ColumnSpec {
            id: Id::new(id),
            title: id.into(),
            width: 80.0,
            editor: None,
            aggregate: None,
        };
        let columns = [column("a"), column("b")];
        let short = ViewConfig::default();
        let mut long = ViewConfig {
            columns: short.arranged(&columns),
            ..ViewConfig::default()
        };
        assert_ne!(short, long);
        assert!(short.same_as(&long, &columns));
        long.columns[1].visible = false;
        assert!(!short.same_as(&long, &columns));
    }

    #[test]
    fn svv004_an_arrangement_loses_what_the_table_does_not_have() {
        let sort = |id: &str| SortSpec {
            column: Id::new(id),
            descending: false,
        };
        let config = ViewConfig {
            sort: vec![sort("a"), sort("gone")],
            group: vec![Id::new("gone")],
            ..ViewConfig::default()
        };
        let (fitted, changed) = config.fitted(|id| id.as_str() == "a");
        assert!(changed && fitted.group.is_empty());
        assert_eq!(fitted.sort, [sort("a")]);
        assert!(!fitted.clone().fitted(|_| true).1);
    }
}
