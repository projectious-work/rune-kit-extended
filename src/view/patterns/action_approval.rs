//! `ActionApproval`: what an agent wants to do, to approve or reject (`action-approval`).
//!
//! The view draws checked actions only, and its decision hands out the same values. It runs nothing.

use std::collections::BTreeSet;
use std::fmt;
use std::rc::Rc;

use rune::{El, LiveRegion, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, Checkbox, Kit, glyphs};

use crate::model::base::effort::Room;
use crate::model::base::{Id, RequestId};
#[cfg(feature = "stories")]
use crate::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionSpec, ProposedAction, ProposedValue,
};
use crate::model::form::{ActionList, ActionValue, CheckedAction, CheckedField, revealed};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{PatternTokens, caption, measures, text_roles};

/// The answer of the user to one list. Its debug output leaves out what the agent gave.
#[derive(Clone, PartialEq, Eq)]
pub struct ActionDecision {
    /// The list, as [`ApprovalState::open`] named it.
    pub request_id: RequestId,
    /// What may run: the values that the user read, in the order of the list. Empty after a
    /// rejection of all.
    pub approved: Vec<CheckedAction>,
    /// The identities of all others.
    pub rejected: Vec<Id>,
}

impl fmt::Debug for ActionDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionDecision")
            .field("request_id", &self.request_id)
            .field("approved", &self.approved)
            .field("rejected", &self.rejected.len())
            .finish()
    }
}

struct Open {
    request_id: RequestId,
    list: ActionList,
    left_out: BTreeSet<Id>,
}

impl Open {
    fn count(&self) -> usize {
        self.list.actions().len() - self.left_out.len()
    }
}

/// The list that waits for the user. The host keeps it.
pub struct ApprovalState {
    key: String,
    requests: u64,
    open: Option<Open>,
}

impl ApprovalState {
    /// Nothing to approve. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>) -> ApprovalState {
        ApprovalState {
            key: key.into(),
            requests: 0,
            open: None,
        }
    }

    /// Shows a list and gives its number. Actions with a warning start left out, all others
    /// included. `None` while another list waits: a list never changes under the hand of the user.
    #[must_use = "None says that the list is not shown"]
    pub fn open(&mut self, list: ActionList) -> Option<RequestId> {
        if self.open.is_some() {
            return None;
        }
        self.requests += 1;
        let request_id = RequestId(self.requests);
        let warned = list.actions().iter().filter(|a| a.warning().is_some());
        let left_out = warned.map(|a| a.id().clone()).collect();
        self.open = Some(Open {
            request_id,
            list,
            left_out,
        });
        Some(request_id)
    }

    /// Takes the waiting list back without a decision, such as when the agent was stopped. It gives
    /// the number of the list.
    pub fn withdraw(&mut self) -> Option<RequestId> {
        self.open.take().map(|open| open.request_id)
    }

    /// The number of the waiting list.
    pub fn waiting(&self) -> Option<RequestId> {
        self.open.as_ref().map(|open| open.request_id)
    }

    /// The waiting actions.
    pub fn actions(&self) -> &[CheckedAction] {
        let open = self.open.as_ref();
        open.map_or(&[], |open| open.list.actions())
    }

    /// Whether the user would approve this action now.
    pub fn is_included(&self, id: &str) -> bool {
        let left_out = |open: &Open| open.left_out.iter().any(|out| out.as_str() == id);
        let open = self.open.as_ref().filter(|open| !left_out(open));
        open.is_some_and(|open| open.list.actions().iter().any(|a| a.id().as_str() == id))
    }

    /// The start of the keys of the list. It holds the number, so that neither the focus nor a press
    /// that began on one list passes to a control of the next.
    fn list_key(&self, open: &Open) -> String {
        format!("{}/{}", self.key, open.request_id.0)
    }

    /// The waiting list, if it is still the one that the pressed control was drawn for.
    fn current(&mut self, request_id: RequestId) -> Option<&mut Open> {
        let open = self.open.as_mut();
        open.filter(|open| open.request_id == request_id)
    }

    fn include(&mut self, request_id: RequestId, id: &Id, include: bool) {
        let Some(open) = self.current(request_id) else {
            return;
        };
        if include {
            open.left_out.remove(id);
        } else {
            open.left_out.insert(id.clone());
        }
    }

    /// Ends the waiting list with a decision.
    fn decide(&mut self, request_id: RequestId, approve: bool) -> Option<ActionDecision> {
        let open = self.current(request_id)?;
        if approve && open.count() == 0 {
            return None;
        }
        let Open { list, left_out, .. } = self.open.take()?;
        let (approved, others): (Vec<_>, Vec<_>) = list
            .into_actions()
            .into_iter()
            .partition(|action| approve && !left_out.contains(action.id()));
        Some(ActionDecision {
            request_id,
            approved,
            rejected: others.iter().map(|a| a.id().clone()).collect(),
        })
    }
}

/// Connects the controls to the host, whose type the view does not name.
trait Wire {
    fn include(&self, boxed: Checkbox, request: RequestId, id: &Id, next: bool) -> Checkbox;
    fn decide(&self, request: RequestId, approve: bool, said: &str) -> TxHandler;
}

type Handler<S> = Rc<dyn Fn(&mut S, ActionDecision, &mut Tx)>;

struct Host<S> {
    state: fn(&mut S) -> &mut ApprovalState,
    handler: Handler<S>,
}

impl<S: 'static> Wire for Host<S> {
    fn include(&self, boxed: Checkbox, request: RequestId, id: &Id, next: bool) -> Checkbox {
        let (state, id) = (self.state, id.clone());
        boxed.on_toggle(move |s: &mut S| state(s).include(request, &id, next))
    }

    fn decide(&self, request: RequestId, approve: bool, said: &str) -> TxHandler {
        let (state, said) = (self.state, said.to_owned());
        let handler = Rc::clone(&self.handler);
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let Some(decision) = state(s).decide(request, approve) else {
                return;
            };
            let approved = decision.approved.len().to_string();
            let rejected = decision.rejected.len().to_string();
            let counts = [
                ("approved", approved.as_str()),
                ("rejected", rejected.as_str()),
            ];
            tx.announce(fill(&said, &counts), LiveRegion::Polite);
            handler(s, decision, tx);
        })
    }
}

/// Enabled controls that report nothing, for the stories.
#[cfg(feature = "stories")]
struct Idle;

#[cfg(feature = "stories")]
impl Wire for Idle {
    fn include(&self, boxed: Checkbox, _: RequestId, _: &Id, _: bool) -> Checkbox {
        boxed
    }

    fn decide(&self, _: RequestId, _: bool, _: &str) -> TxHandler {
        TxHandler::any(|_| {})
    }
}

/// The waiting list: each action with every value, a check box to leave it out, and one decision for
/// the rest. It shows nothing while no list waits.
///
/// ```
/// # use rune_kit_extended::model::form::{ActionCatalog, ActionSpec, ProposedAction};
/// # use rune_kit_extended::view::patterns::{ActionApproval, ApprovalState};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     approval: ApprovalState,
/// }
/// let catalog = ActionCatalog::new(vec![ActionSpec::new("sync", "Fetch new orders")])?;
/// let mut app = App { approval: ApprovalState::new("approval") };
/// // What the agent proposes. A refusal goes back to the agent, and the user sees nothing.
/// if let Ok(list) = catalog.check(&[ProposedAction::new("call-1", "sync")]) {
///     let _number = app.approval.open(list);
/// }
/// let element = ActionApproval::new(&app.approval)
///     .on_decide(
///         |app: &mut App| &mut app.approval,
///         |_app, decision, _| {
///             for action in decision.approved {
///                 // Run it with the values of `action`, never with those of the proposal.
///                 let _kind = action.kind();
///             }
///         },
///     )
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ActionApproval<'a> {
    state: &'a ApprovalState,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> ActionApproval<'a> {
    /// The view of this state.
    pub fn new(state: &'a ApprovalState) -> ActionApproval<'a> {
        ActionApproval { state, wire: None }
    }

    /// Reports the decision, once for each list; `state` finds the [`ApprovalState`] in the host.
    /// Without it every control is disabled.
    pub fn on_decide<S: 'static>(
        mut self,
        state: fn(&mut S) -> &mut ApprovalState,
        handler: impl Fn(&mut S, ActionDecision, &mut Tx) + 'static,
    ) -> ActionApproval<'a> {
        self.wire = Some(Box::new(Host {
            state,
            handler: Rc::new(handler),
        }));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let space = measures(kit).space;
        let messages = kit.ext::<Messages>();
        let root = col()
            .key(self.state.key.clone())
            .self_stretch()
            .gap(space.group);
        let Some(open) = &self.state.open else {
            return root;
        };
        let total = open.list.actions().len();
        let title = fill(&messages.actions, &[("count", &total.to_string())]);
        let roles = text_roles(kit);
        // Only the count is announced; the cards would be far too much to read out.
        let heading = text(title.clone())
            .key(format!("{}/count", self.state.list_key(open)))
            .role("status")
            .label(title.clone())
            .font(roles.style(roles.h4))
            .color(kit.c.text_base)
            .selectable(true)
            .selection_color(kit.selection());
        let room = Room::new();
        let cards = open.list.actions().iter().enumerate();
        let cards = cards.map(|(at, action)| self.card(kit, &messages, &room, open, at, action));
        root.role("group")
            .label(title)
            .child(heading)
            .children(cards)
            .child(self.buttons(kit, &messages, open))
    }

    fn card(
        &self,
        kit: &Kit,
        messages: &Messages,
        room: &Room,
        open: &Open,
        at: usize,
        action: &CheckedAction,
    ) -> El {
        let layout = measures(kit);
        let space = layout.space;
        let included = !open.left_out.contains(action.id());
        let place = (at + 1).to_string();
        let total = open.list.actions().len().to_string();
        let name = fill(
            &messages.action_name,
            &[
                ("place", &place),
                ("count", &total),
                ("title", action.title()),
            ],
        );
        let list = self.state.list_key(open);
        let key = format!("{list}/action/{}", action.id().key_part());
        let mut card = col()
            .key(key.clone())
            .role("group")
            .label(name.clone())
            .self_stretch()
            .gap(space.related)
            .padding(space.panel)
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .child(
                self.choice(kit, open, action, name, included)
                    .key(format!("{key}/include")),
            );
        if let Some(warning) = action.warning() {
            card = card.child(warning_line(kit, warning));
        }
        if !action.fields().is_empty() {
            let rows = action
                .fields()
                .iter()
                .map(|f| field_row(kit, messages, room, f));
            card = card.child(
                col()
                    .selection_group(true)
                    .self_stretch()
                    .gap(space.control)
                    .children(rows),
            );
        }
        if !included {
            let note = text(messages.action_left_out.clone())
                .key(format!("{key}/left-out"))
                .font(caption(kit))
                .color(kit.c.text_muted)
                .selectable(true)
                .selection_color(kit.selection());
            card = card.child(note);
        }
        card
    }

    /// The check box whose label is the title of the action.
    fn choice(
        &self,
        kit: &Kit,
        open: &Open,
        action: &CheckedAction,
        name: String,
        included: bool,
    ) -> El {
        let roles = text_roles(kit);
        let (font, title) = (roles.style(roles.h5), action.title().to_owned());
        let boxed = Checkbox::new(included)
            .label(name)
            .gap(measures(kit).space.related)
            .wrap()
            .label_with(move |_, ink| text(title).wrap().font(font).color(ink));
        match &self.wire {
            Some(wire) => wire.include(boxed, open.request_id, action.id(), !included),
            None => boxed.disabled(true),
        }
        .build(kit)
    }

    fn buttons(&self, kit: &Kit, messages: &Messages, open: &Open) -> El {
        let list = self.state.list_key(open);
        let (count, total) = (open.count(), open.list.actions().len());
        let approve = fill(
            &messages.action_approve,
            &[("count", &count.to_string()), ("total", &total.to_string())],
        );
        let button = |id: &str, label: String, variant, approve: bool| {
            let button = Button::new(label).variant(variant).press_on_return(true);
            let button = match &self.wire {
                Some(wire) if !approve || count > 0 => {
                    let said = &messages.action_decided;
                    button.on_press(wire.decide(open.request_id, approve, said))
                }
                _ => button.disabled(true),
            };
            button.build(kit).key(format!("{list}/{id}"))
        };
        row()
            .flex_wrap()
            .items_center()
            .gap(measures(kit).space.related)
            .child(button("approve", approve, ButtonVariant::Contrast, true))
            .child(button(
                "reject",
                messages.action_reject.clone(),
                ButtonVariant::Neutral,
                false,
            ))
    }
}

fn warning_line(kit: &Kit, warning: &str) -> El {
    let layout = measures(kit);
    row()
        .self_stretch()
        .items_center()
        // As between the check box and its title, so that both texts start at one line.
        .gap(layout.space.related)
        .child(icon(&glyphs::WARNING, layout.icon.regular).color(kit.c.warning.icon))
        .child(
            text(warning.to_owned())
                .wrap()
                .grow(1.0)
                .min_w(0.0)
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .selectable(true)
                .selection_color(kit.selection()),
        )
}

/// The label and the whole value beside it. A value is never cut off: what is not read cannot be
/// approved.
fn field_row(kit: &Kit, messages: &Messages, room: &Room, field: &CheckedField) -> El {
    let shown = match field.value() {
        None => Err(&messages.action_not_given),
        Some(ActionValue::Text(text)) if text.is_empty() => Err(&messages.action_empty),
        Some(ActionValue::Text(text)) => Ok(room.coded(revealed(text).into_owned())),
        Some(ActionValue::Whole(number)) => Ok(number.to_string()),
        Some(ActionValue::Flag(true)) => Ok(messages.action_yes.clone()),
        Some(ActionValue::Flag(false)) => Ok(messages.action_no.clone()),
        Some(ActionValue::Choice(option)) => Ok(option.label.clone()),
    };
    let label = field.label();
    let words = |s: String| {
        text(s)
            .wrap_anywhere()
            .selectable(true)
            .selection_color(kit.selection())
            .grow(1.0)
            .w(0.0)
            .min_w(0.0)
    };
    let (name, value) = match shown {
        Ok(value) => {
            // A line break is said, or a value could sound like further fields.
            let said = value.replace('\n', &messages.action_line_break);
            let parts = [("label", label), ("value", said.as_str())];
            let name = fill(&messages.action_field, &parts);
            let whole = match room.whole(&value).as_slice() {
                [_] | [] => words(value.clone()),
                // One paragraph of it would stop the window (`ACA-021` asks for all of it).
                many => col()
                    .grow(1.0)
                    .w(0.0)
                    .min_w(0.0)
                    .children(many.iter().map(|piece| {
                        let piece = text((*piece).to_owned()).wrap_anywhere();
                        let piece = piece.self_stretch().min_w(0.0).font(kit.ty.body);
                        piece
                            .color(kit.c.text_base)
                            .selectable(true)
                            .selection_color(kit.selection())
                    })),
            };
            (name, whole.color(kit.c.text_base))
        }
        // The sign and the other name tell the words of the library from a value that says the same.
        Err(state) => {
            let layout = measures(kit);
            let sign = icon(&glyphs::INFO, layout.icon.regular).color(kit.c.icon_muted);
            let line = words(state.clone())
                .font(kit.ty.body)
                .color(kit.c.text_muted);
            let value = row().grow(1.0).w(0.0).items_center();
            let value = value.gap(layout.space.control).children([sign, line]);
            let parts = [("label", label), ("state", state.as_str())];
            (fill(&messages.action_no_value, &parts), value)
        }
    };
    row()
        .role("text")
        .label(name)
        .self_stretch()
        .items_start()
        .gap(measures(kit).space.group)
        .child(
            text(label.to_owned())
                .wrap()
                .w(kit.ext::<PatternTokens>().label_width)
                // In a narrow width the value keeps the larger part.
                .shrink_by(LABEL_YIELDS)
                .min_w(measures(kit).size.touch * 1.5)
                .font(kit.ty.body)
                .color(kit.c.text_muted)
                .selectable(true)
                .selection_color(kit.selection())
                .a11y_hidden(),
        )
        .child(
            value
                .min_w(measures(kit).size.touch * 3.0)
                .font(kit.ty.body)
                .a11y_hidden(),
        )
}

/// How much more the column of labels gives up than the values, where both have too little.
const LABEL_YIELDS: f32 = 20.0;

/// The list of the story. It is built here because `view.stories` may not use `model.form`.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_approval(kit: &Kit) -> El {
    let words =
        |id: &str, label: &str| ActionField::new(id, label, ActionFieldKind::Text { max: 200 });
    let specs = vec![
        ActionSpec::new("move", "Move a file")
            .field(words("from", "From"))
            .field(words("to", "To")),
        ActionSpec::new("delete", "Delete a file")
            .warning("The file cannot be brought back.")
            .field(words("file", "File")),
    ];
    let value = |text: &str| ProposedValue::Text(text.into());
    let proposal = [
        ProposedAction::new("1", "move")
            .argument("from", value("notes/draft.md"))
            .argument("to", value("archive/2026/draft.md")),
        ProposedAction::new("2", "delete").argument("file", value("notes/old.md")),
    ];
    let mut state = ApprovalState::new("approval");
    let list = ActionCatalog::new(specs).map(|catalog| catalog.check(&proposal));
    if let Ok(Ok(list)) = list {
        let _ = state.open(list);
    }
    let mut view = ActionApproval::new(&state);
    view.wire = Some(Box::new(Idle));
    view.build(kit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::form::{ActionCatalog, ActionSpec, ProposedAction};

    fn list() -> Option<ActionList> {
        let catalog = ActionCatalog::new(vec![ActionSpec::new("sync", "Fetch")]).ok()?;
        catalog.check(&[ProposedAction::new("a", "sync")]).ok()
    }

    /// A control may report after its list is gone, if the host changed the state in between.
    #[test]
    fn aca033_a_press_for_an_earlier_list_does_nothing() {
        let mut state = ApprovalState::new("approval");
        let (Some(first), Some(second)) = (list(), list()) else {
            unreachable!("the proposal is valid")
        };
        let old = state.open(first);
        assert_eq!(state.withdraw(), old);
        let new = state.open(second);
        assert_eq!((old, new), (Some(RequestId(1)), Some(RequestId(2))));
        state.include(RequestId(1), &Id::new("a"), false);
        assert!(state.is_included("a"));
        for approve in [true, false] {
            assert_eq!(state.decide(RequestId(1), approve), None);
        }
        assert_eq!(state.waiting(), new);
        let decision = state.decide(RequestId(2), true);
        assert!(decision.is_some_and(|d| d.approved.len() == 1));
        assert_eq!(state.decide(RequestId(2), true), None, "only once");
    }
}
