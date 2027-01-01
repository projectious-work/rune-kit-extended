//! A hierarchy, a network or a topology that a user changes, with the steps back and forth
//! (`graph-editing`).

use crate::model::base::{Id, ModelError};

/// How many steps an [`EditHistory`] keeps.
const STEPS: usize = 200;
/// The most letters of a name or second line that a change gives.
pub const MOST_GRAPH_NAME: usize = 500;

/// Something of this module that changes step by step: a [`Tree`], a [`Network`] or a [`Topology`].
///
/// [`Tree`]: super::Tree
/// [`Network`]: super::Network
/// [`Topology`]: super::Topology
pub trait Editable {
    /// One step of a user.
    type Change;

    /// Makes a change and gives the one that takes it back. A refused change leaves everything as it
    /// is.
    ///
    /// # Errors
    ///
    /// The [`ModelError`] that says why the change does not fit.
    fn apply(&mut self, change: &Self::Change) -> Result<Self::Change, ModelError>;

    /// Makes a step of an [`EditHistory`] back or forth. It only brings what was there before, also what
    /// is longer or farther away than [`Editable::apply`] takes from a user.
    ///
    /// Not for what a user enters or others send: that goes through [`Editable::apply`], which checks it.
    ///
    /// # Errors
    ///
    /// The [`ModelError`] that says why the step does not fit any more; then nothing changes.
    fn restore(&mut self, change: &Self::Change) -> Result<Self::Change, ModelError> {
        self.apply(change)
    }
}

/// Something [`Editable`] with the steps back and forth. The host keeps it and gives it each change that
/// it accepts.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::graph::{EditHistory, Tree, TreeChange, TreeItem};
///
/// let tree = Tree::new(vec![TreeItem::new("ada", "Ada"), TreeItem::new("ben", "Ben")])?;
/// let mut history = EditHistory::new(tree);
/// let change = TreeChange::Place { id: Id::new("ben"), parent: Some(Id::new("ada")), before: None };
/// history.apply(&change)?;
/// assert_eq!(history.now().parent(1), Some(0));
/// assert!(history.undo());
/// assert_eq!(history.now().parent(1), None);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug)]
pub struct EditHistory<G: Editable> {
    now: G,
    undo: Vec<G::Change>,
    redo: Vec<G::Change>,
}

impl<G: Editable> EditHistory<G> {
    /// A history that starts here; there is nothing to undo.
    pub fn new(start: G) -> EditHistory<G> {
        EditHistory {
            now: start,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// How it is now.
    pub fn now(&self) -> &G {
        &self.now
    }

    /// Changes what is no step of the user, such as the states of a new report. What a step names must
    /// stay: identities and places among the others.
    pub fn revise(&mut self, f: impl FnOnce(&mut G)) {
        f(&mut self.now);
    }

    /// Makes a change. It can be undone, and what was undone before cannot be redone any more. The last
    /// 200 steps are kept.
    ///
    /// # Errors
    ///
    /// Those of [`Editable::apply`]; then nothing changes.
    pub fn apply(&mut self, change: &G::Change) -> Result<(), ModelError> {
        let back = self.now.apply(change)?;
        if self.undo.len() == STEPS {
            self.undo.remove(0);
        }
        self.undo.push(back);
        self.redo.clear();
        Ok(())
    }

    /// Whether there is a step to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is a step to redo.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Takes the last step back; `false` where there is none, or where it does not fit any more
    /// after [`EditHistory::revise`].
    pub fn undo(&mut self) -> bool {
        step(&mut self.now, &mut self.undo, &mut self.redo)
    }

    /// Makes the step again that was last undone; `false` where there is none, or where it
    /// does not fit any more after [`EditHistory::revise`].
    pub fn redo(&mut self) -> bool {
        step(&mut self.now, &mut self.redo, &mut self.undo)
    }
}

fn step<G: Editable>(now: &mut G, from: &mut Vec<G::Change>, to: &mut Vec<G::Change>) -> bool {
    let Some(change) = from.pop() else {
        return false;
    };
    let Ok(back) = now.restore(&change) else {
        // The host changed what the step names; it stays for the time when it fits again.
        from.push(change);
        return false;
    };
    to.push(back);
    true
}

/// Refuses a name that is too long to be one.
pub(crate) fn check_name(name: &str) -> Result<(), ModelError> {
    // Letters are counted only where the bytes could be too many.
    if name.len() > MOST_GRAPH_NAME && name.chars().count() > MOST_GRAPH_NAME {
        return Err(ModelError::LimitExceeded {
            limit: "graph_name",
        });
    }
    Ok(())
}

/// Puts things at their positions in the list that comes out; one beyond the end stands last. Gives the
/// positions where they stand.
pub(crate) fn insert<T: Clone>(list: &mut Vec<T>, new: &[(usize, T)]) -> Vec<usize> {
    let mut new: Vec<&(usize, T)> = new.iter().collect();
    new.sort_by_key(|(at, _)| *at);
    let mut old = std::mem::take(list).into_iter();
    let mut stand = Vec::with_capacity(new.len());
    for (at, item) in new {
        list.extend(old.by_ref().take(at.saturating_sub(list.len())));
        stand.push(list.len());
        list.push(item.clone());
    }
    list.extend(old);
    stand
}

/// Takes things out of a list and gives them with their positions.
pub(crate) fn take<T>(list: &mut Vec<T>, goes: impl Fn(usize) -> bool) -> Vec<(usize, T)> {
    let mut gone = Vec::new();
    let mut stay = Vec::with_capacity(list.len());
    for (at, item) in std::mem::take(list).into_iter().enumerate() {
        if goes(at) {
            gone.push((at, item));
        } else {
            stay.push(item);
        }
    }
    *list = stay;
    gone
}

/// An identity that nothing has yet.
pub(crate) fn free_id(prefix: &str, taken: impl Fn(&Id) -> bool) -> Id {
    let ids = (1_usize..).map(|n| Id::new(format!("{prefix}-{n}")));
    let mut free = ids.skip_while(|id| taken(id));
    free.next().unwrap_or_else(|| Id::new(prefix))
}

pub(crate) fn unknown(id: &Id) -> ModelError {
    ModelError::UnknownId { id: id.clone() }
}
