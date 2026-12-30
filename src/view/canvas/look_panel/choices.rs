//! The properties with a few choices each, as signs in one line, and the ends of lines.

use rune::{El, Icon, Tx, TxHandler, col, icon, row};
use rune_kit::SegmentedControl;
use rune_kit::headless::{RadioGroup, RadioItem};

use super::{Draw, Link, Open, signs};
use crate::model::canvas::{
    CanvasFont, Common, Course, Dashes, Hand, Hatch, Head, LookChange, Shared, TextAlign,
};
use crate::view::messages::Written;
use crate::view::tokens::segments;

/// One choice: its value, its name and its sign.
type Choice<'a, T> = (T, &'a String, &'static Icon);

/// A property as a line of signs. `None` if no element has it.
fn signs_of<S: 'static, T: Copy + PartialEq + 'static>(
    (draw, link): (&Draw<'_>, &Link<S>),
    (part, name): (&str, &str),
    now: Option<Common<T>>,
    choices: &[Choice<'_, T>],
    make: fn(T) -> LookChange,
) -> Option<El> {
    let names: Vec<_> = choices.iter().map(|c| (c.1, c.2)).collect();
    let control = |at| SegmentedControl::icons_only(&names, at).icon_size(draw.layout.icon.regular);
    let values = choices.iter().map(|c| c.0).collect();
    property((draw, link), (part, name), now, None, values, control, make)
}

/// A property as a line of choices. `other` writes a value that is none of them.
fn property<S: 'static, T: Copy + PartialEq + 'static>(
    (draw, link): (&Draw<'_>, &Link<S>),
    (part, name): (&str, &str),
    now: Option<Common<T>>,
    other: Option<String>,
    values: Vec<T>,
    control: impl FnOnce(Option<usize>) -> SegmentedControl,
    make: fn(T) -> LookChange,
) -> Option<El> {
    let now = now?;
    let at = now
        .one()
        .and_then(|now| values.iter().position(|v| *v == now));
    let note = draw.mixed(now).or_else(|| other.filter(|_| at.is_none()));
    let key = draw.key(part);
    let label = match &note {
        Some(note) => format!("{name}, {note}"),
        None => name.to_owned(),
    };
    let mut control = control(at).key(key.clone()).label(label);
    for at in 0..values.len() {
        control = control.segment_key(at, format!("{key}/{at}"));
    }
    let change = link.change.clone();
    let control = control.on_pick(move |s: &mut S, at, tx: &mut Tx| {
        if let Some(value) = values.get(at) {
            change(s, make(*value), tx);
        }
    });
    Some(draw.line(part, name, note, control.build(&segments(draw.kit))))
}

/// A number as people write it, with one decimal place at most.
fn number(draw: &Draw<'_>, value: f32) -> String {
    let value = (value * 10.0).round() / 10.0;
    Written::of(draw.kit).number(&value.to_string())
}

/// How areas are filled.
pub(super) fn hatch<S: 'static>(draw: &Draw<'_>, link: &Link<S>, shared: &Shared) -> Option<El> {
    let words = draw.words;
    signs_of(
        (draw, link),
        ("hatch", &words.hatch),
        shared.hatch,
        &[
            (Hatch::Lines, &words.hatch_lines, &signs::LINES),
            (Hatch::Crossed, &words.hatch_crossed, &signs::CROSSED),
            (Hatch::Zigzag, &words.hatch_zigzag, &signs::ZIGZAG),
            (Hatch::Solid, &words.hatch_solid, &signs::SOLID),
        ],
        LookChange::Hatch,
    )
}

/// The properties of lines and edges.
pub(super) fn strokes<S: 'static>(draw: &Draw<'_>, link: &Link<S>, shared: &Shared) -> Vec<El> {
    let (words, with) = (draw.words, (draw, link));
    let widths = [
        (&words.width_thin, &signs::THIN),
        (&words.width_medium, &signs::MEDIUM),
        (&words.width_bold, &signs::BOLD),
        (&words.width_heavy, &signs::HEAVY),
    ];
    let width = shared.width.and_then(Common::one);
    let all = [
        property(
            with,
            ("width", &words.width),
            shared.width,
            width.map(|width| number(draw, width)),
            vec![1.0, 2.0, 4.0, 8.0],
            |at| SegmentedControl::icons_only(&widths, at).icon_size(draw.layout.icon.regular),
            LookChange::Width,
        ),
        signs_of(
            with,
            ("dashes", &words.dashes),
            shared.dashes,
            &[
                (Dashes::Solid, &words.dashes_solid, &signs::MEDIUM),
                (Dashes::Dashed, &words.dashes_dashed, &signs::DASHED),
                (Dashes::Dotted, &words.dashes_dotted, &signs::DOTTED),
            ],
            LookChange::Dashes,
        ),
        signs_of(
            with,
            ("hand", &words.hand),
            shared.hand,
            &[
                (Hand::Ruler, &words.hand_ruler, &signs::RULER),
                (Hand::Calm, &words.hand_calm, &signs::CALM),
                (Hand::Quick, &words.hand_quick, &signs::QUICK),
            ],
            LookChange::Hand,
        ),
        signs_of(
            with,
            ("corners", &words.corners),
            shared.round,
            &[
                (false, &words.corners_sharp, &signs::SHARP),
                (true, &words.corners_round, &signs::ROUND),
            ],
            LookChange::Round,
        ),
        signs_of(
            with,
            ("course", &words.course),
            shared.course,
            &[
                (Course::Sharp, &words.course_sharp, &signs::STRAIGHT),
                (Course::Curved, &words.course_curved, &signs::CURVED),
                (Course::Elbow, &words.course_elbow, &signs::ELBOW),
            ],
            LookChange::Course,
        ),
    ];
    all.into_iter().flatten().collect()
}

/// The properties of texts and labels.
pub(super) fn letters<S: 'static>(draw: &Draw<'_>, link: &Link<S>, shared: &Shared) -> Vec<El> {
    let (words, with) = (draw.words, (draw, link));
    let size = shared.size.and_then(Common::one);
    let sizes = [
        &words.size_small,
        &words.size_medium,
        &words.size_large,
        &words.size_huge,
    ];
    let all = [
        signs_of(
            with,
            ("font", &words.font),
            shared.font,
            &[
                (CanvasFont::Hand, &words.font_hand, &signs::WRITTEN),
                (CanvasFont::Plain, &words.font_plain, &signs::PLAIN),
                (CanvasFont::Code, &words.font_code, &signs::CODE),
            ],
            LookChange::Font,
        ),
        property(
            with,
            ("size", &words.size),
            shared.size,
            size.map(|size| number(draw, size)),
            vec![16.0, 20.0, 28.0, 36.0],
            |at| letter_sizes(draw, &sizes, at),
            LookChange::Size,
        ),
        signs_of(
            with,
            ("align", &words.align),
            shared.align,
            &[
                (TextAlign::Left, &words.align_left, &signs::TEXT_LEFT),
                (TextAlign::Center, &words.align_center, &signs::TEXT_CENTER),
                (TextAlign::Right, &words.align_right, &signs::TEXT_RIGHT),
            ],
            LookChange::Align,
        ),
    ];
    all.into_iter().flatten().collect()
}

/// The sizes as the letter A in four sizes.
fn letter_sizes(draw: &Draw<'_>, names: &[&String], at: Option<usize>) -> SegmentedControl {
    let icons = [
        Some(&signs::LETTER_S),
        Some(&signs::LETTER_M),
        Some(&signs::LETTER_L),
        Some(&signs::LETTER_XL),
    ];
    SegmentedControl::new(names, at)
        .icons(&icons.map(|sign| sign.map(|sign| -> &'static Icon { sign })))
        .icon_only(true)
        .icon_size(draw.layout.icon.regular)
}

/// All ends of lines with their names and signs.
fn heads<'a>(draw: &'a Draw<'_>) -> [(Head, &'a String, &'static [Icon; 2]); 12] {
    let words = draw.words;
    [
        (Head::None, &words.head_none, &signs::NOTHING),
        (Head::Arrow, &words.head_arrow, &signs::ARROW),
        (Head::Triangle, &words.head_triangle, &signs::TRIANGLE),
        (
            Head::TriangleEdge,
            &words.head_triangle_edge,
            &signs::TRIANGLE_EDGE,
        ),
        (Head::Bar, &words.head_bar, &signs::BAR),
        (Head::Dot, &words.head_dot, &signs::DOT),
        (Head::Circle, &words.head_circle, &signs::CIRCLE),
        (Head::Diamond, &words.head_diamond, &signs::DIAMOND),
        (
            Head::DiamondEdge,
            &words.head_diamond_edge,
            &signs::DIAMOND_EDGE,
        ),
        (Head::One, &words.head_one, &signs::ONE),
        (Head::Many, &words.head_many, &signs::MANY),
        (
            Head::OneOrMany,
            &words.head_one_or_many,
            &signs::ONE_OR_MANY,
        ),
    ]
}

/// What stands at the start and at the end of lines: a button each, which folds the choices out.
pub(super) fn ends<S: 'static>(draw: &Draw<'_>, link: &Link<S>, shared: &Shared) -> Vec<El> {
    let both = [(false, shared.start), (true, shared.end)];
    let shown = both.into_iter().filter_map(|(end, now)| Some((end, now?)));
    let lines = shown.flat_map(|(end, now)| {
        let opened = draw.state.open == Some(Open::Head { end });
        let grid = opened.then(|| head_grid(draw, link, end, now));
        [Some(head_line(draw, link, end, now)), grid]
    });
    lines.flatten().collect()
}

fn end_part<'a>(draw: &'a Draw<'_>, end: bool) -> (&'static str, &'a String) {
    if end {
        ("end", &draw.words.end)
    } else {
        ("start", &draw.words.start)
    }
}

fn head_line<S: 'static>(draw: &Draw<'_>, link: &Link<S>, end: bool, now: Common<Head>) -> El {
    let (kit, layout) = (draw.kit, &draw.layout);
    let (part, name) = end_part(draw, end);
    let all = heads(draw);
    let now = now.one().and_then(|now| all.iter().find(|h| h.0 == now));
    let (value, sign) = match now {
        Some((_, value, signs)) => ((*value).clone(), Some(&signs[usize::from(end)])),
        None => (draw.words.mixed.clone(), None),
    };
    let opened = draw.state.open == Some(Open::Head { end });
    let arrow = if opened {
        kit.glyph.chevron_up
    } else {
        kit.glyph.chevron_down
    };
    let get_mut = link.get_mut.clone();
    let button = row()
        .key(draw.key(part))
        .role("button")
        .label(format!("{name}, {value}"))
        .help(value)
        .expanded(opened)
        .h(draw.side())
        .px(layout.space.related)
        .items_center()
        .gap(layout.space.related)
        .radius(layout.shape.control)
        .border(layout.shape.line, kit.c.border_base)
        .hover_fill(kit.c.hover)
        .focus_ring(layout.focus_width, layout.shape.line, kit.c.border_focus)
        .focusable(true)
        .press_on_return()
        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
            get_mut(s).toggle(Open::Head { end });
        }))
        .children(sign.map(|sign| icon(sign, layout.icon.large).color(kit.c.icon_base)))
        .child(icon(arrow, layout.icon.small).color(kit.c.icon_muted));
    draw.line(
        part,
        name,
        sign.is_none().then(|| draw.words.mixed.clone()),
        button,
    )
}

fn head_grid<S: 'static>(draw: &Draw<'_>, link: &Link<S>, end: bool, now: Common<Head>) -> El {
    let (kit, layout) = (draw.kit, &draw.layout);
    let (part, name) = end_part(draw, end);
    let key = draw.key(&format!("{part}/heads"));
    let all = heads(draw);
    let chosen = now
        .one()
        .and_then(|now| all.iter().position(|h| h.0 == now));
    let values = all.map(|h| h.0);
    let items = all.into_iter().enumerate().map(|(at, (_, name, signs))| {
        let (width, edge) = if chosen == Some(at) {
            (layout.shape.line_strong, kit.c.text_base)
        } else {
            (layout.shape.line, kit.c.border_base)
        };
        let sign = icon(&signs[usize::from(end)], layout.icon.regular).color(kit.c.icon_base);
        let visual = row()
            .key(format!("{key}/{at}"))
            .help(name.clone())
            .size(draw.side(), draw.side())
            .items_center()
            .justify_center()
            .radius(layout.shape.control)
            .border(width, edge)
            .hover_fill(kit.c.hover)
            .focus_ring(layout.focus_width, layout.shape.line, kit.c.border_focus)
            .child(sign);
        RadioItem::new(at.to_string(), name.clone()).visual(visual)
    });
    let change = link.change.clone();
    let grid = RadioGroup::new(key.clone())
        .label(name.clone())
        .selected_opt(chosen)
        .container(row().w_full().flex_wrap().gap(layout.space.related))
        .items(items)
        .on_select_tx(move |s: &mut S, at, _: &str, tx: &mut Tx| {
            if let Some(head) = values.get(at) {
                let make = if end {
                    LookChange::End
                } else {
                    LookChange::Start
                };
                change(s, make(*head), tx);
            }
        })
        .build();
    col().key(format!("{key}/line")).w_full().child(grid)
}
