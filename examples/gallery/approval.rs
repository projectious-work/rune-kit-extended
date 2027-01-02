//! The page `approvals`: the made-up proposals of an agent, checked and then approved or rejected.
//! The gallery is the host. It runs nothing: it only says what it would run.

use rune::{El, col};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionSpec, ActionValue, CheckedAction,
    ProposedAction, ProposedValue, revealed,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::patterns::{ActionApproval, ActionDecision, ApprovalState};

use super::patterns::{button, note, section, words};
use super::{Gallery, layout, space};

const WIDTH: f32 = 520.0;
/// The proposals that the user can choose: the key and the name.
const PROPOSALS: [(&str, &str); 4] = [
    ("three", "Three actions"),
    ("hidden", "Hidden sign"),
    ("unknown", "Unknown action"),
    ("large", "Too many"),
];

/// The state of the page.
pub struct Approval {
    catalog: Option<ActionCatalog>,
    state: ApprovalState,
    chosen: usize,
    said: String,
}

fn catalog() -> Result<ActionCatalog, ModelError> {
    let words =
        |id: &str, label: &str, max| ActionField::new(id, label, ActionFieldKind::Text { max });
    ActionCatalog::new(vec![
        ActionSpec::new("move_file", "Move a file")
            .field(words("from", "From", 200))
            .field(words("to", "To", 200))
            .field(ActionField::new("replace", "Replace", ActionFieldKind::Flag).optional()),
        ActionSpec::new("send_mail", "Send an email")
            .field(words("to", "To", 100))
            .field(words("subject", "Subject", 100))
            .field(words("text", "Text", 2_000)),
        ActionSpec::new("delete_file", "Delete a file")
            .warning("The file cannot be brought back.")
            .field(words("file", "File", 200)),
    ])
}

fn text(value: &str) -> ProposedValue {
    ProposedValue::Text(value.into())
}

/// What the agent proposes, as its protocol would deliver it.
fn proposal(id: &str) -> Vec<ProposedAction> {
    let delete =
        |id: &str, file: &str| ProposedAction::new(id, "delete_file").argument("file", text(file));
    match id {
        "hidden" => vec![delete("delete", "invoice\u{202e}fdp.exe")],
        "unknown" => vec![
            delete("delete", "notes/old-plan.md"),
            ProposedAction::new("format", "format_disk"),
        ],
        "large" => (0..30)
            .map(|i| delete(&format!("delete-{i}"), "notes/old-plan.md"))
            .collect(),
        _ => vec![
            ProposedAction::new("move", "move_file")
                .argument("from", text("notes/draft.md"))
                .argument("to", text("archive/2026/draft.md")),
            ProposedAction::new("mail", "send_mail")
                .argument("to", text("ada.park@example.org"))
                .argument("subject", text("The plan for week 52"))
                .argument(
                    "text",
                    text("Hello Ada,\n\nthe plan is in the archive now. The old one is deleted."),
                ),
            delete("delete", "notes/old-plan.md"),
        ],
    }
}

/// What a host would run, with the values of the decision.
fn run(action: &CheckedAction) -> String {
    let values = action.fields().iter().filter_map(|field| {
        let value = match field.value()? {
            ActionValue::Text(text) => revealed(text).into_owned(),
            ActionValue::Whole(number) => number.to_string(),
            ActionValue::Flag(set) => set.to_string(),
            ActionValue::Choice(option) => option.id.to_string(),
            _ => "a value of a kind not known here".to_owned(),
        };
        // One line for each action.
        Some(format!("{}: {}", field.id(), value.replace('\n', " ")))
    });
    let values: Vec<_> = values.collect();
    format!("{} ({})", action.kind(), values.join(", "))
}

impl Approval {
    pub fn new() -> Approval {
        let mut approval = Approval {
            catalog: catalog().ok(),
            state: ApprovalState::new("approval"),
            chosen: 0,
            said: String::new(),
        };
        approval.propose(0);
        approval
    }

    /// Checks a proposal. A refusal goes back to the agent; the page shows it as such.
    fn propose(&mut self, at: usize) {
        let (Some(&(id, _)), Some(catalog)) = (PROPOSALS.get(at), &self.catalog) else {
            return;
        };
        self.chosen = at;
        self.state.withdraw();
        self.said = match catalog.check(&proposal(id)) {
            Ok(list) => {
                let _ = self.state.open(list);
                "Waiting for your decision".into()
            }
            Err(refusal) => format!("Not shown to the user. Told to the agent: {refusal}"),
        };
    }

    fn decided(&mut self, decision: &ActionDecision) {
        self.said = if decision.approved.is_empty() {
            "Rejected: nothing would run".into()
        } else {
            let lines: Vec<_> = decision.approved.iter().map(run).collect();
            format!("The host would run:\n{}", lines.join("\n"))
        };
    }
}

/// The example `proposal`.
pub(super) fn view(state: &Gallery, k: &Kit) -> El {
    let approval = &state.patterns.approval;
    let titles = PROPOSALS.map(|p| p.1);
    let control = SegmentedControl::new(&titles, Some(approval.chosen))
        .label("Proposal of the agent")
        .key("approval/proposals");
    let mut control = layout::choice(k, control, WIDTH);
    for (i, (id, _)) in PROPOSALS.iter().enumerate() {
        control = control.segment_key(i, format!("approval/proposal/{id}"));
    }
    let control = control.on_pick(|s: &mut Gallery, i, _| s.patterns.approval.propose(i));
    let intro = words(k, "Made-up proposals. The gallery runs none of them.");
    let mut children = vec![section(k, vec![intro, control.build(k)])];
    if approval.state.waiting().is_some() {
        let list = ActionApproval::new(&approval.state).on_decide(
            |s: &mut Gallery| &mut s.patterns.approval.state,
            |s, decision, _| s.patterns.approval.decided(&decision),
        );
        children.push(list.build(k));
    }
    children.push(note(k, "approval/said", &approval.said));
    if approval.state.waiting().is_none() {
        children.push(button(k, "approval/again", "Propose again", |s| {
            let at = s.patterns.approval.chosen;
            s.patterns.approval.propose(at);
        }));
    }
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .items_start()
        .children(children)
}
