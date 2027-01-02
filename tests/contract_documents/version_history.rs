//! `version-history@v2`: `VHI-002` to `VHI-063`, VJ1 to VJ6.

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::form::{FieldDifference, RecordField, Version, compare_records};
use rune_kit_extended::rune::{Cx, El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    VersionComparison, VersionHistory, VersionHistoryEvent, VersionHistoryState, VersionLimits,
};
use rune_kit_extended::view::tokens::Design;

use crate::common::{
    built, controls_have_names, drawn_in, enabled, fits, focus_in, light, limit, page, rest, root,
    says, shows, shows_in, window,
};
use crate::support;

struct Host {
    ver: VersionHistoryState,
    versions: Loadable<Vec<Version>>,
    heard: Vec<VersionHistoryEvent>,
    handler: bool,
    restorable: bool,
    stacked: bool,
    kit: Kit,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let mut history = VersionHistory::new(
        |s: &Host| &s.ver,
        |s: &mut Host| &mut s.ver,
        |s| &s.versions,
    )
    .stacked(s.stacked)
    .restorable(s.restorable);
    if s.handler {
        history = history.on_event(|s: &mut Host, event, _| s.heard.push(event));
    }
    let history = history.build(s, &s.kit, &mut layer);
    root(page(vec![rest(history)]), layer)
}

/// The present version v3 and the earlier ones v2 and v1.
fn versions() -> Vec<Version> {
    vec![
        Version::new("v3", "Today").present(),
        Version::new("v2", "Yesterday")
            .author("Ada")
            .note("Second try"),
        Version::new("v1", "Last week"),
    ]
}

fn host() -> Host {
    Host {
        ver: VersionHistoryState::new("ver"),
        versions: Loadable::Ready(versions()),
        heard: Vec::new(),
        handler: true,
        restorable: true,
        stacked: false,
        kit: light(),
    }
}

fn words() -> Messages {
    light().ext::<Messages>().into_owned()
}

fn text(earlier: &str, present: &str) -> VersionComparison {
    VersionComparison::of_text(earlier, present, &VersionLimits::default())
        .unwrap_or_else(|_| panic!("the texts are within the limits"))
}

fn last(rt: &Runtime<Host>) -> (RequestId, String) {
    let found = rt.state.heard.iter().rev().find_map(|event| match event {
        VersionHistoryEvent::Chosen { request, version } => {
            Some((*request, version.as_str().to_owned()))
        }
        _ => None,
    });
    found.expect("the history reported a choice")
}

fn restores(rt: &Runtime<Host>) -> usize {
    let all = rt.state.heard.iter();
    all.filter(|e| matches!(e, VersionHistoryEvent::Restore(_)))
        .count()
}

/// A window in which the version v2 is chosen and compared.
fn compared(host: Host, comparison: VersionComparison) -> Runtime<Host> {
    let mut rt = window(host, view);
    support::click(&mut rt, "ver/version/v2");
    answer(&mut rt, comparison);
    rt
}

fn answer(rt: &mut Runtime<Host>, comparison: VersionComparison) {
    let (request, _) = last(rt);
    let got = rt.state.ver.show(request, Loadable::Ready(comparison));
    assert_eq!(got, Applied::Accepted);
    support::settle(rt);
}

fn field(id: &str, value: &str) -> RecordField {
    RecordField::new(id, format!("Label {id}"), value)
}

/// `VHI-002`: the versions show in the order of the host, with time, author, note and a mark for the present one.
#[test]
fn vhi002_versions_show_in_the_order_of_the_host() {
    let m = words();
    let rt = window(host(), view);
    let tops: Vec<f32> = ["v3", "v2", "v1"]
        .iter()
        .map(|id| support::rect(&rt, &format!("ver/version/{id}"))[1])
        .collect();
    assert!(tops[0] < tops[1] && tops[1] < tops[2]);
    let second = drawn_in(&rt, "ver/version/v2").join(" ");
    for part in ["Yesterday", "Ada", "Second try"] {
        assert!(second.contains(part), "{part}");
    }
    assert!(shows_in(&rt, "ver/version/v3", &m.history_present));
    assert!(!second.contains(&m.history_present));
}

/// `VHI-010`, `VHI-011`: fields are compared by their identities; the result has the order and names of the present version,
/// and a field that only the earlier one has stands behind the field that it followed.
#[test]
fn vhi010_records_are_compared_by_identity() {
    let earlier = [
        field("gone-first", "0"),
        field("a", "1"),
        field("gone", "2"),
        field("b", "3"),
        field("c", "4"),
    ];
    let present = [
        RecordField::new("c", "New name", "4"),
        field("b", "three"),
        field("a", "1"),
        field("new", "5"),
    ];
    let found = compare_records(&earlier, &present).unwrap();
    let ids: Vec<&str> = found.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["gone-first", "c", "b", "a", "gone", "new"]);
    let of = |id: &str| found.iter().find(|f| f.id.as_str() == id).unwrap();
    assert!(of("c").is_same() && of("c").label == "New name");
    assert!(matches!(&of("a").difference, FieldDifference::Same(value) if value == "1"));
    assert!(matches!(&of("b").difference,
        FieldDifference::Changed { earlier, present } if earlier == "3" && present == "three"));
    assert!(matches!(&of("gone").difference, FieldDifference::OnlyEarlier(value) if value == "2"));
    assert!(matches!(&of("new").difference, FieldDifference::OnlyPresent(value) if value == "5"));
    let turned = [
        present[2].clone(),
        present[1].clone(),
        present[0].clone(),
        present[3].clone(),
    ];
    let same = VersionComparison::of_record(&present, &turned).unwrap_or_else(|_| panic!("right"));
    assert!(same.is_equal(), "the order is no difference");
}

/// `VHI-012`: an identity that occurs twice gives `duplicate_id`, in either record.
#[test]
fn vhi012_an_identity_occurs_once() {
    let twice = [field("a", "1"), field("a", "2")];
    let once = [field("a", "1")];
    for (earlier, present) in [(&twice[..], &once[..]), (&once[..], &twice[..])] {
        let error = compare_records(earlier, present).expect_err("it is refused");
        assert_eq!(error.code(), "duplicate_id");
        assert!(VersionComparison::of_record(earlier, present).is_err());
    }
}

/// `VHI-020`: there is no difference only if every byte is the same; if only the ends of the lines differ, the history says
/// that.
#[test]
fn vhi020_every_byte_counts() {
    let m = words();
    assert!(text("a\nb\n", "a\nb\n").is_equal());
    let rt = &mut compared(host(), text("a\nb", "a\nb"));
    assert!(says(rt, &m.history_equal) && !says(rt, &m.history_line_breaks));
    for (earlier, present) in [("a\nb", "a\r\nb"), ("a\r\nb\r\n", "a\nb\n")] {
        assert!(!text(earlier, present).is_equal());
        let rt = &mut compared(host(), text(earlier, present));
        assert!(says(rt, &m.history_line_breaks) && !says(rt, &m.history_equal));
    }
    for (earlier, present) in [
        ("a", "a "),
        ("a", "a\n"),
        ("é", "e\u{301}"),
        ("a\u{200b}", "a"),
    ] {
        assert!(
            !text(earlier, present).is_equal(),
            "{earlier:?} and {present:?}"
        );
        let rt = &mut compared(host(), text(earlier, present));
        assert!(!says(rt, &m.history_equal));
    }
}

/// `VHI-020`, `VHI-052`, `VHI-053`, VJ1.1: changed lines show as they were and as they are, and the name of each line states
/// its difference.
#[test]
fn vhi020_lines_say_their_difference() {
    let mut rt = compared(
        host(),
        text(
            "same line\nold words here\nlast",
            "same line\nnew words here\nlast",
        ),
    );
    rt.state.ver.set_unfolded(true);
    support::settle(&mut rt);
    let all = drawn_in(&rt, "ver/text").concat();
    assert!(all.contains("old") && all.contains("new") && all.contains("same line"));
    let nodes = support::nodes(&mut rt);
    let kind = |words: &str| {
        let found = nodes.iter().filter_map(|n| n["name"].as_str());
        let mut found: Vec<&str> = found.filter(|name| name.contains(words)).collect();
        found.sort_by_key(|name| name.len());
        let name = found
            .first()
            .unwrap_or_else(|| panic!("{words} is not said"));
        let digits = |c: char| c.is_ascii_digit();
        name.replace(words, "").replace(digits, "")
    };
    let (old, new, same) = (
        kind("old words here"),
        kind("new words here"),
        kind("same line"),
    );
    assert!(
        old != new && old != same && new != same,
        "{old} / {new} / {same}"
    );
}

/// `VHI-021`: a null character hides no difference and is drawn as a visible sign.
#[test]
fn vhi021_a_null_character_is_visible() {
    assert!(!text("a\0b", "ab").is_equal());
    assert!(!text("a\0b\nc", "a\0b\nd").is_equal());
    let rt = compared(host(), text("a\0b", "ab"));
    let drawn = drawn_in(&rt, "ver/text");
    assert!(!drawn.iter().any(|text| text.contains('\0')));
    let long = drawn.iter().any(|text| {
        let inner = text
            .split_once('a')
            .and_then(|(_, rest)| rest.split_once('b'));
        inner.is_some_and(|(sign, _)| !sign.is_empty() && sign.chars().all(|c| !c.is_control()))
    });
    assert!(
        long || drawn
            .iter()
            .any(|text| text.contains('␀') || text.contains('\u{fffd}')),
        "{drawn:?}"
    );
}

/// `VHI-022`: a text of exactly `document_bytes` is compared; one more byte on either side gives `limit_exceeded`.
#[test]
fn vhi022_texts_have_a_limit() {
    assert_eq!(VersionLimits::default().document_bytes, 8_388_608);
    let limits = VersionLimits { document_bytes: 5 };
    assert!(VersionComparison::of_text("12345", "1234ä".get(..4).unwrap(), &limits).is_ok());
    assert_eq!(
        limit(VersionComparison::of_text("123456", "1", &limits)),
        "document_bytes"
    );
    assert_eq!(
        limit(VersionComparison::of_text("1", "1234ä", &limits)),
        "document_bytes"
    );
}

/// `VHI-023`: the host compares in a thread of its own and hands the result over.
#[test]
fn vhi023_a_comparison_comes_from_another_thread() {
    fn goes_to_another_thread<T: Send + 'static>(what: T) -> T {
        what
    }
    let rt = compared(host(), goes_to_another_thread(text("old", "new")));
    assert!(shows(&rt, "old") && shows(&rt, "new"));
}

/// `VHI-063`: more marks on letters than `document-viewer@v3` allows give `paragraph_effort`; of each line 4,096 bytes count.
#[test]
fn vhi063_marks_on_letters_have_a_limit() {
    let marks = "\u{20d0}".repeat(3_000);
    let limits = VersionLimits::default();
    for (earlier, present) in [(marks.as_str(), "a"), ("a", marks.as_str())] {
        let error = limit(VersionComparison::of_text(earlier, present, &limits));
        assert_eq!(error, "paragraph_effort");
    }
    let behind = "a".repeat(4_096) + &marks;
    assert!(VersionComparison::of_text(&behind, "a", &limits).is_ok());
    let german = "Grüße über Flüsse\n".repeat(2_000);
    assert!(VersionComparison::of_text(&german, "a", &limits).is_ok());
}

/// `VHI-030` to `VHI-032`, VJ1.1 and VJ5.2: a choice has a new request and loads; another choice cancels it first, and only
/// the answer to the open one counts.
#[test]
fn vhi030_a_choice_is_reported_and_loads() {
    let m = words();
    let mut rt = window(host(), view);
    support::click(&mut rt, "ver/version/v2");
    let (first, version) = last(&rt);
    assert_eq!(version, "v2");
    assert!(rt.state.ver.chosen() == Some(&Id::new("v2")));
    let busy = |rt: &mut Runtime<Host>| {
        support::nodes(rt).iter().any(|node| {
            let states = node["states"].as_array().cloned().unwrap_or_default();
            states.iter().any(|state| state == "busy")
        })
    };
    assert!(busy(&mut rt), "it shows as loading");
    support::click(&mut rt, "ver/version/v2");
    assert_eq!(rt.state.heard.len(), 1, "it is chosen already");
    support::click(&mut rt, "ver/version/v1");
    let (second, _) = last(&rt);
    assert_ne!(first, second);
    assert!(matches!(rt.state.heard.as_slice(),
        [_, VersionHistoryEvent::Cancelled(id), VersionHistoryEvent::Chosen { .. }] if *id == first));
    let late = Loadable::Ready(text("late old", "late new"));
    assert_eq!(rt.state.ver.show(first, late), Applied::Stale);
    support::settle(&mut rt);
    assert!(!shows(&rt, "late old") && busy(&mut rt));
    answer(&mut rt, text("old", "new"));
    assert!(shows(&rt, "old") && !busy(&mut rt));
    assert!(!says(&mut rt, &m.history_choose));
    let again = Loadable::Ready(text("x", "y"));
    assert_eq!(rt.state.ver.show(second, again), Applied::Stale);
}

/// `VHI-033`, VJ5.1: the list shows that it loads, is empty or failed with the reason of the host.
#[test]
fn vhi033_the_list_shows_its_state() {
    let role = |versions: Loadable<Vec<Version>>, reason: &str| {
        let mut s = host();
        s.versions = versions;
        let mut rt = window(s, view);
        assert!(!built(&rt, "ver/version/v2"));
        assert!(reason.is_empty() || says(&mut rt, reason));
        let all = support::nodes(&mut rt);
        let has = |role: &str| all.iter().any(|node| node["role"] == role);
        (has("status"), has("alert"))
    };
    assert!(role(Loadable::Loading, "").0);
    assert!(role(Loadable::Empty, "").0);
    assert!(
        role(
            Loadable::Failed("The store is closed".into()),
            "The store is closed"
        )
        .1
    );
}

/// `VHI-033`, `VHI-045`, VJ5: the comparison shows empty and failed; then nothing can be restored.
#[test]
fn vhi033_the_comparison_shows_its_state() {
    for state in [
        Loadable::Empty,
        Loadable::Failed("The content is gone".into()),
    ] {
        let failed = matches!(state, Loadable::Failed(_));
        let mut rt = window(host(), view);
        support::click(&mut rt, "ver/version/v2");
        let (request, _) = last(&rt);
        assert_eq!(rt.state.ver.show(request, state), Applied::Accepted);
        support::settle(&mut rt);
        assert_eq!(says(&mut rt, "The content is gone"), failed);
        assert!(built(&rt, "ver/version/v1"), "the list stays");
        if enabled(&rt, "ver/restore") {
            support::click(&mut rt, "ver/restore");
        }
        assert!(!built(&rt, "ver/ask/confirm") && restores(&rt) == 0);
    }
}

/// `VHI-033`: without a choice, with the present version, and with one that is gone from the list, the history says so.
#[test]
fn vhi033_the_history_says_why_nothing_is_compared() {
    let m = words();
    let mut rt = window(host(), view);
    assert!(says(&mut rt, &m.history_choose) && !says(&mut rt, &m.history_is_present));
    support::click(&mut rt, "ver/version/v3");
    assert!(says(&mut rt, &m.history_is_present) && !says(&mut rt, &m.history_choose));
    assert!(!enabled(&rt, "ver/restore"));
    let mut rt = compared(host(), text("old", "new"));
    let mut left = versions();
    left.remove(1);
    rt.state.versions = Loadable::Ready(left);
    support::settle(&mut rt);
    assert!(!shows_in(&rt, "ver/list", "Yesterday") && !shows(&rt, "old"));
    assert!(says(&mut rt, &m.history_choose), "the chosen one is gone");
}

/// `VHI-034`, VJ4: the list is one stop of the Tab key; the keys choose and stop at the ends.
#[test]
fn vhi034_keys_choose_in_the_list() {
    let mut rt = window(host(), view);
    let mut stops = Vec::new();
    for _ in 0..10 {
        support::press(&mut rt, Key::Tab);
        let now = support::focused(&rt);
        if stops.contains(&now) {
            break;
        }
        stops.push(now);
    }
    stops.retain(|key| key == "ver/list" || key.starts_with("ver/version/"));
    assert_eq!(stops.len(), 1, "{stops:?}");
    support::tab_to(&mut rt, &stops[0]);
    support::press(&mut rt, Key::End);
    for (key, chosen) in [
        (Key::Home, "v3"),
        (Key::Up, "v3"),
        (Key::Down, "v2"),
        (Key::Down, "v1"),
        (Key::Down, "v1"),
        (Key::Up, "v2"),
        (Key::End, "v1"),
    ] {
        support::press(&mut rt, key);
        assert!(rt.state.ver.chosen() == Some(&Id::new(chosen)), "{chosen}");
        assert!(focus_in(&rt, "ver/list"));
    }
}

/// `VHI-040`, `VHI-041`, VJ3.1: restoring asks first and names the time; Cancel and Escape report nothing, and a yes reports
/// once.
#[test]
fn vhi040_restoring_asks_first() {
    let m = words();
    let mut rt = compared(host(), text("old", "new"));
    for by_key in [false, true] {
        support::click(&mut rt, "ver/restore");
        assert!(built(&rt, "ver/ask/confirm"));
        assert!(says(&mut rt, &m.history_ask));
        let named = rt.elements().into_iter().any(|e| {
            let text = e.text.unwrap_or_default();
            text.contains("Yesterday")
                && (fits(&m.history_ask, &text) || fits(&m.history_ask_detail, &text))
        });
        assert!(named, "the question names the time");
        if by_key {
            support::press(&mut rt, Key::Escape);
        } else {
            support::click(&mut rt, "ver/ask/cancel");
        }
        assert!(!built(&rt, "ver/ask/confirm") && restores(&rt) == 0);
    }
    support::click(&mut rt, "ver/restore");
    support::click(&mut rt, "ver/ask/confirm");
    assert_eq!(restores(&rt), 1);
    assert!(
        matches!(rt.state.heard.last(), Some(VersionHistoryEvent::Restore(id)) if *id == Id::new("v2"))
    );
    assert!(rt.state.ver.restoring() && !enabled(&rt, "ver/restore"));
    support::click(&mut rt, "ver/version/v1");
    if last(&rt).1 == "v1" {
        answer(&mut rt, text("older", "new"));
    }
    assert!(!enabled(&rt, "ver/restore") && restores(&rt) == 1);
}

/// `VHI-043`, `VHI-044`, VJ3.2: a refusal shows its reason and keeps the choice; a success says so and chooses nothing. Without
/// an open restoring an answer is stale.
#[test]
fn vhi043_the_answer_of_the_host_shows() {
    let m = words();
    let mut rt = compared(host(), text("old", "new"));
    assert_eq!(rt.state.ver.restored(), Applied::Stale);
    assert_eq!(rt.state.ver.restore_failed("no"), Applied::Stale);
    assert!(rt.state.ver.chosen().is_some());
    support::click(&mut rt, "ver/restore");
    support::click(&mut rt, "ver/ask/confirm");
    let answer = rt.state.ver.restore_failed("You may not do that");
    assert_eq!(answer, Applied::Accepted);
    support::settle(&mut rt);
    assert!(says(&mut rt, "You may not do that") && !rt.state.ver.restoring());
    assert!(rt.state.ver.chosen() == Some(&Id::new("v2")) && shows(&rt, "old"));
    support::click(&mut rt, "ver/restore");
    support::click(&mut rt, "ver/ask/confirm");
    assert_eq!(restores(&rt), 2);
    assert_eq!(rt.state.ver.restored(), Applied::Accepted);
    support::settle(&mut rt);
    assert!(rt.state.ver.chosen().is_none() && says(&mut rt, &m.history_restored));
    assert!(!says(&mut rt, "You may not do that"));
    assert_eq!(rt.state.ver.restored(), Applied::Stale);
}

/// `VHI-045`: a history that the host makes not restorable, and one without a handler, offer no restoring.
#[test]
fn vhi045_not_every_history_offers_restoring() {
    let mut s = host();
    s.restorable = false;
    let rt = compared(s, text("old", "new"));
    assert!(shows(&rt, "old") && !enabled(&rt, "ver/restore"));
    let mut s = host();
    s.handler = false;
    let request = s.ver.choose(Id::new("v2"));
    assert_eq!(
        s.ver.show(request, Loadable::Ready(text("old", "new"))),
        Applied::Accepted
    );
    let rt = window(s, view);
    assert!(shows(&rt, "old") && !enabled(&rt, "ver/restore"));
}

/// `VHI-045`: while the comparison is loading, restoring does nothing.
#[test]
fn vhi045_nothing_is_restored_while_loading() {
    let mut rt = window(host(), view);
    support::click(&mut rt, "ver/version/v2");
    if enabled(&rt, "ver/restore") {
        support::click(&mut rt, "ver/restore");
    }
    assert!(!built(&rt, "ver/ask/confirm") && restores(&rt) == 0);
}

/// `VHI-052`: in a text the lines of each kind have other colors, and the line or its number stands at another place.
#[test]
fn vhi052_lines_differ_by_color_and_side() {
    let mut rt = compared(host(), text("same\nearlier", "same\npresent"));
    rt.state.ver.set_unfolded(true);
    support::settle(&mut rt);
    let all = rt.elements();
    let line = |words: &str| {
        let found = all.iter().find(|e| {
            !e.exiting && e.visible[3] > 0.5 && e.text.as_deref().is_some_and(|t| t.contains(words))
        });
        let line = found.unwrap_or_else(|| panic!("{words} is drawn"));
        let middle = line.rect[1] + line.rect[3] / 2.0;
        let numbers = all.iter().filter(|e| {
            let text = e.text.as_deref().unwrap_or_default().trim();
            let is_number = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
            is_number && e.rect[1] <= middle && e.rect[1] + e.rect[3] >= middle
        });
        let numbers: Vec<i32> = numbers.map(|e| e.rect[0].round() as i32).collect();
        let color = format!("{:?} {:?}", line.text_color, line.effective_fill);
        (color, (line.rect[0].round() as i32, numbers))
    };
    let (earlier, present, same) = (line("earlier"), line("present"), line("same"));
    assert!(earlier.0 != present.0 && earlier.0 != same.0 && present.0 != same.0);
    assert_ne!(earlier.1, present.1, "the color is not the only sign");
}

/// `VHI-050`: the list stands beside the comparison, or above it, and both have the whole width then.
#[test]
fn vhi050_the_list_stands_beside_or_above() {
    let rects = |stacked: bool| {
        let mut s = host();
        s.stacked = stacked;
        let rt = compared(s, text("old", "new"));
        (
            support::rect(&rt, "ver/list"),
            support::rect(&rt, "ver/text"),
        )
    };
    let (list, text) = rects(false);
    assert!(list[0] + list[2] <= text[0] || text[0] + text[2] <= list[0]);
    let (list, text) = rects(true);
    assert!(list[1] + list[3] <= text[1]);
    assert!(
        list[2] > 850.0 && text[2] > 850.0,
        "of 1000: {} and {}",
        list[2],
        text[2]
    );
}

/// `VHI-051`: separate controls stand apart by `space.related`.
#[test]
fn vhi051_controls_stand_apart_by_the_design() {
    for by in [1.0, 3.0] {
        let mut s = host();
        let mut design = s.kit.ext::<Design>().into_owned();
        design.space.related *= by;
        let related = design.space.related;
        s.kit = s.kit.with_ext(design);
        let rt = compared(s, text("old", "new"));
        let (one, two) = (
            support::rect(&rt, "ver/previous"),
            support::rect(&rt, "ver/next"),
        );
        let gap = two[0] - one[0] - one[2];
        assert!((gap - related).abs() < 1.0, "{gap} instead of {related}");
    }
}

/// `VHI-010`, `VHI-052`, `VHI-053`, `VHI-054`, VJ2.1: a record shows the fields that differ, each with its difference in
/// words, and those that are alike after a press.
#[test]
fn vhi054_fields_that_are_alike_are_folded() {
    let m = words();
    let earlier = [field("a", "one"), field("b", "two"), field("c", "three")];
    let present = [field("a", "one"), field("b", "zwei"), field("d", "four")];
    let record =
        VersionComparison::of_record(&earlier, &present).unwrap_or_else(|_| panic!("right"));
    assert!(!record.is_equal());
    let mut rt = compared(host(), record);
    assert!(built(&rt, "ver/fields") && !built(&rt, "ver/field/a"));
    for (id, values, message) in [
        ("b", vec!["two", "zwei"], &m.history_changed),
        ("c", vec!["three"], &m.history_only_earlier),
        ("d", vec!["four"], &m.history_only_present),
    ] {
        let key = format!("ver/field/{id}");
        for value in values {
            assert!(shows_in(&rt, &key, value), "{id}");
        }
        assert!(shows_in(&rt, &key, message), "{id} says its difference");
        assert!(shows_in(&rt, &key, &format!("Label {id}")));
    }
    for id in ["b", "c", "d"] {
        let label = format!("Label {id}");
        let said = support::nodes(&mut rt);
        assert!(
            said.iter()
                .any(|n| n["name"].as_str().is_some_and(|name| name.contains(&label)))
        );
    }
    support::click(&mut rt, "ver/unfold");
    assert!(shows_in(&rt, "ver/field/a", "one") && rt.state.ver.unfolded());
    support::click(&mut rt, "ver/unfold");
    assert!(!built(&rt, "ver/field/a") && !rt.state.ver.unfolded());
}

/// A text of 400 lines, and the same with the lines 10, 200 and 390 changed from `old` to `neu`.
fn long() -> VersionComparison {
    let make = |word: &str| {
        (1..=400).fold(String::new(), |all, n| {
            let changed = [10, 200, 390].contains(&n);
            all + &format!("{}{n}.\n", if changed { word } else { "line" })
        })
    };
    text(&make("old"), &make("neu"))
}

/// `VHI-054`: lines that are alike are folded at first, and one button shows and hides them.
#[test]
fn vhi054_lines_that_are_alike_are_folded() {
    let mut rt = compared(host(), long());
    let has = |rt: &Runtime<Host>, words: &str| shows_in(rt, "ver/text", words);
    assert!(has(&rt, "neu10.") && has(&rt, "neu200.") && !has(&rt, "line100."));
    assert!(
        !has(&rt, "line1."),
        "nine lines before the first difference"
    );
    support::click(&mut rt, "ver/unfold");
    assert!(has(&rt, "line1.") && has(&rt, "line2."));
    support::click(&mut rt, "ver/unfold");
    assert!(!has(&rt, "line1.") && has(&rt, "neu200."));
}

/// `VHI-054`, VJ1.2: one column or side by side, and from difference to difference.
#[test]
fn vhi054_the_user_goes_from_difference_to_difference() {
    let mut rt = compared(host(), long());
    support::click(&mut rt, "ver/layout/two");
    assert!(rt.state.ver.two_columns());
    let place = |rt: &Runtime<Host>, words: &str| {
        let all = rt.elements().into_iter();
        let found = all.filter(|e| e.text.as_deref().is_some_and(|text| text.contains(words)));
        found
            .map(|e| e.rect)
            .next_back()
            .unwrap_or_else(|| panic!("{words} is not drawn"))
    };
    let (old, new) = (place(&rt, "old10."), place(&rt, "neu10."));
    assert!(
        (old[1] - new[1]).abs() < 1.0 && old[0] < new[0],
        "side by side"
    );
    support::click(&mut rt, "ver/layout/one");
    assert!(!rt.state.ver.two_columns());
    let (old, new) = (place(&rt, "old10."), place(&rt, "neu10."));
    assert!(old[1] < new[1] - 1.0, "one below the other");
    support::click(&mut rt, "ver/unfold");
    let seen = |rt: &Runtime<Host>, words: &str| {
        rt.elements().into_iter().any(|e| {
            e.visible[3] > 1.0 && e.text.as_deref().is_some_and(|text| text.contains(words))
        })
    };
    assert!(!seen(&rt, "neu390."));
    for _ in 0..3 {
        if !seen(&rt, "neu390.") {
            support::click(&mut rt, "ver/next");
        }
    }
    assert!(seen(&rt, "neu390.") && !seen(&rt, "neu10."));
    support::click(&mut rt, "ver/previous");
    assert!(seen(&rt, "neu200."));
}

/// `VHI-053`, VJ4: choosing, showing folded lines, moving between differences and restoring work with the keyboard alone.
#[test]
fn vhi053_everything_works_with_the_keyboard_alone() {
    let mut rt = window(host(), view);
    for _ in 0..10 {
        support::press(&mut rt, Key::Tab);
        if focus_in(&rt, "ver/list") {
            break;
        }
    }
    support::press(&mut rt, Key::End);
    assert_eq!(last(&rt).1, "v1");
    answer(&mut rt, long());
    controls_have_names(&rt);
    for key in ["ver/next", "ver/previous", "ver/unfold"] {
        support::tab_to(&mut rt, key);
        support::press(&mut rt, Key::Enter);
    }
    assert!(rt.state.ver.unfolded());
    support::press(&mut rt, Key::Enter);
    assert!(!rt.state.ver.unfolded());
    let m = words();
    let mut shown = false;
    for _ in 0..40 {
        support::press(&mut rt, Key::Tab);
        let all = rt.elements();
        let name = all
            .iter()
            .find(|e| e.focused)
            .and_then(|e| e.accessible_name.clone());
        let name = name.unwrap_or_default();
        let messages = [
            &m.history_show_hidden,
            &m.history_show_above,
            &m.history_show_below,
        ];
        if messages.iter().any(|message| fits(message, &name)) {
            let before = drawn_in(&rt, "ver/text").len();
            support::press(&mut rt, Key::Enter);
            shown = drawn_in(&rt, "ver/text").len() > before;
            break;
        }
    }
    assert!(shown, "folded lines are shown by key");
    support::tab_to(&mut rt, "ver/restore");
    support::press(&mut rt, Key::Enter);
    support::tab_to(&mut rt, "ver/ask/confirm");
    support::press(&mut rt, Key::Enter);
    assert_eq!(restores(&rt), 1);
}

/// `VHI-060`, VJ6.1: 2,000 versions and texts of 20,000 lines build fewer than 2,500 elements.
#[test]
fn vhi060_only_what_is_in_view_is_built() {
    let mut s = host();
    let all = (0..2_000).map(|n| Version::new(format!("v{n}"), format!("Time {n}")));
    s.versions = Loadable::Ready(all.collect());
    s.ver.set_unfolded(true);
    let earlier: String = (0..20_000).map(|n| format!("Line {n}.\n")).collect();
    let present = earlier.replace("9.\n", "nine.\n");
    let mut rt = compared(s, text(&earlier, &present));
    for two in [false, true] {
        rt.state.ver.set_two_columns(two);
        support::settle(&mut rt);
        assert!(shows(&rt, "Line 1.") && shows(&rt, "Time 1"));
        assert!(rt.elements().len() < 2_500, "{}", rt.elements().len());
    }
    let fields: Vec<RecordField> = (0..5_000).map(|n| field(&format!("f{n}"), "old")).collect();
    let record = VersionComparison::of_record(&fields, &[]).unwrap_or_else(|_| panic!("right"));
    let rt = compared(host(), record);
    assert!(built(&rt, "ver/field/f0") && rt.elements().len() < 2_500);
}

/// `VHI-062`, VJ6.2: prepared texts of a record show their beginning and an ellipsis; that they differ at their end is told
/// all the same.
#[test]
fn vhi062_slow_texts_show_their_beginning() {
    let hard = "start".to_owned() + &"\u{20d0}".repeat(5_000);
    let fields = |end: &str| -> Vec<RecordField> {
        (0..60)
            .map(|n| field(&format!("f{n}"), &format!("{hard}{end}")))
            .collect()
    };
    let record = VersionComparison::of_record(&fields("one"), &fields("two"));
    let record = record.unwrap_or_else(|_| panic!("records have no limit of their own"));
    assert!(!record.is_equal());
    let rt = compared(host(), record);
    let shown = drawn_in(&rt, "ver/field/f0");
    let cut = shown
        .iter()
        .find(|text| text.contains("start"))
        .expect("the beginning shows");
    assert!(cut.contains('…') && cut.chars().count() < 5_000);
}

/// `VHI-062`: an everyday text of 3,000 characters that is alone in view is shown whole.
#[test]
fn vhi062_an_everyday_text_is_shown_whole() {
    let all = "Grüße aus Köln, es geht uns gut. ".repeat(100);
    let value = format!("{}END", all.chars().take(2_997).collect::<String>());
    assert_eq!(value.chars().count(), 3_000);
    let record = VersionComparison::of_record(&[], &[field("a", &value)]);
    let rt = compared(host(), record.unwrap_or_else(|_| panic!("right")));
    assert!(
        drawn_in(&rt, "ver/field/a")
            .iter()
            .any(|text| text.contains(&value))
    );
}

/// `VHI-061`: the debug output of the state and of a comparison holds no content of a version.
#[test]
fn vhi061_no_content_in_the_debug_output() {
    let comparison = text("topsecret one", "topsecret two");
    assert!(!format!("{comparison:?}").contains("topsecret"));
    let record = VersionComparison::of_record(&[field("a", "topsecret")], &[]);
    assert!(!format!("{record:?}").contains("topsecret"));
    let mut rt = compared(host(), comparison);
    support::click(&mut rt, "ver/restore");
    support::click(&mut rt, "ver/ask/confirm");
    assert_eq!(rt.state.ver.restore_failed("topsecret"), Applied::Accepted);
    assert!(!format!("{:?}", rt.state.ver).contains("topsecret"));
}
