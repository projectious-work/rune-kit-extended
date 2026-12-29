//! Advanced inputs (`advanced-inputs@v1`, draft), without a window. Each input stands in a page
//! beside other elements, as in an application.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::{Path, PathBuf};

use rune_kit_extended::model::base::{Id, RequestId};
use rune_kit_extended::model::form::{
    FileRefusal, FileRules, NumberError, NumberRules, Side, TagRefusal, TagRules, TransferEvent,
    TransferItem, TransferState, TreeEvent, TreeNode, TreeOutput, TreeState,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, FileHandle, Key, KeyEvent, Mods, Runtime, col, row, text,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::messages::{Locale, Messages};
use rune_kit_extended::view::patterns::{
    FileDrop, FileDropEvent, FileDropState, NumberDraft, NumberEvent, NumberInput, TagDraft,
    TagEvent, TagInput, TransferEdits, TransferList, TreeEdits, TreePicker,
};
use serde_json::Value;

/// Which input the page shows.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Number,
    Tags,
    Transfer,
    Tree,
    Files,
    All,
}

struct App {
    kit: Kit,
    show: Show,
    disabled: bool,
    number: NumberDraft,
    numbers: Vec<NumberEvent>,
    tags: Vec<String>,
    tag_draft: TagDraft,
    suggestions: Vec<String>,
    tag_events: Vec<TagEvent>,
    team: TransferState,
    team_edits: TransferEdits,
    team_events: Vec<TransferEvent>,
    tree: TreeState,
    tree_edits: TreeEdits,
    tree_events: Vec<TreeEvent>,
    outputs: Vec<TreeOutput>,
    drop: FileDropState,
    files: Vec<String>,
    browsed: usize,
}

fn rules() -> FileRules {
    FileRules {
        extensions: vec!["csv".into(), "txt".into()],
        max_files: Some(3),
        max_size: Some(1_000),
    }
}

fn app(show: Show) -> App {
    let team = ["Anna", "Bo", "Cy", "Dee", "Emil"].map(|n| TransferItem::new(n, n));
    let mut tree = TreeState::new(true);
    tree.set_roots(vec![
        TreeNode::branch("docs", "Documents"),
        TreeNode::branch("src", "Sources"),
        TreeNode::leaf("readme", "Readme"),
    ])
    .unwrap();
    App {
        kit: Kit::neutral(false).with_ext(Locale::default().decimal(',').group(Some('.'))),
        show,
        disabled: false,
        number: NumberDraft::default(),
        numbers: Vec::new(),
        tags: Vec::new(),
        tag_draft: TagDraft::default(),
        suggestions: vec!["invoice".into(), "urgent".into()],
        tag_events: Vec::new(),
        team: TransferState::new(team.into()).unwrap(),
        team_edits: TransferEdits::default(),
        team_events: Vec::new(),
        tree,
        tree_edits: TreeEdits::default(),
        tree_events: Vec::new(),
        outputs: Vec::new(),
        drop: FileDropState::default(),
        files: Vec::new(),
        browsed: 0,
    }
}

fn number(app: &App) -> El {
    let rules = NumberRules {
        max: rune_kit_extended::model::form::Number::parse("5000"),
        ..NumberRules::default()
    };
    NumberInput::new("price", "Price", &app.number, rules)
        .hint("In euros.")
        .required()
        .disabled(app.disabled)
        .on_event(
            |app: &mut App| &mut app.number,
            |app, event, _| app.numbers.push(event),
        )
        .build(&app.kit)
}

fn tags(app: &App) -> El {
    TagInput::new("tags", "Recipients", &app.tags, &app.tag_draft)
        .suggestions(&app.suggestions)
        .rules(TagRules {
            max_tags: Some(4),
            max_chars: None,
        })
        .disabled(app.disabled)
        .on_event(
            |app: &mut App| &mut app.tag_draft,
            |app, event, _| {
                app.tag_events.push(event.clone());
                match event {
                    TagEvent::Added { tags, .. } => app.tags.extend(tags),
                    TagEvent::Removed { index, .. } => {
                        app.tags.remove(index);
                    }
                    TagEvent::Typed(_) => {}
                }
            },
        )
        .build(&app.kit)
}

fn team(app: &App) -> El {
    TransferList::new(
        "team",
        "Team",
        |a: &App| &a.team,
        |a: &App| &a.team_edits,
        |a: &mut App| &mut a.team_edits,
    )
    .disabled(app.disabled)
    .on_event(|app, event, _| {
        app.team_events.push(event.clone());
        app.team.apply(&event);
    })
    .build(app, &app.kit)
}

fn folders(app: &App) -> El {
    TreePicker::new(
        "tree",
        "Folders",
        |a: &App| &a.tree,
        |a: &App| &a.tree_edits,
        |a: &mut App| &mut a.tree_edits,
    )
    .disabled(app.disabled)
    .on_event(|app, event, _| {
        app.tree_events.push(event.clone());
        let outputs = app.tree.apply(&event);
        app.outputs.extend(outputs);
    })
    .build(app, &app.kit)
}

fn files(app: &App) -> El {
    FileDrop::new("files", "Attachments", &app.drop, &rules())
        .held(app.files.len())
        .disabled(app.disabled)
        .on_event(
            |app: &mut App| &mut app.drop,
            |app, event, _| match event {
                FileDropEvent::Files { accepted, .. } => {
                    app.files
                        .extend(accepted.iter().map(|f| f.name().to_string()));
                }
                FileDropEvent::Browse => app.browsed += 1,
            },
        )
        .build(&app.kit)
}

fn size(show: Show) -> (f32, f32) {
    if show == Show::All {
        (760.0, 1560.0)
    } else {
        (640.0, 640.0)
    }
}

/// Builds one input of the page.
type Input = fn(&App) -> El;

fn view(app: &App, _: &mut Cx<App>) -> El {
    let inputs: &[(Show, Input)] = &[
        (Show::Number, number),
        (Show::Tags, tags),
        (Show::Transfer, team),
        (Show::Tree, folders),
        (Show::Files, files),
    ];
    let shown = inputs
        .iter()
        .filter(|(s, _)| app.show == Show::All || *s == app.show);
    let body = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(24.0)
        .children(shown.map(|(_, build)| build(app)))
        .child(Button::new("Next").build(&app.kit).key("next"));
    let (width, height) = size(app.show);
    row()
        .fill(app.kit.c.bg_base)
        .padding(16.0)
        .gap(16.0)
        .size(width, height)
        .items_start()
        .child(col().w(60.0).child(text("Menu").color(app.kit.c.text_base)))
        .child(body)
}

fn run(app: App) -> Runtime<App> {
    let show = app.show;
    let mut rt = Runtime::new(app, view, size(show), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn type_text(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn space(rt: &mut Runtime<App>) {
    press(rt, Key::Text(" ".into()));
}

fn tree_of(rt: &mut Runtime<App>) -> Value {
    serde_json::from_str(&rt.accessibility_json().to_string()).unwrap()
}

fn find<'a>(node: &'a Value, keep: &dyn Fn(&Value) -> bool, out: &mut Vec<&'a Value>) {
    if keep(node) {
        out.push(node);
    }
    for child in node["children"].as_array().into_iter().flatten() {
        find(child, keep, out);
    }
}

fn count(rt: &mut Runtime<App>, role: &str) -> usize {
    let tree = tree_of(rt);
    let mut out = Vec::new();
    find(&tree, &|n| n["role"] == role, &mut out);
    out.len()
}

fn said(rt: &mut Runtime<App>, what: &str) -> bool {
    tree_of(rt).to_string().contains(what)
}

/// The last commit of the number field.
fn committed(rt: &Runtime<App>) -> Result<Option<String>, NumberError> {
    let last = rt.state.numbers.iter().rev().find_map(|e| match e {
        NumberEvent::Committed(reading) => Some(reading.value),
        NumberEvent::Changed(_) => None,
    });
    last.unwrap().map(|v| v.map(|n| n.to_string()))
}

#[test]
fn adv_journey_price_in_german() {
    let mut rt = run(app(Show::Number));
    click(&mut rt, "price/input");
    type_text(&mut rt, "1.2");
    assert!(
        !said(&mut rt, "Enter a number such as 1.234,5"),
        "not while the field was never left"
    );
    type_text(&mut rt, "34,5");
    assert_eq!(rt.state.numbers.len(), 7, "one event for each key");
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.number.text(), "1.235,5");
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.number.text(), "1.225,5");
    press(&mut rt, Key::Enter);
    assert_eq!(committed(&rt), Ok(Some("1225.5".into())));
    for _ in 0..7 {
        press(&mut rt, Key::Backspace);
    }
    type_text(&mut rt, "1.5");
    let before = rt.state.numbers.len();
    press(&mut rt, Key::Up);
    assert_eq!(
        rt.state.number.text(),
        "1.5",
        "unclear text is not replaced"
    );
    assert_eq!(rt.state.numbers.len(), before);
    press(&mut rt, Key::Tab);
    assert_eq!(committed(&rt), Err(NumberError::Invalid));
    assert!(said(&mut rt, "Enter a number such as 1.234,5"));
    assert!(said(&mut rt, "Price (required)"));
    assert_eq!(rt.state.number.text(), "1.5");
}

#[test]
fn adv002_leaving_an_unchanged_number_reports_nothing() {
    let mut rt = run(app(Show::Number));
    click(&mut rt, "price/input");
    press(&mut rt, Key::Tab);
    assert!(rt.state.numbers.is_empty());
    assert!(said(&mut rt, "This field is required"));
}

#[test]
fn adv_journey_recipients() {
    let mut rt = run(app(Show::Tags));
    click(&mut rt, "tags/input");
    type_text(&mut rt, "anna");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tags, ["anna"]);
    assert_eq!(rt.state.tag_draft.text(), "");
    rt.state.tag_events.clear();
    rt.paste("bo, cy\nanna");
    settle(&mut rt);
    assert_eq!(rt.state.tags, ["anna", "bo", "cy"]);
    let refused = vec![("anna".to_string(), TagRefusal::Duplicate)];
    assert_eq!(
        rt.state.tag_events,
        [TagEvent::Added {
            tags: vec!["bo".into(), "cy".into()],
            refused,
        }]
    );
    assert!(said(&mut rt, "anna is already added"));
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.tags, ["anna", "bo"]);
    click(&mut rt, "tags/remove/0");
    assert_eq!(rt.state.tags, ["bo"]);
}

#[test]
fn adv020_a_comma_adds_and_a_refused_tag_stays_to_be_corrected() {
    let mut rt = run(app(Show::Tags));
    click(&mut rt, "tags/input");
    type_text(&mut rt, "a,b,");
    assert_eq!(rt.state.tags, ["a", "b"]);
    rt.state.tag_events.clear();
    type_text(&mut rt, "A");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tag_draft.text(), "A");
    assert_eq!(rt.state.tag_events, [TagEvent::Typed("A".into())]);
    assert_eq!(
        rt.state.tag_draft.refused(),
        [("A".to_string(), TagRefusal::Duplicate)]
    );
    press(&mut rt, Key::Backspace);
    type_text(&mut rt, "c,d,e,");
    assert_eq!(rt.state.tags, ["a", "b", "c", "d"]);
    assert!(said(&mut rt, "e was not added: at most 4 tags"));
}

#[test]
fn adv023_suggestions_by_keys_and_press() {
    let mut rt = run(app(Show::Tags));
    click(&mut rt, "tags/input");
    assert_eq!(count(&mut rt, "list-box-option"), 2);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tags, ["urgent"]);
    assert_eq!(count(&mut rt, "list-box-option"), 1);
    press(&mut rt, Key::Escape);
    assert_eq!(count(&mut rt, "list-box-option"), 0);
    type_text(&mut rt, "i");
    click(&mut rt, "tags/suggestion/0");
    assert_eq!(rt.state.tags, ["urgent", "invoice"]);
    assert_eq!(rt.state.tag_draft.text(), "");
}

fn chosen(rt: &Runtime<App>) -> Vec<String> {
    let ids = rt.state.team.chosen();
    ids.iter().map(ToString::to_string).collect()
}

#[test]
fn adv_journey_team() {
    let mut rt = run(app(Show::Transfer));
    click(&mut rt, "team/source/search");
    type_text(&mut rt, "n");
    assert_eq!(rt.state.team.len(Side::Source), 1);
    press(&mut rt, Key::Backspace);
    click(&mut rt, "team/source/item/Bo");
    assert!(rt.state.team.is_marked(Side::Source, &Id::new("Bo")));
    press(&mut rt, Key::Down);
    space(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(chosen(&rt), ["Bo", "Cy"]);
    click(&mut rt, "team/chosen/item/Bo");
    click(&mut rt, "team/remove");
    assert_eq!(chosen(&rt), ["Cy"]);
}

#[test]
fn adv033_the_keys_and_buttons_of_the_lists() {
    let mut rt = run(app(Show::Transfer));
    click(&mut rt, "team/source/item/Anna");
    space(&mut rt);
    let before = rt.state.team_events.len();
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.team_events.len(), before, "nothing moved");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    assert_eq!(chosen(&rt), ["Emil"], "with nothing marked the current one");
    press_with(
        &mut rt,
        Key::Command('a'),
        Mods {
            ctrl: true,
            ..Mods::default()
        },
    );
    assert_eq!(rt.state.team.marked_shown(Side::Source), 4);
    click(&mut rt, "team/add");
    assert_eq!(chosen(&rt), ["Emil", "Anna", "Bo", "Cy", "Dee"]);
    click(&mut rt, "team/remove-all");
    assert!(chosen(&rt).is_empty());
    click(&mut rt, "team/add-all");
    assert_eq!(chosen(&rt).len(), 5);
}

fn request(rt: &mut Runtime<App>) -> RequestId {
    let found = rt.state.outputs.iter().rev().find_map(|o| match o {
        TreeOutput::NeedChildren { request_id, .. } => Some(*request_id),
        TreeOutput::Selected(_) => None,
    });
    found.unwrap()
}

#[test]
fn adv_journey_folder() {
    let mut rt = run(app(Show::Tree));
    click(&mut rt, "tree/toggle/docs");
    assert!(said(&mut rt, "Loading…"));
    let first = request(&mut rt);
    let _ = rt.state.tree.answer(first, Err("offline".into()));
    settle(&mut rt);
    assert!(said(&mut rt, "Could not be loaded: offline"));
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    let second = request(&mut rt);
    assert_ne!(first, second);
    let nodes = vec![TreeNode::leaf("plan", "plan.txt")];
    let _ = rt.state.tree.answer(second, Ok(nodes));
    settle(&mut rt);
    click(&mut rt, "tree/search");
    type_text(&mut rt, "plan");
    assert_eq!(count(&mut rt, "tree-item"), 1);
    assert!(said(&mut rt, "Documents"));
    click(&mut rt, "tree/node/plan");
    assert_eq!(rt.state.tree.selected(), [Id::new("plan")]);
    assert!(said(&mut rt, "Chosen: 1"));
}

#[test]
fn adv044_the_keys_of_the_tree() {
    let mut rt = run(app(Show::Tree));
    rt.state
        .tree
        .set_children(&Id::new("src"), vec![TreeNode::leaf("lib", "lib.rs")])
        .unwrap();
    settle(&mut rt);
    click(&mut rt, "tree/node/readme");
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.tree.len(), 4);
    press(&mut rt, Key::Right);
    space(&mut rt);
    assert_eq!(
        rt.state.tree.selected(),
        [Id::new("readme"), Id::new("lib")]
    );
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.tree.cursor(), 1, "to the parent");
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.tree.len(), 3);
    let before = rt.state.tree_events.len();
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.tree_events.len(), before, "nothing to do");
}

#[test]
fn adv045_ten_thousand_nodes_build_only_the_rows_in_view() {
    let mut a = app(Show::Tree);
    let nodes = (0..10_000).map(|i| TreeNode::leaf(format!("n{i}"), format!("Node {i}")));
    a.tree.set_roots(nodes.collect()).unwrap();
    let mut rt = run(a);
    assert!(count(&mut rt, "tree-item") < 40);
    click(&mut rt, "tree/node/n0");
    press(&mut rt, Key::End);
    settle(&mut rt);
    assert!(said(&mut rt, "Node 9999"));
    assert!(count(&mut rt, "tree-item") < 40);
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| Path::new("/nowhere").join(n))
        .collect()
}

fn drop_handles(rt: &mut Runtime<App>, files: &[(&str, usize)]) {
    let handles = files
        .iter()
        .map(|(name, size)| FileHandle::from_bytes(*name, vec![0; *size]))
        .collect();
    let at = rt.find("files/zone");
    rt.drop_file_handles(handles, at);
    settle(rt);
}

#[test]
fn adv_journey_attachment() {
    let mut rt = run(app(Show::Files));
    drop_handles(&mut rt, &[("a.csv", 10), ("b.png", 10), ("c.TXT", 2_000)]);
    assert_eq!(rt.state.files, ["a.csv"]);
    let refused = [
        ("b.png".to_string(), FileRefusal::Ending),
        ("c.TXT".to_string(), FileRefusal::TooLarge(1_000)),
    ];
    assert_eq!(rt.state.drop.refused(), refused);
    assert!(said(&mut rt, "c.TXT: larger than 1 kB"));
    drop_handles(&mut rt, &[("d.csv", 1), ("e.csv", 1), ("f.csv", 1)]);
    assert_eq!(rt.state.files, ["a.csv"], "all or none above the limit");
    click(&mut rt, "next");
    press_with(
        &mut rt,
        Key::Tab,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.browsed, 1, "the button works by keyboard");
    let handles = [FileHandle::from_bytes("g.txt", vec![1])];
    assert!(rt.state.drop.offer(&rules(), 1, &handles).is_some());
}

#[test]
fn adv051_a_dropped_path_without_a_size_is_refused_under_a_size_limit() {
    let mut rt = run(app(Show::Files));
    let at = rt.find("files/zone");
    rt.drag_files(paths(&["a.csv"]), at);
    settle(&mut rt);
    assert!(rt.state.drop.is_over());
    assert!(said(&mut rt, "Release to add the files"));
    rt.drop_files(paths(&["a.csv"]), at);
    settle(&mut rt);
    assert!(!rt.state.drop.is_over());
    assert!(rt.state.files.is_empty());
    assert_eq!(
        rt.state.drop.refused(),
        [("a.csv".to_string(), FileRefusal::SizeUnknown)]
    );
    assert!(!format!("{:?}", rt.state.drop).contains("a.csv"));
}

#[test]
fn adv001_disabled_inputs_report_nothing() {
    let mut a = app(Show::All);
    a.disabled = true;
    a.tags = vec!["x".into()];
    let mut rt = run(a);
    for key in [
        "price/input",
        "tags/input",
        "tags/remove/0",
        "team/source/item/Bo",
        "team/add-all",
        "tree/node/readme",
        "tree/toggle/src",
        "files/browse",
    ] {
        click(&mut rt, key);
        type_text(&mut rt, "1");
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Down);
    }
    drop_handles(&mut rt, &[("a.csv", 1)]);
    let s = &rt.state;
    assert!(s.numbers.is_empty() && s.tag_events.is_empty() && s.team_events.is_empty());
    assert!(s.tree_events.is_empty() && s.files.is_empty() && s.browsed == 0);
}

#[test]
fn adv003_the_texts_come_from_messages() {
    let mut a = app(Show::All);
    let messages = Messages {
        transfer_add: "Hinzufügen".into(),
        file_browse: "Dateien wählen".into(),
        tree_search: "Baum durchsuchen".into(),
        ..Messages::default()
    };
    a.kit = a.kit.with_ext(messages);
    let mut rt = run(a);
    for name in ["Hinzufügen", "Dateien wählen", "Baum durchsuchen"] {
        assert!(said(&mut rt, name), "{name}");
    }
}

fn picture(rt: &mut Runtime<App>, (width, height): (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, width, height));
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

/// The pixels in the accent color, the only blue of the neutral Kit.
fn accented(rt: &mut Runtime<App>, show: Show) -> usize {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let (w, h) = size(show);
    let pixels = picture(rt, (w as u32, h as u32));
    let blue = |p: &&[u8; 4]| p[2] > p[0].saturating_add(100);
    pixels.as_chunks::<4>().0.iter().filter(blue).count()
}

#[test]
fn adv001_only_the_input_with_the_focus_shows_its_current_row() {
    for (show, row) in [
        (Show::Transfer, "team/source/item/Anna"),
        (Show::Tree, "tree/node/docs"),
    ] {
        let mut rt = run(app(show));
        assert_eq!(accented(&mut rt, show), 0, "{row}: nothing has the focus");
        click(&mut rt, row);
        let marked = accented(&mut rt, show);
        click(&mut rt, "next");
        let left = accented(&mut rt, show);
        assert!(left < marked, "{row}: {left} of {marked} stay");
    }
}

#[test]
fn pictures_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/advanced-inputs");
    for (name, dark) in [("light", false), ("dark", true)] {
        let mut a = app(Show::All);
        a.kit = Kit::neutral(dark).with_ext(Locale::default().decimal(',').group(Some('.')));
        a.number = NumberDraft::new("1.5");
        a.tags = vec!["anna".into(), "bo".into()];
        a.team
            .apply(&TransferEvent::Move(Side::Source, Id::new("Cy")));
        a.tree
            .set_children(&Id::new("src"), vec![TreeNode::leaf("lib", "lib.rs")])
            .unwrap();
        a.tree.apply(&TreeEvent::Expanded(Id::new("src")));
        a.tree.apply(&TreeEvent::Expanded(Id::new("docs")));
        a.tree.select(&[Id::new("lib")]);
        let (w, h) = size(Show::All);
        let mut rt = Runtime::new(a, view, (w, h), Env::new(dark, 2.0));
        settle(&mut rt);
        click(&mut rt, "price/input");
        press(&mut rt, Key::Enter);
        drop_handles(&mut rt, &[("photo.png", 1)]);
        click(&mut rt, "team/source/item/Bo");
        click(&mut rt, "tags/input");
        press(&mut rt, Key::Down);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let px = ((w * 2.0) as u32, (h * 2.0) as u32);
        let pixels = picture(&mut rt, px);
        let png = rune_kit_extended::rune::image::encode_png_rgba8(px.0, px.1, &pixels);
        save(&folder, &format!("{name}.png"), &png.unwrap());
    }
}
