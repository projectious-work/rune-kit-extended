//! `co-editing@v2`, the types of the components: `COE-015` to `COE-019`, `COE-029`.

#[cfg(feature = "node-editor")]
mod graph {
    use rune_kit_extended::model::base::Id;
    use rune_kit_extended::model::graph::{
        Flow, FlowChange, FlowKind, FlowLink, FlowNode, FlowPort, PortRef,
    };

    use crate::together::{has_a_way_back, merged};

    fn link(id: &str, from: &str, to: &str) -> FlowLink {
        FlowLink::new(id, PortRef::new(from, "out"), PortRef::new(to, "in"))
    }

    fn add(nodes: &[&str], links: Vec<FlowLink>) -> FlowChange {
        let nodes = nodes
            .iter()
            .map(|id| FlowNode::new(*id, "step", *id, [0.0, 0.0]));
        FlowChange::Add {
            nodes: nodes.collect(),
            links,
        }
    }

    /// Three nodes, a to b linked.
    fn flow() -> Flow {
        let ports = vec![
            FlowPort::input("in", "In").many(true),
            FlowPort::output("out", "Out").many(true),
        ];
        let mut flow = Flow::new(vec![FlowKind::new("step", "Step", ports)]).unwrap();
        let start = add(&["a", "b", "c"], vec![link("ab", "a", "b")]);
        assert!(flow.apply(&start).is_ok());
        flow
    }

    fn show(flow: &Flow) -> String {
        let mut nodes: Vec<String> = flow
            .nodes()
            .map(|n| format!("{}:{}@{:?}", n.id().as_str(), n.name(), n.at()))
            .collect();
        nodes.sort();
        let mut links: Vec<String> = flow.links().map(|l| l.id().as_str().to_owned()).collect();
        links.sort();
        format!("{} | {}", nodes.join(" "), links.join(" "))
    }

    fn remove(nodes: &[&str], links: &[&str]) -> FlowChange {
        FlowChange::Remove {
            nodes: nodes.iter().copied().map(Id::new).collect(),
            links: links.iter().copied().map(Id::new).collect(),
        }
    }

    fn rename(id: &str, name: &str) -> FlowChange {
        FlowChange::Rename {
            id: Id::new(id),
            name: name.to_owned(),
        }
    }

    /// `COE-015`: two people move, name and add nodes at the same time; everything counts.
    #[test]
    fn coe015_nodes_and_links_merge() {
        let moved = FlowChange::Move(vec![(Id::new("a"), [5.0, 6.0])]);
        for order in [[0, 1], [1, 0]] {
            let all = merged(&flow(), &[moved.clone(), rename("a", "New")], &order, show);
            assert!(all.starts_with("a:New@[5.0, 6.0]"), "{all}");
            let two = [
                add(&["d"], vec![link("cd", "c", "d")]),
                add(&["e"], vec![link("ce", "c", "e")]),
            ];
            let all = merged(&flow(), &two, &order, show);
            assert!(all.ends_with("| ab cd ce"), "{all}");
        }
    }

    /// `COE-015`: a link whose end is gone goes.
    #[test]
    fn coe015_a_link_without_its_end_goes() {
        for order in [[0, 1], [1, 0]] {
            let two = [remove(&["c"], &[]), add(&[], vec![link("bc", "b", "c")])];
            let all = merged(&flow(), &two, &order, show);
            assert_eq!(all, "a:a@[0.0, 0.0] b:b@[0.0, 0.0] | ab");
        }
    }

    /// `COE-015`: every change has a way back, and every two lead to the same in both orders.
    #[test]
    fn coe015_every_two_changes_merge() {
        let all = [
            FlowChange::Move(vec![(Id::new("a"), [5.0, 6.0]), (Id::new("b"), [1.0, 1.0])]),
            FlowChange::Move(vec![(Id::new("a"), [7.0, 8.0])]),
            rename("a", "One"),
            rename("a", "Two"),
            remove(&["a"], &["ab"]),
            remove(&["b"], &[]),
            remove(&[], &["ab"]),
            add(&["d"], vec![link("bd", "b", "d")]),
            add(&[], vec![link("bc", "b", "c")]),
        ];
        for one in &all {
            has_a_way_back(&flow(), one, show);
            for two in &all {
                for order in [[0, 1], [1, 0]] {
                    merged(&flow(), &[one.clone(), two.clone()], &order, show);
                }
            }
        }
    }
}

#[cfg(feature = "scheduling")]
mod schedule {
    use rune_kit_extended::model::base::{Edit, Id};
    use rune_kit_extended::model::schedule::{
        Appointment, OccurrenceId, Schedule, ScheduleChange, When,
    };
    use rune_kit_extended::model::time::Date;

    use crate::together::{has_a_way_back, merged};

    type Change = Edit<ScheduleChange, Appointment>;

    fn day(day: i8) -> When {
        let date = Date::new(2030, 1, day).expect("a day of January");
        When::day(date).expect("the day has an end")
    }

    fn schedule() -> Schedule {
        let all = ["a", "b"].map(|id| Appointment::new(id, id, day(1)));
        Schedule::new(all.to_vec()).unwrap_or_else(|_| panic!("two appointments"))
    }

    fn show(schedule: &Schedule) -> String {
        let one = |a: &Appointment| {
            let When::Days { start, .. } = a.when() else {
                panic!("whole days only");
            };
            let note = a.note_text().unwrap_or_default();
            format!("{}:{}:{note}@{}", a.id().as_str(), a.title(), start.day())
        };
        let mut all: Vec<String> = schedule.appointments().iter().map(one).collect();
        all.sort();
        all.join(" ")
    }

    fn moved(id: &str, to: i8) -> Change {
        Edit::Change(ScheduleChange {
            occurrence: OccurrenceId::single(id),
            before: day(1),
            after: day(to),
            from: None,
            to: None,
        })
    }

    fn put(appointment: Appointment) -> Change {
        Edit::Put {
            record: appointment,
            before: None,
        }
    }

    /// `COE-016`: changes of different appointments both count; of one appointment the last one counts.
    #[test]
    fn coe016_appointments_merge_by_appointment() {
        for order in [[0, 1], [1, 0]] {
            let all = merged(&schedule(), &[moved("a", 5), moved("b", 6)], &order, show);
            assert_eq!(all, "a:a:@5 b:b:@6");
            let new = [
                put(Appointment::new("c", "c", day(3))),
                Edit::Take(Id::new("b")),
            ];
            assert_eq!(merged(&schedule(), &new, &order, show), "a:a:@1 c:c:@3");
            let last = merged(&schedule(), &[moved("a", 5), moved("a", 6)], &order, show);
            assert!(last.starts_with(if order[1] == 0 { "a:a:@5" } else { "a:a:@6" }));
        }
    }

    /// `COE-016`: every change has a way back, and every two lead to the same in both orders.
    #[test]
    fn coe016_every_two_changes_merge() {
        let all = [
            moved("a", 5),
            moved("a", 6),
            moved("b", 7),
            put(Appointment::new("a", "New", day(1))),
            put(Appointment::new("a", "a", day(1)).note("Bring cake")),
            put(Appointment::new("c", "c", day(3))),
            Edit::Take(Id::new("a")),
            Edit::Take(Id::new("b")),
        ];
        for one in &all {
            has_a_way_back(&schedule(), one, show);
            for two in &all {
                for order in [[0, 1], [1, 0]] {
                    merged(&schedule(), &[one.clone(), two.clone()], &order, show);
                }
            }
        }
    }
}

#[cfg(feature = "planning")]
mod plan {
    use rune_kit_extended::model::base::{Edit, Id};
    use rune_kit_extended::model::plan::{
        Branch, Dependency, Plan, PlanChange, Task, Timing, TreePlace,
    };
    use rune_kit_extended::model::time::Date;

    use crate::together::{has_a_way_back, has_messages_of_200, merged};

    type Change = Edit<PlanChange, Task>;

    fn date(day: i8) -> Date {
        Date::new(2030, 1, day).expect("a day of January")
    }

    fn days(start: i8, end: i8) -> Timing {
        Timing::Days {
            start: date(start),
            end: date(end),
        }
    }

    fn task(id: &str) -> Task {
        Task::days(Id::new(id), id, date(1), date(3))
    }

    fn link(from: &str, to: &str) -> Dependency {
        Dependency::new(Id::new(format!("{from}{to}")), Id::new(from), Id::new(to))
    }

    /// A group with the tasks a and b, and the task c; a before b.
    fn plan() -> Plan {
        let tasks = vec![
            Task::group(Id::new("g"), "g"),
            task("a").parent(Id::new("g")),
            task("b").parent(Id::new("g")),
            task("c"),
        ];
        Plan::new(tasks, vec![link("a", "b")]).expect("the plan is right")
    }

    fn show(plan: &Plan) -> String {
        let one = |t: &Task| {
            let timing = match t.timing() {
                Some(Timing::Days { start, end }) => format!("{}-{}", start.day(), end.day()),
                _ => String::new(),
            };
            let due = t.due().map_or(0, Date::day);
            let parent = t.parent_id().map_or("", Id::as_str);
            format!(
                "{}<{parent}:{}@{timing}!{due}%{}",
                t.id().as_str(),
                t.title(),
                t.done()
            )
        };
        let tasks: Vec<String> = plan.tasks().iter().map(one).collect();
        let mut links: Vec<&str> = plan
            .dependencies()
            .iter()
            .map(|d| d.id().as_str())
            .collect();
        links.sort_unstable();
        format!("{} | {}", tasks.join(" "), links.join(" "))
    }

    fn time(id: &str, start: i8, end: i8) -> Change {
        Edit::Change(PlanChange::Time {
            task: Id::new(id),
            before: days(1, 3),
            after: days(start, end),
        })
    }

    fn rename(id: &str, title: &str) -> Change {
        Edit::Change(PlanChange::Rename {
            task: Id::new(id),
            before: id.to_owned(),
            after: title.to_owned(),
        })
    }

    fn all() -> Vec<Change> {
        let end = TreePlace {
            parent: None,
            before: None,
        };
        let plan = plan();
        let branch = plan.branch_of(&Id::new("c")).expect("the task is there");
        let group = plan.branch_of(&Id::new("g")).expect("the group is there");
        vec![
            time("a", 5, 9),
            time("a", 6, 8),
            time("c", 2, 4),
            rename("a", "One"),
            rename("a", "Two"),
            Edit::Change(PlanChange::Progress {
                task: Id::new("a"),
                before: 0.0,
                after: 0.5,
            }),
            Edit::Change(PlanChange::Deadline {
                task: Id::new("c"),
                before: None,
                after: Some(date(9)),
            }),
            Edit::Change(PlanChange::Link(link("b", "c"))),
            Edit::Change(PlanChange::Link(link("c", "b"))),
            Edit::Change(PlanChange::Unlink(link("a", "b"))),
            Edit::Change(PlanChange::Add(Box::new(Branch::new(
                task("d"),
                end.clone(),
            )))),
            Edit::Change(PlanChange::Remove(Box::new(branch))),
            Edit::Change(PlanChange::Remove(Box::new(group))),
            Edit::Change(PlanChange::Place {
                task: Id::new("b"),
                before: plan.place_of(&Id::new("b")).expect("it has a place"),
                after: end,
            }),
            Edit::Take(Id::new("c")),
            titled("New"),
            titled("Other"),
        ]
    }

    /// The whole record of the task a with another title.
    fn titled(title: &str) -> Change {
        Edit::Put {
            record: Task::days(Id::new("a"), title, date(1), date(3)).parent(Id::new("g")),
            before: Some(Id::new("b")),
        }
    }

    /// `COE-037`, `COE-038`, for plans.
    #[test]
    fn coe038_messages_of_a_plan_have_a_limit() {
        let new = |n: usize| Edit::Put {
            record: task(&format!("n{n}")),
            before: None,
        };
        has_messages_of_200(&plan(), new, show);
    }

    /// `COE-017`: changes of different tasks and of different values of one task all count.
    #[test]
    fn coe017_tasks_merge_by_task() {
        let two = [time("a", 5, 9), time("c", 2, 4)];
        for order in [[0, 1], [1, 0]] {
            let all = merged(&plan(), &two, &order, show);
            assert!(
                all.contains("a<g:a@5-9") && all.contains("c<:c@2-4"),
                "{all}"
            );
        }
        let same = [time("a", 5, 9), time("a", 6, 8)];
        assert!(merged(&plan(), &same, &[0, 1], show).contains("a<g:a@6-8"));
        assert!(merged(&plan(), &same, &[1, 0], show).contains("a<g:a@5-9"));
    }

    /// `COE-017`: every change has a way back.
    #[test]
    fn coe017_every_change_has_a_way_back() {
        for change in all() {
            has_a_way_back(&plan(), &change, show);
        }
    }

    /// `COE-017`: every two changes lead to the same plan in both orders, which is a right one.
    #[test]
    fn coe017_every_two_changes_merge() {
        for one in all() {
            for two in all() {
                for order in [[0, 1], [1, 0]] {
                    merged(&plan(), &[one.clone(), two.clone()], &order, |plan| {
                        let again = Plan::new(plan.tasks().to_vec(), plan.dependencies().to_vec());
                        assert!(again.is_ok(), "the plan is right");
                        show(plan)
                    });
                }
            }
        }
    }

    /// `COE-018`: a new title of a task leaves the times that someone else has set.
    #[test]
    fn coe018_a_new_title_leaves_the_times() {
        for order in [[0, 1], [1, 0]] {
            let all = merged(
                &plan(),
                &[time("a", 5, 9), rename("a", "New")],
                &order,
                show,
            );
            assert!(all.contains("a<g:New@5-9"), "{all}");
            let all = merged(&plan(), &[time("a", 5, 9), titled("New")], &order, show);
            assert!(all.contains("a<g:New@5-9"), "{all}, with the whole record");
        }
    }
}

mod board {
    use rune_kit_extended::model::base::{Edit, Id};
    use rune_kit_extended::view::patterns::{Board, BoardCard, BoardColumn, CardMove, Place};

    use crate::together::{has_a_way_back, has_messages_of_200, merged};

    type Change = Edit<CardMove, BoardCard>;

    /// The column one with a, b and c, and the column two with d.
    fn board() -> Board {
        let columns = vec![
            BoardColumn::new("one", "One"),
            BoardColumn::new("two", "Two"),
        ];
        let cards = [("a", "one"), ("b", "one"), ("c", "one"), ("d", "two")];
        let cards = cards.map(|(id, column)| BoardCard::new(id, column, id));
        Board::new(columns, cards.to_vec()).expect("the board is right")
    }

    fn show(board: &Board) -> String {
        let column = |id: &str| {
            let id = Id::new(id);
            let cards: Vec<String> = board
                .cards_in(&id)
                .map(|card| format!("{}:{}", card.id.as_str(), card.title))
                .collect();
            cards.join(",")
        };
        format!("{} | {}", column("one"), column("two"))
    }

    fn place(column: &str, before: Option<&str>) -> Place {
        let mut place = Place::new(Id::new(column));
        place.before = before.map(Id::new);
        place
    }

    fn moved(card: &str, from: Place, to: Place) -> Change {
        Edit::Change(CardMove {
            card: Id::new(card),
            from,
            to,
        })
    }

    fn named(card: &str, column: &str, title: &str, before: Option<&str>) -> Change {
        Edit::Put {
            record: BoardCard::new(card, column, title),
            before: before.map(Id::new),
        }
    }

    /// `COE-037`, `COE-038`, for boards.
    #[test]
    fn coe038_messages_of_a_board_have_a_limit() {
        let new = |n: usize| named(&format!("n{n}"), "one", "new", None);
        has_messages_of_200(&board(), new, show);
    }

    /// `COE-019`: moves of different cards both count; of one card the last move counts.
    #[test]
    fn coe019_moves_of_cards_merge() {
        let a = moved("a", place("one", Some("b")), place("two", Some("d")));
        let c = moved("c", place("one", None), place("one", Some("b")));
        for order in [[0, 1], [1, 0]] {
            let all = merged(&board(), &[a.clone(), c.clone()], &order, show);
            assert_eq!(all, "c:c,b:b | a:a,d:d");
        }
        let other = moved("a", place("one", Some("b")), place("one", None));
        let last = merged(&board(), &[a.clone(), other.clone()], &[0, 1], show);
        assert_eq!(last, "b:b,c:c,a:a | d:d");
        let last = merged(&board(), &[a, other], &[1, 0], show);
        assert_eq!(last, "b:b,c:c | a:a,d:d");
    }

    /// `COE-019`: a new title and a move of one card both count.
    #[test]
    fn coe019_moves_and_contents_merge() {
        let a = moved("a", place("one", Some("b")), place("two", None));
        let title = named("a", "one", "New", Some("b"));
        for order in [[0, 1], [1, 0]] {
            let all = merged(&board(), &[a.clone(), title.clone()], &order, show);
            assert_eq!(all, "b:b,c:c | d:d,a:New");
        }
    }

    /// `COE-019`: a card whose neighbor is gone stands at the end of its column.
    #[test]
    fn coe019_a_card_without_its_neighbor_stands_at_the_end() {
        let to_b = moved("d", place("two", None), place("one", Some("b")));
        for order in [[0, 1], [1, 0]] {
            let gone = [Edit::Take(Id::new("b")), to_b.clone()];
            let all = merged(&board(), &gone, &order, show);
            if order == [0, 1] {
                assert_eq!(all, "a:a,c:c,d:d | ");
            } else {
                assert_eq!(all, "a:a,d:d,c:c | ", "the neighbor was still there");
            }
        }
    }

    /// `COE-019`: every change has a way back, and every two lead to the same in both orders.
    #[test]
    fn coe019_every_two_changes_merge() {
        let all = [
            moved("a", place("one", Some("b")), place("two", Some("d"))),
            moved("a", place("one", Some("b")), place("one", None)),
            moved("b", place("one", Some("c")), place("one", Some("a"))),
            moved("d", place("two", None), place("one", Some("b"))),
            named("a", "one", "New", Some("b")),
            named("a", "one", "Other", Some("b")),
            named("e", "two", "e", Some("d")),
            named("f", "two", "f", None),
            Edit::Take(Id::new("a")),
            Edit::Take(Id::new("b")),
        ];
        for one in &all {
            has_a_way_back(&board(), one, show);
            for two in &all {
                for order in [[0, 1], [1, 0]] {
                    merged(&board(), &[one.clone(), two.clone()], &order, show);
                }
            }
        }
    }
}

#[cfg(feature = "data-grid")]
mod pivot {
    use rune_kit_extended::model::base::{Id, Shared};
    use rune_kit_extended::model::grid::{
        CellValue, Filter, FilterSpec, Measure, PivotAggregate, PivotField, PivotLayout,
    };

    use crate::together::{same, shared};

    fn layout() -> PivotLayout {
        PivotLayout {
            rows: vec![PivotField::new("country"), PivotField::new("city")],
            measures: vec![measure("amount", PivotAggregate::Sum)],
            ..PivotLayout::default()
        }
    }

    fn measure(column: &str, aggregate: PivotAggregate) -> Measure {
        Measure {
            column: Id::new(column),
            aggregate,
        }
    }

    fn filter(column: &str, value: &str) -> FilterSpec {
        FilterSpec {
            column: Id::new(column),
            filter: Filter::Is(vec![CellValue::Text(value.into())]),
        }
    }

    fn show(layout: &PivotLayout) -> String {
        let fields = |all: &[PivotField]| {
            let all: Vec<String> = all
                .iter()
                .map(|f| {
                    format!(
                        "{}{}",
                        f.column.as_str(),
                        if f.order.descending { "-" } else { "" }
                    )
                })
                .collect();
            all.join(",")
        };
        let mut filters: Vec<String> = layout
            .filters
            .iter()
            .map(|f| match &f.filter {
                Filter::Is(values) => match values.as_slice() {
                    [CellValue::Text(value)] => format!("{}={value}", f.column.as_str()),
                    _ => panic!("another value"),
                },
                _ => panic!("another filter"),
            })
            .collect();
        filters.sort();
        let measures: Vec<String> = layout
            .measures
            .iter()
            .map(|m| format!("{}{}", m.column.as_str(), m.aggregate as usize))
            .collect();
        format!(
            "{} / {} / {} / {}",
            fields(&layout.rows),
            fields(&layout.columns),
            measures.join(","),
            filters.join(",")
        )
    }

    /// Layouts that one step of a user leads to.
    fn steps() -> Vec<PivotLayout> {
        let change = |edit: fn(&mut PivotLayout)| {
            let mut next = layout();
            edit(&mut next);
            next
        };
        vec![
            change(|l| l.columns.push(PivotField::new("year"))),
            change(|l| l.rows.reverse()),
            change(|l| drop(l.rows.remove(0))),
            change(|l| {
                let field = l.rows.remove(1);
                l.columns.push(field);
            }),
            change(|l| l.rows[0].order.descending = true),
            change(|l| l.measures.push(measure("people", PivotAggregate::Max))),
            change(|l| l.measures.clear()),
            change(|l| l.filters.push(filter("city", "Rome"))),
            change(|l| l.filters.push(filter("city", "Oslo"))),
            change(|l| l.filters.push(filter("year", "2030"))),
        ]
    }

    fn lead(window: &mut Shared<PivotLayout>, to: &PivotLayout) {
        for (n, change) in window.data().changes_to(to).into_iter().enumerate() {
            assert!(window.change(change, n > 0));
        }
        assert_eq!(show(window.data()), show(to));
    }

    fn both(one: &PivotLayout, two: &PivotLayout, order: &[usize]) -> String {
        let mut net = shared(&layout(), 2);
        lead(&mut net.windows[0], one);
        lead(&mut net.windows[1], two);
        net.finish(order);
        same(&net, show)
    }

    /// `COE-029`: changes of different fields, of measures and of filters all count.
    #[test]
    fn coe029_fields_measures_and_filters_merge() {
        let all = steps();
        for order in [[0, 1], [1, 0]] {
            let merged = both(&all[0], &all[7], &order);
            assert!(
                merged.starts_with("country,city / year / ") && merged.ends_with("/ city=Rome")
            );
            let merged = both(&all[4], &all[5], &order);
            assert!(merged.starts_with("country-,city / ") && merged.contains("people"));
            let merged = both(&all[7], &all[9], &order);
            assert!(merged.ends_with("/ city=Rome,year=2030"));
        }
        assert!(both(&all[7], &all[8], &[0, 1]).ends_with("/ city=Oslo"));
        assert!(both(&all[7], &all[8], &[1, 0]).ends_with("/ city=Rome"));
    }

    /// `COE-029`: every two steps lead to the same in both orders, and each has a way back.
    #[test]
    fn coe029_every_two_steps_merge() {
        for one in steps() {
            let mut window = shared(&layout(), 1).windows.remove(0);
            lead(&mut window, &one);
            assert!(!Shared::undo(&mut window).is_empty());
            assert_eq!(show(window.data()), show(&layout()));
            for two in steps() {
                for order in [[0, 1], [1, 0]] {
                    both(&one, &two, &order);
                }
            }
        }
    }
}
