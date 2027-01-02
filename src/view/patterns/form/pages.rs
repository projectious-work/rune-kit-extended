//! The pages, sections and columns of a form (`form-designer`), and what its last button and Enter do.

use rune::{El, LiveRegion, Tx, col, row, text};
use rune_kit::{Button, Kit};

use super::{Edits, Form, Handler};
use crate::model::base::{Id, effort};
use crate::model::form::{FormEvent, FormLayout, FormSection, Shown};
use crate::view::messages::{InputMessages, Messages, fill};
use crate::view::tokens::{Readable, caption, measures, text_roles};

/// Two fields stand beside each other where each has this part of the width of reading text.
const SHARES: f32 = 3.0;

/// The field that keeps a form or a page from going on.
#[derive(Clone)]
pub(super) struct Stop {
    /// The key of the field.
    key: String,
    /// Its page, if the form has several.
    page: Option<usize>,
}

/// What the button at the end, and Enter in a field of one line, do.
#[derive(Clone)]
pub(super) struct Done {
    stop: Option<Stop>,
    turn: Option<Turn>,
}

/// The way to another page.
#[derive(Clone)]
struct Turn {
    to: usize,
    /// The fields that the user is done with, whose errors show from now on.
    leaves: Vec<Id>,
    /// The first field of the other page.
    first: Option<String>,
    /// What a screen reader says there.
    said: String,
}

impl Done {
    pub(super) fn submit(stop: Option<Stop>) -> Done {
        Done { stop, turn: None }
    }

    /// Submits or turns the page, or moves the focus to the field that stops it and brings that into
    /// view.
    pub(super) fn carry_out<S>(
        &self,
        s: &mut S,
        handler: &Handler<S>,
        edits: &Edits<S>,
        tx: &mut Tx,
    ) {
        match &self.turn {
            Some(turn) => {
                for field in &turn.leaves {
                    handler(s, FormEvent::Left(field.clone()), tx);
                }
            }
            None => handler(s, FormEvent::Submit, tx),
        }
        if let Some(stop) = &self.stop {
            if let Some(page) = stop.page.filter(|page| edits(s).page != *page) {
                edits(s).page = page;
                tx.focus_when_shown(stop.key.clone(), true);
            } else {
                tx.focus(stop.key.clone(), true);
                // The focus alone does not scroll, and the field is often above the button.
                tx.scroll_into_view(stop.key.clone());
            }
        } else if let Some(turn) = &self.turn {
            edits(s).page = turn.to;
            if let Some(first) = &turn.first {
                tx.focus_when_shown(first.clone(), true);
            }
            tx.announce(turn.said.clone(), LiveRegion::Polite);
        }
    }
}

/// A page that has something to show.
struct Leaf<'a> {
    /// Its place among all pages.
    at: usize,
    title: &'a str,
    sections: Vec<(&'a FormSection, Vec<Shown<'a>>)>,
}

fn id<'a>(part: &Shown<'a>) -> &'a Id {
    match part {
        Shown::Field(field) => &field.spec().id,
        Shown::Group(group) => &group.spec().id,
    }
}

fn is_visible(part: &Shown<'_>) -> bool {
    match part {
        Shown::Field(field) => field.visible(),
        Shown::Group(group) => group.visible(),
    }
}

impl Form<'_> {
    /// The key of the first field whose value is refused, of all or of these.
    pub(super) fn first_invalid(&self, among: Option<&[Id]>) -> Option<Stop> {
        let field = match among {
            None => self.form.first_invalid(),
            Some(all) => self.form.first_invalid_of(all),
        };
        field.map(|id| Stop {
            key: self.field_key(id),
            page: None,
        })
    }

    fn field_key(&self, id: &Id) -> String {
        format!("{}/field/{}", self.key, id.key_part())
    }

    /// The visible fields of a part, those of its rows included.
    fn fields_of(&self, part: &Shown<'_>) -> Vec<Id> {
        match part {
            Shown::Field(field) => vec![field.spec().id.clone()],
            Shown::Group(group) => {
                let id = group.spec().id.as_str();
                let rows = group.rows().iter();
                let fields = rows.flat_map(|row| self.form.row_fields(id, *row));
                let shown = fields.filter(|f| f.visible());
                shown.map(|f| f.spec().id.clone()).collect()
            }
        }
    }

    /// The pages with at least one visible part.
    fn leaves<'b>(&'b self, layout: &'b FormLayout, rest: &'b FormSection) -> Vec<Leaf<'b>> {
        let parts: Vec<Shown<'_>> = self.form.layout().filter(is_visible).collect();
        let named = |section: &FormSection, part: &Shown<'_>| section.parts.contains(id(part));
        let sections = |page: usize| layout.pages.get(page).map_or(&[][..], |p| &p.sections);
        let count = layout.pages.len().max(1);
        let all = (0..count).map(|at| {
            let mut out: Vec<(&FormSection, Vec<Shown<'_>>)> = Vec::new();
            for section in sections(at) {
                let own = section.parts.iter();
                let own = own.filter_map(|name| parts.iter().find(|part| id(part) == name));
                out.push((section, own.cloned().collect()));
            }
            if at + 1 == count {
                let unnamed = |part: &&Shown<'_>| {
                    let mut all = layout.pages.iter().flat_map(|p| &p.sections);
                    !all.any(|s| named(s, part))
                };
                out.push((rest, parts.iter().filter(unnamed).cloned().collect()));
            }
            out.retain(|(_, parts)| !parts.is_empty());
            Leaf {
                at,
                title: layout.pages.get(at).map_or("", |p| &p.title),
                sections: out,
            }
        });
        all.filter(|leaf| !leaf.sections.is_empty()).collect()
    }

    /// The form with its pages: the one that shows, and the buttons to the others.
    pub(super) fn pages(
        &self,
        kit: &Kit,
        messages: &Messages,
        layout: &FormLayout,
        layer: &mut Vec<El>,
    ) -> El {
        let texts = kit.ext::<InputMessages>();
        let rest = FormSection::default();
        let leaves = self.leaves(layout, &rest);
        // A page that lost its last visible field gives way to the one before it.
        let now = leaves.iter().rposition(|leaf| leaf.at <= self.edits.page);
        let now = now.unwrap_or(0);
        let fields = |leaf: &Leaf<'_>| -> Vec<Id> {
            let parts = leaf.sections.iter().flat_map(|(_, parts)| parts);
            parts.flat_map(|part| self.fields_of(part)).collect()
        };
        let place = |at: usize| {
            let (page, count) = ((at + 1).to_string(), leaves.len().to_string());
            fill(&texts.form_page, &[("page", &page), ("count", &count)])
        };
        let turn = |to: usize, leaves_fields: Vec<Id>| Turn {
            to: leaves[to].at,
            leaves: leaves_fields,
            first: fields(&leaves[to]).first().map(|id| self.field_key(id)),
            said: format!("{} {}", place(to), leaves[to].title),
        };
        let done = if now + 1 < leaves.len() {
            let own = fields(&leaves[now]);
            Done {
                stop: self.first_invalid(Some(&own)),
                turn: Some(turn(now + 1, own)),
            }
        } else {
            let mut stop = self.first_invalid(None);
            if let Some(stop) = &mut stop {
                let has =
                    |leaf: &&Leaf<'_>| fields(leaf).iter().any(|f| self.field_key(f) == stop.key);
                stop.page = leaves.iter().find(has).map(|leaf| leaf.at);
            }
            Done::submit(stop)
        };
        let mut root = self.root(kit, messages);
        if let Some(leaf) = leaves.get(now) {
            root = root.children(self.page_head(kit, leaf, (leaves.len() > 1).then(|| place(now))));
            for (at, (section, parts)) in leaf.sections.iter().enumerate() {
                let key = format!("{}/page/{}/section/{at}", self.key, leaf.at);
                root = root.child(self.section(kit, messages, key, section, parts, &done, layer));
            }
        }
        let mut buttons = row()
            .flex_wrap()
            .gap(measures(kit).space.related)
            .child(self.forward(kit, messages, &texts, done));
        if now > 0 {
            let back = Done {
                stop: None,
                turn: Some(turn(now - 1, Vec::new())),
            };
            let button = Button::new(texts.form_back.clone()).press_on_return(true);
            let button = match &self.wire {
                Some(wire) => button.on_press(wire.submit(back)),
                None => button.disabled(true),
            };
            buttons = buttons.child(button.build(kit).key(format!("{}/back", self.key)));
        }
        root.child(buttons)
    }

    /// The button to the next page, or the one that submits.
    fn forward(&self, kit: &Kit, messages: &Messages, texts: &InputMessages, done: Done) -> El {
        if done.turn.is_none() {
            return self.submit_button(kit, messages, done);
        }
        let button = Button::new(texts.form_next.clone())
            .variant(rune_kit::ButtonVariant::Contrast)
            .press_on_return(true);
        let button = match &self.wire {
            Some(wire) => button.on_press(wire.submit(done)),
            None => button.disabled(true),
        };
        button.build(kit).key(format!("{}/next", self.key))
    }

    fn page_head(&self, kit: &Kit, leaf: &Leaf<'_>, place: Option<String>) -> Option<El> {
        let roles = text_roles(kit);
        let title = (!leaf.title.is_empty()).then(|| {
            text(effort::name(leaf.title).into_owned())
                .readable(kit)
                .key(format!("{}/page/{}/title", self.key, leaf.at))
                .role("heading")
                .font(roles.style(roles.h3))
                .color(kit.c.text_base)
                .wrap()
        });
        let place = place.map(|place| {
            text(place)
                .readable(kit)
                .key(format!("{}/page", self.key))
                .font(caption(kit))
                .color(kit.c.text_muted)
        });
        if title.is_none() && place.is_none() {
            return None;
        }
        let head = col().w_full().gap(measures(kit).space.control);
        Some(head.children(place).children(title))
    }

    #[allow(clippy::too_many_arguments, reason = "what every part of a form needs")]
    fn section(
        &self,
        kit: &Kit,
        messages: &Messages,
        key: String,
        section: &FormSection,
        parts: &[Shown<'_>],
        done: &Done,
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let mut out = col()
            .key(key)
            .w_full()
            .gap(layout.space.group)
            .items_start();
        if !section.title.is_empty() {
            let roles = text_roles(kit);
            let title = effort::name(&section.title).into_owned();
            let heading = text(title.clone())
                .readable(kit)
                .key("heading")
                .role("heading")
                .font(roles.style(roles.h4))
                .color(kit.c.text_base)
                .wrap();
            out = out.role("group").label(title).child(heading);
        }
        if !section.two_columns {
            let parts = parts.iter();
            let parts = parts.filter_map(|part| self.part(kit, messages, part, done, layer));
            return out.children(parts);
        }
        let least = layout.size.reading / SHARES;
        let pair = || {
            row()
                .w_full()
                .flex_wrap()
                .items_start()
                .gap(layout.space.group)
        };
        let cell = || col().w(least).min_w(least).grow(1.0);
        // The field at the left that has nothing beside it yet.
        let mut left: Option<El> = None;
        for part in parts {
            let wide = matches!(part, Shown::Group(_)) || section.wide.contains(id(part));
            let Some(shown) = self.part(kit, messages, part, done, layer) else {
                continue;
            };
            out = match (wide, left.take()) {
                (true, before) => out
                    .children(before.map(|before| pair().child(before).child(cell())))
                    .child(shown),
                (false, Some(before)) => out.child(pair().child(before).child(cell().child(shown))),
                (false, None) => {
                    left = Some(cell().child(shown));
                    out
                }
            };
        }
        out.children(left.map(|left| pair().child(left).child(cell())))
    }
}
