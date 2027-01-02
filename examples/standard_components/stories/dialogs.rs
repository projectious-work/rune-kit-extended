//! Dialog, popup-list and motion stories that open an overlay layer.

use rune::{El, Stagger, TextEdit, Transition, col, row, text};
use rune_kit_extended::rune_kit::*;

use super::super::G;

use super::{close, contains_ignore_case, flip, is_open, toggle};

pub(super) fn popup_list_composer(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let entries = [
        ("review", "/review", "Review branch changes", &glyphs::SPARKLE, "⏎", false),
        ("compact", "/compact", "Summarize the conversation", &glyphs::FILE_TEXT, "⌘K", false),
        ("search", "/search", "Search workspace files", k.glyph.search, "⌘P", false),
        ("share", "/share", "Create a read-only link", k.glyph.lock, "", true),
    ];
    let q = s.edits[7].text.trim_start_matches('/');
    let filtered: Vec<_> = entries
        .into_iter()
        .filter(|(_, label, desc, ..)| {
            contains_ignore_case(label, q) || contains_ignore_case(desc, q)
        })
        .collect();
    let count = filtered.len();
    let active = s.pick.get("popup-list").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(count.saturating_sub(1));
    let items = filtered.into_iter().map(|(id, label, desc, glyph, hint, disabled)| {
        let mut item = PopupItem::new(id, label)
            .description(desc)
            .leading(rune::icon(glyph, 14.0).color(k.c.icon_muted))
            .disabled(disabled);
        if !hint.is_empty() {
            item = item.trailing(text(hint).selectable(true).selection_color(k.selection()).font(k.ty.small_medium).color(k.c.text_faint));
        }
        item
    });
    PopupList::new("popup-list", "composer")
        .open(is_open(s, "popup-list"))
        .width(320.0)
        .items(items)
        .active((count > 0).then_some(active))
        .on_active(|s: &mut G, i| { s.pick.insert("popup-list".into(), i.to_string()); })
        .on_choose(|s: &mut G, id, _| {
            s.edits[7] = TextEdit::new(format!("/{id} "));
            s.edits[7].focused = true;
            s.open = None;
        })
        .build(k, layer);
    TextInput::new(&s.edits[7])
        .width(Some(320.0))
        .placeholder("Type / for commands or @ to mention…")
        .animate_edit_layout()
        .on_edit(|s: &mut G| &mut s.edits[7])
        .on_change(|s: &mut G, _| { s.open = Some("popup-list".into()); s.pick.insert("popup-list".into(), "0".into()); })
        .build(k)
        .key("composer")
}

pub(super) fn dialog_basic(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    Dialog::new("dialog", "Dialog").description("Description").open(is_open(s, "dialog"))
        .body_padded(true)
        .on_close(close).child(body_text(k, "Dialog body content.")).build(k, layer);
    Button::new("Open dialog").on_press(toggle("dialog")).build(k).key("opener")
}

pub(super) fn dialog_fit(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let actions = row().w_full().padding(16.0).gap(8.0).justify_end()
        .child(Button::new("Cancel").variant(ButtonVariant::Ghost).on_press(close).build(k))
        .child(Button::new("Delete").on_press(close).build(k));
    Dialog::new("dialog-fit", "Delete item?").description("This cannot be undone.").width(400.0).fit()
        .open(is_open(s, "dialog-fit")).on_close(close).child(actions).build(k, layer);
    Button::new("Open confirmation").on_press(toggle("dialog-fit")).build(k).key("opener")
}

pub(super) fn dialog_close_disabled(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let saving = !s.is("dialog-close-enabled");
    let label = if saving { "Autoriser la fermeture" } else { "Bloquer la fermeture" };
    let actions = row().w_full().padding(16.0).gap(8.0).justify_end()
        .child(Button::new(label).variant(ButtonVariant::Ghost).on_press(flip("dialog-close-enabled")).build(k).key("toggle-close"))
        .child(Button::new("Fermer").disabled(saving).on_press(close).build(k).key("confirm"));
    Dialog::new("dialog-close-disabled", "Enregistrer les modifications")
        .description(if saving { "Patientez pendant l'enregistrement." } else { "Enregistrement terminé." })
        .width(400.0).fit()
        .open(is_open(s, "dialog-close-disabled"))
        .close_label("Fermer")
        .close_disabled(saving)
        .on_close(close)
        .child(actions)
        .build(k, layer);
    Button::new("Ouvrir le dialogue").on_press(toggle("dialog-close-disabled")).build(k).key("opener")
}

pub(super) fn motion_focus_modal(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let line = |mark: El, name: &str, about: &str| {
        row().w_full().gap(16.0).center_y()
            .child(row().size(40.0, 40.0).center().radius(k.radius.md).fill(k.c.layer_02).child(mark))
            .child(col().w(0.0).grow(1.0).gap(2.0)
                .child(text(name.to_owned()).selectable(true).selection_color(k.selection()).font(k.ty.body_medium).color(k.c.text_strong))
                .child(text(about.to_owned()).selectable(true).selection_color(k.selection()).font(k.ty.text_small).color(k.c.text_muted).wrap()))
    };
    let body = col().w_full().gap(16.0)
        .child(line(Spinner::new().build(k).key("spinner"), "Loading projects", "The spinner turns while the time is unknown."))
        .child(line(Loader::new().build(k).key("loader"), "Preparing the workspace", "The ring turns for work in the background."));
    let actions = row().w_full().gap(8.0).justify_end()
        .child(Button::new("Cancel").variant(ButtonVariant::Ghost).on_press(close).build(k).key("cancel"))
        .child(Button::new("Done").variant(ButtonVariant::Submit).on_press(close).build(k).key("done"));
    Dialog::new("motion-dialog", "Loading").description("Watch how the dialog opens and closes.")
        .width(440.0).fit().body_padded(true)
        .open(is_open(s, "motion-dialog")).on_close(close)
        .child(body).footer(actions).build(k, layer);
    col().gap(16.0).items_start()
        .child(Button::new("Open dialog").on_press(toggle("motion-dialog")).build(k).key("opener"))
        .child(Switch::new(s.is("switch")).label("Sync").on_toggle(|s: &mut G| s.flip("switch")).build(k).key("switch"))
        .child(Checkbox::new(s.is("check")).label("Remember").on_toggle(|s: &mut G| s.flip("check")).build(k).key("check"))
        .child(SegmentedControl::new(&["First", "Second"], Some(if s.is("second") { 1 } else { 0 }))
            .on_pick(|s: &mut G, i, _| { if s.is("second") != (i == 1) { s.flip("second"); } }).build(k))
}

/// Five rows that rise and fade in one after another (`El::enter_delay` with a `Stagger`) and
/// leave together.
pub(super) fn motion_stagger_list(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const ROWS: [&str; 5] = ["Inbox", "Drafts", "Sent", "Archive", "Trash"];
    let stagger = Stagger::new(0.05);
    let rows = ROWS.iter().enumerate().filter(|_| s.is("rows")).map(|(i, label)| {
        row().key(*label).w(240.0).h(36.0).px(12.0).center_y().fill(k.c.surface_base).radius(k.radius.md)
            .child(text(*label).selectable(true).selection_color(k.selection()).font(k.ty.ui).color(k.c.text_base))
            .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
            .enter_delay(stagger.delay(i, ROWS.len()))
    });
    col().gap(8.0)
        .child(Button::new("Show rows").on_press(|s: &mut G| s.flip("rows")).build(k).key("opener"))
        .child(col().key("rows").gap(4.0).children(rows))
}
