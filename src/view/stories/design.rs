//! One story for each group of the design layer: its fields by name, with what they look like.

use crate::view::tokens::Readable;
use rune::{Color, El, col, el, row, text};
use rune_kit::Kit;

use super::Story;
use crate::view::tokens::{Density, Design, caption, measures};

/// What a story shows beside a name.
enum Show {
    /// A bar of this length.
    Length(f32),
    /// A square with these corners.
    Corner(f32),
    /// A line of this width.
    Line(f32),
    /// A swatch.
    Paint(Color),
    /// A value in words.
    Words(String),
}

/// The longest bar and the side of a square, in points.
const LONGEST: f32 = 200.0;
const SIDE: f32 = 20.0;
/// The width of the names.
const NAMES: f32 = 130.0;

fn line(kit: &Kit, story: &str, name: &str, show: Show) -> El {
    let layout = measures(kit);
    let key = format!("{story}/{name}");
    let small = |s: String| {
        text(s)
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_base)
            .single_line()
    };
    let shown = match show {
        Show::Length(size) => el()
            .size(size.clamp(0.0, LONGEST), layout.space.control)
            .fill(kit.c.icon_base),
        Show::Corner(radius) => el().size(SIDE, SIDE).radius(radius).fill(kit.c.icon_faint),
        Show::Line(width) => el().size(LONGEST, width).fill(kit.c.icon_base),
        Show::Paint(color) => el()
            .size(SIDE, SIDE)
            .fill(color)
            .border(layout.shape.line, kit.c.border_base),
        Show::Words(words) => small(words),
    };
    row()
        .key(key)
        .gap(layout.space.related)
        .items_center()
        .child(small(name.to_owned()).w(NAMES))
        .child(shown)
}

fn group(kit: &Kit, story: &str, name: &str, lines: Vec<(&str, Show)>) -> El {
    let space = measures(kit).space;
    let lines = lines
        .into_iter()
        .map(|(field, show)| line(kit, story, field, show));
    col()
        .key(story.to_owned())
        .role("group")
        .label(name.to_owned())
        .padding(space.page)
        .gap(space.control)
        .fill(kit.c.bg_base)
        .children(lines)
}

fn layer(kit: &Kit) -> Design {
    kit.ext::<Design>().into_owned()
}

macro_rules! story {
    ($name:literal, $label:literal, $build:ident) => {
        Story {
            id: concat!("design.", $name, ".default"),
            component: $label,
            variant: "default",
            states: &["neutral"],
            feature: "patterns",
            fixture: "the fields of the group",
            seed: 0,
            controls: &[],
            expected: &[("group", $label)],
            build: $build,
        }
    };
}

/// A story for each group of the layer.
pub(super) fn stories() -> Vec<Story> {
    vec![
        story!("space", "Space", space),
        story!("text", "TextRoles", text_styles),
        story!("shape", "Shape", shapes),
        story!("level", "Level", levels),
        story!("size", "Size", sizes),
        story!("breakpoint", "Breakpoint", breakpoints),
        story!("motion", "MotionRoles", motion),
        story!("state", "StateRoles", states),
        story!("scrim", "Scrim", scrims),
        story!("icon", "IconRoles", icons),
        story!("density", "Density", densities),
    ]
}

fn space(kit: &Kit) -> El {
    let s = layer(kit).spacing();
    let all = [
        ("s1", s.s1),
        ("s2", s.s2),
        ("s3", s.s3),
        ("s4", s.s4),
        ("s5", s.s5),
        ("s6", s.s6),
        ("s7", s.s7),
        ("s8", s.s8),
        ("s9", s.s9),
        ("hairline", s.hairline),
        ("control", s.control),
        ("related", s.related),
        ("group", s.group),
        ("section", s.section),
        ("panel", s.panel),
        ("page", s.page),
    ];
    let lines = all.map(|(name, size)| (name, Show::Length(size))).into();
    group(kit, "design.space.default", "Space", lines)
}

/// The styles are shown in themselves, one under the other.
fn text_styles(kit: &Kit) -> El {
    let t = layer(kit).text;
    let all = [
        ("display", t.display),
        ("h1", t.h1),
        ("h2", t.h2),
        ("h3", t.h3),
        ("h4", t.h4),
        ("h5", t.h5),
        ("body_large", t.body_large),
        ("body", t.body),
        ("caption", t.caption),
        ("overline", t.overline),
        ("code", t.code),
    ];
    let space = measures(kit).space;
    col()
        .key("design.text.default")
        .role("group")
        .label("TextRoles")
        .padding(space.page)
        .gap(space.control)
        .fill(kit.c.bg_base)
        .children(all.map(|(name, style)| {
            text(name)
                .readable(kit)
                .font(t.style(style))
                .color(kit.c.text_base)
                .single_line()
        }))
}

fn shapes(kit: &Kit) -> El {
    let s = layer(kit).shape;
    let lines = vec![
        ("small", Show::Corner(s.small)),
        ("control", Show::Corner(s.control)),
        ("panel", Show::Corner(s.panel)),
        ("overlay", Show::Corner(s.overlay)),
        ("full", Show::Corner(s.full.min(SIDE / 2.0))),
        ("line", Show::Line(s.line)),
        ("line_strong", Show::Line(s.line_strong)),
    ];
    group(kit, "design.shape.default", "Shape", lines)
}

/// Each level as a card with its surface and shadow.
fn levels(kit: &Kit) -> El {
    let design = layer(kit);
    let (space, shape) = (measures(kit).space, measures(kit).shape);
    let cards = ["page", "card", "floating", "dialog"]
        .into_iter()
        .zip(design.level)
        .map(|(name, level)| {
            let card = col()
                .key(format!("design.level.default/{name}"))
                .padding(space.panel)
                .radius(shape.panel)
                .fill(level.surface)
                .border(shape.line, kit.c.border_muted)
                .child(
                    text(name)
                        .readable(kit)
                        .font(caption(kit))
                        .color(kit.c.text_base),
                );
            level
                .rim
                .iter()
                .chain(&level.shadow)
                .fold(card, |card, &shadow| card.box_shadow(shadow))
        });
    col()
        .key("design.level.default")
        .role("group")
        .label("Level")
        .padding(space.page)
        .gap(space.group)
        .fill(kit.c.page)
        .children(cards.collect::<Vec<_>>())
}

fn sizes(kit: &Kit) -> El {
    let s = layer(kit).size;
    let lines = [
        ("row", s.row),
        ("touch", s.touch),
        ("reading", s.reading),
        ("content", s.content),
        ("gutter", s.gutter),
    ];
    let lines = lines.map(|(n, v)| (n, Show::Words(v.to_string())));
    group(kit, "design.size.default", "Size", lines.into())
}

fn breakpoints(kit: &Kit) -> El {
    let b = layer(kit).breakpoint;
    let lines = [
        ("small", b.small),
        ("medium", b.medium),
        ("large", b.large),
        ("wide", b.wide),
    ];
    let lines = lines.map(|(n, v)| (n, Show::Words(v.to_string())));
    group(kit, "design.breakpoint.default", "Breakpoint", lines.into())
}

fn motion(kit: &Kit) -> El {
    let m = layer(kit).motion;
    let seconds = |v: f32| Show::Words(format!("{v} s"));
    let lines = vec![
        ("micro", seconds(m.micro)),
        ("standard", seconds(m.standard)),
        ("expand", seconds(m.expand)),
        ("page", seconds(m.page)),
        ("enter", Show::Words(format!("{:?}", m.enter))),
        ("leave", Show::Words(format!("{:?}", m.leave))),
    ];
    group(kit, "design.motion.default", "MotionRoles", lines)
}

fn states(kit: &Kit) -> El {
    let s = layer(kit).state;
    let lines = vec![
        ("control_edge", Show::Paint(s.control_edge)),
        ("text_quiet", Show::Paint(s.text_quiet)),
        ("focus", Show::Paint(s.focus)),
        ("focus_width", Show::Line(s.focus_width)),
        ("focus_offset", Show::Length(s.focus_offset)),
        (
            "disabled_opacity",
            Show::Words(s.disabled_opacity.to_string()),
        ),
        ("on_success", Show::Paint(s.on_success)),
        ("on_warning", Show::Paint(s.on_warning)),
        ("on_danger", Show::Paint(s.on_danger)),
        ("on_info", Show::Paint(s.on_info)),
    ];
    group(kit, "design.state.default", "StateRoles", lines)
}

fn scrims(kit: &Kit) -> El {
    let s = layer(kit).scrim;
    let lines = vec![
        ("dialog", Show::Paint(s.dialog)),
        ("palette", Show::Paint(s.palette)),
        ("image", Show::Paint(s.image)),
    ];
    group(kit, "design.scrim.default", "Scrim", lines)
}

fn icons(kit: &Kit) -> El {
    let i = layer(kit).icon;
    let lines = vec![
        ("small", Show::Length(i.small)),
        ("regular", Show::Length(i.regular)),
        ("large", Show::Length(i.large)),
        ("sign", Show::Length(i.sign)),
        ("stroke", Show::Line(i.stroke)),
    ];
    group(kit, "design.icon.default", "IconRoles", lines)
}

/// The distance between related controls and the row height at each density.
fn densities(kit: &Kit) -> El {
    let design = layer(kit);
    let lines = [
        ("Compact", Density::Compact),
        ("Regular", Density::Regular),
        ("Comfortable", Density::Comfortable),
    ];
    let lines = lines.map(|(name, density)| {
        let at = design.clone().with_density(density);
        let words = format!("related {}, row {}", at.spacing().related, at.size.row);
        (name, Show::Words(words))
    });
    group(kit, "design.density.default", "Density", lines.into())
}
