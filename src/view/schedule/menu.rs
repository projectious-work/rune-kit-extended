//! The menu of an appointment and of a free time, and the question which dates of one that repeats
//! are meant (`APE-001` to `APE-009`).

use crate::view::tokens::Readable;
use rune::{El, Tx, TxHandler, col, row, text};
use rune_kit::{
    Button, ButtonVariant, DateField, Dialog, Kit, Menu, MenuEntry, MenuItem, context_menu,
};

use super::input::Ties;
use super::month::dot;
use super::over::{Quick, Submenu, Target, Then};
use super::sheet::reminder_text;
use super::state::{SCALES, ScheduleEvent, ScheduleMode, ScheduleState};
use crate::model::base::effort::{self, name};
use crate::model::schedule::{Answer, Busy, OccurrenceId, Scope, When};
use crate::view::messages::{DateStyle, InputMessages, ScheduleMessages, fill};
use crate::view::tokens::{Design, measures};

/// The width of the questions, in points.
const ASK: f32 = 440.0;
/// The reminders to choose from, in minutes.
pub(super) const REMINDERS: [u32; 7] = [0, 5, 10, 15, 30, 60, 1_440];

pub(super) fn busy_text(own: &ScheduleMessages, busy: Busy) -> &String {
    match busy {
        Busy::Free => &own.free,
        Busy::Elsewhere => &own.elsewhere,
        Busy::Tentative => &own.tentative,
        Busy::Busy => &own.busy,
        Busy::Away => &own.away,
    }
}

fn mode_text(own: &ScheduleMessages, mode: ScheduleMode) -> (&'static str, &String) {
    match mode {
        ScheduleMode::Day => ("day", &own.day),
        ScheduleMode::WorkWeek => ("work-week", &own.work_week),
        ScheduleMode::Week => ("week", &own.week),
        ScheduleMode::Month => ("month", &own.month),
        ScheduleMode::Agenda => ("agenda", &own.agenda),
        ScheduleMode::Year => ("year", &own.year),
    }
}

/// The modes with the parts of their keys and their names.
pub(super) fn modes(own: &ScheduleMessages) -> Vec<(&'static str, &String)> {
    let all = ScheduleMode::ALL.iter();
    all.map(|&mode| mode_text(own, mode)).collect()
}

/// Makes the entries of one menu.
struct Entries<'a, S> {
    link: &'a Ties<S>,
    state: &'a ScheduleState,
    kit: &'a Kit,
}

impl<S: 'static> Entries<'_, S> {
    fn item(&self, part: &str, name: &str, keys: &str) -> MenuItem {
        let item = MenuItem::new(name.to_owned()).key(format!("{}/menu/{part}", self.state.key));
        // Who uses a finger has no keys at hand.
        if keys.is_empty() || self.link.touch {
            item
        } else if cfg!(target_os = "macos") {
            item.shortcut(keys.replace("Ctrl+", "⌘"))
        } else {
            item.shortcut(keys.to_owned())
        }
    }

    /// An entry that does something and closes the menu.
    fn does(&self, item: MenuItem, f: impl Fn(&Ties<S>, &mut S, &mut Tx) + 'static) -> MenuItem {
        let link = self.link.clone();
        item.on_select_tx(move |s: &mut S, tx| {
            link.close_menu(s);
            f(&link, s, tx);
        })
    }

    /// An entry that changes one thing of the appointment. The one that holds has a mark.
    fn sets(&self, id: &OccurrenceId, item: MenuItem, on: bool, quick: Quick) -> MenuEntry {
        let id = id.clone();
        MenuEntry::item(self.does(item.radio(on), move |link, s, tx| {
            link.ask(s, &id, Then::Change(quick), tx);
        }))
    }

    /// A part that opens beside the menu.
    fn beside(&self, part: Submenu, name: &str, key: &str, entries: Vec<MenuEntry>) -> MenuItem {
        let get_mut = self.link.get_mut;
        self.item(key, name, "")
            .submenu(entries, self.state.over.submenu == Some(part))
            .on_submenu(move |s: &mut S, open| {
                let over = &mut get_mut(s).over;
                if open {
                    over.submenu = Some(part);
                } else if over.submenu == Some(part) {
                    over.submenu = None;
                }
            })
    }

    fn of_item(&self, mut menu: Menu, id: &OccurrenceId) -> Menu {
        let own = &self.link.words.own;
        let schedule = self.state.schedule();
        let Some(item) = schedule.record(id, Scope::This) else {
            return menu;
        };
        let edits = self.link.edits(self.state, id);
        let new = self.link.editable;
        let with = |f: fn(&Ties<S>, &mut S, &OccurrenceId, &mut Tx)| {
            let id = id.clone();
            move |link: &Ties<S>, s: &mut S, tx: &mut Tx| f(link, s, &id, tx)
        };
        menu = menu
            .item(self.does(
                self.item("open", &own.open, "Enter"),
                with(|link, s, id, tx| link.activate(s, id, tx)),
            ))
            .separator();
        if edits {
            menu = menu.item(self.does(
                self.item("cut", &own.cut_out, "Ctrl+X"),
                with(|link, s, id, tx| link.cut_out(s, id, tx)),
            ));
        }
        menu = menu.item(self.does(
            self.item("copy", &own.copy, "Ctrl+C"),
            with(|link, s, id, tx| {
                link.copy(s, id, tx);
            }),
        ));
        if new {
            menu = menu.item(self.does(
                self.item("duplicate", &own.duplicate, "Ctrl+D"),
                with(|link, s, id, tx| link.duplicate(s, id, tx)),
            ));
        }
        if edits {
            menu = menu.separator();
            if let Some(answer) = item.own_answer() {
                let all = [
                    ("accept", &own.accept, Answer::Accepted),
                    ("perhaps", &own.perhaps, Answer::Tentative),
                    ("decline", &own.decline, Answer::Declined),
                ];
                let all = all.map(|(part, name, to)| {
                    let entry = self.item(&format!("answer/{part}"), name, "");
                    self.sets(id, entry, answer == to, Quick::Answer(to))
                });
                menu = menu.item(self.beside(Submenu::Answer, &own.answer, "answer", all.into()));
            }
            for part in self.choices(id, &item) {
                menu = menu.item(part);
            }
            let private = item.is_private();
            let entry = self.item("private", &own.private, "").checked(private);
            let id = id.clone();
            menu = menu.item(self.does(entry, move |link, s, tx| {
                link.ask(s, &id, Then::Change(Quick::Private(!private)), tx);
            }));
        }
        if !self.link.entries.is_empty() {
            menu = menu.separator();
        }
        for (name, label) in self.link.entries.iter() {
            let (name, id) = (name.clone(), id.clone());
            let entry = self.item(&format!("own/{name}"), label, "");
            menu = menu.item(self.does(entry, move |link, s, tx| {
                let event = ScheduleEvent::Chosen {
                    entry: name.clone(),
                    occurrence: id.clone(),
                };
                link.send(s, event, tx);
            }));
        }
        if edits {
            menu = menu.separator().item(self.remove(id));
        }
        menu
    }

    /// How it takes up the time, its category and its reminder.
    fn choices(
        &self,
        id: &OccurrenceId,
        item: &crate::model::schedule::Appointment,
    ) -> Vec<MenuItem> {
        let own = &self.link.words.own;
        let busy = Busy::ALL.iter().enumerate().map(|(at, &busy)| {
            let entry = self.item(&format!("busy/{at}"), busy_text(own, busy), "");
            self.sets(id, entry, item.busy_kind() == busy, Quick::Busy(busy))
        });
        let mut out = vec![self.beside(Submenu::Busy, &own.show_as, "busy", busy.collect())];
        let names = &self.link.categories;
        if !names.is_empty() {
            let all = names.iter().enumerate().map(|(at, name)| {
                let entry = self
                    .item(&format!("category/{at}"), &effort::name(name), "")
                    .lead(dot(self.kit, at));
                self.sets(id, entry, item.color_number() == at, Quick::Color(at))
            });
            out.push(self.beside(Submenu::Category, &own.category, "category", all.collect()));
        }
        let none = [None].into_iter();
        let all = none.chain(REMINDERS.into_iter().map(Some)).map(|minutes| {
            let part = minutes.map_or_else(|| "none".to_owned(), |m| m.to_string());
            let entry = self.item(
                &format!("reminder/{part}"),
                &reminder_text(own, minutes),
                "",
            );
            let on = item.reminder_minutes() == minutes;
            self.sets(id, entry, on, Quick::Reminder(minutes))
        });
        out.push(self.beside(Submenu::Reminder, &own.reminder, "reminder", all.collect()));
        out
    }

    /// Deletes at once, or lets the user say which dates of one that repeats.
    fn remove(&self, id: &OccurrenceId) -> MenuItem {
        let own = &self.link.words.own;
        if id.date.is_none() {
            let id = id.clone();
            let entry = self.item("delete", &own.delete, "Del").danger(true);
            return self.does(entry, move |link, s, tx| link.ask(s, &id, Then::Delete, tx));
        }
        let all = scopes(own).map(|(part, name, scope)| {
            let id = id.clone();
            let entry = self.item(&format!("delete/{part}"), name, "").danger(true);
            MenuEntry::item(self.does(entry, move |link, s, tx| {
                link.settle(s, (&id, Then::Delete), scope, tx);
            }))
        });
        self.beside(Submenu::Remove, &own.delete, "delete", all.into())
            .danger(true)
    }

    fn of_time(&self, mut menu: Menu, when: When) -> Menu {
        let own = &self.link.words.own;
        if self.link.editable {
            let day = when.days(self.state.zone())[0];
            let day = crate::model::time::Date::from_day_number(day).and_then(When::day);
            let mut all = vec![
                ("new", &own.new, Some(when), false),
                ("new-day", &own.new_all_day, day, false),
                ("new-repeating", &own.new_repeating, Some(when), true),
            ];
            if when.is_days() {
                all.remove(1);
            }
            for (part, name, when, repeats) in all {
                let Some(when) = when else { continue };
                let entry = self.does(self.item(part, name, ""), move |link, s, tx| {
                    let when = link.new_time(s, when);
                    link.begin_new(s, when, repeats, tx);
                });
                menu = menu.item(entry);
            }
            if self.state.over.clip.is_some() {
                let entry = self.item("paste", &own.paste, "Ctrl+V");
                menu = menu
                    .separator()
                    .item(self.does(entry, move |link, s, tx| link.paste(s, when, tx)));
            }
            menu = menu.separator();
        }
        if self.link.now.is_some() {
            let entry = self.item("today", &self.link.words.base.gantt_today, "T");
            menu = menu.item(self.does(entry, |link, s, tx| link.go_today(s, tx)));
        }
        let jump = self.item("go-to", &own.go_to, "Ctrl+G");
        menu = menu.item(self.does(jump, |link, s, tx| link.open_jump(s, tx)));
        let all = ScheduleMode::ALL.iter().enumerate().map(|(at, &mode)| {
            let (part, name) = mode_text(own, mode);
            let entry = self.item(&format!("mode/{part}"), name, &(at + 1).to_string());
            let entry = entry.radio(self.state.mode == mode);
            MenuEntry::item(self.does(entry, move |link, s, tx| link.set_mode(s, mode, tx)))
        });
        menu = menu
            .separator()
            .item(self.beside(Submenu::Mode, &own.modes, "mode", all.collect()));
        if self.state.is_hours() {
            let now = self.state.look.get().slot;
            let all = SCALES.map(|minutes| {
                let name = fill(&own.scale_minutes, &[("count", &minutes.to_string())]);
                let entry = self.item(&format!("scale/{minutes}"), &name, "");
                MenuEntry::item(self.does(entry.radio(now == minutes), move |link, s, _| {
                    (link.get_mut)(s).set_scale(Some(minutes));
                }))
            });
            menu = menu.item(self.beside(Submenu::Scale, &own.scale, "scale", all.into()));
        }
        menu
    }
}

fn scopes(own: &ScheduleMessages) -> [(&'static str, &String, Scope); 3] {
    [
        ("this", &own.this_date, Scope::This),
        ("following", &own.following, Scope::Following),
        ("all", &own.all_dates, Scope::All),
    ]
}

/// The calendar with its menu. While that is closed, nothing goes into `layer`.
pub(super) fn around<S: 'static>(
    grid: El,
    link: &Ties<S>,
    state: &ScheduleState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let own = &link.words.own;
    let open = state.over.menu.as_ref();
    let close = link.clone();
    let mut menu = context_menu(format!("{}/menu", state.key), grid, open.map(|(_, at)| *at))
        .on_close(move |s: &mut S| close.close_menu(s));
    // The box around the calendar takes the room that the calendar would have.
    let filled = |around: El| around.grow(1.0).self_stretch().min_w(0.0).min_h(0.0);
    let Some((target, _)) = open else {
        return filled(menu.build(kit, layer));
    };
    let entries = Entries { link, state, kit };
    menu = match target {
        Target::Item(id) => {
            let title = state.schedule().appointment(&id.appointment);
            let title = title.map_or("", |a| a.title());
            let menu = menu.label(fill(&own.menu, &[("title", title)]));
            entries.of_item(menu, id)
        }
        Target::Free(when) => {
            let name = link.words.when(when, state.zone());
            let menu = menu.label(fill(&own.menu_time, &[("when", &name)]));
            entries.of_time(menu, *when)
        }
    };
    filled(menu.build(kit, layer))
}

/// The kit whose dialogs dim what is below them.
pub(super) fn covering(kit: &Kit) -> Kit {
    let mut cover = kit.clone();
    cover.c.scrim = kit.ext::<Design>().scrim.dialog;
    cover
}

/// The question which dates are meant, while it is open.
pub(super) fn question<S: 'static>(
    link: &Ties<S>,
    state: &ScheduleState,
    kit: &Kit,
    layer: &mut Vec<El>,
) {
    let Some((id, then)) = &state.over.ask else {
        return;
    };
    let own = &link.words.own;
    let key = format!("{}/ask", state.key);
    let (ask, danger) = match then {
        Then::Open => (&own.ask_open, false),
        Then::Change(_) => (&own.ask_change, false),
        Then::Delete => (&own.ask_delete, true),
    };
    let title = state.schedule().appointment(&id.appointment);
    let title = name(title.map_or("", |a| a.title()));
    let title = fill(ask, &[("title", &title)]);
    let leave = {
        let link = link.clone();
        move |s: &mut S, tx: &mut Tx| {
            (link.get_mut)(s).over.ask = None;
            link.keep_focus(s, tx);
        }
    };
    let picks = scopes(own).map(|(part, name, scope)| {
        let (link, id, then) = (link.clone(), id.clone(), *then);
        Button::new(name.clone())
            .variant(match (danger, scope) {
                (true, _) => ButtonVariant::Danger,
                (_, Scope::This) => ButtonVariant::Contrast,
                _ => ButtonVariant::Neutral,
            })
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.settle(s, (&id, then), scope, tx);
            }))
            .build(kit)
            .key(format!("{key}/{part}"))
    });
    let layout = measures(kit);
    let cancel = Button::new(own.cancel.clone())
        .press_on_return(true)
        .on_press(TxHandler::new(leave.clone()))
        .build(kit)
        .key(format!("{key}/cancel"));
    let body = col()
        .self_stretch()
        .gap(layout.space.group)
        .child(
            text(own.ask_detail.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap(),
        )
        .child(row().flex_wrap().gap(layout.space.related).children(picks));
    Dialog::alert(key, title)
        .open(true)
        .width(ASK)
        .fit()
        .close_button(false)
        .body_padded(true)
        .child(body)
        .footer(row().w_full().justify_end().child(cancel))
        .on_close_tx(leave)
        .build(&covering(kit), layer);
}

/// A date field in the language and the order of the kit.
pub(super) fn date_field(kit: &Kit, first: u8, field: DateField) -> DateField {
    use rune_kit::Weekday as Day;
    let style = kit.ext::<DateStyle>();
    let days = [
        Day::Monday,
        Day::Tuesday,
        Day::Wednesday,
        Day::Thursday,
        Day::Friday,
        Day::Saturday,
        Day::Sunday,
    ];
    field
        .labels(kit.ext::<InputMessages>().date_labels())
        .date_order(style.order)
        .separator(style.separator.encode_utf8(&mut [0; 4]))
        .first_day_of_week(days[usize::from(first % 7)])
}

/// Asks for a day to show, while that is open.
pub(super) fn day_to_show<S: 'static>(
    link: &Ties<S>,
    state: &ScheduleState,
    kit: &Kit,
    layer: &mut Vec<El>,
) {
    let Some(date) = &state.over.jump else {
        return;
    };
    let own = &link.words.own;
    let key = format!("{}/jump", state.key);
    let get_mut = link.get_mut;
    let leave = {
        let link = link.clone();
        move |s: &mut S, tx: &mut Tx| {
            (link.get_mut)(s).over.jump = None;
            link.keep_focus(s, tx);
        }
    };
    let go = link.clone();
    let show = Button::new(own.show_day.clone())
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .disabled(date.value().is_none())
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| go.jump(s, tx)))
        .build(kit)
        .key(format!("{key}/show"));
    let mut above = Vec::new();
    let field = DateField::new(date)
        .key(format!("{key}/date"))
        .label(own.go_to.clone())
        .width(None)
        .on_edit(move |s: &mut S| get_mut(s).over.jump.get_or_insert_default());
    let field = date_field(kit, link.first, field).build(kit, &mut above);
    Dialog::new(key, own.go_to.clone())
        .open(true)
        .width(ASK)
        .fit()
        .close_label(own.cancel.clone())
        .body_padded(true)
        .child(col().self_stretch().child(field))
        .footer(row().w_full().justify_end().child(show))
        .on_close_tx(leave)
        .build(&covering(kit), layer);
    layer.append(&mut above);
}
