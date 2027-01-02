//! `advanced-inputs@v1`, the transfer list, the tree and the file drop (`ADV-002` to `ADV-004`,
//! `ADV-030` to `ADV-033`, `ADV-041` to `ADV-045`, `ADV-050` to `ADV-053`).

use rune_kit_extended::model::form::{
    FileRefusal, FileRules, Side, TransferEvent, TreeEvent, TreeNode,
};
use rune_kit_extended::rune::{FileHandle, Key, Runtime};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{FileDrop, FileDropEvent};

use crate::advanced_models::wanted;
use crate::advanced_view::{App, Which, show};
use crate::common::{
    bounds, button_like, click_at, click_name, click_node, command, drawn, focus_node, id, like,
    middle, says, says_like, space, tab_into, tab_to_list, text_rect, words,
};
use crate::support::{nodes, press, rect, settle, type_text};

fn chosen(app: &App) -> Vec<String> {
    app.transfer
        .chosen()
        .iter()
        .map(|id| id.as_str().to_owned())
        .collect()
}

/// `ADV-030` to `ADV-033`, journey 3: a team by search, Space and Enter, and one goes back.
#[test]
fn adv033_journey3_a_team_by_keyboard() {
    let mut rt = show(App::new(Which::Transfer));
    tab_into(&mut rt, "in");
    // The first stop is the search of the first list. Anna, Carla and Dana have an "a".
    type_text(&mut rt, "A");
    assert_eq!(rt.state.transfer.query(Side::Source), "A");
    assert!(!drawn(&mut rt).iter().any(|t| t == "Bernd"));
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Home);
    space(&mut rt);
    press(&mut rt, Key::End);
    space(&mut rt);
    assert_eq!(rt.state.transfer.marked_shown(Side::Source), 2);
    let moved = TransferEvent::MoveMarked(Side::Source);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.transfers.last(), Some(&moved));
    assert_eq!(chosen(&rt.state), ["anna", "dana"]);
    // On to the second list; without a mark Enter moves the current one.
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    assert_eq!(chosen(&rt.state), ["dana"]);
    let back = TransferEvent::Move(Side::Chosen, id("anna"));
    assert_eq!(rt.state.transfers.last(), Some(&back));
}

/// `ADV-033`: each key of a list, `PageDown` by 8 rows.
#[test]
fn adv033_the_keys_move_the_current_item() {
    use rune_kit_extended::model::form::{TransferItem, TransferState};
    let mut app = App::new(Which::Transfer);
    let items = (0..30).map(|at| TransferItem::new(format!("p{at}"), format!("Person {at}")));
    app.transfer = TransferState::new(items.collect()).unwrap();
    let mut rt = show(app);
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Home);
    let steps = [
        (Key::Down, 1),
        (Key::PageDown, 9),
        (Key::Up, 8),
        (Key::PageUp, 0),
        (Key::Up, 0),
        (Key::End, 29),
        (Key::Down, 29),
        (Key::Home, 0),
    ];
    for (key, wanted) in steps {
        press(&mut rt, key.clone());
        assert_eq!(rt.state.transfer.cursor(Side::Source), wanted, "{key:?}");
    }
    command(&mut rt, 'a');
    assert_eq!(rt.state.transfer.marked_shown(Side::Source), 30);
    assert_eq!(
        rt.state.transfers.last(),
        Some(&TransferEvent::MarkedAll(Side::Source))
    );
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.transfer.chosen().len(), 30);
}

/// `ADV-032`: the buttons move the marked ones, or all that are shown, there and back.
#[test]
fn adv032_the_buttons_move() {
    let texts = Messages::default();
    let mut rt = show(App::new(Which::Transfer));
    rt.state
        .transfer
        .apply(&TransferEvent::Toggled(Side::Source, id("bernd")));
    settle(&mut rt);
    let add = button_like(&mut rt, &texts.transfer_add, "");
    click_node(&mut rt, &add);
    assert_eq!(chosen(&rt.state), ["bernd"]);
    let add = button_like(&mut rt, &texts.transfer_add_all, "");
    click_node(&mut rt, &add);
    assert_eq!(chosen(&rt.state), ["bernd", "anna", "carla", "dana"]);
    let back = button_like(&mut rt, &texts.transfer_remove_all, "");
    click_node(&mut rt, &back);
    assert!(chosen(&rt.state).is_empty());
}

/// `ADV-002`: the view itself changes nothing of the host.
#[test]
fn adv002_the_host_keeps_its_data() {
    let mut app = App::new(Which::Transfer);
    app.applies = false;
    let mut rt = show(app);
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.transfers.len(), 1);
    assert!(chosen(&rt.state).is_empty());
    let mut app = App::new(Which::Tree);
    app.applies = false;
    let mut rt = show(app);
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tree_events.len(), 1);
    assert!(rt.state.tree.selected().is_empty());
}

fn answer(rt: &mut Runtime<App>, result: Result<Vec<TreeNode>, String>) {
    let request = wanted(&rt.state.tree_out).expect("a request");
    rt.state.tree_out.clear();
    let _ = rt.state.tree.answer(request, result).expect("an answer");
    settle(rt);
}

/// `ADV-041` to `ADV-044`, journey 4: unfold, wait, search and choose with the keyboard.
#[test]
fn adv044_journey4_a_folder_by_keyboard() {
    let texts = Messages::default();
    let mut rt = show(App::new(Which::Tree));
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    assert!(says_like(&mut rt, &texts.tree_loading));
    answer(&mut rt, Err("the server is down".to_owned()));
    assert!(says(&mut rt, "the server is down"));
    assert!(!says_like(&mut rt, &texts.tree_loading));
    // The way to try again is on the row of the failure.
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    let again = TreeEvent::Retried(Some(id("docs")));
    assert_eq!(rt.state.tree_events.last(), Some(&again));
    let letters = vec![
        TreeNode::leaf("offer", "Offer"),
        TreeNode::leaf("bill", "Bill"),
    ];
    answer(&mut rt, Ok(letters));
    assert!(says(&mut rt, "Offer") && !says(&mut rt, "the server is down"));
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.tree.cursor(), 1, "to the first child");
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.tree.cursor(), 0, "to the parent");
    press(&mut rt, Key::Left);
    assert!(!says(&mut rt, "Offer"), "folded");
    // Search: the folded file is found and its path is shown.
    let mut rt2 = show(App::new(Which::Tree));
    std::mem::swap(&mut rt2.state.tree, &mut rt.state.tree);
    let mut rt = rt2;
    settle(&mut rt);
    tab_into(&mut rt, "in");
    type_text(&mut rt, "OFF");
    assert_eq!(rt.state.tree.query(), "OFF");
    assert!(says(&mut rt, "Offer") && says(&mut rt, "Documents"));
    assert!(!says(&mut rt, "Pictures"));
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tree.selected(), [id("offer")]);
}

/// `ADV-044`: the keys of the tree, `PageDown` by 8 rows; Space chooses, too.
#[test]
fn adv044_the_keys_move_the_current_row() {
    let mut app = App::new(Which::Tree);
    let nodes = (0..30).map(|at| TreeNode::leaf(format!("n{at}"), format!("Node {at}")));
    app.tree.set_roots(nodes.collect()).unwrap();
    let mut rt = show(app);
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::Home);
    let steps = [
        (Key::Down, 1),
        (Key::PageDown, 9),
        (Key::PageUp, 1),
        (Key::Up, 0),
        (Key::End, 29),
    ];
    for (key, wanted) in steps {
        press(&mut rt, key.clone());
        assert_eq!(rt.state.tree.cursor(), wanted, "{key:?}");
    }
    space(&mut rt);
    assert_eq!(rt.state.tree.selected(), [id("n29")]);
    assert_eq!(
        rt.state.tree_events.last(),
        Some(&TreeEvent::Chose(id("n29")))
    );
}

/// `ADV-003`, `ADV-041`: a failure can be tried again with the pointer.
#[test]
fn adv041_a_failure_can_be_tried_again() {
    let mut app = App::new(Which::Tree);
    let out = app.tree.apply(&TreeEvent::Expanded(id("docs")));
    let request = wanted(&out).unwrap();
    let _ = app
        .tree
        .answer(request, Err("no answer today".to_owned()))
        .unwrap();
    let mut rt = show(app);
    // The name of the button is not given: a button in the row of the failure, or else the row.
    let all = drawn(&mut rt);
    let text = all.iter().find(|t| t.contains("no answer today"));
    let row = text_rect(&mut rt, text.expect("the failure"));
    let all = nodes(&mut rt);
    let button = all.iter().find(|n| {
        let [_, top, _, height] = bounds(n);
        n["role"] == "button" && top < row[1] + row[3] && top + height > row[1]
    });
    click_at(&mut rt, middle(button.map_or(row, bounds)));
    let again = TreeEvent::Retried(Some(id("docs")));
    assert_eq!(rt.state.tree_events.last(), Some(&again));
}

/// `ADV-004`, `ADV-045`: of 10,000 nodes only the rows in view are built.
#[test]
fn adv045_only_rows_in_view_are_built() {
    let mut app = App::new(Which::Tree);
    let nodes = (0..10_000).map(|at| TreeNode::leaf(format!("n{at}"), format!("Node {at}")));
    app.tree.set_roots(nodes.collect()).unwrap();
    let mut rt = show(app);
    let built = |rt: &mut Runtime<App>| {
        let all = drawn(rt);
        all.into_iter().filter(|t| t.starts_with("Node ")).count()
    };
    // The window is 800 high and no row is lower than a line of 8, so at most 100 are in view;
    // as many again may stand ready beside them.
    let count = built(&mut rt);
    assert!((1..=200).contains(&count), "{count}");
    tab_to_list(&mut rt, 0);
    press(&mut rt, Key::End);
    assert!(
        says(&mut rt, "Node 9999"),
        "the current row comes into view"
    );
    let count = built(&mut rt);
    assert!((1..=200).contains(&count), "{count}");
}

/// `ADV-004`: the same for the lists.
#[test]
fn adv004_only_items_in_view_are_built() {
    use rune_kit_extended::model::form::{TransferItem, TransferState};
    let mut app = App::new(Which::Transfer);
    let items = (0..10_000).map(|at| TransferItem::new(format!("p{at}"), format!("Person {at}")));
    app.transfer = TransferState::new(items.collect()).unwrap();
    let mut rt = show(app);
    let all = drawn(&mut rt);
    let count = all.iter().filter(|t| t.starts_with("Person ")).count();
    assert!((1..=200).contains(&count), "{count}");
}

fn file(name: &str, size: usize) -> FileHandle {
    FileHandle::from_bytes(name, vec![7; size])
}

fn over_it(rt: &Runtime<App>) -> (f32, f32) {
    let all = rt.elements();
    let text = Messages::default().file_drop;
    let place = all
        .iter()
        .find(|e| e.text.as_deref().is_some_and(|t| like(&text, t)));
    middle(place.map_or_else(|| rect(rt, "in"), |e| e.rect))
}

/// `ADV-050` to `ADV-052`, journey 5: three files, one of a wrong ending, then the dialog.
#[test]
fn adv050_journey5_attachments() {
    let texts = Messages::default();
    let mut app = App::new(Which::Files);
    app.file_rules.extensions = vec!["pdf".to_owned(), "png".to_owned()];
    let mut rt = show(app);
    let at = over_it(&rt);
    let files = vec![file("a.pdf", 3), file("b.exe", 3), file("c.png", 3)];
    rt.drop_file_handles(files, Some(at));
    settle(&mut rt);
    let [FileDropEvent::Files { accepted, refused }] = &rt.state.file_events[..] else {
        panic!("one event for the drop");
    };
    let names: Vec<_> = accepted.iter().map(|f| f.name().to_owned()).collect();
    assert_eq!(names, ["a.pdf", "c.png"]);
    assert_eq!(accepted[0].size(), Some(3), "the handle itself");
    assert_eq!(refused[..], [("b.exe".to_owned(), FileRefusal::Ending)]);
    assert!(says(&mut rt, "b.exe") && says_like(&mut rt, &texts.file_ending));
    // By keyboard to the button.
    tab_into(&mut rt, "in");
    let button = focus_node(&mut rt);
    assert!(
        like(&texts.file_browse, &words(&button["name"])),
        "{button}"
    );
    press(&mut rt, Key::Enter);
    assert!(matches!(
        rt.state.file_events.last(),
        Some(FileDropEvent::Browse)
    ));
    // The files of the dialog pass the same rules.
    let rules = rt.state.file_rules.clone();
    let chosen = [file("d.pdf", 3), file("e.txt", 3)];
    let event = rt.state.files.offer(&rules, 0, &chosen);
    let Some(FileDropEvent::Files { accepted, refused }) = event else {
        panic!("an event");
    };
    assert_eq!(accepted.len(), 1);
    assert_eq!(refused, [("e.txt".to_owned(), FileRefusal::Ending)]);
}

/// `ADV-052`: a press of the button asks for the dialog, and the dialog knows the endings.
#[test]
fn adv052_the_button_asks_for_the_dialog() {
    let mut rt = show(App::new(Which::Files));
    let name = button_like(&mut rt, &Messages::default().file_browse, "");
    click_name(&mut rt, &words(&name["name"]));
    assert!(matches!(rt.state.file_events[..], [FileDropEvent::Browse]));
    let rules = FileRules {
        extensions: vec!["pdf".to_owned()],
        ..FileRules::default()
    };
    let options = FileDrop::dialog_options(&rules, "Attach");
    assert_eq!(options.title, "Attach");
    let endings = options.filters.iter().flat_map(|(_, all)| all);
    assert_eq!(endings.collect::<Vec<_>>(), ["pdf"]);
}

/// `ADV-051`: size and number are checked for a drop; held files count; alone refused, no event.
#[test]
fn adv051_size_and_number_are_checked() {
    let texts = Messages::default();
    let mut app = App::new(Which::Files);
    app.file_rules.max_size = Some(10);
    app.file_rules.max_files = Some(2);
    app.held = 1;
    let mut rt = show(app);
    let at = over_it(&rt);
    rt.drop_file_handles(vec![file("big", 11)], Some(at));
    settle(&mut rt);
    assert!(
        rt.state.file_events.is_empty(),
        "all are refused (`ADV-002`)"
    );
    let large = [("big".to_owned(), FileRefusal::TooLarge(10))];
    assert_eq!(rt.state.files.refused(), large);
    assert!(says(&mut rt, "big") && says_like(&mut rt, &texts.file_too_large));
    rt.drop_file_handles(vec![file("a", 1), file("b", 1)], Some(at));
    settle(&mut rt);
    assert!(rt.state.file_events.is_empty());
    assert!(says_like(&mut rt, &texts.file_too_many));
    rt.drop_file_handles(vec![file("a", 10)], Some(at));
    settle(&mut rt);
    assert_eq!(rt.state.file_events.len(), 1);
    assert!(rt.state.files.refused().is_empty());
}

/// `ADV-050`, `ADV-051`: a file that is not there passes, as nothing is opened; only its size is
/// unknown.
#[test]
fn adv050_no_file_is_opened() {
    for limit in [None, Some(10)] {
        let mut app = App::new(Which::Files);
        app.file_rules.max_size = limit;
        let mut rt = show(app);
        let at = over_it(&rt);
        rt.drop_files(vec!["/no/such/place/a.pdf".into()], Some(at));
        settle(&mut rt);
        let accepted = rt.state.file_events.iter().any(
            |event| matches!(event, FileDropEvent::Files { accepted, .. } if accepted.len() == 1),
        );
        assert_eq!(accepted, limit.is_none());
        if limit.is_some() {
            let unknown = [("a.pdf".to_owned(), FileRefusal::SizeUnknown)];
            assert_eq!(rt.state.files.refused(), unknown);
        }
        assert!(!says(&mut rt, "/no/such"), "no path is shown");
    }
}

/// `ADV-053`: the place says by text that files are over it, until they leave. The edge is for a
/// human look.
#[test]
fn adv053_the_place_says_that_files_are_over_it() {
    let over = Messages::default().file_drop_over;
    let mut rt = show(App::new(Which::Files));
    assert!(!says_like(&mut rt, &over));
    let at = over_it(&rt);
    rt.drag_file_handles(Some(at));
    settle(&mut rt);
    assert!(rt.state.files.is_over() && says_like(&mut rt, &over));
    rt.drag_files_leave();
    settle(&mut rt);
    assert!(!rt.state.files.is_over() && !says_like(&mut rt, &over));
    assert!(
        rt.state.file_events.is_empty(),
        "a cancelled gesture (`ADV-002`)"
    );
}

/// The security section: debug output names no typed text and no file name.
#[test]
fn adv050_debug_output_is_silent() {
    let mut rt = show(App::new(Which::Tags));
    tab_into(&mut rt, "in");
    type_text(&mut rt, "secret");
    assert!(!format!("{:?}", rt.state.draft).contains("secret"));
    let mut app = App::new(Which::Files);
    app.file_rules.extensions = vec!["pdf".to_owned()];
    let rules = app.file_rules.clone();
    let _ = app.files.offer(&rules, 0, &[file("secret.txt", 1)]);
    assert!(!format!("{:?}", app.files).contains("secret"));
    let number = rune_kit_extended::view::patterns::NumberDraft::new("4711");
    assert!(!format!("{number:?}").contains("4711"));
}

/// `ADV-031`: the second list has a search of its own, which leaves the first one alone.
#[test]
fn adv031_each_list_has_its_own_search() {
    let mut app = App::new(Which::Transfer);
    for name in ["anna", "bernd"] {
        let event = TransferEvent::Move(Side::Source, id(name));
        app.transfer.apply(&event);
    }
    let mut rt = show(app);
    // The first search is the first stop; the second one comes behind the first list.
    tab_into(&mut rt, "in");
    tab_to_list(&mut rt, 0);
    let fields = ["text-input", "search-input"];
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        if fields.contains(&focus_node(&mut rt)["role"].as_str().unwrap_or("")) {
            break;
        }
    }
    type_text(&mut rt, "BER");
    assert_eq!(rt.state.transfer.query(Side::Chosen), "BER");
    assert_eq!(rt.state.transfer.query(Side::Source), "");
    let all = drawn(&mut rt);
    assert!(all.iter().any(|t| t == "Bernd") && !all.iter().any(|t| t == "Anna"));
    assert!(all.iter().any(|t| t == "Carla"), "the first list shows all");
}
