//! The conditions, the saved views and the actions on many rows (`filter-groups`, `saved-views`,
//! `bulk-actions`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "data-grid")]

#[path = "support/table.rs"]
#[allow(dead_code)]
mod table;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    BulkPlan, CellChange, CellValue, ColumnView, Condition, ConditionGroup, Decimal, Filter,
    FilterSpec, Join, SavedView, ViewConfig, ViewList,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{
    BulkAction, BulkBar, DataGridEvent, FilterBar, FilterBuilder, SavedViewEvent, SavedViews,
};
use table::{App, PLAIN, app, click, command, ids, picture, press, says, settle, shown};

/// A host with everything around its table.
struct Host {
    app: App,
    views: ViewList,
    told: Vec<SavedViewEvent>,
    done: Vec<BulkPlan>,
    /// Whether the host names each row that goes twice.
    twice: bool,
}

fn host(app: App) -> Host {
    Host {
        app,
        views: ViewList::default(),
        told: Vec::new(),
        done: Vec::new(),
        twice: false,
    }
}

impl Host {
    /// What a host does with the list of its views.
    fn keep(&mut self, event: SavedViewEvent) {
        match event.clone() {
            SavedViewEvent::Added { name, config } => {
                let id = Id::new(format!("own-{}", self.views.views().len()));
                let view = SavedView {
                    id: id.clone(),
                    name,
                    config,
                    fixed: false,
                };
                self.views.add(view).unwrap();
                self.app.grid.set_view(Some(id));
            }
            SavedViewEvent::Replaced { id, config } => assert!(self.views.replace(&id, config)),
            SavedViewEvent::Renamed { id, name } => assert!(self.views.rename(&id, name)),
            SavedViewEvent::Removed(id) => assert!(self.views.remove(&id).is_some()),
            _ => {}
        }
        self.told.push(event);
    }
}

fn plan(host: &Host, action: &Id, rows: &[Id]) -> BulkPlan {
    let mut plan = BulkPlan::new(action.clone(), rows.to_vec());
    for id in rows {
        let row = host.app.rows.0.iter().find(|r| r.id == *id).unwrap();
        if row.values[1].is_missing() {
            plan.leave_out(id.clone(), "It has no amount");
        } else if action.as_str() == "delete" {
            let times = 1 + usize::from(host.twice);
            plan.removed.extend(vec![id.clone(); times]);
        } else {
            plan.changes.push(CellChange {
                row: id.clone(),
                column: Id::new("c1"),
                before: row.values[1].clone(),
                after: CellValue::Integer(0),
            });
        }
    }
    plan
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let kit: Kit = table::kit(&host.app);
    let event = |h: &mut Host, event: DataGridEvent, _: &mut _| h.app.events.push(event);
    let mut layer = Vec::new();
    let views = SavedViews::new(
        |h: &Host| &h.app.grid,
        |h: &mut Host| &mut h.app.grid,
        |h: &Host| &h.app.rows,
        |h: &Host| &h.views,
    )
    .on_event(event)
    .on_view(|h: &mut Host, event, _| h.keep(event))
    .build(host, &kit);
    let builder = FilterBuilder::new(
        |h: &Host| &h.app.grid,
        |h: &mut Host| &mut h.app.grid,
        |h: &Host| &h.app.rows,
    )
    .on_event(event)
    .build(host, &kit, &mut layer);
    let bar = FilterBar::new(
        |h: &Host| &h.app.grid,
        |h: &mut Host| &mut h.app.grid,
        |h: &Host| &h.app.rows,
    )
    .on_event(event)
    .build(host, &kit);
    let bulk = BulkBar::new(
        |h: &Host| &h.app.grid,
        |h: &mut Host| &mut h.app.grid,
        |h: &Host| &h.app.rows,
        plan,
        |h: &mut Host, plan, _| {
            h.app.apply(&plan.changes);
            h.done.push(plan);
        },
    )
    .actions([
        BulkAction::new("empty", "Set to zero"),
        BulkAction::new("delete", "Delete").danger(),
    ])
    .on_event(event)
    .build(host, &kit);
    let grid = rune_kit_extended::view::grid::DataGrid::new(
        "Tasks",
        |h: &Host| &h.app.grid,
        |h: &mut Host| &mut h.app.grid,
        |h: &Host| &h.app.rows,
    )
    .on_event(event)
    .build(host, &kit);
    let page = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(16.0)
        .padding(12.0)
        .fill(kit.c.bg_base)
        .children([
            views,
            bar,
            builder,
            bulk,
            col().grow(1.0).min_h(0.0).self_stretch().child(grid),
        ]);
    col().w_full().h_full().child(page).children(layer)
}

fn run(host: Host) -> Runtime<Host> {
    let size = host.app.size;
    let mut rt = Runtime::new(host, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn tall(mut app: App) -> App {
    app.size = (760.0, 900.0);
    app
}

/// Opens a list and chooses from it.
fn choose(rt: &mut Runtime<Host>, key: &str, option: &str) {
    click(rt, &format!("{key}-trigger"));
    click(rt, &format!("{key}-option-{option}"));
}

fn write(rt: &mut Runtime<Host>, key: &str, words: &str) {
    click(rt, key);
    press(rt, Key::Text(words.into()), PLAIN);
}

fn condition(rt: &Runtime<Host>) -> &ConditionGroup {
    &rt.state.app.grid.config().condition
}

fn test(column: &str, filter: Filter) -> Condition {
    Condition::Test(FilterSpec {
        column: Id::new(column),
        filter,
    })
}

#[test]
fn flg020_conditions_are_built_and_say_what_they_do() {
    let mut rt = run(host(tall(app(|g| g))));
    assert!(says(&mut rt, "No conditions: every row is shown"));
    click(&mut rt, "grid/conditions/0/add");
    assert!(says(&mut rt, "Has no effect yet: enter a value"));
    assert!(condition(&rt).is_empty() && rt.state.app.events.is_empty());
    // The column gives its comparisons.
    choose(&mut rt, "grid/conditions/1/column", "c1");
    write(&mut rt, "grid/conditions/1/value", "ten");
    assert!(says(&mut rt, "The column has no such value"));
    press(&mut rt, Key::Command('a'), table::command());
    press(&mut rt, Key::Text("10".into()), PLAIN);
    assert!(says(&mut rt, "Amount is at least 10"));
    assert!(says(&mut rt, "2 of 6 rows") && says(&mut rt, "Shows 2 of 6 rows"));
    assert!(shown(&rt, "b") && !shown(&rt, "e"));
    let last = rt.state.app.events.last();
    assert!(
        matches!(last, Some(DataGridEvent::ConfigChanged(c)) if c == rt.state.app.grid.config())
    );

    click(&mut rt, "grid/conditions/0/add");
    write(&mut rt, "grid/conditions/2/value", "test");
    assert!(says(&mut rt, "Shows 0 of 6 rows"));
    choose(&mut rt, "grid/conditions/0/join", "any");
    assert_eq!(condition(&rt).join, Join::Any);
    assert!(says(&mut rt, "Shows 3 of 6 rows"));
    assert!(says(&mut rt, "Amount is at least 10 or Name contains test"));
    choose(&mut rt, "grid/conditions/2/operator", "missing");
    assert!(rt.find("grid/conditions/2/value").is_none());
    click(&mut rt, "grid/conditions/2/remove");
    assert_eq!(condition(&rt).parts.len(), 1);
    assert_eq!(rt.presented_focus_key(), Some("grid/conditions/0/add"));
    click(&mut rt, "grid/clear");
    assert!(condition(&rt).is_empty() && rt.find("grid/conditions/1/value").is_none());
}

#[test]
fn flg021_a_group_joins_the_other_way() {
    let mut rt = run(host(tall(app(|g| g))));
    click(&mut rt, "grid/conditions/0/add");
    choose(&mut rt, "grid/conditions/1/operator", "present");
    click(&mut rt, "grid/conditions/0/add-group");
    assert_eq!(rt.presented_focus_key(), Some("grid/conditions/2/add"));
    for (id, value) in [(3, "plan"), (4, "code")] {
        click(&mut rt, "grid/conditions/2/add");
        write(&mut rt, &format!("grid/conditions/{id}/value"), value);
    }
    let words = "Name is not empty and (Name contains plan or Name contains code)";
    assert!(says(&mut rt, words));
    assert!(shown(&rt, "a") && shown(&rt, "e") && !shown(&rt, "b"));
    picture(&mut rt, (760, 900), "conditions.png");
    click(&mut rt, "grid/conditions/2/remove");
    assert_eq!(condition(&rt).parts.len(), 1);
}

#[test]
fn flg022_conditions_work_by_keyboard() {
    let mut rt = run(host(tall(app(|g| g))));
    for _ in 0..12 {
        if rt.presented_focus_key() != Some("grid/conditions/0/add") {
            press(&mut rt, Key::Tab, PLAIN);
        }
    }
    press(&mut rt, Key::Enter, PLAIN);
    assert_eq!(
        rt.presented_focus_key(),
        Some("grid/conditions/1/column-trigger")
    );
    press(&mut rt, Key::Enter, PLAIN);
    press(&mut rt, Key::Down, PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    press(&mut rt, Key::Tab, PLAIN);
    assert_eq!(
        rt.presented_focus_key(),
        Some("grid/conditions/1/operator-trigger")
    );
    press(&mut rt, Key::Tab, PLAIN);
    press(&mut rt, Key::Text("5".into()), PLAIN);
    assert!(says(&mut rt, "Amount is at least 5"));
}

fn views() -> ViewList {
    let mut all = ViewConfig::default();
    let mut large = ViewConfig::default();
    let ten = Filter::AtLeast(CellValue::Integer(10));
    large.condition = ConditionGroup::all([test("c1", ten)]);
    all.search.clear();
    let view = |id: &str, name: &str, config, fixed| SavedView {
        id: Id::new(id),
        name: name.into(),
        config,
        fixed,
    };
    ViewList::new(vec![
        view("all", "All tasks", all, true),
        view("large", "Large amounts", large, false),
    ])
    .unwrap()
}

#[test]
fn svv010_views_are_chosen_changed_and_saved() {
    let mut start = host(tall(app(|g| g)));
    start.views = views();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/large");
    assert_eq!(rt.state.told, [SavedViewEvent::Chosen(Id::new("large"))]);
    assert_eq!(rt.state.app.grid.view(), Some(&Id::new("large")));
    assert!(
        says(&mut rt, "Shows 2 of 6 rows"),
        "the conditions come too"
    );
    assert!(rt.find("grid/views/replace").is_none());

    write(&mut rt, "grid/search", "draft");
    assert!(says(&mut rt, "Large amounts, changed"));
    picture(&mut rt, (760, 900), "views.png");
    click(&mut rt, "grid/views/reset");
    assert!(rt.state.app.grid.config().search.is_empty());
    write(&mut rt, "grid/search", "draft");
    click(&mut rt, "grid/views/replace");
    let large = rt.state.views.get(&Id::new("large")).unwrap();
    assert_eq!(large.config.search, "draft");
    assert!(!says(&mut rt, "Large amounts, changed"));

    click(&mut rt, "grid/views/add");
    assert_eq!(rt.presented_focus_key(), Some("input"));
    press(&mut rt, Key::Enter, PLAIN);
    assert!(says(&mut rt, "Enter a name."));
    press(&mut rt, Key::Text("all TASKS".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert!(says(&mut rt, "Another view has this name."));
    press(&mut rt, Key::Text(" mine".into()), PLAIN);
    click(&mut rt, "grid/views/keep");
    assert_eq!(rt.state.views.views().len(), 3);
    assert_eq!(rt.state.views.views()[2].name, "all TASKS mine");
    assert_eq!(rt.state.app.grid.view(), Some(&Id::new("own-2")));
}

#[test]
fn svv011_views_are_renamed_and_removed_after_a_question() {
    let mut start = host(tall(app(|g| g)));
    start.views = views();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/all");
    assert!(rt.find("grid/views/remove").is_none(), "it is fixed");
    click(&mut rt, "grid/views/view/large");
    click(&mut rt, "grid/views/rename");
    press(&mut rt, Key::Text("!".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert!(rt.state.views.views()[1].name.contains('!'));
    click(&mut rt, "grid/views/remove");
    assert_eq!(rt.presented_focus_key(), Some("grid/views/cancel"));
    press(&mut rt, Key::Escape, PLAIN);
    assert_eq!(rt.state.views.views().len(), 2);
    click(&mut rt, "grid/views/remove");
    click(&mut rt, "grid/views/sure");
    assert_eq!(rt.state.views.views().len(), 1);
    assert_eq!(rt.state.app.grid.view(), None);
    assert!(!condition(&rt).is_empty(), "the table stays as it is");
}

#[test]
fn svv012_a_view_of_lost_columns_shows_what_is_left() {
    let mut start = host(tall(app(|g| g)));
    let mut config = ViewConfig {
        search: "draft".into(),
        ..ViewConfig::default()
    };
    config.group = ids(&["gone"]);
    let view = SavedView {
        id: Id::new("old"),
        name: "Old".into(),
        config,
        fixed: false,
    };
    start.views = ViewList::new(vec![view]).unwrap();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/old");
    assert_eq!(rt.state.app.grid.config().search, "draft");
    assert!(says(&mut rt, "columns that the table no longer has"));
    assert!(!says(&mut rt, "Old, changed"));
}

#[test]
fn svv013_escape_and_the_keyboard() {
    let mut start = host(tall(app(|g| g)));
    start.views = views();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/large");
    click(&mut rt, "grid/views/rename");
    press(&mut rt, Key::Text("!".into()), PLAIN);
    press(&mut rt, Key::Escape, PLAIN);
    assert!(rt.find("grid/views/name").is_none());
    assert_eq!(rt.state.views.views()[1].name, "Large amounts");
    assert_eq!(rt.presented_focus_key(), Some("grid/views/add"));
    // From there on with keys alone.
    press(&mut rt, Key::Enter, PLAIN);
    press(&mut rt, Key::Text("Mine".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert_eq!(rt.state.views.views()[2].name, "Mine");
}

#[test]
fn svv014_what_the_grid_cannot_do_is_no_change() {
    let mut start = host(tall(app(|g| g)));
    let mut wide = ViewConfig {
        search: "draft".into(),
        ..ViewConfig::default()
    };
    wide.columns = vec![ColumnView {
        id: Id::new("c0"),
        visible: true,
        width: 1.0e9,
        frozen: false,
    }];
    let newer = ViewConfig {
        schema_version: 99,
        ..ViewConfig::default()
    };
    let view = |id: &str, config| SavedView {
        id: Id::new(id),
        name: format!("View {id}"),
        config,
        fixed: false,
    };
    start.views = ViewList::new(vec![view("wide", wide), view("newer", newer)]).unwrap();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/wide");
    assert!(
        !says(&mut rt, "View wide, changed"),
        "the width was limited"
    );
    let told = rt.state.told.len();
    click(&mut rt, "grid/views/view/newer");
    assert_eq!(rt.state.told.len(), told, "it was not chosen");
    assert_eq!(rt.state.app.grid.view(), Some(&Id::new("wide")));
    assert_eq!(rt.state.app.grid.config().search, "draft");
    assert!(says(&mut rt, "This view cannot be shown"));
    click(&mut rt, "grid/views/view/wide");
    assert!(!says(&mut rt, "This view cannot be shown"));
}

#[test]
fn flg024_a_loaded_number_can_be_edited_as_the_column_holds_it() {
    let mut start = host(tall(app(|g| g)));
    start.views = views();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/large");
    let whole = condition(&rt).clone();
    write(&mut rt, "grid/conditions/1/value", "1");
    press(&mut rt, Key::Command('a'), command());
    for (typed, limit) in [("5", "5"), (".", "5"), ("5", "5.5")] {
        press(&mut rt, Key::Text(typed.into()), PLAIN);
        let least = Filter::AtLeast(CellValue::Decimal(Decimal::parse(limit).unwrap()));
        let now = condition(&rt).tests();
        assert!(
            typed == "." || now.len() == 1 && now[0].filter == least,
            "{now:?}"
        );
    }
    assert!(says(&mut rt, "Shows 3 of 6 rows"));
    assert_ne!(*condition(&rt), whole);
}

#[test]
fn bka022_escape_and_cancel_change_nothing() {
    let mut rt = run(host(tall(app(|g| g.with_boxes()))));
    click(&mut rt, "grid/tick/b");
    for by_key in [true, false] {
        click(&mut rt, "grid/bulk/action/empty");
        if by_key {
            press(&mut rt, Key::Escape, PLAIN);
        } else {
            click(&mut rt, "grid/bulk/cancel");
        }
        assert!(rt.find("grid/bulk/preview").is_none() && rt.state.done.is_empty());
        assert_eq!(rt.state.app.grid.selection(), ids(&["b"]));
        // The keys reach the grid at once.
        assert_eq!(rt.presented_focus_key(), Some("grid"));
        press(&mut rt, Key::Down, PLAIN);
        assert!(rt.state.app.grid.cursor().is_some());
    }
}

#[test]
fn bka023_a_row_that_is_named_twice_counts_once() {
    let mut start = host(tall(app(|g| g.with_boxes())));
    start.twice = true;
    let mut rt = run(start);
    click(&mut rt, "grid/tick-all");
    click(&mut rt, "grid/bulk/action/delete");
    assert!(says(&mut rt, "4 of 6 rows are deleted"));
}

#[test]
fn bka020_an_action_shows_what_it_changes_first() {
    let mut rt = run(host(tall(app(|g| g.with_boxes()))));
    click(&mut rt, "grid/bulk/action/empty");
    assert!(
        rt.state.app.grid.bulk_plan().is_none(),
        "nothing is selected"
    );
    click(&mut rt, "grid/tick-all");
    assert!(says(&mut rt, "6 selected"));
    click(&mut rt, "grid/bulk/action/empty");
    assert!(says(&mut rt, "Set to zero: what will change"));
    assert!(says(&mut rt, "4 of 6 rows change"));
    assert!(says(&mut rt, "2 stay as they are: It has no amount"));
    assert!(says(&mut rt, "Draft, Amount: 10 → 0"));
    assert_eq!(rt.presented_focus_key(), Some("grid/bulk/cancel"));
    assert!(rt.state.done.is_empty());
    picture(&mut rt, (760, 900), "bulk.png");
    click(&mut rt, "grid/bulk/confirm");
    assert_eq!(rt.state.done.len(), 1);
    assert_eq!(rt.state.done[0].changes.len(), 4);
    assert!(rt.find("grid/bulk/preview").is_none());
    assert_eq!(rt.state.app.grid.selection().len(), 6);

    click(&mut rt, "grid/bulk/action/delete");
    assert!(says(&mut rt, "4 of 6 rows are deleted") && says(&mut rt, "Draft is deleted"));
    press(&mut rt, Key::Escape, PLAIN);
    assert!(rt.find("grid/bulk/preview").is_none() && rt.state.done.len() == 1);
    click(&mut rt, "grid/bulk/none");
    assert!(rt.state.app.grid.selection().is_empty() && says(&mut rt, "0 selected"));
}

#[test]
fn bka021_a_preview_that_is_no_longer_true_is_not_carried_out() {
    let mut rt = run(host(tall(app(|g| g.with_boxes()))));
    click(&mut rt, "grid/tick/b");
    click(&mut rt, "grid/bulk/action/empty");
    let changed = CellChange {
        row: Id::new("b"),
        column: Id::new("c1"),
        before: CellValue::Missing,
        after: CellValue::Integer(12),
    };
    rt.state.app.apply(&[changed]);
    settle(&mut rt);
    click(&mut rt, "grid/bulk/confirm");
    assert!(rt.state.done.is_empty() && says(&mut rt, "The rows have changed since"));
    click(&mut rt, "grid/bulk/again");
    assert!(says(&mut rt, "Draft, Amount: 12 → 0"));
    // Another row was selected meanwhile.
    click(&mut rt, "grid/tick/c");
    click(&mut rt, "grid/bulk/confirm");
    assert!(rt.state.done.is_empty() && says(&mut rt, "The rows have changed since"));
    click(&mut rt, "grid/bulk/again");
    click(&mut rt, "grid/bulk/confirm");
    assert_eq!(rt.state.done[0].rows, ids(&["b", "c"]));
}

#[test]
fn flg023_everything_fits_a_phone() {
    let mut start = app(|g| g.with_boxes());
    (start.size, start.touch, start.dark) = ((390.0, 1300.0), true, true);
    let mut start = host(start);
    start.views = views();
    let mut rt = run(start);
    click(&mut rt, "grid/views/view/large");
    click(&mut rt, "grid/conditions/0/add-group");
    click(&mut rt, "grid/conditions/2/add");
    click(&mut rt, "grid/tick/b");
    click(&mut rt, "grid/bulk/action/empty");
    picture(&mut rt, (390, 1300), "views-phone.png");
    for key in [
        "grid/conditions/1/column-trigger",
        "grid/conditions/1/value",
        "grid/conditions/1/remove",
        "grid/conditions/0/add",
        "grid/views/add",
        "grid/bulk/confirm",
    ] {
        let [x, _, w, h] = rt.presented(key).unwrap().0;
        assert!(h >= 44.0, "{key} is {h} high");
        assert!(x >= 0.0 && x + w <= 390.0, "{key} ends at {}", x + w);
    }
}

/// A stored condition may come from anyone: it is read and within its limits, or refused.
#[cfg(feature = "serde")]
#[test]
fn flg030_a_damaged_condition_is_checked_or_refused() {
    use rune_kit_extended::model::grid::{CONDITION_DEPTH, CONDITION_TESTS};

    let stored = |condition: &str| {
        format!(
            r#"{{"schema_version":2,"sort":[],"filters":[],"condition":{condition},"search":"","group":[],"columns":[]}}"#
        )
    };
    let good = stored(
        r#"{"all":[{"test":["a",{"at_least":{"decimal":"1.50"}}]},{"any":[{"test":["b","missing"]},{"test":["c",{"is_not":[{"text":"x"}]}]}]}]}"#,
    );
    let config: ViewConfig = serde_json::from_str(&good).unwrap();
    assert!(config.check().is_ok() && config.condition.tests().len() == 3);
    let again: ViewConfig = serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
    assert_eq!(again, config);

    // Every place cut, doubled or replaced by a sign of the format.
    let letters: Vec<char> = good.chars().collect();
    for at in 0..letters.len() {
        for with in ["", "[", "}", "\"", "9", ",,"] {
            let head: String = letters[..at].iter().collect();
            let tail: String = letters[at + 1..].iter().collect();
            if let Ok(config) = serde_json::from_str::<ViewConfig>(&format!("{head}{with}{tail}"))
                && config.check().is_ok()
            {
                assert!(config.condition.tests().len() <= CONDITION_TESTS);
            }
        }
    }
    let nested = |depth: usize| {
        let (open, close) = (r#"{"all":["#.repeat(depth), "]}".repeat(depth));
        serde_json::from_str::<ViewConfig>(&stored(&format!("{open}{close}")))
    };
    let deep = nested(CONDITION_DEPTH + 1).unwrap();
    assert_eq!(deep.check().unwrap_err().code(), "limit_exceeded");
    assert!(nested(100_000).is_err(), "nesting cannot reach the stack");
    let test = r#"{"test":["a","missing"]},"#.repeat(CONDITION_TESTS);
    let many = stored(&format!(r#"{{"any":[{test}{{"test":["a","missing"]}}]}}"#));
    let many: ViewConfig = serde_json::from_str(&many).unwrap();
    assert!(many.check().is_err());
}
