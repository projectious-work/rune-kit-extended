//! One conversation: what it is about, its comments, and the field for an answer.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Key, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, TextArea};

use super::state::{Comment, CommentThread, CommentsState, Work};
use super::view::{CommentEvent, Link};
use crate::model::base::Id;
use crate::model::base::effort::{Room, brief, name};
use crate::model::base::unseen::revealed_name;
use crate::view::messages::{CommentMessages, fill};
use crate::view::tokens::{caption, measures, text_roles};

/// The lines that a conversation shows of what it is about.
const LINES: usize = 3;
/// The lines of a field: at first, and at most before it scrolls.
const ROWS: (usize, usize) = (2, 8);

/// What draws the conversations.
#[derive(Clone)]
pub(super) struct Cards<S> {
    pub(super) link: Link<S>,
    pub(super) kit: Kit,
    /// What the texts of all comments in view may cost.
    pub(super) room: Rc<Room>,
}

/// A field with its buttons.
pub(super) struct Form<'a> {
    pub(super) work: Work,
    pub(super) key: String,
    /// The name of the field.
    pub(super) name: &'a String,
    /// The button that sends.
    pub(super) send: &'a String,
    /// Whether there is a button that closes the field.
    pub(super) leaves: bool,
    /// What stands before the buttons.
    pub(super) lead: Option<El>,
}

impl<S: 'static> Cards<S> {
    /// The box of a conversation; the one that is open stands out.
    pub(super) fn frame(&self, active: bool) -> El {
        let layout = measures(&self.kit);
        let c = &self.kit.c;
        let line = if active { c.icon_accent } else { c.border_base };
        col()
            .w_full()
            .min_w(0.0)
            .padding(layout.space.group)
            .gap(layout.space.group)
            .radius(layout.shape.panel)
            .border(layout.shape.line, line)
            .fill(c.bg_base)
    }

    /// The words that a conversation is about.
    pub(super) fn about(&self, words: &str) -> El {
        let layout = measures(&self.kit);
        row()
            .self_stretch()
            .gap(layout.space.related)
            .child(
                el().w(layout.shape.line_strong)
                    .self_stretch()
                    .fill(self.kit.c.border_base),
            )
            .child(
                text(name(words))
                    .readable(&self.kit)
                    .font(caption(&self.kit))
                    .color(self.kit.c.text_muted)
                    .wrap()
                    .max_lines(LINES)
                    .grow(1.0)
                    .w(0.0)
                    .min_w(0.0),
            )
    }

    /// The words of a conversation, which lead to their place and open it.
    fn opener(&self, thread: &CommentThread, key: String) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let (link, id) = (self.link.clone(), thread.id.clone());
        let (keys, own) = (self.link.clone(), thread.id.clone());
        let opener = self
            .about(&thread.about)
            .key(key)
            .role("button")
            .label(name(&thread.about))
            .min_h(layout.target)
            .items_center()
            .radius(layout.shape.small)
            .focusable(true)
            .focus_ring(
                layout.shape.line_strong,
                layout.space.hairline,
                kit.c.border_focus,
            )
            .on_press(self.link.press(move |s, tx| link.open(s, &id, tx)));
        // A picture in a story has no state that a key could change.
        if self.link.still {
            return opener;
        }
        opener.on_key(move |s: &mut S, event, tx| {
            let opens = match &event.key {
                Key::Enter => true,
                Key::Text(t) => t == " ",
                _ => false,
            };
            if opens {
                keys.open(s, &own, tx);
            }
            opens
        })
    }

    /// What the host could not do in a conversation that is not open or does not show.
    pub(super) fn failed(&self, state: &CommentsState) -> Option<El> {
        let (work, thread) = state.failed_elsewhere()?;
        let key = format!("{}/failed", state.key);
        let opener = thread.map(|thread| self.opener(thread, format!("{key}/open")));
        let messages = self.kit.ext::<CommentMessages>();
        let state_mut = Rc::clone(&self.link.state_mut);
        let dismiss = Button::new(messages.dismiss.clone())
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(self.link.press(move |s, tx| {
                let state = state_mut(s);
                state.failed = None;
                tx.focus(state.scroll_key(), tx.by_keys());
            }));
        let dismiss = dismiss.build(&self.kit).key(format!("{key}/dismiss"));
        let frame = self.frame(false).key(key).children(opener);
        let frame = frame.children(self.trouble(state, work));
        Some(frame.child(row().self_stretch().child(self.high(dismiss))))
    }

    pub(super) fn card(&self, state: &CommentsState, at: usize) -> El {
        let Some(thread) = state.threads.get(at) else {
            return el();
        };
        let kit = &self.kit;
        let messages = kit.ext::<CommentMessages>();
        let active = state.active.as_ref() == Some(&thread.id);
        let key = state.thread_key(&thread.id);
        let first = thread.comments.first();
        let author = first.map(|c| c.author.clone()).unwrap_or_default();
        let author = revealed_name(&author);
        let name = if first.is_some() {
            fill(&messages.conversation, &[("name", &name(&author))])
        } else {
            // Nobody has said anything about the place yet.
            name(&thread.about).into_owned()
        };
        let about = self.opener(thread, format!("{key}/open"));
        let lost = thread.lost.then(|| {
            text(messages.lost.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.warning.fg)
                .wrap()
        });
        let comments = thread.comments.iter().enumerate();
        let comments = comments.map(|(n, comment)| self.comment(state, thread, comment, n == 0));
        let mut resolve = self
            .link
            .writes()
            .then(|| self.resolve(state, thread, &key));
        // The first words about a place are no answer.
        let says = if first.is_some() {
            &messages.reply
        } else {
            &messages.add
        };
        let reply = (active && !thread.resolved && self.link.writes()).then(|| {
            let form = Form {
                work: Work::Reply(thread.id.clone()),
                key: format!("{key}/reply"),
                name: says,
                send: says,
                leaves: false,
                lead: resolve.take(),
            };
            self.form(state, form)
        });
        self.frame(active)
            .key(key.clone())
            .role("group")
            .label(name)
            .child(about)
            .children(lost)
            .children(comments)
            .children(reply.into_iter().flatten())
            .children(resolve.map(|button| row().self_stretch().child(button)))
            .children(self.trouble(state, &Work::Resolve(thread.id.clone())))
    }

    /// The button that ends a conversation or opens it again.
    fn resolve(&self, state: &CommentsState, thread: &CommentThread, key: &str) -> El {
        let messages = self.kit.ext::<CommentMessages>();
        let name = if thread.resolved {
            &messages.reopen
        } else {
            &messages.resolve
        };
        let (link, id, resolved) = (self.link.clone(), thread.id.clone(), !thread.resolved);
        let press = self.link.press(move |s, tx| {
            let work = Work::Resolve(id.clone());
            let state = (link.state_mut)(s);
            if let Some(request) = state.begin(work) {
                tx.focus(state.scroll_key(), tx.by_keys());
                let thread = id.clone();
                let event = CommentEvent::Resolve {
                    request,
                    thread,
                    resolved,
                };
                link.emit(s, event, tx);
            }
        });
        let button = Button::new(name.clone())
            .variant(ButtonVariant::Neutral)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .disabled(state.waiting.is_some())
            .on_press(press);
        self.high(button.build(&self.kit).key(format!("{key}/resolve")))
    }

    /// A small button that a finger still finds.
    fn high(&self, button: El) -> El {
        button.min_h(measures(&self.kit).target)
    }

    /// Says why the host could not do something.
    fn trouble(&self, state: &CommentsState, work: &Work) -> Option<El> {
        let messages = self.kit.ext::<CommentMessages>();
        let reason = state.reason(work)?;
        Some(self.alert(brief(fill(&messages.failed, &[("reason", reason)]))))
    }

    fn alert(&self, words: String) -> El {
        text(words.clone())
            .readable(&self.kit)
            .role("alert")
            .label(words)
            .font(caption(&self.kit))
            .color(self.kit.c.danger.fg)
            .wrap()
    }

    fn comment(
        &self,
        state: &CommentsState,
        thread: &CommentThread,
        comment: &Comment,
        first: bool,
    ) -> El {
        let kit = &self.kit;
        let messages = kit.ext::<CommentMessages>();
        let layout = measures(kit);
        let roles = text_roles(kit);
        let ids = (thread.id.clone(), comment.id.clone());
        let id = &comment.id;
        let key = format!("{}/comment/{}", state.thread_key(&thread.id), id.key_part());
        let mut strong = roles.style(roles.body);
        strong.weight = kit.ty.ui_medium.weight;
        let when = if comment.edited {
            format!("{} · {}", comment.when, messages.edited)
        } else {
            comment.when.clone()
        };
        let head = row()
            .key(format!("{key}/head"))
            .self_stretch()
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            .child(
                text(name(&revealed_name(&comment.author)))
                    .readable(kit)
                    .font(strong)
                    .color(kit.c.text_base)
                    .wrap()
                    .min_w(0.0),
            )
            .child(
                text(name(&when))
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .wrap()
                    .min_w(0.0),
            );
        let out = col()
            .key(key.clone())
            .self_stretch()
            .gap(layout.space.control)
            .child(head);
        let edit = Work::Edit(ids.0.clone(), ids.1.clone());
        if self.link.writes() && state.field(&edit).is_some() {
            let form = Form {
                work: edit,
                key: format!("{key}/edit-field"),
                name: &messages.edit,
                send: &messages.save,
                leaves: true,
                lead: None,
            };
            return out.children(self.form(state, form));
        }
        // One that is too much work with the others ends early; it is all there once it is open.
        let active = state.active.as_ref() == Some(&thread.id);
        let shown = if active {
            self.room.coded(comment.text.clone())
        } else {
            self.room.text(comment.text.clone())
        };
        let pieces_of = self.room.whole(&shown).into_iter().map(|piece| {
            text(piece.to_owned())
                .font(roles.style(roles.body))
                .color(kit.c.text_base)
                .wrap()
                .min_w(0.0)
                .selectable(true)
                .selection_color(kit.selection())
        });
        let words = col()
            .key(format!("{key}/words"))
            .selection_group(true)
            .self_stretch();
        let out = out.child(words.children(pieces_of));
        if !active || !comment.own || !self.link.writes() {
            return out;
        }
        if state.asking.as_ref() == Some(&ids) {
            return out.child(self.question(state, ids, &key, first));
        }
        out.child(self.own(&ids, comment, &key))
    }

    /// The buttons below a comment of the user.
    fn own(&self, ids: &(Id, Id), comment: &Comment, key: &str) -> El {
        let messages = self.kit.ext::<CommentMessages>();
        let small = |name: &String, id: &str, press| {
            let button = Button::new(name.clone())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .on_press(press);
            self.high(button.build(&self.kit).key(format!("{key}/{id}")))
        };
        let state_mut = Rc::clone(&self.link.state_mut);
        let (own, words) = (ids.clone(), comment.text.clone());
        let focus = format!("{key}/edit-field");
        let edit = self.link.press(move |s, tx| {
            state_mut(s).edit(&own.0, &own.1, &words);
            tx.focus(focus.clone(), tx.by_keys());
        });
        let own = ids.clone();
        let focus = format!("{key}/keep");
        let state_mut = Rc::clone(&self.link.state_mut);
        let delete = self.link.press(move |s, tx| {
            state_mut(s).asking = Some(own.clone());
            tx.focus(focus.clone(), tx.by_keys());
        });
        row()
            .self_stretch()
            .gap(measures(&self.kit).space.related)
            .child(small(&messages.edit, "edit", edit))
            .child(small(&messages.delete, "delete", delete))
    }

    /// Asks before a comment goes.
    fn question(
        &self,
        state: &CommentsState,
        (thread, comment): (Id, Id),
        key: &str,
        first: bool,
    ) -> El {
        let messages = self.kit.ext::<CommentMessages>();
        let layout = measures(&self.kit);
        let words = if first {
            &messages.delete_all_question
        } else {
            &messages.delete_question
        };
        let work = Work::Delete(thread.clone(), comment.clone());
        let (link, own) = (self.link.clone(), work.clone());
        let keep = self.link.press(move |s, tx| link.leave(s, &own, tx));
        let (link, own) = (self.link.clone(), work.clone());
        let delete = self.link.press(move |s, tx| {
            let state = (link.state_mut)(s);
            if let Some(request) = state.begin(own.clone()) {
                tx.focus(state.scroll_key(), tx.by_keys());
                let event = CommentEvent::Delete {
                    request,
                    thread: thread.clone(),
                    comment: comment.clone(),
                };
                link.emit(s, event, tx);
            }
        });
        let button = |name: &String, variant, id: &str, press| {
            let button = Button::new(name.clone())
                .variant(variant)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .disabled(state.waiting.is_some())
                .on_press(press);
            self.high(button.build(&self.kit).key(format!("{key}/{id}")))
        };
        col()
            .role("group")
            .label(words.clone())
            .self_stretch()
            .gap(layout.space.related)
            .child(
                text(words.clone())
                    .readable(&self.kit)
                    .font(self.kit.ty.ui)
                    .color(self.kit.c.text_base)
                    .wrap(),
            )
            .child(
                row()
                    .gap(layout.space.related)
                    .child(button(
                        &messages.cancel,
                        ButtonVariant::Neutral,
                        "keep",
                        keep,
                    ))
                    .child(button(
                        &messages.delete,
                        ButtonVariant::Danger,
                        "gone",
                        delete,
                    )),
            )
            .children(self.trouble(state, &work))
    }

    /// A field with its buttons, and below them what went wrong.
    pub(super) fn form(&self, state: &CommentsState, form: Form<'_>) -> Vec<El> {
        let kit = &self.kit;
        let messages = kit.ext::<CommentMessages>();
        let layout = measures(kit);
        let Some(edit) = state.field(&form.work) else {
            return Vec::new();
        };
        let work = &form.work;
        let long = state.too_long(edit);
        let mut field = TextArea::new(edit)
            .label(form.name.clone())
            .placeholder(form.name.clone())
            .width(None)
            .auto_grow(ROWS.0, ROWS.1)
            .return_inserts_newline(true)
            .invalid(long)
            .read_only(state.is_waiting(work) || self.link.still);
        if !self.link.still {
            let state_mut = Rc::clone(&self.link.state_mut);
            let typing = Rc::clone(&state_mut);
            let [edits, typed, sent, left] = std::array::from_fn(|_| work.clone());
            let (sends, leaves) = (self.link.clone(), self.link.clone());
            field = field
                .on_edit_opt(move |s: &mut S| state_mut(s).field_mut(&edits))
                .on_change(move |s: &mut S, _| typing(s).typed(&typed))
                .on_submit(move |s: &mut S, tx| sends.send(s, &sent, tx))
                .on_key(move |s: &mut S, event, tx| {
                    // Words that are not sent yet must not go by one key.
                    let empty = (leaves.state)(s)
                        .field(&left)
                        .is_some_and(|edit| edit.text.is_empty());
                    let leave = event.key == Key::Escape && empty;
                    if leave {
                        leaves.leave(s, &left, tx);
                    }
                    leave
                });
        }
        let (link, own) = (self.link.clone(), work.clone());
        let send = Button::new(form.send.clone())
            .variant(ButtonVariant::Contrast)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .disabled(edit.text.trim().is_empty() || long || state.waiting.is_some())
            .on_press(self.link.press(move |s, tx| link.send(s, &own, tx)));
        let leave = form.leaves.then(|| {
            let (link, own) = (self.link.clone(), work.clone());
            let button = Button::new(messages.cancel.clone())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .disabled(state.is_waiting(work))
                .on_press(self.link.press(move |s, tx| link.leave(s, &own, tx)));
            self.high(button.build(kit).key(format!("{}/cancel", form.key)))
        });
        let mut out = vec![field.build(kit).key(form.key.clone())];
        out.extend(long.then(|| {
            let alert = self.alert(messages.too_long.clone());
            alert.key(format!("{}/long", form.key))
        }));
        out.push(
            row()
                .key(format!("{}/buttons", form.key))
                .self_stretch()
                .gap(layout.space.related)
                .children(form.lead)
                .child(el().grow(1.0))
                .children(leave)
                .child(self.high(send.build(kit).key(format!("{}/send", form.key)))),
        );
        out.extend(self.trouble(state, work));
        out
    }
}
