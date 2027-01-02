//! Shapes and templates, `CNV-280` to `CNV-287` and `CNV-380` to `CNV-387`: the model.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, Element, Form, Object, Outline, OutlineGroup, Template, TemplateWords, Words, bounds,
    hit, outline,
};

use crate::rig::{holds, id};

const SIZES: [[f32; 2]; 5] = [
    [120.0, 80.0],
    [80.0, 120.0],
    [400.0, 60.0],
    [60.0, 400.0],
    [1_000.0, 1_000.0],
];

fn around(points: impl IntoIterator<Item = [f32; 2]>) -> [f32; 4] {
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for point in points {
        for axis in 0..2 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    [low[0], low[1], high[0] - low[0], high[1] - low[1]]
}

fn cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f64 {
    let d = |p: [f32; 2], axis: usize| f64::from(p[axis]) - f64::from(a[axis]);
    d(b, 0) * d(c, 1) - d(b, 1) * d(c, 0)
}

/// Whether two lines cross in their inside, each ending clearly on both sides of the other.
fn crosses([a, b]: [[f32; 2]; 2], [c, d]: [[f32; 2]; 2]) -> bool {
    let sides = |p, q, r, s| {
        let (one, two) = (cross(p, q, r), cross(p, q, s));
        one.abs() > 0.01 && two.abs() > 0.01 && (one > 0.0) != (two > 0.0)
    };
    sides(a, b, c, d) && sides(c, d, a, b)
}

fn lines(points: &[[f32; 2]]) -> Vec<[[f32; 2]; 2]> {
    (0..points.len())
        .map(|n| [points[n], points[(n + 1) % points.len()]])
        .collect()
}

/// The distance of a point from a line.
fn away(p: [f32; 2], [a, b]: [[f32; 2]; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let along = if length > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - along * dx).hypot(p[1] - a[1] - along * dy)
}

fn is_inside(p: [f32; 2], edge: &[[f32; 2]]) -> bool {
    let mut odd = false;
    for [a, b] in lines(edge) {
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0];
            odd ^= p[0] < x;
        }
    }
    odd
}

/// `CNV-280`: at least 40 shapes with names that lead back to them, among them those that are named.
#[test]
fn cnv280_each_shape_has_a_name_of_its_own() {
    assert!(Outline::ALL.len() >= 40);
    let names: BTreeSet<&str> = Outline::ALL.iter().map(|o| o.name()).collect();
    assert_eq!(names.len(), Outline::ALL.len());
    for outline in Outline::ALL {
        assert_eq!(Outline::named(outline.name()), Some(*outline));
    }
    assert_eq!(Outline::named("no such shape"), None);
    for group in OutlineGroup::ALL {
        assert!(Outline::ALL.iter().any(|o| o.group() == group), "{group:?}");
    }
    let named = [
        Outline::Terminator,
        Outline::Document,
        Outline::ArrowRight,
        Outline::SpeechBox,
        Outline::SpeechOval,
        Outline::BraceLeft,
        Outline::BracketRight,
    ];
    assert!(named.iter().all(|o| Outline::ALL.contains(o)));
}

/// `CNV-281`: the edge fills its box, goes with the clock and does not cross itself; an open shape fills it
/// together with the room of its label.
#[test]
fn cnv281_each_edge_fills_its_box_with_the_clock() {
    for shape in Outline::ALL {
        for size in SIZES {
            let (edge, closed) = shape.edge(size);
            assert_eq!(closed, shape.is_closed(), "{shape:?}");
            let [x, y, w, h] = shape.room(size);
            let room = if closed {
                vec![]
            } else {
                vec![[x, y], [x + w, y + h]]
            };
            let filled = around(edge.iter().copied().chain(room));
            let whole = [0.0, 0.0, size[0], size[1]];
            let off = (0..4)
                .map(|n| (filled[n] - whole[n]).abs())
                .fold(0.0, f32::max);
            assert!(off < 0.5, "{shape:?} {size:?}: {filled:?}");
            if !closed {
                continue;
            }
            // With y downwards, the area is above zero for a way that goes with the clock.
            let area: f64 = lines(&edge)
                .iter()
                .map(|[a, b]| f64::from(a[0]) * f64::from(b[1]) - f64::from(b[0]) * f64::from(a[1]))
                .sum();
            assert!(area > 0.0, "{shape:?} {size:?}");
            let all = lines(&edge);
            for (n, one) in all.iter().enumerate() {
                let met = all[n + 1..].iter().any(|other| crosses(*one, *other));
                assert!(!met, "{shape:?} {size:?} crosses itself");
            }
        }
    }
}

/// `CNV-282`: the room of a label is inside the edge, and inner lines are inside the box.
#[test]
fn cnv282_rooms_and_inner_lines_stay_inside() {
    for shape in Outline::ALL {
        for size in SIZES {
            let whole = [0.0, 0.0, size[0], size[1]];
            for line in shape.details(size) {
                assert!(holds(whole, around(line)), "{shape:?} {size:?}");
            }
            if !shape.is_closed() {
                continue;
            }
            let (edge, _) = shape.edge(size);
            let [x, y, w, h] = shape.room(size);
            assert!(w > 0.0 && h > 0.0, "{shape:?} {size:?}");
            for n in 0..=20_u8 {
                let part = f32::from(n) / 20.0;
                let around = [
                    [x + w * part, y],
                    [x + w * part, y + h],
                    [x, y + h * part],
                    [x + w, y + h * part],
                ];
                for point in around {
                    let near = lines(&edge).into_iter().map(|l| away(point, l));
                    let near = near.fold(f32::MAX, f32::min);
                    let fine = is_inside(point, &edge) || near < 0.5;
                    assert!(fine, "{shape:?} {size:?}: {point:?}");
                }
            }
        }
    }
}

/// `CNV-283`: a box without a width or a height gives finite numbers.
#[test]
fn cnv283_flat_boxes_give_finite_numbers() {
    for shape in Outline::ALL {
        for size in [[0.0, 0.0], [0.0, 50.0], [50.0, 0.0]] {
            let (edge, _) = shape.edge(size);
            let inner = shape.details(size).into_iter().flatten();
            let all = edge.into_iter().chain(inner).flatten();
            let all: Vec<f32> = all.chain(shape.room(size)).collect();
            assert!(all.iter().all(|n| n.is_finite()), "{shape:?} {size:?}");
        }
    }
}

/// `CNV-284`: an open shape counts with its whole box, and with a label a press anywhere in it hits.
#[test]
fn cnv284_an_open_shape_counts_with_its_box() {
    let open: Vec<&Outline> = Outline::ALL.iter().filter(|o| !o.is_closed()).collect();
    assert!(!open.is_empty());
    for shape in open {
        let area = [10.0, 20.0, 200.0, 100.0];
        let mut element = Element::new(id("o"), Form::Shape(*shape), area);
        assert_eq!(bounds(&element), area, "{shape:?}");
        element.label = Some(Words::new("Label"));
        for x in [12.0, 60.0, 110.0, 160.0, 208.0] {
            for y in [22.0, 70.0, 118.0] {
                assert!(hit(&element, [x, y], 0.0), "{shape:?} at {x}, {y}");
            }
        }
        assert!(!hit(&element, [300.0, 70.0], 0.0));
    }
}

fn frame_of(canvas: &Canvas) -> (Id, [f32; 4], String) {
    let frames: Vec<&Element> = canvas
        .elements()
        .filter(|e| matches!(e.form, Form::Frame(_)))
        .collect();
    assert_eq!(frames.len(), 1, "one frame");
    let Form::Frame(name) = &frames[0].form else {
        unreachable!();
    };
    (frames[0].id.clone(), frames[0].area, name.clone())
}

/// `CNV-285`: each template stands in one frame, which begins at the origin and has its title.
#[test]
fn cnv285_a_template_stands_in_one_frame() {
    let words = marked();
    for template in Template::ALL {
        let canvas = template.canvas(&words).unwrap();
        let (own, area, name) = frame_of(&canvas);
        assert_eq!([area[0], area[1]], [0.0, 0.0], "{template:?}");
        assert!(name.contains('§'), "{template:?}: {name}");
        assert!(canvas.elements().len() > 1, "{template:?}");
        for element in canvas.elements().filter(|e| e.id != own) {
            assert_eq!(element.frame.as_ref(), Some(&own), "{template:?}");
            assert!(
                holds(area, bounds(element)),
                "{template:?} {:?}",
                element.id
            );
            assert!(!element.locked);
        }
    }
}

/// `CNV-286`: the lines of a template hold on to two elements and end at their edges.
#[test]
fn cnv286_lines_of_a_template_join_two_elements() {
    let mut seen = 0;
    for template in Template::ALL {
        let canvas = template.canvas(&TemplateWords::default()).unwrap();
        for element in canvas.elements() {
            let Form::Line(line) = &element.form else {
                continue;
            };
            seen += 1;
            let points = element.points();
            for (end, point) in line.ends.iter().zip([points[0], points[points.len() - 1]]) {
                let end = end
                    .as_ref()
                    .unwrap_or_else(|| panic!("{template:?} {:?}", element.id));
                let held = canvas.get(&end.to).expect("the element is there");
                let (edge, _) = outline(held);
                let near = lines(&edge).into_iter().map(|l| away(point, l));
                let near = near.fold(f32::MAX, f32::min);
                assert!(
                    near <= end.gap + 2.0,
                    "{template:?} {:?}: {near}",
                    element.id
                );
            }
        }
    }
    assert!(seen > 0, "the flow chart has lines");
}

/// Words of which each has a sign that no built-in text has.
fn marked() -> TemplateWords {
    let mut words = TemplateWords::default();
    let all: [&mut [String]; 21] = [
        &mut words.brainstorming,
        &mut words.daily,
        &mut words.decision,
        &mut words.eisenhower,
        &mut words.estimate_wall,
        &mut words.fields,
        &mut words.flowchart,
        &mut words.four_ls,
        &mut words.journey,
        &mut words.kanban,
        &mut words.mind_map,
        &mut words.org_chart,
        &mut words.retrospective,
        &mut words.risk_board,
        &mut words.sailboat,
        &mut words.sprint_board,
        &mut words.sprint_planning,
        &mut words.start_stop,
        &mut words.story_map,
        &mut words.swot,
        &mut words.week,
    ];
    for (list, own) in all.into_iter().enumerate() {
        for (n, word) in own.iter_mut().enumerate() {
            *word = format!("§{list}.{n}");
        }
    }
    words
}

/// Every text of a drawing that a user reads as a word.
fn texts(canvas: &Canvas) -> Vec<String> {
    let mut all = Vec::new();
    for element in canvas.elements() {
        all.extend(element.label.iter().map(|w| w.text.clone()));
        match &element.form {
            Form::Frame(name) => all.push(name.clone()),
            Form::Text(words) => all.push(words.text.clone()),
            Form::Object(object) => match &**object {
                Object::Note(note) => all.push(note.text.clone()),
                Object::Card(card) => all.push(card.title.clone()),
                Object::Table(table) => {
                    let cells = table.texts(table.all()).concat();
                    all.extend(cells.into_iter().map(str::to_owned));
                }
                Object::Mind(mind) => all.extend(mind.root.outline().lines().map(str::to_owned)),
                Object::Records(list) => {
                    all.push(list.title.clone());
                    for field in list.fields() {
                        all.push(field.name.clone());
                        all.extend(field.choices().iter().map(|c| c.name.clone()));
                    }
                    all.extend(list.records().iter().map(|r| list.name_of(r).to_owned()));
                }
                _ => {}
            },
            _ => {}
        }
    }
    all.retain(|text| text.chars().any(char::is_alphabetic));
    all
}

/// `CNV-287`: all texts come from the host.
#[test]
fn cnv287_a_template_has_only_texts_of_the_host() {
    for template in Template::ALL {
        let canvas = template.canvas(&marked()).unwrap();
        for text in texts(&canvas) {
            assert!(text.contains('§'), "{template:?}: {text}");
        }
        // The same template in German has other words.
        let german = template.canvas(&TemplateWords::german()).unwrap();
        let english = template.canvas(&TemplateWords::default()).unwrap();
        assert_ne!(texts(&german), texts(&english), "{template:?}");
    }
}

/// `CNV-287`: a text that is too long is refused.
#[test]
fn cnv287_a_text_that_is_too_long_is_refused() {
    let long = "x".repeat(20_001);
    let mut words = TemplateWords::default();
    words.swot[1].clone_from(&long);
    words.brainstorming[1].clone_from(&long);
    words.flowchart[1].clone_from(&long);
    for template in [Template::Swot, Template::Brainstorming, Template::Flowchart] {
        assert!(template.canvas(&words).is_err(), "{template:?}");
    }
    assert!(Template::Kanban.canvas(&words).is_ok());
}

/// `CNV-380`: 20 templates, each with a name of its own.
#[test]
fn cnv380_there_are_twenty_templates() {
    use Template as T;
    let wanted = [
        T::Kanban,
        T::SprintBoard,
        T::SprintPlanning,
        T::Daily,
        T::Retrospective,
        T::StartStop,
        T::FourLs,
        T::Sailboat,
        T::StoryMap,
        T::EstimateWall,
        T::RiskBoard,
        T::Eisenhower,
        T::Brainstorming,
        T::Flowchart,
        T::MindMap,
        T::CustomerJourney,
        T::Swot,
        T::WeekPlan,
        T::DecisionMatrix,
        T::OrgChart,
    ];
    assert!(wanted.iter().all(|t| T::ALL.contains(t)));
    let names: BTreeSet<&str> = T::ALL.iter().map(|t| t.name()).collect();
    assert_eq!(names.len(), 20);
}

fn objects(template: Template) -> Vec<Object> {
    let canvas = template.canvas(&TemplateWords::default()).unwrap();
    let all = canvas.elements().filter_map(|e| match &e.form {
        Form::Object(object) => Some((**object).clone()),
        _ => None,
    });
    all.collect()
}

/// `CNV-381`: boards are real lists, and notes and mind maps real objects.
#[test]
fn cnv381_boards_are_lists_and_notes_are_notes() {
    for template in [Template::Kanban, Template::SprintBoard] {
        let all = objects(template);
        let list = all.iter().find_map(|o| match o {
            Object::Records(list) => Some(list),
            _ => None,
        });
        let list = list.unwrap_or_else(|| panic!("{template:?} has no list"));
        assert!(!list.records().is_empty());
        assert!(list.column_field().is_some());
    }
    for template in [Template::Retrospective, Template::Brainstorming] {
        let notes = objects(template);
        let notes = notes
            .iter()
            .filter(|o| matches!(o, Object::Note(_) | Object::Card(_)));
        assert!(notes.count() > 0, "{template:?}");
    }
    let maps = objects(Template::MindMap);
    assert!(maps.iter().any(|o| matches!(o, Object::Mind(_))));
}

/// `CNV-382`: both boards have limits and rules, and the Kanban board lanes.
#[test]
fn cnv382_the_boards_have_limits_rules_and_lanes() {
    for template in [Template::Kanban, Template::SprintBoard] {
        let all = objects(template);
        let lists = all.iter().filter_map(|o| match o {
            Object::Records(list) => Some(list),
            _ => None,
        });
        let fine = lists.into_iter().any(|list| {
            let columns = list.column_field().map_or(&[][..], |f| f.choices());
            let limits = columns.iter().any(|c| c.limit.is_some());
            let rules = columns.iter().any(|c| !c.rule.is_empty());
            let lanes = list.section_field().is_some() || template != Template::Kanban;
            limits && rules && lanes
        });
        assert!(fine, "{template:?}");
    }
}
