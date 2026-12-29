//! `ResourceCatalog`: resources to find, with their state and use.

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, ScrollPos, ScrollSpec, TextEdit, Tx, TxHandler, col, row};
use rune_kit::Kit;

use super::parts::{quiet, search, status_name, word_button};
use super::resource::{Resource, ResourceStatus};
use super::resource_card::{card, card_size};
use super::status_card::StatusCard;
use crate::model::base::{Id, ModelError};
use crate::model::log::matches;
use crate::view::messages::{OperationsMessages, fill};
use crate::view::patterns::StatePanel;
use crate::view::tokens::measures;

/// The most kinds that are offered.
const KINDS: usize = 20;

/// What the user did in a catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResourceEvent {
    /// Another resource is chosen, or none.
    Chosen(Option<Id>),
    /// The user wants to see a resource whole: a second press on it, or Enter.
    Opened(Id),
    /// Other resources are shown.
    Filtered,
}

/// The state of a [`ResourceCatalog`]. The host keeps it and gives it the resources.
pub struct ResourceState {
    key: String,
    resources: Vec<Resource>,
    query: TextEdit,
    statuses: BTreeSet<ResourceStatus>,
    kind: Option<String>,
    chosen: Option<Id>,
    /// The places of the resources that pass, those that need help first.
    shown: Vec<usize>,
    /// The width of the list as it was drawn, from which the keys know the number of columns.
    width: f32,
    /// The most figures that a resource has: every card has room for them.
    figures: usize,
}

impl ResourceState {
    /// An empty catalog. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>) -> ResourceState {
        ResourceState {
            key: key.into(),
            resources: Vec::new(),
            query: TextEdit::new(""),
            statuses: BTreeSet::new(),
            kind: None,
            chosen: None,
            shown: Vec::new(),
            width: 0.0,
            figures: 0,
        }
    }

    /// Shows these resources instead, for example with new figures. Two with one identity change
    /// nothing. The filter and, if it is still shown, the chosen resource stay.
    pub fn set_resources(&mut self, resources: Vec<Resource>) -> Result<(), ModelError> {
        let mut ids = BTreeSet::new();
        if let Some(twice) = resources.iter().find(|r| !ids.insert(&r.id)) {
            return Err(ModelError::DuplicateId {
                id: twice.id.clone(),
            });
        }
        // A kind that is gone has no button any more that could end the filter.
        if !resources
            .iter()
            .any(|r| Some(&r.kind) == self.kind.as_ref())
        {
            self.kind = None;
        }
        let figures = resources.iter().map(|resource| resource.usage.len());
        self.figures = figures.max().unwrap_or(0);
        self.resources = resources;
        self.sort();
        Ok(())
    }

    /// The resources as the host gave them.
    pub fn resources(&self) -> &[Resource] {
        &self.resources
    }

    /// The shown resources: those that need help first, then by the order of the host.
    pub fn shown(&self) -> impl ExactSizeIterator<Item = &Resource> {
        self.shown.iter().map(|at| &self.resources[*at])
    }

    /// Shows only resources with this text in their name, kind, place or note.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = TextEdit::new(query.into());
        self.sort();
    }

    /// Shows only resources in one of these states; none of them means all.
    pub fn set_statuses(&mut self, statuses: impl IntoIterator<Item = ResourceStatus>) {
        self.statuses = statuses.into_iter().collect();
        self.sort();
    }

    /// Shows only resources of this kind.
    pub fn set_kind(&mut self, kind: Option<String>) {
        self.kind = kind;
        self.sort();
    }

    /// The chosen resource.
    pub fn chosen(&self) -> Option<&Id> {
        self.chosen.as_ref()
    }

    /// Chooses a resource that is shown, or none.
    pub fn choose(&mut self, id: Option<Id>) {
        self.chosen = id;
        self.keep_choice();
    }

    fn keep_choice(&mut self) {
        if self.place().is_none() {
            self.chosen = None;
        }
    }

    /// Where the chosen resource is among the shown ones.
    fn place(&self) -> Option<usize> {
        let chosen = self.chosen.as_ref()?;
        self.shown().position(|resource| resource.id == *chosen)
    }

    fn sort(&mut self) {
        let query = self.query.text.trim();
        let passes = |resource: &Resource| {
            let state = self.statuses.is_empty() || self.statuses.contains(&resource.status);
            let kind = self.kind.as_ref().is_none_or(|kind| resource.kind == *kind);
            let texts = [
                &resource.name,
                &resource.kind,
                &resource.place,
                &resource.note,
            ];
            let found = query.is_empty()
                || texts
                    .into_iter()
                    .any(|text| !matches(text, query, 1).is_empty());
            state && kind && found
        };
        let mut shown: Vec<_> = (0..self.resources.len())
            .filter(|at| passes(&self.resources[*at]))
            .collect();
        shown.sort_by_key(|at| self.resources[*at].status);
        self.shown = shown;
        self.keep_choice();
    }

    /// The kinds that are offered, in the order in which they first come; the search finds the
    /// others. A kind in the filter is always among them, or nothing could end the filter.
    fn kinds(&self) -> Vec<&String> {
        let mut seen = BTreeSet::new();
        let kinds = self.resources.iter().map(|resource| &resource.kind);
        let mut kinds: Vec<_> = kinds
            .filter(|kind| seen.insert(*kind))
            .take(KINDS)
            .collect();
        kinds.extend(self.kind.as_ref().filter(|kind| !kinds.contains(kind)));
        kinds
    }

    fn count(&self, status: ResourceStatus) -> usize {
        self.resources.iter().filter(|r| r.status == status).count()
    }

    fn card_key(&self, id: &Id) -> String {
        format!("{}/resource/{}", self.key, id.key_part())
    }
}

/// How many cards of a width stand beside each other.
fn columns(width: f32, card: f32, gap: f32) -> usize {
    let mut count = 1_usize;
    let mut next = 2.0 * card + gap;
    // Counted instead of divided, as the numbers are small and never cast.
    while next <= width {
        count += 1;
        next += card + gap;
    }
    count
}

/// The place after a key among `count` cards in `across` columns.
fn step(at: Option<usize>, count: usize, across: usize, key: &Key) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match (key, at) {
        (Key::Home, _) | (Key::Left | Key::Right | Key::Up | Key::Down, None) => Some(0),
        (Key::End, _) => Some(last),
        (Key::Left, Some(at)) => Some(at.saturating_sub(1)),
        (Key::Right, Some(at)) => Some(last.min(at + 1)),
        (Key::Up, Some(at)) => Some(at.checked_sub(across).unwrap_or(at)),
        (Key::Down, Some(at)) => Some(if at + across <= last { at + across } else { at }),
        _ => None,
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, ResourceEvent, &mut Tx)>;

struct Link<S> {
    get: fn(&S) -> &ResourceState,
    get_mut: fn(&mut S) -> &mut ResourceState,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    fn tell(&self, s: &mut S, event: ResourceEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Chooses a resource; a second press opens it.
    fn press(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        // The keys go on from the card that was pressed.
        tx.focus(format!("{}/list", (self.get)(s).key), false);
        if (self.get)(s).chosen() == Some(id) {
            self.tell(s, ResourceEvent::Opened(id.clone()), tx);
        } else {
            self.choose(s, Some(id.clone()), tx);
        }
    }

    fn choose(&self, s: &mut S, id: Option<Id>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let before = state.chosen.clone();
        state.choose(id);
        let now = state.chosen.clone();
        if now == before {
            return;
        }
        if let Some(id) = &now {
            tx.scroll_into_view_in(format!("{}/list", state.key), state.card_key(id));
        }
        self.tell(s, ResourceEvent::Chosen(now), tx);
    }

    fn filter(&self, s: &mut S, tx: &mut Tx, change: impl FnOnce(&mut ResourceState)) {
        let state = (self.get_mut)(s);
        let before = state.chosen.clone();
        change(state);
        let now = state.chosen.clone();
        self.tell(s, ResourceEvent::Filtered, tx);
        if now != before {
            self.tell(s, ResourceEvent::Chosen(now), tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, size: [f32; 2], tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get)(s);
        match (&event.key, state.chosen.clone()) {
            (Key::Enter, Some(id)) => {
                self.tell(s, ResourceEvent::Opened(id), tx);
                return true;
            }
            (Key::Escape, Some(_)) => {
                self.choose(s, None, tx);
                return true;
            }
            _ => {}
        }
        let across = columns(state.width, size[0], size[1]);
        let Some(next) = step(state.place(), state.shown.len(), across, &event.key) else {
            return false;
        };
        let id = state.resources[state.shown[next]].id.clone();
        self.choose(s, Some(id), tx);
        true
    }
}

/// Resources as cards: a line with the number in each state, a search, the kinds and the cards of
/// which only those in view are built. It fills the room that its parent gives it.
///
/// ```
/// # use rune_kit_extended::view::operations::{Resource, ResourceCatalog, ResourceEvent};
/// # use rune_kit_extended::view::operations::{ResourceState, ResourceStatus, Usage};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     resources: ResourceState,
/// }
/// let mut app = App { resources: ResourceState::new("resources") };
/// app.resources.set_resources(vec![
///     Resource::new("db-1", "orders", "Database", ResourceStatus::Healthy)
///         .usage(Usage::new("Storage", 0.62, "62 %")),
/// ])?;
/// let element = ResourceCatalog::new(
///     |app: &App| &app.resources,
///     |app: &mut App| &mut app.resources,
/// )
/// .on_event(|_app, event, _| {
///     if let ResourceEvent::Opened(_id) = event {
///         // Show the page of the resource.
///     }
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ResourceCatalog<S> {
    link: Link<S>,
    compact: bool,
    still: bool,
}

impl<S: 'static> ResourceCatalog<S> {
    /// The view of the catalog that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &ResourceState,
        state_mut: fn(&mut S) -> &mut ResourceState,
    ) -> ResourceCatalog<S> {
        ResourceCatalog {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
            },
            compact: false,
            still: false,
        }
    }

    /// Reports what the user did.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ResourceEvent, &mut Tx) + 'static,
    ) -> ResourceCatalog<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Lays the view out for a narrow place: the search takes the whole width.
    pub fn compact(mut self, on: bool) -> ResourceCatalog<S> {
        self.compact = on;
        self
    }

    /// Builds every card and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> ResourceCatalog<S> {
        self.still = true;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let messages = kit.ext::<OperationsMessages>();
        let state = (self.link.get)(s);
        let main = if state.shown.is_empty() {
            let key = format!("{}/state", state.key);
            let panel = if state.resources.is_empty() {
                StatePanel::empty(key).title(messages.catalog_empty.clone())
            } else {
                let link = self.link.clone();
                StatePanel::no_results(key)
                    .title(messages.catalog_nothing.clone())
                    .action(messages.catalog_reset.clone(), move |s: &mut S, tx| {
                        link.filter(s, tx, |state| {
                            state.statuses.clear();
                            state.kind = None;
                            state.set_query("");
                        });
                    })
            };
            col()
                .key(format!("{}/nothing", state.key))
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .child(panel.build(kit))
        } else {
            self.cards(s, kit, &messages)
        };
        let count = fill(
            &messages.catalog_count,
            &[
                ("shown", &state.shown.len().to_string()),
                ("count", &state.resources.len().to_string()),
            ],
        );
        let count = quiet(kit, count)
            .role("status")
            .key(format!("{}/count", state.key));
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(measures(kit).space.group)
            .child(self.states(state, kit, &messages))
            .child(self.controls(state, kit, &messages, count))
            .child(main)
    }

    /// A card for each state that a resource has. A press shows only these.
    fn states(&self, state: &ResourceState, kit: &Kit, messages: &OperationsMessages) -> El {
        let space = measures(kit).space;
        let all = ResourceStatus::ALL.into_iter().enumerate();
        let cards = all.filter_map(|(at, status)| {
            let count = state.count(status);
            let chosen = state.statuses.contains(&status);
            // A state in the filter keeps its card, or nothing could end the filter.
            if count == 0 && !chosen {
                return None;
            }
            let link = self.link.clone();
            let key = format!("{}/status/{at}", state.key);
            let name = status_name(messages, status);
            let card = StatusCard::new(key, name, count.to_string(), status)
                .chosen(chosen)
                .compact(self.compact)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    link.filter(s, tx, |state| {
                        if !state.statuses.remove(&status) {
                            state.statuses.insert(status);
                        }
                        state.sort();
                    });
                });
            Some(card.build(kit))
        });
        row()
            .key(format!("{}/statuses", state.key))
            .role("group")
            .label(messages.catalog_states.clone())
            .self_stretch()
            .flex_wrap()
            .gap(space.related)
            .children(cards.collect::<Vec<_>>())
    }

    fn controls(
        &self,
        state: &ResourceState,
        kit: &Kit,
        messages: &OperationsMessages,
        count: El,
    ) -> El {
        let layout = measures(kit);
        let (edit, typed) = (self.link.get_mut, self.link.clone());
        let field = search(
            kit,
            format!("{}/query", state.key),
            (&state.query, self.compact),
            &messages.catalog_search,
            move |s: &mut S| &mut edit(s).query,
            move |s: &mut S, tx: &mut Tx| typed.filter(s, tx, ResourceState::sort),
        );
        let kinds = state.kinds();
        // One kind is no choice.
        let choice = (kinds.len() > 1).then(|| {
            let all = std::iter::once((None, &messages.catalog_all_kinds));
            let kinds = all.chain(kinds.into_iter().map(|kind| (Some(kind), kind)));
            let buttons = kinds.enumerate().map(|(at, (kind, label))| {
                let (link, chosen) = (self.link.clone(), state.kind.as_ref() == kind);
                let kind = kind.cloned();
                let key = format!("{}/kind/{at}", state.key);
                let button = word_button(kit, key, label.clone(), move |s: &mut S, tx: &mut Tx| {
                    let kind = kind.clone();
                    link.filter(s, tx, |state| state.set_kind(kind));
                });
                let button = if chosen {
                    button
                        .fill(kit.c.hover)
                        .border(layout.shape.line, kit.c.icon_accent)
                } else {
                    button
                };
                button.checked(chosen)
            });
            row()
                .role("group")
                .label(messages.catalog_kinds.clone())
                .flex_wrap()
                .gap(layout.space.related)
                .children(buttons.collect::<Vec<_>>())
        });
        row()
            .key(format!("{}/controls", state.key))
            .self_stretch()
            .flex_wrap()
            .items_center()
            .gap(layout.space.group)
            // The focus ring of the field needs the room.
            .padding(layout.ring())
            .child(field)
            .children(choice)
            .child(count)
    }

    fn cards(&self, s: &S, kit: &Kit, messages: &OperationsMessages) -> El {
        let state = (self.link.get)(s);
        let layout = measures(kit);
        let count = state.shown.len();
        let gap = layout.space.group;
        let edge = layout.ring();
        let size = card_size(kit, state.figures);
        // In a narrow list a card may not be wider than the list.
        let room = state.width;
        let width = if room > 0.0 {
            let across = columns(room, size.0, gap);
            let gaps = (1..across).fold(0.0, |sum, _| sum + gap);
            let each = (1..=across).fold(0.0_f32, |sum, _| sum + 1.0);
            ((room - gaps) / each).floor()
        } else {
            size.0
        };
        let (ids, builds, keys, sizes) = (
            self.link.clone(),
            self.link.clone(),
            self.link.clone(),
            self.link.clone(),
        );
        let height = size.1;
        let (texts, kit_of_cards) = (messages.clone(), kit.clone());
        let one = move |s: &S, at: usize| {
            let state = (builds.get)(s);
            let Some(resource) = state.shown.get(at).map(|at| &state.resources[*at]) else {
                return col();
            };
            let (link, id) = (builds.clone(), resource.id.clone());
            card(
                &kit_of_cards,
                &texts,
                resource,
                (height, state.chosen() == Some(&id)),
            )
            .key(state.card_key(&id))
            .position_in_set(at + 1, count)
            .focusable(false)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.press(s, &id, tx);
            }))
        };
        let grid = if self.still {
            row()
                .w_full()
                .flex_wrap()
                .gap(gap)
                .children((0..count).map(|at| one(s, at).w(width)))
        } else {
            col().w_full().gap(gap).virtual_grid(
                count,
                (width, size.1),
                move |s: &S, at| {
                    let state = (ids.get)(s);
                    match state.shown.get(at) {
                        Some(at) => state.card_key(&state.resources[*at].id).into(),
                        None => format!("{}/gone/{at}", state.key).into(),
                    }
                },
                one,
            )
        };
        let mut list = col()
            .key(format!("{}/list", state.key))
            .role("listbox")
            .label(messages.catalog.clone())
            .focusable(true)
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .padding(edge)
            .scroll(ScrollSpec::default())
            .child(grid);
        if !self.still {
            list = list
                .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                    let state = (sizes.get_mut)(s);
                    let width = at.viewport[0] - 2.0 * edge;
                    if (state.width - width).abs() < 1.0 {
                        tx.live_only();
                    } else {
                        state.width = width;
                    }
                })
                .on_key(move |s: &mut S, event, tx| keys.key(s, event, [size.0, gap], tx));
        }
        if let Some(id) = &state.chosen {
            list = list.active_descendant(state.card_key(id));
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ResourceState {
        let mut state = ResourceState::new("r");
        let of = |id: &str, kind: &str, status| Resource::new(id, id, kind, status);
        let resources = vec![
            of("web", "Service", ResourceStatus::Healthy).place("Frankfurt"),
            of("db", "Database", ResourceStatus::Degraded).note("Disk is slow"),
            of("mail", "Service", ResourceStatus::Failed),
            of("api", "Service", ResourceStatus::Healthy),
        ];
        assert!(state.set_resources(resources).is_ok());
        state
    }

    fn shown(state: &ResourceState) -> Vec<&str> {
        state.shown().map(|r| r.id.as_str()).collect()
    }

    #[test]
    fn rca010_what_needs_help_comes_first() {
        assert_eq!(shown(&state()), ["mail", "db", "web", "api"]);
    }

    #[test]
    fn rca012_every_filter_has_to_pass() {
        let mut state = state();
        state.choose(Some(Id::new("db")));
        state.set_kind(Some("Service".into()));
        assert_eq!(shown(&state), ["mail", "web", "api"]);
        assert_eq!(state.chosen(), None, "it is hidden");
        state.set_statuses([ResourceStatus::Healthy]);
        assert_eq!(shown(&state), ["web", "api"]);
        state.set_query("FRANK");
        assert_eq!(shown(&state), ["web"]);
        state.set_kind(Some("Database".into()));
        assert_eq!(shown(&state), [""; 0]);
        state.set_statuses([]);
        state.set_query("slow");
        assert_eq!(shown(&state), ["db"]);
    }

    #[test]
    fn rca002_new_figures_keep_the_choice_and_the_filter() {
        let mut state = state();
        state.set_kind(Some("Database".into()));
        state.choose(Some(Id::new("db")));
        let mut resources = state.resources().to_vec();
        resources[1].status = ResourceStatus::Healthy;
        assert!(state.set_resources(resources.clone()).is_ok());
        assert_eq!(state.chosen(), Some(&Id::new("db")));
        resources.push(resources[0].clone());
        assert!(state.set_resources(resources.clone()).is_err());
        assert_eq!(state.resources().len(), 4, "nothing changed");
        resources.retain(|r| r.kind == "Service");
        resources.pop();
        assert!(state.set_resources(resources).is_ok());
        assert_eq!((shown(&state).len(), state.chosen()), (3, None));
    }

    #[test]
    fn rca020_keys_move_through_rows_and_columns() {
        assert_eq!(columns(100.0, 200.0, 10.0), 1);
        assert_eq!(columns(410.0, 200.0, 10.0), 2);
        assert_eq!(columns(700.0, 200.0, 10.0), 3);
        let cases = [
            (None, Key::Down, Some(0)),
            (Some(0), Key::Right, Some(1)),
            (Some(6), Key::Right, Some(6)),
            (Some(1), Key::Down, Some(4)),
            (Some(5), Key::Down, Some(5)),
            (Some(4), Key::Up, Some(1)),
            (Some(1), Key::Up, Some(1)),
            (Some(1), Key::End, Some(6)),
            (Some(1), Key::Tab, None),
        ];
        for (at, key, next) in cases {
            assert_eq!(step(at, 7, 3, &key), next, "{at:?} {key:?}");
        }
        assert_eq!(step(None, 0, 3, &Key::Down), None);
    }
}
