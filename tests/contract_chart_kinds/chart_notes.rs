//! `chart-notes@v1` (`NOT`).

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, BandSample, ChartSpec, LinearFit, Mark, Series, Trend,
};
use rune_kit_extended::model::plot::{Primitive, Window};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::charts::{ChartEvent, ChartNote, ChartState, IndexEvent, IndexState};
use rune_kit_extended::view::messages::ChartMessages;

use crate::desk::{
    Desk, Pixels, Shown, activated, all, apart, chart, chart_mut, click_at, code, everything,
    fixed, has_current, heard, id, in_window, index, index_mut, lines, named, near, numbered,
    pairs, pixels, plot, plot_origin, press_and_hear, push_button, reach, run, series, small,
    texts, tooltip, x_at, y_at,
};
use crate::support::{click, press, settle, type_text};

// --- Trends ---

fn of(values: &[Option<f64>]) -> Series {
    series("a", Mark::Line, run(values))
}

fn trend(of: &Series, trend: Trend) -> Result<Series, ModelError> {
    Series::trend(id("trend"), "Trend", of, trend)
}

fn present(series: &Series) -> Vec<(f64, f64)> {
    let all = (0..series.samples.len()).filter_map(|at| series.samples.get(at));
    all.filter_map(|s| Some((s.x, s.y?))).collect()
}

/// `NOT-001`, J2: the line with the least squares, as computed by hand.
#[test]
fn not001_a_linear_trend_as_computed_by_hand() {
    let line = trend(
        &of(&[Some(1.0), Some(3.0), None, Some(2.0), Some(6.0)]),
        Trend::Linear,
    )
    .unwrap();
    // Places 0, 1, 3, 4 with mean 2; values 1, 3, 2, 6 with mean 3.
    // Products -2 * -2 + -1 * 0 + 1 * -1 + 2 * 3 = 9, squares 4 + 1 + 1 + 4 = 10: slope 0.9, 1.2 at 0.
    let found = present(&line);
    for (x, y) in [(0.0, 1.2), (1.0, 2.1), (3.0, 3.9), (4.0, 4.8)] {
        let at = found
            .iter()
            .find(|p| (p.0 - x).abs() < 1e-9)
            .unwrap_or_else(|| panic!("no value at {x}: {found:?}"));
        near(at.1, y, 1e-6);
    }
}

/// `NOT-002`: a running mean as computed by hand, with gaps where a value is missing.
#[test]
fn not002_a_running_mean_as_computed_by_hand() {
    let values = [
        Some(1.0),
        Some(2.0),
        Some(6.0),
        None,
        Some(4.0),
        Some(5.0),
        Some(9.0),
        Some(1.0),
    ];
    let found = present(&trend(&of(&values), Trend::Average(3)).unwrap());
    // (1 + 2 + 6) / 3 = 3, (4 + 5 + 9) / 3 = 6, (5 + 9 + 1) / 3 = 5; the three around the gap have none.
    let by_hand = [(2.0, 3.0), (6.0, 6.0), (7.0, 5.0)];
    assert_eq!(found.len(), 3, "{found:?}");
    for (found, by_hand) in found.iter().zip(by_hand) {
        near(found.0, by_hand.0, 1e-9);
        near(found.1, by_hand.1, 1e-6);
    }
}

/// `NOT-003`: a trend has the color of its series and a pattern of its own.
#[test]
fn not003_a_trend_looks_like_its_series_with_another_pattern() {
    let other = series("other", Mark::Line, all(&[9.0, 9.0, 9.0, 9.0]));
    let values = series("a", Mark::Line, all(&[1.0, 2.0, 4.0, 3.0]));
    for kind in [Trend::Linear, Trend::Average(2)] {
        let line = trend(&values, kind).unwrap();
        let rt = Desk::spec(
            numbered()
                .series(other.clone())
                .series(values.clone())
                .series(line),
        )
        .open();
        let strokes: Vec<_> = plot(&rt)
            .scene()
            .primitives()
            .iter()
            .filter_map(|s| match s {
                Primitive::Polyline { role, pattern, .. } => Some((*role, *pattern)),
                _ => None,
            })
            .collect();
        let roles: Vec<_> = lines(plot(&rt)).iter().map(|l| l.0).collect();
        assert_eq!(strokes.len(), 3, "{roles:?}");
        assert!(
            strokes[1].0 == strokes[2].0 && strokes[0].0 != strokes[1].0,
            "{strokes:?}"
        );
        assert!(strokes[1].1 != strokes[2].1, "{strokes:?}");
    }
}

/// `NOT-004`: slope, middle and explained part of the spread.
#[test]
fn not004_the_fit_as_computed_by_hand() {
    let fit = LinearFit::of(&all(&[1.0, 3.0, 2.0, 6.0])).unwrap();
    // Places 0 to 3 with mean 1.5, values with mean 3: 3 + 0 - 0.5 + 4.5 = 7 by 5 is 1.4.
    near(fit.slope, 1.4, 1e-6);
    near(fit.at(1.5), 3.0, 1e-6);
    near(fit.at(0.0), 0.9, 1e-6);
    // The spread is 4 + 0 + 1 + 9 = 14, the line explains 1.4 * 7 = 9.8 of it.
    near(fit.r2, 0.7, 1e-6);
    assert!(LinearFit::of(&all(&[1.0])).is_none());
    assert!(LinearFit::of(&run(&[Some(1.0), None])).is_none());
}

/// `NOT-005`: what has no trend is refused.
#[test]
fn not005_impossible_trends_are_refused() {
    let long = of(&[Some(1.0); 1001]);
    assert_eq!(
        code(trend(&of(&[Some(1.0)]), Trend::Linear)),
        "invalid_domain"
    );
    assert_eq!(
        code(trend(&of(&[Some(1.0), None]), Trend::Linear)),
        "invalid_domain"
    );
    assert_eq!(
        code(trend(
            &series("a", Mark::Points, pairs(&[(2.0, 1.0), (2.0, 4.0)])),
            Trend::Linear
        )),
        "invalid_domain"
    );
    assert_eq!(code(trend(&long, Trend::Average(0))), "invalid_domain");
    assert_eq!(code(trend(&long, Trend::Average(1001))), "invalid_domain");
    assert_eq!(code(trend(&long, Trend::Average(1000))), "no error");
    let samples = [0.0, 1.0, 2.0].map(|x| BandSample {
        x,
        range: Some((1.0, 2.0)),
    });
    let band = Series::band(id("band"), "Band", &samples);
    assert_eq!(code(trend(&band, Trend::Linear)), "invalid_domain");
    assert_eq!(code(trend(&band, Trend::Average(2))), "invalid_domain");
}

// --- Notes ---

const VALUES: [f64; 6] = [20.0, 24.0, 71.0, 33.0, 28.0, 30.0];

fn requests(values: &[f64]) -> ChartSpec {
    numbered().series(series("requests", Mark::Line, all(values)))
}

fn note(name: &str, x: f64, text: &str) -> ChartNote {
    ChartNote::new(id(name), id("requests"), x, text)
}

fn with_notes(notes: Vec<ChartNote>) -> Desk {
    let mut state = ChartState::new("c", requests(&VALUES)).unwrap();
    state.set_notes(notes).unwrap();
    Desk::new(Shown::Core(Box::new(state)))
}

fn in_a_field(rt: &Runtime<Desk>) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.focused && e.role.contains("text"))
}

/// Goes to the third value, the peak, and begins a note.
fn begun() -> Runtime<Desk> {
    let mut rt = Desk::spec(requests(&VALUES)).editing().open();
    reach(&mut rt, has_current);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    rt.state.core.clear();
    click(&mut rt, "c/toolbar/note");
    rt
}

/// `NOT-010`, J1: a tool begins a note on the current value; Enter adds it, and the host gets it.
#[test]
fn not010_enter_adds_a_note() {
    let mut rt = begun();
    assert!(in_a_field(&rt), "the focus is not in a field");
    heard(&mut rt);
    type_text(&mut rt, "Campaign");
    press(&mut rt, Key::Enter);
    let notes = chart(&rt.state).notes();
    assert_eq!(notes.len(), 1);
    assert_eq!(
        (notes[0].series.as_str(), notes[0].text.as_str()),
        ("requests", "Campaign")
    );
    near(notes[0].x, 2.0, 1e-9);
    let added: Vec<_> = rt
        .state
        .core
        .iter()
        .filter(|(_, e)| matches!(e, ChartEvent::NoteAdded(_)))
        .collect();
    assert_eq!(added.len(), 1);
    assert!(
        matches!(added[0], (_, ChartEvent::NoteAdded(n)) if n.text == "Campaign" && n.series.as_str() == "requests")
    );
    assert!(
        heard(&mut rt).contains(&fixed(&ChartMessages::default().note_added)),
        "a new note is announced"
    );
}

/// `NOT-010`: the button adds the note too, and an empty text adds nothing.
#[test]
fn not010_the_button_adds_and_an_empty_text_does_not() {
    let mut rt = begun();
    type_text(&mut rt, "By button");
    push_button(&mut rt, &ChartMessages::default().note_add);
    assert_eq!(chart(&rt.state).notes().len(), 1);
    for empty in ["", "   "] {
        let mut rt = begun();
        type_text(&mut rt, empty);
        press(&mut rt, Key::Enter);
        assert!(chart(&rt.state).notes().is_empty());
        assert!(
            !rt.state
                .core
                .iter()
                .any(|(_, e)| matches!(e, ChartEvent::NoteAdded(_)))
        );
    }
}

/// The name of the button that deletes the first note.
fn deleting(rt: &Runtime<Desk>) -> Option<String> {
    let word = fixed(&ChartMessages::default().note_delete);
    let all = rt.elements().into_iter().filter(|e| e.role == "button");
    all.filter_map(|e| e.accessible_name)
        .find(|name| name.contains(&word))
}

/// `NOT-011`: Escape leaves the new note and gives the focus back to the chart.
#[test]
fn not011_escape_leaves_the_note() {
    let mut rt = begun();
    type_text(&mut rt, "Never mind");
    press(&mut rt, Key::Escape);
    assert!(chart(&rt.state).notes().is_empty() && !in_a_field(&rt));
    // The chart has the focus: Enter reports the current value.
    assert_eq!(activated(&mut rt), ("requests".to_owned(), 2));
}

/// `NOT-011`: each note has a button that deletes it, by keyboard too; the host gets its identity.
#[test]
fn not011_a_button_deletes_a_note() {
    let mut rt = with_notes(vec![
        note("n1", 2.0, "Campaign"),
        note("n2", 4.0, "Holiday"),
    ])
    .editing()
    .open();
    let name = deleting(&rt).expect("a button that deletes the note");
    for _ in 0..40 {
        press(&mut rt, Key::Tab);
        if rt
            .elements()
            .iter()
            .any(|e| e.focused && e.accessible_name.as_ref() == Some(&name))
        {
            break;
        }
    }
    heard(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(chart(&rt.state).notes().len(), 1);
    let gone = if chart(&rt.state).notes()[0].id.as_str() == "n1" {
        "n2"
    } else {
        "n1"
    };
    assert!(
        matches!(rt.state.core.as_slice(), [(_, ChartEvent::NoteRemoved(n))] if n.as_str() == gone),
        "{:?}",
        rt.state.core
    );
    assert!(
        heard(&mut rt).contains(&fixed(&ChartMessages::default().note_deleted)),
        "a deleted note is announced"
    );
}

/// `NOT-012`: without editing notes are shown and cannot be changed.
#[test]
fn not012_notes_are_read_only_without_editing() {
    let mut rt = with_notes(vec![note("n1", 2.0, "Campaign")]).open();
    assert!(texts(&rt).iter().any(|t| t.contains("Campaign")));
    assert!(deleting(&rt).is_none());
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("c/toolbar/note"))
    );
    let fields = crate::support::names(&mut rt, "textbox");
    assert!(fields.is_empty(), "{fields:?}");
}

/// `NOT-013`: each bad list of notes has its error, and the limits hold exactly.
#[test]
fn not013_bad_notes_are_refused() {
    let set = |notes: Vec<ChartNote>| {
        let mut state = ChartState::new("c", requests(&VALUES)).unwrap();
        code(state.set_notes(notes))
    };
    let many = |count: u16| {
        (0..count)
            .map(|at| note(&format!("n{at}"), 1.0, "Text"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        set(vec![note("n", 1.0, "A"), note("n", 2.0, "B")]),
        "duplicate_id"
    );
    assert_eq!(set(vec![note("n", f64::NAN, "A")]), "non_finite");
    assert_eq!(set(vec![note("n", f64::INFINITY, "A")]), "non_finite");
    assert_eq!(
        (set(many(200)), set(many(201))),
        ("no error", "invalid_domain")
    );
    // Characters, not bytes: each of these has two bytes.
    assert_eq!(set(vec![note("n", 1.0, &"ü".repeat(500))]), "no error");
    assert_eq!(
        set(vec![note("n", 1.0, &"u".repeat(501))]),
        "invalid_domain"
    );
}

/// How many pixels around the value at this place differ between two pictures.
fn changed_at(rt: &Runtime<Desk>, a: &Pixels, b: &Pixels, x: f64, y: f64) -> usize {
    let at = in_window(rt, [small(x_at(plot(rt), x)), small(y_at(plot(rt), y))]);
    let around = (-22_i8..=22)
        .flat_map(|dx| (-22_i8..=22).map(move |dy| (at.0 + f32::from(dx), at.1 + f32::from(dy))));
    around.filter(|p| apart(a.at(*p), b.at(*p)) > 30).count()
}

/// `NOT-014`, `NOT-015`: a sign at the value, a line in the list; a note without a value has no sign.
#[test]
fn not014_a_note_has_a_sign_and_a_line() {
    // The same text, so that the list has the same size.
    let mut with = with_notes(vec![note("n1", 2.0, "Campaign")]).open();
    let mut without = with_notes(vec![note("n1", 99.0, "Campaign")]).open();
    let mut between = with_notes(vec![note("n1", 3.5, "Campaign")]).open();
    assert_eq!(plot(&with).scene().size(), plot(&without).scene().size());
    let (a, b, c) = (
        pixels(&mut with),
        pixels(&mut without),
        pixels(&mut between),
    );
    assert!(
        changed_at(&with, &a, &b, 2.0, 71.0) > 60,
        "no sign at the value"
    );
    for (x, y) in VALUES
        .iter()
        .zip(0_u8..)
        .map(|(y, x)| (f64::from(x), *y))
        .chain([(3.5, 30.5)])
    {
        assert_eq!(
            changed_at(&without, &b, &c, x, y),
            0,
            "a sign at {x} without a value"
        );
    }
    for rt in [&without, &between] {
        assert!(
            texts(rt).iter().any(|t| t.contains("Campaign")),
            "the note stays in the list"
        );
    }

    // The line in the list: what stands at the height of the text of the note.
    let all = with.elements();
    let campaign = all
        .iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains("Campaign")))
        .unwrap()
        .rect;
    let height = campaign[1] + campaign[3] / 2.0;
    let line: Vec<_> = all
        .iter()
        .filter(|e| e.rect[1] <= height && e.rect[1] + e.rect[3] >= height)
        .filter_map(|e| e.text.clone())
        .collect();
    let line = line.join("\n");
    assert!(line.contains("Requests"), "no series in {line}");
    let found = crate::plane::numbers(&line);
    for (part, number) in [("number", 1.0), ("place", 2.0)] {
        assert!(found.contains(&number), "no {part} in {line}");
    }
    reach(&mut with, has_current);
    press(&mut with, Key::Right);
    assert!(!tooltip(&with).contains("Campaign"));
    let said = press_and_hear(&mut with, Key::Right);
    assert!(said.contains("Campaign"), "{said}");
    assert!(tooltip(&with).contains("Campaign"), "{}", tooltip(&with));
}

/// `NOT-030`: markup, links and code in a note are shown as they are written.
#[test]
fn not030_the_text_of_a_note_is_no_markup() {
    for text in [
        "**Peak** of the _day_",
        "<b>Peak</b>",
        "[Peak](https://example.com)",
        "`Peak`",
        "# Peak",
    ] {
        let mut rt = with_notes(vec![note("n1", 1.0, text)]).open();
        assert!(
            texts(&rt).iter().any(|t| t.contains(text)),
            "{text} is not in {:?}",
            texts(&rt)
        );
        assert!(
            !rt.elements().iter().any(|e| e.role == "link"),
            "{text} makes a link"
        );
        reach(&mut rt, has_current);
        press(&mut rt, Key::Right);
        assert!(tooltip(&rt).contains(text), "{}", tooltip(&rt));
    }
}

/// `NOT-016`: new data while a note is written: it stays on its value, or the field closes.
#[test]
fn not016_data_change_while_a_note_is_written() {
    let mut rt = begun();
    type_text(&mut rt, "Peak");
    // Two earlier values are gone, so the value at 2 is now the first.
    let moved = numbered().series(series(
        "requests",
        Mark::Line,
        pairs(&[(2.0, 71.0), (3.0, 33.0), (4.0, 28.0)]),
    ));
    chart_mut(&mut rt.state).set_spec(moved).unwrap();
    settle(&mut rt);
    assert!(in_a_field(&rt), "the field stays open");
    press(&mut rt, Key::Enter);
    assert_eq!(chart(&rt.state).notes().len(), 1);
    near(chart(&rt.state).notes()[0].x, 2.0, 1e-9);

    let mut rt = begun();
    type_text(&mut rt, "Peak");
    let gone = numbered().series(series(
        "requests",
        Mark::Line,
        pairs(&[(0.0, 20.0), (1.0, 24.0), (3.0, 33.0)]),
    ));
    chart_mut(&mut rt.state).set_spec(gone).unwrap();
    settle(&mut rt);
    assert!(!in_a_field(&rt), "the field closes");
    press(&mut rt, Key::Enter);
    assert!(chart(&rt.state).notes().is_empty());
    assert!(
        !rt.state
            .core
            .iter()
            .any(|(_, e)| matches!(e, ChartEvent::NoteAdded(_)))
    );
}

/// J1: a lead writes at a peak by keyboard alone, and a colleague reads it.
#[test]
fn not_j1_campaign() {
    let mut rt = Desk::spec(requests(&VALUES)).editing().open();
    reach(&mut rt, has_current);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    for _ in 0..40 {
        if rt
            .elements()
            .iter()
            .any(|e| e.focused && e.key.as_deref() == Some("c/toolbar/note"))
        {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "Press release");
    press(&mut rt, Key::Enter);
    let notes = chart(&rt.state).notes().to_vec();
    assert_eq!(notes.len(), 1);
    let mut colleague = with_notes(notes).open();
    assert!(everything(&mut colleague).contains("Press release"));
    reach(&mut colleague, has_current);
    press(&mut colleague, Key::Right);
    assert!(press_and_hear(&mut colleague, Key::Right).contains("Press release"));
}

// --- Index chart ---

fn regions() -> ChartSpec {
    numbered()
        .series(series(
            "north",
            Mark::Line,
            all(&[200.0, 250.0, 300.0, 150.0]),
        ))
        .series(series("south", Mark::Line, all(&[10.0, 8.0, 12.0, 16.0])))
}

fn indexed(spec: ChartSpec, start: f64) -> Desk {
    Desk::new(Shown::Index(Box::new(
        IndexState::new("c", spec, start, "Since the fair").unwrap(),
    )))
}

fn changes(state: &IndexState, at: f64, wanted: [f64; 2]) {
    let values = state.chart().values_at(at);
    assert_eq!(values.len(), 2);
    for (value, wanted) in values.iter().zip(wanted) {
        near(value.sample.unwrap().y.unwrap(), wanted, 1e-6);
    }
}

fn starts(rt: &Runtime<Desk>) -> Vec<f64> {
    let start = |e: &IndexEvent| match e {
        IndexEvent::StartChanged(x) => Some(*x),
        _ => None,
    };
    rt.state.index.iter().filter_map(start).collect()
}

/// `NOT-020`, J3: each line shows the change since the start, as computed by hand.
#[test]
fn not020_changes_as_computed_by_hand() {
    let mut rt = indexed(regions(), 1.0).open();
    let state = index(&rt.state);
    // To 250: 200 is -20 %, 300 is +20 %, 150 is -40 %. To 8: 10 is +25 %, 12 is +50 %, 16 is +100 %.
    for (x, wanted) in [
        (0.0, [-20.0, 25.0]),
        (1.0, [0.0, 0.0]),
        (2.0, [20.0, 50.0]),
        (3.0, [-40.0, 100.0]),
    ] {
        changes(state, x, wanted);
    }
    near(state.start(), 1.0, 1e-9);
    assert!(everything(&mut rt).contains("Since the fair"));
}

/// `NOT-020`: a line stands at the start, and the label of the host stands at it.
#[test]
fn not020_a_line_with_the_label_stands_at_the_start() {
    let mut rt = indexed(regions(), 1.0).open();
    let plot = index(&rt.state).chart().plot();
    let origin = plot_origin(&rt, "c", plot);
    let (start, other) = (
        origin.0 + small(x_at(plot, 1.0)),
        origin.0 + small(x_at(plot, 2.0)),
    );
    let height = plot.scene().size().1;
    let label = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.text
                .as_deref()
                .is_some_and(|t| t.contains("Since the fair"))
        })
        .expect("the label of the host")
        .rect;
    assert!(
        label[0] - 16.0 <= start && start <= label[0] + label[2] + 16.0,
        "the label is at {label:?}, the start at {start}"
    );
    let drawn = pixels(&mut rt);
    // How strong a column of the picture is against the places beside it, without the series.
    let strength = |x: f32| -> u32 {
        (20_u16..)
            .map(f32::from)
            .take_while(|y| *y < height - 40.0)
            .map(|y| {
                let at = |dx: f32| drawn.at((x + dx, origin.1 + y));
                let most = [-1.0, 0.0, 1.0]
                    .map(|dx| apart(at(dx), at(6.0)))
                    .into_iter();
                most.max().unwrap()
            })
            .sum()
    };
    assert!(
        f64::from(strength(start)) > f64::from(strength(other)) * 1.2,
        "no line at the start: {} there, {} at another place",
        strength(start),
        strength(other)
    );
}

fn has_value(s: &Desk) -> bool {
    index(s).chart().plot().current().is_some()
}

/// `NOT-021`, J3: a press on a value and Enter on the current one make its place the start.
#[test]
fn not021_a_press_or_enter_sets_the_start() {
    let mut rt = indexed(regions(), 0.0).open();
    let plot = index(&rt.state).chart().plot();
    let (left, top) = plot_origin(&rt, "c", plot);
    // North is at +50 % at the place 2.
    let at = (left + small(x_at(plot, 2.0)), top + small(y_at(plot, 50.0)));
    click_at(&mut rt, at);
    assert_eq!(starts(&rt), [2.0]);
    changes(index(&rt.state), 2.0, [0.0, 0.0]);
    near(index(&rt.state).start(), 2.0, 1e-9);

    let mut rt = indexed(regions(), 0.0).open();
    reach(&mut rt, has_value);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(starts(&rt), [1.0]);
    changes(index(&rt.state), 3.0, [-40.0, 100.0]);
}

/// `NOT-022`: the value at the start is the last one at or before it, or else the first after it.
#[test]
fn not022_the_value_at_the_start() {
    let spec = numbered()
        .series(series(
            "north",
            Mark::Line,
            run(&[None, Some(100.0), None, Some(300.0)]),
        ))
        .series(series(
            "south",
            Mark::Line,
            run(&[None, None, None, Some(50.0)]),
        ));
    let state = IndexState::new("c", spec, 2.0, "Start").unwrap();
    // North has 100 before the start, so 300 is +200 %; south has nothing before, so 50 is the base.
    changes(&state, 3.0, [200.0, 0.0]);
}

/// `NOT-023`: what has no index is refused, and then nothing changes.
#[test]
fn not023_other_charts_are_refused() {
    let of = |spec: ChartSpec, start: f64| code(IndexState::new("c", spec, start, "Start"));
    assert_eq!(of(regions(), 0.0), "no error");
    assert_eq!(
        of(
            regions().series(series("bars", Mark::Bars, all(&[1.0; 4]))),
            0.0
        ),
        "invalid_domain"
    );
    assert_eq!(
        of(
            regions().series(series("points", Mark::Points, all(&[1.0; 4]))),
            0.0
        ),
        "invalid_domain"
    );
    let log = ChartSpec::new(
        "Chart",
        AxisSpec::new("", AxisKind::Linear),
        AxisSpec::new("", AxisKind::Log),
    );
    assert_eq!(
        of(log.series(series("a", Mark::Line, all(&[1.0, 2.0]))), 0.0),
        "invalid_domain"
    );
    for bad in [0.0, -5.0] {
        let spec = || numbered().series(series("a", Mark::Line, all(&[10.0, bad, 20.0])));
        assert_eq!(of(spec(), 1.0), "invalid_domain");
        let mut state = IndexState::new("c", spec(), 0.0, "Start").unwrap();
        assert_eq!(code(state.set_start(1.0)), "invalid_domain");
        near(state.start(), 0.0, 1e-9);
        near(
            state.chart().values_at(2.0)[0].sample.unwrap().y.unwrap(),
            100.0,
            1e-6,
        );
        assert_eq!(
            code(state.set_spec(named(&["A"]).series(series("a", Mark::Bars, all(&[1.0]))))),
            "invalid_domain"
        );
        near(
            state.chart().values_at(2.0)[0].sample.unwrap().y.unwrap(),
            100.0,
            1e-6,
        );
    }
}

/// `NOT-023`: if the user chose a start that cannot be one, the reason is announced.
#[test]
fn not023_the_reason_is_announced() {
    let mut rt = indexed(
        numbered().series(series("a", Mark::Line, all(&[10.0, -5.0, 20.0]))),
        0.0,
    )
    .open();
    reach(&mut rt, has_value);
    press(&mut rt, Key::Right);
    let said = press_and_hear(&mut rt, Key::Enter);
    assert!(
        said.contains(&fixed(&ChartMessages::default().index_refused)),
        "{said}"
    );
    assert!(starts(&rt).is_empty());
    near(index(&rt.state).start(), 0.0, 1e-9);
}

fn window(rt: &Runtime<Desk>) -> Window {
    index(&rt.state).chart().plot().viewport().x
}

/// `NOT-024`: new values are shown whole; a window of the user stays while it has some of them.
#[test]
fn not024_new_values_are_shown() {
    let longer = |from: u16| {
        let values: Vec<_> = (from..from + 9)
            .map(|x| (f64::from(x), 100.0 + f64::from(x)))
            .collect();
        numbered().series(series("north", Mark::Line, pairs(&values)))
    };
    let mut rt = indexed(longer(0), 0.0).open();
    index_mut(&mut rt.state).set_spec(longer(3)).unwrap();
    settle(&mut rt);
    assert!(
        window(&rt).start() <= 3.0 && window(&rt).end() >= 11.0,
        "{:?}",
        window(&rt)
    );
    assert!(window(&rt).start() > 1.0, "{:?}", window(&rt));

    // The user zooms: the middle of 3 to 11 stays.
    click(&mut rt, "c/toolbar/zoom-in");
    let chosen = window(&rt);
    index_mut(&mut rt.state).set_spec(longer(5)).unwrap();
    settle(&mut rt);
    assert_eq!(window(&rt), chosen);
    index_mut(&mut rt.state).set_spec(longer(100)).unwrap();
    settle(&mut rt);
    assert!(
        window(&rt).start() <= 100.0 && window(&rt).end() >= 108.0,
        "{:?}",
        window(&rt)
    );
}

/// J2: an analyst sees the trend rise and the last week above the running mean.
#[test]
fn not_j2_direction() {
    let values = of(&[
        Some(10.0),
        Some(12.0),
        Some(11.0),
        Some(15.0),
        Some(14.0),
        Some(19.0),
    ]);
    let line = Series::trend(id("line"), "Direction", &values, Trend::Linear).unwrap();
    let mean = Series::trend(id("mean"), "Mean", &values, Trend::Average(3)).unwrap();
    let rising = present(&line);
    assert!(rising.windows(2).all(|two| two[1].1 > two[0].1));
    let mut rt = Desk::spec(numbered().series(values).series(line).series(mean)).open();
    reach(&mut rt, has_current);
    press(&mut rt, Key::End);
    // The mean of the last three is (15 + 14 + 19) / 3 = 16.
    let said = tooltip(&rt);
    assert!(
        said.contains("19") && said.contains("16") && said.contains("Direction"),
        "{said}"
    );
}

/// J3: a lead compares a large and a small region since a day of their choice.
#[test]
fn not_j3_regions() {
    let mut rt = indexed(regions(), 0.0).open();
    reach(&mut rt, has_value);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    heard(&mut rt);
    let said = press_and_hear(&mut rt, Key::Right);
    // 300 is 20 % more than 250.
    assert!(said.contains("20"), "{said}");
}
