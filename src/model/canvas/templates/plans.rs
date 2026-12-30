//! Templates of fields, notes and tables.

use super::TemplateWords;
use super::build::{EDGE, GAP, HEADING, NOTE, Sheet, TEXT, TOP, outline};
use crate::model::canvas::{CanvasColor, Form, Hue, Outline, TextAlign};

/// Where the things below a heading begin in its field.
const BELOW: f32 = GAP + HEADING * 1.25 + GAP;

/// The left edge of the column or row at `i`, each `size` wide.
fn at(i: usize, start: f32, size: f32, gap: f32) -> f32 {
    start + i as f32 * (size + gap)
}

pub(super) fn brainstorming(words: &TemplateWords) -> Sheet {
    let [title, question, hint, directions @ ..] = &words.brainstorming;
    let mut sheet = Sheet::new(title);
    let wide = 3.0 * NOTE + 4.0 * GAP;
    let all = 3.0 * wide + 2.0 * GAP;
    let asked = [EDGE + all / 2.0 - 190.0, TOP, 380.0, 170.0];
    sheet.shape(outline(Outline::Cloud), asked, question, Hue::Blue);
    let colors = [Hue::Green, Hue::Orange, Hue::Violet];
    let top = TOP + 170.0 + EDGE;
    let high = BELOW + 2.0 * NOTE + 2.0 * GAP;
    for (i, (direction, color)) in directions.iter().zip(colors).enumerate() {
        let x = at(i, EDGE, wide, GAP);
        sheet.area([x, top, wide, high], direction, Hue::Ink);
        for note in 0..6 {
            let place = [
                at(note % 3, x + GAP, NOTE, GAP),
                at(note / 3, top + BELOW, NOTE, GAP),
            ];
            let text = if i + note == 0 { hint.as_str() } else { "" };
            sheet.note(text, place, NOTE, color);
        }
    }
    sheet
}

pub(super) fn retrospective(words: &TemplateWords) -> Sheet {
    let [title, good, bad, learned, next, hint] = &words.retrospective;
    let mut sheet = Sheet::new(title);
    let wide = 2.0 * NOTE + 3.0 * GAP;
    let high = BELOW + 3.0 * NOTE + 3.0 * GAP;
    let columns = [
        (good, Hue::Green),
        (bad, Hue::Red),
        (learned, Hue::Blue),
        (next, Hue::Yellow),
    ];
    for (i, (heading, color)) in columns.into_iter().enumerate() {
        let x = at(i, EDGE, wide, GAP);
        sheet.area([x, TOP, wide, high], heading, Hue::Ink);
        for note in 0..4 {
            let place = [
                at(note % 2, x + GAP, NOTE, GAP),
                at(note / 2, TOP + BELOW, NOTE, GAP),
            ];
            let text = if i + note == 0 { hint.as_str() } else { "" };
            sheet.note(text, place, NOTE, color);
        }
    }
    sheet
}

pub(super) fn kanban(words: &TemplateWords) -> Sheet {
    let [title, columns @ .., first, second, third] = &words.kanban;
    let mut sheet = Sheet::new(title);
    let card = [260.0, 100.0];
    let wide = card[0] + 2.0 * GAP;
    let tasks: [&[&String]; 4] = [&[first, second], &[third], &[], &[]];
    for (i, (column, tasks)) in columns.iter().zip(tasks).enumerate() {
        let x = at(i, EDGE, wide, GAP);
        sheet.area([x, TOP, wide, 520.0], column, Hue::Ink);
        for (row, task) in tasks.iter().enumerate() {
            let y = at(row, TOP + BELOW, card[1], GAP);
            sheet.card(task, [x + GAP, y, card[0], card[1]]);
        }
    }
    sheet
}

pub(super) fn story_map(words: &TemplateWords) -> Sheet {
    let [title, activity, step, story, releases @ ..] = &words.story_map;
    let mut sheet = Sheet::new(title);
    let (side, steps) = (120.0, 6);
    let left = EDGE;
    let wide = steps as f32 * (side + GAP) + GAP;
    // An activity spans two steps.
    for i in 0..steps / 2 {
        let area = [
            at(i, left + GAP, 2.0 * side + GAP, GAP),
            TOP,
            2.0 * side + GAP,
            60.0,
        ];
        sheet.shape(Form::Rectangle, area, activity, Hue::Blue);
    }
    let below = TOP + 60.0 + GAP;
    for i in 0..steps {
        let area = [at(i, left + GAP, side, GAP), below, side, 60.0];
        sheet.shape(Form::Rectangle, area, step, Hue::Teal);
    }
    let first = below + 60.0 + EDGE;
    let high = BELOW + side + GAP;
    for (row, release) in releases.iter().enumerate() {
        let y = at(row, first, high, GAP);
        sheet.area([left, y, wide, high], release, Hue::Ink);
        // Fewer stories for what comes later.
        for i in 0..steps - 2 * row {
            let place = [at(i, left + GAP, side, GAP), y + BELOW];
            let text = if row == 0 { story.as_str() } else { "" };
            sheet.note(text, place, side, Hue::Yellow);
        }
    }
    sheet
}

pub(super) fn journey(words: &TemplateWords) -> Sheet {
    let [title, rest @ ..] = &words.journey;
    let (phases, questions) = rest.split_at(5);
    let mut sheet = Sheet::new(title);
    let (head, wide, high) = (180.0, 200.0, 140.0);
    for (i, phase) in phases.iter().enumerate() {
        let kind = if i == 0 {
            Outline::ChevronStart
        } else {
            Outline::Chevron
        };
        let area = [at(i, EDGE + head, wide, 0.0), TOP, wide + 12.0, 60.0];
        sheet.shape(outline(kind), area, phase, Hue::Blue);
    }
    let first = TOP + 60.0 + GAP;
    let colors = [Hue::Yellow, Hue::Orange, Hue::Teal, Hue::Green];
    for (row, (question, color)) in questions.iter().zip(colors).enumerate() {
        let y = at(row, first, high, GAP);
        let ground = [EDGE, y, head + 5.0 * wide + 12.0, high];
        let element = sheet.add(Form::Rectangle, ground, Some(Hue::Ink));
        element.look.width = 1.0;
        element.look.ink = CanvasColor::Named(Hue::Gray);
        let place = [EDGE + GAP, y + GAP, head - 2.0 * GAP];
        sheet.text(question, place, TEXT, TextAlign::Left);
        for i in 0..phases.len() {
            let x = at(i, EDGE + head, wide, 0.0) + (wide - 100.0) / 2.0;
            sheet.note("", [x, y + GAP], 100.0, color);
        }
    }
    sheet
}

pub(super) fn swot(words: &TemplateWords) -> Sheet {
    let [title, fields @ ..] = &words.swot;
    let mut sheet = Sheet::new(title);
    let (wide, high) = (480.0, 320.0);
    let colors = [Hue::Green, Hue::Red, Hue::Blue, Hue::Orange];
    for (i, (field, color)) in fields.iter().zip(colors).enumerate() {
        let (x, y) = (at(i % 2, EDGE, wide, GAP), at(i / 2, TOP, high, GAP));
        sheet.area([x, y, wide, high], field, color);
    }
    sheet
}

pub(super) fn business_model(words: &TemplateWords) -> Sheet {
    let [
        title,
        partners,
        activities,
        resources,
        value,
        relations,
        channels,
        segments,
        costs,
        revenue,
    ] = &words.business_model;
    let mut sheet = Sheet::new(title);
    // Five columns of two rows, and a third row of two halves.
    let (wide, high) = (260.0, 240.0);
    let x = |i| at(i, EDGE, wide, 0.0);
    let y = |i| at(i, TOP, high, 0.0);
    let half = 2.5 * wide;
    let fields = [
        (partners, [x(0), y(0), wide, 2.0 * high], Hue::Violet),
        (activities, [x(1), y(0), wide, high], Hue::Violet),
        (resources, [x(1), y(1), wide, high], Hue::Violet),
        (value, [x(2), y(0), wide, 2.0 * high], Hue::Yellow),
        (relations, [x(3), y(0), wide, high], Hue::Blue),
        (channels, [x(3), y(1), wide, high], Hue::Blue),
        (segments, [x(4), y(0), wide, 2.0 * high], Hue::Blue),
        (costs, [x(0), y(2), half, 200.0], Hue::Red),
        (revenue, [x(0) + half, y(2), half, 200.0], Hue::Green),
    ];
    for (heading, area, color) in fields {
        sheet.area(area, heading, color);
    }
    sheet
}

pub(super) fn week(words: &TemplateWords) -> Sheet {
    let [title, rest @ ..] = &words.week;
    let (days, times) = rest.split_at(7);
    let mut sheet = Sheet::new(title);
    let mut rows = vec![
        std::iter::once(String::new())
            .chain(days.iter().cloned())
            .collect(),
    ];
    for time in times {
        let mut row = vec![time.clone()];
        row.resize(days.len() + 1, String::new());
        rows.push(row);
    }
    let columns = std::iter::once(120.0).chain(days.iter().map(|_| 160.0));
    sheet.table([EDGE, TOP], columns.collect(), rows, 120.0);
    sheet
}

pub(super) fn decision(words: &TemplateWords) -> Sheet {
    let [title, criterion, weight, a, b, c, criteria @ .., sum] = &words.decision;
    let mut sheet = Sheet::new(title);
    let mut rows = vec![[criterion, weight, a, b, c].map(String::clone).to_vec()];
    for (name, weight) in criteria.iter().zip(["3", "2", "2", "1"]) {
        let row = [name.as_str(), weight, "", "", ""];
        rows.push(row.map(String::from).to_vec());
    }
    rows.push([sum.as_str(), "", "", "", ""].map(String::from).to_vec());
    let columns = vec![200.0, 100.0, 180.0, 180.0, 180.0];
    sheet.table([EDGE, TOP], columns, rows, 48.0);
    sheet
}
