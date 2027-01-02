//! The examples of the page `forms` for single inputs: a number with German or English
//! separators, tags, two lists, a tree that loads and a place for files (`advanced-inputs@v1`).
//! The gallery is the host: it keeps the values, answers the tree when a button is pressed and
//! only lists the names of files.

use rune::{El, Tx, col, row};
use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::form::{
    FileRules, Number, NumberFormat, NumberRules, TransferItem, TransferState, TreeEvent, TreeNode,
    TreeOutput, TreeState, format_number,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::messages::Locale;
use rune_kit_extended::view::patterns::{
    FileDrop, FileDropEvent, FileDropState, NumberDraft, NumberEvent, NumberInput, TagDraft,
    TagEvent, TagInput, TransferEdits, TransferList, TreeEdits, TreePicker,
};

use super::patterns::{button, buttons, note, section, words};
use super::{Gallery, space};

const WIDTH: f32 = 420.0;
/// Endings and the most files and bytes of the place for files.
const ENDINGS: [&str; 3] = ["csv", "txt", "pdf"];
const MOST_FILES: usize = 4;
const MOST_BYTES: u64 = 1_000_000;

struct Price {
    /// Whether numbers are written as in German.
    german: bool,
    draft: NumberDraft,
    value: Option<Number>,
    said: String,
}

struct Recipients {
    tags: Vec<String>,
    draft: TagDraft,
    suggestions: Vec<String>,
    said: String,
}

struct Team {
    state: Option<TransferState>,
    edits: TransferEdits,
    said: String,
}

struct Folders {
    state: TreeState,
    edits: TreeEdits,
    /// What the tree asked for and the host has not delivered.
    asked: Vec<(RequestId, Option<Id>)>,
    said: String,
}

struct Files {
    drop: FileDropState,
    names: Vec<String>,
    said: String,
}

/// The state of the examples.
pub struct Inputs {
    price: Price,
    recipients: Recipients,
    team: Team,
    folders: Folders,
    files: Files,
}

fn format(german: bool) -> NumberFormat {
    let (decimal, group) = if german { (',', '.') } else { ('.', ',') };
    NumberFormat {
        decimal,
        group: Some(group),
    }
}

fn team() -> Option<TransferState> {
    let people = [
        "Ada Park",
        "Ben Ortiz",
        "Chi Nwosu",
        "Dana Roth",
        "Eli Sato",
    ];
    let items = people.map(|name| TransferItem::new(name, name));
    TransferState::new(items.into())
        .ok()?
        .with_chosen(&[Id::new("Dana Roth")])
        .ok()
}

/// The folders at the top; their contents arrive when the host delivers them.
fn folders() -> TreeState {
    let mut tree = TreeState::new(false);
    // The identities are unique; an error would be one of this file.
    let _ = tree.set_roots(vec![
        TreeNode::branch("plans", "Plans"),
        TreeNode::branch("reports", "Reports"),
        TreeNode::leaf("readme", "Read me"),
    ]);
    tree
}

fn contents(parent: Option<&Id>) -> Vec<TreeNode> {
    match parent.map(Id::as_str) {
        Some("plans") => vec![
            TreeNode::leaf("roadmap", "Roadmap"),
            TreeNode::branch("sprints", "Sprints"),
        ],
        Some("sprints") => vec![
            TreeNode::leaf("sprint-11", "Sprint 11"),
            TreeNode::leaf("sprint-12", "Sprint 12"),
        ],
        Some("reports") => vec![
            TreeNode::leaf("january", "January"),
            TreeNode::leaf("february", "February"),
        ],
        _ => Vec::new(),
    }
}

impl Inputs {
    pub fn new() -> Inputs {
        let value = Number::parse("1234.50");
        let draft = value.map(|v| NumberDraft::new(format_number(v, &format(true))));
        Inputs {
            price: Price {
                german: true,
                draft: draft.unwrap_or_default(),
                value,
                said: "Arrow keys step by 1, PageUp and PageDown by 10.".into(),
            },
            recipients: Recipients {
                tags: vec!["Ada Park".into()],
                draft: TagDraft::default(),
                suggestions: ["Ben Ortiz", "Chi Nwosu", "Dana Roth", "Eli Sato"]
                    .map(Into::into)
                    .into(),
                said: "Enter or a comma adds a name; a pasted list adds several.".into(),
            },
            team: Team {
                state: team(),
                edits: TransferEdits::default(),
                said: "Space marks, Enter moves.".into(),
            },
            folders: Folders {
                state: folders(),
                edits: TreeEdits::default(),
                asked: Vec::new(),
                said: "A folder loads when it is first opened.".into(),
            },
            files: Files {
                drop: FileDropState::default(),
                names: Vec::new(),
                said: "Only the names are listed; nothing is read or sent.".into(),
            },
        }
    }

    fn set_german(&mut self, german: bool) {
        self.price.german = german;
        // The same value, written the other way.
        if let Some(value) = self.price.value {
            self.price.draft = NumberDraft::new(format_number(value, &format(german)));
        }
    }

    fn number(&mut self, event: NumberEvent) {
        let NumberEvent::Committed(reading) = event else {
            return;
        };
        match reading.value {
            Ok(value) => {
                self.price.value = value;
                self.price.said = value.map_or_else(
                    || "Value reported: none".into(),
                    |v| format!("Value reported: {v}"),
                );
            }
            Err(_) => self.price.said = "No value reported".into(),
        }
    }

    fn tag(&mut self, event: TagEvent) {
        let recipients = &mut self.recipients;
        recipients.said = match event {
            TagEvent::Added { tags, .. } => {
                let said = format!("Added: {}", tags.join(", "));
                recipients.tags.extend(tags);
                said
            }
            TagEvent::Removed { index, .. } if index < recipients.tags.len() => {
                format!("Removed: {}", recipients.tags.remove(index))
            }
            _ => return,
        };
    }

    fn tree(&mut self, event: &TreeEvent) {
        let folders = &mut self.folders;
        for output in folders.state.apply(event) {
            match output {
                TreeOutput::NeedChildren { request_id, parent } => {
                    folders.asked.push((request_id, parent));
                    folders.said = "Waiting for the host to deliver the folder".into();
                }
                TreeOutput::Selected(ids) => {
                    let names: Vec<String> = ids.iter().map(Id::to_string).collect();
                    folders.said = format!("Chosen: {}", names.join(", "));
                }
                _ => {}
            }
        }
    }

    /// Delivers the oldest folder that the tree waits for, or says that it failed.
    fn deliver(&mut self, fail: bool) {
        let folders = &mut self.folders;
        if folders.asked.is_empty() {
            return;
        }
        let (request, parent) = folders.asked.remove(0);
        let answer = if fail {
            Err("The server did not answer".to_owned())
        } else {
            Ok(contents(parent.as_ref()))
        };
        folders.said = match folders.state.answer(request, answer) {
            Ok(_) if fail => "The folder could not be loaded".into(),
            Ok(_) => "Folder delivered".into(),
            Err(error) => error.to_string(),
        };
    }

    fn file(&mut self, event: FileDropEvent) {
        let FileDropEvent::Files { accepted, refused } = event else {
            return;
        };
        let names = accepted.iter().map(|file| file.name().to_string());
        self.files.names.extend(names);
        self.files.said = format!("Added: {}, refused: {}", accepted.len(), refused.len());
    }
}

fn rules() -> FileRules {
    FileRules {
        extensions: ENDINGS.map(Into::into).into(),
        max_files: Some(MOST_FILES),
        max_size: Some(MOST_BYTES),
    }
}

/// An input in the width of a form.
fn narrow(input: El) -> El {
    col().w_full().max_w(WIDTH).child(input)
}

/// The example `number`.
pub(super) fn number(state: &Gallery, k: &Kit) -> El {
    let price = &state.inputs.price;
    let style = format(price.german);
    let kit = k
        .clone()
        .with_ext(Locale::default().decimal(style.decimal).group(style.group));
    let titles = ["German 1.234,50", "English 1,234.50"];
    let mut control = SegmentedControl::new(&titles, Some(usize::from(!price.german)))
        .label("Separators")
        .key("inputs/separators")
        .fit();
    for (i, id) in ["german", "english"].iter().enumerate() {
        control = control.segment_key(i, format!("inputs/{id}"));
    }
    let control = control
        .on_pick(|s: &mut Gallery, i, _| s.inputs.set_german(i == 0))
        .build(k);
    let control = row().max_w_full().child(control);
    let rules = NumberRules {
        min: Some(Number::ZERO),
        max: Some(Number::whole(100_000)),
        places: Some(2),
        ..NumberRules::default()
    };
    let input = NumberInput::new("inputs/price", "Price", &price.draft, rules)
        .hint("From 0 to 100,000, with up to two places.")
        .on_event(
            |s: &mut Gallery| &mut s.inputs.price.draft,
            |s, event, _| s.inputs.number(event),
        )
        .build(&kit);
    section(
        k,
        vec![
            control,
            narrow(input),
            note(k, "inputs/price-said", &price.said),
        ],
    )
}

/// The example `tags`.
pub(super) fn tags(state: &Gallery, k: &Kit) -> El {
    let own = &state.inputs.recipients;
    let input = TagInput::new("inputs/tags", "Recipients", &own.tags, &own.draft)
        .suggestions(&own.suggestions)
        .on_event(
            |s: &mut Gallery| &mut s.inputs.recipients.draft,
            |s, event, _| s.inputs.tag(event),
        )
        .build(k);
    section(
        k,
        vec![narrow(input), note(k, "inputs/tags-said", &own.said)],
    )
}

fn team_state(s: &Gallery) -> &TransferState {
    let team = s.inputs.team.state.as_ref();
    team.unwrap_or_else(|| unreachable!())
}

/// The example `transfer`.
pub(super) fn transfer(state: &Gallery, k: &Kit) -> El {
    let team = &state.inputs.team;
    if team.state.is_none() {
        return col();
    }
    let list = TransferList::new(
        "inputs/team",
        "Team of the release",
        team_state,
        |s: &Gallery| &s.inputs.team.edits,
        |s: &mut Gallery| &mut s.inputs.team.edits,
    )
    .on_event(|s: &mut Gallery, event, _: &mut Tx| {
        let team = &mut s.inputs.team;
        if let Some(state) = &mut team.state
            && state.apply(&event)
        {
            team.said = format!("In the team: {}", state.chosen().len());
        }
    })
    .build(state, k);
    section(
        k,
        vec![
            row().self_stretch().child(list),
            note(k, "inputs/team-said", &team.said),
        ],
    )
}

/// The example `tree`.
pub(super) fn tree(state: &Gallery, k: &Kit) -> El {
    let folders = &state.inputs.folders;
    let picker = TreePicker::new(
        "inputs/tree",
        "Folder",
        |s: &Gallery| &s.inputs.folders.state,
        |s: &Gallery| &s.inputs.folders.edits,
        |s: &mut Gallery| &mut s.inputs.folders.edits,
    )
    .on_event(|s: &mut Gallery, event, _| s.inputs.tree(&event))
    .build(state, k);
    let mut children = vec![narrow(picker)];
    if !folders.asked.is_empty() {
        children.push(buttons(
            k,
            [
                button(k, "inputs/tree/deliver", "Host: load folder", |s| {
                    s.inputs.deliver(false);
                }),
                button(k, "inputs/tree/fail", "Host: fail", |s| {
                    s.inputs.deliver(true);
                }),
            ],
        ));
    }
    children.push(note(k, "inputs/tree-said", &folders.said));
    section(k, children)
}

/// Opens the file dialog and offers what was chosen to the same rules as a drop.
fn browse(s: &mut Gallery, event: FileDropEvent, tx: &mut Tx) {
    if !matches!(event, FileDropEvent::Browse) {
        s.inputs.file(event);
        return;
    }
    let options = FileDrop::dialog_options(&rules(), "Choose files");
    tx.pick_files(options, |s: &mut Gallery, chosen, _| {
        let files = &mut s.inputs.files;
        match chosen {
            Ok(Some(chosen)) => {
                let held = files.names.len();
                match files.drop.offer(&rules(), held, &chosen) {
                    Some(event) => s.inputs.file(event),
                    None => files.said = "No file was accepted".into(),
                }
            }
            Ok(None) => {}
            Err(_) => files.said = "No file dialog here; drop files instead".into(),
        }
    });
}

/// The example `files`.
pub(super) fn files(state: &Gallery, k: &Kit) -> El {
    let own = &state.inputs.files;
    let rules = rules();
    let place = FileDrop::new("inputs/files", "Attachments", &own.drop, &rules)
        .held(own.names.len())
        .on_event(|s: &mut Gallery| &mut s.inputs.files.drop, browse)
        .build(k);
    let mut children = vec![
        words(k, "Up to 4 files of at most 1 MB: csv, txt or pdf."),
        narrow(place),
    ];
    let names = own.names.iter().enumerate().map(|(i, name)| {
        words(k, name.clone())
            .color(k.c.text_base)
            .key(format!("inputs/file/{i}"))
    });
    children.push(
        col()
            .self_stretch()
            .gap(space::of(k).control)
            .children(names),
    );
    if !own.names.is_empty() {
        children.push(button(k, "inputs/files-clear", "Clear list", |s| {
            s.inputs.files.names.clear();
            s.inputs.files.said = "List cleared".into();
        }));
    }
    children.push(note(k, "inputs/files-said", &own.said));
    section(k, children)
}
