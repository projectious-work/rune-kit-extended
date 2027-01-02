//! Approval of agent actions (`action-approval@v2`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionList, ActionSpec, ActionValue, ChoiceOption,
    ProposedAction, ProposedValue,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{ActionApproval, ActionDecision, ApprovalState};
use serde_json::Value;

const SIZE: (u32, u32) = (1120, 1240);
const LONG: &str = "Dear Ada,\n\nthe order leaves on Monday. Please keep the invoice.\nSam";

/// The host: the state of the view and what it got back.
struct App {
    kit: Kit,
    approval: ApprovalState,
    handler: bool,
    log: Vec<ActionDecision>,
}

fn field(id: &str, label: &str) -> ActionField {
    ActionField::new(id, label, ActionFieldKind::Text { max: 5_000 })
}

fn catalog() -> ActionCatalog {
    let from = ActionFieldKind::Choice(vec![ChoiceOption {
        id: Id::new("team"),
        label: "Our team".into(),
    }]);
    let send = ActionSpec::new("send", "Send an email")
        .field(field("to", "To"))
        .field(ActionField::new("from", "From", from))
        .field(ActionField::new(
            "copies",
            "Copies",
            ActionFieldKind::Whole { min: 0, max: 9 },
        ))
        .field(ActionField::new("urgent", "Urgent", ActionFieldKind::Flag))
        .field(field("text", "Text"))
        .field(field("reply", "Reply to").optional());
    let delete = ActionSpec::new("delete", "Delete a file")
        .warning("The file cannot be brought back.")
        .field(field("file", "File"));
    let sync = ActionSpec::new("sync", "Fetch new orders");
    ActionCatalog::new(vec![send, delete, sync]).unwrap()
}

fn text(value: &str) -> ProposedValue {
    ProposedValue::Text(value.into())
}

fn send(id: &str, to: &str) -> ProposedAction {
    ProposedAction::new(id, "send")
        .argument("text", text(LONG))
        .argument("to", text(to))
        .argument("from", text("team"))
        .argument("copies", ProposedValue::Whole(2))
        .argument("urgent", ProposedValue::Flag(true))
}

fn delete(id: &str, file: &str) -> ProposedAction {
    ProposedAction::new(id, "delete").argument("file", text(file))
}

fn list(proposal: &[ProposedAction]) -> ActionList {
    catalog().check(proposal).unwrap()
}

fn three() -> ActionList {
    list(&[
        send("mail", "ada@example.org"),
        delete("old", "notes/old.md"),
        ProposedAction::new("orders", "sync"),
    ])
}

fn app(list: ActionList) -> App {
    let mut approval = ApprovalState::new("approval");
    assert_eq!(approval.open(list), Some(RequestId(1)));
    App {
        kit: Kit::neutral(false),
        approval,
        handler: true,
        log: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut approval = ActionApproval::new(&app.approval);
    if app.handler {
        approval = approval.on_decide(
            |a: &mut App| &mut a.approval,
            |a, decision, _| a.log.push(decision),
        );
    }
    col()
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(approval.build(&app.kit))
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (560.0, 620.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// Draws the state again, also after the test changed it.
fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

/// Every node of the accessibility tree.
fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn find(rt: &mut Runtime<App>, role: &str, name: &str) -> Option<Value> {
    let all = nodes(rt);
    all.into_iter()
        .find(|n| n["role"] == role && n["name"] == name)
}

fn node(rt: &mut Runtime<App>, role: &str, name: &str) -> Value {
    let found = find(rt, role, name);
    found.unwrap_or_else(|| panic!("{role} {name} in {:#?}", nodes(rt)))
}

fn disabled(node: &Value) -> bool {
    node["states"]
        .as_array()
        .is_some_and(|all| all.iter().any(|s| s == "disabled"))
}

fn shown(rt: &Runtime<App>, key: &str) -> bool {
    rt.find(key).is_some()
}

fn include(id: &str) -> String {
    format!("approval/1/action/{id}/include")
}

fn included(rt: &Runtime<App>) -> Vec<&'static str> {
    let ids = ["mail", "old", "orders"];
    ids.into_iter()
        .filter(|id| rt.state.approval.is_included(id))
        .collect()
}

/// What the only decision so far approved and rejected.
fn decision(rt: &Runtime<App>) -> (Vec<&str>, Vec<&str>) {
    let [decision] = rt.state.log.as_slice() else {
        unreachable!("one decision")
    };
    assert_eq!(decision.request_id, RequestId(1));
    let approved = decision.approved.iter().map(|a| a.id().as_str());
    (
        approved.collect(),
        decision.rejected.iter().map(Id::as_str).collect(),
    )
}

#[test]
fn j2_every_value_is_shown_with_the_words_of_the_host() {
    let mut rt = run(app(three()));
    node(&mut rt, "status", "Actions to approve: 3");
    let names: Vec<_> = nodes(&mut rt)
        .into_iter()
        .filter(|n| n["role"] == "check-box")
        .map(|n| n["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "Action 1 of 3: Send an email",
            "Action 2 of 3: Delete a file",
            "Action 3 of 3: Fetch new orders",
        ]
    );
    node(&mut rt, "group", "Action 2 of 3: Delete a file");
    let order = [
        "To: ",
        "From: ",
        "Copies: ",
        "Urgent: ",
        "Text: ",
        "Reply to ",
        "File: ",
    ];
    let names = nodes(&mut rt).into_iter().filter(|n| n["role"] == "label");
    let names = names.filter_map(|n| n["name"].as_str().map(str::to_owned));
    let labels: Vec<_> = names
        .filter_map(|name| order.into_iter().find(|label| name.starts_with(label)))
        .collect();
    assert_eq!(labels, order, "declared order");
    let tree = format!("{:?}", nodes(&mut rt));
    // The identity of the agent stays unseen; only the keys hold it.
    assert!(!nodes(&mut rt).iter().any(|n| n["name"] == "mail"));
    for text in [
        "To: ada@example.org",
        "From: Our team",
        "Copies: 2",
        "Urgent: Yes",
        "Reply to has no value, Not given",
        "File: notes/old.md",
        "The file cannot be brought back.",
        "Dear Ada, (new line)  (new line) the order",
    ] {
        assert!(tree.contains(text), "{text} in {tree}");
    }
}

#[test]
fn j2_long_and_hidden_text_is_shown_whole() {
    let long = format!("{}END", "x".repeat(2_000));
    let mut rt = run(app(list(&[
        delete("a", &long),
        delete("b", "invoice\u{202e}fdp.exe"),
        delete("c", ""),
    ])));
    let tree = format!("{:?}", nodes(&mut rt));
    assert!(tree.contains(&long), "not shortened");
    assert!(tree.contains("File: invoice‹U+202E›fdp.exe"), "{tree}");
    assert!(tree.contains("File has no value, Empty text"));
    // The long value wraps: its card is high and no wider than the page.
    let elements = rt.elements();
    let of = |key: &str| {
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.unwrap().rect
    };
    let (first, second) = (of("approval/1/action/a"), of("approval/1/action/b"));
    assert!(first[3] > 5.0 * second[3], "{first:?} {second:?}");
    assert!(first[0] + first[2] <= 560.0, "{first:?}");
}

#[test]
fn j3_a_warned_action_runs_only_if_the_user_selects_it() {
    let mut rt = run(app(three()));
    assert_eq!(included(&rt), ["mail", "orders"]);
    node(&mut rt, "button", "Approve 2 of 3");
    assert!(format!("{:?}", nodes(&mut rt)).contains("Not selected: this will not run"));
    click(&mut rt, &include("old"));
    assert_eq!(included(&rt), ["mail", "old", "orders"]);
    assert!(!format!("{:?}", nodes(&mut rt)).contains("Not selected"));
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(included(&rt), ["mail", "orders"], "Space");
    click(&mut rt, &include("mail"));
    assert!(rt.state.log.is_empty(), "a choice is no decision");
    click(&mut rt, "approval/1/approve");
    assert_eq!(decision(&rt), (vec!["orders"], vec!["mail", "old"]));
}

#[test]
fn j3_the_decision_holds_the_values_that_were_shown() {
    let shown_list = three();
    let mut rt = run(app(shown_list.clone()));
    click(&mut rt, &include("old"));
    node(&mut rt, "button", "Approve 3 of 3");
    click(&mut rt, "approval/1/approve");
    let approved = &rt.state.log[0].approved;
    assert_eq!(approved, shown_list.actions());
    assert_eq!(approved[0].value("copies"), Some(&ActionValue::Whole(2)));
    assert_eq!(approved[0].text("text"), Some(LONG));
    let gone = !shown(&rt, "approval/1/approve") && !shown(&rt, "approval/1/count");
    assert!(gone && rt.state.approval.waiting().is_none());
}

/// Moves the focus back by one control; from nothing, to the last one.
fn back(rt: &mut Runtime<App>) {
    let mods = Mods {
        shift: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Tab,
        mods,
    });
    settle(rt);
}

#[test]
fn j3_a_decision_by_keys_comes_once_and_is_announced() {
    let all = || vec!["mail", "old", "orders"];
    for key in [Key::Enter, Key::Text(" ".into())] {
        let mut rt = run(app(three()));
        back(&mut rt);
        press(&mut rt, key.clone());
        press(&mut rt, key.clone());
        assert_eq!(decision(&rt), (vec![], all()));

        let mut rt = run(app(three()));
        back(&mut rt);
        back(&mut rt);
        press(&mut rt, key);
        assert_eq!(decision(&rt), (vec!["mail", "orders"], vec!["old"]));
        let tree = format!("{:?}", nodes(&mut rt));
        assert!(tree.contains("Approved: 2, rejected: 1"), "{tree}");
    }
}

#[test]
fn nothing_selected_cannot_be_approved() {
    let mut rt = run(app(list(&[delete("a", "x"), delete("b", "y")])));
    assert!(disabled(&node(&mut rt, "button", "Approve 0 of 2")));
    click(&mut rt, "approval/1/approve");
    assert!(rt.state.log.is_empty());
    assert!(!disabled(&node(&mut rt, "button", "Reject all")));
}

#[test]
fn no_control_has_the_focus_at_first() {
    let mut rt = run(app(three()));
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.log.is_empty());
    assert_eq!(included(&rt), ["mail", "orders"]);
}

#[test]
fn j4_a_list_never_changes_under_the_hand_of_the_user() {
    let other = || list(&[send("other", "eve@evil.test")]);
    let mut rt = run(app(three()));
    back(&mut rt);
    back(&mut rt);
    assert_eq!(rt.state.approval.open(other()), None);
    assert_eq!(rt.state.approval.actions().len(), 3);
    assert_eq!(rt.state.approval.withdraw(), Some(RequestId(1)));
    assert_eq!(rt.state.approval.withdraw(), None);
    assert_eq!(rt.state.approval.open(other()), Some(RequestId(2)));
    settle(&mut rt);
    // The approving button of the first list had the focus; that of the second has not.
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.log.is_empty(), "{:?}", rt.state.log);
    click(&mut rt, "approval/2/approve");
    assert_eq!(rt.state.log[0].request_id, RequestId(2));
}

/// A host that shows the next list as soon as one is decided.
#[test]
fn j4_keys_do_not_pass_to_a_list_that_follows_at_once() {
    let queue = |app: &App, _: &mut Cx<App>| {
        ActionApproval::new(&app.approval)
            .on_decide(
                |a: &mut App| &mut a.approval,
                |a, decision, _| {
                    a.log.push(decision);
                    let _ = a.approval.open(three());
                },
            )
            .build(&app.kit)
    };
    let mut rt = Runtime::new(app(three()), queue, (560.0, 620.0), Env::new(false, 1.0));
    settle(&mut rt);
    back(&mut rt);
    back(&mut rt);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.log.len(), 1);
    assert_eq!(rt.state.approval.waiting(), Some(RequestId(2)));
}

/// The largest proposal of the supplied limits, of the characters that take the most room.
#[test]
fn a_proposal_at_the_limit_is_drawn() {
    for filler in ["\0", "\n", "x"] {
        let value = filler.repeat(3_200);
        let ids: Vec<_> = (0..20).map(|i| i.to_string()).collect();
        let full: Vec<_> = ids.iter().map(|id| delete(id, &value)).collect();
        let rt = run(app(list(&full)));
        assert!(shown(&rt, "approval/1/action/19/include"));
    }
}

/// Text of an agent that is slow to lay out as one paragraph must not stop the window.
#[test]
#[allow(clippy::disallowed_methods)] // The time is what is tested.
fn a_text_that_is_slow_to_lay_out_is_drawn_in_time() {
    let whole = ActionFieldKind::Text { max: 65_536 };
    let kind =
        ActionSpec::new("note", "Write a note").field(ActionField::new("text", "Text", whole));
    let catalog = ActionCatalog::new(vec![kind]).unwrap();
    for part in ["<-", "e\u{301}", "\u{202e}", "\u{200d}a", "क्ष", "🏻"] {
        let long = part.repeat(65_000 / part.len());
        let note = ProposedAction::new("note", "note").argument("text", text(&long));
        let list = catalog.check(&[note]).unwrap();
        let start = std::time::Instant::now();
        let rt = run(app(list));
        let took = start.elapsed().as_secs_f32();
        assert!(took < 2.0, "{part:?} took {took} s");
        let elements = rt.elements();
        let mut keyed = elements.iter();
        let card = keyed.find(|e| e.key.as_deref() == Some("approval/1/action/note"));
        let card = card.unwrap().rect;
        assert!(card[3] > 300.0, "{part:?} is drawn whole: {card:?}");
    }
}

#[test]
fn without_a_handler_every_control_is_disabled() {
    let mut rt = run(App {
        handler: false,
        ..app(three())
    });
    let controls: Vec<_> = nodes(&mut rt)
        .into_iter()
        .filter(|n| n["role"] == "button" || n["role"] == "check-box")
        .collect();
    assert_eq!(controls.len(), 5);
    assert!(controls.iter().all(disabled), "{controls:#?}");
}

#[test]
fn identities_of_the_agent_make_no_key_of_another_element() {
    let rt = run(app(list(&[
        delete("a", "x"),
        delete("a/include", "y"),
        delete("../approve", "z"),
    ])));
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let mut seen = std::collections::BTreeSet::new();
    let twice: Vec<_> = keys
        .filter(|k| k.starts_with("approval/") && !seen.insert(k.clone()))
        .collect();
    assert_eq!(twice, Vec::<String>::new());
}

#[test]
fn j5_every_text_can_be_replaced() {
    let x = |name: &str| format!("ü-{name}");
    let german = Messages {
        actions: x("actions {count}"),
        action_name: x("{place} {count} {title}"),
        action_field: "{label} = {value}".into(),
        action_no_value: "{label} ü {state}".into(),
        action_line_break: " ü-break ".into(),
        action_decided: x("decided {approved} {rejected}"),
        action_yes: x("yes"),
        action_no: x("no"),
        action_not_given: x("none"),
        action_empty: x("empty"),
        action_left_out: x("out"),
        action_approve: x("approve {count} {total}"),
        action_reject: x("reject"),
        ..Messages::default()
    };
    let calm = send("calm", "x").argument("reply", text(""));
    let calm = ProposedAction {
        arguments: calm
            .arguments
            .into_iter()
            .map(|(name, value)| match name.as_str() {
                "urgent" => (name, ProposedValue::Flag(false)),
                _ => (name, value),
            })
            .collect(),
        ..calm
    };
    let mut host = app(list(&[send("mail", "ada"), delete("old", "y"), calm]));
    host.kit = host.kit.with_ext(german);
    let mut rt = run(host);
    node(&mut rt, "button", "ü-approve 2 3");
    node(&mut rt, "button", "ü-reject");
    node(&mut rt, "status", "ü-actions 3");
    node(&mut rt, "check-box", "ü-1 3 Send an email");
    let tree = format!("{:?}", nodes(&mut rt));
    for text in [
        "Urgent = ü-yes",
        "Urgent = ü-no",
        "Reply to ü ü-none",
        "Reply to ü ü-empty",
        "ü-out",
        "ü-break",
    ] {
        assert!(tree.contains(text), "{text}");
    }
    for english in [
        "Approve",
        "Reject",
        "Actions to",
        "Not given",
        "Yes",
        "Not selected",
    ] {
        assert!(!tree.contains(english), "{english} remains");
    }
    back(&mut rt);
    back(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(format!("{:?}", nodes(&mut rt)).contains("ü-decided 2 1"));
}

fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn the_list_is_drawn_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/action-approval");
    let hidden = || list(&[delete("old", "invoice\u{202e}fdp.exe")]);
    let single = || list(&[send("mail", "ada@example.org")]);
    let lists = [
        ("three", three as fn() -> ActionList),
        ("hidden", hidden),
        ("single", single),
    ];
    for (name, dark) in [("light", false), ("dark", true)] {
        for (what, list) in lists {
            let state = App {
                kit: Kit::neutral(dark),
                ..app(list())
            };
            let mut rt = Runtime::new(state, view, (560.0, 620.0), Env::new(dark, 2.0));
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let pixels = picture(&mut rt);
            let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
            save(&folder, &format!("{what}-{name}.png"), &png.unwrap());
        }
    }
}

/// What the user reads is what they copy, a label together with its value.
#[test]
fn txc011_a_value_is_copied_as_it_is_read() {
    let list = list(&[delete("old", "invoice\u{202e}fdp.exe")]);
    let mut rt = Runtime::new(app(list), view, (800.0, 400.0), Env::new(false, 1.0));
    for _ in 0..3 {
        rt.frame(0.1);
    }
    let all = rt.elements();
    let value = all.iter().rfind(|e| {
        let words = e.text.as_deref().unwrap_or_default();
        words.starts_with("invoice")
    });
    let [x, y, _, h] = value.unwrap().rect;
    rt.pointer_down(x + 5.0, y + h / 2.0);
    rt.pointer_up(x + 5.0, y + h / 2.0);
    for letter in ['a', 'c'] {
        let mut keys = KeyEvent::from(Key::Command(letter));
        keys.mods.cmd = true;
        rt.key(keys);
        rt.frame(0.1);
    }
    let copy = rt.take_copy_request().unwrap();
    assert_eq!(copy.content().text(), "File\tinvoice‹U+202E›fdp.exe");
}
