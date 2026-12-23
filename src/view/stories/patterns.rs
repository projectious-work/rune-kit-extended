//! The stories of navigation and state presets (`navigation-and-states`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::model::base::Id;
use crate::view::patterns::{
    Breadcrumbs, Conflict, ConflictList, ConflictVersion, ConnectionState, ConnectionStatus, Crumb,
    Pagination, PermissionNotice, SaveState, SaveStatus, SessionExpired, StatePanel, Step,
    StepState, Stepper,
};

const fn story(
    id: &'static str,
    component: &'static str,
    variant: &'static str,
    build: fn(&Kit) -> El,
) -> Story {
    Story {
        id,
        component,
        variant,
        states: &[],
        feature: "patterns",
        fixture: "fixed texts",
        seed: 0,
        controls: &["Tab", "Enter", "Space"],
        expected: &[],
        build,
    }
}

fn page(kit: &Kit, content: El) -> El {
    col().padding(16.0).fill(kit.c.bg_base).child(content)
}

/// The stories in the order of the specification.
pub(super) fn stories() -> Vec<Story> {
    let mut all = navigation();
    all.extend(session());
    all
}

fn navigation() -> Vec<Story> {
    vec![
        Story {
            states: &["page 5 of 10"],
            expected: &[("navigation", "Pages"), ("button", "Page 5 of 10")],
            ..story(
                "patterns.pagination.middle",
                "Pagination",
                "middle",
                pagination,
            )
        },
        Story {
            states: &["middle hidden"],
            expected: &[
                ("navigation", "Path"),
                ("link", "Workspace"),
                ("button", "Show the whole path"),
            ],
            ..story(
                "patterns.breadcrumbs.collapsed",
                "Breadcrumbs",
                "collapsed",
                breadcrumbs,
            )
        },
        Story {
            states: &["done", "error", "current", "upcoming"],
            expected: &[
                ("list", "Steps"),
                ("button", "Step 2 of 4: Billing, has an error"),
            ],
            ..story("patterns.stepper.error", "Stepper", "error", stepper)
        },
        Story {
            states: &["loading"],
            controls: &[],
            expected: &[("status", "Loading")],
            ..story(
                "patterns.state-panel.loading",
                "StatePanel",
                "loading",
                loading,
            )
        },
        Story {
            states: &["empty"],
            expected: &[("status", "Nothing here yet"), ("button", "Add a row")],
            ..story("patterns.state-panel.empty", "StatePanel", "empty", empty)
        },
        Story {
            states: &["no results"],
            controls: &[],
            expected: &[("status", "No results")],
            ..story(
                "patterns.state-panel.no-results",
                "StatePanel",
                "no-results",
                no_results,
            )
        },
        Story {
            states: &["failed"],
            expected: &[
                ("alert", "This could not be loaded"),
                ("button", "Try again"),
            ],
            ..story(
                "patterns.state-panel.failed",
                "StatePanel",
                "failed",
                failed,
            )
        },
    ]
}

/// The stories of connection and session states (`connection-states`).
fn session() -> Vec<Story> {
    vec![
        Story {
            states: &["offline"],
            expected: &[("status", "You are offline"), ("button", "Try again")],
            ..story(
                "patterns.connection.offline",
                "ConnectionStatus",
                "offline",
                offline,
            )
        },
        Story {
            states: &["failed"],
            expected: &[("alert", "Changes not saved: 2"), ("button", "Try again")],
            ..story("patterns.save.failed", "SaveStatus", "failed", save_failed)
        },
        Story {
            states: &["one conflict"],
            expected: &[
                ("status", "Changes in conflict: 1"),
                ("button", "Keep mine: Delivery date"),
                ("button", "Take theirs: Delivery date"),
            ],
            ..story("patterns.conflicts.one", "ConflictList", "one", conflicts)
        },
        Story {
            states: &["refused"],
            controls: &[],
            expected: &[("status", "Delete is not available. Only owners may delete.")],
            ..story(
                "patterns.permission.refused",
                "PermissionNotice",
                "refused",
                permission,
            )
        },
        Story {
            states: &["expired"],
            expected: &[("alert", "Your session has expired"), ("button", "Sign in")],
            ..story(
                "patterns.session.expired",
                "SessionExpired",
                "expired",
                expired,
            )
        },
    ]
}

fn offline(kit: &Kit) -> El {
    let line = ConnectionStatus::new("connection", ConnectionState::Offline);
    page(kit, line.idle().build(kit))
}

fn save_failed(kit: &Kit) -> El {
    let line = SaveStatus::new("save", SaveState::Failed { count: 2 });
    page(kit, line.idle().build(kit))
}

fn conflicts(kit: &Kit) -> El {
    let version = |value: &str, detail: &str| ConflictVersion {
        value: value.into(),
        detail: Some(detail.into()),
    };
    let all = [Conflict {
        id: Id::new("date"),
        title: "Delivery date".into(),
        mine: version("12 May", "You, today at 09:14"),
        theirs: version("19 May", "Sam, today at 09:20"),
    }];
    page(kit, ConflictList::new("conflicts", &all).idle().build(kit))
}

fn permission(kit: &Kit) -> El {
    let notice = PermissionNotice::new("permission", "Delete", "Only owners may delete.");
    page(kit, notice.build(kit))
}

fn expired(kit: &Kit) -> El {
    page(kit, SessionExpired::new("session").idle().build(kit))
}

fn pagination(kit: &Kit) -> El {
    page(kit, Pagination::new("pages", 5, 10).idle().build(kit))
}

fn breadcrumbs(kit: &Kit) -> El {
    let names = [
        "Workspace",
        "Projects",
        "Website",
        "Design",
        "Drafts",
        "Start page",
    ];
    let crumbs = names.map(|name| Crumb {
        id: Id::new(name),
        label: name.into(),
    });
    page(kit, Breadcrumbs::new("path", &crumbs).idle().build(kit))
}

fn stepper(kit: &Kit) -> El {
    let steps = [
        ("Items", StepState::Done),
        ("Billing", StepState::Error),
        ("Delivery", StepState::Current),
        ("Review", StepState::Upcoming),
    ];
    let steps = steps.map(|(name, state)| Step {
        id: Id::new(name),
        label: name.into(),
        state,
    });
    page(kit, Stepper::new("steps", &steps).idle().build(kit))
}

fn loading(kit: &Kit) -> El {
    page(kit, StatePanel::loading("state").build(kit))
}

fn empty(kit: &Kit) -> El {
    page(kit, StatePanel::empty("state").idle("Add a row").build(kit))
}

fn no_results(kit: &Kit) -> El {
    let panel = StatePanel::no_results("state").detail("Try another word or remove a filter.");
    page(kit, panel.build(kit))
}

fn failed(kit: &Kit) -> El {
    let panel = StatePanel::failed("state").detail("The server did not answer.");
    page(kit, panel.idle("Try again").build(kit))
}
