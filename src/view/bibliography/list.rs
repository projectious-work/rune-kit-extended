//! The list of the works, with the ways back to the text.

use crate::view::tokens::Readable;
use rune::{El, LiveRegion, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Markdown, MissingImage};

use super::state::SHOWN;
use super::view::{CitedViewEvent, Link};
use crate::model::base::effort::brief;
use crate::model::bibliography::Reference;
use crate::view::document::{LINK_SCHEMES, LinkTarget, dialect, document_style};
use crate::view::messages::{BibliographyMessages, fill};
use crate::view::tokens::{DocumentTokens, caption, measures, text_roles};

/// The most ways back that a work offers.
const BACKS: usize = 12;
/// The most names of works that are not there.
const MISSING: usize = 20;

pub(super) fn quiet(kit: &Kit, words: impl Into<String>) -> El {
    text(words.into())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
}

fn button<S: 'static>(
    kit: &Kit,
    key: String,
    label: impl Into<String>,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    Button::new(label)
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(press)
        .build(kit)
        .min_h(measures(kit).target)
        .key(key)
}

/// The list below the text; none for a text without works and mistakes.
pub(super) fn list<S: 'static>(link: &Link<S>, s: &S, kit: &Kit) -> Option<El> {
    let state = (link.get)(s);
    let cited = state.cited();
    let works = cited.references();
    if works.is_empty() && cited.missing().is_empty() {
        return None;
    }
    let messages = kit.ext::<BibliographyMessages>();
    let layout = measures(kit);
    let roles = text_roles(kit);
    let title = text(messages.title.clone())
        .readable(kit)
        .role("heading")
        .level(2)
        .font(roles.style(roles.h3))
        .color(kit.c.text_strong)
        .wrap();
    let copy = |part: &str, label: &String, bibtex: bool| {
        let (link, said) = (link.clone(), messages.copied.clone());
        let key = format!("{}/{part}", state.key());
        button(kit, key, label.clone(), move |s: &mut S, tx: &mut Tx| {
            let state = (link.get)(s);
            tx.copy(if bibtex {
                state.bibtex().to_owned()
            } else {
                state.cited().list()
            });
            tx.announce(said.clone(), LiveRegion::Polite);
        })
    };
    let copies = (!works.is_empty()).then(|| {
        row()
            .flex_wrap()
            .gap(layout.space.related)
            .child(copy("copy", &messages.copy, false))
            .child(copy("copy-bibtex", &messages.copy_bibtex, true))
    });
    let head = row()
        .self_stretch()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(layout.space.related)
        .child(title)
        .children(copies);
    let missing = (!cited.missing().is_empty()).then(|| {
        let mut names: Vec<&str> = cited.missing().iter().map(String::as_str).collect();
        let more = names.len() > MISSING;
        names.truncate(MISSING);
        if more {
            names.push("…");
        }
        let names = brief(names.join(", "));
        text(fill(&messages.missing, &[("names", &names)]))
            .readable(kit)
            .key(format!("{}/missing", state.key()))
            .role("status")
            .font(caption(kit))
            .color(kit.ext::<DocumentTokens>().embed_error)
            .wrap_anywhere()
            .self_stretch()
    });
    // All marks take the width of the longest one, so that the works start at one edge.
    let marks = works.iter().map(|work| mark(work).chars().count());
    let longest = marks.max().unwrap_or(0);
    let shown = state.shown.min(works.len());
    let entries = works[..shown].iter().enumerate();
    let entries = entries.map(|(at, own)| work(link, s, (at, own), longest, kit, &messages));
    let more = (shown < works.len()).then(|| {
        let left = (works.len() - shown).to_string();
        let link = link.clone();
        let label = fill(&messages.more, &[("count", &left)]);
        row().child(button(
            kit,
            format!("{}/more", state.key()),
            label,
            move |s: &mut S, _: &mut Tx| (link.get_mut)(s).shown += SHOWN,
        ))
    });
    Some(
        col()
            .key(format!("{}/list", state.key()))
            .role("region")
            .label(messages.title.clone())
            .self_stretch()
            .gap(layout.space.group)
            .child(head)
            .children(missing)
            .child(
                col()
                    .role("list")
                    .label(messages.title.clone())
                    .self_stretch()
                    .gap(layout.space.related)
                    .children(entries.collect::<Vec<_>>()),
            )
            .children(more),
    )
}

/// The number or the letters as the text writes them.
fn mark(work: &Reference) -> String {
    if work.mark.is_empty() {
        String::new()
    } else {
        format!("[{}]", work.mark)
    }
}

fn work<S: 'static>(
    link: &Link<S>,
    s: &S,
    (at, work): (usize, &Reference),
    longest: usize,
    kit: &Kit,
    messages: &BibliographyMessages,
) -> El {
    let state = (link.get)(s);
    let layout = measures(kit);
    let tokens = kit.ext::<DocumentTokens>();
    let here = state.chosen() == Some(at) && !state.in_text;
    let key = state.work_key(at);
    let schemes = LINK_SCHEMES.map(String::from);
    let allowed = schemes.clone();
    let opens = link.clone();
    let words = Markdown::from_shared(state.line(at).unwrap_or_else(|| "".into()))
        .key(format!("{key}/text"))
        .style(document_style(kit))
        .dialect(dialect())
        .selectable(true)
        .missing_image(MissingImage::AltText)
        .link_targets(move |target| LinkTarget::read(target, &allowed).is_some())
        .link_menu(false)
        .on_link_tx(move |s: &mut S, target, tx| {
            if let Some(target) = LinkTarget::read(target, &schemes) {
                opens.tell(s, CitedViewEvent::Link(target), tx);
            }
        })
        .build(kit)
        .w_full();
    let sign = mark(work);
    let sign = (!sign.is_empty()).then(|| {
        // Digits and small letters are about this wide; the text beside never moves.
        let width = longest as f32 * document_style(kit).body_text_style().size * MARK;
        row().w(width).justify_end().child(
            text(sign)
                .readable(kit)
                .font(document_style(kit).body_text_style())
                .color(kit.c.text_muted)
                .single_line(),
        )
    });
    let mut entry = row()
        .key(key)
        .role("listitem")
        .self_stretch()
        .items_start()
        .gap(layout.space.related)
        .padding(layout.space.control)
        .radius(layout.shape.control)
        .children(sign)
        .child(col().grow(1.0).min_w(0.0).child(words).children(backs(
            link,
            s,
            (at, work),
            kit,
            messages,
        )));
    if here {
        entry = entry
            .fill(tokens.search_match)
            .border(layout.shape.line, tokens.search_current);
    }
    entry
}

/// The width of a sign of a mark, as a share of the size of its letters.
const MARK: f32 = 0.62;

/// The ways from a work back to its citations.
fn backs<S: 'static>(
    link: &Link<S>,
    s: &S,
    (at, work): (usize, &Reference),
    kit: &Kit,
    messages: &BibliographyMessages,
) -> Option<El> {
    if work.places.is_empty() {
        return None;
    }
    let state = (link.get)(s);
    let layout = measures(kit);
    let count = work.places.len();
    let came = state.place().filter(|_| state.chosen() == Some(at));
    let came = came.and_then(|place| work.places.iter().position(|own| *own == place));
    // Those near the citation that led here, so that the way back is always among them.
    let first = came.map_or(0, |at| at.saturating_sub(BACKS / 2));
    let first = first.min(count.saturating_sub(BACKS));
    let buttons = (first..count.min(first + BACKS)).filter_map(|number| {
        let place = *work.places.get(number)?;
        let shown = (number + 1).to_string();
        let name = fill(
            &messages.place,
            &[("number", &shown), ("count", &count.to_string())],
        );
        let back = came == Some(number) && !state.in_text;
        let label = if back { messages.back.clone() } else { shown };
        let link = link.clone();
        let button = button(
            kit,
            state.back_key(at, number),
            label,
            move |s: &mut S, tx: &mut Tx| (link.get_mut)(s).go_to_place(at, place, tx),
        );
        Some(if back {
            // Its words are its name; the number stands behind them for assistive technology.
            button.description(name)
        } else {
            button.label(name)
        })
    });
    let mut line = row()
        .role("group")
        .label(messages.places.clone())
        .self_stretch()
        .flex_wrap()
        .items_center()
        .gap(layout.space.related)
        .child(quiet(kit, messages.places.clone()));
    line = line.children(buttons.collect::<Vec<_>>());
    if count > BACKS {
        line = line.child(quiet(
            kit,
            fill(&messages.places_all, &[("count", &count.to_string())]),
        ));
    }
    Some(line)
}
