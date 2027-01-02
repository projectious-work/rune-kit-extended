//! The examples of the group "Components": an order form, properties, navigation, data states, connection and session notices and
//! the command palette. The gallery is the host: every answer comes from a button, never from a
//! clock or a network.

use rune::{El, KeyEvent, Tx, col, row, text};
use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::form::{
    CheckResult, ChoiceOption, Condition, FieldKind, FieldSpec, FieldValue, FormEvent, FormOutput,
    FormState, Rule,
};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::{Button, Checkbox, Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{
    BreadcrumbEvent, Breadcrumbs, Command, CommandPalette, CommandPaletteEvent,
    CommandPaletteState, Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion,
    ConnectionState, ConnectionStatus, Crumb, Form, FormEdits, Pagination, PermissionNotice,
    SaveState, SaveStatus, SessionExpired, StatePanel, Step, StepState, Stepper,
};

use super::pages::{Appearance, Page};
use super::shell::go;
use super::{Gallery, access, approval, inspector, layout, motion, phone, programs, space};

/// The height of the data box; it stays while the state changes, so that nothing below jumps.
const DATA_HEIGHT: f32 = 200.0;
const ROWS: usize = 5;
const PAGES_OF_ORDERS: usize = 10;
const PATH: [&str; 6] = [
    "Shop",
    "Orders",
    "2026",
    "December",
    "Week 52",
    "Order 1024",
];
const STEPS: [&str; 4] = ["Cart", "Address", "Payment", "Review"];
const CUSTOMERS: [&str; 5] = [
    "Ada Park",
    "Ben Ortiz",
    "Chi Nwosu",
    "Dana Roth",
    "Eli Sato",
];

/// What the list of orders shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Data {
    Ready,
    Loading,
    Empty,
    NoResults,
    Failed,
}

const DATA: [(Data, &str, &str); 5] = [
    (Data::Ready, "ready", "Data"),
    (Data::Loading, "loading", "Loading"),
    (Data::Empty, "empty", "Empty"),
    (Data::NoResults, "no-results", "No results"),
    (Data::Failed, "failed", "Failed"),
];

/// A check that the form asked for and the host has not answered.
struct Asked {
    request: RequestId,
    number: String,
}

struct Order {
    form: Option<FormState>,
    edits: FormEdits,
    asked: Option<Asked>,
    /// The user has tried to place the order while the check was open.
    waiting: bool,
    said: String,
}

struct Navigation {
    depth: usize,
    expanded: bool,
    step: usize,
    page: usize,
}

struct Session {
    connection: ConnectionState,
    save: SaveState,
    conflicts: Vec<Conflict>,
    owner: bool,
    expired: bool,
    said: String,
}

/// The state of the examples.
pub struct Patterns {
    order: Order,
    navigation: Navigation,
    data: Data,
    session: Session,
    pub(super) access: access::Reach,
    pub(super) motion: motion::Steps,
    pub(super) inspector: inspector::Inspector,
    pub(super) approval: approval::Approval,
    pub(super) programs: programs::Programs,
    palette: CommandPaletteState,
    commands: Vec<Command>,
}

fn choice(id: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        id: Id::new(id),
        label: label.into(),
    }
}

fn fields() -> Vec<FieldSpec> {
    let ways = FieldKind::Choice(vec![
        choice("pickup", "Pick up in the shop"),
        choice("courier", "Send by courier"),
    ]);
    let courier = FieldValue::Choice(Some(Id::new("courier")));
    let required =
        |id: &str, label: &str, kind| FieldSpec::new(id, label, kind).rule(Rule::Required);
    vec![
        required("name", "Name", FieldKind::Text),
        required("email", "Email", FieldKind::Text).rule(Rule::Email),
        required("customer", "Customer number", FieldKind::Text)
            .checked()
            .help("For example C-1024."),
        required("delivery", "Delivery", ways),
        required("address", "Address", FieldKind::Text)
            .visible_if(Condition::Is(Id::new("delivery"), courier)),
        required("ordered", "Order date", FieldKind::Text).rule(Rule::Date),
        required("wanted", "Wanted date", FieldKind::Text)
            .rule(Rule::NotBefore(Id::new("ordered")))
            .help("Not before the order date."),
    ]
}

impl Order {
    fn new() -> Order {
        let mut form = FormState::new(fields()).ok();
        if let (Some(form), Some(today)) = (&mut form, Date::new(2026, 12, 23)) {
            // The field is declared above, so this cannot fail.
            let _ = form.set_initial("ordered", FieldValue::Text(today.to_string()));
        }
        let edits = form.as_ref().map(FormEdits::new).unwrap_or_default();
        Order {
            form,
            edits,
            asked: None,
            waiting: false,
            said: "No order placed yet".into(),
        }
    }

    /// Applies what the user did; the result is the field that stops a submit.
    fn event(&mut self, event: FormEvent) -> Option<Id> {
        let form = self.form.as_mut()?;
        if matches!(event, FormEvent::Changed(..)) {
            self.waiting = false;
        }
        let outputs = form.apply(event);
        let invalid = outputs.iter().find_map(|output| match output {
            FormOutput::Invalid { field } => Some(field.clone()),
            _ => None,
        });
        self.carry_out(outputs);
        invalid
    }

    fn carry_out(&mut self, outputs: Vec<FormOutput>) {
        for output in outputs {
            match output {
                FormOutput::CheckNeeded {
                    request_id, value, ..
                } => {
                    let FieldValue::Text(number) = value else {
                        continue;
                    };
                    self.asked = Some(Asked {
                        request: request_id,
                        number,
                    });
                }
                FormOutput::Cancelled { .. } => self.asked = None,
                FormOutput::Submitted(values) => {
                    self.waiting = false;
                    self.said = format!("Order placed with {} fields", values.len());
                }
                FormOutput::Invalid { .. } => self.said = "Fix the marked fields".into(),
                FormOutput::Waiting { .. } => {
                    self.waiting = true;
                    self.said = "Waiting for the customer number check".into();
                }
                _ => {}
            }
        }
    }

    /// The host's answer: customer numbers start with `C-`.
    fn answer(&mut self) {
        let (Some(form), Some(asked)) = (&mut self.form, self.asked.take()) else {
            return;
        };
        let known = asked.number.starts_with("C-");
        let result = if known {
            CheckResult::Valid
        } else {
            CheckResult::Invalid("No customer has this number".into())
        };
        let _ = form.answer(asked.request, result);
        if std::mem::take(&mut self.waiting) {
            // A refused number shows at its field, which is above the button just pressed.
            let _ = self.event(FormEvent::Submit);
        } else {
            self.said = if known {
                "Customer number found".into()
            } else {
                "Customer number not found".into()
            };
        }
    }

    fn reset(&mut self) {
        let Some(form) = &mut self.form else { return };
        let outputs = form.reset();
        self.edits.sync(form);
        self.waiting = false;
        self.carry_out(outputs);
        self.said = "Form cleared".into();
    }
}

fn conflicts() -> Vec<Conflict> {
    let version = |value: &str, detail: &str| ConflictVersion {
        value: value.into(),
        detail: Some(detail.into()),
    };
    let conflict = |id: &str, title: &str, mine, theirs| Conflict {
        id: Id::new(id),
        title: title.into(),
        mine,
        theirs,
    };
    vec![
        conflict(
            "date",
            "Delivery date",
            version("28 December", "You, today at 09:14"),
            version("30 December", "Sam, today at 09:20"),
        ),
        conflict(
            "pieces",
            "Pieces",
            version("12", "You, today at 09:15"),
            version("10", "Sam, today at 09:21"),
        ),
    ]
}

fn commands(owner: bool) -> Vec<Command> {
    let of = |group: &str, id: &str, title: &str| Command::new(id, title).group(group);
    let mut delete = of("Order", "delete", "Delete order");
    if !owner {
        delete = delete.disabled("Only owners may delete");
    }
    vec![
        of("Order", "place", "Place order"),
        of("Order", "clear", "Clear form").keywords(["reset"]),
        delete,
        of("States", "loading", "Show loading"),
        of("States", "failed", "Show failure"),
        of("Session", "offline", "Lose connection"),
        of("Session", "conflicts", "Bring back conflicts"),
        of("Session", "expire", "End session").keywords(["sign out"]),
        of("View", "appearance", "Switch light or dark").keywords(["theme"]),
    ]
}

impl Session {
    fn new() -> Session {
        Session {
            connection: ConnectionState::Online,
            save: SaveState::Saved,
            conflicts: conflicts(),
            owner: false,
            expired: false,
            said: "Nothing happened yet".into(),
        }
    }

    /// How many changes are not saved.
    fn unsaved(&self) -> usize {
        match self.save {
            SaveState::Saved => 0,
            SaveState::Saving { count }
            | SaveState::Waiting { count }
            | SaveState::Failed { count } => count,
            _ => 1,
        }
    }

    fn change(&mut self) {
        let count = self.unsaved() + 1;
        self.save = if self.connection == ConnectionState::Online {
            SaveState::Saving { count }
        } else {
            SaveState::Waiting { count }
        };
    }

    fn connect(&mut self, state: ConnectionState) {
        self.connection = state;
        let count = self.unsaved();
        if count > 0 {
            self.save = if state == ConnectionState::Online {
                SaveState::Saving { count }
            } else {
                SaveState::Waiting { count }
            };
        }
    }

    fn decide(&mut self, event: &ConflictEvent) {
        let Some(at) = self.conflicts.iter().position(|c| c.id == event.id) else {
            return;
        };
        let title = self.conflicts.remove(at).title;
        let kept = match event.choice {
            ConflictChoice::KeepMine => "yours",
            ConflictChoice::TakeTheirs => "theirs",
        };
        self.said = format!("{title}: kept {kept}");
    }
}

impl Patterns {
    pub fn new() -> Patterns {
        Patterns {
            order: Order::new(),
            navigation: Navigation {
                depth: PATH.len(),
                expanded: false,
                step: 1,
                page: 1,
            },
            data: Data::Ready,
            session: Session::new(),
            access: access::Reach::new(),
            motion: motion::Steps::new(),
            inspector: inspector::Inspector::new(),
            approval: approval::Approval::new(),
            programs: programs::Programs::new(),
            palette: CommandPaletteState::new("pat/palette"),
            commands: commands(false),
        }
    }

    fn set_owner(&mut self, owner: bool) {
        self.session.owner = owner;
        self.commands = commands(owner);
    }
}

/// Runs a command, opens the page that it changes and brings the example into view.
fn run(s: &mut Gallery, id: &str, tx: &mut Tx) {
    let p = &mut s.patterns;
    let (page, example) = match id {
        "place" => {
            let field = p.order.event(FormEvent::Submit);
            go(s, tx, Page::Forms, None);
            match field {
                Some(field) => reveal(tx, Page::Forms, &format!("order/field/{field}")),
                None => reveal(tx, Page::Forms, "example/order"),
            }
            return;
        }
        "clear" => {
            p.order.reset();
            (Page::Forms, "order")
        }
        "delete" => {
            p.session.said = "Order deleted".into();
            (Page::States, "session")
        }
        "loading" | "failed" => {
            p.data = if id == "loading" {
                Data::Loading
            } else {
                Data::Failed
            };
            (Page::States, "data")
        }
        "offline" => {
            p.session.connect(ConnectionState::Offline);
            (Page::States, "connection")
        }
        "conflicts" => {
            p.session.conflicts = conflicts();
            (Page::States, "session")
        }
        "expire" => {
            p.session.expired = true;
            (Page::States, "session")
        }
        "appearance" => {
            let next = match s.appearance() {
                Appearance::Light => Appearance::Dark,
                Appearance::Dark => Appearance::Light,
            };
            s.set_appearance(next);
            return;
        }
        _ => return,
    };
    go(s, tx, page, None);
    reveal(tx, page, &format!("example/{example}"));
}

/// Scrolls the page, and nothing else, until the element shows.
fn reveal(tx: &mut Tx, page: Page, key: &str) {
    tx.scroll_into_view_in(format!("page/{}", page.id()), key.to_owned());
}

/// What the form reports. The form itself brings the field that stops a submit into view.
fn form_event(s: &mut Gallery, event: FormEvent, _: &mut Tx) {
    s.patterns.order.event(event);
}

/// Ctrl+K, or Cmd+K, opens the command palette on the pages of the group "Components".
pub fn on_key(state: &mut Gallery, event: &KeyEvent, _: &mut Tx) -> bool {
    let components = state.page().group().is_some_and(|g| g.id == "components");
    let opens = event.is_command('k') && components;
    if opens {
        state.patterns.palette.open();
    }
    opens
}

/// The palette over the whole window, while it is open.
pub fn palette(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    CommandPalette::new(
        |s: &Gallery| &s.patterns.palette,
        |s: &mut Gallery| &mut s.patterns.palette,
        |s: &Gallery| &s.patterns.commands,
    )
    .on_event(|s: &mut Gallery, event, tx| {
        if let CommandPaletteEvent::Run(id) = event {
            run(s, id.as_str(), tx);
        }
    })
    .build(state, k, &mut layer);
    layer
}

pub(super) fn button(
    k: &Kit,
    key: &str,
    label: &str,
    press: impl Fn(&mut Gallery) + 'static,
) -> El {
    Button::new(label.to_owned())
        .press_on_return(true)
        .on_press(press)
        .build(k)
        .key(key.to_owned())
}

pub(super) fn buttons(k: &Kit, children: impl IntoIterator<Item = El>) -> El {
    row()
        .self_stretch()
        .flex_wrap()
        .gap(space::of(k).related)
        .items_center()
        .children(children)
}

pub(super) fn words(k: &Kit, content: impl Into<String>) -> El {
    text(content.into())
        .wrap()
        .self_stretch()
        .font(k.ty.small)
        .color(k.c.text_muted)
        .selectable(true)
        .selection_color(k.selection())
}

pub(super) fn note(k: &Kit, key: &str, content: &str) -> El {
    words(k, content).key(key.to_owned()).role("status")
}

/// The parts of an example, one below the other.
pub(super) fn section(k: &Kit, children: Vec<El>) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .items_start()
        .children(children)
}

/// The example `order`.
pub(super) fn order(state: &Gallery, k: &Kit) -> El {
    let order = &state.patterns.order;
    let mut parts = Vec::new();
    if let Some(form) = &order.form {
        let view = Form::new("order", form, &order.edits)
            .submit_label("Place order")
            .on_event(|s: &mut Gallery| &mut s.patterns.order.edits, form_event)
            .build(k);
        parts.push(col().w_full().max_w(space::FORM).child(view));
    }
    let mut actions = Vec::new();
    if order.asked.is_some() {
        actions.push(button(k, "pat/order/answer", "Host: answer check", |s| {
            s.patterns.order.answer();
        }));
    }
    actions.push(button(k, "pat/order/clear", "Clear form", |s| {
        s.patterns.order.reset();
    }));
    // What the gallery adds stands beside the form, so that the form ends with its own button.
    parts.push(section(
        k,
        vec![buttons(k, actions), note(k, "pat/order/said", &order.said)],
    ));
    let mut place = row();
    if phone::compact(k).on {
        place = col();
    }
    place
        .w_full()
        .items_start()
        .gap(space::of(k).section)
        .children(parts)
}

fn crumbs(depth: usize) -> Vec<Crumb> {
    let names = PATH.iter().take(depth);
    names
        .map(|name| Crumb {
            id: Id::new(*name),
            label: (*name).into(),
        })
        .collect()
}

fn path(navigation: &Navigation, k: &Kit) -> El {
    let crumbs = crumbs(navigation.depth);
    let view = Breadcrumbs::new("pat/path", &crumbs)
        .expanded(navigation.expanded)
        .on_event(|s: &mut Gallery, event, _| {
            let navigation = &mut s.patterns.navigation;
            match event {
                BreadcrumbEvent::Selected(id) => {
                    let at = PATH.iter().position(|name| *name == id.as_str());
                    navigation.depth = at.map_or(PATH.len(), |at| at + 1);
                    navigation.expanded = false;
                }
                BreadcrumbEvent::Expanded => navigation.expanded = true,
                _ => {}
            }
        })
        .build(k);
    let mut children = vec![view];
    if navigation.depth < PATH.len() {
        children.push(button(k, "pat/path/back", "Back to the order", |s| {
            s.patterns.navigation.depth = PATH.len();
        }));
    }
    buttons(k, children)
}

fn steps(current: usize, k: &Kit) -> [El; 2] {
    let steps: Vec<Step> = STEPS
        .iter()
        .enumerate()
        .map(|(i, name)| Step {
            id: Id::new(*name),
            label: (*name).into(),
            state: match i.cmp(&current) {
                std::cmp::Ordering::Less => StepState::Done,
                std::cmp::Ordering::Equal => StepState::Current,
                std::cmp::Ordering::Greater => StepState::Upcoming,
            },
        })
        .collect();
    let stepper = Stepper::new("pat/steps", &steps)
        .on_select(|s: &mut Gallery, id, _| {
            let at = STEPS.iter().position(|name| *name == id.as_str());
            if let Some(at) = at {
                s.patterns.navigation.step = at;
            }
        })
        .build(k);
    let moves = buttons(
        k,
        [
            button(k, "pat/steps/back", "Back", |s| {
                let step = &mut s.patterns.navigation.step;
                *step = step.saturating_sub(1);
            }),
            button(k, "pat/steps/next", "Next", |s| {
                let step = &mut s.patterns.navigation.step;
                *step = (*step + 1).min(STEPS.len() - 1);
            }),
        ],
    );
    [stepper, moves]
}

fn order_rows(page: usize, k: &Kit) -> El {
    let first = (page - 1) * ROWS;
    let lines = (first..first + ROWS).map(|i| {
        let customer = CUSTOMERS[(i * 3) % CUSTOMERS.len()];
        text(format!("Order {} · {customer}", 1001 + i))
            .font(k.ty.ui)
            .color(k.c.text_base)
            .key(format!("pat/orders/{i}"))
            .selectable(true)
            .selection_color(k.selection())
    });
    col()
        .selection_group(true)
        .gap(space::of(k).control)
        .children(lines)
}

/// The example `breadcrumbs`.
pub(super) fn breadcrumbs(state: &Gallery, k: &Kit) -> El {
    section(k, vec![path(&state.patterns.navigation, k)])
}

/// The example `stepper`.
pub(super) fn stepper(state: &Gallery, k: &Kit) -> El {
    section(k, steps(state.patterns.navigation.step, k).into())
}

/// The example `pagination`.
pub(super) fn pagination(state: &Gallery, k: &Kit) -> El {
    let page = state.patterns.navigation.page;
    let pages = Pagination::new("pat/pages", page, PAGES_OF_ORDERS)
        .on_select(|s: &mut Gallery, page, _| s.patterns.navigation.page = page)
        .build(k);
    section(k, vec![order_rows(page, k), pages])
}

fn data_content(state: &Gallery, k: &Kit) -> El {
    let show = |data: Data| move |s: &mut Gallery, _: &mut Tx| s.patterns.data = data;
    let key = "pat/data/panel";
    let panel = match state.patterns.data {
        Data::Ready => {
            return col()
                .padding(space::of(k).panel)
                .child(order_rows(state.patterns.navigation.page, k));
        }
        Data::Loading => StatePanel::loading(key),
        Data::Empty => StatePanel::empty(key)
            .detail("No order has been placed.")
            .action("Load orders", show(Data::Loading)),
        Data::NoResults => StatePanel::no_results(key)
            .detail("No order matches the search.")
            .action("Clear search", show(Data::Ready)),
        Data::Failed => StatePanel::failed(key)
            .detail("The server did not answer.")
            .action("Try again", show(Data::Loading)),
    };
    panel.build(k).grow(1.0)
}

/// The example `data`.
pub(super) fn data_states(state: &Gallery, k: &Kit) -> El {
    let titles = DATA.map(|d| d.2);
    let selected = DATA.iter().position(|d| d.0 == state.patterns.data);
    let control = SegmentedControl::new(&titles, selected)
        .label("Data state")
        .key("pat/data/state");
    let mut control = layout::choice(k, control, 440.0);
    for (i, (_, id, _)) in DATA.iter().enumerate() {
        control = control.segment_key(i, format!("pat/data/{id}"));
    }
    let control = control
        .on_pick(|s: &mut Gallery, i, _| {
            if let Some(&(data, ..)) = DATA.get(i) {
                s.patterns.data = data;
            }
        })
        .build(k);
    let frame = col()
        .key("pat/data/box")
        .self_stretch()
        .h(DATA_HEIGHT)
        .radius(k.radius.lg)
        .border(1.0, k.c.border_base)
        .child(data_content(state, k));
    let mut children = vec![control, frame];
    if state.patterns.data == Data::Loading {
        children.push(button(k, "pat/data/deliver", "Host: deliver data", |s| {
            s.patterns.data = Data::Ready;
        }));
    }
    section(k, children)
}

fn connection_and_save(session: &Session, k: &Kit) -> Vec<El> {
    let connection = ConnectionStatus::new("pat/connection", session.connection)
        .on_retry(|s: &mut Gallery, _| {
            s.patterns.session.connect(ConnectionState::Connecting);
        })
        .build(k);
    let save = SaveStatus::new("pat/save", session.save)
        .on_retry(|s: &mut Gallery, _| {
            let session = &mut s.patterns.session;
            let count = session.unsaved();
            session.save = SaveState::Saving { count };
        })
        .build(k);
    let mut actions = vec![button(k, "pat/session/change", "Make a change", |s| {
        s.patterns.session.change();
    })];
    match session.connection {
        ConnectionState::Online => {
            actions.push(button(k, "pat/session/offline", "Lose connection", |s| {
                s.patterns.session.connect(ConnectionState::Offline);
            }));
        }
        ConnectionState::Connecting => {
            actions.push(button(k, "pat/session/connect", "Host: connect", |s| {
                s.patterns.session.connect(ConnectionState::Online);
            }));
        }
        _ => {}
    }
    if matches!(session.save, SaveState::Saving { .. }) {
        actions.push(button(k, "pat/session/saved", "Host: save", |s| {
            s.patterns.session.save = SaveState::Saved;
        }));
        actions.push(button(k, "pat/session/refuse", "Host: fail save", |s| {
            let session = &mut s.patterns.session;
            let count = session.unsaved();
            session.save = SaveState::Failed { count };
        }));
    }
    vec![connection, save, buttons(k, actions)]
}

fn permission(session: &Session, k: &Kit) -> Vec<El> {
    let owner = session.owner;
    let delete = Button::new("Delete order")
        .press_on_return(true)
        .disabled(!owner)
        .on_press(|s: &mut Gallery| s.patterns.session.said = "Order deleted".into())
        .build(k)
        .key("pat/session/delete");
    let switch = Checkbox::new(owner)
        .label("Signed in as owner")
        .on_toggle(move |s: &mut Gallery| s.patterns.set_owner(!owner))
        .build(k)
        .key("pat/session/owner");
    let mut out = vec![buttons(k, [delete, switch])];
    if !owner {
        let notice = PermissionNotice::new(
            "pat/permission",
            "Delete order",
            "Only owners may delete orders.",
        );
        out.push(notice.build(k));
    }
    out
}

fn expiry(session: &Session, k: &Kit) -> El {
    if !session.expired {
        return button(k, "pat/session/expire", "End session", |s| {
            s.patterns.session.expired = true;
        });
    }
    SessionExpired::new("pat/expired")
        .detail("Your changes are kept until you sign in.")
        .on_sign_in(|s: &mut Gallery, _| {
            s.patterns.session.expired = false;
            s.patterns.session.said = "Signed in again".into();
        })
        .build(k)
}

/// The example `connection`.
pub(super) fn connection(state: &Gallery, k: &Kit) -> El {
    section(k, connection_and_save(&state.patterns.session, k))
}

/// The example `session`: conflicts, a refused action and an expired session.
pub(super) fn session(state: &Gallery, k: &Kit) -> El {
    let session = &state.patterns.session;
    let mut children = Vec::new();
    let list = ConflictList::new("pat/conflicts", &session.conflicts)
        .on_decide(|s: &mut Gallery, event, _| s.patterns.session.decide(&event))
        .build(k);
    if session.conflicts.is_empty() {
        children.push(button(
            k,
            "pat/session/conflicts",
            "Bring back conflicts",
            |s| {
                s.patterns.session.conflicts = conflicts();
            },
        ));
    } else {
        children.push(list);
    }
    children.extend(permission(session, k));
    children.push(expiry(session, k));
    children.push(note(k, "pat/session/said", &session.said));
    section(k, children)
}

/// The example `palette`: the button that opens it. The palette itself lies over the window.
pub(super) fn commands_intro(_: &Gallery, k: &Kit) -> El {
    let open = button(k, "pat/commands", "Commands", |s| s.patterns.palette.open());
    section(
        k,
        vec![
            words(
                k,
                "Made-up data. Buttons that start with Host answer for a server.",
            ),
            row().gap(space::of(k).related).items_center().children([
                open,
                text("Ctrl+K or Cmd+K")
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .selectable(true)
                    .selection_color(k.selection()),
            ]),
        ],
    )
}
