//! `record-picker@v1` (`RPK-001` to `RPK-005`, `RPK-020` to `RPK-025`).

use std::rc::Rc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{Record, RecordColumn, RecordList};
use rune_kit_extended::rune::{Cx, El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::InputMessages;
use rune_kit_extended::view::patterns::{RecordDraft, RecordEvent, RecordPicker};

use crate::common::{
    bounds, click_at, drawn, focus_in, id, light, like, middle, only_replaced, outside, page,
    presses, replaced, says, says_like, space, tab_into, text_rect, told, window,
};
use crate::support::{nodes, press, rect, settle, tap, type_text};

fn columns() -> Vec<RecordColumn> {
    vec![
        RecordColumn::new("Name"),
        RecordColumn::new("City"),
        RecordColumn::new("Number").share(0.5).at_end(),
    ]
}

fn customers() -> Vec<Record> {
    let mut off = Record::new("k5", ["Nordwind", "Kiel", "1005"]);
    off.disabled = true;
    vec![
        Record::new("k1", ["Weber Bau", "Berlin", "1001"]),
        Record::new("k2", ["Berlin Tours", "Hamburg", "1002"]),
        Record::new("k3", ["Weber Holz", "Hamburg", "1003"]),
        Record::new("k4", ["Weber und Sohn", "Hamburg", "1004"]),
        off,
        Record::new("k6", ["Bau", "Bremen", "1006"]),
    ]
}

fn list() -> RecordList {
    RecordList::new(columns(), customers()).expect("a list")
}

fn many(count: usize) -> Vec<Record> {
    (0..count)
        .map(|at| {
            let (name, city) = (format!("Customer {at}"), format!("City {}", at % 7));
            Record::new(format!("c{at}"), [name, city, at.to_string()])
        })
        .collect()
}

/// `RPK-001`: every word in any value, case ignored, in the order of the host.
#[test]
fn rpk001_every_word_is_found() {
    let list = list();
    assert_eq!(list.search(""), [0, 1, 2, 3, 4, 5]);
    assert_eq!(list.search("HAMBURG weber"), [2, 3]);
    assert_eq!(list.search("  weber   100 "), [0, 2, 3]);
    assert_eq!(list.search("amb"), [1, 2, 3], "within a word, too");
    assert!(list.search("weber kiel").is_empty());
    assert!(list.search("hamburgweber").is_empty());
}

/// `RPK-002`: a value that is the whole search comes first.
#[test]
fn rpk002_whole_values_come_first() {
    let list = list();
    // "Bau" is the whole name of the last one and a part of the first one.
    assert_eq!(list.search("bau"), [5, 0]);
    assert_eq!(list.search("Berlin"), [0, 1]);
    assert_eq!(list.search("weber holz"), [2]);
}

/// `RPK-003`: what the host has searched is shown as it is.
#[test]
fn rpk003_the_host_searches_itself() {
    let list = list();
    assert_eq!(list.total(), 6);
    let list = list.found_by_host(4_711);
    assert_eq!(list.total(), 4_711);
    assert_eq!(list.search("nothing of this"), [0, 1, 2, 3, 4, 5]);
}

/// `RPK-004`: each refusal, and the limits of 12 columns and 100,000 records.
#[test]
fn rpk004_wrong_lists_are_refused() {
    let good = |columns, records| RecordList::new(columns, records).is_ok();
    let cells = |count: usize| vec![Record::new("a", vec!["x"; count])];
    let wide = |count: usize| vec![RecordColumn::new("C"); count];
    assert!(good(wide(12), cells(12)));
    assert!(!good(wide(13), cells(13)));
    assert!(!good(Vec::new(), cells(0)));
    assert!(!good(wide(3), cells(2)));
    assert!(!good(wide(3), cells(4)));
    let twice = vec![Record::new("a", ["x"]), Record::new("a", ["y"])];
    let error = RecordList::new(wide(1), twice).err();
    assert_eq!(error.map(|e| e.code()), Some("duplicate_id"));
    assert!(good(columns(), many(100_000)));
    assert!(!good(columns(), many(100_001)));
    let limits = (
        rune_kit_extended::model::form::RECORD_COLUMNS,
        rune_kit_extended::model::form::RECORD_LIMIT,
    );
    assert_eq!(limits, (12, 100_000));
}

/// The catalog: a record is known by its identity and called by its first value.
#[test]
fn rpk004_records_are_found_by_identity() {
    let list = list();
    assert_eq!(list.record(&id("k3")).map(Record::name), Some("Weber Holz"));
    assert!(list.record(&id("k9")).is_none());
    assert_eq!((list.records().len(), list.columns().len()), (6, 3));
}

struct App {
    list: Rc<RecordList>,
    draft: RecordDraft,
    chosen: Option<Id>,
    events: Vec<RecordEvent>,
    status: Option<String>,
    handler: bool,
    disabled: bool,
    required: bool,
    kit: Kit,
}

impl App {
    fn new(list: RecordList) -> Self {
        Self {
            list: Rc::new(list),
            draft: RecordDraft::default(),
            chosen: None,
            events: Vec::new(),
            status: None,
            handler: true,
            disabled: false,
            required: false,
            kit: light(),
        }
    }

    fn choices(&self) -> Vec<Option<&str>> {
        let all = self.events.iter().filter_map(|event| match event {
            RecordEvent::Chose(id) => Some(id.as_ref().map(Id::as_str)),
            _ => None,
        });
        all.collect()
    }

    fn searches(&self) -> Vec<&str> {
        let all = self.events.iter().filter_map(|event| match event {
            RecordEvent::Searched(text) => Some(text.as_str()),
            _ => None,
        });
        all.collect()
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut picker = RecordPicker::new("in", "Customer", &app.list, &app.draft)
        .chosen(app.chosen.as_ref())
        .status(app.status.clone())
        .hint("A hint of the host")
        .disabled(app.disabled);
    if app.required {
        picker = picker.required();
    }
    if app.handler {
        picker = picker.on_event(
            |app: &mut App| &mut app.draft,
            |app: &mut App, event, _| {
                if let RecordEvent::Chose(id) = &event {
                    app.chosen.clone_from(id);
                }
                app.events.push(event);
            },
        );
    }
    let mut layer = Vec::new();
    let body = picker.build(&app.kit, &mut layer);
    page(body, layer)
}

const SIZE: (f32, f32) = (900.0, 700.0);

fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

fn open(app: App) -> Runtime<App> {
    let mut rt = show(app);
    tab_into(&mut rt, "in");
    press(&mut rt, Key::Enter);
    assert!(rt.state.draft.is_open());
    rt
}

/// `RPK-001`, `RPK-020`, journey 1: two words of different columns, the second record.
#[test]
fn rpk020_journey1_a_customer_by_keyboard() {
    let mut rt = open(App::new(list()));
    type_text(&mut rt, "weber hamburg");
    assert_eq!(rt.state.draft.query(), "weber hamburg");
    let all = drawn(&mut rt);
    assert!(all.iter().any(|t| t == "Weber Holz"), "{all:?}");
    assert!(!all.iter().any(|t| t == "Weber Bau"), "{all:?}");
    // `PageUp` goes to the first one, wherever the choice stands at the start.
    press(&mut rt, Key::PageUp);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.choices(), [Some("k4")]);
    assert!(!rt.state.draft.is_open());
    assert!(focus_in(&rt, "in"), "the focus is on the field again");
    assert!(says(&mut rt, "Weber und Sohn"));
}

/// `RPK-020`: Enter, Space, arrow down and a press open it; Escape closes without a choice.
#[test]
fn rpk020_the_ways_to_open_and_close() {
    for way in 0..4 {
        let mut rt = show(App::new(list()));
        tab_into(&mut rt, "in");
        match way {
            0 => press(&mut rt, Key::Enter),
            1 => space(&mut rt),
            2 => press(&mut rt, Key::Down),
            _ => {
                let field = text_rect(&mut rt, &InputMessages::default().list_placeholder);
                click_at(&mut rt, middle(field));
            }
        }
        assert!(rt.state.draft.is_open(), "{way}");
        type_text(&mut rt, "kiel");
        assert_eq!(rt.state.draft.query(), "kiel", "the focus is in the search");
        press(&mut rt, Key::Escape);
        assert!(!rt.state.draft.is_open(), "{way}");
        assert!(rt.state.choices().is_empty());
        assert!(focus_in(&rt, "in"));
    }
}

/// `RPK-020`: a disabled record is not chosen, by key or by press.
#[test]
fn rpk020_a_disabled_record_is_not_chosen() {
    let mut rt = open(App::new(list()));
    type_text(&mut rt, "nordwind");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert!(rt.state.choices().is_empty());
    let row = text_rect(&mut rt, "Nordwind");
    click_at(&mut rt, middle(row));
    assert!(rt.state.choices().is_empty() && rt.state.chosen.is_none());
}

/// `RPK-020`, `RPK-025`: `PageDown` goes further than an arrow, and its row comes into view.
#[test]
fn rpk020_page_down_goes_further() {
    let chosen = |key: Key, times: usize| {
        let list = RecordList::new(columns(), many(1_000)).unwrap();
        let mut rt = open(App::new(list));
        presses(&mut rt, &key, times);
        press(&mut rt, Key::Enter);
        let name = rt.state.choices()[0].expect("a choice").to_owned();
        name[1..].parse::<usize>().unwrap()
    };
    let (one, two) = (chosen(Key::Down, 1), chosen(Key::Down, 2));
    assert_eq!(two, one + 1);
    let (page, pages) = (chosen(Key::PageDown, 1), chosen(Key::PageDown, 2));
    assert!(page > two && pages > page, "{page} {pages}");
}

/// `RPK-021`: the choice is taken back with a button, if the field is not required.
#[test]
fn rpk021_a_choice_is_taken_back() {
    let find = |rt: &mut Runtime<App>| {
        // The contract does not name the text of this button: it is the one in the field that
        // does not open the list.
        let [left, top, width, height] = rect(rt, "in");
        let all = nodes(rt);
        let inside: Vec<_> = all
            .into_iter()
            .filter(|n| n["role"] == "button")
            .filter(|n| {
                let (x, y) = middle(bounds(n));
                x > left && x < left + width && y > top && y < top + height
            })
            .collect();
        inside
    };
    for required in [false, true] {
        let mut app = App::new(list());
        app.chosen = Some(id("k3"));
        app.required = required;
        let mut rt = show(app);
        let count = find(&mut rt).len();
        for at in 0..count {
            let button = find(&mut rt).get(at).map(bounds);
            if let Some(button) = button {
                click_at(&mut rt, middle(button));
                if rt.state.draft.is_open() {
                    press(&mut rt, Key::Escape);
                }
            }
        }
        let expected: &[Option<&str>] = if required { &[] } else { &[None] };
        assert_eq!(rt.state.choices(), expected, "{required}");
    }
}

/// `RPK-021`: the chosen record again is no event.
#[test]
fn rpk021_the_same_choice_is_not_told() {
    let mut app = App::new(list());
    app.chosen = Some(id("k3"));
    let mut rt = open(app);
    type_text(&mut rt, "holz");
    press(&mut rt, Key::PageUp);
    press(&mut rt, Key::Enter);
    assert!(rt.state.choices().is_empty(), "{:?}", rt.state.choices());
    assert!(!rt.state.draft.is_open());
}

/// `RPK-003`, `RPK-022`, journey 2: the server searches, says so and shows what it found.
#[test]
fn rpk022_journey2_the_server_searches() {
    let list = RecordList::new(columns(), Vec::new()).unwrap();
    let mut rt = open(App::new(list.found_by_host(0)));
    type_text(&mut rt, "ab");
    assert_eq!(rt.state.searches(), ["a", "ab"], "each change is told");
    rt.state.status = Some("Searching the server".to_owned());
    settle(&mut rt);
    assert!(says(&mut rt, "Searching the server"));
    let found = RecordList::new(columns(), customers()).unwrap();
    rt.state.list = Rc::new(found.found_by_host(4_711));
    rt.state.status = None;
    settle(&mut rt);
    assert!(!says(&mut rt, "Searching the server"));
    // None of them holds "ab", all are shown, with the total of the host.
    for name in ["Weber Bau", "Berlin Tours", "Nordwind"] {
        assert!(says(&mut rt, name), "{name}");
    }
    let plain = |t: &String| t.replace(['.', ',', ' ', '\u{202f}', '\u{a0}'], "");
    let all = crate::common::said(&mut rt);
    assert!(all.iter().any(|t| plain(t).contains("4711")), "{all:?}");
}

/// `RPK-005`: the list follows a change of the text and of the list.
#[test]
fn rpk005_the_search_follows_text_and_list() {
    let mut rt = open(App::new(list()));
    type_text(&mut rt, "kiel");
    assert!(says(&mut rt, "Nordwind") && !says(&mut rt, "Bremen"));
    presses(&mut rt, &Key::Backspace, 4);
    assert!(says(&mut rt, "Bremen"));
    type_text(&mut rt, "kiel");
    let other = vec![Record::new("n", ["Seewind", "Kiel", "9"])];
    rt.state.list = Rc::new(RecordList::new(columns(), other).unwrap());
    settle(&mut rt);
    assert!(says(&mut rt, "Seewind") && !says(&mut rt, "Nordwind"));
}

/// `RPK-023`, journey 3: at 390 points by touch.
#[test]
fn rpk023_journey3_on_a_phone() {
    let mut app = App::new(list());
    app.kit = light().with_touch_controls(true);
    let mut rt = window(app, view, (390.0, 800.0));
    rt.set_touch_controls(true);
    settle(&mut rt);
    let field = text_rect(&mut rt, &InputMessages::default().list_placeholder);
    tap(&mut rt, field, 1.0);
    assert!(rt.state.draft.is_open());
    assert_eq!(outside(&rt, 390.0), Vec::<String>::new());
    // The values of one record stand below each other.
    let (name, city) = (text_rect(&mut rt, "Nordwind"), text_rect(&mut rt, "Kiel"));
    assert!(city[1] >= name[1] + name[3] - 2.0, "{name:?} {city:?}");
    let all = nodes(&mut rt);
    let rows: Vec<_> = all
        .iter()
        .filter(|n| n["role"] == "list-box-option")
        .collect();
    assert!(!rows.is_empty(), "{all:#?}");
    for row in rows {
        assert!(bounds(row)[3] >= 43.9, "{row}");
    }
    type_text(&mut rt, "weber hamburg");
    let second = text_rect(&mut rt, "Weber und Sohn");
    tap(&mut rt, second, 5.0);
    assert_eq!(rt.state.choices(), [Some("k4")]);
}

/// `RPK-023`: with room the values of a record stand beside each other.
#[test]
fn rpk023_columns_stand_beside_each_other() {
    let mut rt = open(App::new(list()));
    let (name, city) = (text_rect(&mut rt, "Nordwind"), text_rect(&mut rt, "Kiel"));
    assert!(city[0] > name[0] && (middle(city).1 - middle(name).1).abs() < 4.0);
}

/// `RPK-024`: without a handler, or disabled, the field does not open.
#[test]
fn rpk024_without_a_handler_it_stays_closed() {
    for handler in [false, true] {
        let mut app = App::new(list());
        (app.handler, app.disabled) = (handler, handler);
        let mut rt = show(app);
        let field = text_rect(&mut rt, &InputMessages::default().list_placeholder);
        click_at(&mut rt, middle(field));
        press(&mut rt, Key::Tab);
        press(&mut rt, Key::Enter);
        press(&mut rt, Key::Down);
        assert!(!rt.state.draft.is_open());
        assert!(!says(&mut rt, "Nordwind"));
    }
}

/// `RPK-025`: of 100,000 records only those in view are built; the number is shown and told.
#[test]
fn rpk025_only_rows_in_view_are_built() {
    let list = RecordList::new(columns(), many(100_000)).unwrap();
    let mut rt = open(App::new(list));
    let all = drawn(&mut rt);
    let built = all.iter().filter(|t| t.starts_with("Customer ")).count();
    // 700 points have at most 88 rows of 8; as many again may stand ready.
    assert!((1..=176).contains(&built), "{built}");
    told(&mut rt);
    type_text(&mut rt, "99999");
    let count = InputMessages::default().record_count;
    let shown = drawn(&mut rt);
    // The old count has a "1" too.
    let old = |t: &str| {
        ["100000", "100,000", "100.000"]
            .iter()
            .any(|n| t.contains(n))
    };
    let fits = |t: &String| like(&count, t) && t.contains('1') && !old(t);
    assert!(shown.iter().any(fits), "{shown:?}");
    let told = told(&mut rt);
    assert!(told.iter().any(fits), "{told:?}");
}

/// `InputMessages`: the texts of the list, and the one for nothing found.
#[test]
fn rpk025_texts_come_from_the_input_messages() {
    let mut rt = open(App::new(list()));
    type_text(&mut rt, "nobody");
    assert!(says_like(&mut rt, &InputMessages::default().record_none));
    let mut texts = InputMessages::default();
    let before = replaced!(
        texts,
        record_count,
        record_none,
        record_search,
        list_placeholder,
        list_none
    );
    for typed in ["", "nobody"] {
        let mut app = App::new(list());
        app.kit = light().with_ext(texts.clone());
        let mut rt = open(app);
        type_text(&mut rt, typed);
        only_replaced(&mut rt, &before);
    }
}

/// The name of a chosen record that is not in the list comes from the host.
#[test]
fn rpk003_a_chosen_record_may_be_elsewhere() {
    fn view(app: &App, _: &mut Cx<App>) -> El {
        let mut layer = Vec::new();
        let body = RecordPicker::new("in", "Customer", &app.list, &app.draft)
            .chosen(app.chosen.as_ref())
            .chosen_name("Somebody else")
            .build(&app.kit, &mut layer);
        page(body, layer)
    }
    let mut app = App::new(list());
    app.chosen = Some(id("elsewhere"));
    let mut rt = window(app, view, SIZE);
    assert!(says(&mut rt, "Somebody else"));
}

/// The draft names no typed text in its debug output and closes when the host says so.
#[test]
fn rpk020_the_host_can_close_the_list() {
    let mut rt = open(App::new(list()));
    type_text(&mut rt, "secret");
    assert!(!format!("{:?}", rt.state.draft).contains("secret"));
    rt.state.draft.close();
    settle(&mut rt);
    assert!(!rt.state.draft.is_open() && !says(&mut rt, "Nordwind"));
}
