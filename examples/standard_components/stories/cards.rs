//! Cards: a surface with an edge for one thing each. Rune's own `Card` is a block of text beside a coloured
//! rule, so these are built from its smaller parts.

use rune::{El, Icon, TextStyle, col, icon, row, text};
use rune_kit_extended::rune_kit::*;

use super::notes::pressed;
use super::screens::heading;
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::icons as t;

use super::super::G;

fn card(k: &Kit) -> El {
    let surface = col().role("group").radius(k.radius.xl).fill(k.c.surface_raised);
    // The raised elevation draws the edge too.
    k.elevate(surface, &k.elevation.raised)
}

fn title(k: &Kit, name: &str) -> El {
    text(name.to_owned()).selectable(true).selection_color(k.selection()).font(heading(k, 17.0, 600.0)).color(k.c.text_strong).wrap()
}

fn about(k: &Kit, words: &str) -> El {
    text(words.to_owned()).selectable(true).selection_color(k.selection()).font(k.ty.text_small).color(k.c.text_muted).wrap()
}

/// A message card: its icon stands on the colour of its meaning.
fn message(k: &Kit, tone: Option<StateColors>, mark: &'static Icon, name: &str, words: &str, action: &'static str) -> El {
    let (back, ink) = tone.map_or((k.c.layer_02, k.c.icon_base), |tone| (tone.bg, tone.icon));
    card(k)
        .label(name.to_owned())
        .w_full()
        .max_w(520.0)
        .padding(20.0)
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(row().size(40.0, 40.0).center().radius(k.radius.lg).fill(back).child(icon(mark, 22.0).color(ink)))
                .child(
                    col()
                        .w(0.0)
                        .grow(1.0)
                        .gap(4.0)
                        .items_start()
                        .child(title(k, name))
                        .child(about(k, words).w_full())
                        .child(
                            Button::new(action)
                                .variant(ButtonVariant::Outline)
                                .on_press(pressed(action))
                                .build(k)
                                .mt(12.0),
                        ),
                ),
        )
}

pub(super) fn card_normal(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    message(k, None, &t::BRIEFCASE, "Customer portal", "Twelve people work on this project. The next review is on Friday.", "Open project")
}
pub(super) fn card_error(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    message(k, Some(k.c.danger), &t::ALERT_CIRCLE, "Payment failed", "The bank declined the card that ends in 4821. Nothing was charged.", "Change card")
}
pub(super) fn card_warning(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    message(k, Some(k.c.warning), &t::ALERT_TRIANGLE, "Storage is almost full", "9.2 of 10 GB are in use. New files cannot be added soon.", "Free up space")
}
pub(super) fn card_success(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    message(k, Some(k.c.success), &t::CIRCLE_CHECK, "Domain is connected", "Visitors reach the site at its new address from now on.", "Visit site")
}
pub(super) fn card_info(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    message(k, Some(k.c.info), &t::INFO_CIRCLE, "Maintenance on Sunday", "The service rests from 2 to 4 in the morning.", "Read more")
}

fn initials(k: &Kit, letters: &str, size: f32) -> El {
    row().size(size, size).center().radius(size / 2.0).fill(k.c.layer_02).border(1.0, k.c.border_base).child(
        text(letters.to_owned()).selectable(true).selection_color(k.selection())
            .font(TextStyle { size: size * 0.38, line_height: size * 0.5, weight: 600.0, ..k.ty.body })
            .color(k.c.text_base),
    )
}

fn project(k: &Kit) -> El {
    let band = row()
        .w_full()
        .h(96.0)
        .center()
        .corners([k.radius.xl, k.radius.xl, 0.0, 0.0])
        .fill(k.c.info.bg)
        .child(icon(&t::ROCKET, 40.0).color(k.c.info.icon));
    let people = row().gap(6.0).children(["ML", "JT", "AO"].map(|who| initials(k, who, 28.0)));
    card(k).w_full().child(band).child(
        col()
            .w_full()
            .padding(20.0)
            .gap(14.0)
            .child(
                row().w_full().gap(8.0).center_y().justify_between().child(title(k, "Website launch")).child(Badge::new("Active").build(k)),
            )
            .child(about(k, "New pages, a faster shop and a clear way to get in touch."))
            .child(Progress::new(Some(0.68)).label("Progress").show_value().build(k).w_full())
            .child(
                row().w_full().center_y().justify_between().child(people).child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(icon(&t::CALENDAR, 16.0).color(k.c.icon_muted))
                        .child(text("14 May").selectable(true).selection_color(k.selection()).font(k.ty.text_small).color(k.c.text_muted)),
                ),
            ),
    )
}

fn plan(k: &Kit) -> El {
    let line = |words: &str| {
        row()
            .gap(10.0)
            .center_y()
            .child(icon(&t::CHECK, 18.0).color(k.c.success.icon))
            .child(text(words.to_owned()).selectable(true).selection_color(k.selection()).font(k.ty.body).color(k.c.text_base))
    };
    card(k)
        .w_full()
        .padding(24.0)
        .gap(18.0)
        .child(col().gap(4.0).child(title(k, "Team")).child(about(k, "For groups that plan together.")))
        .child(
            row()
                .gap(8.0)
                .items_end()
                .child(text("24 €").selectable(true).selection_color(k.selection()).font(heading(k, 34.0, 700.0)).color(k.c.text_strong))
                .child(about(k, "a month for each person").mb(6.0)),
        )
        .child(col().gap(8.0).children(["Unlimited projects", "100 GB for files", "Help within one day"].map(line)))
        .child(
            Button::new("Choose Team").variant(ButtonVariant::Submit).control_size(ControlSize::Large).on_press(pressed("Choose Team")).build(k).w_full(),
        )
}

fn figure(k: &Kit) -> El {
    card(k)
        .w_full()
        .padding(20.0)
        .gap(10.0)
        .child(
            row().w_full().center_y().justify_between().child(about(k, "Open invoices")).child(icon(&t::CREDIT_CARD, 20.0).color(k.c.icon_muted)),
        )
        .child(text("12 480 €").selectable(true).selection_color(k.selection()).font(heading(k, 30.0, 700.0)).color(k.c.text_strong))
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    row().px(8.0).h(24.0).center().radius(12.0).fill(k.c.success.bg).child(
                        text("−8 %").selectable(true).selection_color(k.selection()).font(TextStyle { weight: 600.0, ..k.ty.text_small }).color(k.c.success.fg),
                    ),
                )
                .child(about(k, "less than last month")),
        )
}

fn person(k: &Kit) -> El {
    card(k)
        .w_full()
        .padding(20.0)
        .gap(16.0)
        .child(
            row()
                .gap(14.0)
                .center_y()
                .child(initials(k, "ML", 48.0))
                .child(col().gap(2.0).child(title(k, "Mira Lindqvist")).child(about(k, "Designer, Hamburg"))),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(Button::new("Message").icon(&t::MAIL).variant(ButtonVariant::Outline).on_press(pressed("Message")).build(k))
                .child(Button::new("Profile").variant(ButtonVariant::Ghost).on_press(pressed("Profile")).build(k)),
        )
}

/// Cards as applications use them: a project, a price, a figure and a person.
pub(super) fn gallery(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let column = || col().w(0.0).grow(1.0).min_w(260.0).gap(20.0);
    row()
        .w_full()
        .gap(20.0)
        .items_start()
        .flex_wrap()
        .child(column().child(project(k)).child(person(k)))
        .child(column().child(plan(k)).child(figure(k)))
}
