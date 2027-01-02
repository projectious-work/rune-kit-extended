//! The real form of the design, to try it.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{El, ScrollSpec, Tx, col, text};
use rune_kit::Kit;

use super::{Draw, Link};
use crate::model::form::{FormDesign, FormEvent, FormState};
use crate::view::patterns::{Form, FormEdits};
use crate::view::tokens::{Readable, measures, text_roles};

/// The width of a small phone.
const PHONE: f32 = 360.0;

/// The form that the user tries, and the design that it is of.
#[derive(Clone, Debug)]
pub(super) struct Preview {
    of: FormDesign,
    form: Option<FormState>,
    edits: FormEdits,
    /// Whether the user has submitted a complete form.
    done: bool,
}

impl Preview {
    fn of(design: &FormDesign) -> Preview {
        // A design that could be made or read gives a form.
        let form = design.form_state().ok();
        Preview {
            of: design.clone(),
            edits: form.as_ref().map(FormEdits::new).unwrap_or_default(),
            form,
            done: false,
        }
    }
}

impl<S: 'static> Link<S> {
    /// The preview of the present design.
    fn preview<'a>(&self, s: &'a mut S) -> &'a mut Preview {
        let design = (self.design)(s);
        let fits = (self.get)(s).preview.as_ref().filter(|p| p.of == *design);
        let fresh = fits.is_none().then(|| Preview::of(design));
        let slot = &mut (self.get_mut)(s).preview;
        if fresh.is_some() {
            *slot = fresh;
        }
        slot.get_or_insert_with(|| Preview::of(&FormDesign::empty("")))
    }

    fn try_out(&self, s: &mut S, event: FormEvent) {
        let preview = self.preview(s);
        let submits = event == FormEvent::Submit;
        if let Some(form) = &mut preview.form {
            // Nothing is checked outside, so there is nothing to do for the answers.
            let _ = form.apply(event);
            preview.done = submits && form.first_invalid().is_none();
        }
    }
}

pub(super) fn view<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let (kit, state) = (&draw.kit, draw.state);
    let layout = measures(kit);
    let fits = state.preview.as_ref().filter(|p| p.of == *draw.design);
    let preview = fits.map_or_else(|| Cow::Owned(Preview::of(draw.design)), Cow::Borrowed);
    let mut sheet = col()
        .w_full()
        .gap(layout.space.group)
        .padding(layout.space.panel)
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base);
    if !draw.design.title().trim().is_empty() {
        let roles = text_roles(kit);
        let title = text(draw.name(draw.design.title(), ""))
            .readable(kit)
            .role("heading")
            .font(roles.style(roles.h2))
            .color(kit.c.text_base)
            .wrap();
        sheet = sheet.child(title);
    }
    sheet = match &preview.form {
        Some(form) if !form.fields().is_empty() || !form.groups().is_empty() => {
            sheet.child(filled(link, draw, form, &preview))
        }
        _ => sheet.child(note(kit, &draw.texts.preview_empty)),
    };
    if preview.done {
        let done = note(kit, &draw.texts.preview_done)
            .key(draw.key("preview-done"))
            .role("status");
        sheet = sheet.child(done);
    }
    let width = if state.phone {
        PHONE
    } else {
        layout.size.reading
    };
    col()
        .key(draw.key("preview-pane"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .items_center()
                .child(col().w_full().max_w(width).child(sheet)),
        )
}

fn filled<S: 'static>(link: &Link<S>, draw: &Draw<'_>, form: &FormState, preview: &Preview) -> El {
    let (edits, tries) = (link.clone(), link.clone());
    let layout = draw.design.layout();
    Form::new(draw.key("preview"), form, &preview.edits)
        .layout(&layout)
        .wired(
            Rc::new(move |s: &mut S| &mut edits.preview(s).edits),
            Rc::new(move |s: &mut S, event, _: &mut Tx| tries.try_out(s, event)),
        )
        .build_in(&draw.kit, &mut draw.layer.borrow_mut())
}

fn note(kit: &Kit, words: &str) -> El {
    text(words.to_owned())
        .readable(kit)
        .font(kit.ty.body)
        .color(kit.c.text_muted)
        .wrap()
}
