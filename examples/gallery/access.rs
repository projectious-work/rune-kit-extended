//! The example `access` of the page "States and notices": what the application can reach. The gallery is
//! the host, so a button answers for the system that ends an access.

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{Access, AccessList, AccessState, AccessSummary};

use super::patterns::{button, section};
use super::{Gallery, layout};

/// The accesses of the example.
pub struct Reach {
    accesses: Vec<Access>,
    open: bool,
    said: String,
}

fn accesses() -> Vec<Access> {
    let access = |id: &str, kind: &str, name: &str, allows: &str, state| Access {
        id: Id::new(id),
        kind: kind.into(),
        name: name.into(),
        allows: allows.into(),
        state,
        detail: None,
    };
    let mut files = access(
        "files",
        "Folder",
        "Orders 2026",
        "Read and change all files in it",
        AccessState::Active,
    );
    files.detail = Some("Since today, 09:12".into());
    vec![
        files,
        access(
            "helper",
            "Agent",
            "Packing helper",
            "Read orders and print labels",
            AccessState::Active,
        ),
        access(
            "mail",
            "Service",
            "Mail",
            "Send messages in your name",
            AccessState::Remembered,
        ),
        access(
            "calendar",
            "Service",
            "Calendar",
            "Read your appointments",
            AccessState::Missing,
        ),
    ]
}

impl Reach {
    pub fn new() -> Reach {
        Reach {
            accesses: accesses(),
            open: true,
            said: "No access ended yet".into(),
        }
    }

    fn end(&mut self, id: &Id) {
        for access in self.accesses.iter_mut().filter(|a| a.id == *id) {
            access.state = AccessState::Ending;
            access.detail = None;
            self.said = format!("{}: asked to end", access.name);
        }
    }

    /// The answer of the system for everything that is ending.
    fn answer(&mut self, ended: bool) {
        let ending = |access: &Access| access.state == AccessState::Ending;
        for access in self.accesses.iter_mut().filter(|a| ending(a)) {
            self.said = if ended {
                format!("{}: ended", access.name)
            } else {
                access.state = AccessState::Active;
                access.detail = Some("Could not be ended: still in use".into());
                format!("{}: not ended", access.name)
            };
        }
        self.accesses.retain(|access| !ending(access));
    }
}

/// The example `access`.
pub(super) fn view(state: &Gallery, k: &Kit) -> El {
    let reach = &state.patterns.access;
    let mut summary = AccessSummary::new("pat/reach", &reach.accesses);
    if !reach.open {
        summary = summary.on_open(|s: &mut Gallery, _| s.patterns.access.open = true);
    }
    let mut actions = Vec::new();
    if reach.open {
        actions.push(button(k, "pat/access/hide", "Hide accesses", |s| {
            s.patterns.access.open = false;
        }));
    }
    let ending = |access: &Access| access.state == AccessState::Ending;
    if reach.accesses.iter().any(ending) {
        actions.push(button(k, "pat/access/ended", "Host: end access", |s| {
            s.patterns.access.answer(true);
        }));
        actions.push(button(k, "pat/access/refused", "Host: fail to end", |s| {
            s.patterns.access.answer(false);
        }));
    }
    actions.push(button(k, "pat/access/again", "Bring back accesses", |s| {
        s.patterns.access = Reach::new();
    }));
    actions.push(layout::status(k, "pat/access/said", &reach.said));
    let mut children = vec![layout::controls(k, actions), summary.build(k)];
    if reach.open {
        children.push(
            AccessList::new("pat/access", &reach.accesses)
                .on_end(|s: &mut Gallery, id, _| s.patterns.access.end(&id))
                .build(k),
        );
    }
    section(k, children)
}
