//! The stories of navigation, state presets (`navigation-and-states`), forms
//! (`forms-and-validation`), the command palette (`command-palette`), the property inspector
//! (`property-inspector`), the version history (`version-history`) and the advanced inputs
//! (`advanced-inputs`).

use crate::view::tokens::Readable;
use rune::{El, TextEdit, col, text};
use rune_kit::{Button, Kit, TextInput};

use super::Story;
use crate::model::base::Id;
use crate::view::messages::Messages;
use crate::view::patterns::{
    Access, AccessList, AccessState, AccessSummary, Board, BoardCard, BoardColumn, Breadcrumbs,
    Command, Conflict, ConflictList, ConflictVersion, ConnectionState, ConnectionStatus, Crumb,
    Motion, Pagination, PermissionNotice, SaveState, SaveStatus, SessionExpired, StatePanel, Step,
    StepState, Stepper, command_panel, command_row, story_approval, story_attachments, story_board,
    story_files, story_form, story_history, story_inspector, story_number, story_tags,
    story_toolbar, story_transfer, story_tree,
};
use crate::view::tokens::measures;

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
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

/// The stories in the order of the specification.
pub(super) fn stories() -> Vec<Story> {
    let mut all = navigation();
    all.extend(versions());
    all.extend(session());
    all.extend(access());
    all.push(Story {
        states: &["open"],
        expected: &[("button", "Show the order")],
        ..story("patterns.motion.unfold", "Motion", "unfold", unfolded)
    });
    all.push(Story {
        states: &["selected", "over limit", "empty column"],
        controls: &[],
        expected: &[
            ("list-box", "Doing, 2 of 1, over the limit"),
            ("list-box-option", "Write the guide"),
        ],
        ..story("patterns.kanban.board", "KanbanBoard", "board", kanban)
    });
    all.push(Story {
        states: &["all in the line", "the rest in a menu", "on"],
        expected: &[("toolbar", "Tasks"), ("button", "More")],
        ..story(
            "patterns.folded-toolbar.line",
            "FoldedToolbar",
            "line",
            |kit| page(kit, story_toolbar(kit)),
        )
    });
    all.extend(inputs());
    all.extend(super::inputs::stories());
    all
}

fn versions() -> Vec<Story> {
    vec![
        Story {
            states: &["chosen", "changed", "only earlier", "only present", "same"],
            controls: &[],
            expected: &[
                ("list-box-option", "Today, 09:14, Present version, Ada"),
                ("list-item", "Room: 2.14, Only in this version"),
            ],
            ..story(
                "patterns.version-history.record",
                "VersionHistory",
                "record",
                |kit| page(kit, story_history(kit, false)),
            )
        },
        Story {
            states: &["chosen", "changed lines"],
            controls: &[],
            expected: &[("list", "Compared text")],
            ..story(
                "patterns.version-history.text",
                "VersionHistory",
                "text",
                |kit| page(kit, story_history(kit, true)),
            )
        },
    ]
}

/// The stories of the advanced inputs (`advanced-inputs`).
fn inputs() -> Vec<Story> {
    vec![
        Story {
            states: &["invalid", "required"],
            controls: &["Tab", "Enter", "Up", "Down"],
            expected: &[("group", "Price (required)")],
            ..story(
                "patterns.number-input.invalid",
                "NumberInput",
                "invalid",
                number_input,
            )
        },
        Story {
            states: &["there", "on its way", "failed"],
            controls: &["Tab", "Enter"],
            expected: &[("list", "Attachments"), ("list-item", "offer.pdf")],
            ..story(
                "patterns.attachment-strip.states",
                "AttachmentStrip",
                "states",
                attachments,
            )
        },
        Story {
            states: &["a refused duplicate"],
            controls: &["Tab", "Enter", "Backspace"],
            expected: &[("list", "Labels"), ("list-item", "urgent")],
            ..story(
                "patterns.tag-input.refused",
                "TagInput",
                "refused",
                tag_input,
            )
        },
        Story {
            states: &["marked", "chosen"],
            controls: &["Tab", "Up", "Down", "Space", "Enter"],
            expected: &[("list-box", "Available"), ("list-box", "Chosen")],
            ..story(
                "patterns.transfer-list.marked",
                "TransferList",
                "marked",
                transfer_list,
            )
        },
        Story {
            states: &["search", "chosen"],
            controls: &["Tab", "Up", "Down", "Right", "Left", "Space"],
            expected: &[("tree", "File"), ("tree-item", "lib.rs")],
            ..story(
                "patterns.tree-picker.search",
                "TreePicker",
                "search",
                tree_picker,
            )
        },
        Story {
            states: &["a refused file"],
            expected: &[("button", "Choose files…")],
            ..story(
                "patterns.file-drop.refused",
                "FileDrop",
                "refused",
                file_drop,
            )
        },
    ]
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
        Story {
            states: &["required fields missing after a submit"],
            expected: &[("form", "Form"), ("button", "Submit")],
            ..story("patterns.form.invalid", "Form", "invalid", form)
        },
        Story {
            states: &["changed", "mixed", "read-only"],
            expected: &[("group", "Properties"), ("button", "Reset Width")],
            ..story(
                "patterns.property-inspector.mixed",
                "PropertyInspector",
                "mixed",
                property_inspector,
            )
        },
        Story {
            states: &["chosen", "disabled", "shortcut"],
            controls: &[],
            expected: &[("list-box-option", "Save"), ("list-box-option", "Publish")],
            ..story(
                "patterns.command-palette.list",
                "CommandPalette",
                "list",
                command_palette,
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
        Story {
            states: &["one included", "one left out"],
            expected: &[
                ("status", "Actions to approve: 2"),
                ("check-box", "Action 2 of 2: Delete a file"),
                ("button", "Approve 1 of 2"),
                ("button", "Reject all"),
            ],
            ..story("patterns.approval.two", "ActionApproval", "two", approval)
        },
    ]
}

/// The stories of the accesses (`access-overview`).
fn access() -> Vec<Story> {
    vec![
        Story {
            states: &["active", "ending", "remembered", "missing"],
            expected: &[
                ("status", "Active accesses: 2"),
                ("list", "Accesses"),
                ("list-item", "Project files. Folder, active"),
                ("button", "End access: Project files, Folder"),
            ],
            ..story("patterns.access.list", "AccessList", "list", access_list)
        },
        Story {
            states: &["two active"],
            expected: &[
                (
                    "status",
                    "Active accesses: 2. Project files, Release helper",
                ),
                ("button", "Show accesses"),
            ],
            ..story(
                "patterns.access.summary",
                "AccessSummary",
                "summary",
                access_summary,
            )
        },
    ]
}

/// What a line unfolds, at rest.
fn unfolded(kit: &Kit) -> El {
    let details = col()
        .gap(measures(kit).space.related)
        .child(
            text("Ordered on 3 May")
                .readable(kit)
                .color(kit.c.text_base),
        )
        .child(Button::new("Show the order").disabled(true).build(kit));
    page(kit, col().child(Motion::of(kit).unfold(details, true)))
}

fn accesses() -> [Access; 4] {
    let access = |id: &str, kind: &str, name: &str, allows: &str, state| Access {
        id: Id::new(id),
        kind: kind.into(),
        name: name.into(),
        allows: allows.into(),
        state,
        detail: None,
    };
    [
        access(
            "files",
            "Folder",
            "Project files",
            "Read and change all files in it",
            AccessState::Active,
        ),
        access(
            "helper",
            "Agent",
            "Release helper",
            "Start builds",
            AccessState::Ending,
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

fn access_list(kit: &Kit) -> El {
    page(
        kit,
        AccessList::new("access", &accesses()).idle().build(kit),
    )
}

fn access_summary(kit: &Kit) -> El {
    page(
        kit,
        AccessSummary::new("summary", &accesses()).idle().build(kit),
    )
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

fn approval(kit: &Kit) -> El {
    page(kit, story_approval(kit))
}

fn permission(kit: &Kit) -> El {
    let notice = PermissionNotice::new("permission", "Delete", "Only owners may delete.");
    page(kit, notice.build(kit))
}

fn expired(kit: &Kit) -> El {
    page(kit, SessionExpired::new("session").idle().build(kit))
}

/// The content of the palette; the story has no host, so it shows the panel without the overlay.
fn command_palette(kit: &Kit) -> El {
    let messages = kit.ext::<Messages>();
    let field = TextInput::new(&TextEdit::new(""))
        .plain()
        .width(None)
        .leading_icon(kit.glyph.search)
        .placeholder(messages.command_search.clone())
        .label(messages.command_search.clone())
        .build(kit);
    let commands = [
        Command::new("save", "Save")
            .group("File")
            .shortcut(["Ctrl", "S"]),
        Command::new("publish", "Publish")
            .group("File")
            .disabled("Save the document first"),
        Command::new("theme", "Change theme").group("View"),
    ];
    let rows = commands
        .iter()
        .enumerate()
        .map(|(i, command)| command_row(kit, command, i == 0).key(command.id.as_str()));
    let list = col()
        .role("listbox")
        .label(messages.command_list.clone())
        .children(rows);
    page(kit, command_panel(kit, field, list))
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

fn form(kit: &Kit) -> El {
    page(kit, story_form(kit))
}

fn property_inspector(kit: &Kit) -> El {
    page(kit, story_inspector(kit))
}

fn kanban(kit: &Kit) -> El {
    let columns = vec![
        BoardColumn::new("todo", "To do"),
        BoardColumn::new("doing", "Doing").limit(1),
        BoardColumn::new("done", "Done"),
    ];
    let cards = vec![
        BoardCard::new("guide", "todo", "Write the guide")
            .assignee("Sam")
            .due("Friday")
            .labels(["docs"]),
        BoardCard::new(
            "search",
            "doing",
            "Search finds nothing after a change of the language",
        ),
        BoardCard::new("export", "doing", "Export as CSV").assignee("Alex"),
    ];
    // The identities are fixed and distinct, so the board is never refused.
    let board = Board::new(columns, cards).unwrap_or_default();
    page(kit, story_board(kit, &board))
}

fn number_input(kit: &Kit) -> El {
    page(kit, story_number(kit))
}

fn attachments(kit: &Kit) -> El {
    page(kit, story_attachments(kit))
}

fn tag_input(kit: &Kit) -> El {
    page(kit, story_tags(kit))
}

fn transfer_list(kit: &Kit) -> El {
    page(kit, story_transfer(kit))
}

fn tree_picker(kit: &Kit) -> El {
    page(kit, story_tree(kit))
}

fn file_drop(kit: &Kit) -> El {
    page(kit, story_files(kit))
}
