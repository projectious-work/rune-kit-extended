//! Templates of boards whose cards are entries of a list, and of notes that go onto them.

use super::TemplateWords;
use super::build::{EDGE, GAP, HEADING, NOTE, Sheet, TEXT, TOP, outline};
use crate::model::base::Id;
use crate::model::canvas::{
    Card, CardTask, Element, FieldKind, Form, Head, Hue, Layout, Object, Outline, RecordChoice,
    RecordField, RecordValue, Records, TextAlign,
};

/// The width of a column of a board, with the room beside it.
const COLUMN: f32 = 260.0;
/// The room at the sides of a board.
const SIDES: f32 = 20.0;
/// The heights of the parts of a board, with some more than the themes need, so that nothing scrolls.
const TITLE: f32 = 64.0;
const HEADS: f32 = 44.0;
const RULES: f32 = 48.0;
const LANE: f32 = 40.0;
const CARD: f32 = 124.0;
const LAST: f32 = 72.0;

/// An entry of a board.
#[derive(Clone, Copy, Default)]
struct Entry<'a> {
    name: &'a str,
    column: Option<usize>,
    lane: Option<usize>,
    estimate: Option<f64>,
    steps: &'a [&'a str],
}

impl<'a> Entry<'a> {
    fn new(name: &'a str, column: usize) -> Entry<'a> {
        Entry {
            name,
            column: Some(column),
            ..Entry::default()
        }
    }

    fn lane(self, lane: usize) -> Entry<'a> {
        Entry {
            lane: Some(lane),
            ..self
        }
    }

    fn estimate(self, estimate: f64) -> Entry<'a> {
        Entry {
            estimate: Some(estimate),
            ..self
        }
    }
}

/// The name of a field and what it offers.
struct Choices<'a> {
    name: &'a str,
    all: Vec<RecordChoice>,
}

impl<'a> Choices<'a> {
    fn new(name: &'a str, all: &[(&str, &str, Hue)]) -> Choices<'a> {
        let of = |(id, name, hue): &(&str, &str, Hue)| RecordChoice::new(*id, *name, *hue);
        Choices {
            name,
            all: all.iter().map(of).collect(),
        }
    }
}

/// How much a card of a board can say.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A thought: its text and who had it.
    Thought,
    /// A piece of work, with a person, a day, an estimate and steps.
    Work,
}

struct Board<'a> {
    title: &'a str,
    kind: Kind,
    columns: Choices<'a>,
    lanes: Option<Choices<'a>>,
}

impl Board<'_> {
    fn fields(&self, words: &TemplateWords) -> Vec<RecordField> {
        let [task, notes, person, due, estimate, steps, ..] = &words.fields;
        let mut out = vec![RecordField::new("task", task, FieldKind::Text)];
        let choices = |all: &Choices<'_>| FieldKind::Choice(all.all.clone());
        let columns = choices(&self.columns);
        out.push(RecordField::new("status", self.columns.name, columns));
        if let Some(lanes) = &self.lanes {
            out.push(RecordField::new("lane", lanes.name, choices(lanes)));
        }
        out.push(RecordField::new("notes", notes, FieldKind::Text));
        out.push(RecordField::new("person", person, FieldKind::Person));
        if self.kind == Kind::Work {
            out.push(RecordField::new("due", due, FieldKind::Date));
            out.push(RecordField::new("estimate", estimate, FieldKind::Number));
            out.push(RecordField::new("steps", steps, FieldKind::Tasks));
        }
        out
    }

    /// The list with these entries, and the size in which all of it shows with room for `most` cards in a
    /// column of each lane.
    fn list(self, entries: &[Entry<'_>], most: usize, words: &TemplateWords) -> (Object, [f32; 2]) {
        // A template is far below the limits; words that are not make the canvas refuse it.
        let mut list = Records::new(self.title, self.fields(words)).unwrap_or_default();
        list.layout = Layout::Columns;
        list.sections = self.lanes.as_ref().map(|_| Id::new("lane"));
        if self.kind == Kind::Work {
            list.estimate = Some(Id::new("estimate"));
        }
        let choice = |all: &Choices<'_>, at: Option<usize>| {
            let id = all.all.get(at?)?.id.clone();
            Some(RecordValue::Choice(id))
        };
        for entry in entries {
            let Ok(record) = list.add(entry.name, None) else {
                continue;
            };
            let steps = entry.steps.iter().map(|text| CardTask {
                text: (*text).to_owned(),
                done: false,
            });
            let values = [
                ("status", choice(&self.columns, entry.column)),
                (
                    "lane",
                    (self.lanes.as_ref()).and_then(|lanes| choice(lanes, entry.lane)),
                ),
                ("estimate", entry.estimate.map(RecordValue::Number)),
                ("steps", Some(RecordValue::Tasks(steps.collect()))),
            ];
            for (field, value) in values {
                // Not each board has each of these fields.
                let _ = list.set(&record, &Id::new(field), value);
            }
        }
        let all = &self.columns.all;
        let missing = entries.iter().any(|entry| entry.column.is_none());
        let count = all.len() + usize::from(missing);
        let ruled = all.iter().any(|choice| !choice.rule.is_empty());
        let lanes = self.lanes.as_ref().map(|lanes| lanes.all.len());
        let lane = most as f32 * CARD + LAST + lanes.map_or(0.0, |_| LANE);
        let head = TITLE + HEADS + if ruled { RULES } else { 0.0 };
        let high = head + lanes.unwrap_or(1) as f32 * lane;
        let wide = count as f32 * COLUMN + SIDES;
        (Object::Records(list), [wide, high])
    }
}

impl Sheet {
    /// A board at a place. Gives its size.
    fn board(&mut self, at: [f32; 2], (list, size): (Object, [f32; 2])) -> [f32; 2] {
        self.object(list, [at[0], at[1], size[0], size[1]], None);
        size
    }

    /// Empty notes in a line, with what to do with them above.
    fn blank(&mut self, [x, y]: [f32; 2], words: &TemplateWords, colors: &[Hue]) {
        let [.., hint] = &words.fields;
        let wide = colors.len() as f32 * (NOTE + GAP);
        self.text(hint, [x, y, wide], TEXT, TextAlign::Left);
        for (at, color) in colors.iter().enumerate() {
            let place = [x + at as f32 * (NOTE + GAP), y + EDGE];
            self.note("", place, NOTE, *color);
        }
    }
}

/// The goal of a sprint over its board.
fn goal(sheet: &mut Sheet, text: &str, wide: f32) {
    let card = Card {
        title: text.to_owned(),
        ..Card::default()
    };
    sheet.object(Object::Card(card), [EDGE, TOP, wide, 100.0], None);
}

/// Where the board below a goal begins.
const UNDER: f32 = TOP + 100.0 + GAP;

pub(super) fn kanban(words: &TemplateWords) -> Sheet {
    let [
        title,
        open,
        doing,
        review,
        done,
        first,
        second,
        third,
        class,
        urgent,
        usual,
        rule_doing,
        rule_review,
        rule_done,
    ] = &words.kanban;
    let mut sheet = Sheet::new(title);
    let mut columns = states([open, doing, review, done], title);
    columns.all[1] = columns.all[1].clone().limited(3).ruled(rule_doing);
    columns.all[2] = columns.all[2].clone().limited(2).ruled(rule_review);
    columns.all[3] = columns.all[3].clone().ruled(rule_done);
    let lanes = [
        ("urgent", urgent.as_str(), Hue::Red),
        ("usual", usual, Hue::Gray),
    ];
    let board = Board {
        title,
        kind: Kind::Work,
        columns,
        lanes: Some(Choices::new(class, &lanes)),
    };
    let entries = [
        Entry::new(first, 1).lane(0).estimate(3.0),
        Entry::new(second, 0).lane(1).estimate(2.0),
        Entry::new(third, 0).lane(1).estimate(5.0),
    ];
    sheet.board([EDGE, TOP], board.list(&entries, 2, words));
    sheet
}

/// The four usual states of work.
fn states<'a>(names: [&str; 4], field: &'a str) -> Choices<'a> {
    let [open, doing, review, done] = names;
    Choices::new(
        field,
        &[
            ("open", open, Hue::Gray),
            ("doing", doing, Hue::Blue),
            ("review", review, Hue::Violet),
            ("done", done, Hue::Green),
        ],
    )
}

pub(super) fn sprint_board(words: &TemplateWords) -> Sheet {
    let [
        title,
        aim,
        status,
        open,
        doing,
        review,
        done,
        rule_open,
        rule_review,
        rule_done,
        stories @ ..,
        test,
        build,
    ] = &words.sprint_board;
    let mut sheet = Sheet::new(title);
    let mut columns = states([open, doing, review, done], status);
    columns.all[0] = columns.all[0].clone().ruled(rule_open);
    columns.all[1] = columns.all[1].clone().limited(3);
    columns.all[2] = columns.all[2].clone().limited(2).ruled(rule_review);
    columns.all[3] = columns.all[3].clone().ruled(rule_done);
    let board = Board {
        title,
        kind: Kind::Work,
        columns,
        lanes: None,
    };
    let steps = [test.as_str(), build];
    let [first, second, third] = stories;
    let entries = [
        Entry {
            steps: &steps,
            ..Entry::new(first, 1).estimate(5.0)
        },
        Entry::new(second, 0).estimate(3.0),
        Entry::new(third, 0).estimate(2.0),
    ];
    let [wide, _] = sheet.board([EDGE, UNDER], board.list(&entries, 4, words));
    goal(&mut sheet, aim, wide);
    sheet
}

pub(super) fn sprint_planning(words: &TemplateWords) -> Sheet {
    let [
        title,
        aim,
        plan,
        backlog,
        sprint,
        later,
        rule,
        first,
        second,
        third,
        fourth,
        people,
        days,
        one,
        two,
        three,
    ] = &words.sprint_planning;
    let mut sheet = Sheet::new(title);
    let mut columns = Choices::new(
        plan,
        &[
            ("backlog", backlog, Hue::Gray),
            ("sprint", sprint, Hue::Blue),
            ("later", later, Hue::Orange),
        ],
    );
    columns.all[1] = columns.all[1].clone().ruled(rule);
    let board = Board {
        title,
        kind: Kind::Work,
        columns,
        lanes: None,
    };
    let entries = [
        Entry::new(first, 1).estimate(5.0),
        Entry::new(second, 0).estimate(3.0),
        Entry::new(third, 0).estimate(8.0),
        Entry::new(fourth, 2),
    ];
    let [wide, _] = sheet.board([EDGE, UNDER], board.list(&entries, 4, words));
    // Who is there for how long stands beside the board.
    let rows = [
        (people, days.as_str()),
        (one, "10"),
        (two, "8"),
        (three, "5"),
    ];
    let rows = rows.map(|(name, days)| vec![name.clone(), days.to_owned()]);
    let beside = [EDGE + wide + GAP, UNDER];
    sheet.table(beside, vec![180.0, 120.0], rows.to_vec(), 48.0);
    goal(&mut sheet, aim, wide + GAP + 300.0);
    sheet
}

pub(super) fn daily(words: &TemplateWords) -> Sheet {
    let [
        title,
        when,
        before,
        after,
        blocked,
        first,
        second,
        third,
        hint,
        later,
    ] = &words.daily;
    let mut sheet = Sheet::new(title);
    let [_, _, person, ..] = &words.fields;
    let columns = Choices::new(
        when,
        &[
            ("before", before, Hue::Green),
            ("after", after, Hue::Blue),
            ("blocked", blocked, Hue::Red),
        ],
    );
    let lanes = Choices::new(
        person,
        &[
            ("first", first, Hue::Gray),
            ("second", second, Hue::Gray),
            ("third", third, Hue::Gray),
        ],
    );
    let board = Board {
        title,
        kind: Kind::Thought,
        columns,
        lanes: Some(lanes),
    };
    let entries = [Entry::new(hint, 0).lane(0)];
    let [wide, _] = sheet.board([EDGE, TOP], board.list(&entries, 1, words));
    // What takes longer waits until everyone has spoken.
    let left = EDGE + wide + GAP;
    let side = 2.0 * NOTE + 3.0 * GAP;
    let top = 2.0 * GAP + HEADING * 1.25;
    let high = top + 3.0 * (NOTE + GAP);
    sheet.area([left, TOP, side, high], later, Hue::Ink);
    for at in 0..6_u8 {
        let x = left + GAP + f32::from(at % 2) * (NOTE + GAP);
        let y = TOP + top + f32::from(at / 2) * (NOTE + GAP);
        sheet.note("", [x, y], NOTE, Hue::Orange);
    }
    sheet
}

/// A board of thoughts in columns, with empty notes below it.
fn thoughts(title: &str, columns: &[(&str, Hue)], hint: &str, words: &TemplateWords) -> Sheet {
    let mut sheet = Sheet::new(title);
    let [.., column, _] = &words.fields;
    let ids = ["first", "second", "third", "fourth"];
    let all: Vec<_> = (ids.iter().zip(columns))
        .map(|(id, (name, hue))| (*id, *name, *hue))
        .collect();
    let board = Board {
        title,
        kind: Kind::Thought,
        columns: Choices::new(column, &all),
        lanes: None,
    };
    let entries = [Entry::new(hint, 0)];
    let [_, high] = sheet.board([EDGE, TOP], board.list(&entries, 3, words));
    let hues: Vec<Hue> = columns.iter().map(|(_, hue)| *hue).collect();
    let colors: Vec<Hue> = hues.iter().cycle().take(6).copied().collect();
    sheet.blank([EDGE, TOP + high + GAP], words, &colors);
    sheet
}

pub(super) fn retrospective(words: &TemplateWords) -> Sheet {
    let [title, good, bad, learned, next, hint] = &words.retrospective;
    let columns = [
        (good.as_str(), Hue::Green),
        (bad, Hue::Red),
        (learned, Hue::Blue),
        (next, Hue::Yellow),
    ];
    thoughts(title, &columns, hint, words)
}

pub(super) fn start_stop(words: &TemplateWords) -> Sheet {
    let [title, start, stop, go_on, hint] = &words.start_stop;
    let columns = [
        (start.as_str(), Hue::Green),
        (stop, Hue::Red),
        (go_on, Hue::Blue),
    ];
    thoughts(title, &columns, hint, words)
}

pub(super) fn four_ls(words: &TemplateWords) -> Sheet {
    let [title, liked, learned, lacked, longed, hint] = &words.four_ls;
    let columns = [
        (liked.as_str(), Hue::Green),
        (learned, Hue::Blue),
        (lacked, Hue::Orange),
        (longed, Hue::Violet),
    ];
    thoughts(title, &columns, hint, words)
}

pub(super) fn sailboat(words: &TemplateWords) -> Sheet {
    let [title, island, wind, anchor, rocks, next, open, done, hint] = &words.sailboat;
    let mut sheet = Sheet::new(title);
    let (wide, high) = (1_100.0, 760.0);
    let sea = TOP + 400.0;
    let ground = sheet.add(
        Form::Rectangle,
        [EDGE, sea, wide, high - 400.0],
        Some(Hue::Blue),
    );
    ground.look.width = 0.0;
    // Wind from the left, the island at the right, the anchor and the rocks below the water.
    sheet.shape(
        outline(Outline::Cloud),
        [EDGE + 20.0, TOP, 260.0, 130.0],
        wind,
        Hue::Gray,
    );
    sheet.shape(
        outline(Outline::Triangle),
        [EDGE + 800.0, sea - 170.0, 280.0, 200.0],
        island,
        Hue::Yellow,
    );
    sheet.shape(
        outline(Outline::Hexagon),
        [EDGE + 800.0, sea + 210.0, 280.0, 110.0],
        rocks,
        Hue::Orange,
    );
    boat(&mut sheet, [EDGE + 400.0, sea]);
    let weight = [EDGE + 360.0, sea + 250.0, 240.0, 70.0];
    sheet.shape(Form::Rectangle, weight, anchor, Hue::Red);
    let notes = [
        ([EDGE + 20.0, TOP + 150.0], Hue::Green, hint.as_str()),
        ([EDGE + 180.0, TOP + 150.0], Hue::Green, ""),
        ([EDGE + 40.0, sea + 200.0], Hue::Red, ""),
        ([EDGE + 200.0, sea + 200.0], Hue::Red, ""),
        ([EDGE + 640.0, sea + 200.0], Hue::Orange, ""),
        ([EDGE + 700.0, TOP], Hue::Yellow, ""),
        ([EDGE + 860.0, TOP], Hue::Yellow, ""),
    ];
    for (place, color, text) in notes {
        sheet.note(text, place, NOTE, color);
    }
    let columns = [
        ("open", open.as_str(), Hue::Gray),
        ("done", done, Hue::Green),
    ];
    let [.., column, _] = &words.fields;
    let board = Board {
        title: next,
        kind: Kind::Work,
        columns: Choices::new(column, &columns),
        lanes: None,
    };
    sheet.board([EDGE + wide + GAP, TOP], board.list(&[], 4, words));
    sheet
}

/// A boat on the water, whose hull begins at this point.
fn boat(sheet: &mut Sheet, [x, y]: [f32; 2]) {
    let mut part = |points: &[[f32; 2]], fill: Hue| {
        let points: Vec<[f32; 2]> = points.iter().map(|p| [x + p[0], y + p[1]]).collect();
        let element = sheet.add(Form::Rectangle, [0.0; 4], Some(fill));
        let look = element.look;
        *element = Element::line(element.id.clone(), &points, [Head::None; 2]);
        element.look = look;
    };
    let hull = [
        [0.0, -20.0],
        [260.0, -20.0],
        [210.0, 50.0],
        [40.0, 50.0],
        [0.0, -20.0],
    ];
    part(&hull, Hue::Red);
    let sail = [
        [130.0, -300.0],
        [130.0, -40.0],
        [250.0, -40.0],
        [130.0, -300.0],
    ];
    part(&sail, Hue::Yellow);
    let jib = [
        [115.0, -260.0],
        [115.0, -40.0],
        [20.0, -40.0],
        [115.0, -260.0],
    ];
    part(&jib, Hue::Teal);
    // The chain of the anchor.
    part(&[[80.0, 50.0], [80.0, 250.0]], Hue::Gray);
}

pub(super) fn story_map(words: &TemplateWords) -> Sheet {
    let [title, activity, step, story, first, second, later, release] = &words.story_map;
    let mut sheet = Sheet::new(title);
    let steps: Vec<String> = (1..=4).map(|at| format!("{step} {at}")).collect();
    let ids = ["step-1", "step-2", "step-3", "step-4"];
    let columns: Vec<_> = (ids.iter().zip(&steps))
        .map(|(id, name)| (*id, name.as_str(), Hue::Teal))
        .collect();
    let lanes = [
        ("first", first.as_str(), Hue::Green),
        ("second", second, Hue::Blue),
        ("later", later, Hue::Gray),
    ];
    let board = Board {
        title,
        kind: Kind::Work,
        columns: Choices::new(step, &columns),
        lanes: Some(Choices::new(release, &lanes)),
    };
    let mut entries: Vec<Entry<'_>> = (0..4).map(|at| Entry::new(story, at).lane(0)).collect();
    entries.extend([0, 2].map(|at| Entry::new(story, at).lane(1)));
    entries.push(Entry::new(story, 3).lane(2));
    let below = TOP + 80.0 + GAP;
    let [wide, _] = sheet.board([EDGE, below], board.list(&entries, 2, words));
    // An activity spans two steps.
    let half = (wide - GAP) / 2.0;
    for at in 0..2_u8 {
        let x = EDGE + f32::from(at) * (half + GAP);
        let text = format!("{activity} {}", at + 1);
        sheet.card(&text, [x, TOP, half, 80.0]);
    }
    sheet
}

pub(super) fn estimate_wall(words: &TemplateWords) -> Sheet {
    let [title, size, hint, stories @ ..] = &words.estimate_wall;
    let mut sheet = Sheet::new(title);
    let hues = [
        Hue::Green,
        Hue::Teal,
        Hue::Blue,
        Hue::Violet,
        Hue::Orange,
        Hue::Red,
    ];
    let sizes = ["1", "2", "3", "5", "8", "13"];
    let columns: Vec<_> = (sizes.iter().zip(hues))
        .map(|(size, hue)| (*size, *size, hue))
        .collect();
    let board = Board {
        title,
        kind: Kind::Thought,
        columns: Choices::new(size, &columns),
        lanes: None,
    };
    let entries: Vec<Entry<'_>> = (stories.iter())
        .map(|name| Entry {
            name,
            ..Entry::default()
        })
        .collect();
    sheet.text(hint, [EDGE, TOP, 900.0], TEXT, TextAlign::Left);
    let below = TOP + TEXT * 1.25 + GAP;
    sheet.board([EDGE, below], board.list(&entries, 5, words));
    sheet
}

pub(super) fn risk_board(words: &TemplateWords) -> Sheet {
    let [
        title,
        damage,
        small,
        middle,
        severe,
        chance,
        likely,
        possible,
        unlikely,
        risks @ ..,
    ] = &words.risk_board;
    let mut sheet = Sheet::new(title);
    let columns = [
        ("small", small.as_str(), Hue::Green),
        ("middle", middle, Hue::Yellow),
        ("severe", severe, Hue::Red),
    ];
    let lanes = [
        ("likely", likely.as_str(), Hue::Red),
        ("possible", possible, Hue::Yellow),
        ("unlikely", unlikely, Hue::Green),
    ];
    let board = Board {
        title,
        kind: Kind::Work,
        columns: Choices::new(damage, &columns),
        lanes: Some(Choices::new(chance, &lanes)),
    };
    let [first, second, third] = risks;
    let entries = [
        Entry::new(first, 2).lane(1),
        Entry::new(second, 1).lane(0),
        Entry::new(third, 0).lane(2),
    ];
    sheet.board([EDGE, TOP], board.list(&entries, 2, words));
    sheet
}

pub(super) fn eisenhower(words: &TemplateWords) -> Sheet {
    let [
        title,
        urgency,
        urgent,
        calm,
        weight,
        important,
        minor,
        now,
        plan,
        hand_on,
        drop,
    ] = &words.eisenhower;
    let mut sheet = Sheet::new(title);
    let columns = [
        ("urgent", urgent.as_str(), Hue::Red),
        ("calm", calm, Hue::Blue),
    ];
    let lanes = [
        ("important", important.as_str(), Hue::Green),
        ("minor", minor, Hue::Gray),
    ];
    let board = Board {
        title,
        kind: Kind::Work,
        columns: Choices::new(urgency, &columns),
        lanes: Some(Choices::new(weight, &lanes)),
    };
    let entries = [
        Entry::new(now, 0).lane(0),
        Entry::new(plan, 1).lane(0),
        Entry::new(hand_on, 0).lane(1),
        Entry::new(drop, 1).lane(1),
    ];
    let (list, [_, high]) = board.list(&entries, 3, words);
    // Two columns alone would be narrow.
    sheet.board([EDGE, TOP], (list, [2.0 * 370.0 + SIDES, high]));
    sheet
}
